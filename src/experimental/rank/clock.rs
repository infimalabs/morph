use crate::cubic::Orientation;

/// A determinant-one integer companion clock for `x³ + a x² + b x − 1`.
///
/// States contain three consecutive words in time order. A clock describes
/// their transition, not a scalar gain or a unique explanation of the words.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Clock {
    direct: i64,
    inverse: i64,
}

impl Clock {
    /// The traces of the transition and its inverse are `direct = −a` and
    /// `inverse = b`, respectively, for signed coefficients `(a, b)`.
    ///
    /// For the heptagon, reversing the clock swaps the traces, taking
    /// the signed coefficients from `(1, −2)` to `(2, −1)`.
    ///
    /// ```
    /// use morph::experimental::{rank::Clock, unified::UnifiedLaw};
    ///
    /// let (a, b) = (1_i64, -2_i64);
    /// let clock = Clock::from_traces(-a, b);
    /// let law = UnifiedLaw::new(a as f64, b as f64).unwrap();
    /// for (reading, cubic, expected) in [
    ///     (clock, law, [-1, -2, 1, 1]),
    ///     (clock.reverse(), law.reversed(), [-1, -1, 2, 1]),
    /// ] {
    ///     let coefficients = reading.law().unwrap(); // lowest power first
    ///     assert_eq!(coefficients, expected);
    ///     for x in [-2.0, 0.0, 1.0, 2.0] {
    ///         let value = coefficients.iter().rev().fold(0.0, |v, &c| v * x + c as f64);
    ///         assert_eq!(value, cubic.at(x));
    ///     }
    /// }
    /// ```
    pub const fn from_traces(direct: i64, inverse: i64) -> Self {
        Self { direct, inverse }
    }

    /// Select a station at integer charge −2 through 2. At zero both
    /// orientations give the same three-cycle, not the identity on triples.
    pub const fn station(charge: i64, orientation: Orientation) -> Option<Self> {
        if charge < -2 || charge > 2 {
            return None;
        }
        Some(match orientation {
            Orientation::Forward => Self::from_traces(0, -charge),
            Orientation::Reciprocal => Self::from_traces(-charge, 0),
        })
    }

    /// Characteristic coefficients, oldest first as in [`super::Reader`].
    /// `None` means the quadratic coefficient `−direct` does not fit an `i64`.
    pub fn law(self) -> Option<[i64; 4]> {
        Some([-1, self.inverse, self.direct.checked_neg()?, 1])
    }

    /// The law on words presented in reverse order. This is not a step back
    /// on words still in their original order; use [`Self::undo`] for that.
    pub const fn reverse(self) -> Self {
        Self::from_traces(self.inverse, self.direct)
    }

    /// Advance one word. `None` means the result does not fit an `i64`.
    pub fn step(self, [u, v, w]: [i64; 3]) -> Option<[i64; 3]> {
        let leading = i128::from(self.direct) * i128::from(w);
        let middle = i128::from(self.inverse) * i128::from(v);
        let next = leading.checked_sub(middle)?.checked_add(i128::from(u))?;
        Some([v, w, next.try_into().ok()?])
    }

    /// Undo one step with the same law, retaining the original word order.
    pub fn undo(self, [v, w, z]: [i64; 3]) -> Option<[i64; 3]> {
        let [w, v, u] = self.reverse().step([z, w, v])?;
        Some([u, v, w])
    }

    /// Characteristic law of the `ticks`th power of the transition. Its state
    /// consists of consecutive words **on the coarse grid**, not the original
    /// triple. There may be a lower-order law on that grid, and skipped words
    /// need not be recoverable. Zero gives the characteristic law of the identity.
    /// `None` means a checked intermediate or output trace exceeded its range.
    ///
    /// For plastic, `y = ρ²⁹` has law `y³ − 3480 y² − y − 1 = 0`, hence
    /// `y − 3480 = 1/y + 1/y²`. Dividing the law by the sampled shift `S`
    /// gives `S² − 3480 S − 1 = S⁻¹` on every sampled history. The term
    /// missed by a two-word forecast is the preceding word. Even rounding
    /// `1, y, y²` to integers exposes it. The conjugate pair contributes
    /// at most `2/√y < 1/2` at either positive power, so the nearest
    /// integers there are the traces.
    ///
    /// ```
    /// use morph::experimental::rank::Clock;
    /// let coarse = Clock::from_traces(0, -1).stride(29).unwrap();
    /// assert_eq!(coarse.law(), Some([-1, -1, -3480, 1]));
    /// // The quadratic predicts 3480² + 1 from (1, 3480), one too low.
    /// assert_eq!(coarse.stride(2).unwrap().law().unwrap()[2], -(3480 * 3480 + 2));
    /// ```
    pub fn stride(self, ticks: u32) -> Option<Self> {
        if ticks == 0 {
            return Some(Self::from_traces(3, 3));
        }
        if ticks == 1 {
            return Some(self);
        }
        // Keep traces at n−1, n, n+1 in each direction, starting at n=1.
        // Append one binary digit to n. The last digit needs no neighbours.
        let (x, y) = (i128::from(self.direct), i128::from(self.inverse));
        let mut p = [3, x, x * x - 2 * y];
        let mut q = [3, y, y * y - 2 * x];
        for bit in (1..ticks.ilog2()).rev() {
            let extend = |[a, b, c]: [i128; 3], [u, v, w]: [i128; 3], direct, inverse| {
                let even = twice(b, v)?;
                let after = adjacent(b, c, v, direct, u)?;
                if ticks & (1 << bit) == 0 {
                    Some([adjacent(b, a, v, inverse, w)?, even, after])
                } else {
                    Some([even, after, twice(c, w)?])
                }
            };
            (p, q) = (extend(p, q, x, y)?, extend(q, p, y, x)?);
        }
        let [direct, inverse] = if ticks == 2 {
            [p[2], q[2]]
        } else if ticks & 1 == 0 {
            [twice(p[1], q[1])?, twice(q[1], p[1])?]
        } else {
            [
                adjacent(p[1], p[2], q[1], x, q[0])?,
                adjacent(q[1], q[2], p[1], y, p[0])?,
            ]
        };
        Some(Self::from_traces(
            direct.try_into().ok()?,
            inverse.try_into().ok()?,
        ))
    }
}

// p_n = sum λ^n, q_n = p_{−n}. Since the three roots multiply to one,
// off-diagonal terms in p_n² sum to 2q_n, and those in p_n p_{n+1}
// sum to Σ λ^(−n)(p_1 − λ) = q_n p_1 − q_{n−1}.
fn twice(p: i128, q: i128) -> Option<i128> {
    p.checked_mul(p)?.checked_sub(q.checked_mul(2)?)
}

fn adjacent(a: i128, b: i128, v: i128, direct: i128, u: i128) -> Option<i128> {
    a.checked_mul(b)?
        .checked_sub(v.checked_mul(direct)?)?
        .checked_add(u)
}

#[cfg(test)]
mod tests;
