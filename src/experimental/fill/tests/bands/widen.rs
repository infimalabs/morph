//! The heptagon at its rests with two unequal windows, widened along a unit.

use super::{Point, deal, read};
use crate::cover;
use std::{println, vec::Vec};

/// The heptagon's law `x³ + x² − 2x − 1`.
const SEVEN: [i64; 3] = [-1, -2, 1];

/// `count` dots of the heptagon at its rests, its reach window `wide`
/// across. A dot is a pair `(a, b)` standing for `a·c + b·c²`. Its reach is
/// the second reading less the first and its climb the third less the
/// first. The dots are the pairs whose reach lies in the window from half a
/// unit below zero, taken in order of climb from zero. `7 · count / wide`
/// is the nominal climb width, not a cutoff. A dot's turn is the first
/// reading modulo one, its height its reach across the window and its
/// order the middle of its rank's slot.
///
/// Readings are binary64. Panics if a reach lies within `1e-9` of an edge
/// of the window, or the last climb kept within `1e-9` of the next.
fn dealt(wide: f64, count: usize) -> Vec<Point> {
    let rests = cover::real_rests(SEVEN).expect("three real rests");
    let less = |k: usize| [rests[k] - rests[0], rests[k].powi(2) - rests[0].powi(2)];
    let (reach, climb) = (less(1), less(2));
    let room = reach[0] * climb[1] - reach[1] * climb[0];
    let (low, high) = (-0.5, wide - 0.5);
    let top = (1.02 * count as f64 + 100.) * room.abs() / wide;
    let second = |r: f64, c: f64| (reach[0] * c - climb[0] * r) / room;
    let corners = [(low, 0.), (high, 0.), (low, top), (high, top)].map(|(r, c)| second(r, c));
    let ends = |values: &[f64]| {
        let least = values.iter().copied().fold(f64::INFINITY, f64::min);
        let greatest = values.iter().copied().fold(f64::NEG_INFINITY, f64::max);
        (least.floor() as i64 - 1)..=(greatest.ceil() as i64 + 1)
    };
    let mut dots: Vec<(f64, f64, f64)> = Vec::new();
    for b in ends(&corners) {
        let b = b as f64;
        for a in ends(&[
            (low - b * reach[1]) / reach[0],
            (high - b * reach[1]) / reach[0],
        ]) {
            let a = a as f64;
            let (across, up) = (a * reach[0] + b * reach[1], a * climb[0] + b * climb[1]);
            assert!((across - low).abs() > 1e-9 && (across - high).abs() > 1e-9);
            if (low..high).contains(&across) && (0.0..top).contains(&up) {
                dots.push((up, across, a * rests[0] + b * rests[0].powi(2)));
            }
        }
    }
    dots.sort_by(|p, q| p.0.total_cmp(&q.0));
    assert!(dots.len() > count && dots[count].0 - dots[count - 1].0 > 1e-9);
    dots.truncate(count);
    (dots.iter().enumerate())
        .map(|(rank, &(_, across, turn))| {
            [
                turn.rem_euclid(1.),
                (across - low) / wide,
                (rank as f64 + 0.5) / count as f64,
            ]
        })
        .collect()
}

/// The factors by which the unit `c² − 2` widens the reach window and
/// multiplies the count: its second reading over its first in size, and
/// its first to the power −3.
fn unit() -> (f64, f64) {
    let rests = cover::real_rests(SEVEN).expect("three real rests");
    let [first, second, _] = rests.map(|rest| (rest * rest - 2.).abs());
    (second / first, first.powi(-3))
}

/// The reach window and count after `steps` of the unit, from a count of
/// 8,000 with reach width `ratio` times the nominal climb width. The
/// ratio changes by a factor of about 1.445 per step.
fn widened(ratio: f64, steps: i32) -> (f64, usize) {
    let (wider, more) = unit();
    (
        (7. * 8000. * ratio).sqrt() * wider.powi(steps),
        (8000. * more.powi(steps)).round() as usize,
    )
}

#[test]
fn equal_windows_deal_the_crystal() {
    let count = 5000;
    let crystal = deal(None, count as u64);
    let own = dealt((7. * count as f64).sqrt(), count);
    for (p, q) in crystal.iter().zip(&own) {
        let turn = (p[0] - q[0] + 0.5).rem_euclid(1.) - 0.5;
        assert!(turn.abs() < 1e-9 && (p[1] - q[1]).abs() < 1e-9 && p[2] == q[2]);
    }
}

/// Run with:
/// `cargo test --release --features experimental --lib -- --ignored windows_widened_along_a_unit --nocapture --test-threads=1`
#[test]
#[ignore = "survey: four minutes in release"]
fn windows_widened_along_a_unit() {
    let (wider, more) = unit();
    println!("the unit widens the reach window {wider:.4} times and the count {more:.4} times");
    println!("ratio step count | whole: pair crowded near hole sheet | body sheet | caps crowded");
    let show = |name: &str, shares: &[Point]| {
        let [whole, body, caps] = read(shares);
        println!(
            "  {name:<12}{:>8} | {:.3} {:>5} {:.3} {:.3} {:.3} | {:.3} | {}",
            whole.dots,
            whole.pair,
            whole.crowded,
            whole.near,
            whole.hole,
            whole.sheet,
            body.sheet,
            caps.crowded
        );
    };
    for steps in 0..3 {
        let count = widened(1., steps).1;
        show("crystal", &deal(None, count as u64));
        for quarter in -8..=8 {
            let ratio = 2f64.powf(f64::from(quarter) / 4.);
            let (wide, count) = widened(ratio, steps);
            show(&std::format!("{ratio:.3} {steps}"), &dealt(wide, count));
        }
    }
}
