//! Whole-worker divisions of a cap among weighted branches, each strictly
//! within one worker of its exact share, and the workers that re-dividing
//! moves.

use morph::split::Weights;

/// The weights and the cap at one tick.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Tick {
    pub weights: Vec<u64>,
    pub cap: u64,
}

/// Which branch takes a worker the cap adds, or gives up one it removes,
/// when no limit decides.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Absorb {
    /// The first with room.
    First,
    /// The one furthest behind its exact share takes; the one furthest
    /// ahead gives.
    Owed,
    /// The cap is walked one worker at a time. At each step up, the least
    /// `(held + 1) / weight` takes, among branches the cap just reached
    /// lets hold another; at each step down, the greatest
    /// `(held - 1) / weight` gives, among branches that cap does not make
    /// keep theirs.
    Soonest,
}

/// How a division is made at each tick.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Rule {
    /// Afresh: keep the kernel cut if it satisfies exact quota; otherwise
    /// round the exact running ends with all half ties upward.
    Cut,
    /// Afresh: whole parts first, then the largest remainders.
    Remainders,
    /// From the division held: a branch moves only when a limit forces it
    /// or it absorbs.
    Hold(Absorb),
}

/// The fewest and the most workers strictly within one of the exact share
/// `cap * weight / total`: that share rounded down and rounded up.
pub fn limits(cap: u64, weight: u64, total: u64) -> (u64, u64) {
    let exact = u128::from(cap) * u128::from(weight);
    let total = u128::from(total);
    ((exact / total) as u64, exact.div_ceil(total) as u64)
}

/// The sum of the weights, unless it is zero or overflows.
fn total(weights: &[u64]) -> Option<u64> {
    let sum = weights
        .iter()
        .try_fold(0u64, |sum, &w| sum.checked_add(w))?;
    (sum > 0).then_some(sum)
}

fn count_sum(counts: &[u64]) -> u128 {
    counts.iter().map(|&n| u128::from(n)).sum()
}

/// Workers started plus workers stopped between two divisions.
pub fn moved(from: &[u64], to: &[u64]) -> u128 {
    from.iter()
        .zip(to)
        .map(|(&a, &b)| u128::from(a.abs_diff(b)))
        .sum()
}

/// Whether every branch is strictly within one worker of its exact share and
/// the counts add up to the cap.
pub fn within(counts: &[u64], tick: &Tick) -> bool {
    let Some(total) = total(&tick.weights) else {
        return false;
    };
    let inside = |(&held, &weight)| {
        let (low, high) = limits(tick.cap, weight, total);
        (low..=high).contains(&held)
    };
    counts.len() == tick.weights.len()
        && count_sum(counts) == u128::from(tick.cap)
        && counts.iter().zip(&tick.weights).all(inside)
}

/// The kernel's cut: each branch gets the gap between its running ends.
pub(super) fn cut(tick: &Tick) -> Option<Vec<u64>> {
    let parts: Vec<f64> = tick.weights.iter().map(|&w| w as f64).collect();
    let mut last = 0;
    let gap = |end: u64| {
        let count = end - last;
        last = end;
        count
    };
    Some(Weights::of(&parts)?.ends(tick.cap).map(gap).collect())
}

/// Return the scored cut and whether the raw kernel proposal missed quota.
fn quota_cut(tick: &Tick) -> Option<(Vec<u64>, bool)> {
    let total = u128::from(total(&tick.weights)?);
    let cap = u128::from(tick.cap);
    let mut counts = cut(tick)?;
    let in_quota = counts
        .iter()
        .zip(&tick.weights)
        .all(|(&n, &w)| (u128::from(n) * total).abs_diff(cap * u128::from(w)) < total);
    if in_quota {
        return Some((counts, false));
    }
    let (mut prefix, mut last) = (0u128, 0u64);
    for (count, &weight) in counts.iter_mut().zip(&tick.weights) {
        prefix += u128::from(weight);
        let end = ((cap * prefix + total / 2) / total) as u64;
        *count = end - last;
        last = end;
    }
    Some((counts, true))
}

/// Whole parts first; what is left goes one each to the largest remainders,
/// the lower index on a tie.
fn remainders(tick: &Tick) -> Option<Vec<u64>> {
    let total = u128::from(total(&tick.weights)?);
    let exact = |&w: &u64| u128::from(tick.cap) * u128::from(w);
    let mut counts: Vec<u64> = tick
        .weights
        .iter()
        .map(|w| (exact(w) / total) as u64)
        .collect();
    let mut order: Vec<usize> = (0..counts.len()).collect();
    order.sort_by_key(|&i| (std::cmp::Reverse(exact(&tick.weights[i]) % total), i));
    let left = tick.cap - counts.iter().sum::<u64>();
    for &i in order.iter().take(left as usize) {
        counts[i] += 1;
    }
    Some(counts)
}

/// Whether branch `a` takes the next worker before branch `b`.
fn takes(absorb: Absorb, tick: &Tick, total: u64, held: &[u64], a: usize, b: usize) -> bool {
    let (wa, wb) = (u128::from(tick.weights[a]), u128::from(tick.weights[b]));
    let (ha, hb) = (u128::from(held[a]), u128::from(held[b]));
    match absorb {
        Absorb::First => false,
        // Behind by `cap * weight - held * total`, in units of `1 / total`.
        Absorb::Owed => {
            let (cap, total) = (u128::from(tick.cap), u128::from(total));
            cap * wa + hb * total > cap * wb + ha * total
        }
        Absorb::Soonest => (ha + 1) * wb < (hb + 1) * wa,
    }
}

/// Whether branch `a` gives up the next worker before branch `b`.
fn gives(absorb: Absorb, tick: &Tick, total: u64, held: &[u64], a: usize, b: usize) -> bool {
    let (wa, wb) = (u128::from(tick.weights[a]), u128::from(tick.weights[b]));
    let (ha, hb) = (u128::from(held[a]), u128::from(held[b]));
    match absorb {
        Absorb::First => false,
        Absorb::Owed => {
            let (cap, total) = (u128::from(tick.cap), u128::from(total));
            cap * wa + hb * total < cap * wb + ha * total
        }
        // A branch of no weight is to give up everything it holds.
        Absorb::Soonest => wb > 0 && (wa == 0 || (ha - 1) * wb > (hb - 1) * wa),
    }
}

/// Take or give one worker at a time, as `absorb` names, among branches with
/// room inside `bounds`, until the counts add up to the cap. A tie goes to
/// the lower index.
fn settle(
    absorb: Absorb,
    tick: &Tick,
    total: u64,
    bounds: &[(u64, u64)],
    counts: &mut [u64],
) -> Option<()> {
    // Projecting each branch into quota can temporarily oversubscribe even u64::MAX.
    let mut sum = count_sum(counts);
    let cap = u128::from(tick.cap);
    while sum != cap {
        let grow = sum < cap;
        let next = if grow { sum + 1 } else { sum - 1 };
        let open = |&i: &usize| {
            let room = if grow {
                counts[i] < bounds[i].1
            } else {
                counts[i] > bounds[i].0
            };
            if !room || absorb != Absorb::Soonest {
                return room;
            }
            let held = u128::from(counts[i]) * u128::from(total);
            // Only the ordering matters: even a saturated product exceeds any u64 × u64.
            let share = next.saturating_mul(u128::from(tick.weights[i]));
            if grow { held < share } else { held > share }
        };
        let mut open = (0..counts.len()).filter(open);
        let mut pick = open.next()?;
        for i in open {
            let sooner = if grow {
                takes(absorb, tick, total, counts, i, pick)
            } else {
                gives(absorb, tick, total, counts, i, pick)
            };
            if sooner {
                pick = i;
            }
        }
        if grow {
            counts[pick] += 1;
        } else {
            counts[pick] -= 1;
        }
        sum = next;
    }
    Some(())
}

/// Each branch goes to the nearest count inside its limits; then the
/// branches `absorb` names take or give until the counts add up to the cap.
/// The soonest choice first walks the cap from the sum held.
fn hold(absorb: Absorb, held: &[u64], tick: &Tick) -> Option<Vec<u64>> {
    let total = total(&tick.weights)?;
    let bounds: Vec<(u64, u64)> = tick
        .weights
        .iter()
        .map(|&w| limits(tick.cap, w, total))
        .collect();
    let mut counts = held.to_vec();
    if absorb == Absorb::Soonest {
        settle(absorb, tick, total, &bounds, &mut counts)?;
    }
    for (count, &(low, high)) in counts.iter_mut().zip(&bounds) {
        *count = (*count).clamp(low, high);
    }
    settle(absorb, tick, total, &bounds, &mut counts)?;
    Some(counts)
}

/// The division `rule` makes at `tick` when `held` is the division before
/// it. None when the weights are empty, all zero, or `held` has another
/// length.
pub fn divide(rule: Rule, held: &[u64], tick: &Tick) -> Option<Vec<u64>> {
    allocation(rule, held, tick).map(|(counts, _)| counts)
}

fn allocation(rule: Rule, held: &[u64], tick: &Tick) -> Option<(Vec<u64>, bool)> {
    if held.len() != tick.weights.len() {
        return None;
    }
    match rule {
        Rule::Cut => quota_cut(tick),
        Rule::Remainders => Some((remainders(tick)?, false)),
        Rule::Hold(absorb) => Some((hold(absorb, held, tick)?, false)),
    }
}

/// What one rule did over a run of ticks.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Run {
    /// Workers started plus workers stopped.
    pub moved: u128,
    /// Ticks at which some branch was not strictly within one worker of
    /// its exact share.
    pub outside: u64,
    /// Ticks where the unscored raw cut would have violated quota.
    pub raw_misses: u64,
}

/// Replay `ticks` from the division `start`.
pub fn replay(rule: Rule, start: &[u64], ticks: &[Tick]) -> Option<Run> {
    let mut held = start.to_vec();
    let mut run = Run::default();
    for tick in ticks {
        let (counts, repaired) = allocation(rule, &held, tick)?;
        run.raw_misses += u64::from(repaired);
        run.moved += moved(&held, &counts);
        run.outside += u64::from(!within(&counts, tick));
        held = counts;
    }
    Some(run)
}

/// Workers the cap itself adds or removes over the ticks: a division of
/// each cap cannot move fewer.
pub fn cap_moves(start: &[u64], ticks: &[Tick]) -> u128 {
    let mut cap = count_sum(start);
    let step = |tick: &Tick| {
        let next = u128::from(tick.cap);
        let step = cap.abs_diff(next);
        cap = next;
        step
    };
    ticks.iter().map(step).sum()
}

/// A number of workers moved that no schedule of divisions, each strictly
/// within one worker of every exact share, can go below. One branch alone,
/// moved to its nearest limit only when forced, starts and stops the fewest
/// workers any schedule of that branch can; the branches' starts less their
/// stops is the change in cap from first to last.
pub fn floor(start: &[u64], ticks: &[Tick]) -> Option<u128> {
    let (mut starts, mut stops) = (0u128, 0u128);
    for (branch, &first) in start.iter().enumerate() {
        let mut held = first;
        for tick in ticks {
            let (low, high) = limits(tick.cap, tick.weights[branch], total(&tick.weights)?);
            let next = held.clamp(low, high);
            starts += u128::from(next.saturating_sub(held));
            stops += u128::from(held.saturating_sub(next));
            held = next;
        }
    }
    let first = count_sum(start);
    let last = ticks.last().map_or(first, |tick| u128::from(tick.cap));
    let (grown, shrunk) = (last.saturating_sub(first), first.saturating_sub(last));
    // Starts are at least `starts` and at least `stops + grown - shrunk`.
    let both = (2 * starts + shrunk)
        .saturating_sub(grown)
        .max((2 * stops + grown).saturating_sub(shrunk));
    Some(both.max(cap_moves(start, ticks)))
}

/// Every division of the tick strictly within one worker of every exact
/// share: each branch at its share rounded down or up. None when the
/// weights are all zero or more than 20 shares are not whole.
fn divisions(tick: &Tick) -> Option<Vec<Vec<u64>>> {
    let total = total(&tick.weights)?;
    let bounds: Vec<(u64, u64)> = tick
        .weights
        .iter()
        .map(|&w| limits(tick.cap, w, total))
        .collect();
    let loose: Vec<usize> = (0..bounds.len())
        .filter(|&i| bounds[i].0 < bounds[i].1)
        .collect();
    if loose.len() > 20 {
        return None;
    }
    let base: u64 = bounds.iter().map(|bound| bound.0).sum();
    let up = (tick.cap - base) as u32;
    let chosen = |mask: u32| {
        let mut counts: Vec<u64> = bounds.iter().map(|bound| bound.0).collect();
        for (bit, &i) in loose.iter().enumerate() {
            counts[i] += u64::from(mask >> bit & 1);
        }
        counts
    };
    let masks = (0u32..1 << loose.len()).filter(|mask| mask.count_ones() == up);
    Some(masks.map(chosen).collect())
}

/// The fewest workers any schedule of divisions can move, each strictly
/// within one worker of every exact share, found by trying every division
/// at every tick. None when a tick has no division to try.
pub fn least(start: &[u64], ticks: &[Tick]) -> Option<u128> {
    let mut reached = vec![(start.to_vec(), 0u128)];
    for tick in ticks {
        let cheapest = |counts: Vec<u64>| {
            let cost = reached
                .iter()
                .map(|(from, cost)| cost + moved(from, &counts))
                .min()?;
            Some((counts, cost))
        };
        reached = divisions(tick)?
            .into_iter()
            .map(cheapest)
            .collect::<Option<_>>()?;
    }
    reached.iter().map(|&(_, cost)| cost).min()
}
