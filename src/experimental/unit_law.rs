//! Spectral reading of a monic integer recurrence, coefficients in ascending order.
//! Turns and the residual classification use checked integer arithmetic; the
//! Mahler measure is a separate numerical estimate, never a classification test.

use crate::polynomial::{exact_quotient, sturm};

use std::{vec, vec::Vec};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Growth {
    Cyclotomic,
    Pisot,
    Salem,
    Other,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Error {
    NotMonicUnit,
    ArithmeticLimit,
}

/// Exact cyclotomic division, independent of any root classification.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Factors {
    /// (primitive order, multiplicity), in increasing order.
    pub turns: Vec<(usize, usize)>,
    /// Remaining monic coefficients, lowest power first; `[1]` for all turns.
    pub residual_factor: Vec<i128>,
}

#[derive(Clone, Debug)]
pub struct Reading {
    pub rank: usize,
    /// (primitive order, multiplicity), in increasing order.
    pub turns: Vec<(usize, usize)>,
    pub residual: Growth,
    /// The law with every turn divided out, ascending and monic: the product
    /// of its noncyclotomic factors, each kept with its multiplicity, and
    /// `[1]` exactly when the law is all turns. Multiplying back each turn's
    /// cyclotomic polynomial as often as reported recovers the law. Equal
    /// factors mean equal noncyclotomic parts, compared without rounding;
    /// they do not say that one group embeds in the other.
    pub residual_factor: Vec<i128>,
    /// Natural logarithm of the Mahler measure; expanded volume, not determinant.
    pub log_mahler_estimate: f64,
}

impl Factors {
    /// Laps after which every turn has returned: the least common multiple
    /// of the turn orders, `1` with no turns.
    /// [`Error::ArithmeticLimit`] if it would leave `usize`.
    pub fn period(&self) -> Result<usize> {
        period(&self.turns)
    }
}

impl Reading {
    /// Laps after which every turn has returned: the least common multiple
    /// of the turn orders, `1` with no turns.
    /// [`Error::ArithmeticLimit`] if it would leave `usize`.
    pub fn period(&self) -> Result<usize> {
        period(&self.turns)
    }
}

fn period(turns: &[(usize, usize)]) -> Result<usize> {
    turns.iter().try_fold(1_usize, |lcm, &(order, _)| {
        // The gcd divides lcm, so it fits usize.
        let common = gcd(lcm as u128, order as u128) as usize;
        (lcm / common)
            .checked_mul(order)
            .ok_or(Error::ArithmeticLimit)
    })
}

type Poly = Vec<i128>;
type Result<T, E = Error> = std::result::Result<T, E>;

fn sub(a: i128, b: i128) -> Result<i128> {
    a.checked_sub(b).ok_or(Error::ArithmeticLimit)
}
fn add(a: i128, b: i128) -> Result<i128> {
    a.checked_add(b).ok_or(Error::ArithmeticLimit)
}
fn mul(a: i128, b: i128) -> Result<i128> {
    a.checked_mul(b).ok_or(Error::ArithmeticLimit)
}

pub(super) fn gcd(mut a: u128, mut b: u128) -> u128 {
    while b != 0 {
        (a, b) = (b, a % b);
    }
    a
}

// Remove positive content only; signatures and Sturm signs depend on it.
fn primitive(p: &mut [i128]) -> Result<()> {
    let g = p.iter().fold(0, |a, c| gcd(a, c.unsigned_abs()));
    if g > 1 {
        let g = i128::try_from(g).map_err(|_| Error::ArithmeticLimit)?;
        for x in p {
            *x /= g;
        }
    }
    Ok(())
}

// Φ_n(x) = product (1−x^j)^μ(n/j), up to its known degree. Division by
// 1−x^j is a forward cumulative sum, multiplication its backward difference.
fn cyclotomic(n: usize, degree: usize, mu: &[i8]) -> Result<Poly> {
    if n == 1 {
        return Ok(vec![-1, 1]);
    }
    let mut p = vec![0; degree + 1];
    p[0] = 1;
    for j in 1..=degree {
        if n.is_multiple_of(j) {
            match mu[n / j] {
                1 => {
                    for i in (j..=degree).rev() {
                        p[i] = sub(p[i], p[i - j])?;
                    }
                }
                -1 => {
                    for i in j..=degree {
                        p[i] = add(p[i], p[i - j])?;
                    }
                }
                _ => (),
            }
        }
    }
    Ok(p)
}

// Schur–Cohn form A Aᵀ − B Bᵀ, A and B lower triangular Toeplitz
// from the leading and trailing coefficients. In the nonsingular case
// negative inertia counts strictly exterior zeros. For a nonreciprocal
// residual a common reciprocal divisor already rules out a Pisot/Salem law.
fn outside(p: &[i128]) -> Result<Option<usize>> {
    let n = p.len() - 1;
    let mut h = vec![0; n * n];
    for i in 0..n {
        for j in 0..n {
            let prev = if i > 0 && j > 0 {
                h[(i - 1) * n + j - 1]
            } else {
                0
            };
            h[i * n + j] = add(prev, sub(mul(p[n - i], p[n - j])?, mul(p[i], p[j])?)?)?;
        }
    }
    let mut neg = 0;
    for k in 0..n {
        let pivot = if let Some(j) = (k..n).find(|&j| h[j * n + j] != 0) {
            j
        } else {
            let Some((i, j)) =
                (k..n).find_map(|i| (i + 1..n).find(|&j| h[i * n + j] != 0).map(|j| (i, j)))
            else {
                return Ok(None);
            };
            // All remaining diagonals are zero. Replace e_i by e_i+e_j.
            for l in k..n {
                h[i * n + l] = add(h[i * n + l], h[j * n + l])?;
            }
            for l in k..n {
                h[l * n + i] = add(h[l * n + i], h[l * n + j])?;
            }
            i
        };
        for j in k..n {
            h.swap(k * n + j, pivot * n + j);
        }
        for i in k..n {
            h.swap(i * n + k, i * n + pivot);
        }
        let a = h[k * n + k];
        neg += usize::from(a < 0);
        for i in k + 1..n {
            for j in k + 1..n {
                h[i * n + j] = mul(
                    a.signum(),
                    sub(mul(a, h[i * n + j])?, mul(h[i * n + k], h[k * n + j])?)?,
                )?;
            }
        }
        for j in k..n {
            h[k * n + j] = 0;
            h[j * n + k] = 0;
        }
        primitive(&mut h)?;
    }
    Ok(Some(neg))
}

// If p is reciprocal, p(x)/x^m = t(x+1/x). One trace >2 and all
// other traces simple in (−2,2) give exactly the Salem configuration.
fn trace_law(p: &[i128]) -> Result<Poly> {
    let m = p.len() / 2;
    let mut result = vec![0; m + 1];
    result[0] = p[m];
    let (mut prev, mut curr) = (vec![2], vec![0, 1]);
    for j in 1..=m {
        for (i, &c) in curr.iter().enumerate() {
            result[i] = add(result[i], mul(p[m + j], c)?)?;
        }
        if j < m {
            let mut next = vec![0; curr.len() + 1];
            next[1..].copy_from_slice(&curr);
            for (i, &v) in prev.iter().enumerate() {
                next[i] = sub(next[i], v)?;
            }
            prev = curr;
            curr = next;
        }
    }
    Ok(result)
}

// Distinct traces in (−2,2] and (2,∞), and a greatest common divisor of the
// input and its derivative: a constant exactly when the input is square-free.
fn sturm_counts(a: Poly) -> Result<(usize, usize, Poly)> {
    let limit = |_| Error::ArithmeticLimit;
    let mut chain = sturm::chain(a).map_err(limit)?;
    let at = |n, d| sturm::variations(&chain, n, d).map_err(limit);
    let (low, high, end) = (at(-2, 1)?, at(2, 1)?, at(1, 0)?);
    Ok((low - high, high - end, chain.pop().unwrap_or_default()))
}

// A bounded certificate when the Sturm remainders outgrow i128. Horner's
// interval encloses 2^48 times the trace at the dyadic x. Round outward
// after each multiplication, reversing the endpoints for negative x.
fn trace_sign(p: &[i128], x: i128, bits: u32) -> Option<i8> {
    let (mut lo, mut hi) = (0_i128, 0_i128);
    for &c in p.iter().rev() {
        let c = c.checked_mul(1 << 48)?;
        let (a, b) = if x < 0 { (hi, lo) } else { (lo, hi) };
        let b = b.checked_mul(x)?;
        lo = c.checked_add(a.checked_mul(x)? >> bits)?;
        hi = c
            .checked_add(b >> bits)?
            .checked_add(i128::from(b & ((1 << bits) - 1) != 0))?;
    }
    if lo > 0 {
        Some(1)
    } else if hi < 0 {
        Some(-1)
    } else {
        None
    }
}

// A negative value at 2 and a monic leading term force a root above 2.
// If sign changes in [-2,2] account for every remaining degree, the
// intermediate value theorem proves that all those roots are simple.
fn certifies_one_stretch(trace: &[i128]) -> bool {
    if trace_sign(trace, 2, 0) != Some(-1) {
        return false;
    }
    for level in [6, 10] {
        let side = 1_i128 << level;
        let mut last = 0;
        let mut changes = 0;
        for j in -side..=side {
            // Quadratic spacing resolves close traces near either endpoint.
            let k = side - j.abs();
            let x = j.signum() * (side * side - k * k);
            if let Some(sign) = trace_sign(trace, x, 2 * level - 1) {
                changes += usize::from(sign == -last);
                last = sign;
            }
        }
        if changes == trace.len() - 2 {
            return true;
        }
    }
    false
}

// Graeffe squares all root moduli. For the squared-root polynomial after
// k rounds, log(||p||₁)/2^k overestimates log M by ≤ d log 2 / 2^k
// in exact arithmetic. Rescale each round; floating error is not certified.
fn log_mahler(p: &[i128]) -> f64 {
    let mut a: Vec<_> = p.iter().map(|&x| x as f64).collect();
    let mut b = vec![0.0; a.len()];
    let mut weight = 1.0;
    let mut value = 0.0;
    for _ in 0..32 {
        let scale = a.iter().fold(0.0_f64, |v, &x| v.max(x.abs()));
        value += weight * scale.ln();
        for x in &mut a {
            *x /= scale;
        }
        b.fill(0.0);
        for i in 0..a.len() {
            for j in (i..a.len()).step_by(2) {
                let term = a[i] * a[j] * if i == j { 1.0 } else { 2.0 };
                b[(i + j) / 2] += if i % 2 == 0 { term } else { -term };
            }
        }
        std::mem::swap(&mut a, &mut b);
        weight *= 0.5;
    }
    value + weight * a.iter().map(|x| x.abs()).sum::<f64>().ln()
}

// For k distinct primes p_i in increasing order, p_i >= i+1 (i starts at 1).
// Thus φ(n) >= ∏(p_i-1) >= k!, and n/φ(n) = ∏p_i/(p_i-1) <= k+1.
// Divide the remaining degree budget rather than forming a factorial.
fn turn_order_limit(rank: usize) -> Result<usize> {
    let (mut k, mut budget) = (1, rank);
    while budget > k {
        k += 1;
        budget /= k;
    }
    rank.checked_mul(k + 1).ok_or(Error::ArithmeticLimit)
}

/// Divide out every cyclotomic factor of a positive-degree monic polynomial
/// with constant coefficient ±1. Coefficients are in ascending order.
/// Unlike [`read`], this neither classifies roots nor estimates their moduli.
/// Checked division can itself return [`Error::ArithmeticLimit`].
///
/// ```
/// use morph::experimental::unit_law::split_turns;
///
/// // (x + 1)² (x² - 3x + 1)
/// let factors = split_turns(&[1, -1, -4, -1, 1]).unwrap();
/// assert_eq!(factors.turns, [(2, 2)]);
/// assert_eq!(factors.residual_factor, [1, -3, 1]);
/// ```
pub fn split_turns(coefficients: &[i64]) -> Result<Factors> {
    if coefficients.len() < 2
        || coefficients.last() != Some(&1)
        || !matches!(coefficients[0], -1 | 1)
    {
        return Err(Error::NotMonicUnit);
    }
    let rank = coefficients.len() - 1;
    let limit = turn_order_limit(rank)?;
    let mut phi: Vec<_> = (0..=limit).collect();
    let mut mu = vec![1; limit + 1];
    for prime in 2..=limit {
        if phi[prime] == prime {
            for n in (prime..=limit).step_by(prime) {
                phi[n] -= phi[n] / prime;
                mu[n] *= -1;
                if (n / prime).is_multiple_of(prime) {
                    mu[n] = 0;
                }
            }
        }
    }
    let mut p: Poly = coefficients.iter().copied().map(i128::from).collect();
    let mut turns = Vec::new();
    for (order, &degree) in phi.iter().enumerate().skip(1) {
        if degree < p.len() {
            let factor = cyclotomic(order, degree, &mu)?;
            let mut count = 0;
            while let Some(q) = exact_quotient(&p, &factor).map_err(|_| Error::ArithmeticLimit)? {
                p = q;
                count += 1;
            }
            if count > 0 {
                turns.push((order, count));
            }
            if p.len() == 1 {
                break;
            }
        }
    }
    Ok(Factors {
        turns,
        residual_factor: p,
    })
}

/// Read a positive-rank monic integer unit law. Intermediate exact arithmetic
/// is checked; exhaustion is not reported as a spectral classification.
/// A census reads every Coxeter law of the three-armed stars accepted by
/// [`super::star::Star::new`], up to degree 65. This is measured coverage
/// of that finite family, not a degree guarantee for arbitrary laws.
pub fn read(coefficients: &[i64]) -> Result<Reading> {
    let Factors {
        turns,
        residual_factor: p,
    } = split_turns(coefficients)?;
    // A single simple real root above one and no others there makes p(1)
    // negative: each nonreal conjugate pair contributes |1-z|². A positive
    // value thus excludes both Pisot and Salem without counting trace roots.
    // If this optional screen overflows, the reciprocal Sturm route still runs.
    let at_one = p.iter().copied().try_fold(0_i128, i128::checked_add);
    let residual = if p.len() == 1 {
        Growth::Cyclotomic
    } else if at_one.is_some_and(|v| v > 0) {
        Growth::Other
    } else if p.iter().eq(p.iter().rev()) {
        let m = p.len() / 2;
        let one_stretch = match sturm_counts(trace_law(&p)?) {
            Ok((turns, stretches, _)) => stretches == 1 && turns + 1 == m,
            Err(e) => {
                if !certifies_one_stretch(&trace_law(&p)?) {
                    return Err(e);
                }
                true
            }
        };
        if !one_stretch {
            Growth::Other
        } else if m == 1 {
            Growth::Pisot
        } else {
            Growth::Salem
        }
    } else if at_one.ok_or(Error::ArithmeticLimit)? < 0 && outside(&p)? == Some(1) {
        Growth::Pisot
    } else {
        Growth::Other
    };
    Ok(Reading {
        rank: coefficients.len() - 1,
        turns,
        residual,
        log_mahler_estimate: log_mahler(&p),
        residual_factor: p,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    // Rational endpoint n/d in [1,2]. Enclose ln(n/d) in trillionths,
    // rounding every operation on the positive atanh series outward.
    fn log_endpoint(n: u64, d: u64) -> (u128, u128) {
        const S: u128 = 1_000_000_000_000;
        let (n, d) = (u128::from(n), u128::from(d));
        assert!(d > 0 && d <= n && n <= 2 * d);
        let a = S * (n - d);
        let (u, v) = (a / (n + d), a.div_ceil(n + d));
        let (mut low, mut high) = (u, v);
        let (mut sum_lo, mut sum_hi) = (0, 0);
        for j in 0..12 {
            sum_lo += 2 * low / (2 * j + 1);
            sum_hi += (2 * high).div_ceil(2 * j + 1);
            low = low * u * u / (S * S);
            high = (high * v * v).div_ceil(S * S);
        }
        // u_true <= 1/3, so the remaining sum is <= 2*u_true^25/(1-u_true²).
        (sum_lo, sum_hi + 3 * high)
    }

    #[test]
    fn log_mahler_digits_need_a_root_bracket_inside_one_rounding_bin() {
        const D: u64 = 100_000_000;
        let enclose = |p: &[i64], a, b| {
            assert!(matches!(
                read(p).unwrap().residual,
                Growth::Pisot | Growth::Salem
            ));
            let scaled_value = |n: u64| {
                let (mut v, mut scale) = (1_i128, 1_i128);
                for &c in p[..p.len() - 1].iter().rev() {
                    scale *= i128::from(D);
                    v = v * i128::from(n) + i128::from(c) * scale;
                }
                v
            };
            assert!(a < b && scaled_value(a) < 0 && scaled_value(b) > 0);
            (log_endpoint(a, D).0, log_endpoint(b, D).1)
        };
        let six_places = |(lo, hi)| {
            let rounded = (lo + 500_000) / 1_000_000;
            (lo % 1_000_000 != 500_000 && hi < rounded * 1_000_000 + 500_000).then_some(rounded)
        };
        assert_eq!(log_endpoint(1, 1), (0, 0));
        let golden = [-1, -1, 1];
        // M=(1+sqrt(5))/2; only the fine bracket certifies six log places.
        assert_eq!(
            six_places(enclose(&golden, 161_803_398, 161_803_399)),
            Some(481_212)
        );
        assert_eq!(six_places(enclose(&golden, 161_803_000, 161_804_000)), None);
        let quartic = [1, -1, -1, -1, 1];
        let bound = enclose(&quartic, 172_208_380, 172_208_381);
        // Independent trace formula: s=(1+sqrt(13))/2, M+1/M=s.
        let s = (1.0 + 13.0_f64.sqrt()) / 2.0;
        let reference = ((s + (s * s - 4.0).sqrt()) / 2.0).ln();
        assert_eq!(six_places(bound), Some((reference * 1e6).round() as u128));
    }

    #[test]
    fn period_is_the_least_common_multiple_of_turn_orders() {
        // (x⁶ − 1)(x⁴ − 1): orders 1, 2, 3, 4, 6, with 1 and 2 twice.
        let turns_only = [1, 0, 0, 0, -1, 0, -1, 0, 0, 0, 1];
        assert_eq!(split_turns(&turns_only).unwrap().period(), Ok(12));
        assert_eq!(read(&turns_only).unwrap().period(), Ok(12));
        // x³ − x − 1 has no turns.
        let plastic = [-1, -1, 0, 1];
        assert_eq!(split_turns(&plastic).unwrap().period(), Ok(1));
        assert_eq!(read(&plastic).unwrap().period(), Ok(1));
        let factors = |turns| Factors {
            turns,
            residual_factor: vec![1],
        };
        // Shared factors keep a period in range when the product would not be.
        let top = usize::MAX / 2 + 1;
        let nested = factors(vec![(top / 2, 1), (top, 1)]);
        assert_eq!(nested.period(), Ok(top));
        let coprime = factors(vec![(usize::MAX - 1, 1), (usize::MAX, 1)]);
        assert_eq!(coprime.period(), Err(Error::ArithmeticLimit));
    }

    #[test]
    fn degree_bound_keeps_high_order_turns() {
        // Independent census: Σ_{d|n} φ(d) = n. The older n <= 2φ(n)²
        // bound covers every eligible order through degree 128.
        let max_rank = 128;
        let end = 2 * max_rank * max_rank;
        let mut phi: Vec<_> = (0..=end).collect();
        for n in 1..=end {
            let d = phi[n];
            if d <= max_rank {
                assert!(n <= turn_order_limit(d).unwrap(), "order {n}, degree {d}");
            }
            for multiple in (2 * n..=end).step_by(n) {
                phi[multiple] -= d;
            }
        }
        // Check the actual decision, including order six exactly at the bound.
        for n in [1, 2, 6, 18, 30, 90, 210] {
            let p: Vec<_> = turn(n)
                .into_iter()
                .map(|v| i64::try_from(v).unwrap())
                .collect();
            let factors = split_turns(&p).unwrap();
            assert_eq!(factors.turns, [(n, 1)]);
            assert_eq!(factors.residual_factor, [1]);
        }
    }

    fn star_law_census(longest_arm: u32) -> (usize, u32) {
        use crate::experimental::star::Star;

        let mut growing_in_cube = 0;
        let mut max_rank = 0;
        for a in 1..=longest_arm.min(64 / 3) {
            for b in a..=longest_arm.min((64 - a) / 2) {
                for c in b..=longest_arm.min(64 - a - b) {
                    let star = Star::new(a, b, c).unwrap();
                    let [p, q, r] = [a + 1, b + 1, c + 1];
                    let stretches = p * q + r * (p + q) < p * q * r;
                    let law = star.coxeter_law();
                    let reading = read(&law).unwrap_or_else(|e| panic!("{a},{b},{c}: {e:?}"));
                    let expected = if stretches {
                        Growth::Salem
                    } else {
                        Growth::Cyclotomic
                    };
                    assert_eq!(reading.residual, expected, "{a},{b},{c}");
                    growing_in_cube += usize::from(stretches && c <= 21);
                    max_rank = max_rank.max(star.rank());
                    if c <= 12 {
                        assert!(
                            rebuild(&reading.turns, reading.residual_factor)
                                .into_iter()
                                .eq(law.into_iter().map(i128::from))
                        );
                    }
                }
            }
        }
        (growing_in_cube, max_rank)
    }

    #[test]
    fn sorted_star_law_census_separates_refusal_from_growth() {
        use crate::experimental::star::Star;

        assert_eq!(star_law_census(62), (1744, 65));
        assert_eq!(star_law_census(12), (346, 37));
        let law = Star::new(1, 8, 12).unwrap().coxeter_law();
        let factors = split_turns(&law).unwrap();
        assert!(factors.turns.is_empty());
        assert_eq!(
            sturm_counts(trace_law(&factors.residual_factor).unwrap()),
            Err(Error::ArithmeticLimit)
        );
    }

    #[test]
    fn backward_star_directions_count_only_the_pisot_conjugates() {
        use crate::experimental::star::StarLadder;

        for (arms, fixed_turn, degree) in [
            ((1, 2), &[][..], 3),
            ((1, 3), &[1, 1], 3),
            ((1, 4), &[], 5),
            ((2, 2), &[1, 1, 1], 2),
        ] {
            let p: Poly = StarLadder::new(arms.0, arms.1)
                .unwrap()
                .limit_law()
                .into_iter()
                .map(i128::from)
                .collect();
            // Each fixed turn is reciprocal, so it divides the full blend.
            let h = if fixed_turn.is_empty() {
                p
            } else {
                exact_quotient(&p, fixed_turn).unwrap().unwrap()
            };
            assert_eq!(h.len() - 1, degree);
            assert_eq!(outside(&h).unwrap(), Some(1));
            assert_eq!(
                sturm_counts(h.clone()).unwrap().0,
                1 + usize::from(arms == (2, 2))
            );

            for m in [18, 19] {
                let mut q = vec![0; m + h.len()];
                let n = q.len() - 1;
                for (i, &v) in h.iter().enumerate() {
                    q[i] += v;
                    q[n - i] -= v;
                }
                for root in [1, -1] {
                    while let Some(next) = exact_quotient(&q, &[-root, 1]).unwrap() {
                        q = next;
                    }
                }
                assert!(q.iter().eq(q.iter().rev()));
                let (on, _, common) = sturm_counts(trace_law(&q).unwrap()).unwrap();
                assert_eq!(common.len(), 1);
                let off = q.len() - 1 - 2 * on;
                let expected = if arms == (1, 4) && m == 19 {
                    4 // c = −21: the quintic has not reached its eventual count.
                } else {
                    2 * (degree - 1)
                };
                assert_eq!(off, expected, "arms={arms:?}, c=−{}", m + 2);
            }
        }
    }

    /// The backward off-circle factor H − x^m H* is −(A − A*) for
    /// A = x^m H*. The shift it closes keeps A's Schur–Cohn form, whose
    /// negative index counts A's exterior roots: the d − 1 inner conjugates
    /// of the ceiling. An expanding space is isotropic, so at most d − 1
    /// roots expand, counted with multiplicity, at every long arm. The index
    /// is checked through m = 40; the expanding count through m = 14, where
    /// every trace chain still fits in i128.
    #[test]
    fn backward_stars_never_expand_beyond_the_ceilings_inner_conjugates() {
        use crate::experimental::star::StarLadder;

        let (mut counted, mut short_of_ceiling) = (0, 0);
        for a in 1..=5 {
            for b in a..=10 - a {
                let Some(ladder) = StarLadder::new(a, b) else {
                    continue;
                };
                let h = split_turns(&ladder.limit_law()).unwrap().residual_factor;
                let d = h.len() - 1;
                assert_eq!(outside(&h).unwrap(), Some(1), "arms ({a}, {b})");
                for m in 1..=40 {
                    let mut form = vec![0; m];
                    form.extend(h.iter().rev());
                    assert_eq!(outside(&form).unwrap(), Some(d - 1), "({a}, {b}), m={m}");
                    if m > 14 {
                        continue;
                    }
                    let n = form.len() - 1;
                    let mut q: Poly = (0..=n).map(|i| form[i] - form[n - i]).collect();
                    for root in [1, -1] {
                        while let Some(next) = exact_quotient(&q, &[-root, 1]).unwrap() {
                            q = next;
                        }
                    }
                    assert!(q.iter().eq(q.iter().rev()));
                    // A trace root's multiplicity is its depth in the chain of
                    // gcds with the derivative.
                    let (mut trace, mut on) = (trace_law(&q).unwrap(), 0);
                    loop {
                        let (inside, _, common) = sturm_counts(trace).unwrap();
                        on += inside;
                        if common.len() == 1 {
                            break;
                        }
                        trace = common;
                    }
                    let expanding = (q.len() - 1) / 2 - on;
                    assert!(expanding < d, "({a}, {b}), m={m}: {expanding} expand");
                    counted += 1;
                    short_of_ceiling += usize::from(expanding + 1 < d);
                }
            }
        }
        std::eprintln!("{counted} expanding counts, {short_of_ceiling} below d − 1");
    }

    /// θ and 1/θ are never both roots of f = (x − 1)²P: f + f* =
    /// (1 + x²)(x^a + x^b) − 2x(x^(a+b) + 1) would vanish at θ, which the
    /// convexity of cosh forbids once ab > 1. So no ceiling is reciprocal and
    /// every backward form is nondegenerate.
    #[test]
    fn no_pair_of_short_arms_has_a_reciprocal_ceiling() {
        use crate::experimental::star::StarLadder;

        for a in 1..=15 {
            for b in a..=30 - a {
                let Some(ladder) = StarLadder::new(a, b) else {
                    continue;
                };
                let h = split_turns(&ladder.limit_law()).unwrap().residual_factor;
                let reversal: Poly = h.iter().rev().copied().collect();
                let negated: Poly = reversal.iter().map(|c| -c).collect();
                assert!(h.len() > 2 && h != reversal && h != negated, "({a}, {b})");
            }
        }
    }

    #[test]
    fn clock_spectra_distinguish_turns_stretch_and_reducible_growth() {
        for (p, t, class, m) in [
            (&[-1, -1, 1][..], vec![], Growth::Pisot, 1.618033989),
            (&[-1, -1, 0, 1], vec![], Growth::Pisot, 1.324717957),
            (
                &[-1, 0, 0, 0, -1, 1],
                vec![(6, 1)],
                Growth::Pisot,
                1.324717957,
            ),
            (
                &[1, 1, 0, -1, -1, -1, -1, -1, 0, 1, 1],
                vec![],
                Growth::Salem,
                1.176280818,
            ),
            (&[1, -3, 1], vec![], Growth::Pisot, 2.618033989),
            (
                &[1, 1, -1, -3, -1, 1, 1],
                vec![],
                Growth::Other,
                1.754877666,
            ),
            (&[1, -2, 1], vec![(1, 2)], Growth::Cyclotomic, 1.0),
        ] {
            let result = read(p).unwrap();
            assert_eq!(result.rank, p.len() - 1);
            assert_eq!((result.turns, result.residual), (t, class));
            assert!((result.log_mahler_estimate.exp() - m).abs() < 2e-8);
        }
        for p in [&[][..], &[1], &[1, 2], &[2, 1]] {
            assert_eq!(split_turns(p), Err(Error::NotMonicUnit));
            assert!(matches!(read(p), Err(Error::NotMonicUnit)));
        }
    }

    // x^n − 1 over every lower turn whose order divides n, independent of
    // the reader's own Möbius product.
    fn turn(n: usize) -> Poly {
        let mut p = vec![0; n + 1];
        (p[0], p[n]) = (-1, 1);
        for d in (1..n).filter(|d| n.is_multiple_of(*d)) {
            p = exact_quotient(&p, &turn(d)).unwrap().unwrap();
        }
        p
    }

    fn times(a: &[i128], b: &[i128]) -> Poly {
        let mut c = vec![0; a.len() + b.len() - 1];
        for (i, &x) in a.iter().enumerate() {
            for (j, &y) in b.iter().enumerate() {
                c[i + j] += x * y;
            }
        }
        c
    }
    fn rebuild(turns: &[(usize, usize)], mut residual: Poly) -> Poly {
        for &(order, multiplicity) in turns {
            let factor = turn(order);
            for _ in 0..multiplicity {
                residual = times(&residual, &factor);
            }
        }
        residual
    }

    fn law(coefficients: &[i64]) -> Poly {
        coefficients.iter().copied().map(i128::from).collect()
    }

    #[test]
    fn two_star_laws_with_different_turns_share_one_residual_factor() {
        use crate::experimental::star::Star;

        let shared: Poly = vec![1, 0, 0, -1, -1, -1, 0, 0, 1];
        let laws =
            [(1, 3, 4), (1, 2, 9)].map(|(a, b, c)| Star::new(a, b, c).unwrap().coxeter_law());
        let readings = laws.each_ref().map(|p| read(p).unwrap());
        assert_eq!(readings[0].turns, vec![(2, 1)]);
        assert_eq!(readings[1].turns, vec![(2, 1), (8, 1)]);
        for (p, reading) in laws.iter().zip(readings) {
            assert_eq!(reading.residual_factor, shared);
            assert_eq!(rebuild(&reading.turns, reading.residual_factor), law(p));
        }
    }

    #[test]
    fn residual_factors_tell_a_new_factor_a_pure_turn_and_a_repeat_apart() {
        use crate::experimental::star::Star;

        let shared = read(&Star::new(1, 3, 4).unwrap().coxeter_law())
            .unwrap()
            .residual_factor;
        // Lehmer's law, the star (1, 2, 6): a different noncyclotomic factor.
        let lehmer = read(&Star::new(1, 2, 6).unwrap().coxeter_law()).unwrap();
        assert_eq!(lehmer.turns, vec![]);
        assert_eq!(
            lehmer.residual_factor,
            law(&[1, 1, 0, -1, -1, -1, -1, -1, 0, 1, 1])
        );
        assert_ne!(lehmer.residual_factor, shared);
        // E8, the star (1, 2, 4), is a single turn of order 30.
        let e8 = read(&Star::new(1, 2, 4).unwrap().coxeter_law()).unwrap();
        assert_eq!((e8.turns, e8.residual), (vec![(30, 1)], Growth::Cyclotomic));
        assert_eq!(e8.residual_factor, vec![1]);
        // The shared factor twice, times a half turn, keeps both copies.
        let square = times(&shared, &shared);
        let doubled: Vec<i64> = times(&square, &turn(2))
            .into_iter()
            .map(|c| i64::try_from(c).unwrap())
            .collect();
        let repeat = read(&doubled).unwrap();
        assert_eq!(
            (repeat.turns, repeat.residual),
            (vec![(2, 1)], Growth::Other)
        );
        assert_eq!(repeat.residual_factor, square);
        assert_ne!(repeat.residual_factor, shared);
    }
}
