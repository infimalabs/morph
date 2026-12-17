//! Exact counts of real roots by Sturm's theorem. No root need be real.

use super::{Error, add, gcd_counted, mul, sub, trim};
use std::{vec, vec::Vec};

/// d^deg·p(n/d) by homogeneous Horner. Its sign is p's at n/d for d > 0, and
/// p's toward ±∞ at (±1, 0).
pub(crate) fn at(p: &[i128], n: i128, d: i128) -> Result<i128, Error> {
    let (mut value, mut power) = (0, 1);
    for &c in p.iter().rev() {
        value = add(mul(value, n)?, mul(c, power)?)?;
        power = mul(power, d)?;
    }
    Ok(value)
}

/// A Sturm chain of p: p, its derivative, then the negated remainder of each
/// consecutive pair, every remainder times a positive rational. It ends at a
/// greatest common divisor of p and its derivative, a constant exactly when
/// p is squarefree.
pub(crate) fn chain(mut p: Vec<i128>) -> Result<Vec<Vec<i128>>, Error> {
    trim(&mut p);
    let mut next = p
        .iter()
        .enumerate()
        .skip(1)
        .map(|(i, &c)| mul(i as i128, c))
        .collect::<Result<Vec<_>, _>>()?;
    let mut out = vec![p];
    while let Some(&lead) = next.last() {
        let scale = lead.checked_abs().ok_or(Error::ArithmeticLimit)?;
        let mut rest = out[out.len() - 1].clone();
        while rest.len() >= next.len() {
            let offset = rest.len() - next.len();
            let c = mul(rest[rest.len() - 1], lead.signum())?;
            for x in &mut rest {
                *x = mul(*x, scale)?;
            }
            for (x, &v) in rest[offset..].iter_mut().zip(&next) {
                *x = sub(*x, mul(c, v)?)?;
            }
            trim(&mut rest);
            // Only positive content may go: the chain is its signs.
            let content = rest
                .iter()
                .fold(0, |g, c| gcd_counted(g, c.unsigned_abs(), &mut 0));
            if content > 1 {
                let content = i128::try_from(content).map_err(|_| Error::ArithmeticLimit)?;
                for x in &mut rest {
                    *x /= content;
                }
            }
        }
        for x in &mut rest {
            *x = sub(0, *x)?;
        }
        out.push(std::mem::replace(&mut next, rest));
    }
    Ok(out)
}
/// A chain with the same distinct roots as the monic input, including at
/// rational endpoints where the original law and its derivative both vanish.
pub(crate) fn squarefree_chain(law: Vec<i128>) -> Result<Vec<Vec<i128>>, Error> {
    let seq = chain(law)?;
    let common = &seq[seq.len() - 1];
    if common.len() == 1 {
        return Ok(seq);
    }
    // A monic integer polynomial's monic gcd with its derivative has
    // integral coefficients (Gauss). Remove its content and sign together.
    let lead = common[common.len() - 1];
    let monic = common
        .iter()
        .map(|&c| super::div(c, lead))
        .collect::<Result<Vec<_>, _>>()?;
    chain(super::div_rem(&seq[0], &monic)?.0)
}

/// Sign variations of a chain at n/d for d > 0, and toward ±∞ at (±1, 0).
/// From a to b > a they drop by the number of distinct real roots of the
/// chain's first element in (a, b], provided its last vanishes at neither.
pub(crate) fn variations(chain: &[Vec<i128>], n: i128, d: i128) -> Result<usize, Error> {
    variations_by(chain, |p| Ok(at(p, n, d)?.signum()))
}

/// The signs can also come from a rational with a multi-word evaluation.
pub(crate) fn variations_by(
    chain: &[Vec<i128>],
    mut sign: impl FnMut(&[i128]) -> Result<i128, Error>,
) -> Result<usize, Error> {
    let (mut count, mut last) = (0, 0);
    for p in chain {
        let sign = sign(p)?;
        if sign != 0 {
            count += usize::from(sign == -last);
            last = sign;
        }
    }
    Ok(count)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn between(p: &[i128], from: (i128, i128), to: (i128, i128)) -> usize {
        let chain = chain(p.to_vec()).unwrap();
        let [a, b] = [from, to].map(|(n, d)| variations(&chain, n, d).unwrap());
        a - b
    }

    #[test]
    fn only_real_roots_are_counted_and_an_endpoint_root_belongs_below() {
        // (x − 1)(x − 3)((x − 5)² + 1): the pair lies right of both roots.
        let p = [78, -134, 69, -14, 1];
        for (from, roots) in [
            ((-1, 0), 2),
            ((0, 1), 2),
            ((1, 1), 1),
            ((5, 2), 1),
            ((3, 1), 0),
            ((9, 2), 0),
            ((5, 1), 0),
            ((6, 1), 0),
        ] {
            assert_eq!(between(&p, from, (1, 0)), roots, "{from:?}");
        }
        assert_eq!(between(&p, (1, 2), (1, 1)), 1);
        assert_eq!(between(&p, (1, 1), (5, 2)), 0);
        // Reflection x ↦ −x: the same count read from the other end.
        assert_eq!(between(&[78, 134, 69, 14, 1], (-1, 0), (-1, 1)), 2);
    }

    #[test]
    fn a_repeated_root_is_counted_once_and_ends_the_chain() {
        // (x − 1)²(x − 3)(x² + 1).
        let p = [-3, 7, -8, 8, -5, 1];
        let chain = chain(p.to_vec()).unwrap();
        let common = chain.last().unwrap();
        assert_eq!((common.len(), at(common, 1, 1)), (2, Ok(0)));
        assert_eq!(between(&p, (0, 1), (1, 0)), 2);
        assert_eq!(between(&p, (2, 1), (1, 0)), 1);
        assert_eq!(between(&[1, 0, 1], (-1, 0), (1, 0)), 0);
    }
}
