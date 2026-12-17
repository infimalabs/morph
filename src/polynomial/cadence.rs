use super::Error;
use super::modular::{Primes, gcd, is_prime, orders, overlap_degree, ratio_totient_bound};
use std::vec::Vec;

/// Decide scalar return without constructing the growing companion powers.
/// The input has already been validated and retains its original leading sign.
pub(crate) fn least(g: &[i128], limit: usize) -> Result<Option<(usize, i128)>, Error> {
    let d = g.len() - 1;
    if limit < d || g[0] == 0 {
        return Ok(None);
    }
    if g[1..d].iter().all(|&x| x == 0) {
        let c = if g[d] == -1 {
            g[0]
        } else {
            g[0].checked_neg().ok_or(Error::ArithmeticLimit)?
        };
        return Ok(Some((d, c)));
    }
    // Bound the totient of each ratio order of two distinct roots. Build
    // just the prime powers which can divide a return within the horizon.
    let bound = ratio_totient_bound(d);
    let mut powers = Vec::new();
    let mut p = 2usize;
    while p <= limit && p - 1 <= bound {
        if is_prime(p as i128) {
            let (mut a, mut q, mut phi) = (1, p, p - 1);
            while q <= limit / p && phi <= bound / p {
                a += 1;
                q *= p;
                phi *= p;
            }
            powers.push((p, a));
        }
        p += if p == 2 { 1 } else { 2 };
    }
    let target = d as u128 * (d - 1) as u128;
    let mut pairs = 0u128;
    let mut period = 1usize;
    for &(m, phi) in &orders(&powers, bound, limit)[1..] {
        let overlap = overlap_degree(g, m, phi, &powers)?;
        if overlap == 0 {
            continue;
        }
        let factor = m / gcd(m, period);
        if period > limit / factor {
            return Ok(None);
        }
        period *= factor;
        // Each primitive rotation has the same overlap by Galois symmetry.
        // A pair of roots with multiplicities a,b contributes min(a,b),
        // never a*b. Repeated roots therefore cannot fill all d(d−1) pairs.
        pairs += phi as u128 * overlap as u128;
        if pairs == target {
            return Ok(Some((period, scale(g, period)?)));
        }
    }
    Ok(None)
}

// All d roots now have the same k-th power c. Taking absolute determinants
// gives |c|^d = |g[0]|^k. Extract the exact root *before* powering: if d/n
// and k/n are coprime, |g[0]| is a perfect (d/n)-th power in the integers.
fn scale(g: &[i128], k: usize) -> Result<i128, Error> {
    let d = g.len() - 1;
    let n = gcd(d, k);
    let norm = g[0].unsigned_abs();
    let root = if norm == 1 || d == n {
        norm
    } else {
        // A nonunit root is >= 2, so its exponent is <= log2(norm) <= 127.
        let e = (d / n) as u32;
        let mut lo = 1u128 << (norm.ilog2() / e);
        let mut hi = 2 * lo;
        while hi - lo > 1 {
            let mid = lo + (hi - lo) / 2;
            if mid.checked_pow(e).is_some_and(|v| v <= norm) {
                lo = mid;
            } else {
                hi = mid;
            }
        }
        debug_assert_eq!(lo.checked_pow(e), Some(norm));
        lo
    };
    let mag = if root == 1 {
        1
    } else {
        let exponent = u32::try_from(k / n).map_err(|_| Error::ArithmeticLimit)?;
        root.checked_pow(exponent).ok_or(Error::ArithmeticLimit)?
    };
    if mag > i128::MIN.unsigned_abs() {
        return Err(Error::ArithmeticLimit);
    }
    // One odd prime not dividing the norm distinguishes the two signs.
    // No CRT or growth bound is needed: scalarity and magnitude are proved.
    let mut primes = Primes::one_mod(1, d);
    loop {
        let f = primes.next()?;
        if norm.is_multiple_of(f.0 as u128) {
            continue;
        }
        let image = f.power_x(&f.reduce(g), k);
        debug_assert_eq!(image.len(), 1);
        if image[0] == (mag % f.0 as u128) as i128 {
            return i128::try_from(mag).map_err(|_| Error::ArithmeticLimit);
        }
        return Ok((mag as i128).wrapping_neg());
    }
}
