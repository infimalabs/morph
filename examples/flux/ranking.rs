//! Compare the fixed-window and switching schedules on identical input.
use super::plans::requests;
use super::throttle::{LOOKS, START, STATIONS, look};
use crate::{DAY, Pool, Week, step};

/// A rule's stations by minute, and each day's bill of the shadow pool that
/// follows it from the first minute.
pub(crate) type Shadow = (Vec<u64>, Vec<u128>);

/// The station asked for at `now`: the last one once the stream has ended.
pub(crate) fn at(asks: &[u64], now: usize) -> u64 {
    asks[now.min(asks.len() - 1)]
}

/// The cost of each day, and last of the minutes after the days until no
/// job is left, for a pool that keeps the station named for each minute.
pub(crate) fn billed(
    week: &Week,
    moving: impl Into<crate::Tariff> + Copy,
    updates: &mut usize,
    named: impl Fn(usize) -> u64,
) -> Vec<u128> {
    let days = week.jobs.len().div_ceil(DAY);
    let (mut pool, mut bills) = (Pool::default(), vec![0; days + 1]);
    for now in 0.. {
        let arriving = week.jobs.get(now).copied();
        if arriving.is_none() && pool.waiting == 0 {
            *updates += now; // One pool update per tick, including post-input drain.
            break;
        }
        let minute = step(&mut pool, named(now), week.warm, now, arriving.unwrap_or(0));
        bills[(now / DAY).min(days)] += minute.cost(moving);
    }
    bills
}

pub(crate) fn shadows(
    week: &Week,
    moving: impl Into<crate::Tariff> + Copy,
    updates: &mut usize,
) -> [Shadow; LOOKS] {
    std::array::from_fn(|rule| {
        // The starting station at the first minute, as the chooser has.
        let mut asks = Vec::with_capacity(week.jobs.len().max(1));
        asks.push(STATIONS[START]);
        asks.extend(requests(week, 1, look(rule), moving).map(|(_, spare)| spare));
        let bills = billed(week, moving, updates, |now| at(&asks, now));
        (asks, bills)
    })
}

/// The rule to follow on `day`, counted from zero: the one whose shadow
/// cost least over the days before it, all of them or only the last, and
/// the shortest lookback on a tie.
pub(crate) fn pick(shadows: &[Shadow; LOOKS], day: usize, recent: bool) -> usize {
    let from = if recent { day - 1 } else { 0 };
    let loss = |&rule: &usize| shadows[rule].1[from..day].iter().sum::<u128>();
    (0..LOOKS).min_by_key(loss).unwrap_or(0)
}

/// The bill after day one of a pool that holds the starting station
/// through day one and from then on keeps the station named.
pub(crate) fn scored(
    week: &Week,
    moving: u64,
    updates: &mut usize,
    named: impl Fn(usize) -> u64,
) -> u128 {
    let common = |now| {
        if now < DAY {
            STATIONS[START]
        } else {
            named(now)
        }
    };
    billed(week, moving, updates, common).iter().skip(1).sum()
}

/// That bill for one pool that follows on each day the rule picked for it.
/// The pool is carried; only the rule it follows changes.
pub(crate) fn following(
    week: &Week,
    moving: u64,
    shadows: &[Shadow; LOOKS],
    picks: &[usize],
    updates: &mut usize,
) -> u128 {
    scored(week, moving, updates, |now| {
        let day = (now / DAY).min(picks.len());
        let rule = day.checked_sub(1).and_then(|before| picks.get(before));
        rule.map_or(STATIONS[START], |&rule| at(&shadows[rule].0, now))
    })
}

/// What the shadows of the rules picked cost on the days they were picked
/// for; the minutes after the days are the last pick's.
pub(crate) fn shadowed(shadows: &[Shadow; LOOKS], picks: &[usize]) -> u128 {
    let slots = 1..=picks.len() + 1;
    let cost = |slot: usize| {
        let rule = picks.get((slot - 1).min(picks.len().saturating_sub(1)));
        rule.map_or(0, |&rule| shadows[rule].1[slot])
    };
    slots.map(cost).sum()
}

/// One warm-up and price.
pub(crate) struct Case {
    /// Actual pool updates for this price; station histories built once per warm-up are separate.
    pub(crate) updates: usize,
    /// The rule followed on each day after the first.
    pub(crate) picks: Vec<usize>,
    pub(crate) chosen: u128,
    pub(crate) shadow: u128,
    /// As `chosen`, picking on the last completed day alone.
    pub(crate) recent: u128,
    /// Each rule kept from day two on.
    pub(crate) rules: [u128; LOOKS],
    /// Each station held from day two on.
    pub(crate) stations: [u128; STATIONS.len()],
    /// The station that cost least held through day one.
    pub(crate) first: usize,
}

/// Compare the deployed chooser, each of its possible lookbacks alone, and
/// every fixed station. Carry the same day-one plant into each scored arm.
pub(crate) fn matched(
    week: &Week,
    moving: u64,
    shadows: &[Shadow; LOOKS],
    picks: &[usize],
    updates: &mut usize,
) -> (u128, [u128; LOOKS], [u128; STATIONS.len()]) {
    let chosen = following(week, moving, shadows, picks, updates);
    let rules =
        std::array::from_fn(|i| scored(week, moving, updates, |now| at(&shadows[i].0, now)));
    let stations = STATIONS.map(|spare| scored(week, moving, updates, |_| spare));
    (chosen, rules, stations)
}

pub(crate) fn case(week: &Week, moving: u64) -> Case {
    let days = week.jobs.len().div_ceil(DAY);
    let mut updates = 0;
    let shadows = shadows(week, moving, &mut updates);
    let picked = |recent| -> Vec<usize> {
        let days = 1..days;
        days.map(|day| pick(&shadows, day, recent)).collect()
    };
    let (picks, recent) = (picked(false), picked(true));
    let day_one = |&at: &usize| week.span(STATIONS[at], 0, DAY, moving);
    let (chosen, rules, stations) = matched(week, moving, &shadows, &picks, &mut updates);
    Case {
        chosen,
        shadow: shadowed(&shadows, &picks),
        recent: following(week, moving, &shadows, &recent, &mut updates),
        rules,
        stations,
        first: (0..STATIONS.len()).min_by_key(day_one).unwrap_or(START),
        updates,
        picks,
    }
}

/// The least of the bills and where it is, the first on a tie.
pub(crate) fn least<const N: usize>(bills: [u128; N]) -> (usize, u128) {
    let at = (0..N).min_by_key(|&at| bills[at]).unwrap_or(0);
    (at, bills.get(at).copied().unwrap_or(0))
}

/// Cases in which the first bill is less than, the same as and more than
/// the second.
pub(crate) fn tally(pairs: impl Iterator<Item = (u128, u128)>) -> [u32; 3] {
    let mut counts = [0; 3];
    pairs.for_each(|(mine, other)| counts[(mine.cmp(&other) as i8 + 1) as usize] += 1);
    counts
}
