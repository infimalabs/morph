//! Is selecting among temporal windows necessary for a small worst service bill?
use super::plans::Rng;
use super::ranking::{least, matched, pick, shadows};
use super::throttle::{LOOKS, START, STATIONS, look};
use crate::{DAY, MOVES, WARM, Week, percent};
use std::cmp::Ordering;

const LEN: usize = 7 * DAY;
const HOLD: usize = LOOKS + 1;
const ARMS: usize = HOLD + 1;

/// Jobs per minute. Each generated trace lasts exactly as long as the recording.
type Shape = (&'static str, fn(usize, &mut Rng) -> u64);
const BUILT: [Shape; 10] = [
    ("flat", |_, _| 20),
    ("step-up", |t, _| if t < LEN / 2 { 8 } else { 32 }),
    ("step-down", |t, _| if t < LEN / 2 { 32 } else { 8 }),
    ("ramp", |t, _| 8 + (24 * t / (LEN - 1)) as u64),
    ("square-2", |t, _| square(t, 2)),
    ("square-30", |t, _| square(t, 30)),
    ("square-480", |t, _| square(t, 480)),
    ("bursts", |t, _| if t.is_multiple_of(257) { 128 } else { 8 }),
    ("saw-91", |t, _| 8 + (24 * (t % 91) / 90) as u64),
    ("power-tail", |_, rng| {
        1 + (4_u64 << rng.next().leading_zeros().min(7))
    }),
];
fn square(t: usize, period: usize) -> u64 {
    if t % period < period / 2 { 8 } else { 32 }
}

#[derive(Clone, Copy)]
struct Gap {
    shape: &'static str,
    warm: u64,
    price: u64,
    extra: i128,
    fixed: u128,
}
impl Gap {
    fn cmp(self, other: Self) -> Ordering {
        (self.extra * other.fixed as i128).cmp(&(other.extra * self.fixed as i128))
    }
    fn keep(self, worst: &mut Option<Self>) {
        if worst.is_none_or(|w| self.cmp(w).is_gt()) {
            *worst = Some(self);
        }
    }
}

#[derive(Default)]
struct Sweep {
    worst: [Option<Gap>; ARMS],
    // Largest loss relative to the chooser in the SAME case, divided by its fixed bill.
    loss: [Option<Gap>; LOOKS],
}
impl Sweep {
    fn score(&mut self, shape: &'static str, jobs: &[u64]) {
        for warm in WARM {
            let week = Week::new(warm, jobs, &[]);
            for price in MOVES {
                let mut updates = 0;
                let shadow = shadows(&week, price, &mut updates);
                let picks: Vec<_> = (1..jobs.len().div_ceil(DAY))
                    .map(|day| pick(&shadow, day, false))
                    .collect();
                let (chooser, singles, stations) =
                    matched(&week, price, &shadow, &picks, &mut updates);
                let (index, fixed) = least(stations);
                let gap = |bill: u128, other: u128| Gap {
                    shape,
                    warm,
                    price,
                    fixed,
                    extra: bill as i128 - other as i128,
                };
                print!("{shape} {warm} {price} | {} {fixed} |", STATIONS[index]);
                let bills = [chooser]
                    .into_iter()
                    .chain(singles)
                    .chain([stations[START]]);
                for (bill, worst) in bills.zip(&mut self.worst) {
                    let g = gap(bill, fixed);
                    print!(" {:+}", g.extra);
                    g.keep(worst);
                }
                println!();
                for (bill, worst) in singles.into_iter().zip(&mut self.loss) {
                    gap(bill, chooser).keep(worst);
                }
            }
        }
    }
}

pub(crate) fn print(recorded: &[u64]) {
    println!(
        "Which memory lengths help on a differently shaped workload?\nSeven days per input. Frozen before scoring:"
    );
    println!(
        "flat 20; steps 8 to 32 and 32 to 8 halfway; integer ramp 8 to 32; square 8/32 at full periods 2, 30, 480; 8 plus 120 each 257 minutes starting at zero; saw 8 to 32 each 91 minutes; truncated power tail 1 + 4 * 2^min(7,leading zeros), SplitMix64 seed 1; unchanged recorded week, summed classes."
    );
    println!(
        "Host grid: warm {WARM:?}, move price {MOVES:?}. Start all at 15 spare, score day 2 through drain without teardown. Caller settings 0. Hold fixes the reserve, not the worker count. The retrospective comparator holds one of {STATIONS:?} after day one for that case."
    );
    let windows: [_; LOOKS] = std::array::from_fn(look);
    println!(
        "shape warm price | best fixed reserve and bill | signed gaps in worker-minutes: chooser, windows {windows:?}, hold"
    );
    let mut sweep = Sweep::default();
    let mut jobs = Vec::with_capacity(LEN);
    for (name, generate) in BUILT {
        let mut rng = Rng(1);
        jobs.clear();
        jobs.extend((0..LEN).map(|t| generate(t, &mut rng)));
        sweep.score(name, &jobs);
    }
    sweep.score("recorded", recorded);

    println!("Worst signed gap to best fixed bill over all shapes and hosts (first exact tie):");
    let worst = sweep.worst.map(Option::unwrap);
    for (i, g) in worst.iter().enumerate() {
        match i {
            0 => print!("chooser"),
            HOLD => print!("hold"),
            _ => print!("window {}", look(i - 1)),
        }
        println!(
            ": {:+}/{}, {:+.3}% on {} warm {} price {}",
            g.extra,
            g.fixed,
            percent(g.extra, g.fixed),
            g.shape,
            g.warm,
            g.price
        );
    }
    print!("Single windows with worst gap no larger than chooser (minutes):");
    let mut matched = 0;
    for (i, g) in worst[1..HOLD].iter().enumerate() {
        if !g.cmp(worst[0]).is_gt() {
            print!(" {}", look(i));
            matched += 1;
        }
    }
    if matched == 0 {
        print!(" none");
    }
    println!();
    let mut clear = 0;
    for (i, g) in sweep.loss.into_iter().map(Option::unwrap).enumerate() {
        println!(
            "window {} largest loss vs chooser: {:+.3} points of fixed bill on {} warm {} price {}",
            look(i),
            percent(g.extra, g.fixed),
            g.shape,
            g.warm,
            g.price
        );
        clear += usize::from(100 * g.extra >= g.fixed as i128);
    }
    println!(
        "{clear}/{LOOKS} windows lose to the chooser by at least one percentage point somewhere. A matched-case loss is not the same as a worse maximum. Shadow bookkeeping is not in these service bills: {} pools for chooser, {} station histories for one window, none for holding.",
        STATIONS.len() + LOOKS,
        STATIONS.len()
    );
}
