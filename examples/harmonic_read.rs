//! Held-gain, branch and retained-window controls for HARM.READ.M/G.
use morph::cubic::{CubicStep, Orientation};
use morph::experimental::joining::{long_next, long_prev};
use std::{
    f64::consts::PI,
    ops::{Add, Mul, Sub},
};

#[cfg(test)]
#[path = "support/exact.rs"]
pub mod exact;
#[cfg(test)]
#[path = "harmonic_read/layer.rs"]
mod layer;
#[cfg(test)]
#[path = "harmonic_read/material_poles.rs"]
mod material_poles;
#[cfg(test)]
#[path = "harmonic_read/polarizer.rs"]
mod polarizer;
#[cfg(test)]
#[path = "harmonic_read/scattering.rs"]
mod scattering;
#[cfg(test)]
#[path = "harmonic_read/strain.rs"]
mod strain;
#[path = "harmonic_read/tone_prism.rs"]
mod tone_prism;
#[path = "harmonic_read/unity.rs"]
mod unity;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct Complex(f64, f64);

impl Complex {
    fn unit(angle: f64) -> Self {
        let (sin, cos) = angle.sin_cos();
        Self(cos, sin)
    }

    fn conjugate(self) -> Self {
        Self(self.0, -self.1)
    }

    fn power(self) -> f64 {
        self.0 * self.0 + self.1 * self.1
    }

    fn divide(self, rhs: Self) -> Self {
        (self * rhs.conjugate()) * rhs.power().recip()
    }
}

impl Add for Complex {
    type Output = Self;
    fn add(self, rhs: Self) -> Self {
        Self(self.0 + rhs.0, self.1 + rhs.1)
    }
}

impl Sub for Complex {
    type Output = Self;
    fn sub(self, rhs: Self) -> Self {
        Self(self.0 - rhs.0, self.1 - rhs.1)
    }
}

impl Mul for Complex {
    type Output = Self;
    fn mul(self, rhs: Self) -> Self {
        Self(
            self.0 * rhs.0 - self.1 * rhs.1,
            self.0 * rhs.1 + self.1 * rhs.0,
        )
    }
}

impl Mul<f64> for Complex {
    type Output = Self;
    fn mul(self, rhs: f64) -> Self {
        Self(self.0 * rhs, self.1 * rhs)
    }
}

// D_n(z + 1/z) from ordinary real coordinates, independent of angle multiplication.
fn trace(x: f64, n: usize) -> f64 {
    let (mut a, mut b) = (2.0, x);
    for _ in 0..n {
        (a, b) = (b, x * b - a);
    }
    a
}

fn root(q: f64) -> f64 {
    CubicStep::new(q, Orientation::Forward)
        .unwrap()
        .scale()
        .factor()
        .unwrap()
}

fn plastic_conjugate(r: f64) -> (f64, f64) {
    // Upper nonreal conjugate beta, from the remaining quadratic after removing r.
    (-r / 2.0, (3.0 * r * r - 4.0).sqrt() / 2.0)
}

#[test]
fn balanced_turn_needs_two_real_cross_readings_to_resume() {
    use morph::ring::Plastic;

    let r = Plastic::RHO;
    let (a, b) = plastic_conjugate(r);
    let beta = Complex(a, b);
    let modes = |v: Plastic| {
        let [a, b, c] = v.0.map(|x| x as f64);
        (v.value(), Complex(a, 0.0) + beta * b + beta * beta * c)
    };
    let read = |(x, z): (f64, Complex)| (z * z * x, x * z.0);
    // Aligned noiseless samples: H = xz² and Re(xz) now, Re(xz) one tick later.
    let resume = |(h, p): (Complex, f64), next: f64, gain: Complex| {
        if gain.1 == 0.0 || h == Complex::default() {
            return None;
        }
        let l = Complex(p, (gain.0 * p - next) / gain.1);
        if l == Complex::default() {
            return None;
        }
        let x = (l * l).divide(h);
        assert!(x.1.abs() < 1e-10);
        Some((x.0, h.divide(l)))
    };
    let gain = beta * r;
    let advance = |(x, z): (f64, Complex)| (x * r, z * beta);
    let close = |(x, z): (f64, Complex), (u, w): (f64, Complex)| {
        assert!((x - u).abs() < 1e-10 && (z - w).power() < 1e-20);
    };

    // Neither sign of x is promised. Even a nonzero first cross reading can tie.
    let left = (1.0, Complex(1.0, 1.0));
    let right = (-1.0, Complex(-1.0, 1.0));
    assert_eq!(read(left), read(right));
    assert_ne!(read(advance(left)).1, read(advance(right)).1);
    for s in [left, right] {
        close(resume(read(s), read(advance(s)).1, gain).unwrap(), s);
        assert_eq!(resume(read(s), read(s).1, Complex(1.0, 0.0)), None);
    }
    for s in [(0.0, beta), (1.0, Complex::default())] {
        assert_eq!(resume(read(s), read(advance(s)).1, gain), None);
    }
    for i in 0..125 {
        let v = Plastic([i % 5 - 2, i / 5 % 5 - 2, i / 25 - 2]);
        let s = modes(v);
        let forward = v.checked_mul_rho().unwrap();
        for (w, g) in [
            (forward, gain),
            (v.checked_div_rho().unwrap(), Complex(1.0, 0.0).divide(gain)),
        ] {
            let next = read(modes(w)).1;
            if v == Plastic::default() {
                assert_eq!(resume(read(s), next, g), None);
            } else {
                let restored = resume(read(s), next, g).unwrap();
                close(restored, s);
                close(advance(restored), modes(forward));
            }
        }
    }
}

#[test]
fn axial_share_follows_the_prepared_angular_quantile() {
    for (q, power) in [(1.0, 3), (2.0, 4)] {
        let r = root(q);
        let (a, b) = if q == 1.0 {
            plastic_conjugate(r)
        } else {
            (1.0 - r, 0.0)
        };
        for ticks in [-3_i32, 0, 3] {
            let gain = r.powi(power * ticks);
            // Quantile of the initial direction that ties axial and transverse energy later.
            let cutoff = if q == 1.0 {
                (1.0 + gain).sqrt().recip()
            } else {
                2.0 / PI * gain.sqrt().recip().atan()
            };
            for percentile in [0.0, cutoff / 2.0, cutoff, (cutoff + 1.0) / 2.0] {
                let height = if q == 1.0 {
                    percentile
                } else {
                    (PI / 2.0 * percentile).sin()
                };
                let radius = (1.0 - height * height).sqrt();
                let (mut x, mut y, mut z) = (height, radius, 0.0);
                for _ in 0..ticks.unsigned_abs() {
                    (x, y, z) = if ticks >= 0 {
                        (r * x, a * y - b * z, b * y + a * z)
                    } else {
                        let norm = a * a + b * b;
                        (x / r, (a * y + b * z) / norm, (a * z - b * y) / norm)
                    };
                }
                let transverse = y * y + z * z;
                assert!((x * x / transverse - gain * (height / radius).powi(2)).abs() < 1e-11);
                if percentile == cutoff {
                    assert!((x * x - transverse).abs() < 1e-12);
                } else {
                    assert_eq!(x * x > transverse, percentile > cutoff);
                }
            }
        }
    }
}

#[test]
fn incompressible_path_reaches_the_native_clock_on_both_sides_of_the_fold() {
    use morph::experimental::rank::Clock;

    // Rodrigues rotation about (1,1,1), then shear the last row by the first.
    let move_point = |q: f64, t: f64, [a, b, c]: [f64; 3]| {
        let (sin, cos) = (-2.0 * PI * t / 3.0).sin_cos();
        let along = (1.0 - cos) * (a + b + c) / 3.0;
        let sin = sin / 3.0_f64.sqrt();
        let x = cos * a + along + sin * (c - b);
        let y = cos * b + along + sin * (a - c);
        let z = cos * c + along + sin * (b - a);
        [x, y, z + t * q * x]
    };
    let basis = [[1, 0, 0], [0, 1, 0], [0, 0, 1]];
    let close = |a: f64, b: f64| assert!((a - b).abs() < 1e-12, "{a} vs {b}");
    for q in [0.0, 1.0, (27.0_f64 / 4.0).cbrt(), 2.0] {
        for t in [0.0, 0.25, 0.5, 0.75, 1.0] {
            let columns = basis.map(|v| move_point(q, t, v.map(|x| x as f64)));
            let [[a, b, c], [d, e, f], [g, h, i]] = columns;
            close(
                a * (e * i - f * h) - b * (d * i - f * g) + c * (d * h - e * g),
                1.0,
            );
            close(
                columns.iter().flatten().map(|x| x * x).sum(),
                3.0 + (t * q).powi(2),
            );
            if t == 0.0 || t == 1.0 {
                for (v, col) in basis.into_iter().zip(columns) {
                    let expected = if t == 0.0 {
                        v.map(|x| x as f64)
                    } else if q.fract() == 0.0 {
                        Clock::station(q as i64, Orientation::Forward)
                            .unwrap()
                            .step(v)
                            .unwrap()
                            .map(|x| x as f64)
                    } else {
                        let [a, b, c] = v.map(|x| x as f64);
                        [b, c, a + q * b]
                    };
                    for (x, y) in col.into_iter().zip(expected) {
                        close(x, y);
                    }
                }
            }
        }
    }
}

fn oriented() {
    let r = root(1.0);
    let (a, b) = plastic_conjugate(r);
    let bearing = (2.0 * a * b).atan2(a * a - b * b); // arg(r beta²)
    for n in [1, 3, 5, 6, 7, 29] {
        let (s, c) = (bearing * n as f64).sin_cos();
        assert!((trace(r - 1.0, n) - 2.0 * c).abs() < 1e-12);
        println!(
            "plastic n={n}: oriented sine {s:+.6} vs {:+.6}, same trace {:.6}",
            -s,
            2.0 * c
        );
    }
    let psi = 1.0 - root(2.0);
    assert!(psi < 0.0 && psi * psi > 0.0 && psi.abs() < 1.0);
    println!(
        "golden conjugate {psi:.6}: alternating real sign and shrinking size, not a rotating plane"
    );
    for k in [-7, -5, -1, 1, 5, 7] {
        let angle = f64::from(k) * PI / 9.0;
        let x = 2.0 * angle.cos();
        let (s, c) = (6.0 * angle).sin_cos();
        assert!((2.0 * c + 1.0).abs() < 1e-12 && (s.abs() - 3.0_f64.sqrt() / 2.0).abs() < 1e-12);
        for (candidate, third) in [(x, 1.0), (-x, -1.0)] {
            assert!((trace(candidate, 3) - third).abs() < 1e-12);
            assert!((trace(candidate, 6) + 1.0).abs() < 1e-12);
        }
        println!("+3 lift {k}π/9: sixth ({c:+.3},{s:+.3}); real sum -1; branch undetermined");
    }
    let rests = [1, 5, 7].map(|k| 2.0 * (f64::from(k) * PI / 9.0).cos());
    let mut matches = rests
        .into_iter()
        .filter(|&x| (trace(x, 6) + 1.0).abs() < 1e-12);
    let first = matches.next();
    let unique = first.filter(|_| matches.next().is_none());
    assert_eq!(unique, None);
}

type Window = [i64; 5];

fn residuals(v: Window) -> (Window, Window) {
    // T is the reciprocal step of the long rule, *not* a Newton tick.
    let t = |w| long_prev(w).unwrap();
    let a = t(v);
    let b = t(a);
    let c = t(b);
    let six = t(t(t(c)));
    for i in 0..5 {
        assert_eq!(six[i] - v[i], -(b[i] - a[i] + v[i]));
    }
    assert_eq!(long_next(a), Some(v));
    (
        std::array::from_fn(|i| six[i] - v[i]),
        std::array::from_fn(|i| c[i] + b[i] - v[i]),
    )
}

fn quintic() {
    let clock = [1, 0, -1, -1, 0]; // z²-z+1 recurrence
    let cubic = [1, 0, 0, 1, 0]; // compatible short window; reciprocal cubic under T
    let (d, k) = residuals(clock);
    let (p, c) = residuals(cubic);
    assert_eq!((d, c), ([0; 5], [0; 5]));
    assert_ne!(p, [0; 5]);
    assert_ne!(k, [0; 5]);
    let mixed = std::array::from_fn(|i| clock[i] + cubic[i]);
    assert_eq!(residuals(mixed), (p, k));
    let mut tr = 0;
    for i in 0..5 {
        let mut unit = [0; 5];
        unit[i] = 1;
        tr += residuals(unit).0[i] + 1; // diagonal of T⁶, not of its difference
    }
    assert_eq!(tr, 0);
    println!(
        "mixed reciprocal quintic: six-tick difference {p:?}, cubic residual {k:?}; trace(T⁶)={tr} = 2 clock - 2 cubic"
    );
}

fn mixed_reader() {
    // A+Bφ = (A+B)+B(φ−1), rows use the basis (1,ρ,ρ²).
    let v = [[1, -2, 3], [-1, 4, 1]];
    let twin = [[1, -3, 3], [-1, 6, 1]]; // add (2φ−1)ρ
    for [a, b] in [v, twin] {
        let changed = std::array::from_fn::<_, 3, _>(|i| a[i] + b[i]);
        assert_eq!(2 * a[1] + b[1], 2 * changed[1] - b[1]);
        assert_eq!(2 * a[1] + b[1], 0);
    }
    assert_ne!(v[1][1], twin[1][1]);
    println!(
        "mixed register: matched relative trace reads 0 in both bases on both inputs; φρ coefficient reads 4 vs 6"
    );
}

fn main() {
    if std::env::args().nth(1).as_deref() == Some("--tone-prism") {
        tone_prism::run();
        return;
    }
    oriented();
    quintic();
    mixed_reader();
    unity::run();
}
