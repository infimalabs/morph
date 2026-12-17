//! Two holders of one unit mode each add a delayed copy of the other.
//! Bisection uses a Schur–Cohn disk test, independent of the closed form.

use morph::ring::Plastic;
use std::f64::consts::PI;

const RHO: f64 = Plastic::RHO;

type Complex = (f64, f64);

fn mul(a: Complex, b: Complex) -> Complex {
    (a.0 * b.0 - a.1 * b.1, a.0 * b.1 + a.1 * b.0)
}

fn conj(a: Complex) -> Complex {
    (a.0, -a.1)
}

fn modulus(a: Complex) -> f64 {
    a.0.hypot(a.1)
}

/// Whether every root of the ascending coefficients lies strictly inside the
/// unit circle. Each reduction step is rescaled to keep the entries finite.
fn inside(mut a: Vec<Complex>) -> bool {
    while a.len() > 1 {
        let n = a.len() - 1;
        let (low, high) = (a[0], a[n]);
        if modulus(low) >= modulus(high) {
            return false;
        }
        let reduced: Vec<Complex> = (1..=n)
            .map(|k| {
                let (x, y) = (mul(conj(high), a[k]), mul(low, conj(a[n - k])));
                (x.0 - y.0, x.1 - y.1)
            })
            .collect();
        let scale = reduced.iter().map(|&z| modulus(z)).fold(0.0, f64::max);
        if scale == 0.0 {
            return false;
        }
        a = reduced
            .into_iter()
            .map(|(x, y)| (x / scale, y / scale))
            .collect();
    }
    true
}

/// Does the sum (`sign = 1`) or difference (`sign = -1`) of
/// `x' = mode x + copy y(t - delay)`, `y' = mode y + copy x(t - delay)`
/// have a root of modulus at least ρ? Its law is λ^d(λ − mode) = sign·copy.
fn outgrows(mode: Complex, delay: usize, copy: f64, sign: f64) -> bool {
    // Substitute λ = ρμ and test the unit disk.
    let mut law = vec![(0.0, 0.0); delay + 2];
    law[0].0 -= sign * copy;
    let scale = RHO.powi(delay as i32);
    law[delay].0 -= mode.0 * scale;
    law[delay].1 -= mode.1 * scale;
    law[delay + 1].0 += scale * RHO;
    !inside(law)
}

fn either(mode: Complex, delay: usize, copy: f64) -> bool {
    outgrows(mode, delay, copy, 1.0) || outgrows(mode, delay, copy, -1.0)
}

/// Least copy strength at which either combination outgrows plastic. At
/// ρ^d(ρ + 1) every root already lies on or outside |λ| = ρ by Rouché.
fn threshold(mode: Complex, delay: usize) -> f64 {
    let (mut low, mut high) = (0.0, 1.01 * RHO.powi(delay as i32) * (RHO + 1.0));
    for _ in 0..100 {
        let middle = (low + high) / 2.0;
        if either(mode, delay, middle) {
            high = middle;
        } else {
            low = middle;
        }
    }
    // No earlier crossing hides below the bisected one on this grid.
    assert!((0..200).all(|k| !either(mode, delay, low * k as f64 / 200.0)));
    low
}

#[test]
fn plastic_minus_one_is_the_inverse_fourth_power() {
    let rho = Plastic([0, 1, 0]);
    let fourth = (0..3)
        .try_fold(rho, |power, _| power.checked_mul(rho))
        .unwrap();
    // ρ⁴(ρ − 1) = ρ⁵ − ρ⁴ = 1: the long route z + z⁵ has value one at 1/ρ.
    assert_eq!(
        fourth.checked_mul(Plastic([-1, 1, 0])),
        Some(Plastic([1, 0, 0]))
    );
}

#[test]
fn sign_mode_threshold_is_rho_to_the_delay_minus_four() {
    for delay in 0..=12 {
        let price = RHO.powi(delay as i32 - 4);
        let copy = threshold((-1.0, 0.0), delay);
        assert!((copy / price - 1.0).abs() < 1e-9, "delay {delay}: {copy}");
        // Just above the threshold exactly one combination grows: the
        // difference after an even delay and the sum after an odd one.
        let above = copy * (1.0 + 1e-6);
        assert_eq!(outgrows((-1.0, 0.0), delay, above, -1.0), delay % 2 == 0);
        assert_eq!(outgrows((-1.0, 0.0), delay, above, 1.0), delay % 2 == 1);
    }
}

#[test]
fn turning_modes_pay_the_plastic_price_only_when_the_delay_aligns_them() {
    for (turns, zero_delay) in [(5, 0.378_159), (3, 0.502_436), (2, 0.868_837)] {
        let angle = PI / turns as f64;
        let mode = (angle.cos(), angle.sin());
        let closed = -angle.cos() + (angle.cos().powi(2) + RHO * RHO - 1.0).sqrt();
        let copy = threshold(mode, 0);
        assert!((copy - closed).abs() < 1e-9 && (copy - zero_delay).abs() < 1e-6);
        for delay in 0..=12 {
            let ratio = threshold(mode, delay) / RHO.powi(delay as i32 - 4);
            if (delay + 1) % turns == 0 {
                // mode^(d+1) = ±1: the sum grows for +1, the difference for -1.
                assert!((ratio - 1.0).abs() < 1e-9, "{turns}, {delay}: {ratio}");
                let sum = ((delay + 1) / turns) % 2 == 0;
                let above = RHO.powi(delay as i32 - 4) * (1.0 + 1e-6);
                assert_eq!(outgrows(mode, delay, above, 1.0), sum);
                assert_eq!(outgrows(mode, delay, above, -1.0), !sum);
            } else {
                assert!(ratio > 1.01, "{turns}, {delay}: {ratio}");
            }
        }
    }
}
