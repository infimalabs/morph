//! Exact coefficient and sign certificates for two-sided Pisot ladders.
use morph::experimental::star::StarLadder;
use morph::experimental::unit_law::{Growth, read};
use morph::polynomial::{FactorOrder, exact_quotient, factor_order};

const GOLDEN: &[i128] = &[-1, -1, 1];
const PLASTIC: &[i128] = &[-1, -1, 0, 1];
const SUPERGOLDEN: &[i128] = &[-1, 0, -1, 1];
const SUPERSILVER: &[i128] = &[-1, 0, -2, 1];
const UNITY: &[i128] = &[-1, 1];
const SECOND_TURN: &[i128] = &[1, 1];
const FIRST_TAIL: &[i128] = &[-1, 0, 1];
const THIN_TAIL: &[i128] = &[1];

fn delay_close(base: &[i128], n: usize, tail: &[i128], sign: i128) -> Vec<i128> {
    let mut law = vec![0; n + base.len()];
    law[n..].copy_from_slice(base);
    for (c, &t) in law.iter_mut().zip(tail) {
        *c += sign * t;
    }
    law
}

// Numerator of p(a/b) with denominator b^degree.
fn at(p: &[i128], a: i128, b: i128) -> i128 {
    let mut scale = 1;
    p.iter().rev().fold(0, |value, &c| {
        let next = value * a + c * scale;
        scale *= b;
        next
    })
}

// Coefficient at frequency k of |p(e^{it})|².
fn norm_coeff(p: &[i128], k: usize) -> i128 {
    p.iter().zip(p.iter().skip(k)).map(|(a, b)| a * b).sum()
}

#[test]
fn golden_pisot_ladders_have_one_exterior_root_and_ordered_rungs() {
    for (left, right) in [(-1, 0), (1, 2)] {
        assert!(at(GOLDEN, left, 1) * at(GOLDEN, right, 1) < 0);
    }
    // Thus x^n Q has one exterior root. For x²−1 the modulus gap squared
    // is 1; for 1 it is 4 sin²(t), with equality only at ±1.
    let norm = |tail, k| norm_coeff(GOLDEN, k) - norm_coeff(tail, k);
    for (tail, gap) in [(FIRST_TAIL, [1, 0, 0]), (THIN_TAIL, [2, 0, -1])] {
        assert_eq!(std::array::from_fn(|k| norm(tail, k)), gap);
        for sign in [-1, 1] {
            for n in 1..=40 {
                let p = delay_close(GOLDEN, n, tail, sign);
                // With possible unit roots confined to ±1, remove them exactly.
                let FactorOrder::Finite {
                    order: plus,
                    cofactor,
                } = factor_order(&p, UNITY).unwrap()
                else {
                    unreachable!()
                };
                let FactorOrder::Finite {
                    order: minus,
                    cofactor,
                } = factor_order(&cofactor, SECOND_TURN).unwrap()
                else {
                    unreachable!()
                };
                if tail == THIN_TAIL {
                    assert_eq!(
                        plus,
                        usize::from(sign == 1) + usize::from(sign == 1 && n == 1)
                    );
                    assert_eq!(minus, usize::from(sign == if n % 2 == 0 { -1 } else { 1 }));
                } else {
                    assert_eq!((plus, minus), (0, 0));
                }
                if tail == THIN_TAIL && sign == 1 && n == 1 {
                    assert_eq!(cofactor, [1]);
                    continue;
                }
                // Rouché (with t↑1 for the weak case) bounds the exterior
                // count by one. The sign change proves it is exactly one,
                // positive and simple; no boundary roots remain.
                assert_eq!(at(&cofactor, 1, 1).signum(), -1);
                assert!(at(&cofactor, 3, 1) > 0);
                if n == 1 {
                    assert!(at(&cofactor, 9, 4) > 0);
                }
                assert_eq!(cofactor[0].abs(), 1);
                let next = delay_close(GOLDEN, n + 1, tail, sign);
                // At r_n>1, F_(n+1)(r_n)=(1-r_n) sign H(r_n).
                // H(r_n)>0, so + increases to φ and − decreases to φ.
                for (j, &c) in next.iter().enumerate() {
                    let delayed = j.checked_sub(1).map_or(0, |k| p[k]);
                    let h = tail.get(j).copied().unwrap_or(0);
                    let previous = j
                        .checked_sub(1)
                        .and_then(|k| tail.get(k))
                        .copied()
                        .unwrap_or(0);
                    assert_eq!(c - delayed, sign * (h - previous));
                }
            }
        }
    }
    assert_eq!(delay_close(GOLDEN, 1, FIRST_TAIL, 1), PLASTIC);
}

#[test]
fn golden_pisot_ladders_locate_the_ten_smallest_and_exclude_supersilver() {
    // The low-root catalog is ordered by the positive roots, not degree.
    let exceptional = [-1, 1, -1, 0, 1, -2, 1];
    type Ladder<'a> = (&'a [i128], &'a [(&'a [i128], usize)]);
    let catalog: [Ladder<'_>; 10] = [
        (PLASTIC, &[(FIRST_TAIL, 1), (THIN_TAIL, 2)]),
        (&[-1, 0, 0, -1, 1], &[(FIRST_TAIL, 2)]),
        (&[-1, 0, 1, -1, -1, 1], &[(FIRST_TAIL, 3)]),
        (SUPERGOLDEN, &[(THIN_TAIL, 3)]),
        (&[-1, 0, 1, 0, -1, -1, 1], &[(FIRST_TAIL, 4)]),
        (&[-1, -1, -1, -1, 0, 1], &[(THIN_TAIL, 4)]),
        (&[-1, 0, 1, 0, 0, -1, -1, 1], &[(FIRST_TAIL, 5)]),
        (&exceptional, &[]),
        (&[-1, 0, -1, 0, -1, 1], &[(THIN_TAIL, 5)]),
        (&[-1, 0, 1, 0, 0, 0, -1, -1, 1], &[(FIRST_TAIL, 6)]),
    ];
    for (law, expected) in catalog {
        assert_eq!(
            read(&law.iter().map(|&c| c as i64).collect::<Vec<_>>())
                .unwrap()
                .residual,
            Growth::Pisot
        );
        assert!(at(law, 8, 5) > 0);
        let mut actual = Vec::new();
        for tail in [FIRST_TAIL, THIN_TAIL] {
            // The eighth growing rung already exceeds every catalog root;
            // monotonicity excludes every later rung without a search cutoff.
            assert!(at(&delay_close(GOLDEN, 8, tail, 1), 8, 5) < 0);
            for n in 1..8 {
                if exact_quotient(&delay_close(GOLDEN, n, tail, 1), law)
                    .unwrap()
                    .is_some()
                {
                    actual.push((tail, n));
                }
            }
        }
        assert_eq!(actual, expected, "{law:?}");
    }
    assert!(at(SUPERSILVER, 2, 1) < 0);
    assert!(at(&delay_close(GOLDEN, 2, FIRST_TAIL, -1), 2, 1) > 0);
    assert!(at(&delay_close(GOLDEN, 1, THIN_TAIL, -1), 2, 1) > 0);
    assert!(
        exact_quotient(&delay_close(GOLDEN, 1, FIRST_TAIL, -1), SUPERSILVER)
            .unwrap()
            .is_none()
    );
}

#[test]
fn golden_pisot_ladders_classify_every_short_star_endpoint() {
    let cases: [(u32, u32, &[i128], &[i128]); 9] = [
        (2, 3, PLASTIC, &[1]),
        (2, 4, SUPERGOLDEN, SECOND_TURN),
        (2, 5, &[-1, -1, -1, -1, 0, 1], &[1]),
        (3, 3, GOLDEN, &[1, 1, 1]),
        (3, 4, &[-1, -2, -2, -1, 0, 1], &[1]),
        (3, 5, &[-1, -2, -2, -2, -1, 0, 1], &[1]),
        (4, 4, &[-1, -1, -1, 1], &[1, 1, 1, 1]),
        (4, 5, &[-1, -2, -3, -3, -2, -1, 0, 1], &[1]),
        (5, 5, &[-1, -1, -1, -1, 1], &[1, 1, 1, 1, 1]),
    ];
    assert!(StarLadder::new(1, 1).is_none()); // D stays finite: the radius is 1.
    for (p, q, residual, turns) in cases {
        let ladder = StarLadder::new(p - 1, q - 1).unwrap();
        let full: Vec<i128> = ladder.limit_law().into_iter().map(i128::from).collect();
        if turns.len() > 1 {
            assert_eq!(exact_quotient(&full, turns).unwrap().unwrap(), residual);
        } else {
            assert_eq!(full, residual);
        }
        let residual: Vec<i64> = residual.iter().map(|&c| c as i64).collect();
        let classified = read(&residual).unwrap();
        assert!(classified.turns.is_empty());
        assert_eq!(classified.residual, Growth::Pisot);
        let limit = ladder.limit();
        let early = ladder.stretch(16).unwrap();
        let late = ladder.stretch(32).unwrap();
        assert!(1.0 < early && early < late && late <= limit + 1e-13 && limit < 2.0);
    }
}

#[test]
fn pisot_limits_above_two_have_two_sided_ladders() {
    for m in 2..=8 {
        let p = delay_close(&[-2, 1], m, &[1], -1);
        let tail = delay_close(&[1], m - 1, &[1], 1);
        let gap_factor = delay_close(UNITY, m, UNITY, 1);
        // |P|²−|tail|² = |(z−1)(z^m+1)|². Equality is possible
        // only at roots of unity, never at a conjugate of a root >2.
        for k in 0..p.len() {
            assert_eq!(
                norm_coeff(&p, k) - norm_coeff(&tail, k),
                norm_coeff(&gap_factor, k)
            );
        }
        assert!(at(&p, 2, 1) < 0 && at(&p, 3, 1) > 0);
        for n in m..=40 {
            for sign in [-1, 1] {
                let rung = delay_close(&p, n, &tail, sign);
                assert!(at(&rung, 2, 1) < 0 && at(&rung, 3, 1) > 0);
                // At the exterior root, P = −sign * tail / x^n; tail
                // is positive there. The two signs straddle P's root.
                let next = delay_close(&p, n + 1, &tail, sign);
                for (k, (&a, &b)) in next[1..].iter().zip(&rung).enumerate() {
                    let h = |j| tail.get(j).copied().unwrap_or(0);
                    assert_eq!(a - b, sign * (h(k + 1) - h(k)));
                }
                assert_eq!(next[0], sign * tail[0]);
            }
        }
    }
}
