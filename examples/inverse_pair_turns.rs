//! Show what two half-turns do when their odds are reciprocal.
//! `cargo run --locked --offline --release --example inverse_pair_turns`
#[path = "turn_reach/axis.rs"]
mod axis;

use axis::axis;
use std::f64::consts::{FRAC_PI_2, PI};

const TOLERANCE: f64 = 1e-12;

#[derive(Clone, Copy, Debug)]
struct Rotor {
    w: f64,
    x: f64,
    y: f64,
    z: f64,
}

impl Rotor {
    fn pure([x, y, z]: [f64; 3]) -> Self {
        Self { w: 0.0, x, y, z }
    }

    fn product(self, other: Self) -> Self {
        Self {
            w: self.w * other.w - self.x * other.x - self.y * other.y - self.z * other.z,
            x: self.w * other.x + self.x * other.w + self.y * other.z - self.z * other.y,
            y: self.w * other.y - self.x * other.z + self.y * other.w + self.z * other.x,
            z: self.w * other.z + self.x * other.y - self.y * other.x + self.z * other.w,
        }
    }

    fn norm(self) -> f64 {
        (self.w * self.w + self.x * self.x + self.y * self.y + self.z * self.z).sqrt()
    }

    fn physical_error_degrees(self) -> f64 {
        let cosine = (self.w.abs() / self.norm()).min(1.0);
        2.0 * cosine.acos().to_degrees()
    }

    fn residual_from_negative_one(self) -> f64 {
        (self.w + 1.0)
            .abs()
            .max(self.x.abs())
            .max(self.y.abs())
            .max(self.z.abs())
    }
}

fn dot(a: [f64; 3], b: [f64; 3]) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

fn near(actual: f64, expected: f64) {
    assert!(
        (actual - expected).abs() <= TOLERANCE,
        "{actual} differs from {expected}"
    );
}

fn plastic() -> f64 {
    let (mut lo, mut hi) = (1.0_f64, 2.0_f64);
    for _ in 0..64 {
        let middle = (lo + hi) / 2.0;
        if middle * middle * middle < middle + 1.0 {
            lo = middle;
        } else {
            hi = middle;
        }
    }
    (lo + hi) / 2.0
}

fn check(name: &str, odds: f64) {
    let tilt = (1.0 / odds.sqrt()).atan();
    let inverse_tilt = odds.sqrt().atan();
    near(tilt + inverse_tilt, FRAC_PI_2);

    let forward = Rotor::pure(axis(odds, 0.0));
    let inverse_opposite = Rotor::pure(axis(odds.recip(), PI));
    near(dot(axis(odds, 0.0), axis(odds.recip(), PI)), 0.0);
    let pair = inverse_opposite.product(forward);
    let twice = pair.product(pair);
    near(pair.physical_error_degrees(), 180.0);
    near(twice.physical_error_degrees(), 0.0);
    assert!(twice.residual_from_negative_one() <= TOLERANCE);
    near(odds * odds.recip(), 1.0);

    let inverse_same = Rotor::pure(axis(odds.recip(), 0.0));
    let same_side = inverse_same.product(forward);
    let advance = 2.0 * (inverse_tilt - tilt).abs().to_degrees();
    near(same_side.physical_error_degrees(), advance);

    println!(
        "{name:7} | {odds:.10} | {:.9} | {:.9} | {:.9} | {:.9} / {:.9} | {:.3e} | {:.9} | {advance:.9}",
        tilt.to_degrees(),
        inverse_tilt.to_degrees(),
        (tilt + inverse_tilt).to_degrees(),
        pair.physical_error_degrees(),
        twice.physical_error_degrees(),
        twice.residual_from_negative_one(),
        odds * odds.recip(),
    );
}

fn main() {
    println!(
        "opposite-side inverse pair; tolerance {TOLERANCE:.0e}\n\
         odds | m | forward tilt | inverse tilt | sum | frame error after pairs 1 / 2 | signed -1 residual | scale after one pair | same-side pair advance"
    );
    check("golden", (1.0 + 5.0_f64.sqrt()) / 2.0);
    check("plastic", plastic());
    check("control", 1.7);
}
