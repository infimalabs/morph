//! Grow the direct ball from zero. The box dealer sees only the final comparison.

use super::{Frame, VOLUME, cover, frame, inner, unzoomed};
use crate::experimental::quasicrystal::constant;
use std::{println, vec, vec::Vec};

type Address = [i64; 4];

// Multiplication by t + t² + t³, then removal of the whole part at t.
fn parent(f: &Frame, [k, a, b, c]: Address) -> Address {
    let last = k + a + b + c;
    let e = [last + b + c, last + c, last];
    [constant(f.powers, e).unwrap(), e[0], e[1], e[2]]
}

#[test]
fn every_small_address_reaches_zero() {
    // Four parent steps reduce the largest free coefficient outside this box.
    let f = frame::<3>();
    for a in -9..=9 {
        for b in -9..=9 {
            for c in -9..=9 {
                let mut node = [constant(f.powers, [a, b, c]).unwrap(), a, b, c];
                for _ in 0..16 {
                    if node == [0; 4] {
                        break;
                    }
                    node = parent(&f, node);
                }
                assert_eq!(node, [0; 4], "from {a} {b} {c}");
            }
        }
    }
}

// (t − 1)(A + digit), reducing t⁴ to t + 1. Only the last digit can overshoot.
fn child(f: &Frame, [k, a, b, c]: Address, digit: i64) -> Option<Address> {
    let next = [c - k - digit, k + digit + c - a, a - b, b - c];
    let [k, a, b, c] = next;
    (digit != 4 || constant(f.powers, [a, b, c]).unwrap() == k).then_some(next)
}

fn grow(f: &Frame, radius: f64) -> Vec<(f64, Address)> {
    assert!(radius >= 16.);
    let parent_limit = (0.625 * radius + 6.).powi(2);
    let mut found = vec![(0., [0; 4])];
    let mut at = 0;
    let mut digits = 0;
    let mut candidates = 0;
    while at < found.len() {
        let (r2, address) = found[at];
        at += 1;
        if r2 > parent_limit {
            continue;
        }
        // Zero's zero child is the only cycle.
        for digit in i64::from(address == [0; 4])..=4 {
            digits += 1;
            let Some(next) = child(f, address, digit) else {
                continue;
            };
            candidates += 1;
            let [_, x, y, z] = unzoomed::<3>(f, next);
            let d2 = inner([x, y, z], [x, y, z]);
            assert!((d2 - radius * radius).abs() > 1e-8);
            if d2 <= radius * radius {
                found.push((d2, next));
            }
        }
    }
    found.sort_unstable_by(|a, b| a.0.total_cmp(&b.0).then_with(|| a.1.cmp(&b.1)));
    let mut ties = 0;
    for pair in found.windows(2) {
        if pair[0].0 == pair[1].0 {
            assert!(pair[0].1 < pair[1].1);
            ties += 1;
        }
    }
    println!("radius {radius}: {digits} digits, {candidates} candidates, {ties} ties");
    found
}

#[test]
fn the_quartic_ball_grows_from_zero() {
    let f = frame::<3>();
    for n in [4096, 100_000] {
        let bulk = (f64::from(n) * f.det / VOLUME[2]).cbrt();
        let found = grow(&f, bulk.ceil() + 1.5);
        println!("{} in ball, {n} requested", found.len());
        let direct = cover::<3>(n).unwrap();
        assert!(
            found[..n as usize]
                .iter()
                .map(|p| p.1)
                .eq(direct.iter().map(|d| d.coefficients))
        );
    }
}
