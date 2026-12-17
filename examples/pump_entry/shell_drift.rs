use super::{
    super::{cartan, coxeter_element},
    d16_edge,
};
use std::array::from_fn;

#[test]
fn golden_shell_and_signed_lags_are_exact_reference_invariants() {
    let g = cartan(8);
    let c = coxeter_element(&g);
    let apply = |m: &[Vec<i128>], x: &[i128; 8]| -> [i128; 8] {
        from_fn(|i| m[i].iter().zip(x).map(|(a, b)| a * b).sum())
    };
    for seed in 0..8 {
        let mut x = from_fn(|i| i128::from(i == seed));
        let orbit: [[i128; 8]; 30] = from_fn(|_| {
            let last = x;
            x = apply(&c, &x);
            last
        });
        assert_eq!(x, orbit[0]);
        // K²+K−I equals the five-term orbit sum for C⁶.
        for (i, _) in orbit[0].iter().enumerate() {
            assert_eq!((0..5).map(|t| orbit[6 * t][i]).sum::<i128>(), 0);
        }
        let read = |s: usize, conjugate: bool, reverse: bool| {
            let gx = apply(&g, &orbit[s]);
            let lag = |t: usize| {
                gx.iter()
                    .zip(orbit[(s + t) % 30])
                    .map(|(a, b)| a * b)
                    .sum::<i128>()
            };
            let n = lag(0);
            let h = if conjugate { 12 } else { 6 };
            let l = lag(h) + lag(30 - h);
            let step = if reverse { 29 } else { 1 };
            // Signed lags encode all four oriented plane areas by a sine transform.
            let odd: [i128; 30] = from_fn(|t| lag(step + t) - lag(step + 30 - t));
            (n, 2 * l + n, odd)
        };
        let (n, bias, odd) = read(0, false, false);
        assert!(odd.iter().any(|&v| v != 0));
        for s in 0..30 {
            for conjugate in [false, true] {
                for reverse in [false, true] {
                    let (m, b, areas) = read(s, conjugate, reverse);
                    assert_eq!((m, b), (n, if conjugate { -bias } else { bias }));
                    assert_eq!(areas, odd.map(|a| if reverse { -a } else { a }));
                }
            }
        }
    }
    // Frobenius norm squared in the orthonormal signed-permutation frame.
    let mut residual = 0;
    for i in 0..16 {
        let (mut j, mut sign) = (i, 1);
        let mut column = [0; 16];
        for t in 0..30 {
            if t % 6 == 0 {
                column[j] += sign;
            }
            let (next, f) = d16_edge(j);
            j = next;
            sign *= f;
        }
        residual += column.iter().map(|v| v * v).sum::<i32>();
    }
    assert_eq!(residual, 100);
}

#[test]
fn calibrated_drift_against_energy() {
    let angles = [1., 7., 11., 13.].map(|m| std::f64::consts::TAU * m / 30.);
    // Two orthonormal copies of the four real planes, block-major; no claim
    // of an integral identification with the D16 signed-permutation frame.
    let read = |x: &[f64; 16]| {
        let e: [f64; 4] = from_fn(|k| {
            [0, 8]
                .into_iter()
                .map(|b| x[b + 2 * k].powi(2) + x[b + 2 * k + 1].powi(2))
                .sum()
        });
        let total = e.iter().sum::<f64>();
        [
            (e[0] + e[2]) / total,
            e[0] * angles[0].sin(),
            e[1] * angles[1].sin(),
            e[2] * angles[2].sin(),
            e[3] * angles[3].sin(),
            total,
        ]
    };
    let mut x = [0.; 16];
    x[0] = 1.;
    x[3] = 1.;
    let baseline = read(&x);
    let mut y = x;
    for (i, chunk) in y.chunks_exact_mut(2).enumerate() {
        let (s, c) = angles[i % 4].sin_cos();
        let (a, b) = (chunk[0], chunk[1]);
        chunk[0] = c * a - s * b;
        chunk[1] = s * a + c * b;
    }
    let mut rng = 2026_u32;
    let mut direction = [0.; 16];
    for d in &mut direction[..8] {
        for &v in &x[..8] {
            rng = rng.wrapping_mul(1664525).wrapping_add(1013904223);
            *d += if rng >> 31 == 0 { -v } else { v };
        }
    }
    let rates = [
        -0.312440154,
        -0.172909085,
        0.415823382,
        0.,
        0.,
        -0.413532910,
    ];
    for eps in [1e-4, 1e-6] {
        let plus = read(&from_fn(|i| y[i] + eps * direction[i]));
        let minus = read(&from_fn(|i| y[i] - eps * direction[i]));
        for j in 0..6 {
            assert!(((plus[j] - minus[j]) / (2. * eps) - rates[j]).abs() < 2e-7);
        }
    }
    let mut other = [0.; 16];
    for (i, v) in x.into_iter().enumerate() {
        let (j, s) = d16_edge(i);
        other[j] = f64::from(s) * v;
    }
    let after = read(&other);
    let delta = [0.5, 0., -angles[1].sin(), angles[2].sin(), 0., 0.];
    for j in 0..6 {
        assert!((after[j] - baseline[j] - delta[j]).abs() < 1e-14);
    }
}
