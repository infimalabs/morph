//! Resize one physical pool and split only its funded, ready slots.
use super::{Arm, Call, Load, Pool, Signal, VecDeque, Worker};
use crate::control::add_one;
use morph::split::IntegerWeights;

#[path = "coupled_score.rs"]
mod score;
#[cfg(test)]
#[path = "coupled_tests.rs"]
mod tests;

const START: usize = 2;
const LIMIT: usize = 4;
const RESERVE: u64 = 2;
const LAG: usize = 2;
const FAST: usize = 2;
const SLOW: usize = 4;
const EVEN: [u64; 2] = [1, 1];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Rule {
    Fixed,
    Size,
    Split,
    Both,
    Gated,
    Reactive,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Report {
    tick: usize,
    signal: Signal,
    installed: bool,
    units: [usize; 2],
    served: [usize; 2],
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Desk {
    rule: Rule,
    target: usize,
    weights: [u64; 2],
    // A sizing command waits for installation, a split for admission.
    pending: Option<(usize, Rule)>,
    decisions: usize,
    revisions: usize,
}

impl Desk {
    fn new(rule: Rule) -> Self {
        Self {
            rule,
            target: START,
            weights: EVEN,
            pending: None,
            decisions: 0,
            revisions: 0,
        }
    }

    fn review(&mut self, now: usize, offset: usize, report: Report) {
        assert_eq!(report.tick + LAG, now);
        let any = report.served != [0, 0];
        if let Some((issued, change)) = self.pending {
            let effect = if change == Rule::Size {
                report.installed
            } else {
                any
            };
            if report.tick < issued || !effect {
                return;
            }
            self.pending = None;
        }
        if now.is_multiple_of(SLOW) && !matches!(self.rule, Rule::Fixed | Rule::Split) {
            self.decisions += 1;
            let next = if self.rule == Rule::Reactive {
                if any && report.served == report.units && report.signal.waits == 0 {
                    (self.target + 1).min(LIMIT)
                } else {
                    (self.target - 1).max(1)
                }
            } else {
                add_one(self.target, report.signal).min(LIMIT)
            };
            if next != self.target {
                self.target = next;
                if self.rule == Rule::Gated {
                    self.pending = Some((now, Rule::Size));
                    return;
                }
            }
        }
        if now % FAST == offset && !matches!(self.rule, Rule::Fixed | Rule::Size) {
            self.decisions += 1;
            // Admissions are censored lower bounds, never queue lengths.
            let [a, b] = report.served;
            let weights = if self.rule == Rule::Reactive {
                [1 + u64::from(a > b), 1 + u64::from(b > a)]
            } else if a == b {
                EVEN
            } else {
                [1 + a as u64, 1 + b as u64]
            };
            if weights != self.weights {
                self.revisions += 1;
                self.weights = weights;
                if self.rule == Rule::Gated {
                    self.pending = Some((now, Rule::Split));
                }
            }
        }
    }
}

struct Job {
    queue: usize,
    eligible: bool,
    deadline: usize,
    call: Call,
}

struct Tape {
    jobs: Vec<Job>, // indices are release-ordered IDs
    rates: Vec<u64>,
    single: bool,
}

impl Tape {
    fn load(&self) -> Load<'_> {
        Load {
            calls: &[], // the dispatcher, not the worker, owns the two FIFOs
            rates: &self.rates,
            largest: RESERVE,
            burst: LIMIT as u64 * RESERVE,
            warm: 2,
            delay_windows: 1,
        }
    }
}

// Preserve one slot per configured branch when possible. Split the rest
// by the same cumulative integer boundary as demand_split.
fn split(n: usize, weights: [u64; 2], single: bool) -> [usize; 2] {
    if single {
        return [n, 0];
    }
    let floor = usize::from(n >= 2);
    let shares = IntegerWeights::of(&weights).unwrap();
    let first = shares.ends((n - 2 * floor) as u64).next().unwrap() as usize + floor;
    [first, n - first]
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct Tick {
    target: usize,
    report: Report,
    starts: [Option<usize>; LIMIT],
    running: [Option<(usize, u64)>; LIMIT],
    bank: u64,
    reserved: u64,
    live: usize,
    warm: usize,
    stranded: usize,
}

#[derive(Clone)]
struct Run {
    pool: Pool,
    desk: Desk,
    waiting: [VecDeque<usize>; 2],
    ticks: Vec<Tick>,
}

impl Run {
    fn new(tape: &Tape, rule: Rule) -> Self {
        let mut waiting = [VecDeque::new(), VecDeque::new()];
        for (id, job) in tape.jobs.iter().enumerate() {
            if job.eligible {
                waiting[job.queue].push_back(id);
            }
        }
        Self {
            pool: Pool::new(Arm::Fixed, START),
            desk: Desk::new(rule),
            waiting,
            ticks: Vec::with_capacity(tape.rates.len()),
        }
    }

    fn head(&self, tape: &Tape, queue: usize) -> Option<usize> {
        self.waiting[queue]
            .front()
            .copied()
            .filter(|&id| tape.jobs[id].call.released <= self.pool.now)
    }

    fn step(&mut self, tape: &Tape, offset: usize) {
        let t = self.pool.now;
        let drain = t >= tape.rates.len();
        if !drain && t >= LAG {
            self.desk.review(t, offset, self.ticks[t - LAG].report);
        }
        let target = self.desk.target;
        let load = tape.load();
        let before = (self.pool.row.waste, self.pool.row.waits);
        self.pool.prepare(&load, Some(target));
        let ready = self.pool.workers[..LIMIT]
            .iter()
            .map(|w| matches!(w, Worker::Ready));
        let slots = ready.clone().filter(|&free| free).count();
        let free = (self.pool.row.bank - self.pool.reserved) / RESERVE;
        let n = slots.min(free as usize);
        let mut units = split(n, self.desk.weights, tape.single);
        let mut served = [0; 2];
        let mut starts = [None; LIMIT];
        for slot in ready
            .enumerate()
            .filter_map(|(i, free)| free.then_some(i))
            .take(n)
        {
            let next = (0..2)
                .filter(|&q| drain || served[q] < units[q])
                .filter_map(|q| self.head(tape, q).map(|id| (id, q)))
                .min();
            let Some((id, q)) = next else { break };
            self.waiting[q].pop_front();
            starts[slot] = Some(id);
            served[q] += 1;
        }
        if drain {
            units = served;
        }
        let used = served.iter().sum::<usize>();
        let pending = (0..2).find_map(|q| self.head(tape, q));
        let stranded = if pending.is_some() { n - used } else { 0 };
        // A waiting head is offered to unfunded workers only after all
        // funded slots were used. The plant counts refusals, never issues it.
        let denied = pending.filter(|_| used == n && n < slots);
        let batch = starts.iter().flatten().copied().chain(denied);
        let issued = self.pool.issued;
        self.pool
            .dispatch(&load, batch.map(|id| tape.jobs[id].call));
        assert_eq!(self.pool.issued - issued, used);
        let warm = self
            .pool
            .workers
            .iter()
            .filter(|w| matches!(w, Worker::Warming(_)))
            .count();
        let row = &self.pool.row;
        let signal = Signal {
            waste: row.waste - before.0,
            waits: row.waits - before.1,
        };
        self.ticks.push(Tick {
            target,
            report: Report {
                tick: t,
                signal,
                installed: self.pool.live == target && warm == 0,
                units,
                served,
            },
            starts,
            running: std::array::from_fn(|i| match self.pool.workers[i] {
                Worker::Busy { end, cost } => Some((end, cost)),
                _ => None,
            }),
            bank: row.bank,
            reserved: self.pool.reserved,
            live: self.pool.live,
            warm,
            stranded,
        });
    }

    fn finish(&mut self, tape: &Tape, offset: usize) {
        while self.pool.now < tape.rates.len()
            || self.pool.row.busy > 0
            || (self.pool.row.bank >= RESERVE && self.waiting.iter().any(|q| !q.is_empty()))
        {
            self.step(tape, offset);
        }
    }
}

pub(crate) fn demo() {
    score::demo();
}
