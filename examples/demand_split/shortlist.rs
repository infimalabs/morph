//! Which few methods could have issued every split the shared Count selector
//! issued on a prefix, and what restricting Count to them changes later.
//!
//! Representation: the full split is among the shortlist's offers.
//! Reproduction: the shortlist's own choice is that split.
use super::{Case, Contest, Desk, HORIZONS, METHODS, Rule, served};

type Mask = u32;
const ALL: Mask = (1 << METHODS) - 1;
const _: () = assert!(METHODS < Mask::BITS as usize);

/// Every method whose whole units equal those of `chosen`, from the same offers.
fn offering(contest: &Contest, chosen: usize) -> Mask {
    let units = &contest.candidates[chosen].units;
    let same = contest.candidates.iter().map(|c| c.units == *units);
    same.enumerate()
        .fold(0, |mask, (i, same)| mask | Mask::from(same) << i)
}

/// For two sets of one size: whether `a` lists earlier columns first.
fn earlier(a: Mask, b: Mask) -> bool {
    let differ = a ^ b;
    a & differ & differ.wrapping_neg() != 0
}

/// The smallest set of methods meeting every mask, preferring earlier
/// columns among sets of one size, as Count breaks ties. A set misses a mask
/// exactly when the mask lies inside its complement, so mark every superset
/// of each mask once rather than test each set against every tick.
fn smallest(masks: &[Mask]) -> Mask {
    let mut inside = vec![false; 1 << METHODS];
    for &mask in masks {
        inside[mask as usize] = true;
    }
    for bit in 0..METHODS {
        for set in 0..inside.len() {
            if set >> bit & 1 == 1 && inside[set ^ 1 << bit] {
                inside[set] = true;
            }
        }
    }
    let mut best = ALL;
    for set in (0..=ALL).filter(|&set| !inside[(ALL ^ set) as usize]) {
        let (size, least) = (set.count_ones(), best.count_ones());
        if size < least || size == least && earlier(set, best) {
            best = set;
        }
    }
    best
}

fn members(set: Mask) -> impl Iterator<Item = usize> {
    (0..METHODS).filter(move |&i| set >> i & 1 == 1)
}

fn name(method: usize) -> String {
    let delays = METHODS / 2;
    match method {
        m if m < delays => format!("repeat {}", m + 1),
        m if m < 2 * delays => format!("line {}", m - delays + 1),
        _ => "recurrence".into(),
    }
}

/// Count restricted to `set`: least windowed miss, earlier column on ties.
fn restricted(contest: &Contest, set: Mask) -> usize {
    let miss = |i: usize| contest.candidates[i].recent.miss;
    members(set)
        .reduce(|best, i| if miss(i) < miss(best) { i } else { best })
        .expect("a nonempty shortlist")
}

/// One shortlisted method, why it is needed, and where.
struct Witness {
    method: usize,
    /// Some prefix split came from this method alone, so any set needs it.
    forced: bool,
    /// The first prefix tick on which no other member offered Count's split.
    tick: usize,
    units: Vec<u64>,
}

#[derive(Debug, Default, PartialEq, Eq)]
struct Later {
    ticks: usize,
    /// The shortlist chose Count's split.
    reproduced: usize,
    /// A member offered Count's split, but the shortlist chose another.
    disagreed: usize,
    /// No member offered Count's split.
    unavailable: usize,
    /// Ticks with different service, among disagreed and unavailable.
    service: [usize; 2],
    gained: u128,
    lost: u128,
    count: u128,
    last: u128,
    /// Later ticks, counted from the cut.
    first_split: Option<usize>,
    first_unavailable: Option<usize>,
}

struct Trial {
    masks: Vec<Mask>,
    set: Mask,
    witnesses: Vec<Witness>,
    later: Later,
}

/// Run Count over `rows`, freeze the smallest set offering each of its
/// splits before `cut`, then compare it with Count and the last tick.
fn trial(rows: &[Vec<u64>], cut: usize, budget: u64) -> Trial {
    assert!(cut > 0, "a shortlist needs a prefix");
    let queues = rows[0].len();
    let mut forecast = Desk::new(Rule::Forecast, queues, HORIZONS[0]);
    let mut last = Desk::new(Rule::Last, queues, HORIZONS[0]);
    let mut contest = Contest::new(queues, HORIZONS[0]);
    let (prefix, rest) = rows.split_at(cut);
    let mut masks = Vec::with_capacity(cut);
    let mut issued = Vec::with_capacity(cut);
    let mut receive = |contest: &mut Contest, forecast: &mut Desk, row: &[u64]| {
        contest.receive(row);
        forecast.receive(row);
        let units = last.issue(budget);
        last.receive(row);
        units
    };
    for row in prefix {
        let [count, _] = contest.issue(&forecast.readers, budget);
        masks.push(offering(&contest, count));
        issued.push(contest.candidates[count].units.clone());
        receive(&mut contest, &mut forecast, row);
    }
    let set = smallest(&masks);
    let witnesses = members(set)
        .map(|method| {
            let tick = masks
                .iter()
                .position(|&mask| mask & set == 1 << method)
                .expect("a smallest set needs every member");
            Witness {
                method,
                forced: masks.contains(&(1 << method)),
                tick,
                units: issued[tick].clone(),
            }
        })
        .collect();
    let mut later = Later::default();
    for (tick, row) in rest.iter().enumerate() {
        let [count, _] = contest.issue(&forecast.readers, budget);
        let mine = restricted(&contest, set);
        let units = |i: usize| &contest.candidates[i].units;
        let (full, own) = (served(units(count), row), served(units(mine), row));
        later.ticks += 1;
        later.count += u128::from(full);
        later.gained += u128::from(own.saturating_sub(full));
        later.lost += u128::from(full.saturating_sub(own));
        if units(mine) == units(count) {
            later.reproduced += 1;
        } else {
            let offered = offering(&contest, count) & set != 0;
            later.first_split.get_or_insert(tick);
            if offered {
                later.disagreed += 1;
            } else {
                later.unavailable += 1;
                later.first_unavailable.get_or_insert(tick);
            }
            later.service[usize::from(!offered)] += usize::from(own != full);
        }
        let units = receive(&mut contest, &mut forecast, row);
        later.last += u128::from(served(&units, row));
    }
    Trial {
        masks,
        set,
        witnesses,
        later,
    }
}

fn show(title: &str, rows: &[Vec<u64>], budget: u64) {
    let cut = rows.len() / 2;
    let Trial {
        masks,
        set,
        witnesses,
        later,
    } = trial(rows, cut, budget);
    let mut distinct = masks.clone();
    distinct.sort_unstable();
    distinct.dedup();
    let names: Vec<String> = members(set).map(name).collect();
    println!(
        "Shortlist: {title}, {budget} units, frozen at {cut} of {}: {names:?}, smallest of {} distinct masks",
        rows.len(),
        distinct.len()
    );
    for w in &witnesses {
        let forced = if w.forced { ", forced" } else { "" };
        println!(
            "  {}{forced}: the only member offering tick {}'s split {:?}",
            name(w.method),
            w.tick,
            w.units
        );
    }
    let first = |tick: Option<usize>| tick.map_or("none".into(), |t| (cut + t).to_string());
    let frozen = later.count + later.gained - later.lost;
    println!(
        "  later {} ticks: reproduced {}, offered but not chosen {} ({} served differently), \
         not offered {} ({} served differently)",
        later.ticks,
        later.reproduced,
        later.disagreed,
        later.service[0],
        later.unavailable,
        later.service[1]
    );
    println!(
        "  jobs: Count {}, shortlist {frozen} (+{} −{}), last tick {}; first other split {}, first unavailable {}",
        later.count,
        later.gained,
        later.lost,
        later.last,
        first(later.first_split),
        first(later.first_unavailable)
    );
}

pub(super) fn study(cases: &[Case], week: &[Vec<u64>]) {
    show("recorded week", week, 15);
    show("constant", &vec![vec![5, 4, 3]; 240], 12);
    let exchanged = cases.iter().find(|c| c.name == "exchanged").unwrap();
    show("exchanged", &exchanged.ticks, 12);
}

#[cfg(test)]
mod tests {
    use super::super::cases;
    use super::*;

    fn case(name: &str) -> Vec<Vec<u64>> {
        cases().into_iter().find(|c| c.name == name).unwrap().ticks
    }

    // Every set of `size` methods in lexicographic order of its columns.
    fn naive(masks: &[Mask]) -> Vec<usize> {
        for size in 0..=METHODS as u32 {
            let mut sets: Vec<Vec<usize>> = (0..=ALL)
                .filter(|set| set.count_ones() == size)
                .filter(|set| masks.iter().all(|mask| mask & set != 0))
                .map(|set| members(set).collect())
                .collect();
            sets.sort();
            if let Some(first) = sets.into_iter().next() {
                return first;
            }
        }
        unreachable!("every method meets every nonempty mask")
    }

    #[test]
    fn the_smallest_set_matches_an_exhaustive_search_through_ties() {
        let bits = |methods: &[usize]| methods.iter().fold(0, |m, &i| m | 1 << i);
        let lists: [&[&[usize]]; 4] = [
            // Two methods always agree: the earlier one is enough.
            &[&[0, 1], &[0, 1]],
            // Any two of three: the earliest pair.
            &[&[1, 2], &[2, 3], &[1, 3]],
            // A forced member beside a three-way choice of pairs.
            &[&[3], &[4, 5], &[5, 6], &[4, 6], &[16, 3]],
            // A forced member, then a middle column before the last.
            &[&[2, 16], &[5, 16], &[2], &[5, 16]],
        ];
        for list in lists {
            let masks: Vec<Mask> = list.iter().map(|m| bits(m)).collect();
            assert_eq!(members(smallest(&masks)).collect::<Vec<_>>(), naive(&masks));
        }
        // A prefix with ties on a real feed: sparse bursts.
        let found = trial(&case("sparse"), 120, 12);
        assert!(found.masks.iter().any(|m| m.count_ones() > 1));
        assert_eq!(members(found.set).collect::<Vec<_>>(), naive(&found.masks));
        for w in &found.witnesses {
            assert_eq!(found.masks[w.tick] & found.set, 1 << w.method);
        }
    }

    #[test]
    fn later_receipts_cannot_change_the_shortlist() {
        let mut rows = case("exchanged");
        let before = trial(&rows, 120, 12);
        for row in &mut rows[120..] {
            row.rotate_left(1);
        }
        let after = trial(&rows, 120, 12);
        assert_eq!((before.masks, before.set), (after.masks, after.set));
        assert_ne!(before.later, after.later);
    }
}
