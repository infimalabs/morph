use super::rules::{self, Rule, Run, Tick};
use super::{LINE, SLACKS, WEIGHTS, jitter, made_up, opening, sequence, walk};

fn tick(weights: &[u64], length: u64) -> Tick {
    Tick {
        weights: weights.to_vec(),
        length,
    }
}

/// Whether `end` is within `slack` slots of the exact place of the end
/// after `weights[..=at]`, by cross-multiplying.
fn within(end: u64, at: usize, tick: &Tick, slack: u64) -> bool {
    let sum = |weights: &[u64]| {
        weights
            .iter()
            .map(|&weight| u128::from(weight))
            .sum::<u128>()
    };
    let (part, total) = (sum(&tick.weights[..=at]), sum(&tick.weights));
    let exact = u128::from(tick.length) * part;
    let reach = u128::from(slack).checked_mul(total);
    reach.is_none_or(|reach| (u128::from(end) * total).abs_diff(exact) <= reach)
}

#[test]
fn a_band_is_every_place_on_the_line_within_the_slack() {
    let mut next = sequence(1);
    for _ in 0..2_000 {
        let mut weights: Vec<u64> = (0..1 + next(5)).map(|_| next(12)).collect();
        if weights.iter().all(|&weight| weight == 0) {
            weights[0] = 1;
        }
        let (tick, slack) = (tick(&weights, next(40)), 1 + next(6));
        let bands = rules::bands(&tick, slack).expect("bands");
        let last = bands.len() - 1;
        assert_eq!(bands[last], (tick.length, tick.length));
        for (at, &(low, high)) in bands[..last].iter().enumerate() {
            assert!(low <= high && high <= tick.length);
            for end in 0..=tick.length {
                let inside = (low..=high).contains(&end);
                assert_eq!(
                    inside,
                    within(end, at, &tick, slack),
                    "{tick:?} {slack} {at}"
                );
            }
        }
    }
}

#[test]
fn bands_stay_exact_at_the_largest_values() {
    let top = u64::MAX;
    // Three equal weights whose sum is the largest value, on the longest
    // line: the exact places are a third and two thirds of it.
    let thirds = tick(&[top / 3; 3], top);
    assert_eq!(
        rules::bands(&thirds, 1),
        Some(vec![
            (top / 3 - 1, top / 3 + 1),
            (top / 3 * 2 - 1, top / 3 * 2 + 1),
            (top, top),
        ])
    );
    // A slack as long as the line allows every place on it.
    assert_eq!(
        rules::bands(&thirds, top),
        Some(vec![(0, top), (0, top), (top, top)])
    );
    // An end one slot short of the end of the line: its band stops at
    // the line's end.
    let near = tick(&[top - 1, 1], top);
    assert_eq!(
        rules::bands(&near, 2),
        Some(vec![(top - 3, top), (top, top)])
    );
    for (at, tick, slack) in [(0, &thirds, 1), (1, &thirds, 1), (0, &near, 2)] {
        let (low, high) = rules::bands(tick, slack).expect("bands")[at];
        assert!(within(low, at, tick, slack) && !within(low - 1, at, tick, slack));
        assert!(within(high, at, tick, slack));
        assert!(high == top || !within(high + 1, at, tick, slack));
    }
    let afresh = rules::place(Rule::Afresh, &[0; 3], &thirds);
    assert_eq!(afresh, Some(vec![top / 3, top / 3 * 2, top]));
    let held = [top / 3 + 5, 0, 7];
    let hold = rules::place(Rule::Hold { slack: 1 }, &held, &thirds);
    assert_eq!(hold, Some(vec![top / 3 + 1, top / 3 * 2 - 1, top]));
    assert_eq!(
        rules::shift(&[0, 0, 0], &[top, top, top]),
        3 * u128::from(top)
    );
    assert_eq!(rules::changed(&[0, top], &[top, top]), top);
    assert_eq!(
        rules::apart(&[top, top, top], &thirds),
        Some((top / 3 * 2, u128::from(top / 3) * 4))
    );
}

#[test]
fn what_is_not_a_division_is_refused_and_no_ticks_cost_nothing() {
    let hold = Rule::Hold { slack: 1 };
    for rule in [Rule::Afresh, hold, Rule::Recentre { slack: 1 }] {
        assert_eq!(rules::place(rule, &[], &tick(&[], 5)), None);
        assert_eq!(rules::place(rule, &[0, 0], &tick(&[0, 0], 5)), None);
        assert_eq!(rules::place(rule, &[0, 0], &tick(&[u64::MAX, 1], 5)), None);
        assert_eq!(rules::place(rule, &[0], &tick(&[1, 1], 5)), None);
        assert_eq!(rules::replay(rule, &[3, 5], &[]), Some(Run::default()));
        // A line of no slots puts every end at nought.
        assert_eq!(
            rules::place(rule, &[3, 5], &tick(&[1, 1], 0)),
            Some(vec![0, 0])
        );
        // One range has only the last end.
        assert_eq!(rules::place(rule, &[3], &tick(&[4], 9)), Some(vec![9]));
    }
    for rule in [Rule::Hold { slack: 0 }, Rule::Recentre { slack: 0 }] {
        assert_eq!(rules::place(rule, &[1, 2], &tick(&[1, 1], 2)), None);
    }
    assert_eq!(rules::bands(&tick(&[1, 1], 2), 0), None);
    assert_eq!(rules::apart(&[1], &tick(&[1, 1], 2)), None);
    assert_eq!(rules::least(&[1, 2], &[], 1, rules::shift), Some(0));
    assert_eq!(rules::changed(&[], &[]), 0);
}

#[test]
fn afresh_puts_every_end_within_half_a_slot_with_a_half_going_up() {
    // Exact places 0.5, 1.5 and 2 on a line of two.
    let halves = tick(&[1, 2, 1], 2);
    assert_eq!(
        rules::place(Rule::Afresh, &[0; 3], &halves),
        Some(vec![1, 2, 2])
    );
    let mut next = sequence(2);
    for _ in 0..2_000 {
        let weights: Vec<u64> = (0..1 + next(5)).map(|_| 1 + next(12)).collect();
        let tick = tick(&weights, next(60));
        let ends = rules::place(Rule::Afresh, &vec![0; weights.len()], &tick).expect("ends");
        let total: u64 = weights.iter().sum();
        let mut part = 0;
        for (&end, &weight) in ends.iter().zip(&weights) {
            part += weight;
            let twice = (2 * end * total).abs_diff(2 * tick.length * part);
            assert!(twice <= total, "{tick:?} {ends:?}");
        }
        assert!(rules::ordered(&ends));
        assert_eq!(ends.last(), Some(&tick.length));
        // Every range is less than one whole slot from its exact share.
        assert_eq!(
            rules::apart(&ends, &tick).map(|(furthest, _)| furthest),
            Some(0)
        );
    }
}

/// Made-up ticks whose weights and length jump about, some weights nought.
fn wild(seed: u64) -> (Vec<Tick>, u64) {
    let mut next = sequence(seed);
    let ranges = 1 + next(6);
    let mut one = |_| {
        let mut weights: Vec<u64> = (0..ranges).map(|_| next(4) * next(30)).collect();
        if weights.iter().all(|&weight| weight == 0) {
            weights[0] = 1;
        }
        Tick {
            weights,
            length: next(200),
        }
    };
    let ticks = (0..12).map(&mut one).collect();
    (ticks, 1 + next(9))
}

#[test]
fn holding_keeps_the_ends_in_order_and_every_end_within_the_slack() {
    for seed in 0..1_500 {
        let (ticks, slack) = wild(seed);
        let mut held = opening(&ticks);
        for tick in &ticks {
            let ends = rules::place(Rule::Hold { slack }, &held, tick).expect("ends");
            assert!(rules::ordered(&ends), "{held:?} {tick:?} {slack}");
            assert_eq!(ends.last(), Some(&tick.length));
            for (at, &end) in ends.iter().enumerate() {
                assert!(within(end, at, tick, slack) && end <= tick.length);
            }
            // An end already within the slack stays where it is.
            for (at, (&before, &after)) in held.iter().zip(&ends).enumerate() {
                let last = at + 1 == ends.len();
                if !last && before <= tick.length && within(before, at, tick, slack) {
                    assert_eq!(before, after);
                }
            }
            held = ends;
        }
    }
}

#[test]
fn going_back_to_the_exact_place_can_put_an_end_past_the_next() {
    // Exact places 13.5 and 14 on a line of 20, slack 3: the first end, at
    // 10, is outside and goes to 14; the second, at 11, is within and stays.
    let now = tick(&[27, 1, 12], 20);
    let held = [10, 11, 20];
    let recentre = rules::place(Rule::Recentre { slack: 3 }, &held, &now).expect("ends");
    assert_eq!(recentre, [14, 11, 20]);
    assert!(!rules::ordered(&recentre));
    let hold = rules::place(Rule::Hold { slack: 3 }, &held, &now).expect("ends");
    assert_eq!(hold, [11, 11, 20]);
    let run = rules::replay(Rule::Recentre { slack: 3 }, &held, &[now]).expect("a run");
    assert_eq!(run.crossed, 1);
}

#[test]
fn a_crossing_has_no_owners_and_repair_does_not_bridge_the_gap() {
    let ticks = [
        tick(&[10, 1, 9], 20),  // [10,11,20]: five slots change owner.
        tick(&[27, 1, 12], 20), // [14,11,20]: not a partition.
        tick(&[5, 5, 10], 20),  // [5,11,20]: valid again, widths one off on two ranges.
        tick(&[5, 10, 5], 20),  // [5,15,20]: four slots change owner.
    ];
    assert_eq!(rules::apart(&[14, 11, 20], &ticks[1]), None);
    let run = rules::replay(Rule::Recentre { slack: 3 }, &[5, 11, 20], &ticks);
    assert_eq!(
        run,
        Some(Run {
            shift: 22,
            changed: 9,
            furthest: 1,
            adrift: 2,
            crossed: 1,
            omitted: 2,
        })
    );
}

#[test]
fn holding_moves_the_ends_the_least_any_schedule_could() {
    let mut longer = 0;
    for case in 0..300 {
        let ticks = made_up(case);
        longer += usize::from(
            ticks
                .windows(2)
                .any(|pair| pair[0].length != pair[1].length),
        );
        let start = opening(&ticks);
        for slack in [1, 2] {
            let hold = rules::replay(Rule::Hold { slack }, &start, &ticks).expect("a run");
            let least = rules::least(&start, &ticks, slack, rules::shift);
            assert_eq!(Some(hold.shift), least, "case {case} slack {slack}");
            let afresh = rules::replay(Rule::Afresh, &start, &ticks).expect("a run");
            assert!(hold.shift <= afresh.shift);
        }
    }
    assert!(longer > 100, "{longer} cases change the length of the line");
}

/// The range a slot is in: the number of ends at or before it.
fn range(ends: &[u64], slot: u64) -> usize {
    ends.iter().filter(|&&end| end <= slot).count()
}

#[test]
fn changed_counts_the_slots_whose_range_differs_and_is_no_more_than_shift() {
    assert_eq!(rules::changed(&[2, 5, 9], &[4, 5, 9]), 2);
    // Two ends cross the same two slots: four of shift, two slots changed.
    assert_eq!(rules::changed(&[2, 2, 9], &[4, 4, 9]), 2);
    assert_eq!(rules::shift(&[2, 2, 9], &[4, 4, 9]), 4);
    // The line shrinks: only slots on both lines count.
    assert_eq!(rules::changed(&[2, 8, 9], &[2, 4, 5]), 1);
    let mut next = sequence(3);
    for _ in 0..3_000 {
        let mut ends = || {
            let length = next(12);
            let mut ends: Vec<u64> = (0..3).map(|_| next(length + 1)).collect();
            ends.sort_unstable();
            ends.push(length);
            ends
        };
        let (from, to) = (ends(), ends());
        let both = from[3].min(to[3]);
        let slots = (0..both).filter(|&slot| range(&from, slot) != range(&to, slot));
        assert_eq!(
            rules::changed(&from, &to),
            slots.count() as u64,
            "{from:?} {to:?}"
        );
        assert!(u128::from(rules::changed(&from, &to)) <= rules::shift(&from, &to));
    }
}

#[test]
fn a_held_range_is_within_twice_the_slack_and_the_outer_two_within_it() {
    for seed in 0..600 {
        let (ticks, slack) = wild(seed);
        let mut held = opening(&ticks);
        for tick in &ticks {
            held = rules::place(Rule::Hold { slack }, &held, tick).expect("ends");
            let (furthest, _) = rules::apart(&held, tick).expect("distances");
            assert!(furthest <= 2 * slack, "{held:?} {tick:?} {slack}");
            // The first range ends at the first end and the last begins at
            // the end before the last: each is one side of a single cut.
            let side = |at: usize| {
                let (before, after) = tick.weights.split_at(at + 1);
                let one = Tick {
                    weights: vec![before.iter().sum(), after.iter().sum()],
                    length: tick.length,
                };
                rules::apart(&[held[at], tick.length], &one).map(|(furthest, _)| furthest)
            };
            if let Some(last) = tick.weights.len().checked_sub(2) {
                assert!(side(0) <= Some(slack) && side(last) <= Some(slack));
            }
        }
    }
    // Sizes 7, 0 and 3 against exact shares 4, 2 and 4: three, two and one
    // whole slots off.
    assert_eq!(
        rules::apart(&[7, 7, 10], &tick(&[2, 1, 2], 10)),
        Some((3, 6))
    );
}

#[test]
fn on_the_walk_holding_moves_each_end_up_to_its_band_at_the_peak_and_back() {
    let ticks = walk(&WEIGHTS, LINE);
    let peak = &ticks[LINE as usize - 1];
    assert_eq!(peak.length, LINE);
    for slack in SLACKS {
        let bands = rules::bands(peak, slack).expect("bands");
        let rises: u64 = bands.iter().map(|&(low, _)| low).sum();
        let run = rules::replay(Rule::Hold { slack }, &[0; WEIGHTS.len()], &ticks);
        assert_eq!(run.map(|run| run.shift), Some(2 * u128::from(rises)));
    }
}

#[test]
fn an_end_whose_bands_share_a_place_moves_one_way_and_no_further_than_them() {
    let (mut shared, mut disjoint) = (false, false);
    for (parts, slack) in [(5, 1), (5, 2), (5, 4), (20, 4), (20, 8), (20, 16), (80, 16)] {
        let ticks = jitter(&WEIGHTS, parts);
        let every: Vec<_> = ticks
            .iter()
            .map(|tick| rules::bands(tick, slack).expect("bands"))
            .collect();
        let start = opening(&ticks);
        let mut held = start.clone();
        let mut moved = vec![(0u64, 0u64); start.len()];
        for tick in &ticks {
            let ends = rules::place(Rule::Hold { slack }, &held, tick).expect("ends");
            for ((up, down), (&from, &to)) in moved.iter_mut().zip(held.iter().zip(&ends)) {
                *up += to.saturating_sub(from);
                *down += from.saturating_sub(to);
            }
            held = ends;
        }
        for (at, (&from, &(up, down))) in start.iter().zip(&moved).enumerate() {
            let low = every.iter().map(|bands| bands[at].0).max().expect("a tick");
            let high = every.iter().map(|bands| bands[at].1).min().expect("a tick");
            if low <= high {
                shared = true;
                assert_eq!(
                    (up, down),
                    (low.saturating_sub(from), from.saturating_sub(high))
                );
            } else {
                disjoint = true;
            }
        }
    }
    assert!(shared && disjoint);
}
