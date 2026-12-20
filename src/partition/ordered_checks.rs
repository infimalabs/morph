use super::Partition;
use super::ordered::{CostCell, CountError, Cut, Error, Span, by_count, minimize, minimum_cost};
use core::cell::Cell;
use core::ops::Range;
use std::vec::Vec;

const N: usize = 4;
type Charges = [[Option<u128>; N]; N];

fn exhaustive(charges: &Charges, n: usize, count: Option<usize>) -> Option<(u128, Vec<usize>)> {
    let mut best = None;
    for mask in 0..1 << (n - 1) {
        let ends = (1..n)
            .filter(|&end| mask & (1 << (end - 1)) != 0)
            .chain(core::iter::once(n))
            .collect::<Vec<_>>();
        if count.is_some_and(|k| k != ends.len()) {
            continue;
        }
        let mut start = 0;
        let bill = ends.iter().try_fold(0, |sum, &end| {
            let next = sum + charges[start][end - 1]?;
            start = end;
            Some(next)
        });
        if let Some(cost) = bill
            && best
                .as_ref()
                .is_none_or(|(old, previous)| cost < *old || (cost == *old && ends > *previous))
        {
            best = Some((cost, ends));
        }
    }
    best
}

#[test]
fn exhaustive_sparse_legal_spans_and_ties() {
    let mut cuts = [Cut::default(); N];
    let mut costs = [CostCell::default(); N];
    for n in 1..=N {
        let pairs = n * (n + 1) / 2;
        for legal in 0..1 << pairs {
            let mut next = 0;
            let mut charges = [[None; N]; N];
            for (start, row) in charges[..n].iter_mut().enumerate() {
                for (end, charge) in row[..n].iter_mut().enumerate().skip(start) {
                    if legal & (1 << next) != 0 {
                        *charge = Some(((start + end) % 3) as u128);
                    }
                    next += 1;
                }
            }
            let visits = Cell::new(0);
            let evaluate = |start: usize| {
                let row = &charges[start];
                let visits = &visits;
                move |end: usize| {
                    visits.set(visits.get() + 1);
                    row[end - 1].map_or(Span::Skip, Span::Cost)
                }
            };
            let result = minimize(n, &mut cuts, evaluate).map(|plan| {
                let mut next = 0;
                let ends = plan
                    .ranges()
                    .map(|range| {
                        assert_eq!(range.start, next);
                        assert!(!range.is_empty());
                        next = range.end;
                        next
                    })
                    .collect::<Vec<_>>();
                assert_eq!(next, n);
                (plan.cost(), ends)
            });
            assert_eq!(visits.replace(0), pairs);
            let cheapest = minimum_cost(n, &mut costs, evaluate);
            assert_eq!(visits.get(), pairs);
            let expected = exhaustive(&charges, n, None).ok_or(Error::NoCover);
            assert_eq!(
                cheapest,
                expected.as_ref().map(|pick| pick.0).map_err(|&e| e)
            );
            assert_eq!(result, expected);

            let mut rows = [Cut::default(); N * N];
            for horizon in 1..=n {
                visits.set(0);
                let table = by_count(n, horizon, &mut rows, evaluate).unwrap();
                assert_eq!(visits.get(), pairs);
                assert_eq!(table.cost(horizon + 1), Err(CountError::BeyondHorizon));
                for k in 0..=horizon {
                    let oracle = exhaustive(&charges, n, Some(k)).ok_or(CountError::NoCover);
                    let actual = table.ranges(k).map(|ranges| {
                        let mut next = 0;
                        let ends = ranges
                            .map(|r| {
                                assert_eq!(r.start, next);
                                next = r.end;
                                next
                            })
                            .collect::<Vec<_>>();
                        (table.cost(k).unwrap(), ends)
                    });
                    assert_eq!(actual, oracle);
                }
            }
        }
    }
}

#[test]
fn empty_storage_barriers_and_unknown_have_distinct_results() {
    let never = |_| -> fn(usize) -> Span { panic!("no reader needed") };
    let empty = minimize(0, &mut [], never).unwrap();
    assert_eq!(empty.cost(), 0);
    assert_eq!(empty.ranges().next(), None);
    assert_eq!(minimum_cost(0, &mut [], never), Ok(0));
    assert_eq!(minimize(1, &mut [], never).err(), Some(Error::Storage));
    assert_eq!(minimum_cost(1, &mut [], never), Err(Error::Storage));
    let empty = by_count(0, usize::MAX, &mut [], never).unwrap();
    assert_eq!(empty.cost(0), Ok(0));
    assert_eq!(empty.ranges(0).unwrap().next(), None);
    assert_eq!(empty.cost(1), Err(CountError::NoCover));
    let none = by_count(usize::MAX, 0, &mut [], never).unwrap();
    assert_eq!(none.cost(0), Err(CountError::NoCover));
    assert_eq!(none.cost(1), Err(CountError::BeyondHorizon));
    assert_eq!(
        by_count(usize::MAX, 2, &mut [], never).err(),
        Some(Error::Storage)
    );
    assert_eq!(
        by_count(2, 2, &mut [Cut::default(); 3], never).err(),
        Some(Error::Storage)
    );

    let mut cells = [Cut::default(); 3];
    let terminal = |start| {
        move |end| match (start, end) {
            (0, 1) | (2, 3) => Span::Cost(1),
            (0, 2) => Span::End,
            (0, 3) => panic!("a barrier must stop expansion"),
            _ => Span::Skip,
        }
    };
    assert_eq!(
        minimize(3, &mut cells, terminal).err(),
        Some(Error::NoCover)
    );
    let incomplete = |start| {
        move |end| {
            if (start, end) == (0, 2) {
                Span::Unknown
            } else {
                Span::Cost(1)
            }
        }
    };
    assert_eq!(
        minimize(2, &mut cells, incomplete).err(),
        Some(Error::Unknown { start: 0, end: 2 })
    );
    let mut rows = [Cut::default(); 9];
    assert_eq!(
        by_count(2, 2, &mut rows, incomplete).err(),
        Some(Error::Unknown { start: 0, end: 2 })
    );
    let blocked = by_count(3, 3, &mut rows, terminal).unwrap();
    assert!((1..=3).all(|k| blocked.cost(k) == Err(CountError::NoCover)));
    let quote = minimize(3, &mut cells, |_| |_| Span::Cost(0)).unwrap();
    assert!(quote.ranges().eq(core::iter::once(0..3)));
}

#[test]
fn overflowing_alternatives_do_not_hide_a_finite_cover() {
    let mut cells = [Cut::default(); 2];
    let mut cost = [CostCell::default(); 2];
    let prices = |start| {
        move |end| {
            if (start, end) == (0, 2) {
                Span::Cost(u128::MAX)
            } else if start == 1 {
                Span::Cost(1)
            } else {
                Span::Cost(u128::MAX)
            }
        }
    };
    let result = minimize(2, &mut cells, prices).unwrap();
    assert_eq!(result.cost(), u128::MAX);
    assert!(result.ranges().eq(core::iter::once(0..2)));
    assert_eq!(minimum_cost(2, &mut cost, prices), Ok(u128::MAX));
    assert_eq!(
        minimum_cost(2, &mut cost, |_| |_| Span::Overflow),
        Err(Error::Overflow)
    );
    assert_eq!(
        minimum_cost(2, &mut cost, |s| move |e| {
            if e == s + 1 {
                Span::Cost(u128::MAX)
            } else {
                Span::End
            }
        }),
        Err(Error::Overflow)
    );
    assert_eq!(
        minimum_cost(2, &mut cost, |s| move |e| {
            if (s, e) == (0, 1) {
                Span::Overflow
            } else {
                Span::Skip
            }
        }),
        Err(Error::NoCover)
    );
}

#[test]
fn overflow_is_local_to_a_count_and_loses_to_any_finite_cover() {
    let mut rows = [Cut::default(); 9];
    let plans = by_count(3, usize::MAX, &mut rows, |start| {
        move |end| match (start, end) {
            (0, 3) => Span::Overflow,
            (1, 3) => Span::Cost(0),
            _ => Span::Cost(u128::MAX),
        }
    })
    .unwrap();
    assert_eq!(plans.cost(1), Err(CountError::Overflow));
    assert_eq!(plans.cost(2), Ok(u128::MAX));
    assert!(plans.ranges(2).unwrap().eq([0..1, 1..3]));
    assert_eq!(plans.ranges(3).err(), Some(CountError::Overflow));
    assert_eq!(plans.cost(4), Err(CountError::NoCover));
}

fn charge(items: &[u128], open: u128) -> u128 {
    open + items.iter().copied().max().unwrap() * items.len() as u128
}

fn outlier(items: &[u128], open: u128, cuts: &mut [Cut]) -> (u128, Vec<Range<usize>>) {
    let visits = Cell::new(0);
    let plan = minimize(items.len(), cuts, |start| {
        let mut most = 0;
        let visits = &visits;
        move |end: usize| {
            visits.set(visits.get() + 1);
            most = most.max(items[end - 1]);
            Span::Cost(open + most * (end - start) as u128)
        }
    })
    .unwrap();
    assert_eq!(visits.get(), items.len() * (items.len() + 1) / 2);
    (plan.cost(), plan.ranges().collect())
}

#[test]
fn changed_price_needs_more_than_the_retained_winner() {
    let items = [1, 1, 70, 1, 1];
    let cheap = 3;
    let dear = 150;
    let mut scratch = [Cut::default(); 5];
    let (bill, ranges) = outlier(&items, cheap, &mut scratch);
    assert_eq!(ranges, [0..2, 2..3, 3..5]);
    assert_eq!(bill, 83);
    // On the same ordered input, only three ends need to survive restart.
    let ends = core::array::from_fn::<_, 3, _>(|cell| ranges[cell].end as u64);
    let restored = Partition::from_ends(&ends).unwrap();
    for (cell, range) in ranges.iter().enumerate() {
        assert_eq!(
            restored.range(cell),
            Some(range.start as u64..range.end as u64)
        );
    }
    let restarted = (bill, ranges);

    let changed = outlier(&items, dear, &mut scratch);
    assert_eq!(changed, outlier(&items, dear, &mut [Cut::default(); 5]));
    assert_eq!(changed.0, charge(&items, dear));
    assert!(changed.1.iter().cloned().eq(core::iter::once(0..5)));
    let old_repriced: u128 = restarted
        .1
        .iter()
        .map(|r| charge(&items[r.clone()], dear))
        .sum();
    assert!(old_repriced > changed.0);
    let reversed = outlier(&items, cheap, &mut scratch);
    assert_eq!(reversed, outlier(&items, cheap, &mut [Cut::default(); 5]));
    assert_eq!(reversed, restarted);
}
