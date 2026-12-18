use super::replay::{deadline_miss, dispatch_waiting, roundtrip};
use super::*;

fn key(id: usize, incident: usize) -> Stamp {
    Stamp {
        id,
        epoch: 2,
        incident,
    }
}

#[test]
fn headroom_caps_outstanding_attempts_until_real_evidence() {
    let mut bounded = Ledger::default();
    let mut aggressive = Ledger::default();
    let stamp = |id| key(id, id);
    let probe = |desk: &mut Ledger, id, policy, cap, permitted| {
        desk.issue(stamp(id), false, policy, cap, permitted, || Some(true))
    };
    assert_eq!(
        probe(&mut bounded, 0, Policy::Bounded, LIMIT - 1, true),
        Choice::NoHeadroom
    );
    assert_eq!(
        probe(&mut bounded, 0, Policy::Bounded, LIMIT, true),
        Choice::Bought(true)
    );
    assert_eq!(bounded.upper(), LIMIT);
    assert_eq!(
        probe(&mut bounded, 1, Policy::Bounded, LIMIT, true),
        Choice::NoHeadroom
    );
    for id in [0, 1] {
        assert_eq!(
            probe(&mut aggressive, id, Policy::Unbounded, LIMIT, true),
            Choice::Bought(true)
        );
    }
    assert_eq!(aggressive.upper(), 2 * LIMIT);
    assert_eq!(
        probe(&mut bounded, 2, Policy::Bounded, LIMIT, false),
        Choice::NoCapacity
    );
    assert!(!bounded.settle(
        Stamp {
            epoch: 1,
            ..stamp(0)
        },
        true
    ));
    bounded = roundtrip(bounded);
    assert_eq!(bounded.upper(), LIMIT);
    assert!(bounded.settle(stamp(0), true));
    assert!(!bounded.settle(stamp(0), false));
    assert_eq!(bounded.settled, -5);
    assert_eq!(
        probe(&mut bounded, 3, Policy::Bounded, LIMIT, true),
        Choice::Bought(true)
    );
    assert_eq!(bounded.upper(), 6);
    assert_eq!(bounded.pending.keys().copied().collect::<Vec<_>>(), [3]);
}

// Reference computes absolute bills for every admitted assignment instead of
// summing stored two-entry excess vectors. None in known leaves both worlds.
fn brute(rows: &[(usize, bool, bool)], known: [Option<bool>; 3]) -> i64 {
    (0..8usize)
        .map(|bits| [0, 1, 2].map(|i| bits & (1 << i) != 0))
        .filter(|world| {
            known
                .iter()
                .zip(world)
                .all(|(label, truth)| label.is_none_or(|value| value == *truth))
        })
        .map(|world| {
            rows.iter()
                .map(|&(key, base, action)| {
                    let y = world[key];
                    let base_charge = i64::from(base) + if base == y { 0 } else { 8 };
                    let experiment = 1
                        + i64::from(action != base)
                        + i64::from(action)
                        + if action == y { 0 } else { 8 };
                    experiment - base_charge
                })
                .sum()
        })
        .max()
        .unwrap()
}

#[test]
fn headroom_matches_all_prefixes_of_tiny_admissible_worlds() {
    for share in [false, true] {
        for bits in 0..8usize {
            let actual = [0, 1, 2].map(|i| bits & (1 << i) != 0);
            let mut desk = Ledger::default();
            let mut rows = Vec::new();
            let mut known = [None; 3];
            for (id, proposed) in [true, false, true].into_iter().enumerate() {
                let baseline = !proposed;
                let group = if share { id / 2 } else { id };
                let stamp = key(id, group);
                let offered_upper = [baseline, proposed]
                    .map(|action| {
                        rows.push((group, baseline, action));
                        let upper = brute(&rows, known);
                        rows.pop();
                        upper
                    })
                    .into_iter()
                    .max()
                    .unwrap();
                assert_eq!(offered_upper, desk.quote(group, baseline));
                assert_eq!(
                    desk.issue(
                        stamp,
                        baseline,
                        Policy::Bounded,
                        offered_upper - 1,
                        true,
                        || Some(proposed)
                    ),
                    Choice::NoHeadroom
                );
                assert_eq!(
                    desk.issue(
                        stamp,
                        baseline,
                        Policy::Bounded,
                        offered_upper,
                        true,
                        || Some(proposed)
                    ),
                    Choice::Bought(proposed)
                );
                rows.push((group, baseline, proposed));
                assert_eq!(desk.upper(), brute(&rows, known));
            }
            // Reverse delivery of two actual audits; request 1 never settles.
            for id in [2, 0] {
                let group = if share { id / 2 } else { id };
                assert!(desk.settle(key(id, group), actual[group]));
                known[group] = Some(actual[group]);
                assert_eq!(desk.upper(), brute(&rows, known));
            }
            assert_eq!(desk.pending.len(), 1);
        }
    }
}

#[test]
fn headroom_only_cancels_opposing_risks_with_a_shared_truth() {
    let simulate = |second| {
        let mut desk = Ledger::default();
        for (id, group, baseline) in [(0, 0, false), (1, second, true)] {
            desk.issue(
                key(id, group),
                baseline,
                Policy::Unbounded,
                LIMIT,
                true,
                || Some(!baseline),
            );
        }
        desk
    };
    let correlated = simulate(0);
    let free = simulate(1);
    assert_eq!(correlated.upper(), 4);
    assert_eq!(free.upper(), 20);
    assert_eq!(
        brute(
            &[(0, false, true), (1, true, false)],
            [Some(false), Some(true), None]
        ),
        20
    );
    assert_eq!(deadline_miss(dispatch_waiting(true)), 0);
    assert_eq!(deadline_miss(dispatch_waiting(false)), 1);
}
