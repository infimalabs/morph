use super::{LevelError::*, LevelRepair::*, correct_counts, correct_delayed};
use crate::experimental::rank::{LevelClock, next_word};
use std::vec;

const PLASTIC: [i64; 4] = [-1, -1, 0, 1];
const DELTA: [i128; 2] = [-6, -3];

#[test]
fn one_corruption_can_name_another_integer_level() {
    let mut clock = LevelClock::new(&PLASTIC, &DELTA).unwrap();
    let mut tape = vec![8, 11, 14];
    let mut rows = [None; 8];
    for (i, row) in rows.iter_mut().enumerate() {
        let read = clock.step().unwrap();
        let next = next_word(&PLASTIC, &tape).unwrap();
        if i >= 5 {
            assert_eq!(read.coefficient, [-2, -2, -3][i - 5]);
            *row = Some(i128::from(tape[i + 2] - next));
        }
        tape.push(next);
    }
    for i in 5..8 {
        for change in [1, -6] {
            let mut received = rows;
            *received[i].as_mut().unwrap() += change;
            let answer = correct_delayed(&PLASTIC, &DELTA, &received, 1);
            assert_eq!(
                answer,
                Ok(Unique {
                    history: tape[..3].to_vec(),
                    mismatches: vec![i + 1],
                })
            );
        }
    }
    // One high raw sample decreases the incoming difference and increases the next.
    rows[5] = Some(-20);
    rows[6] = Some(-24);
    assert_eq!(correct_delayed(&PLASTIC, &DELTA, &rows, 1), Ok(NoFit));
    assert_eq!(
        correct_delayed(&PLASTIC, &DELTA, &rows, 2),
        Ok(Unique {
            history: vec![8, 11, 14],
            mismatches: vec![6, 7],
        })
    );
}

#[test]
fn distance_and_integer_index_are_different_tests() {
    let mut rows = [None; 8];
    rows[5] = Some(-19);
    rows[6] = Some(-25);
    // Gcd two, only level 14 agrees with even one of the rows.
    assert_eq!(
        correct_delayed(&PLASTIC, &DELTA, &rows, 1),
        Ok(Unique {
            history: vec![8, 11, 14],
            mismatches: vec![],
        })
    );
    // Gcd one, delay 7 says 14 and delay 8 says 15.
    rows[5] = None;
    rows[7] = Some(-36);
    assert_eq!(correct_delayed(&PLASTIC, &DELTA, &rows, 1), Ok(Ambiguous));
    assert_eq!(correct_delayed(&PLASTIC, &DELTA, &rows, 0), Ok(NoFit));
    // Three informative rows with gcd three still correct a whole false vote.
    let rows = [Some(18), Some(-12), None, Some(18)];
    assert_eq!(
        correct_delayed(&[1, 1, 1], &[-3], &rows, 1),
        Ok(Unique {
            history: vec![4, 7],
            mismatches: vec![2],
        })
    );
}

#[test]
fn blind_disagreement_spends_budget_without_voting() {
    let check = |rows: &[Option<i128>], b| correct_delayed(&PLASTIC, &DELTA, rows, b);
    assert_eq!(check(&[None, Some(-6)], 0), Ok(Ambiguous));
    assert_eq!(check(&[None, Some(-5)], 0), Ok(NoFit));
    assert_eq!(check(&[None, Some(-5)], 1), Ok(Ambiguous));
    assert_eq!(check(&[None, None, Some(-8)], 1), Ok(Ambiguous));
    assert_eq!(
        check(&[None, Some(-5), Some(-8)], 1),
        Ok(Unique {
            history: vec![8, 11, 14],
            mismatches: vec![2],
        })
    );
}

#[test]
fn refusal_is_not_a_spendable_mismatch() {
    let rows = [Some(-5), None, Some(-8), Some(i128::MAX)];
    assert_eq!(correct_delayed(&PLASTIC, &DELTA, &rows, 1), Err(Overflow));
    assert_eq!(correct_delayed(&[0, 1], &[], &[], 1), Err(InvalidInput));
    // One exact level, then a skipped transition outside the word range.
    let rows = [Some(-i128::from(i64::MAX / 2)), None];
    assert_eq!(correct_delayed(&[0, -2, 1], &[0], &rows, 0), Err(Overflow));
}

#[test]
fn one_bad_count_is_one_vote_even_at_the_open_end() {
    for bad in 1..=3 {
        let mut samples = [14_i128, 19, 25, 33];
        samples[bad] += 1;
        let rows = core::array::from_fn::<_, 3, _>(|i| Some(samples[i] - samples[i + 1]));
        assert_eq!(
            correct_counts(&PLASTIC, &DELTA, &rows, 1),
            Ok(Unique {
                history: vec![8, 11, 14],
                mismatches: vec![bad]
            })
        );
        assert_eq!(correct_delayed(&PLASTIC, &DELTA, &rows, 2), Ok(Ambiguous));
    }
}

#[test]
fn blind_steps_and_blind_sums_are_different() {
    // Equal initial counts under X²+1: coefficients 2,0,-2; sums 2,2,0.
    let check = |rows: &[Option<i128>]| correct_counts(&[1, 0, 1], &[0], rows, 1);
    let rows = [Some(14), Some(0), Some(-12)];
    assert_eq!(
        check(&rows),
        Ok(Unique {
            history: vec![7, 7],
            mismatches: vec![3]
        })
    );
    // One vote for 7 and one for 8. A zero cumulative third reading cannot decide.
    let tied = [Some(14), Some(2), Some(-16)];
    assert_eq!(check(&tied), Ok(Ambiguous));
    assert_eq!(check(&[Some(14), Some(2), Some(-15)]), Ok(NoFit));
}

#[test]
fn a_gap_or_unrepresentable_sum_is_not_a_bad_sample() {
    let gap = [None, Some(-6)];
    assert_eq!(correct_counts(&PLASTIC, &DELTA, &gap, 1), Err(InvalidInput));
    assert_eq!(correct_delayed(&PLASTIC, &DELTA, &gap, 0), Ok(Ambiguous));
    // Closing up the gap gives a plausible but false first reading.
    assert_eq!(
        correct_counts(&PLASTIC, &DELTA, &gap[1..], 0),
        Ok(Unique {
            history: vec![9, 12, 15],
            mismatches: vec![]
        })
    );
    let huge = [Some(i128::MAX), Some(1)];
    assert_eq!(correct_counts(&[0, -1, 1], &[0], &huge, 2), Err(Overflow));
}
