use super::{LevelError, history, solve, validate};
use crate::polynomial::gcd_counted;
use std::{collections::VecDeque, vec::Vec};

/// One reading `baseline + coefficient * L` of a shared unknown integer `L`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LevelRead {
    /// Reading at `L = 0`, even when zero is not an admissible setting.
    pub baseline: i128,
    /// A zero coefficient leaves the level hidden at this delay.
    pub coefficient: i128,
}

impl LevelRead {
    /// Evaluate this count or difference at a proposed setting.
    /// A blind read returns its baseline for every level. Otherwise
    /// [`Self::level`] recovers the count from a successful prediction.
    /// Both the product and the sum must fit in `i128`.
    pub fn at(self, level: i64) -> Result<i128, LevelError> {
        self.coefficient
            .checked_mul(level.into())
            .and_then(|shift| self.baseline.checked_add(shift))
            .ok_or(LevelError::Overflow)
    }

    /// Recover the shared setting from this reading alone. A blind
    /// reading must still agree with the baseline to be `Unobservable`.
    pub fn level(self, observed: i128) -> Result<i64, LevelError> {
        solve(
            self.coefficient,
            observed
                .checked_sub(self.baseline)
                .ok_or(LevelError::Overflow)?,
        )
    }
}

// Fold the same rows in both passes: first symbolic votes, then actual words.
#[derive(Clone, Copy)]
pub(super) enum Channel {
    Transmissions,
    Counts { sum: i128, row: LevelRead },
}

impl Channel {
    pub(super) fn counts() -> Self {
        Self::Counts {
            sum: 0,
            row: LevelRead {
                baseline: 0,
                coefficient: 0,
            },
        }
    }

    pub(super) fn observe(
        &mut self,
        read: LevelRead,
        received: Option<i128>,
    ) -> Result<Option<(LevelRead, i128)>, LevelError> {
        use LevelError::{InvalidInput, Overflow};
        let Self::Counts { sum, row } = self else {
            return Ok(received.map(|value| (read, value)));
        };
        *sum = sum
            .checked_add(received.ok_or(InvalidInput)?)
            .ok_or(Overflow)?;
        row.baseline = row.baseline.checked_add(read.baseline).ok_or(Overflow)?;
        row.coefficient = row
            .coefficient
            .checked_add(read.coefficient)
            .ok_or(Overflow)?;
        Ok(Some((*row, *sum)))
    }
}

/// Propagate a window under one exact law with one shared unknown integer.
/// Each tick costs one pass over the law. A lost observation is still a tick.
#[derive(Clone)]
pub struct LevelClock<'a> {
    terms: &'a [i64],
    sign: i128,
    // Affine counts in chronological order, not differences of arrivals.
    window: VecDeque<LevelRead>,
}

impl<'a> LevelClock<'a> {
    /// Same law and initial differences as [`super::restore_history`].
    /// The unknown is the original newest count.
    pub fn new(law: &'a [i64], differences: &[i128]) -> Result<Self, LevelError> {
        let width = differences.len() + 1;
        let window = differences
            .iter()
            .copied()
            .chain([0])
            .map(|baseline| LevelRead {
                baseline,
                coefficient: 1,
            });
        Self::from_rows(law, width, window)
    }

    /// Start or resume from `d` affine counts, oldest first, for a law of
    /// order `d >= 2` in [`next_word`](super::super::next_word) order.
    /// All rows refer to the **same** unknown. The caller retains its
    /// admissible range and chooses the law when changing the window.
    ///
    /// ```
    /// use morph::experimental::rank::{LevelClock, LevelError, LevelRead};
    ///
    /// // Insert a missing mark between 53 and 65. No guess for its value.
    /// let rows = [(37, 0), (53, 0), (0, 1), (65, 0)]
    ///     .map(|(baseline, coefficient)| LevelRead { baseline, coefficient });
    /// let mut clock = LevelClock::from_window(&[-1, -1, 0, 0, 1], &rows)?;
    /// assert_eq!(clock.step()?.level(-25), Err(LevelError::Unobservable));
    /// let mark = clock.step()?.level(-23)?; // 90 − (53 + mark)
    /// assert_eq!(mark, 60);
    /// assert_eq!(clock.window().next().unwrap().at(mark)?, 60);
    /// # Ok::<(), LevelError>(())
    /// ```
    pub fn from_window(law: &'a [i64], window: &[LevelRead]) -> Result<Self, LevelError> {
        Self::from_rows(law, window.len(), window.iter().copied())
    }

    fn from_rows(
        law: &'a [i64],
        width: usize,
        rows: impl Iterator<Item = LevelRead>,
    ) -> Result<Self, LevelError> {
        validate(law, width)?;
        let (&lead, terms) = law.split_last().unwrap();
        Ok(Self {
            terms,
            sign: -i128::from(lead),
            window: rows.collect(),
        })
    }

    /// Current counts, oldest first, as affine functions of the original
    /// unknown. Before the first step this is the initial window.
    /// Each [`Self::step`] drops the oldest count and appends the next one,
    /// even when the difference is not observed.
    ///
    /// Reading the window neither advances the clock nor replays earlier
    /// ticks. Evaluating it at a proposed level does not establish that level
    /// or check that skipped counts fit. For that use [`restore_delayed`].
    ///
    /// ```
    /// use morph::experimental::rank::{LevelClock, LevelError, next_word};
    /// let law = [-1, -1, 0, 1];
    /// let mut clock = LevelClock::new(&law, &[-6, -3])?;
    /// clock.step()?; // missed receipt
    /// let blind = clock.step()?;
    /// let level = clock.step()?.level(-9)?;
    /// assert_eq!(blind.at(level)?, -6);
    /// let mut words = [0; 3];
    /// for (word, row) in words.iter_mut().zip(clock.window()) {
    ///     *word = i64::try_from(row.at(level)?).map_err(|_| LevelError::Overflow)?;
    /// }
    /// assert_eq!((level, words), (15, [21, 27, 36]));
    /// assert_eq!(next_word(&law, &words), Some(48));
    /// assert_eq!(clock.step()?.at(level)?, 36 - 48);
    /// # Ok::<(), LevelError>(())
    /// ```
    pub fn window(&self) -> impl ExactSizeIterator<Item = LevelRead> + '_ {
        self.window.iter().copied()
    }

    /// Advance one transition and return previous minus new. The first call
    /// gives delay one. Overflow leaves the clock at its previous tick.
    pub fn step(&mut self) -> Result<LevelRead, LevelError> {
        use LevelError::Overflow;
        let mut next = LevelRead {
            baseline: 0,
            coefficient: 0,
        };
        for (&p, word) in self.terms.iter().zip(&self.window) {
            let factor = self.sign * i128::from(p);
            let add = |sum: i128, x| sum.checked_add(factor.checked_mul(x)?);
            next.baseline = add(next.baseline, word.baseline).ok_or(Overflow)?;
            next.coefficient = add(next.coefficient, word.coefficient).ok_or(Overflow)?;
        }
        let last = self.window.back().unwrap();
        let read = LevelRead {
            baseline: last.baseline.checked_sub(next.baseline).ok_or(Overflow)?,
            coefficient: last
                .coefficient
                .checked_sub(next.coefficient)
                .ok_or(Overflow)?,
        };
        self.window.pop_front();
        self.window.push_back(next);
        Ok(read)
    }

    // Reuse the symbolic window to replay actual counts, including missing ticks.
    pub(super) fn replay(
        mut self,
        words: &[i64],
        observations: &[Option<i128>],
        mut channel: Channel,
    ) -> Result<Vec<usize>, LevelError> {
        for (word, &count) in self.window.iter_mut().zip(words) {
            word.baseline = i128::from(count);
            word.coefficient = 0;
        }
        let mut mismatches = Vec::new();
        for (i, &observed) in observations.iter().enumerate() {
            let comparison = channel.observe(self.step()?, observed)?;
            i64::try_from(self.window.back().unwrap().baseline)
                .map_err(|_| LevelError::Overflow)?;
            if comparison.is_some_and(|(row, value)| value != row.baseline) {
                mismatches.push(i + 1);
            }
        }
        Ok(mismatches)
    }
}

/// A unique compatible history and the index of its observation map.
#[derive(Debug, PartialEq, Eq)]
pub struct Restoration {
    /// Original counts in time order, before any delayed reading.
    pub history: Vec<i64>,
    /// Gcd of the observed level coefficients. Exactly one means the level
    /// is an integer linear combination of the baseline-adjusted readings.
    pub index: u128,
}

/// Restore the marked history from differences on a known, uninterrupted clock.
/// Entry `k-1` measures `x[d+k-2] - x[d+k-1]`, or `None` if unobserved.
/// The original counts and every subsequent count must fit `i64`.
/// No information is inferred from missing ticks or from range limits.
///
/// ```
/// use morph::experimental::rank::{infer, restore_delayed};
/// let law = infer(&[1, 2, 3, 3, 5, 6], 3).unwrap().law;
/// let restored = restore_delayed(&law, &[-6, -3], &[None, Some(-6), Some(-8)]).unwrap();
/// assert_eq!(restored.history, [8, 11, 14]);
/// assert_eq!(restored.index, 1);
/// ```
pub fn restore_delayed(
    law: &[i64],
    differences: &[i128],
    observations: &[Option<i128>],
) -> Result<Restoration, LevelError> {
    use LevelError::*;
    let mut clock = LevelClock::new(law, differences)?;
    let mut level = None;
    let mut index = 0;
    for &observation in observations {
        let read = clock.step()?;
        let Some(value) = observation else { continue };
        match read.level(value) {
            Err(Unobservable) => continue,
            Ok(found) if level.is_none_or(|old| old == found) => level = Some(found),
            Ok(_) => return Err(Incompatible),
            Err(e) => return Err(e),
        }
        index = gcd_counted(index, read.coefficient.unsigned_abs(), &mut 0);
    }
    let history = history(differences, level.ok_or(Unobservable)?)?;
    clock.replay(&history, observations, Channel::Transmissions)?;
    Ok(Restoration { history, index })
}

#[cfg(test)]
mod tests;
