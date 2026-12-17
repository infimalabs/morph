//! A bounded Kronecker search for monic integer laws. Completing the search
//! certifies irreducibility; an exhausted bound never licenses a split.

use super::Error;
use crate::polynomial::{eliminate, trimmed};
use std::{vec, vec::Vec};

/// Largest supported degree.
pub const MAX_DEGREE: usize = 12;
const WIDTH: usize = MAX_DEGREE / 2 + 1;
/// Largest absolute sample value admitted for divisor enumeration.
pub const SAMPLE_LIMIT: u128 = 1 << 24;
/// Maximum interpolants, including those rejected before exact division.
pub const CANDIDATE_LIMIT: u64 = 100_000;

/// Search work, including attempts that end in a refusal.
///
/// `operations` counts coefficient arithmetic and divisor remainders and
/// quotients, not loop indices, comparisons, or allocations.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Work {
    pub samples: u64,
    pub divisor_tests: u64,
    pub candidates: u64,
    pub divisions: u64,
    pub operations: u64,
}

type Result<T, E = Error> = std::result::Result<T, E>;
type Polynomial = Vec<i128>;
type FactorPair = (Polynomial, Polynomial);
/// An irreducible monic factor and its multiplicity, for each distinct factor.
pub type Factorization = Vec<(Polynomial, usize)>;

impl Work {
    fn arithmetic(&mut self, value: Option<i128>) -> Result<i128> {
        self.operations += 1;
        value.ok_or(Error::ArithmeticLimit)
    }

    fn mul(&mut self, a: i128, b: i128) -> Result<i128> {
        self.arithmetic(a.checked_mul(b))
    }

    fn add(&mut self, a: i128, b: i128) -> Result<i128> {
        self.arithmetic(a.checked_add(b))
    }

    fn sub(&mut self, a: i128, b: i128) -> Result<i128> {
        self.arithmetic(a.checked_sub(b))
    }

    fn div(&mut self, a: i128, b: i128) -> Result<i128> {
        self.arithmetic(a.checked_div(b))
    }

    fn rem(&mut self, a: i128, b: i128) -> i128 {
        self.operations += 1;
        // The callers have a positive modulus, never -1 or 0.
        a % b
    }

    fn evaluate(&mut self, p: &[i128], x: i128) -> Result<i128> {
        self.samples += 1;
        p.iter().rev().try_fold(0, |v, &c| {
            let term = self.mul(v, x)?;
            self.add(term, c)
        })
    }

    fn divisors(&mut self, n: i128, first: bool) -> Vec<i128> {
        let n = n.abs(); // only nonzero samples within SAMPLE_LIMIT reach here
        let mut out = Vec::new();
        let mut d = 1;
        while d * d <= n {
            self.divisor_tests += 1;
            if self.rem(n, d) == 0 {
                let other = n / d;
                self.operations += 1;
                for v in [d, other].into_iter().take(if d == other { 1 } else { 2 }) {
                    out.push(v);
                    if !first {
                        out.push(-v);
                    }
                }
            }
            d += 1;
        }
        out
    }

    fn divide(&mut self, p: &[i128], f: &[i128]) -> Result<Option<Polynomial>> {
        self.divisions += 1;
        let mut rest = [0; MAX_DEGREE + 1];
        rest[..p.len()].copy_from_slice(p);
        let d = f.len() - 1;
        let rest = &mut rest[..p.len()];
        eliminate(rest, f, &mut self.operations)?;
        Ok(rest[..d]
            .iter()
            .all(|&v| v == 0)
            .then(|| rest[d..].to_vec()))
    }
}

/// Coefficients of the Lagrange basis, all multiplied by a shared positive
/// denominator. Each coefficient of a trial interpolant is a dot product.
fn weights(xs: &[i128], w: &mut Work) -> Result<([[i128; WIDTH]; WIDTH], i128)> {
    let count = xs.len();
    let mut rows = [[0; WIDTH]; WIDTH];
    let mut den = [0; WIDTH];
    let mut scale = 1;
    for (i, &x) in xs.iter().enumerate() {
        let mut p = [0; WIDTH];
        p[0] = 1;
        let mut d = 1;
        for (degree, (_, &y)) in xs.iter().enumerate().filter(|&(j, _)| i != j).enumerate() {
            let difference = w.sub(x, y)?;
            d = w.mul(d, difference)?;
            for k in (0..=degree).rev() {
                let term = w.mul(p[k], y)?;
                p[k + 1] = w.add(p[k + 1], p[k])?;
                p[k] = w.sub(0, term)?;
            }
        }
        let positive = d.checked_abs().ok_or(Error::ArithmeticLimit)?;
        let (mut a, mut b) = (scale, positive);
        while b != 0 {
            (a, b) = (b, w.rem(a, b));
        }
        let reduced = w.div(scale, a)?;
        scale = w.mul(reduced, positive)?;
        den[i] = d;
        for (r, c) in rows.iter_mut().zip(p).take(count) {
            r[i] = c;
        }
    }
    for (i, &d) in den[..count].iter().enumerate() {
        let factor = w.div(scale, d)?;
        for r in &mut rows[..count] {
            r[i] = w.mul(r[i], factor)?;
        }
    }
    Ok((rows, scale))
}

struct Trials<'a> {
    p: &'a [i128],
    values: [i128; WIDTH],
    divisors: Vec<Vec<i128>>,
    rows: [[i128; WIDTH]; WIDTH],
    scale: i128,
}

impl Trials<'_> {
    fn coefficient(&self, degree: usize, w: &mut Work) -> Result<i128> {
        self.rows[degree]
            .iter()
            .zip(self.values)
            .take(self.divisors.len())
            .try_fold(0, |s, (&a, b)| {
                let term = w.mul(a, b)?;
                w.add(s, term)
            })
    }

    fn search(&mut self, depth: usize, w: &mut Work) -> Result<Option<FactorPair>> {
        let n = self.divisors.len();
        if depth < n {
            for k in 0..self.divisors[depth].len() {
                self.values[depth] = self.divisors[depth][k];
                if let Some(pair) = self.search(depth + 1, w)? {
                    return Ok(Some(pair));
                }
            }
            return Ok(None);
        }
        if w.candidates >= CANDIDATE_LIMIT {
            return Err(Error::CandidateLimit);
        }
        w.candidates += 1;
        let lead = self.coefficient(n - 1, w)?;
        if lead != self.scale && lead != -self.scale {
            return Ok(None);
        }
        let mut factor = [1; WIDTH];
        for (k, f) in factor[..n - 1].iter_mut().enumerate() {
            let coefficient = self.coefficient(k, w)?;
            if w.rem(coefficient, self.scale) != 0 {
                return Ok(None);
            }
            *f = w.div(coefficient, lead)?;
        }
        let f = &factor[..n];
        Ok(w.divide(self.p, f)?.map(|q| (f.to_vec(), q)))
    }
}

fn split(p: &[i128], w: &mut Work) -> Result<Option<FactorPair>> {
    let max_degree = (p.len() - 1) / 2;
    if max_degree == 0 {
        return Ok(None);
    }
    let mut samples = Vec::new();
    // Extra points let the interpolant start with small, cheap divisor sets.
    for x in -((MAX_DEGREE / 2) as i128)..=MAX_DEGREE as i128 / 2 {
        let y = w.evaluate(p, x)?;
        if y == 0 {
            let f = vec![-x, 1];
            return Ok(w.divide(p, &f)?.map(|q| (f, q)));
        }
        if y.unsigned_abs() <= SAMPLE_LIMIT {
            samples.push((x, y));
        }
    }
    samples.sort_unstable_by_key(|&(x, y)| (y.unsigned_abs(), x));
    for degree in 1..=max_degree {
        let points = samples.get(..=degree).ok_or(Error::SampleLimit)?;
        let xs: Vec<_> = points.iter().map(|&(x, _)| x).collect();
        let (rows, scale) = weights(&xs, w)?;
        let divisors = points
            .iter()
            .enumerate()
            .map(|(i, &(_, y))| w.divisors(y, i == 0))
            .collect();
        let mut trials = Trials {
            p,
            values: [0; WIDTH],
            divisors,
            rows,
            scale,
        };
        if let Some(pair) = trials.search(0, w)? {
            return Ok(Some(pair));
        }
    }
    Ok(None)
}

/// Find every monic irreducible factor of a unit-leading polynomial.
///
/// Inputs use ascending powers; trailing zeros are ignored and ±1 have no
/// factors. For each possible degree up to half the residual degree, sample
/// at distinct integers in −6 through 6 and enumerate signed divisors of
/// their evaluations. Interpolate each possible factor, then require exact
/// division. One sign can be fixed because a factor can be made monic.
/// Completion certifies irreducibility; a degree, sample, candidate or
/// arithmetic refusal never returns a partial factorization. Work is
/// accumulated in `w`, including on failure; share the same ledger to share
/// the candidate budget, or start each independent search at zero.
pub fn factors(p: &[i128], w: &mut Work) -> Result<Factorization> {
    let p = trimmed(p);
    let lead = match p.last() {
        Some(&lead @ (-1 | 1)) => lead,
        _ => return Err(Error::InvalidFactor),
    };
    if p.len() > MAX_DEGREE + 1 {
        return Err(Error::DegreeLimit);
    }
    let p = if lead == 1 {
        p.to_vec()
    } else {
        p.iter().map(|&c| w.sub(0, c)).collect::<Result<_>>()?
    };
    let mut pending = vec![p];
    let mut factors: Factorization = Vec::new();
    while let Some(p) = pending.pop() {
        if p.len() == 1 {
            continue;
        }
        if let Some((f, q)) = split(&p, w)? {
            pending.extend([q, f]);
        } else if let Some((_, m)) = factors.iter_mut().find(|(f, _)| *f == p) {
            *m += 1;
        } else {
            factors.push((p, 1));
        }
    }
    factors.sort_by(|(a, m), (b, n)| {
        (a.len() * m)
            .cmp(&(b.len() * n))
            .then_with(|| match (a.len(), *m, b.len(), *n) {
                (2, 1, 2, 1) => a.cmp(b),
                _ => b[0]
                    .cmp(&a[0])
                    .then_with(|| a.iter().rev().cmp(b.iter().rev())),
            })
    });
    Ok(factors)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn zero_roots_keep_their_multiplicity_and_exhaustion_refuses() {
        let mut work = Work::default();
        assert_eq!(factors(&[0, 0, 1], &mut work), Ok(vec![(vec![0, 1], 2)]));
        assert_eq!(
            factors(&[1 << 26, 0, 1], &mut work),
            Err(Error::SampleLimit)
        );
        assert_eq!(
            factors(&[i128::MAX, 0, 1], &mut work),
            Err(Error::ArithmeticLimit)
        );
        assert_eq!(
            factors(&[1; MAX_DEGREE + 2], &mut work),
            Err(Error::DegreeLimit)
        );
        let mut spent = Work {
            candidates: CANDIDATE_LIMIT - 1,
            ..Default::default()
        };
        assert_eq!(factors(&[1, 0, 1], &mut spent), Err(Error::CandidateLimit));
        assert_eq!(spent.candidates, CANDIDATE_LIMIT);
        assert!(spent.operations > 0);
    }
}
