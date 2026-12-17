use std::vec::Vec;

mod correct;
mod delayed;
mod elapsed;
mod split;
pub use correct::{LevelRepair, correct_counts, correct_delayed};
pub use delayed::{LevelClock, LevelRead, Restoration, restore_delayed};
pub use elapsed::{Agreement, Elapsed, LostTimestamp};
pub use split::{SplitRepair, correct_split_counts, retransmission_gains, split_distance};

/// Why one more difference did not restore a unique integer history.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LevelError {
    /// Wrong window length or not a law of order `d >= 2` with leading coefficient ±1.
    /// Also returned for a missing difference when correcting raw counts.
    InvalidInput,
    /// Every supplied observation is compatible but insensitive to the level.
    Unobservable,
    /// No integer level matches the delayed difference under this law.
    Incompatible,
    /// An intermediate exceeded `i128` or a reconstructed reading exceeded `i64`.
    Overflow,
}

fn validate(law: &[i64], width: usize) -> Result<(), LevelError> {
    if width < 2 || law.len() != width + 1 || law.last().unwrap().unsigned_abs() != 1 {
        return Err(LevelError::InvalidInput);
    }
    Ok(())
}

fn solve(index: i128, rhs: i128) -> Result<i64, LevelError> {
    use LevelError::*;
    if index == 0 {
        return Err(if rhs == 0 { Unobservable } else { Incompatible });
    }
    if rhs.checked_rem(index).ok_or(Overflow)? != 0 {
        return Err(Incompatible);
    }
    i64::try_from(rhs / index).map_err(|_| Overflow)
}

fn history(differences: &[i128], level: i64) -> Result<Vec<i64>, LevelError> {
    use LevelError::Overflow;
    let mut words = Vec::with_capacity(differences.len() + 1);
    for &delta in differences {
        words.push(
            i64::try_from(i128::from(level).checked_add(delta).ok_or(Overflow)?)
                .map_err(|_| Overflow)?,
        );
    }
    words.push(level);
    Ok(words)
}

/// Restore `d` consecutive counts, oldest first, using one further difference.
///
/// Supply a known exact law in [`next_word`](super::next_word) order. Subtract
/// the newest count from each of its `d-1` predecessors to get `differences`.
/// At the very next tick take `delayed = newest - next`. Differences are wide
/// enough to subtract any two `i64` counts. The returned history ends **before**
/// that extra tick. For skipped observations use [`restore_delayed`].
///
/// For a monic law `P`, the undetermined common level enters the last equation
/// with coefficient `P(1)`. Only ±1 gives an integer inverse on arbitrary data.
/// A compatible residue does not certify the law; in particular, differences
/// alone cannot tell whether an unseen constant was added to the training feed.
///
/// ```
/// use morph::experimental::rank::{infer, restore_history};
/// let fit = infer(&[1, 2, 3, 3, 5, 6], 3).unwrap();
/// // Only the differences are available for the next history and its next tick.
/// assert_eq!(restore_history(&fit.law, &[-6, -3], -5).unwrap(), [8, 11, 14]);
/// ```
pub fn restore_history(
    law: &[i64],
    differences: &[i128],
    delayed: i128,
) -> Result<Vec<i64>, LevelError> {
    use LevelError::*;

    validate(law, differences.len() + 1)?;
    let (earlier, end) = law.split_at(differences.len());
    let [last, lead] = [end[0], end[1]].map(i128::from);
    // For newest level L, substitute L + difference, L, L - delayed.
    // Keep the original sign of the law, including a possible i64::MIN.
    let mut index = last + lead;
    let mut rhs = delayed.checked_mul(lead).ok_or(Overflow)?;
    for (&coefficient, &delta) in earlier.iter().zip(differences) {
        let c = i128::from(coefficient);
        index = index.checked_add(c).ok_or(Overflow)?;
        rhs = rhs
            .checked_sub(c.checked_mul(delta).ok_or(Overflow)?)
            .ok_or(Overflow)?;
    }
    let level = solve(index, rhs)?;
    i64::try_from(i128::from(level).checked_sub(delayed).ok_or(Overflow)?).map_err(|_| Overflow)?;
    history(differences, level)
}

#[cfg(test)]
mod tests {
    use super::{LevelError::*, restore_history};
    use crate::experimental::rank::infer;
    use std::vec::Vec;

    fn observe(window: &[i64]) -> (Vec<i128>, i128) {
        let [prior @ .., last, next] = window else {
            unreachable!()
        };
        let delta = prior
            .iter()
            .map(|&x| i128::from(x) - i128::from(*last))
            .collect();
        (delta, i128::from(*last) - i128::from(*next))
    }

    #[test]
    fn learned_plastic_restores_disjoint_histories_from_differences() {
        let training = [1, 2, 3, 3, 5, 6];
        let fit = infer(&training, 3).unwrap();
        assert_eq!(fit.law, [-1, -1, 0, 1]);
        for window in [8, 11, 14, 19, 25, 33, 44, 58].windows(4) {
            let (d, later) = observe(window);
            let recovered = restore_history(&fit.law, &d, later).unwrap();
            assert_eq!(recovered, window[..3]);
            assert_eq!(
                restore_history(&[1, 1, 0, -1], &d, later).unwrap(),
                recovered
            );
        }
    }

    #[test]
    fn a_quarter_turn_requires_parity_and_a_prior_law() {
        let train = [2, 3, -2, -3, 2, 3];
        let fit = infer(&train, 3).unwrap();
        let shifted = infer(&train.map(|x| x + 7), 3).unwrap();
        assert_eq!(fit.law, [1, 0, 1]);
        assert_eq!(shifted.law, [-1, 1, -1, 1]);
        let (d, later) = observe(&[-2, -3, 2]);
        assert_eq!(restore_history(&fit.law, &d, later).unwrap(), [-2, -3]);
        assert_eq!(restore_history(&fit.law, &d, later + 1), Err(Incompatible));
        assert_eq!((d, later), observe(&[5, 4, 9]));
    }

    #[test]
    fn a_unit_root_hides_the_level_even_after_another_period() {
        let law = infer(&[1, 3, 1, 3], 2).unwrap().law;
        assert_eq!(law, [-1, 0, 1]);
        // Both histories repeat these two windows forever.
        for w in [1, 3, 1, 3].windows(3) {
            let (d, later) = observe(w);
            assert_eq!(restore_history(&law, &d, later), Err(Unobservable));
            assert_eq!(restore_history(&law, &d, later + 1), Err(Incompatible));
            assert_eq!((d, later), observe(&[w[0] + 8, w[1] + 8, w[2] + 8]));
        }
    }

    #[test]
    fn wide_differences_are_not_wrapping_counts() {
        let turn = [1, 0, 1];
        let w = [i64::MAX, i64::MIN, -i64::MAX];
        let (d, later) = observe(&w);
        assert_eq!(restore_history(&turn, &d, later).unwrap(), w[..2]);
        assert_eq!(restore_history(&turn, &[], 0), Err(InvalidInput));
        assert_eq!(restore_history(&[1, 1], &[], 0), Err(InvalidInput));
        assert_eq!(restore_history(&[1, 0, 2], &[0], 0), Err(InvalidInput));
        assert_eq!(restore_history(&[2, 0, 1], &[i128::MAX], 0), Err(Overflow));
        assert_eq!(restore_history(&[-2, 0, 1], &[0], i128::MIN), Err(Overflow));
        assert_eq!(restore_history(&turn, &[0], 1 << 64), Err(Overflow));
    }
}
