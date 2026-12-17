//! Checked arithmetic on ascending integer polynomial coefficients.
//!
//! Operations return owned coefficients and require the `std` feature.
//! Divisors are nonconstant and unit-leading (leading coefficient ±1), so
//! quotients and remainders are integral. No operation performs factor search.

use std::{borrow::Cow, vec, vec::Vec};

mod alias;
mod cadence;
mod modular;
pub(crate) mod sturm;
pub use alias::alias;

/// Why an operation refused.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Error {
    /// The supplied law is constant, not unit-leading, or not invertible over integers when required.
    InvalidFactor,
    /// Checked arithmetic ran out of words: an intermediate or result value
    /// did not fit its integer type, or the word-sized proof primes behind
    /// [`alias`](alias()) or [`cadence`](cadence()) ran out. No partial answer is returned.
    ArithmeticLimit,
}

impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Self::InvalidFactor => {
                "law is constant, not unit-leading, or not invertible over the integers"
            }
            Self::ArithmeticLimit => "checked arithmetic ran out of words",
        })
    }
}

impl std::error::Error for Error {}

/// How many times a factor divides a polynomial.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum FactorOrder {
    /// The input is identically zero, so no finite order distinguishes it.
    Zero,
    /// The input is `factor^order * cofactor`.
    Finite {
        /// Copies of the factor that divide the input.
        order: usize,
        /// What remains; the factor does not divide it.
        cofactor: Vec<i128>,
    },
}

pub(crate) fn trimmed(p: &[i128]) -> &[i128] {
    &p[..p.iter().rposition(|&x| x != 0).map_or(0, |i| i + 1)]
}

pub(crate) fn trim(p: &mut Vec<i128>) {
    p.truncate(trimmed(p).len());
}

pub(crate) fn valid_factor(factor: &[i128]) -> Result<&[i128], Error> {
    let factor = trimmed(factor);
    if factor.len() < 2 || !matches!(factor.last(), Some(-1 | 1)) {
        return Err(Error::InvalidFactor);
    }
    Ok(factor)
}

pub(crate) fn add(a: i128, b: i128) -> Result<i128, Error> {
    a.checked_add(b).ok_or(Error::ArithmeticLimit)
}

pub(crate) fn sub(a: i128, b: i128) -> Result<i128, Error> {
    a.checked_sub(b).ok_or(Error::ArithmeticLimit)
}

pub(crate) fn charge(work: &mut u64, value: Option<i128>) -> Result<i128, Error> {
    *work += 1;
    value.ok_or(Error::ArithmeticLimit)
}

pub(crate) fn mul(a: i128, b: i128) -> Result<i128, Error> {
    a.checked_mul(b).ok_or(Error::ArithmeticLimit)
}

pub(crate) fn div(a: i128, b: i128) -> Result<i128, Error> {
    a.checked_div(b).ok_or(Error::ArithmeticLimit)
}

pub(crate) fn gcd_counted(mut a: u128, mut b: u128, work: &mut u64) -> u128 {
    while b != 0 {
        *work += 1;
        (a, b) = (b, a % b);
    }
    a
}

pub(crate) fn product(a: &[i128], b: &[i128]) -> Result<Vec<i128>, Error> {
    product_counted(a, b, &mut 0)
}

pub(crate) fn product_counted(a: &[i128], b: &[i128], work: &mut u64) -> Result<Vec<i128>, Error> {
    let (a, b) = (trimmed(a), trimmed(b));
    if a.is_empty() || b.is_empty() {
        return Ok(Vec::new());
    }
    let mut out = vec![0_i128; a.len() + b.len() - 1];
    for (i, &x) in a.iter().enumerate() {
        for (j, &y) in b.iter().enumerate() {
            let term = charge(work, x.checked_mul(y))?;
            out[i + j] = charge(work, out[i + j].checked_add(term))?;
        }
    }
    trim(&mut out);
    Ok(out)
}

// Reduce `work` by a unit-leading factor in place: afterwards the low
// `degree` slots hold the remainder and the high slots the quotient.
pub(crate) fn eliminate(work: &mut [i128], factor: &[i128], ops: &mut u64) -> Result<(), Error> {
    let degree = factor.len() - 1;
    for j in (degree..work.len()).rev() {
        let q = if factor[degree] == 1 {
            work[j]
        } else {
            charge(ops, work[j].checked_neg())?
        };
        for (slot, &c) in work[j - degree..j].iter_mut().zip(factor) {
            let term = charge(ops, q.checked_mul(c))?;
            *slot = charge(ops, slot.checked_sub(term))?;
        }
        work[j] = q;
    }
    Ok(())
}

// Leave the quotient in `work` when the division is exact.
pub(crate) fn divide(p: &[i128], factor: &[i128], work: &mut Vec<i128>) -> Result<bool, Error> {
    if p.len() < factor.len() {
        return Ok(false);
    }
    work.clear();
    work.extend_from_slice(p);
    let degree = factor.len() - 1;
    eliminate(work, factor, &mut 0)?;
    if work[..degree].iter().any(|&x| x != 0) {
        return Ok(false);
    }
    work.drain(..degree);
    Ok(true)
}

/// Divide by a nonconstant unit-leading factor. `Ok(None)` means a nonzero
/// remainder. Trailing zeros are ignored, and the zero quotient is empty.
pub fn exact_quotient(p: &[i128], factor: &[i128]) -> Result<Option<Vec<i128>>, Error> {
    let factor = valid_factor(factor)?;
    let p = trimmed(p);
    let mut work = Vec::new();
    if p.is_empty() || divide(p, factor, &mut work)? {
        Ok(Some(work))
    } else {
        Ok(None)
    }
}

/// Quotient and remainder by a nonconstant unit-leading divisor. Trailing
/// zeros are ignored on input and removed from both results.
pub fn div_rem(p: &[i128], divisor: &[i128]) -> Result<(Vec<i128>, Vec<i128>), Error> {
    let divisor = valid_factor(divisor)?;
    div_rem_counted(p, divisor, &mut 0)
}

pub(crate) fn div_rem_counted(
    p: &[i128],
    divisor: &[i128],
    ops: &mut u64,
) -> Result<(Vec<i128>, Vec<i128>), Error> {
    let mut work = trimmed(p).to_vec();
    let degree = divisor.len() - 1;
    if work.len() <= degree {
        return Ok((Vec::new(), work));
    }
    eliminate(&mut work, divisor, ops)?;
    let mut quotient = work.split_off(degree);
    trim(&mut quotient);
    trim(&mut work);
    Ok((quotient, work))
}

/// Extract every copy of a nonconstant unit-leading factor. Trailing zeros
/// are ignored. This checks divisibility, not irreducibility: interpreting
/// the order at a particular root requires its minimal polynomial.
pub fn factor_order(p: &[i128], factor: &[i128]) -> Result<FactorOrder, Error> {
    let factor = valid_factor(factor)?;
    let p = trimmed(p);
    if p.is_empty() {
        return Ok(FactorOrder::Zero);
    }
    let mut cofactor = p.to_vec();
    let order = extract(&mut cofactor, factor, &mut Vec::new())?;
    Ok(FactorOrder::Finite { order, cofactor })
}

// Divide out every copy of `factor`, returning how many there were.
fn extract(rest: &mut Vec<i128>, factor: &[i128], work: &mut Vec<i128>) -> Result<usize, Error> {
    let mut order = 0;
    while divide(rest, factor, work)? {
        std::mem::swap(rest, work);
        order += 1;
    }
    Ok(order)
}

/// A rational polynomial `numerator / scale`. Returned values have a positive
/// scale and are reduced; zero is the empty numerator over scale 1.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Scaled {
    /// Ascending integer coefficients.
    pub numerator: Vec<i128>,
    /// The common denominator.
    pub scale: i128,
}

impl Scaled {
    pub(crate) fn reduced_counted(
        mut numerator: Vec<i128>,
        scale: i128,
        work: &mut u64,
    ) -> Result<Self, Error> {
        trim(&mut numerator);
        if numerator.is_empty() {
            return Ok(Self {
                numerator,
                scale: 1,
            });
        }
        let common = numerator.iter().fold(scale.unsigned_abs(), |g, &c| {
            gcd_counted(g, c.unsigned_abs(), work)
        });
        // The reduction divisor takes the scale's sign. In the negative case
        // its magnitude can be 2^127, so form its signed bit pattern directly.
        let divisor = if scale < 0 {
            common.wrapping_neg() as i128
        } else {
            common as i128
        };
        let scale = charge(work, scale.checked_div(divisor))?;
        if divisor != 1 {
            for c in &mut numerator {
                *c = charge(work, c.checked_div(divisor))?;
            }
        }
        Ok(Self { numerator, scale })
    }
}

/// The inverse of `h` modulo a nonconstant unit-leading `g`: a numerator of
/// degree below `g` with `numerator * h ≡ scale (mod g)`. `Ok(None)` means
/// `h` and `g` share a factor. The scale divides the resultant of `g`
/// and `h`; elimination keeps every row of the linear system primitive, so
/// the resultant itself is never formed. [`Error::ArithmeticLimit`] means a
/// value did not fit in `i128` while forming modular remainders, while
/// combining two primitive rows, or in the reduced inverse itself. A
/// combination can overflow even when the reduced inverse fits.
pub fn inverse_mod(h: &[i128], g: &[i128]) -> Result<Option<Scaled>, Error> {
    inverse_counted(h, valid_factor(g)?, &mut 0)
}

pub(crate) fn inverse_counted(
    h: &[i128],
    g: &[i128],
    ops: &mut u64,
) -> Result<Option<Scaled>, Error> {
    let n = g.len() - 1;
    let width = n + 1;
    // Augmented matrix [M | e_0]; column j of M is x^j h mod g.
    let mut m = vec![0; n * width];
    let mut column = div_rem_counted(h, g, ops)?.1;
    for j in 0..n {
        for (i, &c) in column.iter().enumerate() {
            m[i * width + j] = c;
        }
        if j + 1 < n {
            column.insert(0, 0);
            column = div_rem_counted(&column, g, ops)?.1;
        }
    }
    m[n] = 1;
    // Gauss–Jordan elimination. A row is an equation: it is combined with the
    // pivot row by their least multipliers and then divided by its content,
    // which makes it the fraction-free combination divided by an integer.
    for k in 0..n {
        let Some(pivot) = (k..n).find(|&i| m[i * width + k] != 0) else {
            return Ok(None);
        };
        if pivot != k {
            for j in 0..width {
                m.swap(k * width + j, pivot * width + j);
            }
        }
        let lead = m[k * width..][..width].to_vec();
        for (i, row) in m.chunks_exact_mut(width).enumerate() {
            if i == k || row[k] == 0 {
                continue;
            }
            let common = gcd_counted(lead[k].unsigned_abs(), row[k].unsigned_abs(), ops);
            let common = i128::try_from(common).map_err(|_| Error::ArithmeticLimit)?;
            let (p, f) = (lead[k] / common, row[k] / common);
            for j in (0..width).filter(|&j| j != k) {
                let a = charge(ops, row[j].checked_mul(p))?;
                let b = charge(ops, f.checked_mul(lead[j]))?;
                row[j] = charge(ops, a.checked_sub(b))?;
            }
            row[k] = 0;
            primitive(row, ops)?;
        }
    }
    // Row k now reads a x_k = b, so the least common multiple of the a is a
    // common scale.
    let mut scale = 1_i128;
    for k in 0..n {
        let a = charge(ops, m[k * width + k].checked_abs())?;
        let common = gcd_counted(scale.unsigned_abs(), a.unsigned_abs(), ops) as i128;
        scale = charge(ops, scale.checked_mul(a / common))?;
    }
    let x = (0..n)
        .map(|k| charge(ops, m[k * width + n].checked_mul(scale / m[k * width + k])))
        .collect::<Result<_, _>>()?;
    Scaled::reduced_counted(x, scale, ops).map(Some)
}

// Divide a row by the greatest common divisor of its entries.
fn primitive(row: &mut [i128], ops: &mut u64) -> Result<(), Error> {
    let content = row
        .iter()
        .fold(0, |g, &c| gcd_counted(g, c.unsigned_abs(), ops));
    if content > 1 {
        let content = i128::try_from(content).map_err(|_| Error::ArithmeticLimit)?;
        for c in row {
            *c /= content;
        }
    }
    Ok(())
}

/// The least `k` in `1..=limit` with `x^k ≡ c (mod g)` for a nonzero integer
/// `c`, as `(k, c)`: under the law `g` every state repeats at scale `c`
/// every `k` steps. A law with root zero has no cadence.
/// A scalar return needs simple roots and all their pairwise ratios to have
/// finite orders dividing `k`. Growth of `x^k mod g` does not decide
/// whether a return exists: modulo `x - 2` the powers grow, but the least
/// return is `(1, 2)`. `Ok(None)` means no nonzero scalar return occurs
/// within the given horizon.
///
/// Screening considers orders `1 < m <= limit` with `φ(m) <= max(d, ⌊d²/4⌋)`
/// for degree `d`, a count bounded in terms of `d`. One zero modular
/// overlap rules out an order. Otherwise the least observed overlap is
/// certified once the product of sampled primes is shown to exceed a
/// Hadamard bound on the norm of a nonzero Sylvester minor.
///
/// Returns [`Error::InvalidFactor`] for a constant or non-unit-leading law,
/// and [`Error::ArithmeticLimit`] only when the scale `c` leaves `i128` or
/// the word-sized proof primes run out, never because `x^k mod g` grows.
/// The experimental `cadence_with_work` instead meters a sequential scan of
/// those remainders and can refuse earlier.
pub fn cadence(g: &[i128], limit: usize) -> Result<Option<(usize, i128)>, Error> {
    cadence::least(valid_factor(g)?, limit)
}

pub(crate) fn monic(g: &[i128]) -> Result<Cow<'_, [i128]>, Error> {
    let g = valid_factor(g)?;
    if g.last() == Some(&1) {
        Ok(Cow::Borrowed(g))
    } else {
        Ok(Cow::Owned(
            g.iter().map(|&c| sub(0, c)).collect::<Result<_, _>>()?,
        ))
    }
}

/// The monic characteristic law of a direct sum (all multiplicities kept).
pub fn sum(f: &[i128], g: &[i128]) -> Result<Vec<i128>, Error> {
    product(&monic(f)?, &monic(g)?)
}

/// The monic characteristic law of the inverse companion tick.
///
/// The constant coefficient must also be ±1; otherwise the inverse is not
/// an integer lattice automorphism and this returns [`Error::InvalidFactor`].
pub fn reciprocal(g: &[i128]) -> Result<Vec<i128>, Error> {
    let g = valid_factor(g)?;
    let sign = match g[0] {
        sign @ (-1 | 1) => sign,
        _ => return Err(Error::InvalidFactor),
    };
    g.iter().rev().map(|&c| mul(sign, c)).collect()
}

/// The monic characteristic law of `gain * C` for companion tick `C`.
/// A zero gain sends every root to zero, keeping the original degree.
pub fn scale(g: &[i128], gain: i128) -> Result<Vec<i128>, Error> {
    if gain == 0 {
        let degree = valid_factor(g)?.len() - 1;
        let mut out = vec![0; degree + 1];
        out[degree] = 1;
        return Ok(out);
    }
    let mut out = monic(g)?.into_owned();
    let first = out.iter().position(|&c| c != 0).unwrap();
    let mut power = 1;
    let degree = out.len() - 1;
    for c in out[first..degree].iter_mut().rev() {
        power = mul(power, gain)?;
        *c = mul(*c, power)?;
    }
    Ok(out)
}

// Newton sums give s[k] = tr(C^k), with s[0] the degree. They count
// algebraic multiplicities without constructing any eigenvalue or matrix.
pub(crate) fn power_sums(g: &[i128], count: usize) -> Result<Vec<i128>, Error> {
    let degree = g.len() - 1;
    let mut sums = Vec::new();
    sums.push(degree as i128);
    for k in 1..=count {
        let mut next = if k <= degree {
            sub(0, mul(k as i128, g[degree - k])?)?
        } else {
            0
        };
        for j in 1..=degree.min(k - 1) {
            next = sub(next, mul(g[degree - j], sums[k - j])?)?;
        }
        sums.push(next);
    }
    Ok(sums)
}

// Invert the same identities; the division is exact for traces of an
// integer operator. `trace[0]` is omitted and the output starts at x^0.
fn from_traces(traces: &[i128]) -> Result<Vec<i128>, Error> {
    let n = traces.len();
    let mut out = vec![0; n + 1];
    out[n] = 1;
    for k in 1..=n {
        let mut total = 0;
        for j in 1..=k {
            total = add(total, mul(traces[j - 1], out[n - (k - j)])?)?;
        }
        out[n - k] = sub(0, div(total, k as i128)?)?;
    }
    Ok(out)
}

/// The monic characteristic law of the tensor-product tick, keeping the
/// multiplicity of every root product. Evaluates the root-product resultant
/// by Newton sums: `tr((A ⊗ B)^k) = tr(A^k) * tr(B^k)`.
pub fn tensor(f: &[i128], g: &[i128]) -> Result<Vec<i128>, Error> {
    let (f, g) = (monic(f)?, monic(g)?);
    let n = (f.len() - 1)
        .checked_mul(g.len() - 1)
        .ok_or(Error::ArithmeticLimit)?;
    let mut traces = power_sums(&f, n)?;
    for (left, right) in traces.iter_mut().zip(power_sums(&g, n)?).skip(1) {
        *left = mul(*left, right)?;
    }
    from_traces(&traces[1..])
}

pub(crate) fn multiply_mod(a: &[i128], b: &[i128], g: &[i128]) -> Result<Vec<i128>, Error> {
    let mut work = product(a, b)?;
    eliminate(&mut work, g, &mut 0)?;
    work.truncate(g.len() - 1);
    trim(&mut work);
    Ok(work)
}

/// The monic characteristic law of `C^k`, including any root collisions.
///
/// Evaluates `Res_y(g(y), x - y^k)` from traces in the companion quotient.
/// Binary powering keeps the number of reductions logarithmic in `k`.
/// `k = 0` gives the identity tick. The characteristic law alone does not
/// say whether its repeated factors represent a loss of modes.
pub fn stride(g: &[i128], mut k: usize) -> Result<Vec<i128>, Error> {
    if k == 0 {
        let degree = valid_factor(g)?.len() - 1;
        return from_traces(&vec![degree as i128; degree]);
    }
    let g = monic(g)?;
    if k == 1 {
        return Ok(g.into_owned());
    }
    let degree = g.len() - 1;
    let mut step = vec![1];
    let mut bit = div_rem(&[0, 1], &g)?.1;
    loop {
        if k & 1 != 0 {
            step = multiply_mod(&step, &bit, &g)?;
        }
        k >>= 1;
        if k == 0 {
            break;
        }
        bit = multiply_mod(&bit, &bit, &g)?;
    }
    let basis_traces = power_sums(&g, degree - 1)?;
    let mut traces = Vec::with_capacity(degree);
    let mut power = step.clone();
    for j in 0..degree {
        traces.push(
            power
                .iter()
                .zip(&basis_traces)
                .try_fold(0, |total, (&c, &t)| add(total, mul(c, t)?))?,
        );
        if j + 1 < degree {
            power = multiply_mod(&power, &step, &g)?;
        }
    }
    from_traces(&traces)
}

#[cfg(test)]
mod alias_tests;
#[cfg(test)]
mod cadence_tests;
#[cfg(all(test, feature = "experimental"))]
mod composite_tests;
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn signed_factor_order_keeps_the_exact_cofactor() {
        // (1-z)^3(2+z), with trailing zero padding on both inputs.
        let p = [2, -5, 3, 1, -1, 0];
        assert_eq!(
            factor_order(&p, &[1, -1, 0]),
            Ok(FactorOrder::Finite {
                order: 3,
                cofactor: vec![2, 1]
            })
        );
        assert_eq!(exact_quotient(&p, &[-1, 1]), Ok(Some(vec![-2, 3, 0, -1])));
        assert_eq!(
            factor_order(&p, &[1, 1]),
            Ok(FactorOrder::Finite {
                order: 0,
                cofactor: p[..5].to_vec()
            })
        );
        assert_eq!(exact_quotient(&p, &[1, 1]), Ok(None));
    }

    #[test]
    fn zero_invalid_and_intermediate_overflow_are_distinct() {
        assert_eq!(factor_order(&[], &[1, 1]), Ok(FactorOrder::Zero));
        assert_eq!(factor_order(&[0, 0], &[1, 1]), Ok(FactorOrder::Zero));
        assert_eq!(exact_quotient(&[], &[1, 1]), Ok(Some(vec![])));
        for bad in [&[][..], &[0, 0], &[1, 0], &[1, 2, 0]] {
            assert_eq!(factor_order(&[], bad), Err(Error::InvalidFactor));
            assert_eq!(exact_quotient(&[1], bad), Err(Error::InvalidFactor));
            assert_eq!(div_rem(&[1], bad), Err(Error::InvalidFactor));
            assert_eq!(inverse_mod(&[1], bad), Err(Error::InvalidFactor));
            assert_eq!(cadence(bad, 4), Err(Error::InvalidFactor));
        }
        assert_eq!(
            factor_order(&[0, i128::MIN], &[0, -1]),
            Err(Error::ArithmeticLimit)
        );
        assert_eq!(
            exact_quotient(&[i128::MIN, 1], &[1, 1]),
            Err(Error::ArithmeticLimit)
        );
        assert_eq!(
            div_rem(&[0, 0, i128::MAX], &[2, 0, 1]),
            Err(Error::ArithmeticLimit)
        );
    }

    #[test]
    fn division_with_remainder_recombines() {
        // x^5 - x^4 - 1 = (x^2 - x + 1)(x^3 - x - 1), and a remainder of 2.
        let p = [-1, 0, 0, 0, -1, 1];
        assert_eq!(div_rem(&p, &[1, -1, 1]), Ok((vec![-1, -1, 0, 1], vec![])));
        let (q, r) = div_rem(&[1, 0, 0, 1, 0], &[1, 1]).unwrap();
        assert_eq!((q, r), (vec![1, -1, 1], vec![]));
        assert_eq!(div_rem(&[3, 1], &[1, 1]), Ok((vec![1], vec![2])));
        assert_eq!(div_rem(&[5], &[0, -1]), Ok((vec![], vec![5])));
        assert_eq!(div_rem(&[0, 0, 3], &[0, -1]), Ok((vec![0, -3], vec![])));
    }

    #[test]
    fn the_inverse_is_scaled_by_the_least_denominator() {
        // (x + 1) * (-1/2) = 1 mod (x - 1).
        assert_eq!(
            inverse_mod(&[1, 1], &[-1, 1]),
            Ok(Some(Scaled {
                numerator: vec![1],
                scale: 2
            }))
        );
        let (h, g) = ([1, 0, 1], [-1, -1, 1]);
        let u = inverse_mod(&h, &g).unwrap().unwrap();
        let (_, r) = div_rem(&product(&u.numerator, &h).unwrap(), &g).unwrap();
        assert_eq!(r, [u.scale]);
        assert_eq!(inverse_mod(&[-1, 0, 1], &[1, 1]), Ok(None));
        assert_eq!(inverse_mod(&[], &[1, 1]), Ok(None));
        // A row swap is needed when x^0 h mod g has no constant term.
        let u = inverse_mod(&[0, 1], &[-1, 0, 1]).unwrap().unwrap();
        assert_eq!(
            u,
            Scaled {
                numerator: vec![0, 1],
                scale: 1
            }
        );
        assert_eq!(
            inverse_mod(&[i128::MAX, i128::MAX], &[1, 0, 1]),
            Err(Error::ArithmeticLimit)
        );
    }

    #[test]
    fn the_inverse_forms_no_determinant() {
        // The determinant of x ↦ 2^126 x modulo x² − 1 is −2^252.
        let g = [-1, 0, 1];
        for magnitude in [1_i128 << 50, 1 << 64, 1 << 126] {
            for sign in [-1, 1] {
                let h = [0, sign * magnitude];
                let inverse = inverse_mod(&h, &g).unwrap().unwrap();
                assert_eq!(inverse.numerator, [0, sign]);
                assert_eq!(inverse.scale, magnitude);
                let (_, remainder) =
                    div_rem(&product(&inverse.numerator, &h).unwrap(), &g).unwrap();
                assert_eq!(remainder, [magnitude]);
            }
        }
        // x²+MAX−1 makes the inverse of 1+x equal (1−x)/MAX. Raising
        // the constant by one would require the positive scale 2^127.
        let h = [1, 1];
        let g = [i128::MAX - 1, 0, 1];
        let inverse = inverse_mod(&h, &g).unwrap().unwrap();
        assert_eq!(inverse.numerator, [1, -1]);
        assert_eq!(inverse.scale, i128::MAX);
        assert_eq!(
            div_rem(&product(&inverse.numerator, &h).unwrap(), &g)
                .unwrap()
                .1,
            [i128::MAX]
        );
        assert_eq!(
            inverse_mod(&h, &[i128::MAX, 0, 1]),
            Err(Error::ArithmeticLimit)
        );
        // Rows are combined by their least multipliers: modulo x² − 2 the
        // inverse of c(1 + x) is (x − 1)/c, with no c² on the way.
        let c = 1_i128 << 100;
        assert_eq!(
            inverse_mod(&[c, c], &[-2, 0, 1]),
            Ok(Some(Scaled {
                numerator: vec![-1, 1],
                scale: c
            }))
        );
    }

    #[test]
    fn a_pivot_over_a_large_scale_has_a_small_inverse() {
        // 1 − 1/y − 1/(y−1) − 1/(y−2) = q/D with D = y(y−1)(y−2) and
        // q = D − D′. Modulo a quartic f it is one numerator of nine-digit
        // coefficients over the scale s = f(0)·f(1)·f(2), whose norm is s³
        // times that of q, while its inverse D/q stays small.
        let (d, q) = ([0, 2, -3, 1], [-2, 8, -6, 1]);
        for (f, s) in [
            ([961, -712, 194, -23, 1], 961 * 421 * 145),
            ([1369, -924, 230, -25, 1], 1369 * 651 * 257),
        ] {
            let unit = inverse_mod(&d, &f).unwrap().unwrap();
            assert_eq!(unit.scale, s);
            let pivot = div_rem(&product(&q, &unit.numerator).unwrap(), &f)
                .unwrap()
                .1;
            let inverse = inverse_mod(&pivot, &f).unwrap().unwrap();
            let back = div_rem(&product(&inverse.numerator, &pivot).unwrap(), &f)
                .unwrap()
                .1;
            assert_eq!(back, [inverse.scale]);
            // That inverse is D/(s·q).
            let mut dq = div_rem(&product(&inverse.numerator, &q).unwrap(), &f)
                .unwrap()
                .1;
            for c in &mut dq {
                *c *= s;
            }
            let expected: Vec<i128> = d.iter().map(|c| c * inverse.scale).collect();
            assert_eq!(dq, expected);
        }
    }

    #[test]
    fn signed_inverse_limits_refuse_only_the_unrepresentable_scale() {
        let x = [0, 1];
        assert_eq!(inverse_mod(&[i128::MIN], &x), Err(Error::ArithmeticLimit));
        for (input, num, scale) in [
            (i128::MIN + 1, -1, i128::MAX),
            (i128::MAX, 1, i128::MAX),
            (-1, -1, 1),
        ] {
            assert_eq!(
                inverse_mod(&[input], &x),
                Ok(Some(Scaled {
                    numerator: vec![num],
                    scale,
                }))
            );
        }
        // A signed intermediate of magnitude 2^127 need not imply a limit.
        for (numerator, reduced, scale) in [(i128::MIN, 1, 1), (2, -1, 1 << 126)] {
            assert_eq!(
                Scaled::reduced_counted(vec![numerator], i128::MIN, &mut 0),
                Ok(Scaled {
                    numerator: vec![reduced],
                    scale,
                })
            );
        }
        assert_eq!(
            Scaled::reduced_counted(vec![i128::MIN], -1, &mut 0),
            Err(Error::ArithmeticLimit)
        );
    }

    /// On a symmetric form each unordered root pair counts once. The tensor
    /// counts ordered pairs and the squared step counts the diagonal.
    #[test]
    fn reciprocal_pairs_count_the_kept_and_flipped_forms() {
        let salem = [1, -1, -1, -1, 1];
        let lehmer = [1, 1, 0, -1, -1, -1, -1, -1, 0, 1, 1];
        let order = |p: &[i128], sign: i128| match factor_order(p, &[-sign, 1]).unwrap() {
            FactorOrder::Finite { order, .. } => order,
            FactorOrder::Zero => unreachable!(),
        };
        for (law, expected) in [
            (&[-1, -1, 1][..], [0, 1]),
            (&[-1, -1, 0, 1], [0, 0]),
            (&[-1, -1, 0, 0, 1], [0, 0]),
            (&[-1, -2, 1, 1], [0, 0]),
            (&[1, -2, -1, 1], [0, 0]),
            (&salem, [2, 0]),
            (&lehmer, [5, 0]),
        ] {
            let pairs = tensor(law, law).unwrap();
            let diagonal = stride(law, 2).unwrap();
            let dimensions = [1, -1].map(|sign| {
                let twice = order(&pairs, sign) + order(&diagonal, sign);
                assert!(twice.is_multiple_of(2));
                twice / 2
            });
            assert_eq!(dimensions, expected, "{law:?}");
        }
        // First rows of the two integer trace forms.
        assert_eq!(power_sums(&salem, 3).unwrap(), [4, 1, 3, 7]);
        assert_eq!(
            power_sums(&lehmer, 9).unwrap(),
            [10, -1, 1, 2, 1, 4, 4, 6, 1, 2]
        );
    }

    #[test]
    fn cadence_reads_the_repeat_stride_and_scale() {
        assert_eq!(cadence(&[-2, 1], 12), Ok(Some((1, 2))));
        assert_eq!(cadence(&[1, 0, 1], 12), Ok(Some((2, -1))));
        // x^2 - x + 1 divides x^3 + 1.
        assert_eq!(cadence(&[1, -1, 1], 12), Ok(Some((3, -1))));
        // No power is scalar, even after the Fibonacci remainder exceeds i128.
        assert_eq!(cadence(&[-1, -1, 1], 184), Ok(None));
        assert_eq!(cadence(&[-1, -1, 1], 200), Ok(None));
        assert_eq!(cadence(&[1, 2, 1], 12), Ok(None));
        assert_eq!(cadence(&[0, 1], 12), Ok(None));
        assert_eq!(cadence(&[1, 0, 1], 1), Ok(None));
    }

    #[test]
    fn small_signed_divisions_reconstruct_the_input() {
        for code in 0..625 {
            let p: [i128; 4] = std::array::from_fn(|i| (code / 5_i128.pow(i as u32)) % 5 - 2);
            for sign in [-1, 1] {
                for a in -2..=2 {
                    for b in -2..=2 {
                        for d in [&[a, sign][..], &[a, b, sign][..]] {
                            let mut padded = d.to_vec();
                            padded.push(0);
                            let (q, r) = div_rem(&p, &padded).unwrap();
                            assert!(r.len() < d.len());
                            assert_ne!(q.last(), Some(&0));
                            assert_ne!(r.last(), Some(&0));
                            let mut sum = [0; 4];
                            sum[..r.len()].copy_from_slice(&r);
                            for (i, x) in q.iter().enumerate() {
                                for (j, y) in d.iter().enumerate() {
                                    sum[i + j] += x * y;
                                }
                            }
                            assert_eq!(sum, p, "divisor {d:?}");
                            assert_eq!(
                                exact_quotient(&p, &padded).unwrap(),
                                r.is_empty().then_some(q)
                            );
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn composite_laws_check_sign_limits_and_do_not_hide_collisions() {
        assert_eq!(stride(&[1, 0, 1], 2), Ok(vec![1, 2, 1]));
        assert_eq!(stride(&[1, 1], usize::MAX), Ok(vec![1, 1]));
        assert_eq!(stride(&[i128::MIN, 0, -1], 0), Ok(vec![1, -2, 1]));
        assert_eq!(scale(&[i128::MIN, -1], 0), Ok(vec![0, 1]));
        assert_eq!(scale(&[0, 1], i128::MIN), Ok(vec![0, 1]));
        assert_eq!(reciprocal(&[2, 1]), Err(Error::InvalidFactor));
        assert_eq!(scale(&[i128::MAX, 1], -2), Err(Error::ArithmeticLimit));
        assert_eq!(reciprocal(&[-1, i128::MIN, 1]), Err(Error::ArithmeticLimit));
        assert_eq!(stride(&[-2, 1], 128), Err(Error::ArithmeticLimit));
        assert_eq!(sum(&[i128::MAX, 1], &[2, 1]), Err(Error::ArithmeticLimit));
        assert_eq!(
            tensor(&[i128::MAX, 1], &[2, 1]),
            Err(Error::ArithmeticLimit)
        );
        assert_eq!(sum(&[1, 1], &[1, -1, 0]), Ok(vec![-1, 0, 1]));
    }
}
