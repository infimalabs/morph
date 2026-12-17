use super::{LevelClock, LevelError, delayed::Channel, history};
use std::{collections::BTreeMap, vec::Vec};

/// Integer histories consistent with a bounded number of faults in the chosen channel.
#[derive(Debug, PartialEq, Eq)]
pub enum LevelRepair {
    /// Exactly one level fits the budget.
    Unique {
        /// Original counts in time order, ending at the marked level.
        history: Vec<i64>,
        /// One-based delays of wrong transmissions or wrong raw counts, respectively.
        mismatches: Vec<usize>,
    },
    /// At least two levels fit, including when all levels fit.
    Ambiguous,
    /// Even the best level exceeds the budget.
    NoFit,
}

/// As in [`super::restore_delayed`], but up to `budget` observed differences
/// may be wrong. Trust the law, initial differences and clock. One corrupted
/// raw count can affect **two** observations. `None` advances time for free.
/// For a trusted transmitter and faulty sensor use [`correct_counts`] instead.
///
/// Each nonblind observation either supports one integer level or contradicts
/// all of them. More than `2 * budget` such observations guarantee uniqueness
/// if a fit exists. Word limits never break ties: an overflowing calculation,
/// vote or reconstructed tape returns [`LevelError::Overflow`].
///
/// ```
/// use morph::experimental::rank::{correct_delayed, LevelRepair};
/// let rows = [Some(-5), None, Some(-9), Some(-11)];
/// let answer = correct_delayed(&[-1, -1, 0, 1], &[-6, -3], &rows, 1).unwrap();
/// assert_eq!(answer, LevelRepair::Unique {
///     history: vec![8, 11, 14], mismatches: vec![3],
/// });
/// ```
pub fn correct_delayed(
    law: &[i64],
    differences: &[i128],
    observations: &[Option<i128>],
    budget: usize,
) -> Result<LevelRepair, LevelError> {
    repair(
        law,
        differences,
        observations,
        budget,
        Channel::Transmissions,
    )
}

/// Correct up to `budget` wrong **counts** sampled after the trusted mark.
/// As in [`correct_delayed`], supply previous minus new at each delay. Here
/// the transmitter differences the sampled counts exactly, so one wrong
/// count can affect two transmissions. Any `None` breaks the cumulative sum
/// and returns [`LevelError::InvalidInput`]; [`super::correct_split_counts`]
/// keeps the clock running across it. Mismatches name raw sample delays.
///
/// The cumulative sensitivity is the sum of the step coefficients through
/// that delay. More than `2 * budget` nonzero sums guarantee at most one fit.
///
/// ```
/// use morph::experimental::rank::{correct_counts, LevelRepair};
/// // Sample 20 instead of 19, then 25 and 33 correctly.
/// let rows = [Some(-6), Some(-5), Some(-8)];
/// assert_eq!(correct_counts(&[-1, -1, 0, 1], &[-6, -3], &rows, 1).unwrap(),
///     LevelRepair::Unique { history: vec![8, 11, 14], mismatches: vec![1] });
/// ```
pub fn correct_counts(
    law: &[i64],
    differences: &[i128],
    observations: &[Option<i128>],
    budget: usize,
) -> Result<LevelRepair, LevelError> {
    repair(law, differences, observations, budget, Channel::counts())
}

fn repair(
    law: &[i64],
    differences: &[i128],
    observations: &[Option<i128>],
    budget: usize,
    channel: Channel,
) -> Result<LevelRepair, LevelError> {
    let mut voting = channel;
    let mut clock = LevelClock::new(law, differences)?;
    let mut votes = BTreeMap::<i64, usize>::new();
    // Cost for any level that never received a vote. Every vote saves one.
    let mut cost = 0;
    for &observation in observations {
        let Some((read, value)) = voting.observe(clock.step()?, observation)? else {
            continue;
        };
        match read.level(value) {
            Ok(level) => *votes.entry(level).or_default() += 1,
            Err(LevelError::Unobservable) => continue,
            Err(LevelError::Incompatible) => (),
            Err(e) => return Err(e),
        }
        cost += 1;
    }
    if cost <= budget {
        return Ok(LevelRepair::Ambiguous);
    }
    let mut fits = votes.into_iter().filter(|&(_, n)| cost - n <= budget);
    let Some((level, count)) = fits.next() else {
        return Ok(LevelRepair::NoFit);
    };
    if fits.next().is_some() {
        return Ok(LevelRepair::Ambiguous);
    }
    let history = history(differences, level)?;
    let mismatches = clock.replay(&history, observations, channel)?;
    debug_assert_eq!(mismatches.len(), cost - count);
    Ok(LevelRepair::Unique {
        history,
        mismatches,
    })
}

#[cfg(test)]
mod tests;
