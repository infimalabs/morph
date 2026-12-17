//! Replay the documented Linux GPU buddy block shapes, not the allocator.
//! Unit: 4-KiB pages. The host supplies legal free ranges and requested topology.

use morph::{partition::Partition, split::Weights};
use std::ops::Range;

const M4: u64 = 1024;
const M16: u64 = 4 * M4;
const G1: u64 = 64 * M16;

fn ladder(i: usize, j: usize) -> Vec<u64> {
    let mut r = vec![1; j];
    while r[r.len() - 1] < M16 {
        let n = r.len();
        r.push(r[n - i] + r[n - j]);
    }
    // Split the top rung, then its first child; rejoin by the saved boundaries.
    let n = r.len() - 1;
    let ends = [r[n - 2 * i], r[n - i], r[n]];
    let leaves = Partition::from_ends(&ends).unwrap();
    assert_eq!(ends[1] - ends[0], r[n - i - j]);
    assert_eq!(ends[2] - ends[1], r[n - j]);
    assert_eq!(leaves.locate(ends[1]), Some((2, 0)));
    assert_eq!(leaves.rank((2, r[n - j] - 1)), Some(r[n] - 1));
    r
}

struct Case<'a> {
    name: &'a str,
    holes: &'a [Range<u64>],
    pages: u64,
    minimum: u64,
    contiguous: bool,
}

// Each fixture requires either one block or two equal blocks. Give every arm
// the same placement hint (highest end in each slot), even though a real tree
// may not be able to place an arbitrary size class at that address.
fn replay(case: &Case, name: &str, round: impl Fn(u64) -> u64) -> bool {
    let weights = Weights::of(&[1.0, 1.0][..case.holes.len()]).unwrap();
    let mut prev = 0;
    let mut proposed = 0;
    let mut previous_end = None;
    let mut fits = true;
    for (end, hole) in weights.ends(case.pages).zip(case.holes) {
        let width = round(end - prev);
        proposed += width;
        prev = end;
        let start = hole.end.checked_sub(width);
        fits &= start.is_some_and(|s| {
            s >= hole.start
                && s % case.minimum == 0
                && width >= case.minimum
                && width.is_power_of_two()
                && s % width == 0
                && (!case.contiguous || previous_end.is_none_or(|e| e == s))
        });
        previous_end = Some(hole.end);
    }
    // The source checks available bytes before and after: extra pages cannot
    // be silently charged to the caller even if the larger block fits.
    assert_eq!(prev, case.pages);
    let valid = fits && proposed == case.pages;
    println!(
        "{} / {name}: proposed +{} pages; committed {} blocks, {} pages",
        case.name,
        proposed - case.pages,
        if valid { case.holes.len() } else { 0 },
        if valid { case.pages } else { 0 }
    );
    valid
}

fn main() {
    let top = 0..G1;
    let holes = [M4..2 * M4, 3 * M4..M16];
    let aligned = Case {
        name: "16 MiB at top",
        holes: std::slice::from_ref(&top),
        pages: M16,
        minimum: M16,
        contiguous: true,
    };
    let scatter = Case {
        name: "8 MiB scattered",
        holes: &holes,
        pages: 2 * M4,
        minimum: M4,
        contiguous: false,
    };
    let contiguous = Case {
        name: "8 MiB contiguous",
        contiguous: true,
        ..scatter
    };
    for (name, i, j) in [("binary", 1, 1), ("Fibonacci", 1, 2), ("Padovan", 2, 3)] {
        let r = ladder(i, j);
        let ceil = |pages: u64| r[r.partition_point(|&x| x < pages)];
        let waste: u64 = (1..=M16).map(|p| ceil(p) - p).sum();
        println!("{name}: {waste} excess pages over independent requests 1..={M16} (sizes only)");
        assert_eq!(replay(&aligned, name, ceil), i == j);
        assert_eq!(replay(&scatter, name, ceil), i == j);
        assert!(!replay(&contiguous, name, ceil));
    }
    // No class round-up. Weights::ends supplies lengths, NOT physical locations.
    assert!(replay(&aligned, "root ends", |p| p));
    assert!(replay(&scatter, "root ends", |p| p));
    assert!(!replay(&contiguous, "root ends", |p| p));
}
