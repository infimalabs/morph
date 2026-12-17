use super::{
    LevelClock, LevelError, LevelRead, LevelRepair, correct_counts, delayed::Channel, history,
    solve,
};
use std::{collections::BTreeMap, vec, vec::Vec};

mod gains;
pub use gains::retransmission_gains;

/// Raw-count corrections when some transmissions were lost.
#[derive(Debug, PartialEq, Eq)]
pub enum SplitRepair {
    /// Exactly one level fits the budget.
    Unique {
        /// Original counts in time order, ending at the marked level.
        history: Vec<i64>,
        /// Fewest wrong raw counts that explain the receipts at this level.
        cost: usize,
        /// One-based delays of counts wrong in every cheapest explanation.
        faults: Vec<usize>,
        /// Delays wrong in some cheapest explanations but not in others.
        tied: Vec<usize>,
    },
    /// At least two levels fit, including when all levels fit.
    Ambiguous,
    /// Even the best level exceeds the budget.
    NoFit,
}

/// As [`super::correct_counts`], but `None` loses one transmission instead of
/// refusing, and the clock keeps running. Without losses this uses the same
/// cumulative votes and overflow checks as [`super::correct_counts`].
/// With losses, sum differences only within each run of samples they join.
/// The run holding the trusted mark has no offset. Every later run has a
/// free one, because its first absolute count never arrived. Its cost is
/// its size less the largest class of equal
/// residuals. Away from the finitely many levels where two residuals of one run
/// meet, or a marked residual vanishes, every level has the same cost, so no
/// search interval is guessed.
///
/// More than `2 * budget` from [`split_distance`] guarantees at most one fit.
/// A unique level can still leave open which count in a later run was wrong.
/// As in [`super::correct_delayed`], word limits never break ties: an
/// overflowing calculation, meeting level or reconstructed count returns
/// [`LevelError::Overflow`].
///
/// ```
/// use morph::experimental::rank::{SplitRepair, correct_split_counts};
/// let (law, differences) = ([-1, -1, 0, 1], [-6, -3]);
/// // Sample 20 instead of 19 after level 14, and lose the second difference.
/// let rows = [Some(-6), None, Some(-8)];
/// let answer = correct_split_counts(&law, &differences, &rows, 1).unwrap();
/// assert_eq!(answer, SplitRepair::Ambiguous);
/// // One more difference separates 14 from 15 and blames the first sample.
/// let rows = [Some(-6), None, Some(-8), Some(-11)];
/// let answer = correct_split_counts(&law, &differences, &rows, 1).unwrap();
/// assert_eq!(answer, SplitRepair::Unique {
///     history: vec![8, 11, 14], cost: 1, faults: vec![1], tied: vec![],
/// });
/// ```
pub fn correct_split_counts(
    law: &[i64],
    differences: &[i128],
    observations: &[Option<i128>],
    budget: usize,
) -> Result<SplitRepair, LevelError> {
    if observations.iter().all(Option::is_some) {
        // A losing vote need not be evaluable over the rest of the tape.
        return Ok(
            match correct_counts(law, differences, observations, budget)? {
                LevelRepair::Unique {
                    history,
                    mismatches,
                } => SplitRepair::Unique {
                    history,
                    cost: mismatches.len(),
                    faults: mismatches,
                    tied: Vec::new(),
                },
                LevelRepair::Ambiguous => SplitRepair::Ambiguous,
                LevelRepair::NoFit => SplitRepair::NoFit,
            },
        );
    }
    let Split { runs, counts } = split(law, differences, observations)?;
    let (marked, later) = runs.split_first().unwrap();
    // Count savings from generic cost. Never evaluate a losing level on
    // another row: its slope times that level need not fit in i128.
    let mut savings = BTreeMap::<i64, usize>::new();
    let mut generic = 0;
    for &row in &marked.rows {
        if row != Row::default() {
            generic += 1;
            if let Some(level) = row.meet(Row::default())? {
                *savings.entry(level).or_default() += 1;
            }
        }
    }
    for run in later {
        generic += run.savings(&mut savings)?;
    }
    if generic <= budget {
        return Ok(SplitRepair::Ambiguous);
    }
    let mut fits = savings
        .into_iter()
        .filter(|&(_, saved)| generic - saved <= budget);
    let Some((level, saved)) = fits.next() else {
        return Ok(SplitRepair::NoFit);
    };
    if fits.next().is_some() {
        return Ok(SplitRepair::Ambiguous);
    }
    let history = history(differences, level)?;
    for count in counts {
        i64::try_from(count.at(level)?).map_err(|_| LevelError::Overflow)?;
    }
    let (mut faults, mut tied) = (Vec::new(), Vec::new());
    for (i, row) in marked.rows.iter().enumerate() {
        if row.at(level)? != 0 {
            faults.push(marked.start + i);
        }
    }
    for run in later {
        let residuals = run
            .rows
            .iter()
            .map(|row| row.at(level))
            .collect::<Result<Vec<_>, _>>()?;
        let mut sorted = residuals.clone();
        let most = largest(&mut sorted);
        let ties = sorted
            .chunk_by(|a, b| a == b)
            .filter(|c| c.len() == most)
            .count();
        let size = |value| {
            sorted.partition_point(|&x| x <= value) - sorted.partition_point(|&x| x < value)
        };
        for (i, &value) in residuals.iter().enumerate() {
            if size(value) < most {
                faults.push(run.start + i);
            } else if ties > 1 {
                tied.push(run.start + i);
            }
        }
    }
    Ok(SplitRepair::Unique {
        history,
        cost: generic - saved,
        faults,
        tied,
    })
}

/// Fewest raw counts on which two distinct levels disagree, after the best
/// offsets, when only the transmissions marked `true` arrive. On the run holding
/// the mark, count the nonzero sensitivity sums. On each later run, count its
/// size less the largest class of equal sums. A lone sample, or a run whose
/// steps are all blind, contributes nothing. This distance bounds level
/// ambiguity, not the location of faults or the size of the readings.
/// The affine counts and local sums for zero receipts must fit `i128`,
/// including negation of the summed baseline. [`retransmission_gains`]
/// prices single joins from a common origin instead.
///
/// ```
/// use morph::experimental::rank::split_distance;
/// let (law, differences) = ([-1, -1, 0, 1], [-6, -3]);
/// assert_eq!(split_distance(&law, &differences, &[true, true, true]).unwrap(), 3);
/// assert_eq!(split_distance(&law, &differences, &[true, false, true]).unwrap(), 2);
/// ```
pub fn split_distance(
    law: &[i64],
    differences: &[i128],
    arrived: &[bool],
) -> Result<usize, LevelError> {
    gains::measure(LevelClock::new(law, differences)?, arrived, None)
}

// Residual `offset - slope * L` of one sample against the start of its run.
#[derive(Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord)]
struct Row {
    offset: i128,
    slope: i128,
}

impl Row {
    // The newest marked count is the level itself. Every tick advances
    // this affine count, even when the transmission was lost.
    const MARK: Self = Self {
        offset: 0,
        slope: -1,
    };

    fn advance(self, read: LevelRead) -> Result<Self, LevelError> {
        Ok(Self {
            offset: self
                .offset
                .checked_sub(read.baseline)
                .ok_or(LevelError::Overflow)?,
            slope: self
                .slope
                .checked_add(read.coefficient)
                .ok_or(LevelError::Overflow)?,
        })
    }

    fn at(self, level: i64) -> Result<i128, LevelError> {
        let shift = self.slope.checked_mul(level.into());
        shift
            .and_then(|shift| self.offset.checked_sub(shift))
            .ok_or(LevelError::Overflow)
    }

    // The one level where both residuals agree, if it is an integer.
    fn meet(self, other: Self) -> Result<Option<i64>, LevelError> {
        use LevelError::{Incompatible, Overflow, Unobservable};
        let slope = self.slope.checked_sub(other.slope).ok_or(Overflow)?;
        let offset = self.offset.checked_sub(other.offset).ok_or(Overflow)?;
        match solve(slope, offset) {
            Ok(level) => Ok(Some(level)),
            Err(Incompatible | Unobservable) => Ok(None),
            Err(e) => Err(e),
        }
    }
}

// Samples joined by received differences. The marked run omits the mark.
struct Run {
    start: usize,
    rows: Vec<Row>,
}

struct Split {
    // The first run holds the mark, possibly with no later sample.
    runs: Vec<Run>,
    // Every sampled count, including unjoined ones, read at a level by `at`.
    counts: Vec<Row>,
}

fn split(
    law: &[i64],
    differences: &[i128],
    observations: &[Option<i128>],
) -> Result<Split, LevelError> {
    use LevelError::Overflow;
    let mut clock = LevelClock::new(law, differences)?;
    let mut runs = vec![Run {
        start: 1,
        rows: Vec::new(),
    }];
    let mut counts = Vec::with_capacity(observations.len());
    let mut count = Row::MARK;
    let mut channel = Channel::counts();
    for (i, &observation) in observations.iter().enumerate() {
        let read = clock.step()?;
        count = count.advance(read)?;
        counts.push(count);
        let row = if observation.is_some() {
            // Check both sums before subtracting: residuals alone can hide overflow.
            let (predicted, received) = channel.observe(read, observation)?.unwrap();
            Row {
                offset: received.checked_sub(predicted.baseline).ok_or(Overflow)?,
                slope: predicted.coefficient,
            }
        } else {
            runs.push(Run {
                start: i + 1,
                rows: Vec::new(),
            });
            channel = Channel::counts();
            Row::default()
        };
        runs.last_mut().unwrap().rows.push(row);
    }
    Ok(Split { runs, counts })
}

impl Run {
    // Return the generic cost and credit each integer meeting only for
    // growth of the largest class. Separate classes at one level compete
    // for the same free offset; their sizes must not be added.
    fn savings(&self, total: &mut BTreeMap<i64, usize>) -> Result<usize, LevelError> {
        let mut generic_max = 0;
        let mut best = BTreeMap::<i64, usize>::new();
        for (i, &row) in self.rows.iter().enumerate() {
            // The last row in each class sees every other member.
            let mut identical = 1;
            let mut meetings = BTreeMap::<i64, usize>::new();
            for &other in &self.rows[..i] {
                if row == other {
                    identical += 1;
                } else if let Some(level) = row.meet(other)? {
                    *meetings.entry(level).or_default() += 1;
                }
            }
            generic_max = generic_max.max(identical);
            for (level, intersecting) in meetings {
                let size = best.entry(level).or_default();
                *size = (*size).max(identical + intersecting);
            }
        }
        for (level, size) in best {
            if size > generic_max {
                *total.entry(level).or_default() += size - generic_max;
            }
        }
        Ok(self.rows.len() - generic_max)
    }
}

fn largest<T: Ord>(values: &mut [T]) -> usize {
    values.sort_unstable();
    values
        .chunk_by(|a, b| a == b)
        .map(<[T]>::len)
        .max()
        .unwrap_or(0)
}

#[cfg(test)]
mod tests;
