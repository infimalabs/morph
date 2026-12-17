use super::*;
use crate::polynomial::{self, div, divide, gcd_counted, monic, mul, product, sub};

// Pre-promotion, full-stride oracle. Keep its checked intermediate refusals:
// only successful evaluations are an independent expectation for alias.
fn old(g: &[i128], k: usize) -> Result<Option<Vec<i128>>, Error> {
    let g = monic(g)?;
    if k == 0 {
        return Ok((g.len() > 2).then(|| vec![-1, 1]));
    }
    let roots = radical(&g)?;
    let mut merged = if roots.len() > 2 {
        let image = stride(&roots, k)?;
        radical(&common_factor(&image, &derivative(&image)?)?)?
    } else {
        vec![1]
    };
    if k > 1 && g.starts_with(&[0, 0]) {
        merged = product(&merged, &[0, 1])?;
    }
    Ok((merged.len() > 1).then_some(merged))
}

#[test]
fn alias_agrees_with_every_successful_small_full_stride() {
    for d in 1..=4 {
        for mut digits in 0..5usize.pow(d) {
            let mut law = (0..d)
                .map(|_| {
                    let c = (digits % 5) as i128 - 2;
                    digits /= 5;
                    c
                })
                .collect::<Vec<_>>();
            law.push(1);
            for _ in 0..2 {
                for k in 0..=24 {
                    if let Ok(expected) = old(&law, k) {
                        assert_eq!(alias(&law, k), Ok(expected), "g={law:?}, k={k}");
                    }
                }
                for c in &mut law {
                    *c = -*c;
                }
            }
        }
    }
}

#[test]
fn alias_discards_unmerged_growth_and_keeps_the_signed_word_boundary() {
    for g in [&[-1, -1, 1][..], &[-1, -1, 0, 1]] {
        assert_eq!(alias(g, 1_000_000), Ok(None));
    }
    for k in [60, 600] {
        assert_eq!(alias(&[-1, 0, 0, 0, -1, 1], k), Ok(Some(vec![-1, 1])));
    }
    assert_eq!(alias(&[1, 1, -2, -1, 1], 60), Ok(Some(vec![-1, 1])));
    assert_eq!(alias(&[-2, 0, 1], 254), Ok(Some(vec![i128::MIN, 1])));
    assert_eq!(alias(&[i128::MIN, 0, 1], 2), Ok(Some(vec![i128::MIN, 1])));
    assert_eq!(alias(&[i128::MIN, 0, -1], 2), Err(Error::ArithmeticLimit));
    assert_eq!(alias(&[i128::MIN, 0, -1], 3), Ok(None));
}

#[test]
fn reductions_that_merge_extra_roots_do_not_certify_a_collision() {
    for root in [65_537 + 1, 65_537 - 1] {
        assert_eq!(alias(&[root, -root - 1, 1], 2), Ok(None));
    }
}

fn derivative(p: &[i128]) -> Result<Vec<i128>, Error> {
    (1..p.len()).map(|i| mul(i as i128, p[i])).collect()
}

fn primitive(mut p: Vec<i128>) -> Result<Vec<i128>, Error> {
    trim(&mut p);
    let content = p
        .iter()
        .fold(0, |c, &x| gcd_counted(c, x.unsigned_abs(), &mut 0));
    if content == 0 {
        return Ok(p);
    }
    let content = i128::try_from(content).map_err(|_| Error::ArithmeticLimit)?;
    let unit = if p.last().is_some_and(|&x| x < 0) {
        -content
    } else {
        content
    };
    p.iter().map(|&x| div(x, unit)).collect()
}
// `lead(b)^e a mod b` for a nonzero trimmed `b`, kept integral.
fn pseudo_remainder(mut a: Vec<i128>, b: &[i128]) -> Result<Vec<i128>, Error> {
    let degree = b.len() - 1;
    while a.len() > degree {
        let top = a[a.len() - 1];
        let shift = a.len() - b.len();
        for x in &mut a {
            *x = mul(*x, b[degree])?;
        }
        for (slot, &c) in a[shift..].iter_mut().zip(b) {
            *slot = sub(*slot, mul(top, c)?)?;
        }
        trim(&mut a);
    }
    Ok(a)
}

// The greatest common divisor over Q, primitive with a positive leading
// coefficient; empty only when both inputs are zero.
fn common_factor(a: &[i128], b: &[i128]) -> Result<Vec<i128>, Error> {
    let (mut a, mut b) = (primitive(a.to_vec())?, primitive(b.to_vec())?);
    if a.len() < b.len() {
        std::mem::swap(&mut a, &mut b);
    }
    while !b.is_empty() {
        let rest = primitive(pseudo_remainder(a, &b)?)?;
        a = std::mem::replace(&mut b, rest);
    }
    Ok(a)
}

// The product of the distinct irreducible factors of a monic `p`. A
// primitive divisor of a monic integer polynomial is monic (Gauss).
fn radical(p: &[i128]) -> Result<Vec<i128>, Error> {
    let repeated = common_factor(p, &derivative(p)?)?;
    if repeated.len() < 2 {
        return Ok(p.to_vec());
    }
    let mut quotient = Vec::new();
    divide(p, &repeated, &mut quotient)?;
    Ok(quotient)
}
#[test]
fn alias_names_the_modes_a_longer_clock_merges() {
    // x^5 - x^4 - 1 = (x^2 - x + 1)(x^3 - x - 1).
    let rank_five = [-1, 0, 0, 0, -1, 1];
    let merged: Vec<_> = (0..=6).map(|k| alias(&rank_five, k)).collect();
    assert_eq!(
        merged,
        [
            Ok(Some(vec![-1, 1])),
            Ok(None),
            Ok(None),
            Ok(Some(vec![1, 1])),
            Ok(None),
            Ok(None),
            Ok(Some(vec![-1, 1])),
        ]
    );
    assert_eq!(alias(&[1, 0, 1], 2), Ok(Some(vec![1, 1])));
    assert_eq!(alias(&[1, 0, 1], 3), Ok(None));
    assert_eq!(alias(&[1, 0, 0, 0, 1], 2), Ok(Some(vec![1, 0, 1])));
    // Each block of (x - 1)(x + 1)(x^2 - x - 1) keeps the two-tick clock;
    // the joint law does not.
    assert_eq!(alias(&[1, 1, -2, -1, 1], 2), Ok(Some(vec![-1, 1])));
    for block in [&[-1, 1][..], &[1, 1], &[-1, -1, 1]] {
        assert_eq!(alias(block, 2), Ok(None));
    }
    assert_eq!(alias(&[-1, -1, 1], 0), Ok(Some(vec![-1, 1])));
    assert_eq!(alias(&[1, 1], 0), Ok(None));
}

#[test]
fn alias_separates_repeated_nonzero_and_zero_roots() {
    // The stride of (x + 1)^2 is (x - 1)^2, yet x^k still generates.
    assert_eq!(stride(&[1, 2, 1], 2), Ok(vec![1, -2, 1]));
    for k in 1..=6 {
        assert_eq!(alias(&[1, 2, 1], k), Ok(None));
    }
    assert_eq!(alias(&[0, 0, 1], 1), Ok(None));
    assert_eq!(alias(&[0, 0, 1], 2), Ok(Some(vec![0, 1])));
    assert_eq!(alias(&[0, 0, 1, 1], 2), Ok(Some(vec![0, 1])));
    assert_eq!(alias(&[0, 1], 3), Ok(None));
    assert_eq!(alias(&[1, 0, 2], 2), Err(Error::InvalidFactor));
}

#[test]
fn alias_strides_only_distinct_roots_and_refuses_exhaustion() {
    assert_eq!(
        stride(&[-2, 1], 200),
        Err(polynomial::Error::ArithmeticLimit)
    );
    assert_eq!(alias(&[-2, 1], 200), Ok(None));
    assert_eq!(alias(&[4, -4, 1], 200), Ok(None));
    assert_eq!(alias(&[0, 0, 1], 200), Ok(Some(vec![0, 1])));
    // The roots ±√3 merge at every even clock; 3^100 does not fit in i128.
    assert_eq!(alias(&[-3, 0, 1], 2), Ok(Some(vec![-3, 1])));
    assert_eq!(alias(&[-3, 0, 1], 200), Err(Error::ArithmeticLimit));
}

#[test]
fn alias_certifies_collisions_where_they_occur_not_at_every_small_factor() {
    // The Φ6 roots of x^5 - x^4 - 1 have a quotient of order three: they
    // meet at -1 on tick three and at +1 on tick six. The first three clocks
    // are multiples of six, so their merged image is x - 1; the third holds
    // every prime power with φ ≤ 20, well past the screen's φ ≤ 6 at degree 5.
    let rank_five = [-1, 0, 0, 0, -1, 1];
    let golden_pair = [1, 1, -2, -1, 1];
    let cases = [
        (&rank_five[..], 907_200u64),
        (&rank_five, 21_621_600),
        (&rank_five, 32 * 27 * 25 * 7 * 11 * 13 * 17 * 19),
        (&golden_pair, 1 << 63),
    ];
    for (g, k) in cases {
        let Ok(k) = usize::try_from(k) else { continue };
        assert_eq!(alias(g, k), Ok(Some(vec![-1, 1])), "g={g:?}, k={k}");
    }
}
