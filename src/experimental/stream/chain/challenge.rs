use super::{Chain, Error, Event, InferError, Reader, rank};
use std::{boxed::Box, vec::Vec};

#[cfg(test)]
mod tests;

/// Latest local challenge at a positional child, not another issued forecast.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Challenge {
    /// Words collected strictly after the local reset.
    Collecting(usize),
    /// No usable challenger on the latest full window.
    Learning(InferError),
    /// Compare `next` on the next receipt of this position. `checked` counts
    /// fresh matches so far; `ahead` means the incumbent missed at least one.
    Testing {
        next: i64,
        checked: usize,
        ahead: bool,
    },
    /// A fresh word contradicted the challenger. Discard the fit and its data.
    Rejected,
    /// The incumbent recovered or tied the challenger.
    Retained,
    /// The new joint law won. Any subdivision is still only a proposal.
    Replaced,
    /// Computing or installing a candidate failed. Keep the incumbent.
    Refused(Error),
}

pub(super) struct Trial {
    words: Vec<i64>,
    law: Vec<i64>,
    hits: usize,
    status: Challenge,
}

impl Chain {
    /// Let each immediate positional child try a replacement after a reset.
    /// With local order ceiling `d`, fit on `2d` later words and require `d`
    /// consecutive exact predictions while the incumbent misses at least one.
    /// Only the incumbent issues forecasts until the comparison is settled.
    /// A loss discards the candidate; `d` incumbent hits end the search.
    ///
    /// At most one extra joint inference on a receipt, no parallel child
    /// trees. Other positions keep their clocks. This does not prevent the
    /// parent rejoining after a full round of misses or changing its width
    /// when [`Chain::with_spacing`] is used. No challenges below this level.
    pub fn with_challenges(mut self) -> Self {
        self.challenges = true;
        self
    }

    /// Inspect on the child that received the word, even if a different
    /// position is now due. A completed result lasts until its next receipt.
    pub fn challenge(&self) -> Option<Challenge> {
        self.trial.as_ref().map(|trial| trial.status)
    }

    pub(super) fn compete(&mut self, sample: i64, missed: bool) {
        let order = self.reader.order;
        if matches!(
            self.challenge(),
            Some(Challenge::Replaced | Challenge::Retained | Challenge::Refused(_))
        ) {
            self.trial = None;
        }
        let Some(trial) = &mut self.trial else {
            if self.event == Event::Reset {
                self.trial = Some(Box::new(Trial {
                    words: Vec::with_capacity(2 * order),
                    law: Vec::new(),
                    hits: 0,
                    status: Challenge::Collecting(0),
                }));
            }
            return;
        };
        if self.round.is_some() {
            // The original joint law has already earned its subdivision back.
            trial.status = Challenge::Retained;
            return;
        }
        trial.status = trial.score(sample, missed, order);
        if trial.status != Challenge::Replaced {
            return;
        }
        // Build only the winner. Never disturb a useful seat on refusal, nor
        // restart the node's receipt clock or its two observed gap histories.
        let reader = Reader {
            window: core::mem::take(&mut trial.words),
            index: self.reader.index,
            order,
            error: self.reader.error,
            state: super::State::Joint(None),
            forecast: None,
        };
        match Self::position(reader, core::mem::take(&mut trial.law)) {
            Ok(fresh) => {
                self.reader = fresh.reader;
                self.children = fresh.children;
                self.round = fresh.round;
                self.seat = fresh.seat;
                self.event = fresh.event;
                self.retry_width = 0;
            }
            Err(error) => trial.status = Challenge::Refused(error),
        }
    }
}

impl Trial {
    fn score(&mut self, sample: i64, missed: bool, order: usize) -> Challenge {
        use Challenge::*;
        self.hits = if missed { 0 } else { self.hits + 1 };
        if self.hits == order {
            return Retained;
        }
        if self.words.len() == 2 * order {
            self.words.remove(0);
        }
        self.words.push(sample);
        if self.words.len() < 2 * order {
            return Collecting(self.words.len());
        }
        let (checked, ahead) = if let Testing {
            next,
            checked,
            ahead,
        } = self.status
        {
            if next != sample {
                self.words.clear();
                self.law.clear();
                return Rejected;
            }
            if checked + 1 == order {
                // A tie would have reached `order` incumbent hits above.
                return Replaced;
            }
            (checked + 1, ahead || missed)
        } else {
            self.law = match rank::infer(&self.words, order) {
                Ok(fit) => fit.law,
                Err(InferError::Overflow) => return Refused(Error::ArithmeticLimit),
                Err(reason) => return Learning(reason),
            };
            (0, false)
        };
        match rank::next_word(&self.law, &self.words) {
            Some(next) => Testing {
                next,
                checked,
                ahead,
            },
            None => Refused(Error::ArithmeticLimit),
        }
    }
}
