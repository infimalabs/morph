//! Golden and plastic parts under an unknown polynomial drift. Taking k
//! differences removes every polynomial of degree below k, and on these two
//! laws one difference is a pure delay: φ − 1 = φ⁻¹ and ρ − 1 = ρ⁻⁴ give
//! (E − 1)g = E⁻¹g and (E − 1)p = E⁻⁴p. The five-word split of the differenced
//! words returns both states k delays before the window; stepping each law
//! forward restores them, so 5 + k words suffice and nothing is divided.
use super::{Parts, golden_step, plastic_step, split};
use core::ops::RangeInclusive;

/// Ticks by which one difference delays a golden and a plastic history.
const DELAYS: [usize; 2] = [1, 4];
/// Words the split reads.
const WORDS: usize = 5;
/// Most differences taken; each removes one more polynomial degree.
const DIFFERENCES: usize = 3;
/// Signed grids for the five seeds and for the drift coefficients.
const SEEDS: RangeInclusive<i64> = -1..=1;
const DRIFTS: RangeInclusive<i64> = -2..=2;

/// The `k`-th difference of `s`, `k` words shorter.
fn difference(s: &[i64], k: usize) -> Vec<i64> {
    let mut d = s.to_vec();
    for _ in 0..k {
        d = d.windows(2).map(|w| w[1] - w[0]).collect();
    }
    d
}

/// The parts at the first of `WORDS + k` words, under any drift below degree `k`.
fn read(s: &[i64], k: usize) -> Parts {
    let mut parts = split(difference(s, k).try_into().unwrap());
    for _ in 0..DELAYS[0] * k {
        parts.golden = golden_step(parts.golden).unwrap();
    }
    for _ in 0..DELAYS[1] * k {
        parts.plastic = plastic_step(parts.plastic).unwrap();
    }
    parts
}

/// The word after `WORDS + k` revealed words, once `k` differences remove drift.
fn next(revealed: &[i64], k: usize) -> i128 {
    let mut parts = split(difference(revealed, k).try_into().unwrap());
    for _ in 0..WORDS {
        parts = parts.step().unwrap();
    }
    // The k-th difference ending at the next word is that word plus a fixed
    // combination of the last k revealed words: evaluate it with the word at zero.
    let mut padded = revealed[revealed.len() - k..].to_vec();
    padded.push(0);
    parts.sample().unwrap() - i128::from(difference(&padded, k)[0])
}

/// Every `n`-tuple over `values`.
fn grid(values: RangeInclusive<i64>, n: usize) -> Vec<Vec<i64>> {
    (0..n).fold(vec![Vec::new()], |tuples, _| {
        tuples
            .iter()
            .flat_map(|t| {
                values
                    .clone()
                    .map(|v| t.iter().copied().chain([v]).collect())
            })
            .collect()
    })
}

/// n choose j; each partial product is itself a binomial coefficient.
fn binomial(n: usize, j: usize) -> i64 {
    if j > n {
        return 0;
    }
    (0..j).fold(1, |b, i| b * (n - i) as i64 / (i + 1) as i64)
}

#[test]
fn quadratic_drift_starting_at_tick_zero() {
    let clean = [3, 7, 3, 13, 15, 24, 41, 60];
    let words: [i64; 8] = core::array::from_fn(|i| clean[i] + binomial(i, 2));
    assert_eq!(words[..3], [3, 7, 4]);
    let parts = read(&words, 3);
    assert_eq!(parts.golden, [2, 3]);
    assert_eq!(parts.plastic, [1, 4, -2]);
    assert_eq!(next(&words, 3), 127); // 89 golden + 10 plastic + 28 drift
}

pub(super) fn run() {
    let mut reads = 0;
    for k in 0..=DIFFERENCES {
        for seeds in grid(SEEDS, WORDS) {
            let seeds: Vec<i128> = seeds.into_iter().map(i128::from).collect();
            let start = Parts {
                golden: [seeds[0], seeds[1]],
                plastic: [seeds[2], seeds[3], seeds[4]],
            };
            // Integer coefficients on the binomial basis give every
            // integer-valued polynomial of degree below k.
            for coefficients in grid(DRIFTS, k) {
                let mut parts = start;
                let s: Vec<i64> = (0..WORDS + k)
                    .map(|n| {
                        let drift: i64 = coefficients
                            .iter()
                            .enumerate()
                            .map(|(j, c)| c * binomial(n, j))
                            .sum();
                        let word = i64::try_from(parts.sample().unwrap()).unwrap() + drift;
                        parts = parts.step().unwrap();
                        word
                    })
                    .collect();
                assert_eq!(read(&s, k), start);
                reads += 1;
            }
        }
    }
    println!(
        "golden + plastic under drift below degree k = 0..={DIFFERENCES}: {reads} reads of 5 + k words recover every seed exactly"
    );
}

/// Mean absolute error of `next` on every window of `scored`, for each k.
pub(super) fn measured(scored: &[i64]) {
    let errors: [f64; DIFFERENCES + 1] = core::array::from_fn(|k| {
        let windows = scored.windows(WORDS + k + 1);
        let count = windows.len();
        let error: i128 = windows
            .map(|w| {
                let (revealed, target) = w.split_at(WORDS + k);
                (i128::from(target[0]) - next(revealed, k)).abs()
            })
            .sum();
        error as f64 / count as f64
    });
    println!(
        "same laws after k = 0..={DIFFERENCES} differences remove drift: mean absolute error {errors:.3?}"
    );
}
