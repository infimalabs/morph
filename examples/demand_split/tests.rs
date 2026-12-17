use super::*;

/// Units issued at every tick, each before that tick's requests arrive.
fn issued(rule: Rule, budget: u64, ticks: &[Vec<u64>]) -> Vec<Vec<u64>> {
    let mut desk = Desk::new(rule, ticks[0].len(), HORIZONS[0]);
    let issue = |requests: &Vec<u64>| {
        let units = desk.issue(budget);
        desk.receive(requests);
        units
    };
    ticks.iter().map(issue).collect()
}

fn shared_issues(budget: u64, ticks: &[Vec<u64>]) -> Vec<[Vec<u64>; 3]> {
    let queues = ticks[0].len();
    let mut desk = Desk::new(Rule::Forecast, queues, HORIZONS[0]);
    let mut contest = Contest::new(queues, HORIZONS[0]);
    ticks
        .iter()
        .map(|requests| {
            let choices = contest.issue(&desk.readers, budget);
            let [count, service] = choices.map(|i| contest.candidates[i].units.clone());
            let local = contest.local_units.clone();
            contest.receive(requests);
            desk.receive(requests);
            [count, service, local]
        })
        .collect()
}

#[test]
fn every_rule_conserves_the_budget_through_silence_and_reversal() {
    // Silence first, a falling queue, silence again, then demand jumps to
    // the queue that was idle and leaves it.
    let ticks: Vec<Vec<u64>> = [
        [0, 0, 0],
        [9, 0, 1],
        [6, 0, 0],
        [3, 0, 0],
        [0, 0, 0],
        [0, 0, 0],
        [0, 40, 0],
        [0, 0, 7],
        [5, 5, 5],
    ]
    .map(|t| t.to_vec())
    .to_vec();
    for rule in RULES {
        let mut desk = Desk::new(rule, 3, HORIZONS[0]);
        assert_eq!(desk.issue(12), [4, 4, 4], "{rule:?} before any receipt");
        for requests in &ticks {
            for budget in [0, 1, 7, 12, u64::MAX] {
                let units = desk.issue(budget);
                let total = units.iter().map(|&u| u128::from(u)).sum::<u128>();
                assert_eq!(total, u128::from(budget), "{rule:?} at {requests:?}");
            }
            desk.receive(requests);
        }
    }
    for budget in [0, 1, 7, 12, u64::MAX] {
        for units in shared_issues(budget, &ticks).into_iter().flatten() {
            let total = units.into_iter().map(u128::from).sum::<u128>();
            assert_eq!(total, u128::from(budget));
        }
    }
    assert_eq!(shared_issues(12, &ticks)[0], [[4, 4, 4]; 3]);
    // After two silent ticks the last demand weighs nothing: split equally.
    let mut last = Desk::new(Rule::Last, 3, HORIZONS[0]);
    for requests in &ticks[..6] {
        last.receive(requests);
    }
    assert_eq!(last.issue(12), [4, 4, 4]);
}

#[test]
fn a_negative_forecast_weighs_nothing() {
    let mut desk = Desk::new(Rule::Forecast, 2, HORIZONS[0]);
    for t in 0..=10 {
        desk.receive(&[30 - 3 * t, 5]);
    }
    assert_eq!(desk.readers[0].forecast().unwrap().value, -3);
    assert_eq!(desk.weights(), [0, 5]);
    assert_eq!(desk.issue(12), [0, 12]);
}

#[test]
fn units_already_issued_do_not_depend_on_later_requests() {
    let ticks = &cases()[4].ticks;
    let mut changed = ticks.clone();
    let at = 100;
    for requests in &mut changed[at..] {
        requests.reverse();
        requests[0] += 7;
    }
    for rule in RULES {
        let (old, new) = (issued(rule, 12, ticks), issued(rule, 12, &changed));
        // The units for tick `at` are issued before its requests arrive.
        assert_eq!(old[..=at], new[..=at], "{rule:?}");
        assert_eq!(old == new, rule == Rule::Equal, "{rule:?}");
    }
    let (old, new) = (shared_issues(12, ticks), shared_issues(12, &changed));
    assert_eq!(old[..=at], new[..=at]);
    assert!(old.iter().any(|[count, _, local]| count != local));
    for i in 0..3 {
        let mut later = old[at + 1..].iter().zip(&new[at + 1..]);
        assert!(later.any(|(a, b)| a[i] != b[i]));
    }
}

#[test]
fn only_transfers_after_initial_placement_count() {
    // Both start 3:3, go to 6:0, stay, then reverse before the fourth tick.
    let ticks = [vec![6, 0], vec![6, 0], vec![0, 6], vec![0, 6]];
    let (_, _, comparison) = replay(6, 16, &ticks);
    assert_eq!((comparison.count_moves, comparison.local_moves), (9, 9));
}

#[test]
fn one_queue_has_the_same_count_prediction_even_after_eviction() {
    // Matching allocations would be vacuous: one queue gets the whole budget.
    let mut desk = Desk::new(Rule::Forecast, 1, 3);
    let mut contest = Contest::new(1, 3);
    for request in [5, 1, 5, 1, 5, 1, 9, 7, 5, 3, 1, 0, 0, 8] {
        let [count, _] = contest.issue(&desk.readers, 12);
        assert_eq!(contest.local_weights, contest.candidates[count].weights);
        contest.receive(&[request]);
        desk.receive(&[request]);
    }
}

#[test]
fn a_method_change_need_not_change_the_split_or_the_service() {
    // On tick four Count copies two back. Both queues can use either unit,
    // so Service keeps copying one back. Two units round to one per queue.
    let ticks = [vec![2, 5], vec![5, 2], vec![2, 5], vec![6, 6]];
    for budget in [1, 2] {
        let (_, scores, comparison) = replay(budget, 16, &ticks);
        assert_eq!(comparison.switches, [1, 0]);
        assert_eq!(comparison.different_methods, 1);
        assert_eq!(comparison.different_splits, usize::from(budget == 1));
        assert_eq!(comparison.different_service, 0);
        assert_eq!(scores[3].served, scores[4].served);
    }
}

#[test]
fn totals_span_more_than_one_full_budget() {
    let budget = u128::from(u64::MAX);
    let (bound, scores, _) = replay(u64::MAX, HORIZONS[0], &[vec![0], vec![0]]);
    assert_eq!(bound.spare, 2 * budget);
    for score in scores {
        assert_eq!(score.stranded, 2 * budget);
    }

    // The positive queues already need more than a whole budget. Equal
    // division strands a quarter on the idle queue; last demand must not.
    let max = i64::MAX as u64;
    let row = vec![max, max, max, 0];
    let demand = 3 * u128::from(max);
    let (bound, [equal, last, ..], _) = replay(u64::MAX, HORIZONS[0], &[row.clone(), row]);
    assert_eq!(bound.requests, 2 * demand);
    assert_eq!(bound.shortage, 2 * (demand - budget));
    assert_eq!(bound.best, 2 * budget);
    assert_eq!(last.miss, Some(demand));
    assert_eq!(last.stranded, 1 << 62);
    assert_eq!(equal.stranded, 2 * last.stranded);
    assert_eq!(last.served, bound.best - last.stranded);
    assert_eq!(last.unmet, bound.requests - last.served);
}

fn checked(budget: u64, horizon: usize, ticks: &[Vec<u64>]) -> [Score; 6] {
    let (bound, scores, comparison) = replay(budget, horizon, ticks);
    assert!(comparison.different_service <= comparison.different_splits);
    assert!(comparison.different_splits <= comparison.different_methods);
    let issued = u128::from(budget) * ticks.len() as u128;
    assert_eq!(bound.best + bound.shortage, bound.requests);
    assert_eq!(bound.best + bound.spare, issued);
    for s in scores {
        assert_eq!(s.served + s.unmet, bound.requests);
        assert_eq!(s.served + s.stranded, issued);
        assert_eq!(s.served + s.lost, bound.best);
        assert_eq!(s.unmet - s.lost, bound.shortage);
        assert_eq!(s.stranded - s.lost, bound.spare);
    }
    scores
}

fn totals(s: Score) -> [u128; 4] {
    [s.served, s.lost, s.unmet, s.stranded]
}

#[test]
#[ignore = "prepare and link trace (docs/README.md#replay-recordings)"]
fn service_ties_the_last_minute_only_at_eight_units_and_the_longest_window() {
    let week = week::submits();
    // Equal and last, then Forecast, Count and Service totals by window.
    let expected = [
        (
            8,
            [52_000, 62_279],
            [
                (61_079, 62_197, [61_917, 11_979, 88_414, 18_723]),
                (61_550, 62_387, [62_130, 11_766, 88_201, 18_510]),
                (61_829, 62_281, [62_279, 11_617, 88_052, 18_361]),
            ],
        ),
        (
            15,
            [84_392, 93_636],
            [
                (90_975, 93_060, [92_654, 22_876, 57_677, 58_546]),
                (91_738, 93_418, [93_178, 22_352, 57_153, 58_022]),
                (92_214, 93_158, [93_432, 22_098, 56_899, 57_768]),
            ],
        ),
        (
            30,
            [124_395, 121_802],
            [
                (118_446, 120_714, [119_358, 25_731, 30_973, 183_042]),
                (119_428, 121_302, [120_370, 24_719, 29_961, 182_030]),
                (119_841, 121_149, [121_051, 24_038, 29_280, 181_349]),
            ],
        ),
    ];
    for (budget, [equal, last], rows) in expected {
        for (horizon, (forecast, count, service)) in HORIZONS.into_iter().zip(rows) {
            let scores = checked(budget, horizon, &week);
            let at = format!("budget {budget}, horizon {horizon}");
            let expected = [equal, last, forecast, count, service[0]];
            assert_eq!(&scores.map(|s| s.served)[..5], &expected, "{at}");
            assert_eq!(totals(scores[4]), service, "{at}");
            assert!(scores[3].served > scores[5].served, "{at}");
            if horizon == 256 {
                assert!(scores[5].miss < scores[3].miss, "{at}");
                assert_eq!(scores[1].miss, Some(116_211));
                assert_eq!(scores[2].miss, Some(115_985));
                if budget == 8 {
                    assert_eq!((scores[4].ahead, scores[4].behind), (2437, 2475));
                }
            }
        }
    }
}

#[test]
fn scoring_whole_splits_helps_sparse_bursts_but_costs_on_exchanged_patterns() {
    for case in cases() {
        let (baseline, service) = match case.name {
            "periodic" => ([1640, 1164, 1910], [1884, 36, 276, 996]),
            "exchanged" => ([1640, 1179, 1886], [1829, 91, 331, 1051]),
            "sparse" => ([300, 244, 386], [502, 84, 114, 2378]),
            "abrupt" => ([1680, 2867, 2867], [2867, 13, 253, 13]),
            "drifting" => ([2304, 2876, 2876], [2876, 4, 964, 4]),
            _ => panic!("unmeasured case {}", case.name),
        };
        let scores = checked(12, HORIZONS[0], &case.ticks);
        if case.name == "sparse" {
            assert_eq!((scores[3].served, scores[5].served), (498, 374));
        } else if case.name == "exchanged" {
            assert_eq!((scores[3].served, scores[5].served), (1847, 1888));
        }
        assert_eq!(&scores.map(|s| s.served)[..3], &baseline, "{}", case.name);
        assert_eq!(totals(scores[4]), service, "{}", case.name);
    }
}

#[test]
fn demand_bins_hide_order_without_moving_service_deadlines() {
    const BUDGET: u64 = 2;
    let tapes = [[0, 1, 0, 1, 0, 1, 0, 1], [0, 1, 1, 0, 0, 1, 1, 0]]
        .map(|order| order.map(|q| if q == 0 { [2, 0] } else { [0, 2] }));
    let counts = |bin: &[[u64; 2]]| {
        core::array::from_fn::<_, 2, _>(|q| bin.iter().map(|r| r[q]).sum::<u64>())
    };
    for tape in &tapes {
        assert!(tape.chunks_exact(2).all(|bin| counts(bin) == [2, 2]));
    }

    for (width, origin) in [(1, 0), (2, 0), (2, 1)] {
        let bins = |tape: &[[u64; 2]; 8]| {
            let mut start = 0;
            let mut out = Vec::new();
            while start < tape.len() {
                let end = if start < origin {
                    origin
                } else {
                    (start + width).min(tape.len())
                };
                out.push(start..end);
                start = end;
            }
            out
        };
        let windows = bins(&tapes[0]);
        let ceiling = |tape: &[[u64; 2]; 8]| {
            windows
                .iter()
                .map(|bin| {
                    (0..=BUDGET)
                        .map(|a| {
                            tape[bin.clone()]
                                .iter()
                                .map(|r| a.min(r[0]) + (BUDGET - a).min(r[1]))
                                .sum::<u64>()
                        })
                        .max()
                        .unwrap()
                })
                .collect::<Vec<_>>()
        };
        let bounds = tapes.each_ref().map(ceiling);
        let totals = bounds.each_ref().map(|b| b.iter().sum::<u64>());
        let (expected_bounds, expected_last) = match (width, origin) {
            (1, 0) => ([16, 16], [1, 7]),
            (2, 0) => ([8, 8], [8, 8]),
            (2, 1) => ([10, 16], [8, 1]),
            _ => unreachable!(),
        };
        assert_eq!(totals, expected_bounds);
        for rule in RULES {
            let outcomes = tapes.each_ref().map(|tape| {
                let mut desk = Desk::new(rule, 2, HORIZONS[0]);
                windows
                    .iter()
                    .map(|bin| {
                        let units = desk.issue(BUDGET);
                        let ticks = &tape[bin.clone()];
                        let jobs = ticks.iter().map(|r| served(&units, r)).sum::<u64>();
                        desk.receive(&counts(ticks));
                        (units, jobs)
                    })
                    .collect::<Vec<_>>()
            });
            let jobs = outcomes
                .each_ref()
                .map(|trace| trace.iter().map(|r| r.1).sum::<u64>());
            let first_change = outcomes[0]
                .iter()
                .zip(&outcomes[1])
                .position(|(a, b)| a.0 != b.0);
            let first_loss = |run: usize| {
                outcomes[run]
                    .iter()
                    .zip(&bounds[run])
                    .enumerate()
                    .skip(1)
                    .find(|(_, ((_, jobs), best))| jobs < best)
                    .map(|(i, ((units, jobs), best))| {
                        (windows[i].start, units.as_slice(), *jobs, *best)
                    })
            };
            if rule == Rule::Equal {
                assert_eq!((jobs, first_change), ([8, 8], None));
            }
            if width == 2 && origin == 0 {
                assert_eq!((jobs, first_change), ([8, 8], None));
                assert_eq!((first_loss(0), first_loss(1)), (None, None));
            }
            if rule == Rule::Last {
                assert_eq!(jobs, expected_last);
                assert_eq!(
                    first_change.map(|i| windows[i].start),
                    (width == 1 || origin == 1).then_some(3)
                );
                if (width, origin) == (2, 1) {
                    assert_eq!(first_loss(1), Some((1, [2, 0].as_slice(), 0, 4)));
                }
            }
            let change =
                first_change.map(|i| (windows[i].start, &outcomes[0][i].0, &outcomes[1][i].0));
            println!(
                "{width}@{origin} {rule:?}: served {jobs:?}/{totals:?}; first different issue {change:?}; first loss after receipt {:?}/{:?}",
                first_loss(0),
                first_loss(1),
            );
        }
    }
}
