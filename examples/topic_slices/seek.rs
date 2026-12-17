//! Optional timing for the topic replay. Both methods start with the same widths.
use morph::partition::Partition;
use std::hint::black_box;
use std::time::Instant;

fn ends(widths: &[u64]) -> Vec<u64> {
    let mut sum = 0_u64;
    widths
        .iter()
        .map(|width| {
            sum = sum.checked_add(*width).unwrap();
            sum
        })
        .collect()
}

fn direct(widths: &[u64], mut position: u64) -> Option<(usize, u64)> {
    for (index, &width) in widths.iter().enumerate() {
        if position < width {
            return Some((index, position));
        }
        position -= width;
    }
    None
}

fn sample(mut run: impl FnMut()) -> f64 {
    let start = Instant::now();
    run();
    start.elapsed().as_secs_f64() * 1e9
}

fn indexed_batch(widths: &[u64], ranks: &[u64], batch: usize) {
    for queries in ranks.chunks_exact(batch) {
        let owned = ends(black_box(widths));
        let view = Partition::from_ends(black_box(&owned)).unwrap();
        for &position in queries {
            black_box(view.locate(position));
        }
    }
}

pub(super) fn run(widths: &[u64]) {
    let owned = ends(widths);
    let view = Partition::from_ends(&owned).unwrap();
    if view.total() == 0 {
        println!("No addressable units to time.");
        return;
    }
    // Same deterministic uniform-by-byte query stream for every method.
    let mut seed = 1_u64;
    let ranks: Vec<_> = (0..8192)
        .map(|_| {
            seed = seed.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1);
            ((u128::from(seed) * u128::from(view.total())) >> 64) as u64
        })
        .collect();
    for &position in ranks.iter().chain([view.total()].iter()) {
        assert_eq!(direct(widths, position), view.locate(position));
    }
    let direct_run = || {
        for &position in black_box(&ranks) {
            black_box(direct(black_box(widths), position));
        }
    };
    let reused_run = || {
        let reused = black_box(view);
        for &position in black_box(&ranks) {
            black_box(reused.locate(position));
        }
    };
    println!("median ns/seek (9 samples); one fresh validated index per batch");
    println!("batch   direct   indexed+setup   already indexed");
    for batch in [1, 4, 16, 64, 256] {
        let build_run = || indexed_batch(widths, black_box(&ranks), batch);
        let runs: [&dyn Fn(); 3] = [&direct_run, &build_run, &reused_run];
        let mut times = [[0.0; 3]; 9];
        for run in runs {
            run();
        }
        for (j, round) in times.iter_mut().enumerate() {
            for k in 0..3 {
                let arm = (j + k) % 3;
                round[arm] = sample(runs[arm]) / ranks.len() as f64;
            }
        }
        let [scan, build, reused] = [0, 1, 2].map(|arm| {
            let mut samples = times.map(|round| round[arm]);
            samples.sort_by(f64::total_cmp);
            samples[4]
        });
        println!("{batch:5} {scan:8.2} {build:15.2} {reused:17.2}");
    }
}

#[test]
fn three_titles_fit_one_whole_but_the_next_owns_byte_six() {
    let widths = ["red", "green", "blue"].map(|title| title.len() as u64);
    check_cut(&widths, 6, (1, 3), 3..8);
}

#[cfg(test)]
fn check_cut(widths: &[u64], limit: u64, expected: (usize, u64), title: std::ops::Range<u64>) {
    let owned = ends(widths);
    let p = Partition::from_ends(&owned).unwrap();
    assert_eq!(p.total() / 2, limit);
    let (i, offset) = direct(widths, limit).unwrap();
    assert_eq!((i, offset), expected);
    assert_eq!(p.prefix_len(limit), i);
    assert_eq!(p.locate(limit), Some((i, offset)));
    assert_eq!(p.locate(title.start), Some((i, 0)));
    assert_eq!(p.range(i), Some(title));
    assert_eq!(p.rank((i, offset)), Some(limit));
}
