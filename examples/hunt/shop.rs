//! A fixed pool of whole workers divided each tick by the work each branch
//! has left.

use super::rules::{self, Rule, Tick};

/// How the pool is divided at each tick.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Divide {
    /// The kernel's cut afresh, as it comes. It is not promised to keep
    /// every branch strictly within one worker of its exact share.
    Raw,
    /// A rule that keeps every branch strictly within one worker.
    Kept(Rule),
    /// Largest remainders at the first tick and whenever a branch runs out
    /// of work; unchanged between.
    Once,
}

/// The pool, the work one ready worker removes from its branch in a tick,
/// and the ticks a worker spends in a branch before it is ready.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Shop {
    pub pool: u64,
    pub rate: u64,
    pub warm: u64,
}

/// What one way of dividing did until no work was left.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Outcome {
    /// The division of each tick.
    pub divisions: Vec<Vec<u64>>,
    /// The work left in all branches when each tick began.
    pub left: Vec<u64>,
    /// Workers started plus workers stopped, from an empty pool. Releasing
    /// the pool after the last tick is not counted.
    pub moved: u64,
    /// Worker-ticks spent warming up.
    pub warming: u64,
    /// Ticks at which some branch was a whole worker or more from its exact
    /// share.
    pub outside: u64,
    /// The most whole workers any branch was from its exact share.
    pub furthest: u64,
    /// The number of ticks after which each branch had no work left.
    pub finished: Vec<u64>,
}

impl Outcome {
    /// Ticks until no work was left.
    pub fn ticks(&self) -> u64 {
        self.divisions.len() as u64
    }
}

/// The workers of one branch: those ready, and those still warming as
/// `(tick ready, how many)`, oldest first.
#[derive(Debug, PartialEq, Eq, Hash)]
pub(super) struct Crew {
    pub(super) ready: u64,
    warming: Vec<(u64, u64)>,
}

impl Clone for Crew {
    fn clone(&self) -> Self {
        Self {
            ready: self.ready,
            warming: self.warming.clone(),
        }
    }

    fn clone_from(&mut self, source: &Self) {
        self.ready = source.ready;
        self.warming.clone_from(&source.warming);
    }
}

impl Default for Crew {
    fn default() -> Self {
        Self::with_warmup(0)
    }
}

impl Crew {
    /// At most one cohort starts per tick; mature cohorts leave before a new one enters.
    pub(super) fn with_warmup(ticks: usize) -> Self {
        Self {
            ready: 0,
            warming: Vec::with_capacity(ticks),
        }
    }

    pub(super) fn reseat(&mut self, ready: u64) {
        self.warming.clear();
        self.ready = ready;
    }

    /// Hold `count` workers at tick `now`. Cut the newest still warming
    /// first, then ready workers. New hires serve from `due` on.
    pub(super) fn hold(&mut self, count: u64, now: u64, due: u64) -> u64 {
        if count == 0 {
            self.reseat(0);
            return 0;
        }
        // A later hire can finish sooner. Protect everyone due now
        // before trimming the remaining cohorts in reverse hire order.
        let mut held = self.ready;
        self.warming.retain(|&(at, many)| {
            held += many;
            if at <= now {
                self.ready += many;
            }
            at > now
        });
        while held > count {
            let over = held - count;
            let cut = match self.warming.last_mut() {
                Some((_, many)) if *many > over => {
                    *many -= over;
                    over
                }
                Some(_) => self.warming.pop().map_or(0, |(_, many)| many),
                None => {
                    self.ready -= over;
                    over
                }
            };
            held -= cut;
        }
        if count > held {
            if due <= now {
                self.ready += count - held;
            } else {
                self.warming.push((due, count - held));
            }
        }
        self.ready
    }
}

/// Whole workers the count furthest from its exact share is from it.
fn furthest(counts: &[u64], tick: &Tick) -> u64 {
    let total: u128 = tick.weights.iter().map(|&w| u128::from(w)).sum();
    let cap = u128::from(tick.cap);
    let apart = |(&n, &w)| (u128::from(n) * total).abs_diff(cap * u128::from(w)) / total;
    counts
        .iter()
        .zip(&tick.weights)
        .map(apart)
        .max()
        .unwrap_or(0) as u64
}

impl Shop {
    /// Ticks no division can finish `work` before: every worker warms up
    /// once, then the whole pool removes its most each tick. None when the
    /// pool or the rate is zero or the answer does not fit.
    pub fn capacity_bound(&self, work: &[u64]) -> Option<u64> {
        let total: u128 = work.iter().map(|&w| u128::from(w)).sum();
        let tick = u128::from(self.pool) * u128::from(self.rate);
        if tick == 0 {
            return None;
        }
        if total == 0 {
            return Some(0);
        }
        u64::try_from(u128::from(self.warm) + total.div_ceil(tick)).ok()
    }

    /// Divide the pool tick by tick, each tick's weights being the work
    /// left, until `work` is done. None when the pool or the rate is zero,
    /// the pool is more than half the largest whole number, the work or a
    /// count does not fit, or a division cannot be made.
    pub fn run(&self, divide: Divide, work: &[u64]) -> Option<Outcome> {
        if self.pool == 0 || self.rate == 0 || self.pool > u64::MAX / 2 {
            return None;
        }
        let mut left = work.to_vec();
        let mut held = vec![0; work.len()];
        let mut crews = vec![Crew::default(); work.len()];
        let mut live = vec![false; work.len()];
        let mut out = Outcome {
            finished: vec![0; work.len()],
            ..Outcome::default()
        };
        let mut now = 0u64;
        while left.iter().any(|&l| l > 0) {
            let all = left.iter().try_fold(0u64, |sum, &l| sum.checked_add(l))?;
            out.left.push(all);
            let tick = Tick {
                weights: left.clone(),
                cap: self.pool,
            };
            let counts = match divide {
                Divide::Raw => rules::cut(&tick)?,
                Divide::Kept(rule) => rules::divide(rule, &held, &tick)?,
                Divide::Once => {
                    let now_live: Vec<bool> = left.iter().map(|&l| l > 0).collect();
                    if now_live == live {
                        held.clone()
                    } else {
                        live = now_live;
                        rules::divide(Rule::Remainders, &held, &tick)?
                    }
                }
            };
            let movement = u64::try_from(rules::moved(&held, &counts)).ok()?;
            out.moved = out.moved.checked_add(movement)?;
            let far = furthest(&counts, &tick);
            out.outside += u64::from(far > 0);
            out.furthest = out.furthest.max(far);
            let due = now.saturating_add(self.warm);
            for (branch, (&count, crew)) in counts.iter().zip(&mut crews).enumerate() {
                let ready = crew.hold(count, now, due);
                out.warming = out.warming.checked_add(count - ready)?;
                let before = left[branch];
                left[branch] = before.saturating_sub(ready.saturating_mul(self.rate));
                if before > 0 && left[branch] == 0 {
                    out.finished[branch] = now + 1;
                }
            }
            held = counts;
            out.divisions.push(held.clone());
            now += 1;
        }
        Some(out)
    }
}
