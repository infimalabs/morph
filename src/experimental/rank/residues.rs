use super::infer::gcd;

/// All settings of one modular clock that still fit the readings.
///
/// Start with [`Self::all`]. Each [`Self::observe`] constrains the **same**
/// unknown `x`. Use [`Self::affine`] to ask what a different probe could
/// report before paying for it. Keep the original class to continue fitting
/// `x`: its image can lose distinctions. Neither operation enumerates the
/// settings or needs the prime factors of the modulus.
///
/// ```
/// use morph::experimental::rank::Residues;
///
/// // The clock started at zero. At tick two it reads four.
/// let steps = Residues::all(6).unwrap().observe(2, 4).unwrap();
/// assert!(steps.values().eq([2, 5]));
/// assert_eq!(steps.affine(4, 0).unique(), Some(2)); // no need to read tick four
/// assert_eq!(steps.observe(4, 1), None);            // a conflicting report
/// assert_eq!(steps.observe(3, 3).unwrap().unique(), Some(5));
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Residues {
    // first + step*j, 0 <= first < step, step divides modulus.
    first: i64,
    step: i64,
    modulus: i64,
}

impl Residues {
    /// Every residue modulo `modulus`, or `None` for a nonpositive modulus.
    pub fn all(modulus: i64) -> Option<Self> {
        (modulus > 0).then_some(Self {
            first: 0,
            step: 1,
            modulus,
        })
    }

    /// Number of distinct possibilities, in constant time.
    pub fn count(self) -> i64 {
        self.modulus / self.step
    }

    /// The one possible value, or `None` if the readings still leave a choice.
    pub fn unique(self) -> Option<i64> {
        (self.step == self.modulus).then_some(self.first)
    }

    /// All possible values once each, in ascending order from zero (inclusive)
    /// to the modulus (exclusive).
    pub fn values(self) -> impl Iterator<Item = i64> {
        (0..self.count()).map(move |j| self.first + j * self.step)
    }

    /// All possible readings `a*x + b` modulo the same modulus. Of `d` live
    /// settings, exactly `gcd(a, d)` produce each possible reading.
    #[must_use]
    pub fn affine(self, a: i64, b: i64) -> Self {
        let copies = gcd(i128::from(a).unsigned_abs(), self.count() as u128) as i64;
        let step = self.step * copies;
        let first = i128::from(a) * i128::from(self.first) + i128::from(b);
        Self {
            first: first.rem_euclid(i128::from(step)) as i64,
            step,
            ..self
        }
    }

    /// Keep exactly the settings with `a*x = reading` modulo the original
    /// modulus. `None` means contradiction, not an ambiguous division.
    pub fn observe(self, a: i64, reading: i64) -> Option<Self> {
        let delta = (i128::from(reading) - i128::from(a) * i128::from(self.first))
            .rem_euclid(i128::from(self.modulus)) as i64;
        if delta % self.step != 0 {
            return None;
        }
        // Substitute x = first + step*j. Solve a*j = delta/step mod d.
        // Extended Euclid gives u*a = g (mod d), with |u| <= d. Reduce
        // delta first so both products of signed words fit in i128.
        let d = self.count();
        let (mut g, mut r) = (d, a.rem_euclid(d));
        let (mut u, mut v) = (0_i128, 1_i128);
        while r != 0 {
            (u, v) = (v, u - i128::from(g / r) * v);
            (g, r) = (r, g % r);
        }
        let rhs = delta / self.step;
        if rhs % g != 0 {
            return None;
        }
        let period = d / g;
        let j = (u * i128::from(rhs / g)).rem_euclid(i128::from(period)) as i64;
        Some(Self {
            first: self.first + self.step * j,
            step: self.step * period,
            ..self
        })
    }
}

#[cfg(test)]
mod tests {
    use super::Residues;

    #[test]
    fn two_readings_in_either_order_match_direct_clock_runs() {
        for m in 1..=12 {
            let all = Residues::all(m).unwrap();
            for a in 0..m {
                for b in 0..m {
                    let first = all.observe(a, b);
                    for c in 0..m {
                        let mut replies = 0_u32;
                        for y in 0..m {
                            let fit = first.and_then(|s| s.observe(c, y));
                            assert_eq!(fit, all.observe(c, y).and_then(|s| s.observe(a, b)));
                            let direct = (0..m).filter(|x| a * x % m == b && c * x % m == y);
                            assert!(fit.into_iter().flat_map(Residues::values).eq(direct));
                            if fit.is_some() {
                                replies |= 1 << (y - b).rem_euclid(m);
                            }
                        }
                        if let Some(s) = first {
                            let image = s.affine(c, -b);
                            assert_eq!(image.count(), i64::from(replies.count_ones()));
                            assert!(
                                image
                                    .values()
                                    .eq((0..m).filter(|y| replies & (1 << y) != 0))
                            );
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn signed_words_reduce_before_multiplying_by_the_inverse() {
        let (lo, hi) = (i64::MIN, i64::MAX);
        assert_eq!(Residues::all(0), None);
        assert_eq!(Residues::all(lo), None);
        let all = Residues::all(hi).unwrap();
        let one = all.observe(lo, 1).unwrap(); // lo ≡ −1
        assert_eq!(one.unique(), Some(hi - 1));
        assert_eq!(one.affine(lo, lo).unique(), Some(0));
        assert_eq!(one.observe(lo, 1), Some(one));
        assert_eq!(one.observe(0, lo), None);
        let even = Residues::all(hi - 1).unwrap();
        let two = even.observe(2, -2).unwrap();
        assert!(two.values().eq([(hi - 1) / 2 - 1, hi - 2]));
        assert_eq!(two.observe(hi, -1).unwrap().unique(), Some(hi - 2));
    }
}
