//! Exact power-basis arithmetic in `Z[φ]`, `Z[ρ]` and `Z[t]` for the
//! heptagon. [`Golden`] and [`Plastic`] have squarefree discriminants 5
//! and −23. [`Heptagon`] has discriminant 49 and three real embeddings.
//! Checked operations return `None` if an intermediate does not fit `i128`.

/// Coefficients of `a + bφ`, in ascending order. Signs are read in the real
/// embedding φ = (1 + √5)/2; [`Self::galois`] gives the other embedding.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct Golden(pub [i128; 2]);

impl Golden {
    /// The golden ratio `φ = (1 + √5)/2`, the root of `x² = x + 1` above one,
    /// as the nearest binary64 number.
    pub const PHI: f64 = 1.618_033_988_749_895;

    /// Approximate `a + bφ` in the positive real embedding, `φ = (1 + √5)/2`.
    /// The other embedding is [`Self::galois`] followed by `value`. Rounding
    /// and cancellation can lose even the sign; use [`Self::signum`] for that.
    pub const fn value(self) -> f64 {
        let [a, b] = self.0;
        a as f64 + b as f64 * Self::PHI
    }

    /// Evaluate ascending integer coefficients at φ. The empty sum is zero.
    pub fn from_polynomial(coefficients: &[i128]) -> Option<Self> {
        coefficients
            .iter()
            .rev()
            .try_fold(Self::default(), |Self([a, b]), &k| {
                Some(Self([b.checked_add(k)?, a.checked_add(b)?]))
            })
    }

    /// Add coefficientwise.
    pub fn checked_add(self, other: Self) -> Option<Self> {
        let ([a, b], [c, d]) = (self.0, other.0);
        Some(Self([a.checked_add(c)?, b.checked_add(d)?]))
    }

    /// Subtract coefficientwise.
    pub fn checked_sub(self, other: Self) -> Option<Self> {
        let ([a, b], [c, d]) = (self.0, other.0);
        Some(Self([a.checked_sub(c)?, b.checked_sub(d)?]))
    }

    /// Multiply in the power basis, reducing φ² to 1 + φ.
    pub fn checked_mul(self, other: Self) -> Option<Self> {
        let ([a, b], [c, d]) = (self.0, other.0);
        let bd = b.checked_mul(d)?;
        Some(Self([
            a.checked_mul(c)?.checked_add(bd)?,
            a.checked_mul(d)?
                .checked_add(b.checked_mul(c)?)?
                .checked_add(bd)?,
        ]))
    }

    /// The other real embedding, in the same basis: φ ↦ 1 − φ.
    pub fn galois(self) -> Option<Self> {
        let [a, b] = self.0;
        Some(Self([a.checked_add(b)?, b.checked_neg()?]))
    }

    /// Sum over both embeddings: the basis traces are 2 and 1.
    pub fn trace(self) -> Option<i128> {
        let [a, b] = self.0;
        a.checked_mul(2)?.checked_add(b)
    }

    /// Product of both embeddings, `a² + ab − b²`.
    pub fn norm(self) -> Option<i128> {
        let [a, b] = self.0;
        a.checked_mul(a)?
            .checked_add(a.checked_mul(b)?)?
            .checked_sub(b.checked_mul(b)?)
    }

    /// An algebraic integer is a unit exactly when its norm is ±1.
    pub fn is_unit(self) -> Option<bool> {
        Some(matches!(self.norm()?, -1 | 1))
    }

    /// Exact sign of `a + bφ` for every pair of `i128` coefficients.
    ///
    /// Multiplication by positive φ preserves the sign. Opposite signs
    /// make the addition safe. If the new pair still disagrees, `|a| > |b|`
    /// and the sum of magnitudes has fallen from `|a| + |b|` to `|a|`.
    pub const fn signum(self) -> i128 {
        let [mut a, mut b] = self.0;
        while a.signum() * b.signum() < 0 {
            (a, b) = (b, a + b);
        }
        if a == 0 { b.signum() } else { a.signum() }
    }
}

/// Coefficients of `a + bρ + cρ²`, in ascending order. Conjugate embeddings
/// are numerical readouts, not coordinates of this type.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct Plastic(pub [i128; 3]);

impl Plastic {
    /// The plastic ratio ρ, the real root of `x³ = x + 1`, as the nearest
    /// binary64 number.
    pub const RHO: f64 = 1.324_717_957_244_746;

    /// Approximate `a + bρ + cρ²` at the real root ρ. Rounding and
    /// cancellation can lose even the sign; use [`Self::signum`] for that.
    pub const fn value(self) -> f64 {
        let [a, b, c] = self.0;
        a as f64 + Self::RHO * (b as f64 + Self::RHO * c as f64)
    }

    /// Evaluate ascending integer coefficients at ρ. The empty sum is zero.
    pub fn from_polynomial(coefficients: &[i128]) -> Option<Self> {
        coefficients
            .iter()
            .rev()
            .try_fold(Self::default(), |Self([a, b, c]), &k| {
                Some(Self([k.checked_add(c)?, a.checked_add(c)?, b]))
            })
    }

    /// Add coefficientwise.
    pub fn checked_add(self, other: Self) -> Option<Self> {
        let ([a, b, c], [d, e, f]) = (self.0, other.0);
        Some(Self([
            a.checked_add(d)?,
            b.checked_add(e)?,
            c.checked_add(f)?,
        ]))
    }

    /// Subtract coefficientwise.
    pub fn checked_sub(self, other: Self) -> Option<Self> {
        let ([a, b, c], [d, e, f]) = (self.0, other.0);
        Some(Self([
            a.checked_sub(d)?,
            b.checked_sub(e)?,
            c.checked_sub(f)?,
        ]))
    }

    /// Multiply by ρ. Since `ρ³ = ρ + 1`, `[a, b, c]` becomes `[c, a+c, b]`.
    /// Returns `None` only if the sum does not fit `i128`. Every successful
    /// step can be undone by [`Self::checked_div_rho`].
    pub fn checked_mul_rho(self) -> Option<Self> {
        let [a, b, c] = self.0;
        Some(Self([c, a.checked_add(c)?, b]))
    }

    /// Divide by ρ exactly, undoing [`Self::checked_mul_rho`].
    /// Only `b−a` must fit. Multiplying by `ρ²−1` via [`Self::checked_mul`]
    /// can instead overflow while negating `a`, even when `b == a`.
    pub fn checked_div_rho(self) -> Option<Self> {
        let [a, b, c] = self.0;
        Some(Self([b.checked_sub(a)?, c, a]))
    }

    /// Multiply in the power basis, reducing the two high powers of ρ.
    pub fn checked_mul(self, other: Self) -> Option<Self> {
        let mut p = [0_i128; 5];
        for (i, a) in self.0.into_iter().enumerate() {
            for (j, b) in other.0.into_iter().enumerate() {
                p[i + j] = p[i + j].checked_add(a.checked_mul(b)?)?;
            }
        }
        Self::from_polynomial(&p)
    }

    /// Sum over the three embeddings: the basis traces are 3, 0 and 2.
    pub fn trace(self) -> Option<i128> {
        let [a, _, c] = self.0;
        a.checked_mul(3)?.checked_add(c.checked_mul(2)?)
    }

    /// Exact sign of `a + bρ + cρ²`: −1, 0 or 1 for every `i128` triple.
    /// Unlike [`Self::norm`], this needs no products. It takes at most 780
    /// updates, using only the three coefficients and constant scratch.
    /// A difference must itself fit before its sign can be tested.
    ///
    /// ```
    /// use morph::ring::Plastic;
    /// // Is 1/ρ = ρ² − 1 greater than 3/4?
    /// assert_eq!(Plastic([-7, 0, 4]).signum(), 1);
    /// ```
    pub fn signum(self) -> i128 {
        // In recurrence order x + yρ² + zρ, each shift multiplies by ρ.
        // The complex pair shrinks until all three signs agree. See
        // “The sign of a plastic integer” in docs/proofs/weights.md.
        let [a, b, c] = self.0;
        let mut state = [a, c, b];
        loop {
            let [x, y, z] = state;
            if x >= 0 && y >= 0 && z >= 0 {
                return x.max(y).max(z).signum();
            }
            if x <= 0 && y <= 0 && z <= 0 {
                return -1;
            }
            if let Some(next) = x.checked_add(y) {
                state = [y, z, next];
                continue;
            }

            // x and y agree, z opposes. Skip the oversized x+y by
            // shifting four places, adding opposite signs first.
            let u = y + z;
            if u == 0 || u.signum() == y.signum() {
                return y.signum(); // [x+y, u, x+u] already agrees
            }
            let v = x + u;
            let Some(w) = v.checked_add(y) else {
                return y.signum(); // v and w agree and |ρw| > |u|
            };
            state = [u, v, w];
        }
    }

    /// Determinant of multiplication by this element. Its columns in the
    /// power basis are `(a,b,c)`, `(c,a+c,b)` and `(b,b+c,a+c)`.
    pub fn norm(self) -> Option<i128> {
        let [a, b, c] = self.0;
        let s = a.checked_add(c)?;
        let t = b.checked_add(c)?;
        let minor =
            |a: i128, b: i128, c: i128, d: i128| a.checked_mul(d)?.checked_sub(b.checked_mul(c)?);
        a.checked_mul(minor(s, t, b, s)?)?
            .checked_sub(c.checked_mul(minor(b, t, c, s)?)?)?
            .checked_add(b.checked_mul(minor(b, s, c, b)?)?)
    }

    /// An algebraic integer is a unit exactly when its norm is ±1.
    pub fn is_unit(self) -> Option<bool> {
        Some(matches!(self.norm()?, -1 | 1))
    }
}

/// Coefficients of `a + bt + ct²`, with `t = 2 cos(2π/7)` and
/// `t³ = 1 + 2t − t²`. The two other embeddings send `t` to `2 cos(4π/7)`
/// and `2 cos(6π/7)`. No numerical root finding is needed for arithmetic.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct Heptagon(pub [i128; 3]);

impl Heptagon {
    /// Approximate this element in one embedding, given its real root `t`.
    /// Prepare the three roots once and map this read over them. Cancellation
    /// can lose the sign; neither the trace nor the norm needs this read.
    pub const fn at(self, t: f64) -> f64 {
        let [a, b, c] = self.0;
        a as f64 + t * (b as f64 + t * c as f64)
    }

    fn times_t(self) -> Option<Self> {
        let [a, b, c] = self.0;
        Some(Self([
            c,
            a.checked_add(c.checked_mul(2)?)?,
            b.checked_sub(c)?,
        ]))
    }

    /// Reduce ascending integer coefficients by the heptagon law.
    pub fn from_polynomial(coefficients: &[i128]) -> Option<Self> {
        coefficients
            .iter()
            .rev()
            .try_fold(Self::default(), |v, &k| {
                let Self([a, b, c]) = v.times_t()?;
                Some(Self([a.checked_add(k)?, b, c]))
            })
    }

    /// Add coefficientwise.
    pub fn checked_add(self, other: Self) -> Option<Self> {
        let ([a, b, c], [d, e, f]) = (self.0, other.0);
        Some(Self([
            a.checked_add(d)?,
            b.checked_add(e)?,
            c.checked_add(f)?,
        ]))
    }

    /// Subtract coefficientwise.
    pub fn checked_sub(self, other: Self) -> Option<Self> {
        let ([a, b, c], [d, e, f]) = (self.0, other.0);
        Some(Self([
            a.checked_sub(d)?,
            b.checked_sub(e)?,
            c.checked_sub(f)?,
        ]))
    }

    /// Multiply by Horner's rule in the reduced basis.
    pub fn checked_mul(self, other: Self) -> Option<Self> {
        let [a, b, c] = self.0;
        other
            .0
            .into_iter()
            .rev()
            .try_fold(Self::default(), |acc, k| {
                acc.times_t()?.checked_add(Self([
                    a.checked_mul(k)?,
                    b.checked_mul(k)?,
                    c.checked_mul(k)?,
                ]))
            })
    }

    /// Sum of the three readings: the basis traces are 3, −1 and 5.
    pub fn trace(self) -> Option<i128> {
        let [a, b, c] = self.0;
        a.checked_mul(3)?
            .checked_sub(b)?
            .checked_add(c.checked_mul(5)?)
    }

    /// Product of the three readings, computed exactly as the determinant
    /// of multiplication on `1,t,t²`. Nonzero elements have nonzero norm.
    pub fn norm(self) -> Option<i128> {
        let next = self.times_t()?;
        crate::determinant_in_place(&mut [self.0, next.0, next.times_t()?.0])
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn heptagon_reduction_and_units() {
        let t = Heptagon([0, 1, 0]);
        let square = t.checked_mul(t).unwrap();
        let cube = Heptagon([1, 2, -1]);
        assert_eq!(t.checked_mul(square), Some(cube));
        assert_eq!(square.checked_mul(square), Some(Heptagon([-1, -1, 3])));
        assert_eq!(
            Heptagon::from_polynomial(&[-1, -2, 1, 1]),
            Some(Heptagon::default())
        );
        assert_eq!(cube.checked_sub(t).unwrap().checked_add(t), Some(cube));
        assert_eq!((square.trace(), cube.trace()), (Some(5), Some(-4)));
        assert_eq!((t.norm(), Heptagon([1, 1, 0]).norm()), (Some(1), Some(-1)));
        assert_eq!(Heptagon::default().norm(), Some(0));
        let large = Heptagon([i128::MAX, 0, 0]);
        assert_eq!(large.checked_mul(large), None);
        assert_eq!(large.norm(), None);
        assert_eq!(large.trace(), None);
    }

    #[cfg(feature = "experimental")]
    #[test]
    fn heptagon_clock_differences_have_three_real_readings() {
        use crate::experimental::laguerre::MonicLaw;
        let law = MonicLaw::new(&[-1.0, -2.0, 1.0]).unwrap();
        let rest = |tick: fn(&MonicLaw, f64) -> Option<f64>| {
            (0..8).try_fold(0.0, |x, _| tick(&law, x)).unwrap()
        };
        let (a, b) = (rest(MonicLaw::tick), rest(MonicLaw::tick_minus));
        let roots = [a, b, -1.0 - a - b];
        assert!(roots[0] > 1.0 && roots[1] > -1.0 && roots[1] < 0.0 && roots[2] < -1.0);
        let cyclic = crate::experimental::unified::UnifiedLaw::new(1.0, -2.0)
            .unwrap()
            .cyclic_rests()
            .unwrap();
        for (tick, direct) in roots.into_iter().zip(cyclic) {
            assert!((tick - direct).abs() < 1e-14);
        }
        for i in -4..=4 {
            for j in -4..=4 {
                // Subtract the nearest integer on the first reading, as at a turn seam.
                let diff = Heptagon([0, i, j]);
                let x = diff
                    .checked_sub(Heptagon([diff.at(a).round() as i128, 0, 0]))
                    .unwrap();
                let values = roots.map(|t| x.at(t));
                let norm = x.norm().unwrap();
                assert_eq!(norm == 0, i == 0 && j == 0);
                assert!((values.iter().product::<f64>() - norm as f64).abs() < 1e-10);
                assert!((values.iter().sum::<f64>() - x.trace().unwrap() as f64).abs() < 1e-12);
            }
        }
    }

    #[test]
    fn one_cut_recovers_the_other() {
        // Golden: opening the long side puts the old short length at the far end.
        let u = Golden([-1, 1]);
        let short = u.checked_mul(u).unwrap();
        assert_eq!(Some(short), Golden([1, 0]).checked_sub(u));
        // At sqrt(u) the outside piece has width u. It stays the longer one.
        assert_eq!(u.checked_sub(short).unwrap().signum(), 1);

        // Plastic: start at either cut. Measure the new boundary from the left.
        let one = Plastic([1, 0, 0]);
        let power = |n| (0..n).fold(one, |x, _| x.checked_div_rho().unwrap());
        let recut = |long: Plastic| {
            let short = one.checked_sub(long).unwrap();
            let square = long.checked_mul(long).unwrap();
            if square.checked_sub(short).unwrap().signum() < 0 {
                one.checked_sub(short.checked_mul(long).unwrap()).unwrap()
            } else {
                square
            }
        };
        assert_eq!(recut(power(2)), power(1));
        assert_eq!(recut(power(1)), power(2));

        // The preset reaches the same second cut. Neither orientation restores its first.
        let first = power(3);
        let second = first.checked_add(power(4)).unwrap();
        assert_eq!(second, power(1));
        let outward = recut(second);
        let inward = second.checked_sub(outward).unwrap();
        assert_eq!((outward, inward), (power(2), power(6)));
        assert!(inward != first && outward != first);
    }

    #[test]
    fn one_cut_from_halves_and_eighths() {
        // Split in whole counts on the squared grid, then forget the old boundary.
        let step = |(long, whole): (u64, u64)| {
            let short = whole - long;
            let open = if long * long < short * whole {
                short
            } else {
                long
            };
            let outside = open * long;
            let total = whole * whole;
            (outside.max(total - outside), total)
        };
        let mut cut = (1, 2);
        for next in [(3, 4), (9, 16), (193, 256), (37_249, 65_536)] {
            cut = step(cut);
            assert_eq!(cut, next);
        }
        // Above golden the long side can survive a step, or switch ends.
        assert_eq!(step((4, 5)), (16, 25));
        assert_eq!(step((16, 25)), (369, 625));
        let (long, whole) = step((5, 8));
        assert_eq!((long, whole), (39, 64));
        assert_eq!((8 * long + whole / 2) / whole, 5);
    }

    #[test]
    fn plastic_steps_undo_every_fitting_result() {
        for a in -2..=2 {
            for b in -2..=2 {
                for c in -2..=2 {
                    let x = Plastic([a, b, c]);
                    assert_eq!(x.checked_mul_rho(), x.checked_mul(Plastic([0, 1, 0])));
                    assert_eq!(x.checked_div_rho(), x.checked_mul(Plastic([-1, 0, 1])));
                }
            }
        }

        for edge in [i128::MIN, i128::MAX] {
            let before = Plastic([0, 0, edge]);
            let after = Plastic([edge, edge, 0]);
            assert_eq!(before.checked_mul_rho(), Some(after));
            assert_eq!(after.checked_div_rho(), Some(before));

            let step = edge.signum();
            assert_eq!(Plastic([step, 0, edge]).checked_mul_rho(), None);
            assert_eq!(Plastic([-step, edge, 0]).checked_div_rho(), None);
        }
    }

    #[test]
    fn plastic_units_and_overflow() {
        let rho = Plastic([0, 1, 0]);
        assert_eq!(rho.norm(), Some(1));
        assert_eq!(
            rho.checked_mul(Plastic([-1, 0, 1])),
            Some(Plastic([1, 0, 0]))
        );
        assert_eq!(Plastic([0, -1, 0]).is_unit(), Some(true));
        assert_eq!(Plastic([2, 0, 0]).is_unit(), Some(false));
        let large = Plastic([i128::MAX, 0, 0]);
        assert_eq!(large.checked_mul(large), None);
        assert_eq!(large.trace(), None);
        assert_eq!(large.is_unit(), None);
        assert_eq!(large.checked_add(Plastic([1, 0, 0])), None);
        assert_eq!(
            Plastic([0, 0, i128::MIN]).checked_sub(rho),
            Some(Plastic([0, -1, i128::MIN]))
        );
        assert_eq!(
            Plastic([0, 0, i128::MIN]).checked_sub(rho.checked_mul(rho).unwrap()),
            None
        );
        assert_eq!(Plastic::from_polynomial(&[i128::MAX, 0, 0, 1]), None);
    }

    #[test]
    fn plastic_value_reads_the_real_root() {
        // Written apart from `Plastic::RHO`: ρ, ρ² and 1/ρ = ρ² − 1.
        for (x, expected) in [
            (Plastic([0, 1, 0]), 1.324_717_957_244_746),
            (Plastic([0, 0, 1]), 1.754_877_666_246_692_7),
            (Plastic([-1, 0, 1]), 0.754_877_666_246_692_7),
        ] {
            assert!((x.value() - expected).abs() < 1e-15, "{x:?}");
        }
    }

    #[test]
    fn plastic_sign_at_the_word_limits() {
        // Scaling by a positive power of two preserves the small norm's
        // sign but can overflow both the first sum and the four-step jump.
        for a in -8..8 {
            for b in -8..8 {
                for c in -8..8 {
                    let small = Plastic([a, b, c]);
                    let large = Plastic(small.0.map(|x| x << 124));
                    assert_eq!(large.signum(), small.norm().unwrap().signum(), "{large:?}");
                }
            }
        }
        // The overflowing sum alone would give the wrong answer.
        assert_eq!(Plastic([i128::MAX, i128::MIN, 1]).signum(), -1);
        assert_eq!(Plastic([i128::MIN, i128::MAX, -1]).signum(), 1);

        // Powers of the positive unit 1/ρ approach zero while their
        // integer coefficients grow. No rounded read sets the sign.
        let mut unit = Plastic([1, 0, 0]);
        for _ in 0..600 {
            unit = unit.checked_mul(Plastic([-1, 0, 1])).unwrap();
            assert_eq!(unit.signum(), 1);
            assert_eq!(Plastic(unit.0.map(|x| -x)).signum(), -1);
        }
    }

    #[test]
    fn golden_units_conjugates_and_the_first_overflowing_power() {
        let phi = Golden([0, 1]);
        assert_eq!(Golden::from_polynomial(&[-1, -1, 1]), Some(Golden([0, 0])));
        assert_eq!(phi.galois(), Some(Golden([1, -1])));
        assert_eq!((phi.trace(), phi.norm()), (Some(1), Some(-1)));
        assert_eq!(Golden([2, 0]).is_unit(), Some(false));
        // φⁿ = F(n−1) + F(n)φ until F(n) leaves i128 at n = 185.
        let (mut power, mut fib) = (Golden([1, 0]), [1_i128, 0]);
        for n in 1..=184 {
            power = phi.checked_mul(power).unwrap();
            fib = [fib[1], fib[0] + fib[1]];
            assert_eq!(power, Golden(fib), "φ^{n}");
        }
        assert_eq!(phi.checked_mul(power), None);
        assert_eq!(power.norm(), None);
        assert_eq!(
            Golden([i128::MIN, 0]).galois(),
            Some(Golden([i128::MIN, 0]))
        );
        assert_eq!(Golden([0, i128::MIN]).galois(), None);
    }

    #[test]
    fn golden_signs_are_exact_where_binary64_cancels() {
        // F(n+1) − F(n)φ = (1 − φ)ⁿ has sign and norm (−1)ⁿ, and size φ⁻ⁿ.
        let phi = Golden([0, 1]);
        assert_eq!(phi.value(), (1.0 + 5f64.sqrt()) / 2.0);
        assert_eq!(phi.galois().unwrap().value(), (1.0 - 5f64.sqrt()) / 2.0);
        let (mut f, mut wrong) = ([0_i128, 1], 0);
        for n in 1..=183 {
            f = [f[1], f[0] + f[1]];
            let x = Golden([f[1], -f[0]]);
            let sign = if n % 2 == 0 { 1 } else { -1 };
            assert_eq!(x.signum(), sign, "n = {n}");
            assert_eq!(Golden([-f[1], f[0]]).signum(), -sign);
            if n <= 90 {
                assert_eq!(x.norm(), Some(sign));
            }
            let rounded = x.value();
            wrong += usize::from(rounded.signum() as i128 != sign);
        }
        assert!(wrong > 0, "binary64 should misread some sign");
        assert_eq!(Golden([0, 0]).signum(), 0);
        for edge in [i128::MIN, i128::MAX] {
            for pair in [[edge, 0], [0, edge], [edge, edge], [edge, -edge.signum()]] {
                assert_eq!(Golden(pair).signum(), edge.signum());
            }
        }
        assert_eq!(Golden([i128::MIN, i128::MAX]).signum(), 1);
        assert_eq!(Golden([i128::MAX, i128::MIN]).signum(), -1);
    }
}
