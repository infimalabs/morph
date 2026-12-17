//! Keep the E8-to-U attachment in lab coordinates while remounting the inner lap.
use super::super::{det, dot, product};
use super::{Poly, apply, cartan, coxeter_element, split_lap};

fn matrix(n: usize, f: impl Fn(usize, usize) -> i128) -> Vec<Poly> {
    (0..n).map(|i| (0..n).map(|j| f(i, j)).collect()).collect()
}
fn scaled(x: &[i128], s: i128) -> Poly {
    x.iter().map(|v| s * v).collect()
}

#[test]
fn fixed_boundary_distinguishes_mount_from_coordinates() {
    let g = cartan(8);
    let inner = coxeter_element(&g);
    let eye = matrix(10, |i, j| i128::from(i == j));
    let f = matrix(10, |i, j| {
        if i < 8 && j < 8 {
            inner[i][j]
        } else {
            eye[i][j]
        }
    });
    // F^-1 reverses the ordered simple reflections. C=F B defines one fixed B.
    let mut inv = eye.clone();
    for i in 0..8 {
        let row: Poly = (0..10)
            .map(|j| (0..8).map(|k| g[i][k] * inv[k][j]).sum())
            .collect();
        for (a, b) in inv[i].iter_mut().zip(row) {
            *a -= b;
        }
    }
    assert_eq!(product(&f, &inv), eye);
    let c = split_lap(&coxeter_element(&cartan(10)));
    let b = product(&inv, &c);
    assert_eq!(product(&f, &b), c);
    let form = |x: &[i128]| dot(&x[..8], &apply(&g, &x[..8])) - 2 * x[8] * x[9];
    for s in [1_i128, -1, 3] {
        // Scale the signed normal to α6 by s, fix its Cartan-orthogonal complement.
        let d = matrix(10, |i, j| {
            eye[i][j]
                + if i == 6 && j < 8 {
                    (s - 1) / 2 * g[6][j]
                } else {
                    0
                }
        });
        let den = s.abs(); // integer numerator of den D^-1
        let back = matrix(10, |i, j| {
            den * eye[i][j]
                + if i == 6 && j < 8 {
                    (den / s - den) / 2 * g[6][j]
                } else {
                    0
                }
        });
        assert_eq!(det(d.clone()), s);
        assert_eq!(
            product(&back, &d),
            eye.iter().map(|r| scaled(r, den)).collect::<Vec<_>>()
        );
        let chart = product(&d, &product(&c, &back));
        let physical = product(&product(&d, &product(&f, &back)), &b);
        let norm = form(&apply(&d, &eye[6]));
        assert_eq!(norm, 2 * s * s);
        for seed in [0, 5, 6] {
            let mut original = eye[seed].clone();
            let mut relabel = apply(&d, &original);
            let mut mounted = relabel.clone();
            let mut divisor = 1;
            for t in 0..=5 {
                assert_eq!(apply(&back, &relabel), scaled(&original, den * divisor)); // all outputs transported back
                if t == 1 {
                    let expected = match seed {
                        0 => 0,
                        5 => (1 - s) / 2,
                        6 => s,
                        _ => unreachable!(),
                    };
                    assert_eq!(mounted[8..], [divisor * expected, 0]);
                    println!(
                        "normal scale {s}, α{seed}, first lab boundary ({expected},0), transported control ({},{}); internal numerator {:?} / {divisor}",
                        original[8],
                        original[9],
                        &mounted[..8]
                    );
                }
                if s.abs() == 1 {
                    assert_eq!(form(&mounted), 2);
                } // reflection preserves the integral form
                if t < 5 {
                    original = apply(&c, &original);
                    relabel = apply(&chart, &relabel);
                    mounted = apply(&physical, &mounted);
                    divisor *= den;
                }
            }
        }
    }
}
