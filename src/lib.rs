#![no_std]
#![forbid(unsafe_code)]
#![warn(missing_docs)]

//! Divide whole units, choose under a budget and resume after an input changes.
//! In the dependency you resolved, start with `README.md` to check its source
//! and features, then use `docs/rust.md` to compare direct code with saved state.
//! The [upstream Rust guide][guide] follows `HEAD` and may differ from this build.
//!
#![doc = concat!("[guide]: ", env!("CARGO_PKG_REPOSITORY"), "/blob/HEAD/docs/rust.md")]
//!
//! - **Repack records:** [`partition::RankSpan`] keeps possible ranks, not a guessed byte.
//! - **Change a limit or fee:** keep cuts by [`partition::ordered::by_count`],
//!   the winning interval from [`price::select`] or exact spend rows in [`menu::Table`].
//! - **Resume a scan:** [`search::Cursor::transfer`] requires a verified unchanged prefix.
//! - **Correct an open charge:** [`credit::Reservations`] keeps the issue terms, not proof of delivery.
//! - **Buy one observation:** [`paid_read::ReadMenu`] compares channels, not authorization.
#![cfg_attr(
    feature = "std",
    doc = "- **Change a command table:** [`machine::Machine::carry`] keeps all possible openings (`std`)."
)]
#![cfg_attr(
    not(feature = "std"),
    doc = "- **Change a command table:** enable `std` for `machine::Machine::carry`."
)]
//!
//! With the default `std` feature, this example tilts odds of 1:2 by a factor of six.
//! It uses the resulting 3:1 split first to address eight slots, then to grant service
//! as three units arrive together and a fourth arrives later.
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
//! For proofs in the source checkout, see `docs/proofs/README.md` (CORE.TABLE).
//!
//! A signed imbalance is not a share. At even odds the former is zero and the latter is one half:
//!
//! ```compile_fail,E0308
//! use morph::credit::Credit;
//! let margin = 0.0_f64;
//! let _ = Credit::EVEN.grant(8, margin); // expected Share, not f64
//! ```
//!
//! | Component | Operation and guarantee |
//! | --- | --- |
//! | [`partition`] | Convert rank to `(cell, offset)` and back on fixed whole-unit ends. Descending ends are invalid. Empty cells and the final end have no address. |
//! | [`credit`] | Start at [`credit::Credit::EVEN`]. Carry the returned word to keep cumulative grants within half a unit of represented entitlement, even across a restart. [`credit::serve`] picks among many recipients and preserves the balance sum. |
//! | [`credit::settle`] | Replace the reserved charge with the actual cost for the chosen recipient. Refusal leaves post-pick balances unchanged. |
//! | [`LogScale`] | Compose, invert or subdivide finite log factors. Converting or applying a factor requires `std`; a finite log can still give a factor outside binary64 range. |
//! | [`split`] | Round cumulative shares once to whole-unit ends. Zero total weight is invalid. Different weights can give the same ends. Converting between odds, shares and margins requires `std`. |
//! | `cut` (`std`) | Raise the remaining fraction to a power. The reciprocal power undoes the real map, but cannot recover a cut rounded to an endpoint. |
//! | [`turn`] | An odd step permutes the `u64` positions. Mapping to a rank can lose the position. The permutation does not guarantee fair grants as shares change. |
//! | [`cubic`] | For `q` in `[-2, 2]`, `Forward` selects the positive root of `r³ = 1 + q r`. `Reciprocal` selects `1/r` at the **same** `q`. Other charges are refused. Conversion to [`LogScale`] requires `std`. |
//! | [`cover`] | Fetch point `i` directly with [`cover::golden`] (two shares) or [`cover::plastic`] (three). Adding points can change the last share, the slot midpoint. With `std`, `cover::rests` enumerates points from distinct real roots. |
//! | `clocks` (`std`) | Enumerate points in order. `cover::crystal(8).nth(7)` walks past seven points. `cover::plastic(7, 8)` computes point 7 directly. The lattice separation bound does not carry over to the ball. |
//! | [`search`] | Unknown slots remain open. A witness establishes a match in one scope, not a right to act. |
//! | [`paid_read`] | Price one reply against stopping. A tie stops. |
//! | [`price`] | A changed rival or eligibility can invalidate the winning interval. |
//! | [`menu`] | Choose one entry per independent menu under a shared ceiling. |
//! | [`ring`] | Compute with exact golden, plastic and heptagon integers in their power bases. Checked operations refuse intermediate `i128` exhaustion. No `std` required. |
//! | [`line`](mod@line) | Given exact abscissas and closed ordinate bands, find one line meeting all of them or exclude every line. A support witness is not a motion forecast. No `std` required. |
//! | `machine` (`std`) | Compile a complete command table into executable classes. Migrate a checkpoint or replay a word that separates two possible starts. |
//! | [`determinant_in_place`] | Signed determinant of a square integer matrix. On success a row swap negates it and dependent rows give `Some(0)`. Non-square input or `i128` overflow gives `None`, even if the determinant would fit. The rows serve as scratch. |
//! | `polynomial` (`std`) | Divide, invert and compose integer polynomials. `cadence` finds the first return to a nonzero scalar multiple within a step limit. `alias` reports root images that merge when sampling every `k` steps, or loss of multiplicity at zero. |
//!
//! Modulo `x − 2`, `cadence` with limit 1 finds `(1, 2)`, but `alias` at
//! step 1 finds no loss. Modulo `x²`, sampling every two steps loses the
//! `x` direction without merging distinct roots. For either call, `Ok(None)`
//! rules out the event. `Err(Error::ArithmeticLimit)` leaves it undecided.
//!
//! Disable default features for the `core`-only library; partition, turn and credit
//! need neither `std` nor an allocator. The default `std` feature enables standard
//! floating-point math, owned polynomial arithmetic and the clocks' covers. The
//! opt-in `experimental` feature enables `std` and adds unstable transformations
//! and sensors; its streaming readers can allocate.
//! Use `experimental-grants` without default features for the allocator-free,
//! unstable credit range and locked-grant planner.
//!
//! A weight is not evidence by itself. Prior odds multiplied by a likelihood ratio
//! give posterior odds under a specified model. Several marginal likelihood ratios
//! multiply when the observations are conditionally independent under each hypothesis.

#[cfg(any(test, feature = "std"))]
extern crate std;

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
