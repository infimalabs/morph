use super::{SplitRepair::*, correct_split_counts, split_distance};
use crate::experimental::rank::{LevelError::*, LevelRepair, correct_counts};
use std::{vec, vec::Vec};

const PLASTIC: [i64; 4] = [-1, -1, 0, 1];
const DELTA: [i128; 2] = [-6, -3];

// Plastic counts after the marked history, starting with its newest count.
fn tape(level: i128, ticks: usize) -> Vec<i128> {
    let mut words = vec![level - 6, level - 3, level];
    while words.len() < ticks + 3 {
        let n = words.len();
        words.push(words[n - 2] + words[n - 3]);
    }
    words.split_off(2)
}

fn receipts(samples: &[i128], arrived: &[bool]) -> Vec<Option<i128>> {
    let pairs = samples.windows(2).zip(arrived);
    pairs
        .map(|(pair, &arrived)| arrived.then(|| pair[0] - pair[1]))
        .collect()
}

// Direct replay: at most one wrong sample after the mark explains every
// receipt. Sample `bad` moves receipt `bad` by -e and the next by +e.
fn explains(clean: &[i128], rows: &[Option<i128>]) -> bool {
    let surprise = |j: usize| rows[j - 1].map(|y| y - clean[j - 1]);
    (0..=rows.len()).any(|bad| {
        let error = match bad {
            0 => 0,
            _ => surprise(bad).map_or_else(
                || {
                    (bad < rows.len())
                        .then(|| surprise(bad + 1))
                        .flatten()
                        .unwrap_or(0)
                },
                |d| -d,
            ),
        };
        (1..=rows.len()).all(|j| {
            let expected = if j == bad {
                -error
            } else if j == bad + 1 {
                error
            } else {
                0
            };
            surprise(j).is_none_or(|d| d == expected)
        })
    })
}

#[test]
fn distance_and_direct_replay_agree_on_one_bad_sample_across_gaps() {
    for ticks in 1..=7 {
        let mut samples = tape(14, ticks);
        let candidates: Vec<_> = (-40..=70)
            .map(|level| {
                let clean: Vec<_> = tape(level, ticks)
                    .windows(2)
                    .map(|pair| pair[0] - pair[1])
                    .collect();
                (level, clean)
            })
            .collect();
        for mask in 0..1_u32 << ticks {
            let arrived: Vec<bool> = (0..ticks).map(|i| mask >> i & 1 == 1).collect();
            let distance = split_distance(&PLASTIC, &DELTA, &arrived).unwrap();
            let mut tie = false;
            for bad in 0..=ticks {
                for error in -20..=20_i128 {
                    if (bad == 0) != (error == 0) {
                        continue;
                    }
                    let original = samples[bad];
                    samples[bad] += error;
                    let rows = receipts(&samples, &arrived);
                    samples[bad] = original;
                    let fits: Vec<_> = candidates
                        .iter()
                        .filter_map(|(level, clean)| explains(clean, &rows).then_some(*level))
                        .collect();
                    assert!(fits.contains(&14));
                    // Isolated samples and the mark never reach a receipt.
                    let seen = bad > 0 && (arrived[bad - 1] || arrived.get(bad) == Some(&true));
                    match correct_split_counts(&PLASTIC, &DELTA, &rows, 1).unwrap() {
                        Unique {
                            history,
                            cost,
                            faults,
                            tied,
                        } => {
                            assert_eq!((history, &fits[..]), (vec![8, 11, 14], &[14][..]));
                            assert_eq!(cost, usize::from(seen));
                            assert_eq!(faults.contains(&bad) || tied.contains(&bad), seen);
                        }
                        Ambiguous => {
                            assert!(fits.len() > 1, "{arrived:?} {bad} {error}");
                            tie = true;
                        }
                        NoFit => panic!("{arrived:?} {bad} {error}"),
                    }
                }
            }
            assert_eq!(tie, distance <= 2, "{arrived:?}");
        }
    }
}

#[test]
fn blind_runs_lone_samples_and_open_ends() {
    let distance = |arrived: &[bool]| split_distance(&PLASTIC, &DELTA, arrived).unwrap();
    // Complete: partial sums -1,-1,-2,-3 are all nonzero.
    assert_eq!(distance(&[true; 4]), 4);
    // Without the first receipt, the blind second step joins two equal sums.
    assert_eq!(distance(&[false, true, true, true]), 2);
    assert_eq!(distance(&[false, true, false, true]), 1);
    // Sample 3 is joined to nothing.
    assert_eq!(distance(&[true, true, false, false, true]), 3);
    // One wrong sample in a blind run costs one fault at every level, but
    // the run from sample 3 still fixes the level.
    let mut samples = tape(14, 4);
    samples[2] += 3;
    let rows = receipts(&samples, &[false, true, false, true]);
    assert_eq!(
        correct_split_counts(&PLASTIC, &DELTA, &rows, 1),
        Ok(Unique {
            history: vec![8, 11, 14],
            cost: 1,
            faults: vec![],
            tied: vec![1, 2]
        })
    );
    assert_eq!(correct_split_counts(&PLASTIC, &DELTA, &rows, 0), Ok(NoFit));
    // A wrong lone sample is invisible: the level stays unique and clean.
    let mut samples = tape(14, 5);
    samples[3] += 7;
    let rows = receipts(&samples, &[true, true, false, false, true]);
    assert_eq!(
        correct_split_counts(&PLASTIC, &DELTA, &rows, 1),
        Ok(Unique {
            history: vec![8, 11, 14],
            cost: 0,
            faults: vec![],
            tied: vec![]
        })
    );
}

#[test]
fn a_unique_level_can_leave_the_wrong_sample_open() {
    // Three clean receipts fix 14. After a gap, sample 5 reads one high.
    let mut samples = tape(14, 6);
    samples[5] += 1;
    let check = |arrived: &[bool]| {
        let rows = receipts(&samples[..=arrived.len()], arrived);
        correct_split_counts(&PLASTIC, &DELTA, &rows, 1)
    };
    // At the open end, samples 4 and 5 differ by one more than predicted.
    assert_eq!(
        check(&[true, true, true, false, true]),
        Ok(Unique {
            history: vec![8, 11, 14],
            cost: 1,
            faults: vec![],
            tied: vec![4, 5]
        })
    );
    // Sample 6 agrees with sample 4, so 5 is wrong.
    assert_eq!(
        check(&[true, true, true, false, true, true]),
        Ok(Unique {
            history: vec![8, 11, 14],
            cost: 1,
            faults: vec![5],
            tied: vec![]
        })
    );
    // Lose the second receipt instead: 14 and 15 tie at one fault each.
    let rows = [Some(-6), None, Some(-8)];
    assert_eq!(
        correct_split_counts(&PLASTIC, &DELTA, &rows, 1),
        Ok(Ambiguous)
    );
}

fn agree(law: &[i64], differences: &[i128], rows: &[Option<i128>], budget: usize) {
    let linear = correct_counts(law, differences, rows, budget);
    let split = correct_split_counts(law, differences, rows, budget);
    match (linear, split) {
        (
            Ok(LevelRepair::Unique {
                history,
                mismatches,
            }),
            Ok(Unique {
                history: same,
                cost,
                faults,
                tied,
            }),
        ) => {
            assert_eq!((history, &mismatches), (same, &faults));
            assert_eq!((cost, tied), (faults.len(), vec![]));
        }
        (Ok(LevelRepair::Ambiguous), Ok(Ambiguous)) | (Ok(LevelRepair::NoFit), Ok(NoFit)) => (),
        (Err(a), Err(b)) => assert_eq!(a, b),
        pair => panic!("{rows:?} {budget}: {pair:?}"),
    }
}

#[test]
fn complete_receipts_agree_with_cumulative_correction() {
    for ticks in 1..=7 {
        for bad in 1..=ticks {
            for error in -20..=20_i128 {
                let mut samples = tape(14, ticks);
                samples[bad] += error;
                let rows = receipts(&samples, &vec![true; ticks]);
                for budget in 0..=2 {
                    agree(&PLASTIC, &DELTA, &rows, budget);
                }
            }
        }
    }
    // X²+1 with equal initial counts: step 3 sees the level but its sum does not.
    for rows in [
        [Some(14), Some(0), Some(-12)],
        [Some(14), Some(2), Some(-16)],
    ] {
        agree(&[1, 0, 1], &[0], &rows, 1);
    }
}

#[test]
fn complete_receipts_check_the_sum_but_replay_only_the_winner() {
    // Sample 1 of an all-zero doubling tape reads 3. Extending its vote
    // to tick 126 would multiply 3 by 1 - 2^126, outside i128.
    let mut rows = [Some(0); 126];
    rows[0] = Some(-3);
    rows[1] = Some(3);
    let doubling = [0, -2, 1];
    agree(&doubling, &[0], &rows, 1);
    assert_eq!(
        correct_split_counts(&doubling, &[0], &rows, 1),
        Ok(Unique {
            history: vec![0, 0],
            cost: 1,
            faults: vec![1],
            tied: vec![]
        })
    );

    // Baseline 1 at both steps: residuals would fit, but the received sum does not.
    let rows = [Some(i128::MAX), Some(1)];
    let line = [1, -2, 1];
    agree(&line, &[1], &rows, 0);
    assert_eq!(correct_split_counts(&line, &[1], &rows, 0), Err(Overflow));
}

#[test]
fn a_losing_vote_before_a_gap_need_not_extend_to_the_end() {
    let mut rows = [Some(0); 126];
    rows[..3].copy_from_slice(&[Some(-3), Some(3), None]);
    assert_eq!(
        correct_split_counts(&[0, -2, 1], &[0], &rows, 1),
        Ok(Unique {
            history: vec![0, 0],
            cost: 1,
            faults: vec![1],
            tied: vec![]
        })
    );
}

#[test]
fn simultaneous_meetings_in_one_run_cannot_share_two_offsets() {
    // The first three receipts fix level zero. The last four samples
    // have residuals 0,0,1,1 there, hence two equally good offsets.
    let rows = [Some(0), Some(0), Some(0), None, Some(0), Some(1), Some(0)];
    let check = |budget| correct_split_counts(&[0, -2, 1], &[0], &rows, budget);
    assert_eq!(check(1), Ok(NoFit));
    assert_eq!(
        check(2),
        Ok(Unique {
            history: vec![0, 0],
            cost: 2,
            faults: vec![],
            tied: vec![4, 5, 6, 7]
        })
    );
}

#[test]
fn a_gap_resets_the_received_sum_but_not_the_clock() {
    // Each predicted difference is 1. Subtracting it before summing would
    // hide MAX + 1 in the second run. A loss between the values separates them.
    let check = |rows: &[Option<i128>]| correct_split_counts(&[1, -2, 1], &[1], rows, 0);
    let high = Some(i128::MAX);
    assert_eq!(check(&[high, Some(1)]), Err(Overflow));
    assert_eq!(check(&[None, high, Some(1)]), Err(Overflow));
    assert_eq!(check(&[high, None, Some(1)]), Ok(NoFit));
}

#[test]
fn overflow_refuses_instead_of_rejecting_a_level() {
    let huge = [Some(i128::MAX), Some(1)];
    assert_eq!(
        correct_split_counts(&[0, -1, 1], &[0], &huge, 2),
        Err(Overflow)
    );
    let huge = [None, Some(i128::MAX), Some(1)];
    assert_eq!(
        correct_split_counts(&[0, -1, 1], &[0], &huge, 2),
        Err(Overflow)
    );
    // Samples 2 and 3 agree only at a level beyond i64: refuse, not NoFit.
    let far = [None, None, Some(1 << 70)];
    assert_eq!(
        correct_split_counts(&PLASTIC, &DELTA, &far, 0),
        Err(Overflow)
    );
    // One exact level, then a lone count outside the word range.
    let rows = [Some(-i128::from(i64::MAX / 2)), None];
    assert_eq!(
        correct_split_counts(&[0, -2, 1], &[0], &rows, 0),
        Err(Overflow)
    );
    assert_eq!(split_distance(&[0, 1], &[], &[]), Err(InvalidInput));
}
