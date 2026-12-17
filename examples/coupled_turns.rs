//! A conserved sum of wrapping clock positions with a growing signed difference on the lift.
//! `cargo run --features experimental --example coupled_turns`
use std::array;

// Last column of the companion of (x−1)p. All other columns shift one clock right.
const GOLDEN: [i64; 3] = [-1, 0, 2];
const PLASTIC: [i64; 4] = [-1, 0, 1, 1];
const SUPERGOLDEN: [i64; 4] = [-1, 1, -1, 2];

fn beat<const N: usize>(c: &[i64; N], x: [u64; N]) -> [u64; N] {
    let last = x[N - 1];
    array::from_fn(|i| {
        let shifted = if i == 0 { 0 } else { x[i - 1] };
        shifted.wrapping_add(last.wrapping_mul(c[i] as u64))
    })
}

#[cfg(test)]
fn undo<const N: usize>(c: &[i64; N], y: [u64; N]) -> [u64; N] {
    let last = y[0].wrapping_neg(); // c[0] = −1
    array::from_fn(|i| {
        if i + 1 == N {
            last
        } else {
            y[i + 1].wrapping_sub(last.wrapping_mul(c[i + 1] as u64))
        }
    })
}

// Subtract two actual clock runs. Below the cutoff, each new component has
// magnitude < 3·2^60, so the signed difference is also its unique integer lift.
fn nudge<const N: usize>(c: &[i64; N]) -> (f64, [f64; N]) {
    let mut x = array::from_fn(|i| morph::turn::golden(i as u64 + 1));
    let mut y = x;
    y[0] = y[0].wrapping_add(1);
    let mut peak = 1_u64;
    loop {
        x = beat(c, x);
        y = beat(c, y);
        let delta: [i64; N] = array::from_fn(|i| y[i].wrapping_sub(x[i]) as i64);
        let next = delta.iter().map(|x| x.unsigned_abs()).max().unwrap();
        if next >= 1 << 60 {
            assert!(next < 1 << 62);
            let magnitude: f64 = delta.iter().map(|x| x.unsigned_abs() as f64).sum();
            return (
                next as f64 / peak as f64,
                delta.map(|x| x as f64 / magnitude),
            );
        }
        peak = next;
    }
}

fn main() {
    fn report<const N: usize>(name: &str, c: &[i64; N]) {
        let (ratio, shares) = nudge(c);
        println!(
            "{name}: peak ratio {ratio:.10}, signed shares of absolute displacement {shares:.10?}"
        );
    }
    report("golden", &GOLDEN);
    report("plastic", &PLASTIC);
    report("supergolden", &SUPERGOLDEN);
}

#[cfg(test)]
mod tests {
    use super::*;
    use morph::experimental::cartan::{characteristic, determinant};

    fn check<const N: usize>(c: [i64; N], law: &[i64], lambda: f64) {
        // Construct the matrix of the implemented beat, not a second companion.
        let columns: [[u64; N]; N] =
            array::from_fn(|j| beat(&c, array::from_fn(|i| u64::from(i == j))));
        let matrix: Vec<Vec<_>> = (0..N)
            .map(|i| columns.iter().map(|col| col[i] as i64).collect())
            .collect();
        assert_eq!(characteristic(&matrix).unwrap(), law);
        assert_eq!(determinant(&matrix).unwrap().abs(), 1);
        for (j, column) in columns.iter().enumerate() {
            assert_eq!(column.iter().map(|&x| x as i64).sum::<i64>(), 1);
            assert_ne!(column[(j + 1) % N], 0); // directed cycle visits every clock
        }

        let mut seed = 0x9e37_79b9_7f4a_7c15_u64;
        let sum = |x: &[u64; N]| x.iter().copied().fold(0, u64::wrapping_add);
        for _ in 0..64 {
            let start = array::from_fn(|_| {
                seed ^= seed << 13;
                seed ^= seed >> 7;
                seed ^= seed << 17;
                seed
            });
            let total = sum(&start);
            let mut x = start;
            for _ in 0..10_000 {
                x = beat(&c, x);
                assert_eq!(sum(&x), total);
            }
            for _ in 0..10_000 {
                x = undo(&c, x);
            }
            assert_eq!(x, start);
        }

        // Right eigenvector from the bottom row up, with final component 1.
        let mut v = [1.0; N];
        for i in (1..N).rev() {
            v[i - 1] = lambda * v[i] - c[i] as f64;
        }
        assert!((lambda * v[0] - c[0] as f64).abs() < 1e-12);
        let norm: f64 = v.iter().map(|x| x.abs()).sum();
        let (ratio, shares) = nudge(&c);
        assert!((ratio - lambda).abs() < 1e-6);
        for (actual, expected) in shares.into_iter().zip(v) {
            assert!((actual - expected / norm).abs() < 1e-9);
        }
    }

    #[test]
    fn golden() {
        check(GOLDEN, &[1, 0, -2, 1], 1.618033988749895);
    }
    #[test]
    fn plastic() {
        check(PLASTIC, &[1, 0, -1, -1, 1], 1.324717957244746);
    }
    #[test]
    fn supergolden() {
        check(SUPERGOLDEN, &[1, -1, 1, -2, 1], 1.465571231876768);
    }
}
