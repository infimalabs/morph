//! Two reciprocal quartics, using the same half-open window and common zoom.

use super::{Frame, SCALE, embedding};
use crate::{determinant_in_place, experimental::polynomial::multiplication_matrix};
use std::{collections::BTreeMap, vec::Vec};

pub(super) struct Law {
    pub name: &'static str,
    coefficients: [i128; 5],
    // Floors at the contracting real root, as in spiral.md, Two Salem windows.
    powers: [i128; 3],
}

pub(super) const LAWS: [Law; 2] = [
    Law {
        name: "Salem-507",
        coefficients: [1, -1, -1, -1, 1],
        powers: [
            702_013_348_935_600_525_707_190,
            407_653_417_676_921_611_090_977,
            236_721_009_928_999_816_863_137,
        ],
    },
    Law {
        name: "Salem-275",
        coefficients: [1, -3, 3, -3, 1],
        powers: [
            561_319_506_480_045_165_529_058,
            260_627_726_898_445_918_530_112,
            121_012_740_950_711_463_263_072,
        ],
    },
];

impl Law {
    pub(super) fn frame(&self) -> Frame {
        let b = self.powers[0] as f64 / SCALE as f64;
        let s = b.recip();
        let re = (-(self.coefficients[3] as f64) - s - b) / 2.;
        embedding::<3>(self.powers, s, re, (1. - re * re).sqrt())
    }

    /// Is P(t)P(1/t) = 1? Reduce the symmetric product on 1 and
    /// u = t + 1/t, where u² = a u + b by the reciprocal law.
    pub(super) fn on_circle(&self, address: [i64; 4]) -> bool {
        let a = -self.coefficients[3];
        let b = 2 - self.coefficients[2];
        let p = address.map(i128::from);
        let corr = |d: usize| (0..4 - d).map(|j| p[j] * p[j + d]).sum::<i128>();
        let constant = corr(0) + (b - 2) * corr(2) + a * b * corr(3);
        let linear = corr(1) + a * corr(2) + (a * a + b - 3) * corr(3);
        constant == 1 && linear == 0
    }
}

#[test]
fn both_units_take_the_inner_dots_back_into_the_window() {
    for law in LAWS {
        let frame = law.frame();
        let [_, a, b, c, _] = law.coefficients;
        let matrix = |p: &[i128]| multiplication_matrix(&law.coefficients, p).unwrap();
        let disc = determinant_in_place(&mut matrix(&[a, 2 * b, 3 * c, 4])).unwrap();
        assert!((4. * frame.det.powi(2) + disc as f64).abs() < 1e-10);
        let dots = super::through_window::<3>(4096, law.frame()).unwrap();
        let by_address: BTreeMap<_, _> = dots.iter().map(|d| (d.coefficients, d.place)).collect();
        let [x, y, s] = frame.columns[0];
        // Multiplication by t and t(1-t), respectively, in all three shown coordinates.
        for (p, [re, im, h]) in [
            ([0, 1, 0], [x, y, s]),
            (
                [0, 1, -1],
                [x - x * x + y * y, y - 2. * x * y, s * (1. - s)],
            ),
        ] {
            let mut m = matrix(&p);
            for d in &dots[..64] {
                let address = core::array::from_fn(|j| {
                    let row = m[j].iter().zip(d.coefficients);
                    i64::try_from(row.map(|(a, b)| a * i128::from(b)).sum::<i128>()).unwrap()
                });
                let [u, v, w] = d.place;
                let expected = [re * u - im * v, im * u + re * v, h * w];
                for (got, want) in by_address[&address].into_iter().zip(expected) {
                    assert!((got - want).abs() < 1e-13);
                }
            }
            assert_eq!(determinant_in_place(&mut m).unwrap().abs(), 1);
        }
    }
}

#[test]
fn a_whole_lap_preserves_the_null_cone_but_not_shell_density() {
    use crate::polynomial::{stride, sum};
    use core::array::from_fn;

    for law in LAWS {
        let [x, y, s] = law.frame().columns[0];
        let b = s.recip();
        for sign in [1, -1] {
            let f = sum(&law.coefficients, &[-sign, 1]).unwrap();
            let power: [i128; 5] = from_fn(|i| -stride(&f, i).unwrap()[4]);
            let gram: [[i128; 5]; 5] = from_fn(|i| from_fn(|j| power[i.abs_diff(j)]));
            // Multiplication by 1/t in the whole basis, from f(t)/t = 0.
            let inverse = f[1..].iter().map(|v| -v / f[0]).collect::<Vec<_>>();
            let m = multiplication_matrix(&f, &inverse).unwrap();
            let inner = |u: [i128; 5], v: [i128; 5]| {
                (0..5)
                    .map(|i| u[i] * (0..5).map(|j| gram[i][j] * v[j]).sum::<i128>())
                    .sum::<i128>()
            };
            for (i, row) in gram.iter().enumerate() {
                for (j, &entry) in row.iter().enumerate() {
                    assert_eq!(inner(from_fn(|k| m[k][i]), from_fn(|k| m[k][j])), entry);
                }
            }
            let mut p = if law.coefficients[1] == -3 && sign == 1 {
                [0, 1, 1, 3, -3]
            } else {
                [0, 1, 3, 1, -3]
            };
            let radius = |p: [i128; 5]| {
                let (mut re, mut im, mut axis, mut origin) = (0., 0., 0., 0.);
                for k in p.into_iter().rev() {
                    (re, im) = (x * re - y * im + k as f64, y * re + x * im);
                    axis = sign as f64 * axis + k as f64;
                    origin = b * origin + k as f64;
                }
                (2. * (re * re + im * im) + axis * axis).sqrt() / origin.abs()
            };
            let start = radius(p);
            for step in 0..=8 {
                assert_eq!(inner(p, p), 0);
                let ratio = radius(p) / start;
                assert!((ratio * s.powi(step) - 1.).abs() < 1e-10);
                if sign == 1 && matches!(step, 1 | 4 | 8) {
                    std::println!(
                        "{} {step} laps: radius {ratio:.9}, density {:.4}",
                        law.name,
                        ratio.powi(-3)
                    );
                }
                p = from_fn(|i| (0..5).map(|j| m[i][j] * p[j]).sum());
            }
        }
    }
}
