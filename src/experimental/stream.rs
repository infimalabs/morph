//! Learn a scalar integer recurrence and track changes of its coprime parts.
//! [`Growing`] learns a joint order and forecast allowance from a sample capacity.
//! Use [`Adaptive`] to compete with repeats and lines on unseen words, or
//! [`Chain`] for positional splits, recursive parts and the rhythm of breaks.
//! [`Chain::with_spacing`] ranks possible strand widths separately from law order.
//! [`Spans`] compares short and long scoring histories on the same receipts.
//! [`Ranked`] compares each signed miss with earlier misses on its own port.
//! [`Beat`] keeps the simultaneous signed differences, including gaps and silence.
//! [`Fragments`] keeps unresolved heads and tails and checks them against a later law.
//! [`Reader::cubics`] distinguishes a cyclic symmetry of roots from a time period.
//!
//! ```
//! use morph::experimental::stream::{Decision, Reader};
//! let mut r = Reader::new(2, 0).unwrap();
//! for y in [5, 3, 5] { r.push(y); }
//! assert_eq!(r.push(3), Decision::Proposed);
//! assert_eq!(r.forecast(), Some(5));
//! assert_eq!(r.push(5), Decision::Admitted);
//! assert_eq!(r.push(13), Decision::Testing { since: 5 });
//! // The level moved by ten; the alternating part kept its phase.
//! assert!(matches!(r.push(15), Decision::Reseated { since: 5, .. }));
//! assert_eq!(r.forecast(), Some(13));
//! ```
//!
//! # What one port can tell
//!
//! Let T shift a sequence forward. For a monic joint law P of order d,
//! a window y of d samples evaluates polynomials of degree below d by
//! `f -> sum f[j] y[j]`. Use this *dual* action, not y as the coefficients
//! of a polynomial. For block power g, cofactor h and inverse a/s of h
//! modulo g, the projector is E = ha/s. It is one modulo g and zero on
//! every other block. Thus the E sum to one modulo P and gE vanishes.
//! Evaluating T^k E modulo P gives the part at k; it continues by g alone.
//!
//! A change to just the newest sample changes every block's state: for
//! m = deg g, the m projectors T^j E (j < m) span the multiples of h
//! modulo P since a/s is invertible modulo g. One of those multiples,
//! T^(m-1) h, has top coefficient one. So a single miss cannot distinguish
//! a bad receipt from a change of any one part. A factor T can even fit
//! a lone spike; laws with a zero root stay joint.
//!
//! Suppose instead that from the first visible miss one part takes a new
//! state of its old law and all others continue. Subtracting the others
//! leaves a sequence obeying g. Its first m values set the new state;
//! value m+1 tests it. A higher-order rival may not yet have faced a test.
//! Even errors e, 0, -e fit both T²+1 and T²-T+1. Two exact rivals cannot
//! persist for d samples: their difference obeys the product law, so d
//! initial zeros force identical continuations, hence zero by coprimality,
//! contradicting the miss. This only identifies a unique *single-change
//! fit*, not a physical source. Multiple changes can mimic a shorter fit;
//! a silent change can predate the reported index.
//!
//! ## When the first unique fit is wrong
//!
//! Keep the old continuation from the first visible miss. If the same law
//! still holds from there with no further changes, the measured counts minus
//! that continuation obey P too. Their first d values fix the entire new
//! difference. Apply the same projectors to those d values: the nonzero
//! block **states**, not just nonzero first values, tell which parts moved.
//! This checks a past decision; it neither dates the intervention nor tests
//! the assumed law. Any d values fit some state. Test the next forecast on
//! fresh data.
//!
//! The wait can be necessary. Take `P = (T−1)²(T+1)(T²+1)` and count j from
//! the first miss. Compare two changes:
//!
//! * alternation only: `−8(−1)^j`;
//! * trend, alternation and quarter turn: `−3+2j − 7(−1)^j + [2,2,−2,−2][j mod 4]`.
//!
//! Both start `−8,8,−8,8`. Receipt two tests the alternation provisionally.
//! Three rules out both a line (second difference −32) and a quarter turn
//! (two-apart sum −16). Four keeps the local forecast. Only five separates
//! them: −8 versus 0. Even knowing the change time, no scalar test can
//! separate those histories sooner. Without that time the second change
//! could also have begun one tick earlier: at j = −1 its three contributions
//! sum to `−5+7−2 = 0`. Starting it then or at zero gives the same tape.
//!
//! # Error budget
//!
//! Inference, admission and reconstruction are always exact on the measured
//! integers. Error bars only veto attribution, never turn a near hit into
//! a fit. Conditional on the fitted laws, each projected seed inherits the
//! sample budget times the coefficient one-norm of T^k E modulo P (including
//! its denominator). Evaluation propagates radii by absolute coefficients.
//! For a candidate, add the sample radius to the radii of the other parts,
//! then apply the same rule to each complete residual. A nonzero residual
//! inside that bound neither confirms nor excludes the candidate. Commit
//! only if the first miss excludes continuation, one candidate fits exactly
//! and every rival has a residual strictly outside its bound. These are
//! local necessary tests, not proof of a latent trajectory or denoising.

use super::polynomial::{CoprimeSplit, Error, MAX_DEGREE};
use super::rank::{self, InferError};
use std::vec::Vec;

mod adaptive;
pub use adaptive::{Adaptive, Forecast, Method, Offer, Span, Spans, lead};

mod beat;
pub use beat::{Beat, Departure};

mod ranked;
pub use ranked::{Band, Ranked, Surprise};

mod chain;
pub use chain::{Chain, Challenge, Event, Spacing};

mod cubic;
pub use cubic::{Cubic, CubicRoots};

mod parts;
use parts::Assembly;

mod growing;
pub use growing::{ErrorLimit, Growing, Limits, OrderLimit};

mod fragments;
pub use fragments::{Check, Fragments, Piece, Unknown, Verdict};

/// Why the reader returned to fitting one law.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Reason {
    /// An unsplit law missed.
    JointMiss,
    /// The first unseen sample rejected the split.
    FailedProposal,
    /// Every single-change hypothesis failed. This can also be a bad sample.
    NoFit,
    /// Error bars failed to separate continuation or rival changes.
    Uncertain,
}

/// Evidence after one receipt. Indices are zero-based. `since` is the first
/// visible miss and `block` indexes [`Reader::split`]'s blocks.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Decision {
    /// No usable joint law yet.
    Learning(InferError),
    /// A law without a usable split is forecasting jointly.
    Joint,
    /// A split has issued its first forecast, not yet tested.
    Proposed,
    /// The next receipt matched the proposal exactly.
    Admitted,
    /// The measured sample equals the sum; not a claim of unchanged sources.
    Tracking,
    /// No candidate has yet passed a test.
    Testing {
        /// First miss.
        since: u64,
    },
    /// One fit has passed but a rival is not excluded.
    Provisional {
        /// First miss.
        since: u64,
        /// The tested fit, not yet the only possibility.
        block: usize,
    },
    /// At least two tested changes fit. Keep testing, without choosing.
    Tie {
        /// First miss.
        since: u64,
    },
    /// One block was reset using its own power; no law was relearned.
    Reseated {
        /// First miss, not the later confirmation time.
        since: u64,
        /// The block whose state changed.
        block: usize,
    },
    /// No decision on a part. Restart joint inference at the first miss.
    Rejoined {
        /// First miss.
        since: u64,
        /// Why the old model was dropped.
        reason: Reason,
    },
    /// Search or checked arithmetic exhausted; drop the model, not evidence
    /// against any particular block.
    Refused(Error),
}

/// One contribution to the next forecast, in units of `1 / scale` samples.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Part {
    /// Signed numerator. All parts of a split share the same scale.
    pub value: i128,
    /// Positive common denominator.
    pub scale: i128,
    /// Nonnegative error bound in numerator units.
    pub radius: i128,
}

enum State {
    Joint(Option<Vec<i64>>),
    Blocks(Assembly),
}

/// A bounded reader for consecutive counts from one port. No law bank,
/// channel labels or change times are supplied.
pub struct Reader {
    order: usize,
    error: u64,
    index: u64,
    window: Vec<i64>,
    state: State,
    forecast: Option<i64>,
}

impl Reader {
    /// Fit the newest `2 * order` counts with [`rank::infer`]. The order
    /// ceiling must be in `1..=MAX_DEGREE`. `error` is per measured count.
    pub fn new(order: usize, error: u64) -> Option<Self> {
        (1..=MAX_DEGREE).contains(&order).then(|| Self {
            order,
            error,
            index: 0,
            window: Vec::with_capacity(2 * order),
            state: State::Joint(None),
            forecast: None,
        })
    }

    /// Prediction for the next unread sample. Withheld during attribution.
    pub fn forecast(&self) -> Option<i64> {
        self.forecast
    }

    /// The proposed or admitted split, also available while testing a break.
    pub fn split(&self) -> Option<&CoprimeSplit> {
        match &self.state {
            State::Blocks(a) => Some(&a.split),
            State::Joint(_) => None,
        }
    }

    /// Contributions in block order. Empty without a split forecast.
    pub fn parts(&self) -> impl Iterator<Item = Part> + '_ {
        let active = match &self.state {
            State::Blocks(a) if self.forecast.is_some() => Some(a),
            _ => None,
        };
        active.into_iter().flat_map(Assembly::parts)
    }

    /// Score the previous prediction, then form a new one. Keeps at most
    /// twice the order ceiling in raw samples and at most one joint order
    /// of trial values. A reader exhausting its `u64` clock refuses further input.
    pub fn push(&mut self, sample: i64) -> Decision {
        let index = self.index;
        let result = index
            .checked_add(1)
            .ok_or(Error::ArithmeticLimit)
            .and_then(|next| {
                self.index = next;
                self.receive(index, sample)
            });
        match result {
            Ok(Decision::Rejoined { since, reason }) => {
                self.state = State::Joint(None);
                self.forecast = None;
                Decision::Rejoined { since, reason }
            }
            Ok(event) => event,
            Err(error) => {
                self.state = State::Joint(None);
                self.window.clear();
                self.forecast = None;
                Decision::Refused(error)
            }
        }
    }

    fn receive(&mut self, index: u64, sample: i64) -> Result<Decision, Error> {
        if let State::Blocks(a) = &mut self.state {
            let event = a.receive(index, sample)?;
            self.forecast = a.forecast();
            if self.forecast.is_some() {
                self.window.clear();
            } else {
                self.window.push(sample);
            }
            return Ok(event);
        }
        if self.window.len() == 2 * self.order {
            self.window.remove(0);
        }
        self.window.push(sample);
        if let State::Joint(Some(law)) = &self.state {
            if self.forecast != Some(sample) {
                self.window.clear();
                self.window.push(sample);
                return Ok(Decision::Rejoined {
                    since: index,
                    reason: Reason::JointMiss,
                });
            }
            self.forecast = Some(rank::next_word(law, &self.window).ok_or(Error::ArithmeticLimit)?);
            return Ok(Decision::Joint);
        }
        if self.window.len() < 2 * self.order {
            return Ok(Decision::Learning(InferError::TooShort));
        }
        let law = match rank::infer(&self.window, self.order) {
            Ok(fit) => fit.law,
            Err(e) => return Ok(Decision::Learning(e)),
        };
        self.install(law)
    }

    fn install(&mut self, law: Vec<i64>) -> Result<Decision, Error> {
        let expected = rank::next_word(&law, &self.window).ok_or(Error::ArithmeticLimit)?;
        self.forecast = Some(expected);
        if law.len() > 2 && law[0] != 0 {
            let p: Vec<_> = law.iter().copied().map(i128::from).collect();
            let split = CoprimeSplit::new(&p)?;
            if split.blocks().len() > 1 {
                let a = Assembly::new(split, &self.window, self.error)?;
                assert_eq!(a.forecast(), Some(expected));
                self.state = State::Blocks(a);
                self.window.clear();
                return Ok(Decision::Proposed);
            }
        }
        self.state = State::Joint(Some(law));
        Ok(Decision::Joint)
    }
}

#[cfg(test)]
mod tests;
