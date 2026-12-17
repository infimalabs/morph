//! A share clock that warps then turns without undoing the warp, `W = B_a R_θ`.
//! Its real trace `2 cosh λ cos(θ/2)` decides whether labels keep cycling
//! about an interior centre or drain into the arc holding a repelling turn.

use super::warp_folds::warp;
use morph::experimental::arc::{ProjectiveWarp, warped_fraction};
use std::f64::consts::{PI, TAU};

/// One tick on the circle (no winding retained): rotate, then warp.
fn tick(w: ProjectiveWarp, turn: f64, u: f64) -> f64 {
    w.turn((u + turn).rem_euclid(1.0)).unwrap().rem_euclid(1.0)
}

/// The trace of `B_a R_θ` in SU(1,1), with `a = tanh(rapidity)` and θ in
/// radians: elliptic below 2 in magnitude, parabolic at 2, hyperbolic above.
fn trace(rapidity: f64, theta: f64) -> f64 {
    2.0 * rapidity.cosh() * (theta / 2.0).cos()
}

/// The θ whose elliptic tick turns by `rho` turns about its centre:
/// `cos(πρ) = cosh λ cos(θ/2)`. Every rapidity reaches every turn.
fn theta_for(rapidity: f64, rho: f64) -> f64 {
    2.0 * ((PI * rho).cos() / rapidity.cosh()).acos()
}

/// The interior fixed point of an elliptic tick, `r (sin θ/2, cos θ/2)` with
/// `a r² − 2 sin(θ/2) r + a = 0` and `|r| < 1`.
fn centre(rapidity: f64, theta: f64) -> (f64, f64) {
    let a = rapidity.tanh();
    let (s, c) = (theta / 2.0).sin_cos();
    let r = a / (s + s.signum() * (s * s - a * a).sqrt());
    (r * s, r * c)
}

/// A circle fixed point of a hyperbolic tick in turns, for either sign of the
/// root `r = (sin(θ/2) ± i√(a² − sin²(θ/2)))/a`.
fn circle_fixed(rapidity: f64, theta: f64, sign: f64) -> f64 {
    let a = rapidity.tanh();
    let (s, c) = (theta / 2.0).sin_cos();
    let (re, im) = (s / a, sign * (a * a - s * s).max(0.0).sqrt() / a);
    // (s + i c)(re + i im)
    (s * im + c * re).atan2(s * re - c * im).rem_euclid(TAU) / TAU
}

/// The stretch of one tick at turn `u`: `(1 − a²)/(1 + 2a cos(θ + 2πu) + a²)`.
fn slope(rapidity: f64, theta: f64, u: f64) -> f64 {
    let a = rapidity.tanh();
    (1.0 - a * a) / (1.0 + 2.0 * a * (theta + TAU * u).cos() + a * a)
}

/// The attracting and the repelling turn of a hyperbolic tick.
fn ends(rapidity: f64, theta: f64) -> [f64; 2] {
    let mut ends = [1.0, -1.0].map(|sign| circle_fixed(rapidity, theta, sign));
    ends.sort_by(|&u, &v| slope(rapidity, theta, u).total_cmp(&slope(rapidity, theta, v)));
    ends
}

/// The contraction per tick at the attracting turn of a hyperbolic tick,
/// `e^(−ℓ)` with `cosh(ℓ/2) = cosh λ |cos(θ/2)|`.
fn contraction(rapidity: f64, theta: f64) -> f64 {
    let half = trace(rapidity, theta).abs() / 2.0;
    (half - (half * half - 1.0).sqrt()).powi(2)
}

/// Harmonic measure of the arc `[start, start + width)` seen from `p`: the
/// width of its image under the disk automorphism carrying `p` to 0.
fn harmonic(p: (f64, f64), start: f64, width: f64) -> f64 {
    let gamma = p.1.atan2(p.0) / TAU;
    warped_fraction(-p.0.hypot(p.1), start - gamma, width).unwrap()
}

/// The sharp least and greatest share over all phases of an elliptic tick
/// centred at `p`, for an arc of harmonic measure `omega`.
fn sharp(p: (f64, f64), omega: f64) -> [f64; 2] {
    let r = p.0.hypot(p.1);
    let k = (1.0 + r) / (1.0 - r);
    let t = (PI * omega / 2.0).tan();
    [(t / k).atan() * 2.0 / PI, (t * k).atan() * 2.0 / PI]
}

/// Shares of the arc `[start, start + width)` over ticks `0..ticks`: the mean,
/// the least and the greatest.
fn shares(rapidity: f64, theta: f64, start: f64, width: f64, ticks: u32) -> [f64; 3] {
    let turn = theta / TAU;
    let w = warp(rapidity);
    let (mut lo, mut hi) = (start.rem_euclid(1.0), (start + width).rem_euclid(1.0));
    let [mut sum, mut least, mut most] = [0.0, f64::INFINITY, 0.0f64];
    for _ in 0..ticks {
        let share = (hi - lo).rem_euclid(1.0);
        sum += share;
        least = least.min(share);
        most = most.max(share);
        lo = tick(w, turn, lo);
        hi = tick(w, turn, hi);
    }
    [sum / f64::from(ticks), least, most]
}

/// Width of the arc `[start, start + width)` after `n` ticks.
fn carried(rapidity: f64, theta: f64, start: f64, width: f64, n: u32) -> f64 {
    let turn = theta / TAU;
    let w = warp(rapidity);
    let (mut lo, mut hi) = (start.rem_euclid(1.0), (start + width).rem_euclid(1.0));
    for _ in 0..n {
        lo = tick(w, turn, lo);
        hi = tick(w, turn, hi);
    }
    (hi - lo).rem_euclid(1.0)
}

/// Elliptic clocks as (warp, turn about the centre in turns).
const ELLIPTIC: [(f64, f64); 3] = [
    (0.3, 0.381_966_011_250_105_1),
    (0.5, 0.414_213_562_373_095),
    (0.8, 0.236_067_977_499_789_7),
];

/// Arcs as (start, width) in turns.
const ARCS: [(f64, f64); 3] = [(0.0, 0.25), (0.3, 0.5), (0.7, 1.0 / 6.0)];

/// Hyperbolic clocks as (warp, θ in radians): `sin(θ/2) < a`.
const HYPERBOLIC: [(f64, f64); 2] = [(0.5, 0.4), (0.9, 2.0)];

pub(super) fn print() {
    println!("W = B_a R_θ: elliptic when cosh λ |cos(θ/2)| < 1. 20000 ticks per arc.");
    for (a, rho) in ELLIPTIC {
        let l = f64::atanh(a);
        let theta = theta_for(l, rho);
        let p = centre(l, theta);
        println!(
            "a {a}, turn {rho:.6}: θ {theta:.6}, trace {:.6}, centre |p| {:.6} at turn {:.6}",
            trace(l, theta),
            p.0.hypot(p.1),
            (p.1.atan2(p.0) / TAU).rem_euclid(1.0)
        );
        for (start, width) in ARCS {
            let omega = harmonic(p, start, width);
            let [lo, hi] = sharp(p, omega);
            let [mean, least, most] = shares(l, theta, start, width, 20000);
            println!(
                "  arc {start}+{width:.4}: harmonic {omega:.5}, mean {mean:.5}; range {least:.4}–{most:.4}, sharp {lo:.4}–{hi:.4}"
            );
        }
    }
    println!("W hyperbolic: the arc ±0.1 turn about the attractor after n ticks.");
    for (a, theta) in HYPERBOLIC {
        let l = f64::atanh(a);
        let [attract, repel] = ends(l, theta);
        let k = contraction(l, theta);
        let deficit = [14, 15].map(|n| carried(l, theta, attract - 0.1, 0.2, n));
        println!(
            "a {a}, θ {theta}: trace {:.6}, attracts to {attract:.6}, repels from {repel:.6}, contraction {k:.6}; width {:.3e} at 15 ticks, ratio {:.6}",
            trace(l, theta),
            deficit[1],
            deficit[1] / deficit[0]
        );
    }
    // Parabolic at a = ½: the arc of width 0.8 starting 0.1 turn past the
    // single fixed turn shrinks like 1/n².
    let l = f64::atanh(0.5);
    let theta = 2.0 * (1.0 / l.cosh()).acos();
    let u = circle_fixed(l, theta, 1.0);
    let scaled =
        [5000u32, 10000, 20000].map(|n| f64::from(n).powi(2) * carried(l, theta, u + 0.1, 0.8, n));
    println!(
        "W parabolic, a 0.5: fixed turn {u:.6}; n² × width at n = 5000, 10000, 20000: {scaled:.5?}"
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    type C = (f64, f64);

    fn mul(x: C, y: C) -> C {
        (x.0 * y.0 - x.1 * y.1, x.0 * y.1 + x.1 * y.0)
    }

    fn div(x: C, y: C) -> C {
        let n = y.0 * y.0 + y.1 * y.1;
        mul(x, (y.0 / n, -y.1 / n))
    }

    /// `W(z) = (e^(iθ) z + a)/(1 + a e^(iθ) z)` and its derivative.
    fn map(a: f64, theta: f64, z: C) -> (C, C) {
        let e = (theta.cos(), theta.sin());
        let ez = mul(e, z);
        let below = (1.0 + a * ez.0, a * ez.1);
        let image = div((ez.0 + a, ez.1), below);
        let slope = div(
            (e.0 * (1.0 - a * a), e.1 * (1.0 - a * a)),
            mul(below, below),
        );
        (image, slope)
    }

    fn on_circle(u: f64) -> C {
        let (s, c) = (TAU * u).sin_cos();
        (c, s)
    }

    #[test]
    fn the_trace_sorts_every_tick_and_none_twists() {
        // Elliptic: an interior centre turning by ±2πρ.
        for (a, rho) in ELLIPTIC {
            let l = f64::atanh(a);
            let theta = theta_for(l, rho);
            assert!((trace(l, theta) - 2.0 * (PI * rho).cos()).abs() < 1e-14);
            let p = centre(l, theta);
            assert!(p.0.hypot(p.1) < 1.0);
            let (image, dz) = map(a, theta, p);
            assert!(
                (image.0 - p.0).abs() < 1e-14 && (image.1 - p.1).abs() < 1e-14,
                "{a}"
            );
            assert!((dz.0.hypot(dz.1) - 1.0).abs() < 1e-13);
            let angle = (dz.1.atan2(dz.0) / TAU).abs();
            assert!((angle - rho).abs() < 1e-13, "{a} {angle}");
        }
        // Hyperbolic: two circle fixed turns, multipliers k and 1/k, both
        // real and positive — a stretch without twist.
        for (a, theta) in HYPERBOLIC {
            let l = f64::atanh(a);
            assert!(trace(l, theta).abs() > 2.0);
            let k = contraction(l, theta);
            let [attract, repel] = ends(l, theta);
            let [low, high] = [attract, repel].map(|u| {
                assert!((tick(warp(l), theta / TAU, u) - u).abs() < 1e-14, "{a} {u}");
                let (image, dz) = map(a, theta, on_circle(u));
                assert!((image.0 - on_circle(u).0).abs() < 1e-14);
                assert!((image.1 - on_circle(u).1).abs() < 1e-14);
                assert!(dz.1.abs() < 1e-13 && dz.0 > 0.0, "{dz:?}");
                assert!((dz.0 - slope(l, theta, u)).abs() < 1e-13);
                dz.0
            });
            assert!((low - k).abs() < 1e-13 && (high - 1.0 / k).abs() < 1e-12);
        }
        // Parabolic at equality: a single circle fixed turn with slope 1.
        let a: f64 = 0.5;
        let l = a.atanh();
        let theta = 2.0 * (1.0 / l.cosh()).acos();
        let u = circle_fixed(l, theta, 1.0);
        assert!((u - circle_fixed(l, theta, -1.0)).abs() < 1e-7);
        let (_, dz) = map(a, theta, on_circle(u));
        assert!((dz.0 - 1.0).abs() < 1e-7 && dz.1.abs() < 1e-7);
        // No warp at a whole turn: the identity, also at |trace| = 2.
        assert_eq!(trace(0.0, TAU), -2.0);
        for u in [0.0, 0.1, 0.37, 0.5, 0.9] {
            assert!((tick(warp(0.0), 1.0, u) - u).abs() < 1e-15);
        }
    }

    #[test]
    fn an_elliptic_label_averages_its_harmonic_measure_and_fills_its_sharp_range() {
        // Three golden-type turns and the spot check a = 0.3, θ = 1 rad.
        let spot = f64::atanh(0.3);
        let clocks = ELLIPTIC
            .map(|(a, rho)| (f64::atanh(a), theta_for(f64::atanh(a), rho)))
            .into_iter()
            .chain([(spot, 1.0)]);
        let mut farthest = 0.0f64;
        for (l, theta) in clocks {
            let p = centre(l, theta);
            for (start, width) in ARCS {
                let omega = harmonic(p, start, width);
                let [lo, hi] = sharp(p, omega);
                let [mean, least, most] = shares(l, theta, start, width, 20000);
                assert!((mean - omega).abs() < 2e-4, "{l} {start} {mean} {omega}");
                assert!(least >= lo - 1e-12 && most <= hi + 1e-12, "{l} {start}");
                assert!(least - lo < 2e-3 && hi - most < 2e-3, "{l} {start}");
                farthest = farthest.max((omega - width).abs());
            }
        }
        // The mean is not the baseline width.
        assert!(farthest > 0.15, "{farthest}");
        let p = centre(spot, 1.0);
        assert!((harmonic(p, 0.0, 0.25) - 0.43919).abs() < 1e-5);
    }

    // For 2r ≤ a/b, the tail past k is at most (a/b)^(k+1)/((k+1)(1-a/b)).
    fn tail(a: i64, b: i64, k: u32) -> Option<(i64, i64)> {
        (a < b).then(|| (a.pow(k + 1), (b - a) * i64::from(k + 1) * b.pow(k)))
    }

    // Scale the first three terms by 1200 and the traces by 4^k.
    // Beyond them the reciprocal divisor costs at most 2^k.
    fn matched_ceiling() -> (i64, i64) {
        let (mut prev, mut trace) = (2, -5);
        let mut head = 0;
        for (k, term) in [(1, 100), (2, 9), (3, 3)] {
            let gap = 2 * 4_i64.pow(k) - trace;
            let scale = term * i64::from(k) * 10_i64.pow(k);
            assert!(gap * scale.pow(2) > (1200 * 3_i64.pow(k)).pow(2));
            head += term;
            let (tail_num, tail_den) = tail(3, 10, k).unwrap();
            let num = 400 * (head * tail_den + 1200 * tail_num);
            let den = 314 * 1200 * tail_den;
            if 8 * num < den {
                assert_eq!(k, 3);
                return (num, den);
            }
            (prev, trace) = (trace, -5 * trace - 16 * prev);
        }
        panic!("three divisors did not clear the budget");
    }

    #[test]
    fn matched_quartic_keeps_every_block_within_its_harmonic_due() {
        let (y, d) = (2303_i64, 1000);
        assert!(y * y - y * d - 3 * d * d > 0); // y/d > larger trace root
        let delta = 4 * (y - 2 * d);
        // u² > 1 + 13d/delta > ((r+1/r)/2)² at r=3/20.
        let (m, h) = (3_i64, 20_i64);
        assert!((delta + 13 * d) * (2 * m * h).pow(2) > delta * (m * m + h * h).pow(2));
        let (num, den) = matched_ceiling();

        let y1 = (1.0 + 13.0_f64.sqrt()) / 2.0;
        let s = (y1 + (y1 * y1 - 4.0).sqrt()) / 2.0;
        let rapidity = s.ln() / 2.0;
        let theta = ((1.0 - y1) / 2.0).acos();
        let p = centre(rapidity, theta);
        assert!((trace(rapidity, theta).powi(2) - 0.75).abs() < 1e-14);
        let w = warp(rapidity);
        for (start, width) in ARCS {
            let due = harmonic(p, start, width);
            let (mut lo, mut hi) = (start, (start + width).rem_euclid(1.0));
            let (mut error, mut min, mut max) = (0.0, 0.0_f64, 0.0_f64);
            for _ in 0..1536 {
                error += (hi - lo).rem_euclid(1.0) - due;
                min = min.min(error);
                max = max.max(error);
                lo = tick(w, theta / TAU, lo);
                hi = tick(w, theta / TAU, hi);
            }
            // Every contiguous block is a difference of two prefix errors.
            assert!(max - min < num as f64 / den as f64);
        }
    }

    #[test]
    fn divisor_refusal_and_rational_lap_bias_are_different() {
        let l = 0.8_f64.atanh();
        let theta = 2.0 * (0.75_f64.sqrt() / (2.0 * l.cosh())).acos();
        let p = centre(l, theta);
        assert!(p.0.hypot(p.1) > 0.5);
        // Even the limiting ratio 2r = 1 cannot certify a geometric tail.
        assert_eq!(tail(1, 1, 3), None);

        // The quarter-turn trace has the same initial scale, but the
        // fourth divisor is zero. Stop at the period, not a tail estimate.
        let (mut prev, mut trace) = (2, 0);
        for k in 1..=4 {
            assert_eq!(2 * 4_i64.pow(k) == trace, k == 4);
            (prev, trace) = (trace, -16 * prev);
        }

        // At θ=π the tick exchanges the endpoints of a half-lap arc.
        let l = 0.6_f64.atanh();
        let p = centre(l, PI);
        let start = 0.25;
        let grid_width = (tick(warp(l), 0.5, start) - start).rem_euclid(1.0);
        assert!((harmonic(p, start, grid_width) - 0.5).abs() < 1e-14);
        assert!((shares(l, PI, start, grid_width, 2)[0] - 0.5).abs() < 1e-14);
        let due = harmonic(p, 0.0, 0.25);
        let bias = shares(l, PI, 0.0, 0.25, 2)[0] - due;
        assert!(bias.abs() > 0.01);
        assert!((shares(l, PI, 0.0, 0.25, 4)[0] - due - bias).abs() < 1e-14);
    }

    #[test]
    fn a_hyperbolic_tick_hands_the_budget_to_the_repelling_arc() {
        for (a, theta) in HYPERBOLIC {
            let l = f64::atanh(a);
            let k = contraction(l, theta);
            let [attract, repel] = ends(l, theta);
            // Each test arc reaches 0.1 turn either side of its fixed turn.
            assert!(
                (attract - repel)
                    .rem_euclid(1.0)
                    .min((repel - attract).rem_euclid(1.0))
                    > 0.1
            );
            // The arc around the attractor, the repelling arc's deficit.
            let (start, width) = (attract - 0.1, 0.2);
            let deficit: Vec<f64> = (0..=16)
                .map(|n| carried(l, theta, start, width, n))
                .collect();
            for n in 12..16 {
                let ratio = deficit[n + 1] / deficit[n];
                assert!((ratio - k).abs() < 1e-3 * k, "{a} {n} {ratio} {k}");
            }
            let repelling = carried(l, theta, repel - 0.1, 0.2, 16);
            assert!(repelling > 1.0 - 1e-5, "{a} {repelling}");
            // Every arc missing the repelling turn shrinks onto the attractor.
            let elsewhere = carried(l, theta, repel + 0.05, 0.9, 16);
            assert!(elsewhere < 1e-5, "{a} {elsewhere}");
        }
        // Parabolic: the drain is polynomial, the deficit falls like 1/n².
        let l = f64::atanh(0.5);
        let theta = 2.0 * (1.0 / l.cosh()).acos();
        let u = circle_fixed(l, theta, 1.0);
        let scaled =
            [5000u32, 10000].map(|n| f64::from(n).powi(2) * carried(l, theta, u + 0.1, 0.8, n));
        assert!((scaled[0] / scaled[1] - 1.0).abs() < 1e-3, "{scaled:?}");
    }

    #[test]
    fn a_fixed_cut_splits_a_boost_but_slows_a_parabolic_drain() {
        let l = f64::atanh(0.5);
        for n in 0..=6 {
            for start in [0.0, 0.5] {
                assert!((carried(l, 0.0, start, 0.5, n) - 0.5).abs() < 1e-12);
            }
        }
        let theta = 0.4;
        let [p, q] = ends(l, theta);
        let split = (p - q).rem_euclid(1.0);
        assert!((carried(l, theta, q, 0.25, 12) - split).abs() < 1e-4);
        assert!((carried(l, theta, q - 0.25, 0.25, 12) - (1.0 - split)).abs() < 1e-4);

        // The positive turn approaches F=1/6 from below; reflection of the
        // circle gives the negative turn, approaching -F from above.
        for sign in [1.0, -1.0] {
            let theta = sign * PI / 3.0;
            let f = sign / 6.0;
            let [shrinking, winning] = if sign > 0.0 {
                [f - 0.25, f]
            } else {
                [f, f - 0.25]
            };
            for (start, grows) in [(shrinking, false), (winning, true)] {
                let error = |n| {
                    let width = carried(l, theta, start, 0.25, n);
                    if grows { 1.0 - width } else { width }
                };
                let loss = error(2000);
                assert!(loss > 0.0 && loss < 0.001);
                assert!((loss / error(4000) - 2.0).abs() < 0.005);
            }
        }
    }
}
