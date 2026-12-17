//! Real coordinates on one (2,2) eigen-block, not a lattice basis.
use super::{characteristic, mul};

type Matrix = [[i64; 2]; 2];

fn times(a: Matrix, b: Matrix) -> Matrix {
    std::array::from_fn(|i| std::array::from_fn(|j| a[i][0] * b[0][j] + a[i][1] * b[1][j]))
}

#[test]
fn distinguish_the_two_quarter_turns_and_the_two_equal_boosts() {
    let chart = |x, y, t, u| [[x + t, y + u], [u - y, x - t]];
    let quarter = [[0, -1], [1, 0]];
    // Basis vectors check the linear maps; mixed vectors exercise the
    // determinant's cross terms, including on a nonzero null vector.
    for [x, y, t, u] in [
        [1, 0, 0, 0],
        [0, 1, 0, 0],
        [0, 0, 1, 0],
        [0, 0, 0, 1],
        [3, -4, -5, 0],
        [-3, 2, 1, 4],
    ] {
        let m = chart(x, y, t, u);
        let [[a, b], [c, d]] = m;
        assert_eq!(a * d - b * c, x * x + y * y - t * t - u * u);
        assert_eq!(times(m, quarter), chart(y, -x, u, -t));
        assert_eq!(times(quarter, m), chart(y, -x, -u, t));
        // At s=2, 4 cosh(log s)=5 and 4 sinh(log s)=3.
        assert_eq!(
            times([[8, 0], [0, 2]], m),
            chart(5 * x + 3 * t, 5 * y + 3 * u, 3 * x + 5 * t, 3 * y + 5 * u)
        );
    }
}

#[test]
fn each_row_turns_on_its_own_eigenvalue_circle() {
    // Ten times the composite: clear 2 from diag(2,1/2) and 5 from
    // the (3,4,5) rotation. Build the action on the four matrix units.
    let mut op = vec![vec![0; 4]; 4];
    for j in 0..4 {
        let mut unit = [[0; 2]; 2];
        unit[j / 2][j % 2] = 1;
        let image = times(times([[4, 0], [0, 1]], unit), [[3, -4], [4, 3]]);
        for (row, entry) in op.iter_mut().zip(image.into_iter().flatten()) {
            row[j] = i128::from(entry);
        }
    }
    // Roots 12±16i and 3±4i: dividing by 10 gives moduli 2, 1/2
    // and arguments ±atan2(4,3) on both circles.
    assert_eq!(characteristic(&op), mul(&[400, -24, 1], &[25, -6, 1]));
}

/// The only possible orders of z/conj(z) in the residual field divide two.
/// A simple root modulo an odd prime p embeds the field in Q_p, whose roots
/// of unity have order dividing p−1. The gcd is a certificate, not a search
/// cutoff on the number of laps.
pub(super) fn assert_open_turn(residual: &[i128], m: usize) {
    let mut bound = 0;
    for p in (3..=101_i128).step_by(2) {
        if (3..)
            .step_by(2)
            .take_while(|d| d * d <= p)
            .any(|d| p % d == 0)
        {
            continue;
        }
        let simple_root = (1..p).any(|x| {
            let (mut value, mut slope) = (0, 0);
            for &c in residual.iter().rev() {
                slope = (slope * x + value) % p;
                value = (value * x + c) % p;
            }
            value == 0 && slope != 0
        });
        if simple_root {
            bound = super::gcd(bound, p - 1);
            if bound == 2 {
                break;
            }
        }
    }
    assert_eq!(bound, 2, "rung {m}: prime witnesses insufficient");
    // Order one would mean a real expanding root. Order two would put both
    // z and −z in the even-degree irreducible residual, forcing it to be even.
    assert!(
        residual.iter().skip(1).step_by(2).any(|&c| c != 0),
        "rung {m}"
    );
}

/// Approximation only. Work at the contracting root so high powers stay
/// small; its reciprocal conjugate has the same bearing and expands.
pub(super) fn measured_half_turn(law: &[i128]) -> f64 {
    let mut z = (-0.66, 0.56);
    for _ in 0..16 {
        let (mut v, mut d) = ((0.0, 0.0), (0.0, 0.0));
        for &c in law.iter().rev() {
            let dz = super::times(d, z);
            d = (dz.0 + v.0, dz.1 + v.1);
            let vz = super::times(v, z);
            v = (vz.0 + c as f64, vz.1);
        }
        if v.0.hypot(v.1) < 1e-14 {
            assert!(z.1 > 0.0 && z.0.hypot(z.1) < 0.999);
            return z.1.atan2(z.0) / std::f64::consts::PI;
        }
        let norm = d.0 * d.0 + d.1 * d.1;
        z.0 -= (v.0 * d.0 + v.1 * d.1) / norm;
        z.1 -= (v.1 * d.0 - v.0 * d.1) / norm;
    }
    panic!("contracting root did not converge");
}
