//! Face-to-face pressure amplitudes [real, imaginary] in a single ideal layer.
//! Frequencies and impedances here are bounded test fixtures, not a wave solver.
use std::f64::consts::{FRAC_PI_2, PI};

type Amplitude = [f64; 2];

fn ports(z: f64, phase: f64) -> Option<(Amplitude, Amplitude)> {
    if !(z.is_finite() && z > 0.0) {
        return None;
    }
    let (s, c) = phase.sin_cos();
    let a = (z + z.recip()) / 2.0;
    let b = (z - z.recip()) / 2.0;
    let norm = c * c + (a * s).powi(2);
    let t = [c / norm, a * s / norm];
    let r = [b * s * t[1], -b * s * t[0]];
    Some((r, t))
}

fn close(x: f64, y: f64) {
    assert!((x - y).abs() < 1e-12, "{x} vs {y}");
}

#[test]
fn impedance_swap_preserves_transmission_but_reverses_reflection() {
    let power = |[a, b]: Amplitude| a * a + b * b;
    for (phase, r, t) in [
        (FRAC_PI_2, [0.6, 0.0], [0.0, 0.8]),
        (PI, [0.0, 0.0], [-1.0, 0.0]),
        (
            3.0_f64.atan2(4.0),
            [135.0 / 481.0, -144.0 / 481.0],
            [320.0 / 481.0, 300.0 / 481.0],
        ),
    ] {
        for (z, sign) in [(2.0, 1.0), (0.5, -1.0)] {
            let (reflected, transmitted) = ports(z, phase).unwrap();
            for i in 0..2 {
                close(reflected[i], sign * r[i]);
                close(transmitted[i], t[i]);
            }
            close(power(reflected) + power(transmitted), 1.0);
        }
    }
    for z in [-1.0, 0.0] {
        assert_eq!(ports(z, PI), None);
    }
}

#[test]
fn transparent_slab_retains_a_phase_delay() {
    // Normalize T to one. Use arg(t_plus * conjugate(t_minus)) to cross π
    // without differencing two phases on opposite sides of the branch cut.
    let h = 1e-5;
    for (z, expected) in [(0.5, 1.25), (1.0, 1.0), (2.0, 1.25)] {
        let (r, t) = ports(z, PI).unwrap();
        close(r[0].hypot(r[1]), 0.0);
        close(t[0], -1.0);
        close(t[1], 0.0);
        let (_, [a, b]) = ports(z, PI - h).unwrap();
        let (_, [c, d]) = ports(z, PI + h).unwrap();
        let delay = (a * d - b * c).atan2(a * c + b * d) / (2.0 * h);
        assert!((delay - expected).abs() < 1e-8, "z={z}: {delay}");
    }
}
