//! Repair a known erasure or locate one wrong word with a held recurrence.
use super::eliminate;

// (E²−E−1)(E³−E−1), in oldest-to-newest order.
pub(super) const CHECK: [i64; 6] = [1, 2, 0, -2, -1, 1];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Reading {
    Any,
    One(i64),
    None,
}

// Ignore the erased slot, including its stored value. An all-known window must
// still agree; a coefficient of zero gives no constraint on the missing word.
pub(super) fn recover(check: &[i64], words: &[i64], hole: usize) -> Reading {
    let mut result = Reading::Any;
    for (start, window) in words.windows(check.len()).enumerate() {
        let (mut known, mut weight) = (0, 0);
        for (j, (&word, &c)) in window.iter().zip(check).enumerate() {
            if start + j == hole {
                weight = i128::from(c);
            } else {
                known += i128::from(c) * i128::from(word);
            }
        }
        if weight == 0 {
            if known != 0 {
                return Reading::None;
            }
        } else {
            if known % weight != 0 {
                return Reading::None;
            }
            let Ok(x) = i64::try_from(-known / weight) else {
                return Reading::None;
            };
            if matches!(result, Reading::One(previous) if previous != x) {
                return Reading::None;
            }
            result = Reading::One(x);
        }
    }
    result
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Diagnosis {
    Clean,
    Replace(usize, i64),
    Ambiguous,
    Incompatible,
}

// Each fault contributes its signed size times its column of check weights.
// The battery uses one to four overlapping rows with small integer weights;
// widen before multiplying or subtracting two full-width readings.
pub(super) fn diagnose(check: &[i64], words: &[i64], unit_only: bool) -> Diagnosis {
    let windows = words.windows(check.len());
    let mut rows = [0; 4];
    let syndrome = &mut rows[..windows.len()];
    for (r, window) in syndrome.iter_mut().zip(windows) {
        *r = window
            .iter()
            .zip(check)
            .map(|(&x, &c)| i128::from(x) * i128::from(c))
            .sum();
    }
    let column = |tick: usize, row: usize| {
        i128::from(check.get(tick.wrapping_sub(row)).copied().unwrap_or(0))
    };
    let Some(pivot) = syndrome.iter().position(|&x| x != 0) else {
        // The observed tape fits; a bad word on a completely blind tick fits too.
        if (0..words.len()).any(|i| (0..syndrome.len()).all(|j| column(i, j) == 0)) {
            return Diagnosis::Ambiguous;
        }
        return Diagnosis::Clean;
    };
    let mut result = Diagnosis::Incompatible;
    for (tick, &x) in words.iter().enumerate() {
        let c = column(tick, pivot);
        if c == 0 || syndrome[pivot] % c != 0 {
            continue;
        }
        let error = syndrome[pivot] / c;
        if (unit_only && error.abs() != 1)
            || !syndrome
                .iter()
                .enumerate()
                .all(|(j, &r)| r == error * column(tick, j))
        {
            continue;
        }
        if let Ok(value) = i64::try_from(i128::from(x) - error) {
            if result != Diagnosis::Incompatible {
                return Diagnosis::Ambiguous;
            }
            result = Diagnosis::Replace(tick, value);
        }
    }
    result
}

// Ordinary control: solve for both starting states from the first five words,
// then regenerate the tape from the two separate laws (no CHECK coefficients).
fn fits(words: &[i64]) -> bool {
    let mut state = eliminate(words[..5].try_into().unwrap());
    for &word in words {
        if state.sample() != Some(i128::from(word)) {
            return false;
        }
        state = state.step().unwrap();
    }
    true
}

pub(super) fn check_seed(words: &[i64]) {
    for n in [6, 7] {
        for hole in 0..n {
            let truth = words[hole]; // small signed seed census
            let mut trial: [i64; 7] = words[..7].try_into().unwrap();
            trial[hole] = 0;
            let recovered = recover(&CHECK, &trial[..n], hole);
            let blind = n == 6 && hole == 2;
            assert_eq!(
                recovered,
                if blind {
                    Reading::Any
                } else {
                    Reading::One(truth)
                }
            );
            for x in [truth - 1, truth, truth + 1] {
                trial[hole] = x;
                assert_eq!(fits(&trial[..n]), blind || x == truth);
            }
        }
    }
}

pub(super) fn controls() {
    // Distinct integer histories with identical observations outside the holes.
    for (n, changed) in [(6, [0, 0, 1, 0, 0, 0, 0]), (7, [2, 0, 0, 1, 0, 0, 0])] {
        assert!(fits(&[0; 7][..n]) && fits(&changed[..n]));
    }
    assert_eq!(recover(&CHECK, &[0, 0, 0, 0, 0, 1], 1), Reading::None); // half a unit
    assert_eq!(recover(&CHECK, &[0, 0, 0, 0, 0, 1], 2), Reading::None); // inconsistent blind row
    assert_eq!(recover(&CHECK, &[0, 0, 0, 0, 0, 0, 1], 1), Reading::None); // conflicting rows
    assert_eq!(
        recover(&CHECK, &[0, i64::MIN, 0, 0, 0, 0], 0),
        Reading::None
    ); // outside i64
    println!(
        "known hole: 5 of 6 positions recover from five retained words; at tick 2 any word fits a compatible row"
    );
    println!(
        "6 retained out of 7 recover every single hole; erasing ticks 0 and 3 hides the difference [2,0,0,1,0,0,0]"
    );
    let received = [2, 0, 0, 0, 0, 0, 0, -2];
    assert_eq!(
        diagnose(&CHECK, &received[..7], false),
        Diagnosis::Ambiguous
    );
    assert_eq!(
        diagnose(&CHECK, &received[..7], true),
        Diagnosis::Replace(3, 1)
    );
    assert_eq!(diagnose(&CHECK, &received, false), Diagnosis::Replace(3, 1));
    println!(
        "unknown bad tick: {received:?} needs 0 -> 1 at tick 3; its first seven alone also allow 2 -> 0 at tick 0 unless only a unit fault was possible"
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::signed::{LONG, SHORT, corrections, launch, receive};

    #[test]
    fn rewrite_delay_starts_at_the_hole_not_at_the_first_decisive_check() {
        const HOLE: usize = 2;
        // Provisionally send one rewrite for a missing 1. The alternative
        // waits for a unique fill, then sends only if the fill is 1.
        for truth in [0, 1] {
            let mut tape = [0, 0, truth, 0, 0, 0, -2 * truth];
            assert!(fits(&tape));
            tape[HOLE] = 0;
            let mut sent = [(HOLE, 1), (0, 0), (0, 0)];
            let (tick, fill) = (HOLE..tape.len())
                .find_map(|t| match recover(&CHECK, &tape[..=t], HOLE) {
                    Reading::Any => None,
                    Reading::One(value) => Some((t, value)),
                    Reading::None => panic!("inconsistent history"),
                })
                .unwrap();
            assert_eq!((tick, fill), (6, truth));
            let [now, _] = corrections(tick - HOLE);
            for (slot, (lag, count)) in sent[1..].iter_mut().zip(now) {
                *slot = (HOLE + lag, count * (1 - fill));
            }
            let original = launch(&sent[..1], LONG, SHORT);
            let revised = launch(&sent, LONG, SHORT);
            let waited = launch(&[(tick, fill)], LONG, SHORT);
            for lags in [SHORT, [1, 2]] {
                let raw = receive(&original, lags);
                let corrected = receive(&revised, lags);
                let late = receive(&waited, lags);
                assert_eq!(corrected[..=tick], raw[..=tick]);
                assert_eq!(raw[HOLE + 1], 1);
                assert!(late[..=tick].iter().all(|&x| x == 0));
                if fill == 1 {
                    assert_eq!(corrected, raw);
                    assert_eq!(late[tick..], raw[HOLE..HOLE + late.len() - tick]);
                } else {
                    assert_eq!(late, [0; 32]);
                    let tail = if lags == SHORT {
                        assert!(raw[tick + 1..].iter().all(|&x| x == 0));
                        &[-5, 2, 3][..]
                    } else {
                        assert_eq!(raw[tick + 1..tick + 6], [1, 1, 2, 3, 5]);
                        &[-4, -2, 2, 3][..]
                    };
                    let end = tick + 1 + tail.len();
                    assert_eq!(&corrected[tick + 1..end], tail);
                    assert!(corrected[end..].iter().all(|&x| x == 0));
                }
            }
        }
    }

    // Delete one slot. Separate the two seed histories with 0 and 1 in the
    // slot: each forecast discrepancy is affine in the missing value. Solve
    // one nonconstant equation, then replay every tick to check the solution.
    fn refit(mut tape: [i64; 8], n: usize, tick: usize) -> Option<i64> {
        let gaps = |mut tape: [i64; 8], fill| {
            tape[tick] = fill;
            let mut state = eliminate(tape[..5].try_into().unwrap());
            tape.map(|x| {
                let gap = state.sample().unwrap() - i128::from(x);
                state = state.step().unwrap();
                gap
            })
        };
        let (a, b) = (gaps(tape, 0), gaps(tape, 1));
        let i = (5..n).find(|&i| a[i] != b[i]).unwrap();
        let v = i64::try_from(-a[i] / (b[i] - a[i])).ok()?;
        tape[tick] = v;
        fits(&tape[..n]).then_some(v)
    }

    #[test]
    fn repairs_agree_with_deletion_and_separate_history_refits() {
        for seed in [[0; 5], [-2, 1, 0, 3, -4], [2, -3, 1, 0, 4]] {
            let mut state = eliminate(seed);
            let clean: [i64; 8] = std::array::from_fn(|_| {
                let x = state.sample().unwrap() as i64;
                state = state.step().unwrap();
                x
            });
            for n in [7, 8] {
                assert_eq!(diagnose(&CHECK, &clean[..n], false), Diagnosis::Clean);
                for tick in 0..n {
                    for error in [-29, -2, -1, 1, 2, 31] {
                        let mut seen = clean;
                        seen[tick] += error;
                        for unit in [true, false] {
                            let mut candidates = (0..n).filter_map(|j| {
                                let v = refit(seen, n, j)?;
                                (!unit || seen[j].abs_diff(v) == 1)
                                    .then_some(Diagnosis::Replace(j, v))
                            });
                            let first = candidates.next().unwrap_or(Diagnosis::Incompatible);
                            let expected = if candidates.next().is_some() {
                                Diagnosis::Ambiguous
                            } else {
                                first
                            };
                            assert_eq!(diagnose(&CHECK, &seen[..n], unit), expected);
                            if error.abs() == 1 && unit || n == 8 && !unit {
                                assert_eq!(expected, Diagnosis::Replace(tick, clean[tick]));
                            }
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn one_fault_promise_and_word_width_matter() {
        let other = [2, 0, 0, 1, 0, 0, 0, -2];
        assert!(fits(&other));
        // Two changes from zero, one from `other`: no one-fault reader can tell.
        assert_eq!(
            diagnose(&CHECK, &[2, 0, 0, 1, 0, 0, 0, 0], false),
            Diagnosis::Replace(7, -2)
        );
        assert_eq!(
            diagnose(&CHECK, &[1, 1, 0, 0, 0, 0, 0, 0], false),
            Diagnosis::Incompatible
        );
        assert_eq!(
            diagnose(&CHECK, &[0, 0, 0, 0, 1, 1, 3, i64::MIN], false),
            Diagnosis::Replace(7, 5)
        );
        let m = i64::MAX / 5 + 1;
        assert_eq!(
            diagnose(&CHECK, &[0, 0, 0, 0, m, m, 3 * m, 0], false),
            Diagnosis::Incompatible
        );
    }

    #[test]
    fn an_unread_phase_is_not_a_clean_bill_of_health() {
        // Second difference at stride three: every affine tape satisfies it.
        let row = [1, 0, 0, -2, 0, 0, 1];
        let tape: [i64; 10] = std::array::from_fn(|i| 3 * i as i64 - 12);
        assert_eq!(recover(&row, &tape[..7], 1), Reading::Any);
        assert_eq!(diagnose(&row, &tape[..7], true), Diagnosis::Ambiguous);
        let mut bad = tape;
        bad[1] += 1;
        assert_eq!(diagnose(&row, &bad[..7], true), Diagnosis::Ambiguous);
        bad = tape;
        bad[3] += 31;
        assert_eq!(recover(&row, &bad, 3), Reading::One(-3));
        assert_eq!(diagnose(&row, &bad, false), Diagnosis::Replace(3, -3));
        assert_eq!(diagnose(&row, &tape, false), Diagnosis::Clean);
    }
}
