//! A panel of pools can meter a common disturbance without acting on every reading.
use super::paced::{Arm, DEPTH, targets};
use super::plans::Rng;
use super::throttle::station;
use crate::shop::Crew;
use crate::{Did, Pool, Size, Week};

#[cfg(test)]
#[path = "shared_alignment.rs"]
mod alignment;
#[cfg(test)]
#[path = "shared_attribution.rs"]
mod attribution;
#[path = "shared_report.rs"]
mod report;
#[path = "shared_transport.rs"]
mod transport;
pub(crate) use report::print;

const P: usize = 8;
const T: usize = 128;
const SPAN: usize = 8;
const START: usize = 24;
const DURATION: usize = 16;
const CAP: u64 = 32; // Eight equal grants; the dispatcher cannot borrow extra workers.
const WARM: u64 = 3;
const N: usize = 11;
const READY_GAP: usize = 4;
const METERS: [&str; N] = [
    "one-rate",
    "sum-rate",
    "rounded-rate",
    "whole-arrivals",
    "ready-gap",
    "L1-head",
    "L2-reserve",
    "L3-step",
    "L4-step",
    "L5-step",
    "fixed-reserve-head",
];

fn rate_baseline(t: usize, site: usize) -> i32 {
    if (t / 8 + site).is_multiple_of(2) {
        8
    } else {
        28
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum World {
    Null,
    Stagger,
    Pulse,
    Rise,
    Slow,
    StaggerSlow,
    Cancel,
    Local,
}
use World::*;

const WORLDS: [World; 8] = [Null, Stagger, StaggerSlow, Cancel, Local, Pulse, Rise, Slow];

impl World {
    fn disturbance(self, tick: usize, onset: usize, site: usize) -> (i32, u64) {
        if !(onset..onset + DURATION).contains(&tick) {
            return (0, WARM);
        }
        let eighth = match self {
            Rise | Stagger => 1,
            Pulse => i32::from(tick == onset),
            Cancel => {
                if (tick - onset).is_multiple_of(2) {
                    1
                } else {
                    -1
                }
            }
            Local => i32::from(site == 0),
            _ => 0,
        };
        (eighth, WARM + u64::from(matches!(self, Slow | StaggerSlow)))
    }
    fn shared(self) -> bool {
        matches!(self, Rise | Pulse | Slow)
    }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
struct Sample {
    jobs: u64,
    warm: u64,
    spare: u64,
    rate: i32,
    carry: i32,
    head: u64,
    ready_gap: i8,
}

#[derive(Default, Clone, Copy)]
struct Bill {
    paid: i64,
    wait: i64,
    moves: i64,
    left: i64,
}
impl Bill {
    fn add(&mut self, other: Self) {
        self.paid += other.paid;
        self.wait += other.wait;
        self.moves += other.moves;
        self.left += other.left;
    }
    fn total(self) -> i64 {
        self.paid + self.wait + self.moves
    }
}

fn serve(plant: &mut Pool, did: &mut Did, t: usize, s: Sample, extra: bool, fixed: bool) {
    let demand = plant.waiting + s.jobs;
    let baseline = station(s.spare, plant.held, demand);
    // Change the minimum needed to clear the queue in two ticks by one. Do not
    // keep adding one to the preceding headcount in an already adequate band.
    let request = if extra {
        baseline.max(demand.div_ceil(crate::HORIZON) + 1)
    } else {
        baseline
    };
    let head = if fixed { 16 } else { request.min(CAP) };
    plant.minute(Size::Fixed(head), s.warm, t as u64, s.jobs, did);
}

fn bill(did: Did, plant: &Pool) -> Bill {
    Bill {
        paid: did.paid as i64,
        wait: did.waited as i64,
        moves: did.moved() as i64,
        left: plant.waiting as i64,
    }
}

struct Panel {
    samples: Vec<[Sample; T]>,
    score: Vec<[i32; N]>,
    cut: Bill,
    onset: usize,
    offered: u64,
}
impl Panel {
    fn new(seed: usize, world: World) -> Self {
        let mut samples = vec![[Sample::default(); T]; P];
        let mut score = vec![[0; N]; T];
        let mut cut = Bill::default();
        let mut offered = 0;
        let onset = 32 + 8 * (seed % P);
        for (p, site) in samples.iter_mut().enumerate() {
            // Each noise realization is replayed at every phase. Rotating one
            // site's phase preserves its complete local distribution over a block.
            // Adjacent SplitMix outputs from one stream would be shifted copies.
            // Give each site a disjoint T-draw segment, including across the split.
            let offset = (seed / P * P + p) * T;
            let mut rng = Rng((offset as u64).wrapping_mul(0x9e3779b97f4a7c15));
            let local_onset = if matches!(world, Stagger | StaggerSlow) {
                32 + 8 * ((seed + p) % P)
            } else {
                onset
            };
            let mut remainder = 0;
            let jobs: [u64; T] = std::array::from_fn(|t| {
                let noise = rng.below(3) as i32 - 1;
                let mean = rate_baseline(t, p);
                let (eighth, warm) = world.disturbance(t, local_onset, p);
                let rate = 8 * (mean + noise) + eighth;
                let rounded = (rate + 4) / 8;
                remainder += rate - rounded * 8;
                let carried = remainder / 8;
                remainder %= 8;
                let jobs = (rounded + carried) as u64;
                let exact = rate - 8 * mean;
                score[t][0] += if p == 0 { exact } else { 0 };
                score[t][1] += exact;
                score[t][2] += (rounded - mean) * 8;
                score[t][3] += (jobs as i32 - mean) * 8;
                site[t] = Sample {
                    jobs,
                    warm,
                    rate,
                    carry: carried,
                    ..Sample::default()
                };
                offered += jobs;
                jobs
            });
            let week = Week::new(WARM, &jobs, &[]);
            let mut arm = Arm::new(WARM + 1);
            let mut shallow = Arm::new(WARM + 1);
            let mut expected = Crew::with_warmup(WARM as usize);
            for (t, target) in targets(&week, 1).take(T).enumerate() {
                let prev = arm.setting;
                let old = arm.plant.held;
                arm.govern(DEPTH, target);
                let s = &mut site[t];
                s.spare = arm.setting[0];
                serve(&mut arm.plant, &mut arm.service, t, *s, false, false);
                s.head = arm.plant.held;
                // Same realized jobs, latency, grant, initial reserve and timing;
                // only the four governors above the headcount decision are cut.
                let old_shallow = shallow.plant.held;
                serve(
                    &mut shallow.plant,
                    &mut shallow.service,
                    t,
                    Sample {
                        spare: shallow.setting[0],
                        ..*s
                    },
                    false,
                    false,
                );
                score[t][10] += shallow.plant.held as i32 - old_shallow as i32;
                let ready = expected.hold(s.head, t as u64, t as u64 + WARM);
                s.ready_gap = i8::try_from(ready as i32 - arm.plant.ready() as i32)
                    .expect("readiness is bounded by the site grant");
                score[t][READY_GAP] += i32::from(s.ready_gap);
                score[t][5] += s.head as i32 - old as i32;
                for (i, (&new, old)) in arm.setting.iter().zip(prev).enumerate() {
                    score[t][6 + i] += new as i32 - old as i32;
                }
            }
            cut.add(bill(arm.service, &arm.plant));
        }
        // A meter sees only completed ticks. Store the magnitude of the pooled
        // signed innovation in its trailing window, not a sum of magnitudes.
        let mut sum = [0i32; N];
        let mut ring = [[0; N]; SPAN];
        for (t, row) in score.iter_mut().enumerate() {
            let last = std::mem::replace(&mut ring[t % SPAN], *row);
            for i in 0..N {
                sum[i] += row[i] - last[i];
                row[i] = sum[i].abs();
            }
        }
        Self {
            samples,
            score,
            cut,
            onset,
            offered,
        }
    }

    // Called once for each distinct notice time; no effect can feed backward
    // into the detection that licensed it. Deployed pools retain their own queues.
    fn replay(&self, rule: Policy) -> Effect {
        let mut out = Effect::default();
        for site in &self.samples {
            let mut plant = Pool::with_warmup((WARM + 1) as usize);
            let mut did = Did::default();
            for (t, &s) in site.iter().enumerate() {
                let action = match rule {
                    Policy::Alarm(at) => t > at && t <= at + DURATION,
                    Policy::Carry if t > 0 => site[t - 1].carry > 0,
                    _ => false,
                };
                serve(
                    &mut plant,
                    &mut did,
                    t,
                    s,
                    action,
                    matches!(rule, Policy::Hold),
                );
                if plant.held != s.head {
                    out.first = Some(out.first.map_or(t, |old| old.min(t)));
                    out.changed += 1;
                }
            }
            out.bill.add(bill(did, &plant));
        }
        out
    }
}

#[derive(Clone, Copy)]
enum Policy {
    Alarm(usize),
    Carry,
    Hold,
}
#[derive(Default, Clone, Copy)]
struct Effect {
    bill: Bill,
    first: Option<usize>,
    changed: u64,
}
