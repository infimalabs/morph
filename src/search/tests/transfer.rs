use super::*;
use std::vec::Vec;

fn next_view(from: Scope, len: usize) -> Scope {
    Scope {
        view: from.view + 1,
        len,
        ..from
    }
}

#[test]
fn suffix_edits_match_literal_coverage_across_successive_views() {
    const SLOTS: usize = 6;
    const FRONTIER: usize = SLOTS - 1;
    let a = scope(SLOTS);
    for order in [Order::First, Order::Any] {
        let patterns = if order == Order::First {
            1
        } else {
            1 << FRONTIER
        };
        for pattern in 0..patterns {
            let unknown = |i| pattern & (1 << i) != 0;
            let first = paused(
                Cursor::<FRONTIER>::new(a, order).inspect::<()>(a, FRONTIER, |i| {
                    if unknown(i) {
                        Probe::Unknown
                    } else {
                        Probe::NoMatch
                    }
                }),
                Pause::Budget,
            );
            let mut queue: Vec<_> = (0..FRONTIER).filter(|&i| unknown(i)).collect();
            if !queue.is_empty() {
                queue.rotate_left(1);
            }
            let first = if queue.is_empty() {
                first
            } else {
                paused(first.recheck::<()>(a, 1, |_| Probe::Unknown), Pause::Budget)
            };
            for middle_len in 0..=SLOTS + 1 {
                let b = next_view(a, middle_len);
                for prefix in 0..=a.len.min(b.len) {
                    let mut moved = first.clone();
                    moved
                        .transfer(UnchangedPrefix {
                            from: a,
                            to: b,
                            order,
                            len: prefix,
                        })
                        .unwrap();
                    assert_eq!(moved.position(), FRONTIER.min(prefix));
                    let c = next_view(b, SLOTS);
                    for cut in 0..=b.len.min(c.len) {
                        let mut final_view = moved.clone();
                        final_view
                            .transfer(UnchangedPrefix {
                                from: b,
                                to: c,
                                order,
                                len: cut,
                            })
                            .unwrap();
                        let retained = FRONTIER.min(prefix).min(cut);
                        let gap_order: Vec<_> =
                            queue.iter().copied().filter(|&i| i < retained).collect();
                        assert_eq!(final_view.position(), retained);
                        assert!(final_view.deferred().eq(gap_order.iter().copied()));
                        let mut rejected = [false; SLOTS];
                        for (i, cell) in rejected[..retained].iter_mut().enumerate() {
                            *cell = !unknown(i);
                        }
                        let outstanding: Vec<_> =
                            gap_order.iter().copied().chain(retained..c.len).collect();
                        for target in 0..=c.len {
                            // An earlier definitive rejection cannot turn into a witness.
                            let eligible = |i: usize| i == target && !rejected[i];
                            let mut observed = Vec::new();
                            let result = final_view.clone().recheck(c, c.len, |i| {
                                observed.push(i);
                                if eligible(i) {
                                    Probe::Match(i)
                                } else {
                                    Probe::NoMatch
                                }
                            });
                            let end = outstanding
                                .iter()
                                .position(|&i| eligible(i))
                                .map_or(outstanding.len(), |i| i + 1);
                            assert_eq!(observed, outstanding[..end]);
                            let fresh = (0..c.len).find(|&i| eligible(i));
                            match (fresh, result) {
                                (None, Step::Absent(s)) => assert_eq!(s, c),
                                (Some(i), Step::Found(w)) => {
                                    assert_eq!((w.scope, w.slot, w.evidence), (c, i, i));
                                }
                                (_, result) => panic!("expected {fresh:?}, got {result:?}"),
                            }
                        }
                    }
                }
            }
        }
    }
}

#[test]
fn invalid_transfer_preserves_old_work_even_at_maximum_ordinals() {
    let a = scope(usize::MAX);
    let end = a.len - 1;
    let b = next_view(a, end);
    let mut cursor = Cursor::<1>::restore(a, Order::Any, a.len, &[end]).unwrap();
    let saved = cursor.clone();
    let valid = UnchangedPrefix {
        from: a,
        to: b,
        order: Order::Any,
        len: b.len,
    };
    for (attempt, expected) in [
        (
            UnchangedPrefix {
                len: a.len,
                ..valid
            },
            TransferError::OutOfBounds,
        ),
        (UnchangedPrefix { from: b, ..valid }, TransferError::Stale),
        (
            UnchangedPrefix {
                order: Order::First,
                ..valid
            },
            TransferError::Stale,
        ),
    ] {
        assert_eq!(cursor.transfer(attempt), Err(expected));
        assert_eq!(
            cursor.clone().recheck::<()>(b, 1, |_| panic!("stale")),
            Step::Stale(saved.clone())
        );
        assert_eq!(cursor, saved);
    }
    assert_eq!(
        saved.recheck(a, 1, |slot| {
            assert_eq!(slot, end);
            Probe::Match(slot)
        }),
        Step::Found(Witness {
            scope: a,
            slot: end,
            evidence: end
        })
    );
    cursor.transfer(valid).unwrap();
    assert_eq!(
        cursor.recheck::<()>(b, 0, |_| panic!("zero budget")),
        Step::Absent(b)
    );
}
