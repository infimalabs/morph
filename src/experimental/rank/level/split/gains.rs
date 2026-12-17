use super::{LevelClock, LevelError, Row};
use std::{collections::BTreeMap, vec::Vec};

/// Increase in [`super::split_distance`] from retrieving each lost transmission alone.
/// Returns `(one_based_delay, gain)` in time order, including zeros and ties.
/// An empty list means no transmission was lost. A zero gain is a priced
/// request, not a refusal. The mask says nothing about receipt values or
/// which samples were wrong.
///
/// For two requests, try each first delay, mark it received and price the
/// second on that mask. Joins sharing a run need not have additive gains.
/// The largest first gain need not belong to the best pair.
///
/// Gains use sensitivities summed from the mark. They can fit even when
/// [`super::split_distance`] overflows on a local sum. Neither calculation
/// guarantees that correction of actual readings will fit.
///
/// ```
/// use morph::experimental::rank::retransmission_gains;
/// let law = [1, 0, 0, 0, 1];
/// let gaps = [false, false, true, true];
/// assert_eq!(retransmission_gains(&law, &[0; 3], &gaps).unwrap(), [(1, 1), (2, 0)]);
/// ```
pub fn retransmission_gains(
    law: &[i64],
    differences: &[i128],
    arrived: &[bool],
) -> Result<Vec<(usize, usize)>, LevelError> {
    if arrived.iter().all(|&ok| ok) {
        super::super::validate(law, differences.len() + 1)?;
        return Ok(Vec::new());
    }
    let clock = LevelClock::new(law, differences)?;
    let mut gains = Vec::new();
    measure(clock, arrived, Some(&mut gains))?;
    Ok(gains)
}

// Distance needs only the current run. When pricing joins, keep its
// predecessor too, and measure both from the same origin across gaps.
pub(super) fn measure(
    mut clock: LevelClock<'_>,
    arrived: &[bool],
    mut gains: Option<&mut Vec<(usize, usize)>>,
) -> Result<usize, LevelError> {
    use LevelError::Overflow;
    let mut runs = arrived.split(|ok| !ok);
    let marked = runs.next().unwrap().len();
    let price_joins = gains.is_some();
    let mut count = Row::MARK;
    let mut baseline = 0_i128;
    let mut sum = 0_i128;
    let mut advance = |gap| {
        let read = clock.step()?;
        if !price_joins {
            // Keep the count and run-baseline width checks of split correction,
            // including the negation needed for a zero receipt.
            count = count.advance(read)?;
            if gap {
                baseline = 0;
                sum = 0;
                return Ok(0);
            }
            baseline = baseline.checked_add(read.baseline).ok_or(Overflow)?;
            baseline.checked_neg().ok_or(Overflow)?;
        }
        sum = sum.checked_add(read.coefficient).ok_or(Overflow)?;
        Ok::<_, LevelError>(sum)
    };

    let mut distance = 0;
    for _ in 0..marked {
        distance += usize::from(advance(false)? != 0);
    }
    let mut start = marked + 1;
    let mut left = BTreeMap::new();
    let mut left_max = 0;
    for run in runs {
        let mut right = BTreeMap::new();
        let mut right_max = 0;
        let mut merged_max = left_max;
        // Each missing edge starts a new run with one unanchored sample.
        for i in 0..=run.len() {
            let slope = advance(i == 0)?;
            let n = right.entry(slope).or_insert(0);
            *n += 1;
            right_max = right_max.max(*n);
            if !left.is_empty() {
                merged_max = merged_max.max(*n + left.get(&slope).copied().unwrap_or(0));
            }
        }
        distance += run.len() + 1 - right_max;
        if let Some(gains) = &mut gains {
            // The first join anchors the right run: only its zeros stay free.
            let gain = if left.is_empty() {
                right_max - right.get(&0).copied().unwrap_or(0)
            } else {
                left_max + right_max - merged_max
            };
            gains.push((start, gain));
            left = right;
            left_max = right_max;
            start += run.len() + 1;
        }
    }
    Ok(distance)
}

#[cfg(test)]
mod tests {
    use super::super::{SplitRepair, correct_split_counts, split_distance};
    use super::*;
    use std::vec;

    // Evolve actual histories one level apart. On each unmarked component
    // try every translation that makes at least one sample agree.
    fn separation(law: &[i64], differences: &[i128], arrived: &[bool]) -> usize {
        let samples = |level| {
            let mut v: Vec<_> = differences.iter().map(|d| d + level).collect();
            v.push(level);
            for i in 0..arrived.len() {
                let sum: i128 = law
                    .iter()
                    .zip(&v[i..])
                    .map(|(&p, x)| i128::from(p) * x)
                    .sum();
                v.push(-sum * i128::from(*law.last().unwrap()));
            }
            v
        };
        let delta: Vec<_> = samples(1)
            .iter()
            .zip(samples(0))
            .skip(differences.len())
            .map(|(a, b)| a - b)
            .collect();
        let mut cost = 0;
        let mut start = 0;
        for end in 1..=delta.len() {
            if end < delta.len() && arrived[end - 1] {
                continue;
            }
            let component = &delta[start..end];
            let choices = if start == 0 {
                &component[..1]
            } else {
                component
            };
            cost += choices
                .iter()
                .map(|offset| component.iter().filter(|x| *x != offset).count())
                .min()
                .unwrap();
            start = end;
        }
        cost
    }

    #[test]
    fn each_gain_matches_rejoining_just_that_edge() {
        for (law, differences) in [
            (&[-1, -1, 0, 1][..], &[-6, -3][..]),
            (&[1, 0, 1], &[0]),
            (&[1, 0, 0, 0, 1], &[0; 3]),
        ] {
            for len in 0..=8 {
                for mask in 0..1 << len {
                    let mut arrived: Vec<_> = (0..len).map(|i| mask >> i & 1 != 0).collect();
                    let distance = |a: &[bool]| split_distance(law, differences, a).unwrap();
                    let before = distance(&arrived);
                    assert_eq!(before, separation(law, differences, &arrived));
                    let gains = retransmission_gains(law, differences, &arrived).unwrap();
                    let mut gains = gains.into_iter();
                    for i in 0..len {
                        if !arrived[i] {
                            arrived[i] = true;
                            assert_eq!(gains.next(), Some((i + 1, distance(&arrived) - before)));
                            arrived[i] = false;
                        }
                    }
                    assert_eq!(gains.next(), None);
                }
            }
        }
    }

    #[test]
    fn distance_checks_local_width_but_joins_use_a_common_origin() {
        let law = [-1, 1, 1];
        let differences = [-(1_i128 << 126)];
        // At the gap the count is -2^126. The next difference is MIN,
        // which fits but cannot be negated for the local residual.
        assert_eq!(
            split_distance(&law, &differences, &[false, true]),
            Err(LevelError::Overflow)
        );
        assert_eq!(
            retransmission_gains(&law, &differences, &[false, true]).unwrap(),
            [(1, 0)]
        );
        assert_eq!(split_distance(&law, &differences, &[true, true]), Ok(1));
        let doubling = [0, -2, 1];
        assert_eq!(
            split_distance(&doubling, &[0], &[true; 127]),
            Err(LevelError::Overflow)
        );
        assert_eq!(
            retransmission_gains(&doubling, &[0], &[true; 127]),
            Ok(Vec::new())
        );
    }

    #[test]
    fn the_best_single_retransmission_misses_the_only_protecting_pair() {
        let law = [1, 0, 0, 0, 0, 1];
        let differences = [0; 4];
        let arrived = [false, false, true, true, true, false, true];
        let gains = |mask: &[bool]| retransmission_gains(&law, &differences, mask).unwrap();
        let first = gains(&arrived);
        assert_eq!(first, [(1, 1), (2, 0), (6, 2)]);
        assert_eq!(separation(&law, &differences, &arrived), 0);

        // Final distances by second request, even starting with zero gain.
        let pairs = [[(2, 5), (6, 3)], [(1, 5), (6, 2)], [(1, 3), (2, 2)]];
        for ((tick, gain), choices) in first.into_iter().zip(pairs) {
            let mut after = arrived;
            after[tick - 1] = true;
            let mut second = gains(&after).into_iter();
            for (other, distance) in choices {
                let mut both = after;
                both[other - 1] = true;
                assert_eq!(separation(&law, &differences, &both), distance);
                assert_eq!(second.next(), Some((other, distance - gain)));
                assert_eq!(split_distance(&law, &differences, &both), Ok(distance));
            }
            assert_eq!(second.next(), None);
        }

        // X⁵ + 1 negates each sample five ticks later. Corrupt the raw
        // samples before taking differences, never the trusted mark.
        let receipts = |level: i128, errors: [i128; 7]| {
            let mut samples = [level; 8];
            samples[1..=5].fill(-level);
            for (sample, error) in samples[1..].iter_mut().zip(errors) {
                *sample += error;
            }
            core::array::from_fn(|i| samples[i] - samples[i + 1])
        };
        let zero = receipts(0, [-2, 0, 0, 0, 0, 0, 0]);
        let one = receipts(1, [0, 0, 0, 0, 0, -2, -2]);
        let read = |tape: [i128; 7], requests: [usize; 2]| {
            core::array::from_fn::<_, 7, _>(|i| {
                (arrived[i] || requests.contains(&(i + 1))).then_some(tape[i])
            })
        };
        let greedy = read(zero, [6, 1]);
        assert_eq!(greedy, read(one, [6, 1]));
        let repair = |rows: &[Option<i128>]| correct_split_counts(&law, &differences, rows, 2);
        assert_eq!(repair(&greedy), Ok(SplitRepair::Ambiguous));
        let protected = read(zero, [1, 2]);
        assert_ne!(protected, read(one, [1, 2]));
        assert_eq!(
            repair(&protected),
            Ok(SplitRepair::Unique {
                history: vec![0; 5],
                cost: 1,
                faults: vec![1],
                tied: vec![],
            })
        );
    }

    #[test]
    fn the_same_edge_can_restore_one_sample_or_four() {
        let gains = |arrived| retransmission_gains(&[1, 0, 0, 0, 1], &[0; 3], arrived).unwrap();
        assert_eq!(gains(&[false, true, true, true]), [(1, 4)]);
        assert_eq!(gains(&[false, false, true, true]), [(1, 1), (2, 0)]);
        assert_eq!(gains(&[true, false, true, true]), [(2, 3)]);
    }

    #[test]
    fn equal_gains_do_not_require_equal_receipts() {
        let law = [0, -2, 1];
        let gains = retransmission_gains(&law, &[0], &[false, true, false]).unwrap();
        assert_eq!(gains, [(1, 1), (3, 1)]);
        let mut clock = LevelClock::new(&law, &[0]).unwrap();
        let receipts = [(); 3].map(|_| clock.step().unwrap().coefficient);
        assert_eq!(receipts, [-1, -2, -4]); // level one, baseline zero
        assert_eq!(
            retransmission_gains(&law, &[0], &[false; 127]),
            Err(LevelError::Overflow)
        );
        assert_eq!(
            retransmission_gains(&[0, 1], &[], &[]),
            Err(LevelError::InvalidInput)
        );
    }
}
