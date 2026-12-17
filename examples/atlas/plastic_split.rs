//! Ordinary Wilson coordinates over Q(s), s² = disc(X³ − X − 1).
use super::{Even, wilson_products, zorn};
use std::array::from_fn;

const DISC: i64 = 4 - 27;
type Oct = [Even; 2]; // a + s b

fn axis(i: usize) -> Even {
    from_fn(|j| i64::from(i == j))
}

fn scale(x: Oct, n: i64) -> Oct {
    x.map(|row| row.map(|a| n * a))
}

fn times_s([a, b]: Oct) -> Oct {
    [b.map(|x| DISC * x), a]
}

fn mul([a, b]: Oct, [c, d]: Oct) -> Oct {
    let mut out = [[0; 8]; 2];
    wilson_products(|i, j, k, sign| {
        out[0][k] += sign * (a[i] * c[j] + DISC * b[i] * d[j]);
        out[1][k] += sign * (a[i] * d[j] + b[i] * c[j]);
    });
    out
}

#[test]
fn plastic_root_volume_splits_unity_and_the_associator_returns_to_rationals() {
    let h = [0, 0, 0, 3, 0, 3, 2, 1];
    let zero = [0; 8];
    // Clear the common denominator 2s. For volume ±s, 2s E = s ± h.
    let double_s = |x| scale(times_s(x), 2);
    for sign in [1, -1] {
        let e = [h.map(|x| sign * x), axis(0)];
        let f = [h.map(|x| -sign * x), axis(0)];
        let upper = [1, 2, 4].map(|i| scale(mul(e, [axis(i), zero]), -1));
        let lower = [1, 2, 4].map(|i| mul(f, [axis(i), zero]));
        let basis = [
            e, upper[0], upper[1], upper[2], lower[0], lower[1], lower[2], f,
        ];
        for (i, &x) in basis.iter().enumerate() {
            for (j, &y) in basis.iter().enumerate() {
                let z = zorn(&axis(i), &axis(j));
                let image =
                    from_fn(|r| from_fn(|k| z.iter().zip(&basis).map(|(n, b)| n * b[r][k]).sum()));
                assert_eq!(mul(x, y), double_s(image), "axes {i}, {j}");
            }
        }

        // Check all coefficients of the trilinear identity V [U(x),U(y),U(z)]
        // = −det[x,y,z] h. The root columns have determinant V in any order.
        let target = double_s(double_s(double_s([h, zero])));
        for (i, &x) in upper.iter().enumerate() {
            for (j, &y) in upper.iter().enumerate() {
                for (k, &z) in upper.iter().enumerate() {
                    let (l, r) = (mul(mul(x, y), z), mul(x, mul(y, z)));
                    let diff = from_fn(|a| from_fn(|b| l[a][b] - r[a][b]));
                    let det = if i == j || j == k || k == i {
                        0
                    } else if (i + 1) % 3 == j {
                        1
                    } else {
                        -1
                    };
                    assert_eq!(scale(times_s(diff), sign), scale(target, -det));
                }
            }
        }
    }
    // Omit the last unit: the norm drops to 22, so the same scalar fails.
    let mut wrong = [h, axis(0)];
    wrong[0][7] = 0;
    assert_ne!(mul(wrong, wrong), double_s(wrong));
}
