//! Two prices: convert bits to a staffing vote; price a one-time alternative to waiting.

use super::innovation::{Signal, trial};
use super::throttle::{START, STATIONS};
use crate::{DAY, MOVES, WARM};

const GRID: [f64; 9] = [
    1.0 / 256.0,
    1.0 / 64.0,
    1.0 / 16.0,
    0.25,
    1.0,
    4.0,
    16.0,
    64.0,
    256.0,
];
const N: usize = GRID.len() + 1;

/// Work represented by a job-count error, divided by its centered geometric surprise.
/// Only the first (unscored) day enters; one job needs one worker-minute in this model.
fn from_day(day: &[u64]) -> Option<f64> {
    let mut bits = 0.0;
    let mut units = 0;
    for pair in day.windows(2) {
        let mean = pair[0].max(1);
        let error = pair[1].abs_diff(mean);
        units += error;
        bits += error as f64 * (1.0 / mean as f64).ln_1p() / std::f64::consts::LN_2;
    }
    (units != 0).then(|| units as f64 / bits)
}

fn best(row: &[u128; N]) -> usize {
    (0..GRID.len()).min_by_key(|&i| row[i]).unwrap()
}

pub(crate) fn print(jobs: &[u64]) {
    let rate =
        from_day(&jobs[..DAY]).expect("day one must contain a forecast error to identify a rate");
    println!(
        "Work per bit: fixed grid {GRID:?}, then day-one rate {rate:.6}. No caller setting. One job takes one worker-minute; one geometric forecast with previous count as mean (floor one). Same first-day history available to every arm. Day-one calibration is done once before deciding for day two."
    );
    println!(
        "Service bill on days 2–7 through drain; horizon {}, spare stations {:?}, start {}, warm-ups {WARM:?}, move prices {MOVES:?}. One acting pool per policy; no probes or shadow pools. Compute is not priced into service.",
        crate::HORIZON,
        STATIONS,
        STATIONS[START]
    );
    let mut pooled = [0; N];
    let mut separate = 0;
    for (name, signal) in [
        ("centered arrivals", Signal::CenteredArrivals),
        ("centered bill", Signal::CenteredBill),
        ("raw bill", Signal::RawBill),
    ] {
        let mut sums = [0; N];
        let mut worst = [f64::NEG_INFINITY; N];
        println!(
            "{name}: warm move | bills in grid order then calibrated | best swept rate | calibrated minus best"
        );
        for warm in WARM {
            for moving in MOVES {
                let bills = std::array::from_fn(|i| {
                    let r = GRID.get(i).copied().unwrap_or(rate);
                    trial(jobs, warm, moving, signal, r, false).bill
                });
                let winner = best(&bills);
                let least = bills[winner];
                separate += least;
                for (i, bill) in bills.into_iter().enumerate() {
                    sums[i] += bill;
                    pooled[i] += bill;
                    worst[i] = worst[i].max(crate::percent(bill as i128 - least as i128, least));
                }
                println!(
                    "{warm:>2} {moving:>2} | {bills:?} | {} | {:+}",
                    GRID[winner],
                    bills[N - 1] as i128 - least as i128
                );
            }
        }
        let winner = best(&sums);
        println!(
            "{name} totals {sums:?}; best common swept rate {}",
            GRID[winner]
        );
        println!(
            "Largest percentage excess in any of the 16 cases, same column order: {worst:.2?}"
        );
    }
    let winner = best(&pooled);
    println!(
        "Equal weight per receiver and scenario: common rate {}, total {}; case-specific swept rates {separate}; day-one calibration {}. Not independent weeks.",
        GRID[winner],
        pooled[winner],
        pooled[N - 1]
    );
    waiting();
}

/// Buy before renting on day `at` if the need still exists. No future information.
fn cost(buy: usize, at: usize, need: usize) -> usize {
    if need < at { need } else { at - 1 + buy }
}

fn waiting() {
    // Small enough to print the complete decision table. Integer masses avoid sampling error.
    const B: usize = 4;
    let days =
        std::array::from_fn::<_, B, _>(|i| (B - 1).pow((B - 1 - i) as u32) * B.pow(i as u32));
    let mass: usize = days.iter().sum();
    let long = 2 * B - 1;
    println!(
        "Wait: rent 1 per day, buy {B} once before service. Unknown duration fixed independently of the draw. Buy days 1..={B} drawn with masses {days:?}/{mass}; fixed buys on day {B}. No fitted odds or random seed."
    );
    println!("need | oracle | costs by buy day | fixed | expected | worst single draw");
    for need in 1..=long {
        let row = std::array::from_fn::<_, B, _>(|i| cost(B, i + 1, need));
        let expected: usize = row.iter().zip(days).map(|(c, w)| c * w).sum();
        let opt = need.min(B);
        assert_eq!(expected, B.pow(B as u32) * opt);
        println!(
            "{need} | {opt} | {row:?} | {} | {expected}/{mass} | {}",
            row[B - 1],
            row.iter().max().unwrap()
        );
    }
    // Dual witness on durations 1..B-1 and 2B-1. Day > long is equivalent to never
    // buying on this witness. All later durations have the same costs for our two rules.
    let duration_mass = |n: usize| {
        if n < B {
            B.pow((B - 1 - n) as u32) * (B - 1).pow((n - 1) as u32)
        } else if n == long {
            (B - 1).pow((B - 1) as u32)
        } else {
            0
        }
    };
    let oracle: usize = (1..=long).map(|n| duration_mass(n) * n.min(B)).sum();
    let lower = (1..=long + 1)
        .map(|at| {
            (1..=long)
                .map(|n| duration_mass(n) * cost(B, at, n))
                .sum::<usize>()
        })
        .min()
        .unwrap();
    assert_eq!(lower * mass, B.pow(B as u32) * oracle);
    println!(
        "Worst cost / oracle: fixed {long}/{B}, random expectation {lower}/{oracle} (matching lower bound for any online rule); worst individual draw {B}/1. Longer durations tie the last row for these rules."
    );
}
