use super::rules::{
    Absorb, Rule, Tick, cap_moves, divide, floor, least, limits, moved, replay, within,
};
use super::{BUILT, RULES, UNEVEN, built, lists, made_up, opening, walk};

const SOONEST: Rule = Rule::Hold(Absorb::Soonest);
const OWED: Rule = Rule::Hold(Absorb::Owed);

/// Caps that wander by up to `stride` a tick, never above `top`, the same on
/// every run.
fn wander(weights: &[u64], ticks: usize, stride: u64, top: u64) -> Vec<Tick> {
    let mut state = 0x9E37_79B9_7F4A_7C15u64;
    let mut cap = top / 2;
    let step = |_| {
        state = state
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1);
        cap = (cap + (state >> 33) % (2 * stride + 1))
            .saturating_sub(stride)
            .min(top);
        Tick {
            weights: weights.to_vec(),
            cap,
        }
    };
    (0..ticks).map(step).collect()
}

/// The fewest workers moved over every schedule, one schedule at a time.
fn searched(held: &[u64], ticks: &[Tick]) -> u128 {
    let Some((tick, rest)) = ticks.split_first() else {
        return 0;
    };
    let mut best = u128::MAX;
    let mut counts = vec![0; held.len()];
    loop {
        if within(&counts, tick) {
            best = best.min(moved(held, &counts) + searched(&counts, rest));
        }
        let Some(place) = counts.iter().position(|&count| count < tick.cap) else {
            return best;
        };
        counts[place] += 1;
        counts[..place].fill(0);
    }
}

#[test]
fn limits_are_the_whole_numbers_strictly_within_one_of_the_exact_share() {
    for total in 1..=12u64 {
        for weight in 0..=total {
            for cap in 0..=30u64 {
                let (low, high) = limits(cap, weight, total);
                for held in 0..=cap + 2 {
                    let apart = (held * total).abs_diff(cap * weight);
                    assert_eq!(apart < total, (low..=high).contains(&held));
                }
            }
        }
    }
}

#[test]
fn soonest_moves_one_worker_a_step_on_every_small_list_and_turning_point() {
    for (branches, heaviest) in [(2, 12), (3, 9), (4, 7), (5, 6), (6, 5)] {
        for weights in lists(branches, heaviest) {
            let start = vec![0; branches];
            for peak in 1..=weights.iter().sum() {
                let ticks = walk(&weights, peak);
                let run = replay(SOONEST, &start, &ticks).unwrap();
                assert_eq!(
                    (run.moved, run.outside),
                    (2 * u128::from(peak), 0),
                    "{weights:?} to {peak}"
                );
            }
        }
    }
}

#[test]
fn soonest_moves_only_what_a_wandering_cap_moves() {
    let lists = [
        vec![1, 1, 1, 6, 6],
        vec![3, 0, 5, 8, 13, 1, 1],
        vec![7, 7, 7, 7],
        vec![1, 2, 4, 8, 16, 32],
    ];
    for weights in lists {
        for stride in [1, 3, 9] {
            let start = vec![0; weights.len()];
            let ticks = wander(&weights, 2_000, stride, 3 * weights.iter().sum::<u64>());
            let run = replay(SOONEST, &start, &ticks).unwrap();
            assert_eq!(
                (run.moved, run.outside),
                (cap_moves(&start, &ticks), 0),
                "{weights:?} by {stride}"
            );
        }
    }
}

#[test]
fn soonest_makes_a_jump_as_single_steps() {
    let weights = [3, 3, 1, 1, 1, 1];
    let tick = |cap| Tick {
        weights: weights.to_vec(),
        cap,
    };
    let after = |caps: &[u64]| {
        let step = |held: Vec<u64>, &cap: &u64| divide(SOONEST, &held, &tick(cap)).unwrap();
        caps.iter().fold(vec![0; weights.len()], step)
    };
    let stepped: Vec<u64> = (1..=14).collect();
    assert_eq!(after(&[12, 14]), after(&stepped));
    // Taking the two workers at once by the limits at 14 alone would hand
    // both to the heavy branches, and a cap of 13 would take both back.
    assert_eq!(after(&[12, 14]), [5, 4, 2, 1, 1, 1]);
    assert_eq!(moved(&after(&[12, 14]), &after(&[12, 14, 13])), 1);
}

#[test]
fn every_hold_rule_moves_the_fewest_one_tick_allows() {
    let fewest = |held: &[u64], tick: &Tick| {
        let total: u64 = tick.weights.iter().sum();
        let nearest = |(&held, &weight): (&u64, &u64)| {
            let (low, high) = limits(tick.cap, weight, total);
            held.clamp(low, high)
        };
        let nearest: Vec<u64> = held.iter().zip(&tick.weights).map(nearest).collect();
        let projected: u128 = nearest.iter().map(|&n| u128::from(n)).sum();
        moved(held, &nearest) + projected.abs_diff(u128::from(tick.cap))
    };
    for case in 0..400 {
        // The caps of a small case, made to jump.
        let jump = |(at, tick): (usize, Tick)| Tick {
            cap: tick.cap * (1 + (at as u64 * 7 + case) % 4),
            ..tick
        };
        let ticks: Vec<Tick> = made_up(case).into_iter().enumerate().map(jump).collect();
        for absorb in [Absorb::First, Absorb::Owed, Absorb::Soonest] {
            let mut held = opening(&ticks);
            for tick in &ticks {
                let next = divide(Rule::Hold(absorb), &held, tick).unwrap();
                assert_eq!(
                    moved(&held, &next),
                    fewest(&held, tick),
                    "{absorb:?} on case {case}"
                );
                held = next;
            }
        }
    }
}

#[test]
fn owed_moves_four_workers_needlessly_on_the_uneven_list() {
    let peak = UNEVEN.iter().sum();
    let ticks = walk(&UNEVEN, peak);
    let start = [0; UNEVEN.len()];
    let peak = u128::from(peak);
    assert_eq!(replay(OWED, &start, &ticks).unwrap().moved, 2 * peak + 4);
    assert_eq!(replay(SOONEST, &start, &ticks).unwrap().moved, 2 * peak);
}

#[test]
fn held_divisions_stay_within_one_and_add_up_whatever_was_held() {
    for case in 0..300 {
        let ticks = made_up(case);
        for absorb in [Absorb::First, Absorb::Owed, Absorb::Soonest] {
            // From nothing held and from far too much held.
            for held in [0, 50] {
                let held = vec![held; ticks[0].weights.len()];
                assert_eq!(
                    replay(Rule::Hold(absorb), &held, &ticks).unwrap().outside,
                    0
                );
            }
        }
    }
}

#[test]
fn the_lower_limit_never_exceeds_the_least_and_no_rule_beats_the_least() {
    assert_eq!(floor(&[4, 2], &[]), Some(0));
    for case in 0..400 {
        let ticks = made_up(case);
        let start = opening(&ticks);
        let best = least(&start, &ticks).unwrap();
        assert!(floor(&start, &ticks).unwrap() <= best, "case {case}");
        for (name, rule) in RULES {
            let run = replay(rule, &start, &ticks).unwrap();
            assert_eq!(run.outside, 0, "{name} on case {case}");
            assert!(run.moved >= best, "{name} on case {case}");
        }
    }
}

#[test]
fn the_least_matches_a_search_one_schedule_at_a_time() {
    for case in 0..60 {
        let ticks = made_up(case);
        let ticks = &ticks[..ticks.len().min(5)];
        let start = opening(ticks);
        assert_eq!(
            least(&start, ticks),
            Some(searched(&start, ticks)),
            "case {case}"
        );
    }
}

#[test]
fn weights_that_are_all_zero_or_miscounted_are_refused() {
    let none = Tick {
        weights: vec![0, 0],
        cap: 3,
    };
    let some = Tick {
        weights: vec![1, 2],
        cap: 3,
    };
    for (_, rule) in RULES {
        assert_eq!(divide(rule, &[0, 0], &none), None);
        assert_eq!(divide(rule, &[0, 0, 0], &some), None);
        assert_eq!(
            divide(rule, &[0, 0], &some).map(|counts| counts.iter().sum()),
            Some(3u64)
        );
    }
}

#[test]
fn every_rule_moves_at_least_twice_the_least_on_weights_built_against_it() {
    let ticks = BUILT as u128;
    for (name, rule) in RULES {
        let built = built(rule);
        let run = replay(rule, &[1; 3], &built).unwrap();
        assert!(run.moved >= 2 * ticks && run.outside == 0, "{name}");
        assert!(least(&[1; 3], &built).unwrap() <= ticks + 2, "{name}");
    }
}

#[test]
fn the_scored_cut_is_strictly_within_one_worker_of_the_exact_share() {
    for weights in lists(4, 7) {
        let total: u64 = weights.iter().sum();
        for cap in 0..=2 * total {
            let tick = Tick {
                weights: weights.clone(),
                cap,
            };
            let counts = divide(Rule::Cut, &[0; 4], &tick).unwrap();
            assert_eq!(counts.iter().sum::<u64>(), cap);
            for (held, weight) in counts.iter().zip(&weights) {
                assert!(
                    (held * total).abs_diff(cap * weight) < total,
                    "{weights:?} at {cap}"
                );
            }
        }
    }
}

#[test]
fn the_cut_repairs_ties_and_lost_weight_but_keeps_feasible_kernel_choices() {
    let check = |weights: &[u64], cap, raw: &[u64], scored: &[u64]| {
        let tick = Tick {
            weights: weights.to_vec(),
            cap,
        };
        assert_eq!(super::rules::cut(&tick).unwrap(), raw);
        assert_eq!(divide(Rule::Cut, raw, &tick).unwrap(), scored);
        assert!(within(scored, &tick));
    };
    check(&[1, 2, 1], 2, &[0, 2, 0], &[1, 1, 0]);
    let big = 1u64 << 54;
    check(&[big, 2], big + 2, &[big + 2, 0], &[big, 2]);
    // Feasible nearest-even differs from half-up here; do not replace it.
    check(&[1, 1], 1, &[0, 1], &[0, 1]);
}

#[test]
fn clamping_can_cross_the_largest_cap_before_one_worker_is_transferred() {
    let cap = u64::MAX;
    let h = cap / 6 + 1;
    let start = [h, h, cap - 2 * h];
    let tick = Tick {
        weights: vec![1, 1, 4],
        cap,
    };
    for absorb in [Absorb::First, Absorb::Owed, Absorb::Soonest] {
        let next = divide(Rule::Hold(absorb), &start, &tick).unwrap();
        assert!(within(&next, &tick));
        assert_eq!(moved(&start, &next), 2);
    }
}

#[test]
fn a_representable_lower_bound_can_double_more_than_one_word_of_starts() {
    let cap = u64::MAX - 6;
    let h = cap / 6 + 1;
    let ticks = [
        Tick {
            weights: vec![h, h, cap - 2 * h],
            cap,
        },
        Tick {
            weights: vec![1, 1, 4],
            cap,
        },
    ];
    let expected = Some(u128::from(cap) + 2);
    assert_eq!(floor(&[0; 3], &ticks), expected);
    assert_eq!(least(&[0; 3], &ticks), expected);
}

#[test]
fn transferring_an_entire_pool_counts_both_ends_of_the_move() {
    let cap = u64::MAX;
    let start = [cap, 0];
    let tick = Tick {
        weights: vec![0, 1],
        cap,
    };
    let ticks = std::slice::from_ref(&tick);
    let expected = 2 * u128::from(cap);
    for (_, rule) in RULES {
        let run = replay(rule, &start, ticks).unwrap();
        assert_eq!((run.moved, run.outside), (expected, 0));
    }
    assert_eq!(floor(&start, ticks), Some(expected));
    assert_eq!(least(&start, ticks), Some(expected));
}
