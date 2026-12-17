use super::{LevelClock, LevelError::*, restore_delayed};
use crate::experimental::rank::{infer, next_word, restore_history};
use std::vec;

#[test]
fn plastic_loses_one_reading_not_one_transition() {
    let law = infer(&[1, 2, 3, 3, 5, 6], 3).unwrap().law;
    let delta = [-6, -3];
    let mut clock = LevelClock::new(&law, &delta).unwrap();
    let mut tape = vec![8, 11, 14];
    for (k, expected) in [-5, -6, -8, -11, -14, -19, -25, -33]
        .into_iter()
        .enumerate()
    {
        // Read the counts before each transition, including the marked
        // window and the clock just after the missed first receipt.
        let rows = clock.window().map(|row| row.at(14));
        assert!(rows.eq(tape[k..].iter().map(|&x| Ok(i128::from(x)))));
        let next = next_word(&law, &tape).unwrap();
        assert_eq!(next, tape[k] + tape[k + 1]);
        let observed = i128::from(*tape.last().unwrap()) - i128::from(next);
        assert_eq!(observed, expected);
        tape.push(next);
        let read = clock.step().unwrap();
        assert_eq!(read.at(14), Ok(observed));
        assert_eq!(
            read.level(observed),
            if k == 1 { Err(Unobservable) } else { Ok(14) }
        );
    }
    let restore = |obs: &[Option<i128>]| restore_delayed(&law, &delta, obs);
    assert_eq!(restore(&[None, Some(-6)]), Err(Unobservable));
    assert_eq!(restore(&[None, Some(-5), Some(-8)]), Err(Incompatible));
    let restored = restore(&[None, Some(-6), Some(-8)]).unwrap();
    assert_eq!(restored.history, tape[..3]);
    assert_eq!(restored.index, 1);
    assert_eq!(restore_history(&law, &delta, -8).unwrap(), [11, 14, 17]);
    assert_eq!(restore(&[Some(-5), None, Some(-9)]), Err(Incompatible));
}

#[test]
fn prediction_checks_both_intermediates_even_if_the_result_would_fit() {
    use super::LevelRead;
    let read = LevelRead {
        baseline: -1,
        coefficient: 1_i128 << 126,
    };
    assert_eq!(read.at(2), Err(Overflow));
    assert_eq!(read.at(-2), Err(Overflow));
    let blind = LevelRead {
        baseline: i128::MIN,
        coefficient: 0,
    };
    assert_eq!(blind.at(i64::MIN), Ok(i128::MIN));
    assert_eq!(blind.level(i128::MIN), Err(Unobservable));
}

#[test]
fn two_nonunits_give_a_division_free_inverse() {
    // Golden: 4,7,11,18,29,47. Negate the supplied law, not the data.
    for law in [[-1, -1, 1], [1, 1, -1]] {
        let mut clock = LevelClock::new(&law, &[-3]).unwrap();
        clock.step().unwrap();
        clock.step().unwrap();
        let a = clock.step().unwrap();
        let b = clock.step().unwrap();
        assert_eq!((a.coefficient, b.coefficient), (-2, -3));
        assert_eq!((-11 - a.baseline) - (-18 - b.baseline), 7);
        let restore = |obs: &[Option<i128>]| restore_delayed(&law, &[-3], obs);
        assert_eq!(restore(&[None, None, Some(-10)]), Err(Incompatible));
        assert_eq!(restore(&[None, None, Some(-11)]).unwrap().index, 2);
        let both = restore(&[None, None, Some(-11), Some(-18)]).unwrap();
        assert_eq!(both.index, 1);
        assert_eq!(both.history, [4, 7]);
    }
    // 4,7,-11 repeats. Every pair of neighboring sensitivities has gcd 3.
    let law = [1, 1, 1];
    for missing in 0..3 {
        let mut obs = [None; 5];
        for k in missing..missing + 2 {
            obs[k] = Some([18, -15, -3][k % 3]);
        }
        let answer = restore_delayed(&law, &[-3], &obs).unwrap();
        assert_eq!(answer.history, [4, 7]);
        assert_eq!(answer.index, 3);
    }
}

#[test]
fn the_blind_delays_are_exactly_the_missing_costs() {
    for d in 2..=8 {
        let mut law = vec![0; d + 1];
        law[..2].fill(-1);
        law[d] = 1;
        let last = (d - 1) * (d - 2);
        let mut clock = LevelClock::new(&law, &vec![0; d - 1]).unwrap();
        // d consecutive reachable costs suffice: appending the cost-d
        // letter then covers every later cost by induction.
        let mut counts = vec![0_i128; last + d];
        counts[0] = 1;
        let mut blind = vec![];
        for n in 0..counts.len() {
            for cost in [d - 1, d] {
                if n >= cost {
                    counts[n] += counts[n - cost];
                }
            }
            let read = clock.step().unwrap();
            assert_eq!(read.coefficient, -counts[n]);
            if read.coefficient == 0 {
                blind.push(n + 1);
            }
        }
        assert_eq!(blind.len(), last / 2);
        assert_eq!(blind.last().copied().unwrap_or(0), last);
        if d == 3 {
            assert_eq!(blind, [2]);
        }
    }
}

#[test]
fn blind_contradictions_and_word_limits_are_not_skips() {
    let alternate = |obs: &[Option<i128>]| restore_delayed(&[-1, 0, 1], &[-2], obs);
    assert_eq!(alternate(&[None, Some(-2), Some(2)]), Err(Unobservable));
    assert_eq!(alternate(&[Some(2), None, Some(3)]), Err(Incompatible));
    assert_eq!(restore_delayed(&[1, 1], &[], &[]), Err(InvalidInput));
    // The original words fit, but the missing tick is 2 * i64::MAX.
    let twice = [0, -2, 1];
    let value = -2 * i128::from(i64::MAX);
    assert_eq!(
        restore_delayed(&twice, &[0], &[None, Some(value)]),
        Err(Overflow)
    );
    let mut clock = LevelClock::new(&[i64::MIN, 0, -1], &[i128::MAX]).unwrap();
    assert_eq!(clock.step(), Err(Overflow));
    assert_eq!(clock.step(), Err(Overflow));
}

#[test]
fn resuming_keeps_the_missing_direction_even_on_refusal() {
    use super::LevelRead;
    let rows = [(7, 1), (11, i128::MAX)].map(|(baseline, coefficient)| LevelRead {
        baseline,
        coefficient,
    });
    assert!(matches!(
        LevelClock::from_window(&[-1, -1, 0, 1], &rows),
        Err(InvalidInput)
    ));
    let mut clock = LevelClock::from_window(&[-1, -1, 1], &rows).unwrap();
    assert_eq!(clock.step(), Err(Overflow));
    assert!(clock.window().eq(rows));
}
