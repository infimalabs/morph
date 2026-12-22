//! Material strips: independent reciprocal-series, real-wall and normal-distance checks.
use super::Complex;
use std::f64::consts::{FRAC_PI_2, PI, TAU};

const C: Complex = Complex(0.0, 0.77);
const B: f64 = 0.01;
const ONE: Complex = Complex(1.0, 0.0);

fn reciprocal(n: i32, drive: Complex) -> Complex {
    let mut previous = Complex::default();
    let mut current = ONE;
    let product = C * C - drive * (B * B);
    for _ in 0..n {
        (previous, current) = (current, C * current * 2.0 - product * previous);
    }
    current
}

// Recover an unordered pair from the first two series coefficients. Use the
// previous *pole*, not a continuous square-root convention, to carry the label.
fn poles(drive: Complex) -> [Complex; 2] {
    let sum = reciprocal(1, drive);
    let gap = reciprocal(2, drive) - sum * sum * 0.75;
    let root = Complex::unit(gap.1.atan2(gap.0) / 2.0) * gap.power().sqrt().sqrt();
    [sum * 0.5 + root, sum * 0.5 - root].map(|lambda| {
        let log = Complex((4.0 * lambda.power()).ln() / 2.0, lambda.1.atan2(lambda.0));
        ONE * 2.0 + log * 3.0_f64.ln().recip()
    })
}

#[test]
fn unordered_return_exchanges_the_two_simple_poles() {
    let [start, other] = poles(ONE);
    let mut carried = start;
    for j in 1..=16 {
        let [a, b] = poles(Complex::unit(TAU * f64::from(j) / 16.0));
        let da = (a - carried).power();
        let db = (b - carried).power();
        assert!(da.min(db) * 4.0 < da.max(db));
        carried = if da < db { a } else { b };
    }
    assert!((carried - other).power() < 1e-24);
    assert!((carried - start).power() > 1e-4);

    // At t=π the alternative drive 1+exp(it) vanishes exactly.
    let [a, b] = poles(Complex::default());
    assert_eq!(a, b);
    let mut power = ONE;
    for n in 1..=8 {
        power = power * C;
        assert!((reciprocal(n, Complex::default()) - power * f64::from(n + 1)).power() < 1e-26);
    }
}

fn check_walls(n: i32, time: f64) {
    let scale = 0.9_f64.powi(2 * n);
    let n4 = f64::from(n).powi(4);
    let mut coefficient =
        Complex::unit(FRAC_PI_2 * f64::from(n % 4)) * (f64::from(n + 1) * C.1.powi(n));
    let mut series = coefficient;
    let mut remaining = scale + 2.0 * coefficient.0;
    let mut slope_budget = 12.5 * n4 * scale;
    let (mut variance, mut slope) = (0.0, 0.0);
    for j in 1..=n / 2 {
        // Consecutive odd binomials, times (b/c)². The upper mode is
        // represented by its real cosine and sine amplitudes in that order.
        let k = 2 * j;
        let ratio = f64::from((n + 2 - k) * (n + 1 - k)) / f64::from(k * (k + 1));
        coefficient = coefficient * (-ratio * (B / C.1).powi(2));
        let shift = Complex::unit(f64::from(j) * time);
        series = series + coefficient * shift;
        let d = 2.0 * coefficient.0.hypot(coefficient.1);
        if d == 0.0 {
            break;
        }
        let frequency_sq = f64::from(n * j).powi(2);
        remaining -= d;
        slope_budget -= frequency_sq * d;
        let lower = ONE * d.sqrt();
        let upper = coefficient * (-2.0 / d.sqrt()) * shift;
        variance += (upper - lower).power() / 2.0;
        slope += frequency_sq * (upper.power() + lower.power()) / 2.0;
    }
    let high = (slope_budget / n4 - 9.0 * remaining) / 7.0;
    for (multiple, weight) in [(3, remaining - high), (4, high)] {
        assert!(weight > 0.0);
        let amplitude = (2.0 * weight).sqrt();
        variance += amplitude.powi(2) / 2.0;
        slope += (f64::from(multiple * n * n) * amplitude).powi(2) / 2.0;
    }
    let expected = reciprocal(n, Complex::unit(time));
    assert!((series - expected).power().sqrt() < 1e-12 * scale);
    assert!((variance - scale - 2.0 * expected.0).abs() < 3e-12 * scale);
    assert!((slope / n4 - 12.5 * scale).abs() < 1e-12 * scale);
}

#[test]
fn shifting_real_walls_realizes_the_reciprocal_series() {
    for n in [160, 181, 220, 259, 260] {
        for time in [0.0, FRAC_PI_2, PI, TAU] {
            check_walls(n, time);
        }
    }
}

// Height of a wall's parallel front at x, and magnitude of its r derivative.
// The radius is signed: positive from below, negative from above.
fn front(x: f64, radius: f64, epsilon: f64, upper: bool) -> (f64, f64) {
    let mut q = x;
    for _ in 0..10 {
        let (height, slope, second) = if upper {
            let (s, c) = (2.0 * q - 0.46).sin_cos();
            let (u, v) = (3.0 * q).sin_cos();
            let (w, z) = (4.0 * q).sin_cos();
            (
                0.65 * c + 0.31 * u + 0.28 * z,
                -1.3 * s + 0.93 * v - 1.12 * w,
                -2.6 * c - 2.79 * u - 4.48 * z,
            )
        } else {
            let (s, c) = (2.0 * q).sin_cos();
            (c, -2.0 * s, -4.0 * c)
        };
        let p = epsilon * slope;
        let speed = (1.0 + p * p).sqrt();
        let residual = q - x - radius * p / speed;
        if residual.abs() < 2e-15 {
            return (epsilon * height + radius / speed, speed);
        }
        q -= residual / (1.0 - radius * epsilon * second / speed.powi(3));
    }
    panic!("normal foot did not converge");
}

const SIGMA: Complex = Complex(0.393102, 1.417980);

fn raised(x: f64) -> Complex {
    Complex::unit(SIGMA.1 * x.ln()) * x.powf(SIGMA.0)
}

// Divide by the flat moment. At fixed x the density of distances is the
// closing speed of the two fronts until they meet, then zero.
fn normal_moment(epsilon: f64, panels: i32) -> Complex {
    let count = 8 * panels;
    let mut total = Complex::default();
    for i in 0..count {
        let x = TAU * f64::from(i) / f64::from(count);
        let fronts = |r: f64| {
            let (lo, a) = front(x, r, epsilon, false);
            let (hi, b) = front(x, -r, epsilon, true);
            (1.0 + hi - lo, a + b)
        };
        let mut end = 0.5;
        for _ in 0..4 {
            let (width, speed) = fronts(end);
            end += width / speed;
        }
        assert!(fronts(end).0.abs() < 1e-14);
        // Subtract the speed at zero, not the flat speed. The remainder
        // vanishes at least linearly in r before the change r=end*t^6.
        let initial = fronts(0.0).1;
        // Four-point Gauss–Legendre on each panel.
        let mut integral = Complex::default();
        for j in 0..panels {
            for (node, weight) in [
                (0.3399810435848563, 0.6521451548625461),
                (0.8611363115940526, 0.3478548451374539),
            ] {
                for offset in [-node, node] {
                    let t = (f64::from(2 * j + 1) + offset) / f64::from(2 * panels);
                    let u = t.powi(6);
                    let speed = fronts(end * u).1;
                    integral = integral + raised(u) * (weight * (speed - initial) / t);
                }
            }
        }
        let correction = SIGMA * integral * (1.5 / f64::from(panels));
        total = total + raised(2.0 * end) * (ONE * (initial / 2.0) + correction);
    }
    total * f64::from(count).recip()
}

#[test]
fn shortest_distance_requires_the_slope_term() {
    let width =
        (1.0 + 0.65_f64.powi(2) + 0.31_f64.powi(2) + 0.28_f64.powi(2) - 1.3 * 0.46_f64.cos()) / 2.0;
    let slope = (4.0 + 1.3_f64.powi(2) + 0.93_f64.powi(2) + 1.12_f64.powi(2)) / 2.0;
    let mut previous = f64::INFINITY;
    for epsilon in [0.04, 0.02, 0.01, 0.005] {
        let coarse = normal_moment(epsilon, 8);
        let measured = normal_moment(epsilon, 16);
        let vertical = ONE + SIGMA * (SIGMA - ONE) * (0.5 * width * epsilon * epsilon);
        let corrected = vertical + (ONE - SIGMA) * (0.25 * slope * epsilon * epsilon);
        let error = (measured - corrected).power().sqrt();
        assert!((measured - coarse).power().sqrt() < 0.01 * error);
        assert!(error < 0.1 * (measured - vertical).power().sqrt());
        assert!(error < 0.1 * (measured - ONE).power().sqrt());
        assert!(error < 0.2 * previous, "ε={epsilon}: {error} vs {previous}");
        previous = error;
    }
}
