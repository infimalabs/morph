//! Exact phase controls and the first square/cylinder disagreements.

use super::super::{PLASTIC, SEVEN, steps};
use super::order::LAWS;
use super::{POWERS, discriminant, shares};
use crate::experimental::bend::Chart;
use crate::experimental::fill::crowded;
use crate::experimental::polynomial::MAX_DEGREE;
use crate::experimental::rank::{InferError, infer, next_word};
use crate::experimental::stream::Chain;
use std::vec::Vec;

fn phases<T: Copy>([a, b, c]: [T; 3], sub: impl Fn(T, T) -> T) -> [[T; 2]; 2] {
    [[sub(a, c), sub(b, c)], [sub(a, b), sub(c, b)]]
}

// Coefficients on 1, ω, where ω² = −1 − ω.
fn eisenstein([a, b]: [i64; 2], [c, d]: [i64; 2]) -> [i64; 2] {
    [a * c - b * d, a * d + b * c - b * d]
}

#[test]
fn three_phase_cubes_obey_the_resolvent() {
    // Each identity has degree at most six in each rest. Interpolation on
    // seven values per axis checks the polynomial, including repeated rests.
    for n in 0i64..7 * 7 * 7 {
        let [a, b, c] = [n % 7, n / 7 % 7, n / 49];
        let [g, h] = phases([a, b, c], |x, y| x - y);
        let (s, p) = (a + b + c, a * b + b * c + c * a);
        assert_eq!(eisenstein(g, h), [s * s - 3 * p, 0]);
        let [[x, y], [u, v]] = [g, h].map(|z| eisenstein(eisenstein(z, z), z));
        assert_eq!(
            [x + u, y + v],
            [2 * s.pow(3) - 9 * s * p + 27 * a * b * c, 0]
        );
        assert_eq!(
            eisenstein([x - u, y - v], [x - u, y - v]),
            [-27 * ((a - b) * (b - c) * (c - a)).pow(2), 0],
        );
    }
}

type Cubic = [i64; 3];

fn product([r, q, p]: Cubic, a: Cubic, b: Cubic) -> Cubic {
    let mut coefficients = [0; 5];
    for (i, a) in a.into_iter().enumerate() {
        for (j, b) in b.into_iter().enumerate() {
            coefficients[i + j] += a * b;
        }
    }
    for i in [4, 3] {
        let top = coefficients[i];
        coefficients[i - 1] -= p * top;
        coefficients[i - 2] -= q * top;
        coefficients[i - 3] -= r * top;
    }
    [coefficients[0], coefficients[1], coefficients[2]]
}

#[test]
fn sevens_cube_is_eisenstein_but_plastics_is_not() {
    let next = |x| {
        let [a, b, c] = product(SEVEN, x, x);
        [a - 2, b, c]
    };
    let t = [0, 1, 0];
    let [g, _] = phases([t, next(t), next(next(t))], |a, b| {
        core::array::from_fn(|i| a[i] - b[i])
    });
    let mul = |[a, b]: [Cubic; 2], [c, d]: [Cubic; 2]| {
        let [ac, bd, ad, bc] = [(a, c), (b, d), (a, d), (b, c)].map(|(x, y)| product(SEVEN, x, y));
        [
            core::array::from_fn(|i| ac[i] - bd[i]),
            core::array::from_fn(|i| ad[i] + bc[i] - bd[i]),
        ]
    };
    // These are power coordinates in t for the coefficients of 1 and ω.
    assert_eq!(mul(mul(g, g), g), [[14, 0, 0], [21, 0, 0]]);
    let [a, b] = [2i64, 3i64];
    assert_eq!(a * a - a * b + b * b, 7);

    let [r, q, p] = PLASTIC;
    let sum = -2 * p.pow(3) + 9 * p * q - 27 * r;
    let product = (p * p - 3 * q).pow(3);
    assert_eq!((sum, product), (27, 27));
    let delta = sum * sum - 4 * product;
    assert_eq!(delta, -27 * discriminant(PLASTIC));
    // Both roots are real irrational; the real Eisenstein integers are integers.
    assert!(delta > 0 && delta.isqrt().pow(2) != delta);
}

#[test]
fn a_heptagon_gap_needs_its_power_column() {
    let steps = steps(SEVEN);
    let gaps: Vec<i64> = (1i64..1 << 20)
        .filter(|&q| {
            let squared: u128 = steps
                .map(|s| u128::from(s.wrapping_mul(q as u64).cast_signed().unsigned_abs()).pow(2))
                .into_iter()
                .sum();
            squared <= u128::MAX / (q as u128 + 1)
        })
        .collect();
    assert_eq!(gaps.len(), 48);
    let mut blind = Chain::new(MAX_DEGREE, 0).unwrap();
    for &gap in &gaps {
        blind.push(gap);
        assert_eq!(blind.forecast(), None);
    }
    assert_eq!(
        infer(&gaps, MAX_DEGREE).err(),
        Some(InferError::NoRecurrence)
    );

    // The actual column t^−1, exponents 3..=9 of 1+t, in powers of α=1/t.
    // Compare each unit against the measured lift, not just its gap length.
    let times = |x, y| product([-1, -1, 2], x, y);
    let advance = |x| times(x, [0, 2, 1]);
    let mut unit = (0..3).fold([0, 1, 0], |x, _| advance(x));
    let signed = core::array::from_fn::<_, 7, _>(|_| {
        let q = unit[2].abs();
        assert!(gaps.binary_search(&q).is_ok());
        let [p, r] = steps.map(|step| ((q as u128 * u128::from(step) + (1 << 63)) >> 64) as i64);
        let lift = [r + 2 * p - q, p + 2 * q, q];
        assert_eq!(unit, lift.map(|x| x * unit[2].signum()));
        let word = unit[2];
        unit = advance(unit);
        word
    });
    let law = infer(&signed[..6], 3).unwrap().law;
    assert_eq!(law, [1, -1, -2, 1]);
    assert_eq!(next_word(&law, &signed[..6]), Some(signed[6]));
}

#[test]
fn exchanging_turns_reflects_the_square_not_the_cylinder() {
    for (_, law) in LAWS {
        let dealt = shares(law, POWERS, 16);
        for chart in [Chart::Square, Chart::Cylinder] {
            let mut changed = false;
            for (i, &[x, y, _]) in dealt.iter().enumerate() {
                let a = chart.place(&[x, y]).unwrap();
                let flipped = chart.place(&[y, x]).unwrap();
                for &[u, v, _] in &dealt[..i] {
                    let b = chart.place(&[u, v]).unwrap();
                    let other = chart.place(&[v, u]).unwrap();
                    let d = |p: [f64; 3], q: [f64; 3]| {
                        (0..3).map(|k| (p[k] - q[k]).powi(2)).sum::<f64>()
                    };
                    changed |= (d(a, b) - d(flipped, other)).abs() > 1e-12;
                }
            }
            assert_eq!(changed, matches!(chart, Chart::Cylinder));
        }
    }
}

#[test]
fn a_chord_crowds_before_the_cylinder_surface_does() {
    let dealt = shares(PLASTIC, POWERS, 3);
    let sites: Vec<_> = dealt
        .iter()
        .map(|&[x, y, _]| Chart::Cylinder.place(&[x, y]).unwrap())
        .collect();
    for (count, expected) in [(2, &[false, false][..]), (3, &[true, false, true][..])] {
        let reach = 1.5 / (count as f64).sqrt();
        assert_eq!(crowded(&sites[..count], reach), expected);
        for (i, &[x, y, _]) in dealt[..count].iter().enumerate() {
            for &[u, v, _] in &dealt[..i] {
                let turn = (x - u).abs();
                assert!(2. * turn.min(1. - turn).hypot(y - v) >= reach);
            }
        }
    }
}
