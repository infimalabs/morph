//! Restore counts through supply alone, checking mathematical turns before installation.
use super::{Owner, install, pair, repair};
use std::collections::{HashMap, VecDeque};

fn floor(owner: &Owner) -> u64 {
    owner.min.max(owner.locked)
}

// Once a suffix reaches its target by rising (falling), the prefix is
// full (empty). No need to replay a repair to plan the next reversal.
fn turns<const N: usize>(owners: &[Owner; N], target: [u64; N]) -> Vec<u128> {
    let mut low = owners.iter().map(|o| u128::from(floor(o))).sum::<u128>();
    let mut high = owners.iter().map(|o| u128::from(o.max)).sum::<u128>();
    let mut full = None;
    let mut tape = Vec::new();
    for (o, want) in owners.iter().zip(target).rev() {
        let have = match full {
            None => o.assigned,
            Some(true) => o.max,
            Some(false) => floor(o),
        };
        low = low - u128::from(floor(o)) + u128::from(want);
        high = high - u128::from(o.max) + u128::from(want);
        if want != have {
            full = Some(want > have);
            tape.push(if want > have { high } else { low });
        }
    }
    tape
}

// Independent physical step: find the first owner that can take the change.
fn step<const N: usize>(
    owners: &[Owner; N],
    mut counts: [u64; N],
    issue: bool,
) -> Option<[u64; N]> {
    for (count, o) in counts.iter_mut().zip(owners) {
        if issue && *count < o.max {
            *count += 1;
            return Some(counts);
        }
        if !issue && *count > floor(o) {
            *count -= 1;
            return Some(counts);
        }
    }
    None
}

fn distances<const N: usize>(
    owners: &[Owner; N],
    band: std::ops::RangeInclusive<u64>,
) -> HashMap<[u64; N], u64> {
    let start = owners.map(|o| o.assigned);
    let mut distance = HashMap::from([(start, 0)]);
    let mut queue = VecDeque::from([start]);
    while let Some(here) = queue.pop_front() {
        let cost = distance[&here] + 1;
        for issue in [true, false] {
            if let Some(next) = step(owners, here, issue)
                && band.contains(&next.iter().sum())
                && let std::collections::hash_map::Entry::Vacant(entry) = distance.entry(next)
            {
                entry.insert(cost);
                queue.push_back(next);
            }
        }
    }
    distance
}

fn execute<const N: usize>(mut owners: [Owner; N], tape: &[u128], target: [u64; N]) -> [u64; 2] {
    let mut batch = owners;
    let mut counts = owners.map(|o| o.assigned);
    let mut total = counts.iter().sum::<u64>();
    let mut issues = 0;
    let mut retirements = 0;
    for &next in tape {
        let next = u64::try_from(next).unwrap();
        assert_ne!(total, next);
        while total != next {
            counts = step(&owners, counts, total < next).unwrap();
            if total < next {
                issues += 1;
                total += 1;
            } else {
                retirements += 1;
                total -= 1;
            }
            // install checks the actual repair bill with zero transfers authorized.
            assert_eq!(install(&mut owners, total), counts);
        }
        assert_eq!(install(&mut batch, next), counts);
    }
    assert_eq!(counts, target);
    assert_eq!(issues, retirements);
    [issues, retirements]
}

#[test]
fn restore_by_supply_matches_shortest_walk_in_every_band() {
    // Every ordered four-owner box of widths 0, 1 or 2; one binding lock,
    // one binding minimum. Enumerate targets independently of reachability.
    for code in 0..3u64.pow(4) {
        let widths: [u64; 4] = std::array::from_fn(|i| code / 3u64.pow(i as u32) % 3);
        let floors = [1, 0, 1, 0];
        let bottom = floors.iter().sum::<u64>();
        let top = bottom + widths.iter().sum::<u64>();
        let mut by_total = vec![Vec::new(); (top + 1) as usize];
        for mut index in 0..widths.map(|w| w + 1).iter().product::<u64>() {
            let counts: [u64; 4] = std::array::from_fn(|i| {
                let radix = widths[i] + 1;
                let digit = index % radix;
                index /= radix;
                floors[i] + digit
            });
            by_total[counts.iter().sum::<u64>() as usize].push(counts);
        }
        for (total, states) in by_total.iter().enumerate() {
            let total = total as u64;
            for &start in states {
                let owners = std::array::from_fn::<_, 4, _>(|i| Owner {
                    assigned: start[i],
                    locked: u64::from(i == 0),
                    min: u64::from(i == 2),
                    max: floors[i] + widths[i],
                });
                let plans: Vec<_> = states
                    .iter()
                    .map(|&target| {
                        let tape = turns(&owners, target);
                        let [up, down] = execute(owners, &tape, target);
                        (target, tape, up + down)
                    })
                    .collect();
                for lo in bottom..=total {
                    for hi in total..=top {
                        let band = lo..=hi;
                        let shortest = distances(&owners, band.clone());
                        for (target, tape, length) in &plans {
                            let fits = tape
                                .iter()
                                .all(|&t| u64::try_from(t).is_ok_and(|t| band.contains(&t)));
                            assert_eq!(
                                fits.then_some(length),
                                shortest.get(target),
                                "widths={widths:?} {start:?} -> {target:?}, {band:?}, {tape:?}"
                            );
                        }
                    }
                }
            }
        }
    }
}

#[test]
fn restore_by_supply_can_cost_more_than_a_transfer() {
    let mut owners = pair([0, 2], 2);
    for _ in 0..2 {
        install(&mut owners, 1);
        assert_eq!(install(&mut owners, 2), [1, 1]);
    }
    let target = [0, 2];
    let tape = turns(&owners, target);
    assert_eq!(tape, [4, 2]);
    assert_eq!(execute(owners, &tape, target), [2, 2]);
    let fixed = std::array::from_fn::<_, 2, _>(|i| Owner {
        min: target[i],
        max: target[i],
        ..owners[i]
    });
    assert_eq!(repair(&fixed, 2, 1, None), Ok(1));
    assert!(turns(&owners, [1, 1]).is_empty());

    // Smallest nontrivial box: even permission to retire cannot replace
    // the missing peak. Conversely, a floor on supply can forbid the undo.
    let left = pair([1, 0], 1);
    let right = pair([0, 1], 1);
    assert_eq!(turns(&left, [0, 1]), [2, 1]);
    assert!(!distances(&left, 0..=1).contains_key(&[0, 1]));
    assert_eq!(turns(&right, [1, 0]), [0, 1]);
    assert!(!distances(&right, 1..=2).contains_key(&[1, 0]));
}

#[test]
fn restore_by_supply_refuses_a_turn_above_the_word_limit() {
    let target = [0, 1];
    let cap = u64::MAX;
    let mut owners = pair([1, 0], cap);
    owners[1].max = 1;

    let too_wide = turns(&owners, target);
    assert_eq!(too_wide, [u128::from(cap) + 1, 1]);
    assert!(u64::try_from(too_wide[0]).is_err());

    // Even issuing to the largest legal total never touches owner two.
    let mut at_limit = owners;
    assert_eq!(install(&mut at_limit, cap), [cap, 0]);
    assert_eq!(install(&mut at_limit, 1), [1, 0]);

    // One less unit of prefix capacity puts the required turn exactly at the limit.
    owners[0].max -= 1;
    let tape = turns(&owners, target);
    assert_eq!(tape, [u128::from(cap), 1]);
    assert_eq!(
        install(&mut owners, tape[0].try_into().unwrap()),
        [cap - 1, 1]
    );
    assert_eq!(install(&mut owners, tape[1].try_into().unwrap()), target);
}
