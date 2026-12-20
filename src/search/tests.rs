use super::*;
use std::vec::Vec;

mod transfer;

fn scope(len: usize) -> Scope {
    Scope {
        view: 11,
        rule: 7,
        len,
    }
}

fn probe(values: &[usize], slot: usize) -> Probe<usize> {
    match values[slot] {
        0 => Probe::NoMatch,
        1 => Probe::Unknown,
        _ => Probe::Match(slot * 3 + 1),
    }
}

fn paused<E: core::fmt::Debug, const N: usize>(step: Step<E, N>, why: Pause) -> Cursor<N> {
    let Step::Paused(cursor, reason) = step else {
        panic!("not paused: {step:?}")
    };
    assert_eq!(reason, why);
    cursor
}

#[test]
fn every_small_prefix_agrees_with_a_literal_scan() {
    const W: usize = 5;
    for n in 0..=W {
        let inputs = scope(n);
        for mut encoded in 0..3usize.pow(n as u32) {
            let mut values = [0; W];
            for slot in &mut values[..n] {
                *slot = encoded % 3;
                encoded /= 3;
            }
            for order in [Order::First, Order::Any] {
                for budget in 0..=n + 1 {
                    let limit = budget.min(n);
                    let boundary = values[..limit]
                        .iter()
                        .position(|&v| v == 2 || (v == 1 && order == Order::First));
                    let mut visited = Vec::new();
                    let step = Cursor::<W>::new(inputs, order).inspect(inputs, budget, |i| {
                        visited.push(i);
                        probe(&values, i)
                    });
                    assert!(visited.into_iter().eq(0..boundary.map_or(limit, |i| i + 1)));
                    if let Some(slot) = boundary.filter(|&i| values[i] == 2) {
                        assert_eq!(
                            step,
                            Step::Found(Witness {
                                scope: inputs,
                                slot,
                                evidence: slot * 3 + 1
                            })
                        );
                        continue;
                    }
                    let stopped = boundary.unwrap_or(limit);
                    let deferred: Vec<_> = (0..stopped).filter(|&i| values[i] == 1).collect();
                    if stopped == n && deferred.is_empty() {
                        assert_eq!(step, Step::Absent(inputs));
                        continue;
                    }
                    let why = if stopped == n || boundary.is_some() {
                        Pause::Unknown
                    } else {
                        Pause::Budget
                    };
                    let old = paused(step, why);
                    assert_eq!(old.position(), stopped);
                    assert!(old.deferred().eq(deferred.iter().copied()));
                    // Late evidence resolves every pending test to a miss.
                    let restored = Cursor::<W>::restore(inputs, order, stopped, &deferred).unwrap();
                    let resumed = restored.recheck(inputs, n, |i| {
                        assert!(i >= stopped || deferred.contains(&i));
                        if values[i] == 2 {
                            Probe::Match(i * 3 + 1)
                        } else {
                            Probe::NoMatch
                        }
                    });
                    let answer = values[..n].iter().position(|&v| v == 2);
                    let expected = answer.map_or(Step::Absent(inputs), |slot| {
                        Step::Found(Witness {
                            scope: inputs,
                            slot,
                            evidence: slot * 3 + 1,
                        })
                    });
                    assert_eq!(resumed, expected);
                }
            }
        }
    }
}

#[test]
fn same_position_does_not_mean_same_coverage() {
    let s = scope(3);
    let no_gap = paused(
        Cursor::<1>::new(s, Order::Any).inspect::<()>(s, 2, |_| Probe::NoMatch),
        Pause::Budget,
    );
    let gap = paused(
        Cursor::<1>::new(s, Order::Any).inspect(s, 2, |i| probe(&[1, 0, 2], i)),
        Pause::Budget,
    );
    assert_eq!(no_gap.position(), gap.position());
    assert_eq!(
        no_gap.inspect(s, 1, |_| Probe::<()>::NoMatch),
        Step::Absent(s)
    );
    let missing = paused(
        gap.clone().inspect(s, 1, |_| Probe::<()>::NoMatch),
        Pause::Unknown,
    );
    assert!(missing.deferred().eq([0]));
    assert_eq!(
        gap.inspect(s, 1, |i| probe(&[1, 0, 2], i)),
        Step::Found(Witness {
            scope: s,
            slot: 2,
            evidence: 7
        })
    );
    let ordered = Cursor::<0>::new(s, Order::First).inspect(s, s.len, |i| probe(&[1, 0, 2], i));
    assert_eq!(paused(ordered, Pause::Unknown).position(), 0);
}

#[test]
fn late_evidence_can_clear_gaps_but_changed_scope_requires_restart() {
    let s = scope(4);
    let cursor = paused(
        Cursor::<1>::new(s, Order::Any).inspect::<()>(s, 4, |i| {
            assert!(i < 2);
            Probe::Unknown
        }),
        Pause::Full,
    );
    assert_eq!(cursor.position(), 1);
    assert!(cursor.deferred().eq([0]));
    let mut calls = Vec::new();
    let resumed = cursor.clone().recheck(s, 3, |i| {
        calls.push(i);
        if i == 2 {
            Probe::Match("receipt")
        } else {
            Probe::NoMatch
        }
    });
    assert_eq!(calls, [0, 1, 2]);
    assert_eq!(
        resumed,
        Step::Found(Witness {
            scope: s,
            slot: 2,
            evidence: "receipt"
        })
    );
    for changed in [
        Scope { view: 12, ..s },
        Scope { rule: 8, ..s },
        Scope { len: 3, ..s },
    ] {
        assert_eq!(
            cursor
                .clone()
                .recheck::<()>(changed, 4, |_| panic!("stale scope")),
            Step::Stale(cursor.clone())
        );
    }
    let reversed = Scope { view: 12, ..s };
    assert_eq!(
        Cursor::<0>::new(reversed, Order::First).inspect(reversed, 1, |_| Probe::Match(3)),
        Step::Found(Witness {
            scope: reversed,
            slot: 0,
            evidence: 3
        })
    );
    assert!(Cursor::<2>::restore(s, Order::Any, 2, &[1, 1]).is_none());
    assert!(Cursor::<2>::restore(s, Order::Any, 2, &[2]).is_none());
}

#[test]
fn recheck_rotation_survives_save_and_restore() {
    let s = scope(3);
    let begun = paused(
        Cursor::<3>::new(s, Order::Any).inspect::<()>(s, 3, |_| Probe::Unknown),
        Pause::Unknown,
    );
    let after = paused(
        begun.recheck::<()>(s, 1, |i| {
            assert_eq!(i, 0);
            Probe::Unknown
        }),
        Pause::Unknown,
    );
    let pending: Vec<_> = after.deferred().collect();
    let resumed = Cursor::<3>::restore(s, Order::Any, 3, &pending).unwrap();
    let mut inspected = Vec::new();
    assert_eq!(
        resumed.recheck::<()>(s, 10, |i| {
            inspected.push(i);
            Probe::NoMatch
        }),
        Step::Absent(s)
    );
    assert_eq!(inspected, [1, 2, 0]);
}

#[test]
fn indexable_billion_has_no_scan_and_empty_domain_costs_nothing() {
    let s = scope(1_000_000_001);
    let rank = crate::turn::rank(0, s.len as u64) as usize;
    assert_eq!(rank, 0);
    let found = Cursor::<0>::new(s, Order::Any).inspect(s, 1, |i| {
        assert_eq!(i, rank);
        Probe::Match(17)
    });
    assert_eq!(
        found,
        Step::Found(Witness {
            scope: s,
            slot: rank,
            evidence: 17
        })
    );
    let empty = scope(0);
    assert_eq!(
        Cursor::<0>::new(empty, Order::First).inspect::<()>(empty, 0, |_| panic!("empty")),
        Step::Absent(empty)
    );
}

fn sparse(slot: usize) -> usize {
    19 + 101 * slot
}
const LEN: usize = 17;
const BATCH: usize = 2;

fn restarted_pass(
    s: Scope,
    mut probe: impl FnMut(usize) -> Probe<usize>,
) -> Option<Witness<usize>> {
    let mut next = 0;
    loop {
        // Only the checkpoint position survives this simulated restart; this
        // pass has no unknowns. The formal gap checkpoint is exercised above.
        let opened = Cursor::<0>::restore(s, Order::First, next, &[]).unwrap();
        match opened.inspect(s, BATCH, &mut probe) {
            Step::Found(w) => return Some(w),
            Step::Absent(_) => return None,
            Step::Paused(cursor, Pause::Budget) => next = cursor.position(),
            _ => unreachable!(),
        }
    }
}

#[test]
fn count_probes_and_checkpoint_bytes_on_the_frozen_clock() {
    let s = scope(LEN);
    let target = sparse(LEN - 1);
    let mut scans = 0;
    let witness = restarted_pass(s, |i| {
        scans += 1;
        if sparse(i) == target {
            Probe::Match(target)
        } else {
            Probe::NoMatch
        }
    })
    .unwrap();
    assert_eq!(
        (witness.slot, witness.evidence, scans),
        (LEN - 1, target, LEN)
    );
    let use_again = |now| (witness.scope == now).then_some(witness.evidence);
    assert_eq!(use_again(s), Some(target));
    let invalid = Scope { rule: 8, ..s };
    assert_eq!(use_again(invalid), None);
    let mut invalidated = 0;
    assert_eq!(
        restarted_pass(invalid, |_| {
            invalidated += 1;
            Probe::NoMatch
        }),
        None
    );
    assert_eq!(invalidated, LEN);
    let reversed = Scope { view: 12, ..s };
    let mut reverse_scans = 0;
    let reopened = restarted_pass(reversed, |i| {
        reverse_scans += 1;
        assert_eq!(sparse(LEN - 1 - i), target);
        Probe::Match(target)
    })
    .unwrap();
    assert_eq!((reopened.slot, reverse_scans), (0, 1));

    let from_start = |limit| {
        let mut seen = 0;
        let answer = (0..limit).map(sparse).find(|&id| {
            seen += 1;
            id == target
        });
        (seen, answer)
    };
    let mut replayed = 0;
    let mut forgotten = 0;
    for boundary in (BATCH..LEN + BATCH).step_by(BATCH) {
        let (seen, answer) = from_start(boundary.min(LEN));
        replayed += seen;
        assert_eq!(answer, (boundary >= LEN).then_some(target));
        let (seen, answer) = from_start(BATCH);
        forgotten += seen;
        assert_eq!(answer, None);
    }
    assert_eq!(
        (replayed, forgotten, from_start(LEN)),
        (89, 18, (17, Some(target)))
    );
    std::println!(
        "probes: resume={scans} repeat=0 changed-rule={invalidated} reverse={reverse_scans} find=17 replay={replayed} forget={forgotten} (incomplete) index=0; native bytes: checkpoint={} witness={}",
        core::mem::size_of::<Cursor<0>>(),
        core::mem::size_of::<Witness<usize>>()
    );
}
