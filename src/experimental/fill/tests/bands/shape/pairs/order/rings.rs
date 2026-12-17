//! A disk by one turn and the order. Find crowded rings without placing
//! dots, then compare every mark with the library on the placed disk.

use super::{CIRCLE, COUNTS, LAWS, PI, TAU, disk, spacing};
use crate::{cover, experimental::fill};
use core::ops::Range;
use std::{println, vec, vec::Vec};

const GRID: u128 = 1 << 64;
const CUT: f64 = 0.75;
const H: f64 = PI * CUT * CUT;

/// Convergents p/q of a word on the dealer's circle, including 0/1.
fn convergents(word: u64, limit: u128) -> Vec<(u128, u128)> {
    let (mut a, mut b) = (u128::from(word), GRID);
    let (mut older, mut last) = ((0, 1), (1, 0));
    let mut out = Vec::new();
    while b != 0 {
        let k = a / b;
        let next = (k * last.0 + older.0, k * last.1 + older.1);
        if next.1 > limit {
            break;
        }
        out.push(next);
        (older, last) = (last, next);
        (a, b) = (b, a % b);
    }
    out
}

/// Starting indices with s - cos(2πd)√(s²-q²) < H, s = 2i+q+1.
/// H < 2 ≤ s. Rationalize the smaller root to avoid cancellation.
fn ring(count: usize, stride: usize, d: f64) -> Range<usize> {
    if d >= 0.25 {
        return 0..0;
    }
    let q = stride as f64;
    let (sin, cos) = (TAU * d).sin_cos();
    let gap = H * H - (q * sin).powi(2);
    assert!(gap.abs() > 1e-11, "near tangency at {stride}");
    if gap < 0.0 {
        return 0..0;
    }
    let top = H + cos * gap.sqrt();
    let index = |s: f64| (s - q - 1.) * 0.5;
    let low = index((H * H + (q * cos).powi(2)) / top);
    let high = index(top / sin.powi(2));
    let end = count - stride;
    for edge in [low, high] {
        if (0.0..end as f64).contains(&edge.round()) {
            assert!((edge - edge.round()).abs() > 1e-8, "near tie at {edge}");
        }
    }
    // A negative float casts to zero. Both roots are excluded.
    ((low.floor() + 1.) as usize).min(end)..(high.ceil() as usize).min(end)
}

fn predicted(step: u64, count: usize) -> Vec<bool> {
    // The radial difference alone requires q² < 4Hn < 8n. The true
    // turn lies within one grid unit of its nearest odd word. Both ends
    // give the same convergents as far as needed in these deals.
    let limit = (8 * count).isqrt().min(count - 1) as u128;
    let fractions = convergents(step - 1, limit);
    assert_eq!(fractions, convergents(step + 1, limit));
    let mut marks = vec![false; count];
    for (p, q) in fractions {
        let delta = (q * u128::from(step)).abs_diff(p * GRID);
        assert!(delta > q, "bracket straddles {p}/{q}");
        for k in 1..=limit / q {
            // Legendre: the unreduced stride kq needs k² q |qα-p| < 1/2.
            if k * k * q * (delta - q) >= GRID / 2 {
                break;
            }
            let stride = (k * q) as usize;
            let [near, far] = [delta - q, delta + q]
                .map(|error| ring(count, stride, (k * error) as f64 / CIRCLE));
            // Separation increases with angular error. If both ends
            // agree, rounding the step changes no mark on this ring.
            assert_eq!(near, far, "rounding at stride {stride} of {count}");
            marks[near.clone()].fill(true);
            marks[near.start + stride..near.end + stride].fill(true);
        }
    }
    marks
}

fn compare<const D: usize>(name: &str, law: [i64; D], count: u64) {
    let dealer = cover::powers(law).unwrap();
    for (which, &step) in dealer.steps().iter().enumerate() {
        let expected = predicted(step, count as usize);
        let dots: Vec<_> = (0..count)
            .map(|i| {
                let shares = dealer.dot(i, count);
                disk(shares[which], shares[D - 1])
            })
            .collect();
        let dealt = fill::crowded(&dots, CUT * spacing(dots.len()));
        let total = |marks: &[bool]| marks.iter().filter(|&&mark| mark).count();
        let changed = expected.iter().zip(&dealt).position(|(a, b)| a != b);
        println!(
            "{name} turn {} of {count}: predicted {}, dealt {}",
            which + 1,
            total(&expected),
            total(&dealt)
        );
        assert_eq!(changed, None, "{name} turn {} of {count}", which + 1);
    }
}

fn disks(count: u64) {
    compare("golden", [-1, -1], count);
    compare("silver", [-1, -2], count);
    for (name, law) in LAWS {
        compare(name, law, count);
    }
}

#[test]
fn rings_include_the_centre_exceptions_and_clip_at_the_last_dot() {
    // [0;4,4,…] misses at stride one. [0;2,2,1,2,1,…] hits at stride two.
    assert!(ring(10, 1, 5_f64.sqrt() - 2.).is_empty());
    let d = 2. / 3_f64.sqrt() - 1.;
    assert!(ring(2, 2, d).is_empty());
    assert_eq!(ring(3, 2, d), 0..1);
    disks(2_000);
}

#[test]
#[ignore = "survey: compare all marks on twenty-four dealt disks"]
fn crowded_rings_against_the_dealt_disks() {
    for count in COUNTS {
        disks(count);
    }
}
