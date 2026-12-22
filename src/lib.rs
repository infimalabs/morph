#![no_std]
#![forbid(unsafe_code)]
#![warn(missing_docs)]

//! Work with whole units and keep what the next decision needs.
//! For example, two job batches can use the same five units of service but
//! leave different numbers of jobs unfinished. [`clip::Reading::scan`] counts
//! both; keep the lengths, not the served total, if the horizon may change.
//!
//! Follow `README.md` in the resolved source to verify the dependency and run
//! the service comparison. The shipped `docs/rust.md` shows when direct code
//! is enough and what evidence to keep when inputs change. The [upstream Rust
//! guide][guide] follows `HEAD` and may differ from this build.
//!
#![doc = concat!("[guide]: ", env!("CARGO_PKG_REPOSITORY"), "/blob/HEAD/docs/rust.md")]
//!
//! One crate ships the arithmetic kernel (representations and steps for
//! whole units) and supported caller decisions. Disable default features for
//! core-only use; partition, turn, credit and the service comparison need
//! neither `std` nor an allocator. Default `std` adds standard floating-point
//! math, owned polynomials and clock iterators. The unstable opt-ins are
//! separate: `experimental` requires `std` and includes readers that can
//! allocate; `experimental-grants` also works without default features.
//!
//! The caller verifies identity, calibration and freshness, checks permission
//! and owns external effects. The viewer and some research replays need the
//! matching checkout; see `docs/atlas/README.md` in the resolved source for proof
//! and replay boundaries.
//!
//! # One split, two kinds of state
//!
//! With `std`, tilt 1:2 odds by a factor of six. Use the 3:1 split to locate a
//! slot and to grant service. The address needs the original boundaries; the
//! next grant needs the credit left by the first one.
//!
//! ```
//! # #[cfg(feature = "std")] {
//! use morph::{LogScale, credit::{Credit, Share}, split, turn};
//!
//! // Tilt a 1:2 split by a sixfold preference for the first side.
//! let odds = split::from_weights(1.0, 2.0).unwrap();
//! let tilted = odds.compose(LogScale::from_factor(6.0).unwrap()).unwrap();
//! let weights = split::shares(tilted);
//! let mut ends = [0; 2];
//! let view = split::Weights::of(&weights).unwrap().partition(8, &mut ends).unwrap();
//! assert_eq!([view.range(0).unwrap().end, view.total()], [6, 8]);
//!
//! // A frozen address: cell 1 starts at unit 6.
//! let rank = turn::rank(turn::golden(3), view.total());
//! let address = view.locate(rank).unwrap();
//! assert_eq!(address, (1, 0));
//! assert_eq!(view.rank(address), Some(rank));
//!
//! // A different question: how much new service to grant at this share?
//! let share = Share::from_fraction(weights[0]).unwrap();
//! let (first, carry) = Credit::EVEN.grant(3, share);
//! let (next, _) = carry.grant(1, share);
//! assert_eq!((first, next), (2, 1));
//! # }
//! ```
//!
//! # Representation and guarantees
//!
//! [`credit::Share`] rounds a fraction down to a multiple of 2⁻⁶⁴. Its grant
//! bound applies to that represented share, not the unrounded input.
//!
//! A signed imbalance is not a share. At even odds the former is zero and the latter is one half:
//!
//! ```compile_fail,E0308
//! use morph::credit::Credit;
//! let margin = 0.0_f64;
//! let _ = Credit::EVEN.grant(8, margin); // expected Share, not f64
//! ```
//!
//! Modulo `x − 2`, `cadence` with limit 1 finds `(1, 2)`, but `alias` at
//! step 1 finds no loss. Modulo `x²`, sampling every two steps loses the
//! `x` direction without merging distinct roots. For either call, `Ok(None)`
//! rules out the event. `Err(Error::ArithmeticLimit)` leaves it undecided.
//!
//! A weight is not evidence by itself. Prior odds multiplied by a likelihood ratio
//! give posterior odds under a specified model. Several marginal likelihood ratios
//! multiply when the observations are conditionally independent under each hypothesis.

#[cfg(any(test, feature = "std"))]
extern crate std;

pub mod clip;
#[cfg(feature = "std")]
pub mod clocks;
pub mod cover;
pub mod credit;
pub mod cubic;
#[cfg(feature = "std")]
pub mod cut;
mod determinant;
pub use determinant::determinant_in_place;
#[cfg(any(feature = "experimental-grants", all(test, feature = "std")))]
#[allow(missing_docs)]
pub mod experimental;
pub mod line;
#[cfg(feature = "std")]
pub mod machine;
pub mod menu;
pub mod moment;
pub mod motion;
pub mod paid_read;
pub mod partition;
#[cfg(feature = "std")]
pub mod polynomial;
pub mod price;
pub mod ring;
pub mod search;
pub mod split;
pub mod turn;

/// A finite log factor. Materializing a positive factor may exceed binary64 range.
#[derive(Clone, Copy, Debug, PartialEq, PartialOrd)]
#[repr(transparent)]
pub struct LogScale(f64);

impl LogScale {
    /// Factor one, whose natural logarithm is zero.
    pub const IDENTITY: Self = Self(0.0);

    /// A natural logarithm; NaN or infinity returns None.
    #[inline]
    pub fn from_ln(value: f64) -> Option<Self> {
        value.is_finite().then_some(Self(value))
    }

    /// The log of a finite positive factor; anything else returns None.
    #[cfg(feature = "std")]
    pub fn from_factor(factor: f64) -> Option<Self> {
        (factor.is_finite() && factor > 0.0).then(|| Self(factor.ln()))
    }

    /// The natural logarithm of the factor.
    #[inline]
    pub const fn ln(self) -> f64 {
        self.0
    }

    /// Materialize the rounded positive finite factor, including subnormal values.
    #[cfg(feature = "std")]
    pub fn factor(self) -> Option<f64> {
        let value = self.0.exp();
        (value.is_finite() && value > 0.0).then_some(value)
    }

    /// Apply both steps in sequence. Overflow in the log coordinate returns None.
    #[inline]
    pub fn compose(self, next: Self) -> Option<Self> {
        Self::from_ln(self.0 + next.0)
    }

    /// The reciprocal factor, by exact negation of the log.
    #[inline]
    pub fn inverse(self) -> Self {
        Self(-self.0)
    }

    /// Apply a fraction in [0, 1]. A nonzero log increment rounded to zero
    /// returns None. Zero elapsed time always gives the identity.
    #[inline]
    pub fn fraction(self, elapsed: f64) -> Option<Self> {
        if !(0.0..=1.0).contains(&elapsed) {
            return None;
        }
        let part = self.0 * elapsed;
        (part != 0.0 || self.0 == 0.0 || elapsed == 0.0).then_some(Self(part))
    }

    /// Scale a finite, signed quantity, preserving signed zero. A nonzero
    /// result rounded to zero or infinity returns None. A scale whose factor
    /// overflows or becomes subnormal can still act on a compensating quantity.
    #[cfg(feature = "std")]
    pub fn apply(self, quantity: f64) -> Option<f64> {
        if !quantity.is_finite() {
            return None;
        }
        if quantity == 0.0 || self.0 == 0.0 {
            return Some(quantity);
        }
        let factor = self.0.exp();
        let result = if factor.is_normal() {
            quantity * factor
        } else {
            // A quarter-factor is normal for every possible compensating input.
            // For larger log magnitudes an out-of-range result is unavoidable.
            let quarter = (self.0 * 0.25).exp();
            ((quantity * quarter) * quarter) * quarter * quarter
        };
        (result.is_finite() && result != 0.0).then_some(result)
    }
}

#[cfg(any(test, feature = "experimental"))]
mod closest;
#[cfg(test)]
mod partition_checks;
#[cfg(all(test, feature = "std"))]
mod tests;
