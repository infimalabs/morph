//! How often a step of the unsheared ring lattice fits below the crowded
//! threshold, without dealing dots. Compare with the counted ball.

use super::super::bands::{ball, crowded_count, spacing};
use super::{Law, discriminant, laws, rests, whole_rest};
use crate::cover;
use core::f64::consts::TAU;
use std::{println, vec::Vec};

const COUNT: usize = 262_144;
const CROWDED: f64 = 0.75;

/// All steps that could fit in one spacing anywhere on the sample grid,
/// up to sign. The three entries are readings at the three roots, not
/// turn, reach and rank from the library's walk.
fn candidates([x, y, z]: [f64; 3], width: f64, side: usize) -> Vec<[f64; 3]> {
    let s = spacing(COUNT);
    let half = 0.5 / side as f64;
    let radius = half.cbrt();
    let sine = (half * (2. - half)).sqrt();
    // One spacing at the smallest cylindrical radius is under half a turn.
    assert!(s / (TAU * radius * sine) < 0.5);
    let reach = width * s / (2. * radius);
    let climb = 3. * width * s;
    // For h + j t + k t², subtract the reading at x from the others,
    // then divide by y−x and z−x to bound j+k(x+y) and j+k(x+z).
    let a = (reach + 0.5) / (x - y);
    let b = (climb + 0.5) / (x - z);
    let k_max = ((a + b) / (y - z)).ceil() as i64;
    let j_max = ((a * (x + z).abs() + b * (x + y).abs()) / (y - z)).ceil() as i64;
    let mut steps = Vec::new();
    for k in 0..=k_max {
        for j in (if k == 0 { 1 } else { -j_max })..=j_max {
            let at = |t: f64| (k as f64 * t + j as f64) * t;
            let h = -at(x).round();
            let [u, v, w] = [x, y, z].map(|t| at(t) + h);
            if v.abs() <= reach && w.abs() <= climb {
                // AM–GM: a step shorter than one has |uvw| < √D / √27.
                // Round the measured norm to the integer it represents.
                let norm = (u * v * w).abs().round();
                if norm * 27_f64.sqrt() < width * width / COUNT as f64 {
                    steps.push([u * u, v * v, w * w]);
                }
            }
        }
    }
    steps
}

/// Midpoints in volume share and absolute cosine have equal ball weight.
/// No longitude is needed: it rotates the three axes without stretching.
fn lattice(roots: [f64; 3], d: f64, side: usize) -> (f64, f64) {
    let width = (d.sqrt() * COUNT as f64).sqrt();
    let s = spacing(COUNT);
    let steps = candidates(roots, width, side);
    let mut least = 1_f64;
    let mut below = 0;
    let middle = |i: usize| (i as f64 + 0.5) / side as f64;
    for i in 0..side {
        let r = middle(i).cbrt();
        let c = (3. * r * r * width * s).recip().powi(2);
        for j in 0..side {
            let sine = (1. - middle(j).powi(2)).sqrt();
            let a = (TAU * r * sine / s).powi(2);
            let b = (2. * r / (width * s * sine)).powi(2);
            let shortest = steps
                .iter()
                .map(|[u, v, w]| a * u + b * v + c * w)
                .fold(1., f64::min);
            least = least.min(shortest);
            below += usize::from(shortest < CROWDED * CROWDED);
        }
    }
    assert!(least < 1.);
    (least.sqrt(), below as f64 / (side * side) as f64)
}

fn compare(law: Law) {
    let [c, b, a] = law;
    let d = discriminant(law);
    let roots = rests(law).try_into().expect("three real roots");
    let floor = 3_f64.sqrt() / (d as f64).powf(1. / 6.);
    let (_, coarse) = lattice(roots, d as f64, 128);
    let (shortest, fraction) = lattice(roots, d as f64, 192);
    let shares: Vec<_> = cover::rests(roots, COUNT as u64).expect("strip").collect();
    let actual = crowded_count(&ball(&shares), CROWDED * spacing(COUNT));
    let observed = actual as f64 / COUNT as f64;
    println!(
        "{a:2} {b:2} {c:2} {d:3} {floor:.6} {shortest:.6} {coarse:.6} {fraction:.6} {observed:.6} {actual}"
    );
}

#[test]
#[ignore = "compares the ideal ring lattice to counted neighbours"]
fn the_crowded_threshold_at_rests() {
    println!("a b c D floor shortest grid128 grid192 ball crowded of {COUNT}");
    for (.., law) in laws() {
        if discriminant(law) > 0 && whole_rest(law).is_none() {
            compare(law);
        }
    }
    // Beyond the survey. The first has constant 2: neither ±1 nor ±2
    // is a root. Like the others it is monic, which is what the norm needs.
    println!("outside the box");
    for law in [[2, -4, -1], [1, 2, -5], [1, 1, -5], [1, 0, -5]] {
        compare(law);
    }
}
