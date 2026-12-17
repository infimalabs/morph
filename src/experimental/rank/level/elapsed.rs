use super::{LevelClock, LevelError};
use std::vec::Vec;

/// One way the first receipt after a lost timestamp can be read.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Elapsed {
    /// Ticks from the marked history to the first receipt.
    pub delay: usize,
    /// `None` while every receipt so far was blind to the level.
    pub level: Option<i64>,
}

/// What every compatible [`Elapsed`] hypothesis agrees on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Agreement {
    /// One delay with one level.
    Both { delay: usize, level: i64 },
    /// One level reached by more than one delay.
    Level(i64),
    /// One delay whose level is still blind.
    Delay(usize),
    /// Several delays and at least two levels, or a blind level.
    Neither,
    /// No candidate delay explains the receipts.
    Contradiction,
}

/// Replay a sequence whose first timestamp was lost, against a finite set of
/// candidate first delays. Call [`Self::receive`] or [`Self::skip`] once per
/// tick, starting at the candidate delay.
///
/// Every candidate keeps its own [`LevelClock`], so a blind hypothesis stays
/// alive with an unknown level rather than being dropped. An `Overflow` refuses
/// the whole replay: exhausting `i128` is not evidence against any delay, and
/// the replay must then be discarded. Nothing bounds an unrestricted clock.
///
/// ```
/// use morph::experimental::rank::{Agreement, LostTimestamp, infer};
/// let law = infer(&[1, 2, 3, 3, 5, 6], 3).unwrap().law;
/// let mut replay = LostTimestamp::new(&law, &[0, 0], &[1, 4, 6]).unwrap();
/// assert_eq!(replay.receive(2).unwrap(), Agreement::Neither);
/// assert_eq!(replay.skip().unwrap(), Agreement::Neither);
/// assert_eq!(replay.receive(4).unwrap(), Agreement::Both { delay: 4, level: -2 });
/// ```
#[derive(Clone)]
pub struct LostTimestamp<'a> {
    order: usize,
    candidates: Vec<(Elapsed, LevelClock<'a>)>,
}

impl<'a> LostTimestamp<'a> {
    /// Same law and differences as [`super::restore_history`]. Each delay is
    /// at least one; repeats are ignored.
    pub fn new(law: &'a [i64], differences: &[i128], delays: &[usize]) -> Result<Self, LevelError> {
        let mut clock = LevelClock::new(law, differences)?;
        let mut delays = delays.to_vec();
        delays.sort_unstable();
        delays.dedup();
        if delays.first().is_none_or(|&k| k == 0) {
            return Err(LevelError::InvalidInput);
        }
        let mut candidates = Vec::with_capacity(delays.len());
        let mut previous = 1;
        let last = *delays.last().unwrap();
        // All delays start on one tape. Fork only at a candidate's first receipt.
        for delay in delays {
            for _ in previous..delay {
                clock.step()?;
            }
            let hypothesis = Elapsed { delay, level: None };
            if delay == last {
                candidates.push((hypothesis, clock));
                break;
            }
            candidates.push((hypothesis, clock.clone()));
            previous = delay;
        }
        Ok(Self {
            order: law.len() - 1,
            candidates,
        })
    }

    /// Surviving hypotheses and their current clocks, by increasing first delay.
    /// Clone a clock and call [`LevelClock::step`] on the copy to look ahead
    /// without consuming a tick. For a known original level, pass it to
    /// [`LevelRead::at`](super::LevelRead::at) to predict the difference.
    pub fn candidates(&self) -> &[(Elapsed, LevelClock<'a>)] {
        &self.candidates
    }

    /// Hypotheses still compatible with every receipt, by increasing delay.
    pub fn hypotheses(&self) -> impl Iterator<Item = Elapsed> + '_ {
        self.candidates.iter().map(|(h, _)| *h)
    }

    /// Advance every hypothesis one tick and keep those matching `observed`.
    pub fn receive(&mut self, observed: i128) -> Result<Agreement, LevelError> {
        self.advance(Some(observed))
    }

    /// Advance every surviving clock one tick without observing a difference.
    /// Unlike `receive(0)`, this cannot rule out a delay or determine a level.
    /// The original delays stay fixed. Overflow still refuses the whole replay.
    pub fn skip(&mut self) -> Result<Agreement, LevelError> {
        self.advance(None)
    }

    fn advance(&mut self, observed: Option<i128>) -> Result<Agreement, LevelError> {
        use LevelError::*;
        let mut kept = 0;
        for i in 0..self.candidates.len() {
            let (hypothesis, clock) = &mut self.candidates[i];
            let vote = clock
                .step()
                .and_then(|read| observed.map(|value| read.level(value)).transpose());
            let fits = match (hypothesis.level, vote) {
                (_, Ok(None) | Err(Unobservable)) => true,
                (None, Ok(Some(level))) => {
                    hypothesis.level = Some(level);
                    true
                }
                (Some(old), Ok(Some(level))) => old == level,
                (_, Err(Incompatible)) => false,
                (_, Err(e)) => {
                    self.candidates.clear();
                    return Err(e);
                }
            };
            if fits {
                if kept != i {
                    self.candidates.swap(kept, i);
                }
                kept += 1;
            }
        }
        self.candidates.truncate(kept);
        Ok(self.agreement())
    }

    /// Summarize the surviving hypotheses.
    pub fn agreement(&self) -> Agreement {
        let mut hypotheses = self.hypotheses();
        let Some(first) = hypotheses.next() else {
            return Agreement::Contradiction;
        };
        let (mut delay, mut level) = (Some(first.delay), first.level);
        for h in hypotheses {
            delay = delay.filter(|&k| k == h.delay);
            level = level.filter(|&l| h.level == Some(l));
        }
        match (delay, level) {
            (Some(delay), Some(level)) => Agreement::Both { delay, level },
            (None, Some(level)) => Agreement::Level(level),
            (Some(delay), None) => Agreement::Delay(delay),
            (None, None) => Agreement::Neither,
        }
    }

    fn future(
        &self,
        mut clock: LevelClock<'a>,
        level: i64,
    ) -> impl Iterator<Item = Result<i128, LevelError>> {
        (0..self.order).map(move |_| clock.step()?.at(level))
    }

    /// Whether no later difference can ever separate the survivors: every
    /// level is known and all predict the same next `d` differences. Since
    /// differences obey the law, those `d` agreements fix every later one.
    /// False while any level is blind or no hypothesis survives.
    pub fn inseparable(&self) -> Result<bool, LevelError> {
        let Some(((first, clock), others)) = self.candidates.split_first() else {
            return Ok(false);
        };
        let Some(level) = first.level else {
            return Ok(false);
        };
        let expected = self
            .future(clock.clone(), level)
            .collect::<Result<Vec<_>, _>>()?;
        for (hypothesis, clock) in others {
            let Some(level) = hypothesis.level else {
                return Ok(false);
            };
            // Finish the window: an early mismatch must not hide later overflow.
            let mut same = true;
            for (value, &target) in self.future(clock.clone(), level).zip(&expected) {
                same &= value? == target;
            }
            if !same {
                return Ok(false);
            }
        }
        Ok(true)
    }
}

#[cfg(test)]
mod tests;
