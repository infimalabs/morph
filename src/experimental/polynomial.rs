//! Bounded integer factor search and searched CRT splitting.
//!
//! The deterministic arithmetic and scalar cadence are in `crate::polynomial`.
//! Search budgets are fixed; refusal never certifies a factor or a split.

use crate::polynomial::{
    self, Scaled, add, charge, div, div_rem, div_rem_counted, gcd_counted, inverse_counted, mul,
    product, product_counted, valid_factor,
};
use std::{vec, vec::Vec};

/// Row-major action of `b` on the power basis modulo monic `a`.
/// Column j represents x^j b. Reduce b first, so cancelling multiples
/// need not be evaluated as separate Horner shifts and additions.
pub(super) fn multiplication_matrix(
    a: &[i128],
    b: &[i128],
) -> Result<Vec<Vec<i128>>, polynomial::Error> {
    let Some((&1, law)) = a.split_last() else {
        return Err(polynomial::Error::InvalidFactor);
    };
    let n = law.len();
    if n == 0 {
        return Ok(Vec::new());
    }
    let b = polynomial::trimmed(b);
    let mut work;
    let first = if b.len() > n {
        work = b.to_vec();
        polynomial::eliminate(&mut work, a, &mut 0)?;
        &work[..n]
    } else {
        b
    };
    let mut matrix = vec![vec![0; n]; n];
    for (row, &c) in matrix.iter_mut().zip(first) {
        row[0] = c;
    }
    for j in 1..n {
        let lead = matrix[n - 1][j - 1];
        let mut shifted = 0;
        for (row, &c) in matrix.iter_mut().zip(law) {
            row[j] = polynomial::sub(shifted, mul(lead, c)?)?;
            shifted = row[j - 1];
        }
    }
    Ok(matrix)
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Error {
    /// The factor is constant or its leading coefficient is not ±1.
    InvalidFactor,
    /// Checked arithmetic ran out of words: an intermediate or result value
    /// did not fit its integer type.
    ArithmeticLimit,
    /// A supplied block coordinate has a zero or negative scale.
    InvalidScale,
    /// The degree exceeds the search's supported bound.
    DegreeLimit,
    /// Too few evaluation points fit the divisor search bound.
    SampleLimit,
    /// The interpolation candidate budget is exhausted.
    CandidateLimit,
}

impl From<polynomial::Error> for Error {
    fn from(error: polynomial::Error) -> Self {
        match error {
            polynomial::Error::InvalidFactor => Self::InvalidFactor,
            polynomial::Error::ArithmeticLimit => Self::ArithmeticLimit,
        }
    }
}

mod search;
pub use search::{
    CANDIDATE_LIMIT, Factorization, MAX_DEGREE, SAMPLE_LIMIT, Work as FactorWork, factors,
};

/// One coprime block of a law `p = power * cofactor`, where
/// `power = factor^multiplicity`.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Block {
    factor: Vec<i128>,
    multiplicity: usize,
    power: Vec<i128>,
    cofactor: Vec<i128>,
    inverse: Scaled,
}

impl Block {
    pub fn factor(&self) -> &[i128] {
        &self.factor
    }

    pub fn multiplicity(&self) -> usize {
        self.multiplicity
    }

    /// The block's own law, `factor^multiplicity`.
    pub fn power(&self) -> &[i128] {
        &self.power
    }

    /// The law divided by [`power`](Self::power).
    pub fn cofactor(&self) -> &[i128] {
        &self.cofactor
    }

    /// The cofactor's inverse modulo [`power`](Self::power).
    pub fn inverse(&self) -> &Scaled {
        &self.inverse
    }

    /// The block coordinate of `v`, `v / cofactor mod power`.
    pub fn coordinates(&self, v: &[i128]) -> Result<Scaled, Error> {
        let numerator = div_rem(&product(&self.inverse.numerator, v)?, &self.power)?.1;
        Ok(Scaled::reduced_counted(
            numerator,
            self.inverse.scale,
            &mut 0,
        )?)
    }
}

/// Work spent constructing a coprime split, including candidate factors that fail.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SplitWork {
    pub search: FactorWork,
    /// Integer coefficient operations after the search: powers, quotient
    /// and inverse construction, including denominator reduction.
    pub setup: u64,
}

/// A unit-leading law split along the coprime factors found by [`factors`].
///
/// By the Chinese remainder theorem, a residue `v` modulo the law is
/// determined by its block coordinates `q_i = v / cofactor_i mod power_i`,
/// and `v ≡ Σ cofactor_i q_i (mod law)`. Multiplication by `x` acts on each
/// block separately, so each block evolves under its own `power` alone.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CoprimeSplit {
    law: Vec<i128>,
    blocks: Vec<Block>,
}

impl CoprimeSplit {
    /// Split a nonconstant unit-leading law; a law with one factor gives one
    /// block, the whole law.
    pub fn new(p: &[i128]) -> Result<Self, Error> {
        Self::with_work(p, &mut SplitWork::default())
    }

    /// Construct a split and add the work spent to `work`, even on refusal.
    pub fn with_work(p: &[i128], work: &mut SplitWork) -> Result<Self, Error> {
        let p = valid_factor(p)?;
        let pieces = factors(p, &mut work.search)?;
        let ops = &mut work.setup;
        let law = if p.last() == Some(&1) {
            p.to_vec()
        } else {
            p.iter()
                .map(|&c| charge(ops, c.checked_neg()))
                .collect::<Result<_, _>>()?
        };
        let whole = pieces.len() == 1;
        let mut blocks = Vec::with_capacity(pieces.len());
        for (factor, multiplicity) in pieces {
            let (power, cofactor, inverse) = if whole {
                (
                    law.clone(),
                    vec![1],
                    Scaled {
                        numerator: vec![1],
                        scale: 1,
                    },
                )
            } else {
                let power = (1..multiplicity)
                    .try_fold(factor.clone(), |p, _| product_counted(&p, &factor, ops))?;
                let (cofactor, remainder) = div_rem_counted(&law, &power, ops)?;
                debug_assert!(remainder.is_empty());
                let inverse =
                    inverse_counted(&cofactor, &power, ops)?.ok_or(Error::InvalidFactor)?;
                (power, cofactor, inverse)
            };
            blocks.push(Block {
                factor,
                multiplicity,
                power,
                cofactor,
                inverse,
            });
        }
        Ok(Self { law, blocks })
    }

    /// The law, made monic.
    pub fn law(&self) -> &[i128] {
        &self.law
    }

    pub fn blocks(&self) -> &[Block] {
        &self.blocks
    }

    /// Every block coordinate of `v`, in block order.
    pub fn coordinates(&self, v: &[i128]) -> Result<Vec<Scaled>, Error> {
        self.blocks.iter().map(|b| b.coordinates(v)).collect()
    }

    /// The residue `Σ cofactor_i q_i mod law` from block coordinates.
    /// Positive scales are required; nonpositive scales return
    /// [`Error::InvalidScale`].
    ///
    /// # Panics
    ///
    /// If `parts` does not hold one coordinate per block.
    pub fn recompose(&self, parts: &[Scaled]) -> Result<Scaled, Error> {
        assert_eq!(parts.len(), self.blocks.len(), "one part per block");
        let mut scale = 1;
        for q in parts {
            if q.scale <= 0 {
                return Err(Error::InvalidScale);
            }
            let common = gcd_counted(scale as u128, q.scale as u128, &mut 0) as i128;
            scale = mul(div(scale, common)?, q.scale)?;
        }
        let mut total = Vec::new();
        for (block, q) in self.blocks.iter().zip(parts) {
            let lifted = [div(scale, q.scale)?];
            let term = product(&product(block.cofactor(), &q.numerator)?, &lifted)?;
            total.resize(total.len().max(term.len()), 0);
            for (t, c) in total.iter_mut().zip(term) {
                *t = add(*t, c)?;
            }
        }
        Ok(Scaled::reduced_counted(
            div_rem(&total, &self.law)?.1,
            scale,
            &mut 0,
        )?)
    }
}

/// Each block's part of the newest of `d` consecutive samples, `d` the
/// degree of a split law.
///
/// For a block with cofactor `h` and inverse `a / s` of `h` modulo its
/// power, `E = h a / s` is the block's projector. The projectors sum to one
/// modulo the law, and a block's power times its projector is zero modulo
/// the law. Evaluate a polynomial against a window `y` of `d` consecutive
/// samples, oldest first, by `f -> Σ f[j] y[j]`. The part of the newest
/// sample is the evaluation of `x^(d-1) E` reduced modulo the law. So the
/// parts of any window sum to its newest sample, and along samples that obey
/// the law each block's parts obey that block's power alone. Every part is
/// an exact numerator over one positive scale, the least common multiple of
/// the inverses' scales.
///
/// ```
/// use morph::experimental::polynomial::{CoprimeSplit, Projectors};
/// // x^2 - 1 = (x - 1)(x + 1): a level of 3 plus an alternation of 2.
/// let split = CoprimeSplit::new(&[-1, 0, 1]).unwrap();
/// let projectors = Projectors::new(&split).unwrap();
/// let level = split.blocks().iter().position(|b| b.power() == [-1, 1]).unwrap();
/// let scale = projectors.scale();
/// for (window, alternation) in [([5, 1], -2), ([1, 5], 2)] {
///     assert_eq!(projectors.part(level, &window), Ok(3 * scale));
///     assert_eq!(projectors.part(1 - level, &window), Ok(alternation * scale));
/// }
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Projectors {
    /// Per block, `scale * E` reduced modulo the law, oldest coefficient first.
    first: Vec<Vec<i128>>,
    /// Per block, `scale * x^(d-1) E` reduced modulo the law.
    newest: Vec<Vec<i128>>,
    scale: i128,
}

impl Projectors {
    pub fn new(split: &CoprimeSplit) -> Result<Self, Error> {
        let mut scale: i128 = 1;
        for block in split.blocks() {
            let s = block.inverse().scale;
            let common = gcd_counted(scale as u128, s as u128, &mut 0) as i128;
            scale = mul(div(scale, common)?, s)?;
        }
        let law = split.law();
        let d = law.len() - 1;
        let (mut first, mut newest) = (Vec::new(), Vec::new());
        for block in split.blocks() {
            let inverse = block.inverse();
            // deg h + deg a < d, so the product is already reduced.
            let mut row = product(block.cofactor(), &inverse.numerator)?;
            debug_assert!(row.len() <= d);
            row.resize(d, 0);
            let lift = div(scale, inverse.scale)?;
            for c in &mut row {
                *c = mul(*c, lift)?;
            }
            let mut last = row.clone();
            for _ in 1..d {
                shift(&mut last, law)?;
            }
            first.push(row);
            newest.push(last);
        }
        Ok(Self {
            first,
            newest,
            scale,
        })
    }

    /// How many blocks the split has.
    pub fn blocks(&self) -> usize {
        self.first.len()
    }

    /// The positive denominator every part shares.
    pub fn scale(&self) -> i128 {
        self.scale
    }

    /// `scale` times block `block`'s projector, reduced modulo the law: its
    /// evaluation against a window is the part of the window's oldest sample.
    pub fn projector(&self, block: usize) -> &[i128] {
        &self.first[block]
    }

    /// Block `block`'s part of the newest sample of `window`, the latest `d`
    /// samples oldest first, in units of `1 / scale`.
    ///
    /// # Panics
    ///
    /// If `window` does not hold `d` samples.
    pub fn part(&self, block: usize, window: &[i64]) -> Result<i128, Error> {
        let row = &self.newest[block];
        assert_eq!(window.len(), row.len(), "one sample per coefficient");
        row.iter()
            .zip(window)
            .try_fold(0, |sum, (&c, &y)| Ok(add(sum, mul(c, y.into())?)?))
    }
}

/// Multiply a reduced row by x modulo a monic law, without allocating.
pub(super) fn shift(row: &mut [i128], law: &[i128]) -> Result<(), Error> {
    let high = row[row.len() - 1];
    for j in (1..row.len()).rev() {
        row[j] = polynomial::sub(row[j - 1], mul(high, law[j])?)?;
    }
    row[0] = polynomial::sub(0, mul(high, law[0])?)?;
    Ok(())
}

/// The least scalar return, found by computing `x^k mod g` for each `k` in
/// turn. Every coefficient operation is added to `ops`, including those
/// spent on remainders that are not scalar. Unlike the unmetered
/// [`crate::polynomial::cadence`], this refuses with `ArithmeticLimit` once
/// those remainders outgrow `i128` before the horizon.
pub fn cadence_with_work(
    g: &[i128],
    limit: usize,
    ops: &mut u64,
) -> Result<Option<(usize, i128)>, Error> {
    let g = valid_factor(g)?;
    let mut power = vec![1];
    for k in 1..=limit {
        power.insert(0, 0);
        power = div_rem_counted(&power, g, ops)?.1;
        match power[..] {
            [] => return Ok(None),
            [c] => return Ok(Some((k, c))),
            _ => {}
        }
    }
    Ok(None)
}

#[cfg(test)]
mod golden;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn arithmetic_has_no_factor_search_degree_cap() {
        let mut p = [0; 14];
        p[13] = 1;
        assert_eq!(div_rem(&p, &[0, 1]), Ok((p[1..].to_vec(), vec![])));
        assert_eq!(
            factors(&p, &mut FactorWork::default()),
            Err(Error::DegreeLimit)
        );
    }

    #[test]
    fn crt_rejects_invalid_scales_and_preserves_reducible_min() {
        let split = CoprimeSplit::new(&[0, 1]).unwrap();
        for scale in [0, -1, i128::MIN] {
            for numerator in [vec![], vec![i128::MIN]] {
                assert_eq!(
                    split.recompose(&[Scaled { numerator, scale }]),
                    Err(Error::InvalidScale)
                );
            }
        }
        assert_eq!(
            split.recompose(&[Scaled {
                numerator: vec![i128::MIN],
                scale: 2
            }]),
            Ok(Scaled {
                numerator: vec![i128::MIN / 2],
                scale: 1
            })
        );
    }

    #[test]
    fn complete_search_reports_cubic_factors_and_multiplicities() {
        let mut work = FactorWork::default();
        let mut search = |p: &[i128]| factors(p, &mut work);
        assert_eq!(
            search(&[-1, -1, 0, -1, 1]),
            Ok(vec![(vec![1, 0, 1], 1), (vec![-1, -1, 1], 1)])
        );
        // -(x + 1)^2 x^2 (x - 2), made monic.
        assert_eq!(
            search(&[0, 0, 2, 3, 0, -1]),
            Ok(vec![(vec![-2, 1], 1), (vec![1, 1], 2), (vec![0, 1], 2)])
        );
        // The cyclotomic and plastic factors of x^5 - x^4 - 1.
        assert_eq!(
            search(&[-1, 0, 0, 0, -1, 1]),
            Ok(vec![(vec![1, -1, 1], 1), (vec![-1, -1, 0, 1], 1)])
        );
        // (x^2 + 1)^2 (x^3 - x - 1): a repeated quadratic, then a cubic.
        let p = product(&product(&[1, 0, 1], &[1, 0, 1]).unwrap(), &[-1, -1, 0, 1]).unwrap();
        assert_eq!(
            search(&p),
            Ok(vec![(vec![-1, -1, 0, 1], 1), (vec![1, 0, 1], 2)])
        );
        let a = [1, -1, 0, 1];
        let b = [-1, -1, 0, 1];
        let p = product(&a, &b).unwrap();
        assert_eq!(search(&p), Ok(vec![(a.to_vec(), 1), (b.to_vec(), 1)]));
        assert_eq!(search(&[-1]), Ok(vec![]));
        assert_eq!(search(&[]), Err(Error::InvalidFactor));
        assert_eq!(search(&[1, 2]), Err(Error::InvalidFactor));
        assert_eq!(search(&[i128::MIN, -1]), Err(Error::ArithmeticLimit));
        assert!(work.candidates > work.divisions);
    }

    #[test]
    fn a_split_recomposes_every_residue_and_steps_blockwise() {
        // (x + 1)^2 (x^2 - x - 1): a repeated alternating mode and the golden pair.
        let law = product(&[1, 2, 1], &[-1, -1, 1]).unwrap();
        let split = CoprimeSplit::new(&law).unwrap();
        assert!(split.blocks().iter().any(|b| b.power() == [-1, -1, 1]));
        assert!(
            split
                .blocks()
                .iter()
                .any(|b| b.power() == [1, 2, 1] && b.multiplicity() == 2)
        );
        for v in [vec![1], vec![0, 1], vec![3, -2, 0, 5], vec![-7, 1, 4]] {
            let parts = split.coordinates(&v).unwrap();
            let back = split.recompose(&parts).unwrap();
            assert_eq!(
                back,
                Scaled {
                    numerator: v.clone(),
                    scale: 1
                }
            );
            // x v splits into x q_i mod power_i, block by block.
            let mut shifted = v.clone();
            shifted.insert(0, 0);
            let stepped = split.coordinates(&shifted).unwrap();
            for ((block, q), next) in split.blocks().iter().zip(&parts).zip(&stepped) {
                let mut moved = q.numerator.clone();
                moved.insert(0, 0);
                let moved = div_rem(&moved, block.power()).unwrap().1;
                assert_eq!(
                    *next,
                    Scaled::reduced_counted(moved, q.scale, &mut 0).unwrap()
                );
            }
        }
        let whole = CoprimeSplit::new(&[-1, -1, 0, 1]).unwrap();
        assert_eq!(whole.blocks().len(), 1);
        assert_eq!(whole.blocks()[0].cofactor(), [1]);
        assert_eq!(CoprimeSplit::new(&[1]), Err(Error::InvalidFactor));
        assert_eq!(CoprimeSplit::new(&[1 << 26, 0, 1]), Err(Error::SampleLimit));
    }

    #[test]
    fn projectors_separate_three_superposed_vibrations_exactly() {
        // (x - 1)(x + 1)(x^2 - x + 1): a level, an alternation, a sixth turn.
        let law = [-1, 1, 0, -1, 1];
        let split = CoprimeSplit::new(&law).unwrap();
        let projectors = Projectors::new(&split).unwrap();
        let scale = projectors.scale();
        let parts = |t: usize| [10, [2, -2][t % 2], [0, 1, 1, 0, -1, -1][t % 6]];
        let samples: Vec<i64> = (0..12).map(|t| parts(t).iter().sum()).collect();
        let powers = [vec![-1, 1], vec![1, 1], vec![1, -1, 1]];
        for (t, window) in samples.windows(4).enumerate() {
            let newest = parts(t + 3);
            for (b, block) in split.blocks().iter().enumerate() {
                let which = powers.iter().position(|p| p == block.power()).unwrap();
                let part = projectors.part(b, window).unwrap();
                assert_eq!(part, i128::from(newest[which]) * scale);
            }
        }
        // Off the law, the parts still sum to the newest sample exactly.
        let window = [3, -7, 11, 2];
        let sum = (0..projectors.blocks()).map(|b| projectors.part(b, &window).unwrap());
        assert_eq!(sum.sum::<i128>(), 2 * scale);
    }
}
