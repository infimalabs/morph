use super::{Check, Error, Residual, Watch};
use std::{collections::VecDeque, vec::Vec};

mod split;
pub use split::{EchoPlan, EchoSplit};

/// One possible observation error, not a diagnosis or an instruction to edit.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Suspect {
    pub port: usize,
    /// Sample tick = first missed tick minus `before`. Zero means that beat.
    pub before: usize,
    /// Observed minus hypothesized intact reading, both in `i64`.
    pub difference: i128,
    /// At least one affected check was missing or refused.
    pub unverified: bool,
}

impl Suspect {
    fn coefficient(&self, check: &Check<'_>, elapsed: usize) -> Option<i128> {
        let offset = check.latest.checked_sub(self.before + elapsed)?;
        let terms = &check.relation.terms;
        let index = terms
            .binary_search_by_key(&(self.port, offset), |t| (t.port, t.offset))
            .ok()?;
        Some(terms[index].coefficient)
    }

    fn contribution(&self, check: &Check<'_>, elapsed: usize) -> Option<i128> {
        self.coefficient(check, elapsed)
            .unwrap_or(0)
            .checked_mul(self.difference)
    }
}

/// A single-error comparison against the frozen equations.
#[derive(Debug, Eq, PartialEq)]
pub enum Echo<'s> {
    /// No observed miss to explain. Check [`Echoes::checks`] for gaps.
    Quiet,
    /// No single sample explains all the observed checks in this episode.
    Incompatible,
    /// Still compatible, not necessarily unique even at the last tap.
    Possible {
        /// Ticks since the first observed miss.
        elapsed: usize,
        /// Ticks through the latest tap of any remaining suspect.
        remaining: usize,
        suspects: &'s [Suspect],
    },
}

/// Earlier uses of one sample, before it becomes a suspect.
#[derive(Clone, Copy)]
enum Use {
    Unseen,
    Unavailable,
    Settled,
}

/// A [`Watch`] with one extra mark per retained sample and at most one
/// candidate per term of the first missed equation.
pub struct Echoes<'a> {
    watch: Watch<'a>,
    used: Vec<VecDeque<Use>>,
    suspects: Vec<Suspect>,
    elapsed: usize,
    remaining: usize,
}

impl<'a> Watch<'a> {
    /// Follow misses from here. Earlier history seeds the taps but is not
    /// presumed correct. From now on a sample already used in a held equation
    /// cannot explain a later miss alone. Nor can a new episode reuse a sample
    /// already implicated in a settled miss. No readings are replaced.
    ///
    /// ```
    /// use morph::experimental::ports::{Echo, Limits, read};
    /// let x = [3, 1, 4, 1, 5, 9, 2, 6];
    /// let total = [3, 4, 8, 9, 14, 23, 25, 31];
    /// let prefix = [&x[..], &total];
    /// let limits = Limits { order: 2, stride: 1, delay: 1, readmit: false };
    /// let reading = read(&prefix, limits).unwrap();
    /// let mut trace = reading.watch(&prefix).unwrap().echoes();
    /// trace.push(&[Some(5), Some(37)]).unwrap();
    /// let split = trace.next_split().split.unwrap();
    /// assert_eq!(split.after, 1);
    /// assert_eq!(split.outcomes[&0].len(), 2);
    /// assert_eq!(split.outcomes[&1].len(), 1);
    /// let event = trace.push(&[Some(3), Some(39)]).unwrap();
    /// let Echo::Possible { suspects: [only], remaining: 0, .. } = event else { panic!() };
    /// assert_eq!((only.port, only.before, only.difference), (1, 0, 1));
    /// assert_eq!(split.outcomes[&1], [*only]);
    /// ```
    pub fn echoes(self) -> Echoes<'a> {
        let used = self
            .past
            .iter()
            .map(|tail| std::iter::repeat_n(Use::Unseen, tail.len() + 1).collect())
            .collect();
        Echoes {
            watch: self,
            used,
            suspects: Vec::new(),
            elapsed: 0,
            remaining: 0,
        }
    }
}

impl Echoes<'_> {
    /// All checks on the last receipt, including missing and refused ones.
    pub fn checks(&self) -> &[Check<'_>] {
        &self.watch.checks
    }

    /// Begin at the first miss. Each tap in that equation fixes one possible
    /// port, sample time and error. Intersect with every other check through
    /// the last possible echo. A missing check neither confirms nor rejects.
    /// After `remaining == 0` or incompatibility, the next miss starts afresh.
    /// A coordinated change in every equation's kernel is invisible here.
    pub fn push(&mut self, row: &[Option<i64>]) -> Result<Echo<'_>, Error> {
        self.watch.observe(row)?;
        for marks in &mut self.used {
            marks.pop_back();
            marks.push_front(Use::Unseen);
        }
        let checks = &self.watch.checks;
        if self.remaining == 0 {
            self.elapsed = 0;
            self.suspects.clear();
            if let Some((first, value)) = checks.iter().find_map(|c| match c.residual {
                Residual::Miss(v) => Some((c, v)),
                _ => None,
            }) {
                for term in &first.relation.terms {
                    let port = term.port;
                    let before = first.latest - term.offset;
                    let prior = self.used[port][before];
                    if matches!(prior, Use::Settled) {
                        continue;
                    }
                    let Some(difference) = value.checked_div(term.coefficient) else {
                        continue;
                    };
                    if difference * term.coefficient != value {
                        continue;
                    }
                    // The first check issued, so all its taps were present.
                    let sample = if before == 0 {
                        row[port]
                    } else {
                        self.watch.past[port][before - 1]
                    }
                    .unwrap();
                    if i128::from(sample)
                        .checked_sub(difference)
                        .and_then(|x| i64::try_from(x).ok())
                        .is_none()
                    {
                        continue;
                    }
                    self.suspects.push(Suspect {
                        port,
                        before,
                        difference,
                        unverified: matches!(prior, Use::Unavailable),
                    });
                }
            }
        } else {
            self.elapsed += 1;
        }
        self.watch.remember(row);
        let mut missed = false;
        for check in &self.watch.checks {
            let residual = match check.residual {
                Residual::Miss(x) => {
                    missed = true;
                    Some(x)
                }
                Residual::Held | Residual::Returned => Some(0),
                Residual::Missing | Residual::Refused => None,
            };
            for tap in &check.relation.terms {
                let mark = &mut self.used[tap.port][check.latest - tap.offset];
                if residual.is_some() {
                    *mark = Use::Settled;
                } else if matches!(mark, Use::Unseen) {
                    *mark = Use::Unavailable;
                }
            }
            self.suspects.retain_mut(|s| {
                let Some(actual) = residual else {
                    s.unverified |= s.coefficient(check, self.elapsed).is_some();
                    return true;
                };
                // An overflowing predicted contribution cannot equal a known i128.
                s.contribution(check, self.elapsed) == Some(actual)
            });
        }
        let last = self
            .suspects
            .iter()
            .map(|s| self.watch.past[s.port].len() - s.before)
            .max();
        self.remaining = last.unwrap_or(0).saturating_sub(self.elapsed);
        Ok(if last.is_some() {
            Echo::Possible {
                elapsed: self.elapsed,
                remaining: self.remaining,
                suspects: &self.suspects,
            }
        } else if missed || self.elapsed != 0 {
            Echo::Incompatible
        } else {
            Echo::Quiet
        })
    }
}

#[cfg(test)]
mod tests;
