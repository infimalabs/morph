use super::rules::{Rule, moved, runs, saving_bound, spanned};

/// Whole numbers below a bound from a fixed made-up sequence.
fn sequence(seed: u64) -> impl FnMut(u64) -> u64 {
    let mut state = 0x9E37_79B9_7F4A_7C15u64.wrapping_add(seed);
    move |below| {
        state = state
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1);
        (state >> 33) % below
    }
}

/// Made-up inputs of up to thirty ticks: jumps anywhere below forty on even
/// seeds, steps of at most three either way on odd ones.
fn inputs(seed: u64) -> (u64, Vec<u64>) {
    let mut next = sequence(seed);
    let before = next(40);
    let mut at = before;
    let ticks = next(31);
    let values = (0..ticks).map(|_| {
        at = match seed % 2 {
            0 => next(40),
            _ => (at + next(7)).saturating_sub(3),
        };
        at
    });
    (before, values.collect())
}

const SEEDS: u64 = 4_000;

#[test]
fn each_rule_sets_the_size_it_says() {
    assert_eq!(Rule::Exact.size(9, 4), Some(4));
    let grid = |offset| Rule::Grid { step: 5, offset };
    // Points 0, 5, 10 and, two lower, 3, 8, 13.
    assert_eq!(grid(0).size(99, 5), Some(5));
    assert_eq!(grid(0).size(99, 6), Some(10));
    assert_eq!(grid(2).size(0, 0), Some(3));
    assert_eq!(grid(2).size(0, 3), Some(3));
    assert_eq!(grid(2).size(0, 4), Some(8));
    let hold = Rule::Hold { under: 2, over: 3 };
    for (held, size) in [(0, 8), (7, 8), (8, 8), (13, 13), (14, 13), (99, 13)] {
        assert_eq!(hold.size(held, 10), Some(size));
    }
    // Nothing is held below zero.
    assert_eq!(hold.size(0, 1), Some(0));
}

#[test]
fn a_grid_that_is_not_one_or_does_not_fit_is_refused() {
    let grid = |step, offset| Rule::Grid { step, offset };
    assert_eq!(grid(0, 0).size(0, 0), None);
    assert_eq!(grid(4, 4).size(0, 0), None);
    assert_eq!(grid(1, 0).size(0, u64::MAX), Some(u64::MAX));
    assert_eq!(grid(2, 0).size(0, u64::MAX), None);
    assert_eq!(grid(2, 1).size(0, u64::MAX), Some(u64::MAX));
    assert_eq!(moved(grid(0, 0), 0, &[]), None);
    let top = Rule::Hold { under: 1, over: 9 };
    assert_eq!(top.size(0, u64::MAX), Some(u64::MAX - 1));
    assert_eq!(top.size(u64::MAX, u64::MAX - 3), Some(u64::MAX));
}

#[test]
fn the_last_offset_grid_point_is_usable_even_if_the_next_multiple_is_not() {
    let top = u64::MAX;
    let odd = Rule::Grid { step: 2, offset: 1 };
    assert_eq!(moved(odd, top - 2, &[top - 1, top, top - 2]), Some(4));
    for step in [1, 2, 3, 9, top / 2, 1 << 63, top - 1, top] {
        for offset in [0, step / 2, step - 1] {
            let grid = Rule::Grid { step, offset };
            let (q, o) = (u128::from(step), u128::from(offset));
            for x in [0, 1, step - 1, step, top - 2, top - 1, top] {
                let point = (u128::from(x) + o).div_ceil(q) * q - o;
                assert_eq!(grid.size(0, x), u64::try_from(point).ok(), "{grid:?} {x}");
            }
        }
    }
}

#[test]
fn an_input_that_goes_nowhere_moves_nothing() {
    for rule in [
        Rule::Exact,
        Rule::Grid { step: 3, offset: 1 },
        Rule::Hold { under: 1, over: 1 },
    ] {
        assert_eq!(moved(rule, 7, &[]), Some(0));
        assert_eq!(moved(rule, 7, &[7, 7, 7]), Some(0));
    }
    assert!(runs(7, &[]).is_empty());
    assert!(runs(7, &[7, 7]).is_empty());
    assert_eq!(spanned(&[], 0), None);
    assert_eq!(spanned(&[7, 7], 1), None);
}

#[test]
fn runs_are_the_stretches_between_turns() {
    assert_eq!(runs(5, &[5, 6, 8, 8, 7, 9]), [3, 1, 2]);
    assert_eq!(runs(9, &[4]), [5]);
    assert_eq!(runs(0, &[u64::MAX, 0]), [u64::MAX, u64::MAX]);
    assert_eq!(saving_bound(&[3, 1, 2], 2), 5);
    assert_eq!(saving_bound(&[3, 1, 2], 0), 0);
    for seed in 0..SEEDS {
        let (before, inputs) = inputs(seed);
        let exact = moved(Rule::Exact, before, &inputs).expect("always possible");
        let lengths = runs(before, &inputs);
        assert_eq!(
            lengths.iter().map(|&run| u128::from(run)).sum::<u128>(),
            exact
        );
    }
}

#[test]
fn holding_saves_no_more_than_the_width_for_each_run() {
    let mut reached = 0;
    for seed in 0..SEEDS {
        let (before, inputs) = inputs(seed);
        let exact = moved(Rule::Exact, before, &inputs).expect("always possible");
        let lengths = runs(before, &inputs);
        for (under, over) in [(0, 0), (0, 1), (1, 0), (2, 3), (0, 8), (8, 0), (5, 5)] {
            let hold = Rule::Hold { under, over };
            let held = moved(hold, before, &inputs).expect("always possible");
            let bound = saving_bound(&lengths, under + over);
            assert!(held <= exact, "seed {seed}");
            assert!(exact - held <= bound, "seed {seed}");
            reached += u64::from(under + over > 0 && exact - held == bound && bound > 0);
        }
    }
    // The bound is met with equality on some of them, so it cannot be lowered.
    assert!(reached > 0);
}

#[test]
fn the_bound_holds_at_the_top_of_the_range() {
    let (top, hold) = (u64::MAX, Rule::Hold { under: 2, over: 3 });
    let inputs = [top - 9, top, top - 4, top - 5, top];
    let exact = moved(Rule::Exact, top, &inputs).expect("always possible");
    let held = moved(hold, top, &inputs).expect("always possible");
    assert_eq!(exact, 9 + 9 + 4 + 1 + 5);
    assert!(held <= exact && exact - held <= saving_bound(&runs(top, &inputs), 5));
}

#[test]
fn grids_summed_over_their_offsets_move_the_step_times_exact() {
    for seed in 0..SEEDS {
        let (before, inputs) = inputs(seed);
        let exact = moved(Rule::Exact, before, &inputs).expect("always possible");
        for step in 1..=9 {
            let grid = |offset| moved(Rule::Grid { step, offset }, before, &inputs);
            let all: u128 = (0..step).map(|offset| grid(offset).expect("fits")).sum();
            assert_eq!(all, u128::from(step) * exact, "seed {seed} step {step}");
        }
    }
}

/// What a rule moves in all when the input steps up one and back for
/// `ticks`, at every position below `range`.
fn wobbles(rule: Rule, range: u64, ticks: usize) -> u128 {
    let at = |at: u64| {
        let inputs: Vec<u64> = (1..=ticks).map(|tick| at + (tick % 2) as u64).collect();
        moved(rule, at, &inputs).expect("fits")
    };
    (0..range).map(at).sum()
}

#[test]
fn a_rule_that_reads_only_the_input_pays_for_wobbles_somewhere() {
    let (range, ticks) = (64u64, 100usize);
    assert_eq!(wobbles(Rule::Exact, range, ticks), u128::from(range) * 100);
    for step in 1..=9 {
        for offset in 0..step {
            let grid = wobbles(Rule::Grid { step, offset }, range, ticks);
            assert!(grid >= u128::from(range - (step - 1)) * 100);
        }
        // A holder with any width moves once at most at a position.
        let hold = Rule::Hold {
            under: 0,
            over: step,
        };
        assert!(wobbles(hold, range, ticks) <= u128::from(range));
    }
    let under = Rule::Hold { under: 1, over: 0 };
    assert_eq!(wobbles(under, range, ticks), 0);
    // Any table of sizes within a band of the input, not only a grid.
    for seed in 0..SEEDS {
        let mut next = sequence(seed);
        let (under, over) = (next(6), next(6));
        let size = |input: u64| input.saturating_sub(under) + next(under.min(input) + over + 1);
        let table: Vec<u64> = (0..=range).map(size).collect();
        let steps = table.windows(2);
        let paid: u64 = steps.map(|pair| pair[0].abs_diff(pair[1])).sum();
        assert!(paid >= range - (under + over), "seed {seed}");
    }
}

#[test]
fn two_holders_agree_once_the_input_has_spanned_the_width() {
    for seed in 0..SEEDS {
        let (_, inputs) = inputs(seed);
        for (under, over) in [(0, 0), (0, 4), (3, 0), (2, 3), (9, 9)] {
            let hold = Rule::Hold { under, over };
            let width = under + over;
            let by = spanned(&inputs, width);
            // Begun as far apart as two holders can be.
            let (mut low, mut high) = (0, u64::MAX);
            for (tick, &input) in inputs.iter().enumerate() {
                let apart = high - low;
                low = hold.size(low, input).expect("always possible");
                high = hold.size(high, input).expect("always possible");
                assert!(low <= high && high - low <= apart.min(width));
                if by.is_some_and(|by| tick >= by) {
                    assert_eq!(low, high, "seed {seed} tick {tick}");
                } else if inputs[..=tick].iter().all(|&input| input >= under) {
                    // With nothing cut off at zero they cannot agree sooner.
                    assert!(low < high, "seed {seed} tick {tick}");
                }
            }
        }
    }
}
