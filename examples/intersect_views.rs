//! Intersection cardinality on one frozen rank space. No source identities or policy in a mask.
use std::{hint::black_box, ops::Range, time::Instant};

#[path = "intersect_views/late.rs"]
mod late;

type Runs = Vec<Range<usize>>;

// Canonical disjoint, nonempty true runs. The point-predicate oracle never uses these ends.
fn runs(n: usize, test: impl Fn(usize) -> bool) -> Runs {
    let mut result = Vec::new();
    let mut start = None;
    for i in 0..=n {
        if i < n && test(i) {
            start.get_or_insert(i);
        } else if let Some(s) = start.take() {
            result.push(s..i);
        }
    }
    result
}

fn sweep(mut a: &[Range<usize>], mut b: &[Range<usize>]) -> usize {
    let mut count = 0;
    while let ([x, xs @ ..], [y, ys @ ..]) = (a, b) {
        count += x.end.min(y.end).saturating_sub(x.start.max(y.start));
        if x.end <= y.end {
            a = xs;
        }
        if y.end <= x.end {
            b = ys;
        }
    }
    count
}

// Binary-search the longer run list once per query run; visit subsequent overlaps only.
fn indexed(a: &[Range<usize>], b: &[Range<usize>]) -> usize {
    let (query, index) = if a.len() <= b.len() { (a, b) } else { (b, a) };
    let mut count = 0;
    for x in query {
        let first = index.partition_point(|y| y.end <= x.start);
        for y in &index[first..] {
            if y.start >= x.end {
                break;
            }
            count += x.end.min(y.end) - x.start.max(y.start);
        }
    }
    count
}

fn pack(n: usize, runs: &[Range<usize>]) -> Vec<u64> {
    let mut words = vec![0; n.div_ceil(64)];
    for r in runs {
        let lo = r.start / 64;
        let hi = (r.end - 1) / 64;
        let left = u64::MAX << (r.start % 64);
        let right = u64::MAX >> (63 - (r.end - 1) % 64);
        if lo == hi {
            words[lo] |= left & right;
        } else {
            words[lo] |= left;
            words[lo + 1..hi].fill(u64::MAX);
            words[hi] |= right;
        }
    }
    words
}

fn pop(a: &[u64], b: &[u64]) -> usize {
    a.iter()
        .zip(b)
        .map(|(x, y)| (x & y).count_ones() as usize)
        .sum()
}

fn compare(name: &str, n: usize, a: impl Fn(usize) -> bool, b: impl Fn(usize) -> bool) {
    let exact = (0..n).filter(|&i| a(i) && b(i)).count();
    let (ra, rb) = (runs(n, a), runs(n, b));
    let (wa, wb) = (pack(n, &ra), pack(n, &rb));
    let query = |arm| match arm {
        0 => sweep(black_box(&ra), black_box(&rb)),
        1 => indexed(black_box(&ra), black_box(&rb)),
        2 => pop(black_box(&wa), black_box(&wb)),
        _ => pop(&pack(n, black_box(&ra)), &pack(n, black_box(&rb))),
    };
    // Same input for all arms. Packing arm includes both allocations, fills and drops.
    let mut samples = [[0.0; 4]; 9];
    let repeats = (200_000 / (ra.len() + rb.len() + wa.len()).max(1)).max(8);
    for arm in 0..4 {
        assert_eq!(query(arm), exact);
    }
    for (sample, row) in samples.iter_mut().enumerate() {
        for offset in 0..4 {
            let arm = (sample + offset) % 4;
            let start = Instant::now();
            for _ in 0..repeats {
                black_box(query(arm));
            }
            row[arm] = start.elapsed().as_secs_f64() * 1e9 / repeats as f64;
        }
    }
    let ns = [0, 1, 2, 3].map(|arm| {
        let mut v: [f64; 9] = std::array::from_fn(|i| samples[i][arm]);
        v.sort_by(f64::total_cmp);
        v[4]
    });
    println!(
        "{name}: n={n}, runs={}/{}, count={exact}, median ns={ns:.1?}",
        ra.len(),
        rb.len()
    );
}

fn main() {
    let selected: [bool; 256] = std::array::from_fn(|i| i % 3 == 0);
    if std::env::args().nth(1).as_deref() == Some("--late") {
        late::run(&selected);
        return;
    }
    println!(
        "[run sweep, indexed probes, cached word AND/popcount, pack both + AND] ns/intersection"
    );
    compare(
        "every third rank and newest 64",
        selected.len(),
        |i| selected[i],
        |i| i >= 192,
    );
    let n = 65_539; // Non-word-aligned final edge; use the last rank in both controls.
    compare("two broad bands", n, |i| i >= n / 3, |i| i >= n / 2);
    compare("one late window", n, |i| i >= n - 7, |i| i % 2 == 0);
    compare("short runs", n, |i| i % 2 == 0, |i| i % 3 != 1);

    // Only the last 64 arrivals are certainly eligible; the previous 32 are unassessed.
    let known = runs(selected.len(), |i| i >= 192);
    let possible = runs(selected.len(), |i| i >= 160);
    let members = runs(selected.len(), |i| selected[i]);
    println!(
        "uncertain eligibility: {}..={} matches",
        sweep(&members, &known),
        sweep(&members, &possible)
    );
}
