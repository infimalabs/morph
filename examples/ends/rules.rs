//! Whole places for the ends of consecutive ranges on a line, each within a
//! slack of its exact place, and what moving them costs.

use std::collections::BTreeMap;

/// The weights of the ranges, in order, and the length of the line.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Tick {
    pub weights: Vec<u64>,
    pub length: u64,
}

/// How the ends are placed at each tick. The last end is always the length
/// of the line.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Rule {
    /// Afresh: every end at the whole place nearest its exact place, a half
    /// going up.
    Afresh,
    /// An end stays while it is within `slack` slots of its exact place.
    /// Outside, it goes to the nearest place that is within.
    Hold { slack: u64 },
    /// An end stays while it is within `slack` slots of its exact place.
    /// Outside, it goes to the whole place nearest its exact place.
    Recentre { slack: u64 },
}

/// The running sums of the weights and their total. None when there are no
/// weights or the total is zero or does not fit.
fn sums(weights: &[u64]) -> Option<(Vec<u64>, u64)> {
    let mut sum = 0u64;
    let mut running = Vec::with_capacity(weights.len());
    for &weight in weights {
        sum = sum.checked_add(weight)?;
        running.push(sum);
    }
    (sum > 0).then_some((running, sum))
}

/// The whole place nearest `length * part / total`, a half going up.
fn nearest(length: u64, part: u64, total: u64) -> u64 {
    let exact = u128::from(length) * u128::from(part);
    let total = u128::from(total);
    let up = 2 * (exact % total) >= total;
    (exact / total) as u64 + u64::from(up)
}

/// The first and the last whole place on the line within `slack` slots of
/// `length * part / total`.
fn band(length: u64, part: u64, total: u64, slack: u64) -> (u64, u64) {
    let exact = u128::from(length) * u128::from(part);
    let total = u128::from(total);
    let reach = u128::from(slack) * total;
    let low = exact.saturating_sub(reach).div_ceil(total) as u64;
    let high = exact
        .checked_add(reach)
        .map_or(length, |sum| (sum / total).min(u128::from(length)) as u64);
    (low, high)
}

/// The first and the last place each end may take at `tick`: within `slack`
/// slots of its exact place and on the line, the last end at the length.
/// None when the weights are refused or `slack` is zero.
pub fn bands(tick: &Tick, slack: u64) -> Option<Vec<(u64, u64)>> {
    let (running, total) = sums(&tick.weights)?;
    if slack == 0 {
        return None;
    }
    let mut bands: Vec<(u64, u64)> = running
        .iter()
        .map(|&part| band(tick.length, part, total, slack))
        .collect();
    *bands.last_mut()? = (tick.length, tick.length);
    Some(bands)
}

/// The ends `rule` places at `tick` when `held` are the ends before it.
/// None when the weights are empty, sum to zero or do not fit, `held` has
/// another length, or a slack is zero.
pub fn place(rule: Rule, held: &[u64], tick: &Tick) -> Option<Vec<u64>> {
    let (running, total) = sums(&tick.weights)?;
    if held.len() != running.len() {
        return None;
    }
    let near = |&part| nearest(tick.length, part, total);
    Some(match rule {
        Rule::Afresh => running.iter().map(near).collect(),
        Rule::Hold { slack } => {
            let bands = bands(tick, slack)?;
            let kept = |(&end, &(low, high)): (&u64, &(u64, u64))| end.clamp(low, high);
            held.iter().zip(&bands).map(kept).collect()
        }
        Rule::Recentre { slack } => {
            let bands = bands(tick, slack)?;
            let places = held.iter().zip(&bands).zip(&running);
            places
                .map(|((&end, &(low, high)), part)| {
                    if (low..=high).contains(&end) {
                        end
                    } else {
                        near(part)
                    }
                })
                .collect()
        }
    })
}

/// Whether no end is before the end ahead of it.
pub fn ordered(ends: &[u64]) -> bool {
    ends.windows(2).all(|pair| pair[0] <= pair[1])
}

/// Slots every end moved across, summed over the ends.
pub fn shift(from: &[u64], to: &[u64]) -> u128 {
    let moved = |(&a, &b): (&u64, &u64)| u128::from(a.abs_diff(b));
    from.iter().zip(to).map(moved).sum()
}

/// For two ordered partitions with the same range labels, count the common
/// slots outside the overlap of their old and new ranges of the same label.
pub fn changed(from: &[u64], to: &[u64]) -> u64 {
    debug_assert!(ordered(from) && ordered(to) && from.len() == to.len());
    let mut unchanged = 0;
    let (mut old_start, mut new_start) = (0, 0);
    for (&old_end, &new_end) in from.iter().zip(to) {
        unchanged += old_end
            .min(new_end)
            .saturating_sub(old_start.max(new_start));
        (old_start, new_start) = (old_end, new_end);
    }
    old_start.min(new_start) - unchanged
}

/// For the ranges `ends` cut, the most whole slots any range is from its
/// exact share of the line, and the whole slots all are from theirs
/// together. None for invalid weights or ends that do not partition the line.
pub fn apart(ends: &[u64], tick: &Tick) -> Option<(u64, u128)> {
    let total = tick
        .weights
        .iter()
        .copied()
        .try_fold(0u64, u64::checked_add)?;
    if total == 0 || ends.len() != tick.weights.len() || ends.last() != Some(&tick.length) {
        return None;
    }
    let (total, length) = (u128::from(total), u128::from(tick.length));
    let (mut before, mut most, mut all) = (0u64, 0u64, 0u128);
    for (&end, &weight) in ends.iter().zip(&tick.weights) {
        let share = length * u128::from(weight);
        let size = u128::from(end.checked_sub(before)?) * total;
        let off = size.abs_diff(share) / total;
        before = end;
        most = most.max(off as u64); // Both the range and its share fit on the line.
        all += off;
    }
    Some((most, all))
}

/// What one rule did over a run of ticks.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Run {
    /// Slots the ends moved across.
    pub shift: u128,
    /// Common slots whose owner changed, on transitions between ordered partitions.
    pub changed: u128,
    /// The most whole slots any ordered range was from its exact share.
    pub furthest: u64,
    /// Whole slots the ranges were from their exact shares, summed over the
    /// ranges and ticks with ordered ends.
    pub adrift: u128,
    /// Ticks at which some end was before the end ahead of it.
    pub crossed: u64,
    /// Transitions omitted from `changed` because either end list was crossed.
    pub omitted: usize,
}

/// Replay `ticks` from the ends `start`.
pub fn replay(rule: Rule, start: &[u64], ticks: &[Tick]) -> Option<Run> {
    let mut held = start.to_vec();
    let mut run = Run::default();
    let mut previous_ordered = ordered(start);
    for tick in ticks {
        let ends = place(rule, &held, tick)?;
        run.shift += shift(&held, &ends);
        let current_ordered = ordered(&ends);
        if previous_ordered && current_ordered {
            run.changed += u128::from(changed(&held, &ends));
        } else {
            run.omitted += 1;
        }
        if current_ordered {
            let (most, all) = apart(&ends, tick)?;
            run.furthest = run.furthest.max(most);
            run.adrift += all;
        } else {
            run.crossed += 1;
        }
        previous_ordered = current_ordered;
        held = ends;
    }
    Some(run)
}

/// Every list of ends in order, each within its band.
fn lists(bands: &[(u64, u64)]) -> Vec<Vec<u64>> {
    let mut lists = vec![Vec::new()];
    for &(low, high) in bands {
        let longer = |list: &Vec<u64>| {
            let from = list.last().map_or(low, |&last| last.max(low));
            let with = move |end| [list.as_slice(), &[end]].concat();
            (from..=high).map(with).collect::<Vec<_>>()
        };
        lists = lists.iter().flat_map(longer).collect();
    }
    lists
}

/// The least total `cost` of any schedule of ordered ends from `start`,
/// each end within `slack` slots of its exact place at every tick, found by
/// trying every list of ends at every tick. For small cases only.
pub fn least(
    start: &[u64],
    ticks: &[Tick],
    slack: u64,
    cost: impl Fn(&[u64], &[u64]) -> u128,
) -> Option<u128> {
    let mut best = BTreeMap::from([(start.to_vec(), 0u128)]);
    for tick in ticks {
        let reach = |ends: Vec<u64>| {
            let via = |(held, &spent): (&Vec<u64>, &u128)| spent + cost(held, &ends);
            best.iter().map(via).min().map(|spent| (ends, spent))
        };
        best = lists(&bands(tick, slack)?)
            .into_iter()
            .filter_map(reach)
            .collect();
    }
    best.into_values().min()
}
