//! Signed pairings before each native lap, on E8^k plus the two null coordinates.

use super::*;

const MARKS: [i64; 9] = [6, 3, 4, 2, 5, 4, 3, 2, 1];

// Lift w to the first affine null root and f to w plus the shared wall.
fn lift(k: usize, column: usize) -> Vec<i64> {
    let mut state = vec![0; 9 * k + 1];
    if column < 8 * k {
        state[9 * (column / 8) + column % 8] = 1;
    } else {
        state[..9].copy_from_slice(&MARKS);
        state[9 * k] = i64::from(column == 8 * k);
    }
    state
}

fn pairing(ends: &Cartan, node: usize, state: &[i64]) -> i64 {
    ends.rows()[node]
        .iter()
        .zip(state)
        .map(|(a, x)| a * x)
        .sum()
}

#[test]
fn unforced_tip_reconstruction_uses_each_nodes_mark() {
    let ends = Cartan::affine_e8_ends(1).unwrap();
    for col in 0..8 {
        let mut x = lift(1, col);
        let [h, a, b, d, l4, l5, l6, t]: [i64; 8] = x[..8].try_into().unwrap();
        ends.lap(&mut x).unwrap();
        // The formal tip is w − θ. Project before reading the positive block.
        let positive: [i64; 8] = core::array::from_fn(|j| x[j] - MARKS[j] * x[8]);
        assert_eq!(
            positive,
            [
                2 * h - a - d - 6 * t,
                h - a - 3 * t,
                h - d - 4 * t,
                b - d - 2 * t,
                h - 5 * t,
                l4 - 4 * t,
                l5 - 3 * t,
                l6 - 2 * t,
            ],
            "basis {col}"
        );
    }
}

#[test]
fn each_tip_has_the_reciprocal_plastic_numerator() {
    // D = (x²−1) Φ₃ Φ₅ in ascending order.
    let d = [-1, -2, -2, -1, 0, 1, 2, 2, 1];
    for k in 1..=3 {
        let ends = Cartan::affine_e8_ends(k).unwrap();
        for col in 0..8 * k + 2 {
            let mut x = lift(k, col);
            let mut u = [0; 9];
            let mut tips = vec![[0; 9]; k];
            for (t, pole) in u.iter_mut().enumerate() {
                *pole = x[9 * k];
                for (i, y) in tips.iter_mut().enumerate() {
                    y[t] = pairing(&ends, 9 * i + 8, &x);
                }
                ends.lap(&mut x).unwrap();
            }
            let sum = tips.iter().map(|y| y[0]).sum::<i64>();
            assert_eq!(u[2] - u[0] + k as i64 * (u[0] - u[1]), -sum);
            for y in tips {
                let residual = d.iter().zip(y).map(|(a, b)| a * b).sum::<i64>();
                assert_eq!(residual, u[0] - u[2] - u[3]);
            }
        }
    }
}

#[test]
fn the_tenth_tip_makes_any_wall_time_usable() {
    for (k, index) in [(1, 1), (2, 1), (3, 11)] {
        let ends = Cartan::affine_e8_ends(k).unwrap();
        let n = 8 * k + 2;
        let mut rows = vec![vec![0; n]; n];
        let mut walls = vec![vec![0; n]; 16];
        for col in 0..n {
            let mut x = lift(k, col);
            for (t, wall) in walls.iter_mut().enumerate() {
                wall[col] = pairing(&ends, 9 * k, &x);
                if t < 8 {
                    for i in 0..k {
                        rows[k * t + i][col] = pairing(&ends, 9 * i + 8, &x);
                    }
                } else if t < 10 {
                    rows[8 * k + t - 8][col] = pairing(&ends, 8, &x);
                }
                ends.lap(&mut x).unwrap();
            }
        }
        // The first 8k rows have a unit minor. Adding one ninth tip and
        // wall zero gives another, so the ninth tip alone raises rank by one.
        assert_eq!(determinant(&rows).unwrap().abs(), index);
        let mut initial = 0;
        for (t, wall) in walls.into_iter().enumerate() {
            rows[n - 1] = wall;
            let minor = determinant(&rows).unwrap();
            if t == 0 {
                initial = minor;
                assert_eq!(initial.abs(), 1);
            }
            let predicted = initial * (k as i64 - 1).pow(t as u32);
            if t <= 9 {
                assert_eq!(minor, predicted);
            }
            // Even beyond the short schedule the two minors are coprime.
            assert_eq!((minor - predicted) % index, 0);
        }
        rows.truncate(n - 2);
        for row in &mut rows {
            row.truncate(n - 2);
        }
        assert_eq!(determinant(&rows).unwrap().abs(), 1);
    }
}

#[test]
fn an_invisible_state_doubles_modulo_eleven() {
    let ends = Cartan::affine_e8_ends(3).unwrap();
    // u = 1, v = 2. Lift all three copies of w in the first block.
    let mut x = vec![0; ends.rank()];
    for end in x[..27].chunks_exact_mut(9) {
        end[..8].copy_from_slice(&[-5, 1, -2, 6, -4, -3, -2, -1]);
    }
    for (a, mark) in x.iter_mut().zip(MARKS) {
        *a += 3 * mark;
    }
    x[27] = 1;
    for start in [0, 9, 18] {
        let local = core::array::from_fn(|i| pairing(&ends, start + i, &x));
        assert_eq!(local, [-5, 7, -5, 14, 0, 0, 0, 0, 0]);
    }
    assert_eq!(pairing(&ends, 27, &x), -1);
    let mut next = x.clone();
    ends.lap(&mut next).unwrap();
    // Test equality in the quotient: null-root differences pair to zero.
    for node in 0..ends.rank() {
        let difference = pairing(&ends, node, &next) - 2 * pairing(&ends, node, &x);
        assert_eq!(difference % 11, 0);
    }
}
