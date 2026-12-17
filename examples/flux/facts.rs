//! Mistakes in the shadow model only. Price the recommended spare stations on
//! one unchanged acting pool; changing the scorer as well would hide the error.
use super::ranking::{at, pick, scored, shadows};
use super::throttle::{START, STATIONS};
use crate::Tariff;
use crate::{DAY, Week};

const WARM: u64 = 10;
const MOVE: u64 = 4;

/// At physical boundary t the shadow clock has completed floor(t * num / den) bins.
/// Requests for that index use only earlier bins, never the bin in progress.
fn realized(truth: &Week, model: &Week, tariff: Tariff, num: usize, den: usize) -> u128 {
    let history = shadows(model, tariff, &mut 0);
    let picks: Vec<_> = (1..model.jobs.len().div_ceil(DAY))
        .map(|day| pick(&history, day, false))
        .collect();
    scored(truth, MOVE, &mut 0, |now| {
        let t = (now.min(truth.jobs.len() - 1) * num / den).min(model.jobs.len() - 1);
        if t < DAY {
            STATIONS[START]
        } else {
            at(&history[picks[t / DAY - 1]].0, t)
        }
    })
}

pub(crate) fn print(name: &str, jobs: &[u64]) {
    println!("Host facts on {name}: the same arrivals, pool and bill for every recommendation.");
    if jobs.len() <= DAY {
        println!("No scored decision before day two.");
        return;
    }
    let truth = Week::new(WARM, jobs, &[]);
    let right = realized(&truth, &truth, MOVE.into(), 1, 1);
    println!(
        "Correct model: ready at {WARM} minutes, price {MOVE} per move, one job per worker-minute, one minute per bin, unit rent and wait. Bill {right}."
    );
    println!(
        "One shadow fact varied | half: true bill (difference) | double: true bill (difference)"
    );
    let row = |label: &str, half: u128, twice: u128| {
        println!(
            "{label}: {half} ({:+}) | {twice} ({:+})",
            half as i128 - right as i128,
            twice as i128 - right as i128
        );
    };
    let price = |paid, waited, moved| {
        realized(
            &truth,
            &truth,
            Tariff {
                paid,
                waited,
                moved,
            },
            1,
            1,
        )
    };
    row("move price", price(1, 1, MOVE / 2), price(1, 1, MOVE * 2));
    // Twice all numerators removes a denominator of two exactly.
    row("wait price", price(2, 1, 2 * MOVE), price(1, 2, MOVE));
    row("worker rent", price(1, 2, 2 * MOVE), price(2, 1, MOVE));
    let model = |warm, counts: &[u64], num, den| {
        realized(&truth, &Week::new(warm, counts, &[]), MOVE.into(), num, den)
    };
    row(
        "warm-up",
        model(WARM / 2, jobs, 1, 1),
        model(2 * WARM, jobs, 1, 1),
    );
    // Convert counts to indivisible work units without rounding every odd bin down.
    let mut remainder = 0;
    let half = jobs
        .iter()
        .map(|&n| {
            let units = u128::from(n) + remainder;
            remainder = units % 2;
            (units / 2) as u64
        })
        .collect::<Vec<_>>();
    let twice = jobs.iter().map(|&n| n.strict_mul(2)).collect::<Vec<_>>();
    row(
        "work per reported job",
        model(WARM, &half, 1, 1),
        model(WARM, &twice, 1, 1),
    );
    // Half a minute per source row: complete one shadow minute every two rows.
    // Two minutes per row: place its reported count at the end of the pair.
    let compressed = jobs
        .chunks(2)
        .map(|pair| pair[0].strict_add(pair.get(1).copied().unwrap_or(0)))
        .collect::<Vec<_>>();
    let stretched = jobs.iter().flat_map(|&n| [0, n]).collect::<Vec<_>>();
    row(
        "minutes per input bin",
        model(WARM, &compressed, 1, 2),
        model(WARM, &stretched, 2, 1),
    );
}
