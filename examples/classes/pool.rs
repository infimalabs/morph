//! A pool of workers divided among job classes minute by minute, of a fixed
//! size or one that follows the jobs waiting, and a dial that holds each
//! class within a width of the kernel's checked cut.

use super::plant::Size;
use super::rules::{self, Rule, Tick};
use super::shop::Crew;
use std::cmp::Ordering;

/// Which class gives a worker, or takes one, when the width leaves a choice.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pick {
    /// The first with room.
    First,
    /// The class that would still hold the most workers for each job
    /// waiting gives; the one that would still hold the fewest takes. A
    /// class with no job waiting gives first and takes last. The lower
    /// index on a tie.
    Load,
}

/// How the pool is divided each minute.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Divide {
    /// A rule that keeps every class strictly within one worker of its
    /// exact share.
    Strict(Rule),
    /// The division held, moved no further than keeps every class within
    /// this many workers of the checked kernel cut. Zero is that cut made
    /// afresh.
    Within(u64, Pick),
}

/// What one way of dividing did until no job was left.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Outcome {
    /// Minutes until every arrival had come and no job was left.
    pub ticks: u64,
    /// Worker-minutes: the pool's size summed over the minutes.
    pub paid: u128,
    /// The largest size.
    pub peak: u64,
    /// Jobs left waiting when each minute ended, summed over the minutes.
    pub waited: u128,
    /// Workers started plus workers stopped in the classes, from an empty
    /// pool. Releasing the pool after the last minute is not counted.
    pub moved: u128,
    /// Worker-minutes spent warming up.
    pub warming: u128,
}

/// How a run ended.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum End {
    /// Every job was finished.
    Done(Outcome),
    /// The run never ends: from `minute` on no arrival comes, no worker
    /// moves or warms and no job is finished, so `jobs` wait for ever.
    Stranded { minute: u64, jobs: u128 },
}

/// The order in which classes give a worker: the first to give is least.
fn gives(pick: Pick, weights: &[u64], next: &[u64], a: usize, b: usize) -> Ordering {
    let (wa, wb) = (u128::from(weights[a]), u128::from(weights[b]));
    let after = |at: usize, other: u128| u128::from(next[at] - 1) * other;
    match pick {
        Pick::First => a.cmp(&b),
        Pick::Load => (wa != 0)
            .cmp(&(wb != 0))
            .then(after(b, wa).cmp(&after(a, wb)))
            .then(a.cmp(&b)),
    }
}

/// The order in which classes take a worker: the first to take is least.
fn takes(pick: Pick, weights: &[u64], next: &[u64], a: usize, b: usize) -> Ordering {
    let (wa, wb) = (u128::from(weights[a]), u128::from(weights[b]));
    let after = |at: usize, other: u128| (u128::from(next[at]) + 1) * other;
    match pick {
        Pick::First => a.cmp(&b),
        Pick::Load => (wa == 0)
            .cmp(&(wb == 0))
            .then(after(a, wb).cmp(&after(b, wa)))
            .then(a.cmp(&b)),
    }
}

/// The division of `tick.cap` workers that moves the fewest from `held`
/// among those that keep every class within `width` of the checked kernel
/// cut of `tick`. An empty pool takes that cut. When classes must give or
/// take more than the width forces, `pick` says which, one worker at a
/// time.
///
/// None when the cut cannot be made, a sum does not fit, or `held` has
/// another number of classes.
pub fn within(width: u64, pick: Pick, held: &[u64], tick: &Tick) -> Option<Vec<u64>> {
    let centre = rules::divide(Rule::Cut, held, tick)?;
    let had = held.iter().try_fold(0u64, |sum, &n| sum.checked_add(n))?;
    if held.len() != centre.len() {
        return None;
    }
    if had == 0 {
        return Some(centre);
    }
    let low = |at: usize| centre[at].saturating_sub(width);
    let high = |at: usize| centre[at].saturating_add(width).min(tick.cap);
    let mut next: Vec<u64> = (0..held.len())
        .map(|at| held[at].clamp(low(at), high(at)))
        .collect();
    let mut all: u128 = next.iter().map(|&n| u128::from(n)).sum();
    while all > u128::from(tick.cap) {
        let room = (0..next.len()).filter(|&at| next[at] > low(at));
        let give = room.min_by(|&a, &b| gives(pick, &tick.weights, &next, a, b))?;
        next[give] -= 1;
        all -= 1;
    }
    while all < u128::from(tick.cap) {
        let room = (0..next.len()).filter(|&at| next[at] < high(at));
        let take = room.min_by(|&a, &b| takes(pick, &tick.weights, &next, a, b))?;
        next[take] += 1;
        all += 1;
    }
    Some(next)
}

/// The size of a pool that held `held` workers for a minute that begins
/// with `waiting` jobs. A following size is set from the workers that would
/// clear them in its horizon, rounded up.
///
/// None when the following rule is not valid, or it has no cap and those
/// workers do not fit.
pub fn sized(size: Size, held: u64, waiting: u128) -> Option<u64> {
    match size {
        Size::Fixed(fixed) => Some(fixed),
        Size::Follow(follow) => {
            // A rule that is not valid has no size at any demand.
            follow.size(held, 0)?;
            let demand = waiting.div_ceil(u128::from(follow.horizon));
            // Past every size a cap allows, more demand asks for the same.
            let most = follow.cap.and(Some(u64::MAX));
            follow.size(held, u64::try_from(demand).ok().or(most)?)
        }
    }
}

/// Divide a pool of workers minute by minute until every row of `arrivals`
/// has come and no job is left. Row `t` is the jobs that reach each class
/// when minute `t` begins. Each minute the size is set, a following size
/// from the workers that would clear the jobs waiting in its horizon; the
/// pool is divided by the jobs waiting, a worker new to a class is ready
/// `warm` minutes later, and every ready worker finishes one job of its
/// class.
///
/// A run is stranded at the first minute after the last row in which no
/// worker moves, none is warming and no job is finished: the next minute
/// starts from the same state, so it repeats for ever. A stall while rows
/// remain or workers warm is not one.
///
/// None when a row has another length, the following rule is not valid, a
/// sum does not fit or a division cannot be made.
pub fn run(size: Size, warm: u64, divide: Divide, arrivals: &[Vec<u64>]) -> Option<End> {
    run_observed(size, warm, divide, arrivals, |_| {})
}

/// What a run did, or None when it is stranded. A run that cannot be made
/// is a configuration error, not a stranded queue, so it panics instead.
pub fn completed(size: Size, warm: u64, divide: Divide, arrivals: &[Vec<u64>]) -> Option<Outcome> {
    match run(size, warm, divide, arrivals).expect("a size and divisions that can be made") {
        End::Done(out) => Some(out),
        End::Stranded { .. } => None,
    }
}

/// The same run, visiting its cumulative meters after each completed minute.
pub(super) fn run_observed(
    size: Size,
    warm: u64,
    divide: Divide,
    arrivals: &[Vec<u64>],
    mut observe: impl FnMut(&Outcome),
) -> Option<End> {
    let classes = arrivals.first().map_or(0, Vec::len);
    if arrivals.iter().any(|row| row.len() != classes) {
        return None;
    }
    sized(size, 0, 0)?;
    let mut pool = Pool::new(classes);
    for now in 0u64.. {
        let row = arrivals.get(usize::try_from(now).ok()?);
        if row.is_none() && pool.empty() {
            break;
        }
        let (stalled, _) = pool.step(size, warm, divide, row.map_or(&[], Vec::as_slice))?;
        if row.is_none() && stalled {
            return Some(End::Stranded {
                minute: now,
                jobs: pool.waiting.iter().map(|&n| u128::from(n)).sum(),
            });
        }
        observe(&pool.out);
    }
    Some(End::Done(pool.out))
}

/// The queue and its warming crews survive a change in the next division.
pub(super) struct Pool {
    pub(super) waiting: Vec<u64>,
    pub(super) out: Outcome,
    held: Vec<u64>,
    crews: Vec<Crew>,
    cap: u64,
    tick: Tick,
}

impl Pool {
    pub(super) fn new(classes: usize) -> Self {
        Self {
            waiting: vec![0; classes],
            out: Outcome::default(),
            held: vec![0; classes],
            crews: vec![Crew::default(); classes],
            cap: 0,
            tick: Tick {
                weights: Vec::with_capacity(classes),
                cap: 0,
            },
        }
    }

    pub(super) fn empty(&self) -> bool {
        self.waiting.iter().all(|&left| left == 0)
    }

    /// Advance one minute. An empty row offers no jobs. Return whether the
    /// crews made no progress on queued work, and how many jobs finished.
    pub(super) fn step(
        &mut self,
        size: Size,
        warm: u64,
        divide: Divide,
        row: &[u64],
    ) -> Option<(bool, u128)> {
        let Self {
            waiting,
            held,
            crews,
            cap,
            out,
            tick,
        } = self;
        for (waiting, &more) in waiting.iter_mut().zip(row) {
            *waiting = waiting.checked_add(more)?;
        }
        let all: u128 = waiting.iter().map(|&left| u128::from(left)).sum();
        let next = sized(size, *cap, all)?;
        // With nothing waiting the pool keeps the shape it has, and a pool
        // that holds nobody places nobody.
        let weights = if all > 0 { &*waiting } else { &*held };
        let counts = if next == 0 || weights.iter().all(|&weight| weight == 0) {
            vec![0; held.len()]
        } else {
            tick.weights.clone_from(weights);
            tick.cap = next;
            match divide {
                Divide::Strict(rule) => rules::divide(rule, held, tick)?,
                Divide::Within(width, pick) => within(width, pick, held, tick)?,
            }
        };
        let still = counts == *held;
        out.moved += rules::moved(held, &counts);
        let now = out.ticks;
        let due = now.checked_add(warm)?;
        let (mut warming, mut finished, mut left) = (0u128, 0u128, 0u128);
        for ((crew, &count), waiting) in crews.iter_mut().zip(&counts).zip(waiting) {
            let ready = crew.hold(count, now, due);
            let served = (*waiting).min(ready);
            *waiting -= served;
            warming += u128::from(count - ready);
            finished += u128::from(served);
            left += u128::from(*waiting);
        }
        out.paid += u128::from(next);
        out.peak = out.peak.max(next);
        out.warming += warming;
        out.waited += left;
        out.ticks += 1;
        *held = counts;
        *cap = next;
        Some((
            still && left != 0 && warming == 0 && finished == 0,
            finished,
        ))
    }
}
