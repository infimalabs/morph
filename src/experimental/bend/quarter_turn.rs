use core::f64::consts::FRAC_PI_2;

/// Least mean squared speed for one shared quarter turn, with the unturned
/// motion and its clock fixed. Prepare once, then apply [`Self::correction`]
/// to the evenly turning frame, not separately to each label's clock.
///
/// Let `p(t)` be the unturned coordinates perpendicular to a fixed axis
/// through the moving centroid. Average over labels with fixed weights.
/// For `θ = πt/2` on unit time this requires
///
/// ```text
/// J = mean |p|² = a cos² θ + b sin² θ,
/// L = mean det(p, p′) constant.
/// ```
///
/// **Proof.** Rotating by `α` adds `J α′² + 2 L α′` to mean squared speed.
/// Translation cancels on centering. For `α(0) = 0, α(1) = π/2` the second
/// term integrates to `π L` regardless of timing. Cauchy–Schwarz gives
/// `∫ J α′² ≥ (π/2)² / ∫ (1/J)` with equality exactly for constant `J α′`.
/// The vector `(√a cos θ, √b sin θ)` has squared length `J` and determinant
/// with its derivative `(π/2)√(ab)`. Its direction therefore gives the
/// minimizing angle, without integration. The correction uses its dot and
/// signed cross products with the evenly turning unit vector.
///
/// Two opposite points at radius `√J` thus trace an ellipse. Endpoints
/// alone do not suffice: at radius `hypot(√a (1−t), √b t)` the straight
/// chord instead minimizes motion. Both have the same halfway direction.
#[derive(Clone, Copy, Debug)]
pub struct QuarterTurn {
    start: f64,
    end: f64,
}

impl QuarterTurn {
    /// Prepare from the initial and final mean squared distances to the
    /// axis. Both must be finite and positive. The caller checks the path
    /// between them against the moment law in [`QuarterTurn`].
    #[must_use]
    pub fn new(a: f64, b: f64) -> Option<Self> {
        if !(a > 0.0 && b > 0.0 && a.is_finite() && b.is_finite()) {
            return None;
        }
        Some(Self {
            start: a.sqrt(),
            end: b.sqrt(),
        })
    }

    /// `(sin(θ−α), cos(θ−α))` at progress `amount` in `[0, 1]`, else `None`.
    /// Apply this rotation to a frame turning by `−θ`; negate the sine for
    /// a frame turning by `+θ`. Both endpoints get the identity. Swapping
    /// the moments and reversing progress negates the correction angle.
    #[must_use]
    pub fn correction(self, amount: f64) -> Option<(f64, f64)> {
        self.turn(amount, false)
    }

    /// A lower peak instead of least energy. Same convention, endpoints
    /// and domain as [`Self::correction`]. Use the same moment law, but
    /// price only the RMS speed from the turn, `√J |α′|`. This is neither
    /// the speed of the fastest point nor speed from changing the shape.
    ///
    /// Let `q ≥ 1` be the larger endpoint RMS radius divided by the smaller.
    /// In units of the even turn's peak, put `u = (1 + 1/q)/2`, `v = 1/√q`.
    /// This turn peaks at `(u + v)/2`; no timing can beat `√(uv)`.
    /// The bounds coincide at equal moments but can be far apart for
    /// extreme ratios. [`Self::costs`] does not price this schedule.
    #[must_use]
    pub fn peak_correction(self, amount: f64) -> Option<(f64, f64)> {
        self.turn(amount, true)
    }

    fn turn(self, amount: f64, limit_peak: bool) -> Option<(f64, f64)> {
        if !(0.0..=1.0).contains(&amount) {
            return None;
        }
        if amount == 0.0 || amount == 1.0 || self.start == self.end {
            return Some((0.0, 1.0));
        }
        // Measure from the nearer end. Never form b/a: even the ratio
        // of the square roots can overflow for finite endpoint moments.
        let (s, c) = if amount <= 0.5 {
            (FRAC_PI_2 * amount).sin_cos()
        } else {
            let (c, s) = (FRAC_PI_2 * (1.0 - amount)).sin_cos();
            (s, c)
        };
        let unit = |x: f64, y: f64| {
            let length = x.hypot(y);
            (x / length, y / length)
        };
        let correction = |a: f64, b: f64| unit((a - b) * s * c, a * c * c + b * s * s);
        let low = correction(self.start, self.end);
        if !limit_peak {
            return Some(low);
        }
        // Bisect Even and Low, then bisect with the turn for √q.
        // Subtracting the even angle commutes with both bisections.
        let first = unit(low.0, 1.0 + low.1);
        let middle = correction(self.start.sqrt(), self.end.sqrt());
        Some(unit(first.0 + middle.0, first.1 + middle.1))
    }

    /// `[even, least]` for the turning term `∫ J α′²` alone, excluding the
    /// common `π L` and unturned motion. These are `(π/2)²` times the
    /// arithmetic and geometric means of `a, b`. Their difference is
    /// `π²(√a−√b)²/8`. A cost can overflow even when the rotation is finite.
    #[must_use]
    pub fn costs(self) -> [f64; 2] {
        let x = FRAC_PI_2 * self.start;
        let y = FRAC_PI_2 * self.end;
        let least = x * y;
        let gap = x - y;
        [least + 0.5 * gap * gap, least]
    }
}
