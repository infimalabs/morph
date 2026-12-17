//! Select a positive factor with a charge and an orientation. For each real
//! `q` in `[-2, 2]`, forward selects the positive root `r` of `r³ = 1 + q r`;
//! reciprocal selects `1/r` at that **same charge**. [`CubicStep::new`]
//! accepts fractional charges as well as the five named stations:
//!
//! | Charge | Forward | Reciprocal |
//! | ---: | --- | --- |
//! | −2 | 1 / supersilver | supersilver ≈ 2.205569 |
//! | −1 | 1 / supergolden | supergolden ≈ 1.465571 |
//! | 0 | unity | unity |
//! | +1 | plastic ≈ 1.324718 | 1 / plastic |
//! | +2 | golden ≈ 1.618034 | 1 / golden |
//!
//! The two orientation labels at zero select the same factor, one. These ten
//! labels therefore give nine distinct scalar actions. Changing the sign of
//! the charge generally does **not** undo a step.
//!
//! ```
//! # #[cfg(feature = "std")] {
//! use morph::cubic::{CubicStep, Orientation::{Forward, Reciprocal}};
//! let scale = |q, direction| CubicStep::new(q, direction).unwrap().scale();
//! let supergolden = scale(-1.0, Reciprocal);
//! assert_eq!(supergolden, scale(-1.0, Forward).inverse());
//! assert!((supergolden.factor().unwrap() - 1.465571231876768).abs() < 1e-14);
//! assert_ne!(supergolden, scale(1.0, Forward)); // this is plastic
//! # }
//! ```

#[cfg(feature = "std")]
use crate::LogScale;
use core::ops::{Add, Mul, Sub};

/// Exact discriminant of `x³ + ax² + bx + c`, given `[c, b, a]` (lowest
/// degree first). A positive value means three distinct real roots, zero
/// a repeated root and a negative value one real root.
///
/// Accepts coefficients of magnitude at most `2³¹`, including every `i32`.
/// Returns `None` outside that box, even if the result would fit.
///
/// ```
/// use morph::cubic::discriminant;
/// assert_eq!(discriminant([-1, -2, 1]), Some(49));
/// assert_eq!(discriminant([-1, -1, 0]), Some(-23));
/// assert_eq!(discriminant([-1, -1, 1]), Some(0));
/// assert_eq!(discriminant([0, 0, i64::MIN]), None);
/// ```
pub fn discriminant(law: [impl Into<i128>; 3]) -> Option<i128> {
    let law = law.map(Into::into);
    // With M = 2³¹ the sum of absolute terms is at most
    // 5 M⁴ + 22 M³ + 27 M² < 2¹²⁷. Check before any multiplication.
    law.iter()
        .all(|x| x.unsigned_abs() <= 1 << 31)
        .then(|| evaluate(law))
}

fn evaluate<T>([c, b, a]: [T; 3]) -> T
where
    T: Copy + From<i8> + Mul<Output = T> + Add<Output = T> + Sub<Output = T>,
{
    a * a * b * b - T::from(4) * (a * a * a * c + b * b * b) + T::from(18) * a * b * c
        - T::from(27) * c * c
}

/// Binary64 evaluation for real laws, not an exact sign near a repeated root.
#[cfg(feature = "experimental")]
pub(crate) fn real_discriminant(law: [f64; 3]) -> f64 {
    evaluate(law)
}

/// Selects the charge's positive cubic root or its reciprocal.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Orientation {
    /// The positive root `r` of `r³ = 1 + q r`.
    Forward,
    /// Its reciprocal `1/r`.
    Reciprocal,
}

/// A labeled step. At zero charge both orientations project to the identity.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CubicStep {
    charge: f64,
    orientation: Orientation,
}

impl CubicStep {
    /// A step at a charge in `[-2, 2]`; any other charge, or NaN, returns None.
    pub fn new(charge: f64, orientation: Orientation) -> Option<Self> {
        (-2.0..=2.0).contains(&charge).then_some(Self {
            charge,
            orientation,
        })
    }

    /// The charge `q`, in `[-2, 2]`.
    pub const fn charge(self) -> f64 {
        self.charge
    }

    /// Whether the step uses the positive root or its reciprocal.
    pub const fn orientation(self) -> Orientation {
        self.orientation
    }

    /// Project to log scale. Solve the cubic in u = r − 1, so tiny nonzero
    /// charges can move the log coordinate even when the factor rounds to one.
    #[cfg(feature = "std")]
    pub fn scale(self) -> LogScale {
        let q = self.charge;
        let mut u = q / 3.0;
        for _ in 0..12 {
            let residual = ((u + 3.0) * u + (3.0 - q)) * u - q;
            let r = 1.0 + u;
            let derivative = 3.0 * (r * r) - q;
            let next = u - residual / derivative;
            if next == u {
                break;
            }
            u = next;
        }
        let forward = LogScale(u.ln_1p());
        match self.orientation {
            Orientation::Forward => forward,
            Orientation::Reciprocal => forward.inverse(),
        }
    }
}
