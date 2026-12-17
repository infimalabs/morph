//! Exact predicates for a supplied multiset, not a search over all multisets.
use super::denominators::{ROOT_UNIT, SHARE_UNIT, connector_room};
use super::splits::quartic_law;
use morph::experimental::star::Reading;

type Term = ([i128; 4], i128);

fn power(mut a: u128, mut n: u64, p: u128) -> u128 {
    let mut r = 1;
    while n != 0 {
        if n & 1 != 0 {
            r = r * a % p;
        }
        a = a * a % p;
        n >>= 1;
    }
    r
}

// Deterministic strong probable-prime test on u64 (Sinclair's seven bases).
fn prime(n: u64) -> bool {
    if n < 3 || n.is_multiple_of(2) {
        return n == 2;
    }
    let s = (n - 1).trailing_zeros();
    let p = u128::from(n);
    [2, 325, 9375, 28178, 450775, 9780504, 1795265022_u64]
        .into_iter()
        .all(|a| {
            if a.is_multiple_of(n) {
                return true;
            }
            let mut x = power(u128::from(a % n), (n - 1) >> s, p);
            if x == 1 || x == p - 1 {
                return true;
            }
            (1..s).any(|_| {
                x = x * x % p;
                x == p - 1
            })
        })
}

// Check sum a_i/d_i = t. Each pair is used once (repeat a term for copies).
// No modular inverse: a prime may divide one or more denominators.
fn equal(pairs: &[(i128, i128)], t: i128) -> bool {
    let bits = |v: u128| u128::BITS - v.leading_zeros();
    let mut bound = bits(t.unsigned_abs());
    let mut denominator_bits = 0;
    for &(a, d) in pairs {
        assert!(d > 0);
        bound = bound.max(bits(a.unsigned_abs()));
        denominator_bits += bits(d as u128);
    }
    bound += denominator_bits + bits(pairs.len() as u128 + 1);
    let mut candidate = (1_u64 << 61) - 1;
    for _ in 0..bound.div_ceil(60) {
        while !prime(candidate) {
            candidate -= 2;
        }
        assert!(candidate > 1_u64 << 60);
        let p = i128::from(candidate);
        let (mut num, mut den) = (0, 1);
        for &(a, d) in pairs {
            num = (num * (d % p) + a.rem_euclid(p) * den) % p;
            den = den * (d % p) % p;
        }
        if num != t.rem_euclid(p) * den % p {
            return false;
        }
        candidate -= 2;
    }
    true
}

pub(super) fn integral(terms: &[Term]) -> bool {
    // Whole parts do not affect integrality. Outward round each fractional part
    // in units of 1/32; fewer than 32 terms leave at most one possible integer.
    assert!(terms.len() < 32);
    (0..4).all(|i| {
        let mut lo = 0_u32;
        let pairs: Vec<_> = terms
            .iter()
            .map(|(x, d)| {
                let r = x[i].rem_euclid(*d);
                let (mut rem, d_u) = (r as u128, *d as u128);
                let mut bin = 0;
                for _ in 0..5 {
                    rem *= 2;
                    bin *= 2;
                    if rem >= d_u {
                        rem -= d_u;
                        bin += 1;
                    }
                }
                lo += bin;
                (r, *d)
            })
            .collect();
        let t = lo.div_ceil(32);
        equal(&pairs, i128::from(t))
    })
}

pub(super) fn center(terms: &[Term], leaves: i128) -> bool {
    assert!(leaves >= 0);
    [-leaves, 1, 0, 0].into_iter().enumerate().all(|(i, t)| {
        equal(
            &terms.iter().map(|(x, d)| (x[i], *d)).collect::<Vec<_>>(),
            t,
        )
    })
}

// Outward lower bound on SHARE_UNIT * R. Prune only a certified excess.
// Existing menu generation certifies positive pivots separately.
pub(super) fn lower_weight(branch: &[usize], shares: &[[i128; 2]]) -> Option<i128> {
    let sum: i128 = branch.iter().map(|&e| shares[e][0]).sum();
    (sum < SHARE_UNIT).then(|| SHARE_UNIT * SHARE_UNIT / (SHARE_UNIT - sum))
}

#[test]
fn connector_sums_are_certified_without_forming_a_common_denominator() {
    assert!(!prime(341550071728321));
    let mut terms = Vec::new();
    for d in [
        6273115951, 3327317737, 3800408483, 1000000007, 1000000009, 998244353, 2147483647,
    ] {
        terms.push(([1, -1, 2, -3], d));
        terms.push(([-1, 1, -2, 3], d));
    }
    terms.push(([-3, 1, 0, 0], 1));
    assert!(integral(&terms) && center(&terms, 3));
    terms[0].0[3] += 1;
    assert!(!integral(&terms) && !center(&terms, 3));
    // Agreement modulo the first prime is not a certificate.
    assert!(!equal(&[((1_i128 << 61) - 1, 1)], 0));

    let term = |h: &[i128], branch: &[usize]| -> Term {
        let c = Reading::simple_connector(branch)
            .unwrap()
            .coordinates(h)
            .unwrap()
            .unwrap();
        let mut x = [0; 4];
        x[..c.numerator.len()].copy_from_slice(&c.numerator);
        (x, c.scale)
    };
    for ((a, b, c), good, bad) in [
        ((18, 52, 17), vec![4, 4, 14], vec![0, 1, 2]),
        ((18, 46, 17), vec![2, 2, 2, 2, 13, 13], vec![0, 8, 9]),
        ((17, 24, 10), vec![3, 3, 6, 6], vec![0, 13, 14]),
    ] {
        let h = quartic_law(a, b, c);
        let (lo, shares) = connector_room(&h);
        let w = lower_weight(&good, &shares).unwrap();
        assert!(w * ROOT_UNIT < lo * SHARE_UNIT);
        assert!(16 * w * ROOT_UNIT > (lo + 1) * SHARE_UNIT);
        assert!(integral(&[term(&h, &good)]));
        assert!(!integral(&[term(&h, &bad)]));
        assert!(!center(&[term(&h, &good)], 0));
    }
    // Two bare center leaves and three single-hub connectors with 0,1,2 leaves.
    let h = [19, -49, 38, -11, 1];
    let terms = [0, 1, 2].map(|e| term(&h, &[e]));
    assert!(center(&terms, 2) && integral(&terms));
    assert!(!center(&terms, 1));
}
