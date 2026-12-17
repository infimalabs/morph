use super::rank::{self, InferError};
use std::{collections::VecDeque, vec::Vec};

#[cfg(test)]
mod tests;

/// What stopped the order search for the next forecast.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum OrderLimit {
    /// More history could test a higher order.
    History,
    /// The next order would need more samples than the caller allows.
    Capacity,
    /// A law passed an independent check and is still forecasting.
    Held,
}

/// What sets the allowance for the next forecast.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ErrorLimit {
    /// The largest recent absolute error, zero before the first score.
    Observed,
    /// The caller raised the observed allowance.
    Floor,
    /// The caller lowered the observed allowance.
    Ceiling,
}

/// Evidence available before the next count arrives.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Limits {
    /// Order in use, or the highest order testable while searching.
    pub order: usize,
    pub order_limit: OrderLimit,
    /// Number of consecutive measured counts retained.
    pub retained: usize,
    /// Allowed absolute point error, in counts.
    pub error: u64,
    pub error_limit: ErrorLimit,
    /// Number of settled forecasts behind the current allowance.
    pub scored: usize,
    /// The next score still contributes to initial calibration. An excess
    /// during calibration is recorded but does not end the trial.
    pub calibrating: bool,
    /// Why there is no forecast. Exhaustion says nothing about the source.
    pub refusal: Option<InferError>,
}

struct Model {
    law: Vec<i64>,
    // Continue the clean seed, not the noisy observations. Raw history is
    // separate so a failed model never supplies data for a replacement.
    state: Vec<i64>,
    next: i64,
    errors: VecDeque<u64>,
}

impl Model {
    fn span(&self) -> usize {
        self.state.len().max(1)
    }

    fn advance(&mut self, error: u64) -> Result<(), InferError> {
        if self.errors.len() == self.span() {
            self.errors.pop_front();
        }
        self.errors.push_back(error);
        if !self.state.is_empty() {
            self.state.rotate_left(1);
            *self.state.last_mut().unwrap() = self.next;
        }
        self.next = rank::next_word(&self.law, &self.state).ok_or(InferError::Overflow)?;
        Ok(())
    }
}

/// Read one joint law without specifying its order or noise level.
///
/// On `n` counts, fit the shortest exact law on the first `n-1` and test
/// it on the last. Thus order `d` needs at least `2d+1` counts. A failed
/// search grows by one count until the history slides at capacity. A held
/// law keeps only enough raw counts to test the next order (`2d+3`, subject
/// to capacity). Model coefficients, continuation and scores use additional
/// linear space. No polynomial factorization ceiling applies.
///
/// Continue the tested seed autonomously. Only the sum of any hidden parts
/// is observed, so the budget measures **joint forecast error**, not noise
/// in individual sources. Calibrate on the first `d` public predictions
/// (one for the zero law), then drop a model on an error larger than the
/// previous `d` errors' maximum, subject to the caller's bounds. This does
/// not change exact admission, rescue a missed prediction or guarantee that
/// a noisy feed ever provides a clean seed. A change during calibration can
/// inflate the budget. Use [`super::Reader`] for exact change attribution.
///
/// ```
/// use morph::experimental::stream::{Growing, OrderLimit};
/// let mut r = Growing::new(32).unwrap();
/// for y in [5, 3, 5, 3, 5] { r.push(y); }
/// assert_eq!(r.limits().order_limit, OrderLimit::Held);
/// assert_eq!(r.forecast(), Some(3));
/// assert_eq!(r.limits().error, 0);
/// assert_eq!(r.push(4), Some(1)); // exceeded the previous allowance
/// assert_eq!(r.limits().error, 1); // applies only to the next forecast
/// ```
pub struct Growing {
    capacity: usize,
    floor: u64,
    ceiling: u64,
    history: VecDeque<i64>,
    model: Result<Model, InferError>,
}

impl Growing {
    /// Reserve room for at least one fit pair and one independent test.
    pub fn new(samples: usize) -> Option<Self> {
        Self::with_bounds(samples, 0, u64::MAX)
    }

    /// Bound the empirical allowance, not the initial exact fit. Returns
    /// `None` for inverted bounds, fewer than three slots or allocation failure.
    pub fn with_bounds(samples: usize, floor: u64, ceiling: u64) -> Option<Self> {
        if samples < 3 || floor > ceiling {
            return None;
        }
        let mut history = VecDeque::new();
        history.try_reserve_exact(samples).ok()?;
        Some(Self {
            capacity: samples,
            floor,
            ceiling,
            history,
            model: Err(InferError::TooShort),
        })
    }

    /// Order, allowance and evidence for the next unread count.
    pub fn limits(&self) -> Limits {
        let retained = self.history.len();
        let (order, order_limit, scored, calibrating) = match &self.model {
            Ok(m) => (
                m.state.len(),
                OrderLimit::Held,
                m.errors.len(),
                m.errors.len() < m.span(),
            ),
            Err(_) => {
                let order = retained.saturating_sub(1) / 2;
                let bound = if order == (self.capacity - 1) / 2 {
                    OrderLimit::Capacity
                } else {
                    OrderLimit::History
                };
                (order, bound, 0, false)
            }
        };
        let peak = self.errors().max().unwrap_or(0);
        let error_limit = if peak < self.floor {
            ErrorLimit::Floor
        } else if peak > self.ceiling {
            ErrorLimit::Ceiling
        } else {
            ErrorLimit::Observed
        };
        Limits {
            order,
            order_limit,
            retained,
            error: peak.clamp(self.floor, self.ceiling),
            error_limit,
            scored,
            calibrating,
            refusal: self.model.as_ref().err().copied(),
        }
    }

    /// Active coefficients, oldest first, including the unit leading term.
    pub fn law(&self) -> Option<&[i64]> {
        self.model.as_ref().ok().map(|m| m.law.as_slice())
    }

    /// Settled absolute errors supporting the current budget, oldest first.
    pub fn errors(&self) -> impl Iterator<Item = u64> + '_ {
        self.model.iter().flat_map(|m| m.errors.iter().copied())
    }

    /// Point prediction, withheld until an exact test succeeds.
    pub fn forecast(&self) -> Option<i64> {
        self.model.as_ref().ok().map(|m| m.next)
    }

    /// Return the absolute error of the previously issued prediction, if any.
    /// Compare with `limits().error` saved **before** this call.
    pub fn push(&mut self, sample: i64) -> Option<u64> {
        let prior = self.limits();
        let score = self.forecast().map(|value| value.abs_diff(sample));
        if self.history.len() == self.capacity {
            self.history.pop_front();
        }
        self.history.push_back(sample);
        if let (Ok(model), Some(error)) = (&mut self.model, score)
            && (prior.calibrating || error <= prior.error)
        {
            if let Err(reason) = model.advance(error) {
                self.model = Err(reason);
            }
        } else {
            self.model = self.fit();
        }
        if let Ok(m) = &self.model {
            let d = m.state.len();
            let keep = 2 * d + 3;
            self.history
                .drain(..self.history.len().saturating_sub(keep));
        }
        score
    }

    fn fit(&mut self) -> Result<Model, InferError> {
        let words = self.history.make_contiguous();
        let order = (words.len() - 1) / 2;
        if order == 0 {
            return Err(InferError::TooShort);
        }
        let (&test, prefix) = words.split_last().unwrap();
        let mut law = rank::infer(prefix, order)?.law;
        if rank::next_word(&law, prefix).ok_or(InferError::Overflow)? != test {
            return Err(InferError::NoRecurrence);
        }
        // T^k Q fitted a transient followed by Q. Only Q is needed to
        // continue the tested suffix; do not keep paying for the transient.
        let skip = law.iter().take_while(|&&c| c == 0).count();
        law.drain(..skip);
        let state = words[words.len() - (law.len() - 1)..].to_vec();
        Ok(Model {
            next: rank::next_word(&law, &state).ok_or(InferError::Overflow)?,
            errors: VecDeque::with_capacity(state.len().max(1)),
            state,
            law,
        })
    }
}
