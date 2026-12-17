//! Repeat the winning delay's signed errors, not the errors of a fixed lag.
use super::{Lags, TRIAL, WARMUP, draw, shuffle};

#[derive(Debug, Default)]
struct Report {
    scored: usize,
    used: usize,
    // Zero correction, unconditional correction, prior savings only.
    loss: [u128; 3],
}

fn compare(label: &str, words: impl IntoIterator<Item = Option<i64>>) -> Report {
    let mut parent = Lags::new();
    let mut child = Lags::new();
    let mut savings = [0_i128; TRIAL];
    let mut net = 0;
    let mut report = Report::default();
    for receipt in words {
        let Some(actual) = receipt else {
            parent.restart();
            child.restart();
            savings.fill(0);
            net = 0;
            continue;
        };
        let base = parent.choose();
        let correction = child.choose();
        let use_it = child.seen >= WARMUP + TRIAL && net > 0;

        let word = i128::from(actual);
        parent.settle(word);
        let Some(prediction) = base else {
            continue;
        };
        let error = word - prediction;
        if let Some(delta) = correction {
            let before = error.abs();
            let after = (error - delta).abs();
            report.scored += 1;
            report.used += usize::from(use_it);
            report.loss[0] += before as u128;
            report.loss[1] += after as u128;
            report.loss[2] += if use_it { after } else { before } as u128;
            let slot = &mut savings[child.seen % TRIAL];
            net -= *slot;
            *slot = before - after;
            net += *slot;
        }
        child.settle(error);
    }
    println!("{label}: {report:?}");
    for (layer, race) in [("words", &parent), ("errors", &child)] {
        println!("  {layer} choices {:?}, ties {}", race.choices, race.ties);
    }
    report
}

#[test]
fn blind_correction_extrapolates_a_slope_but_hurts_a_walk() {
    let counters = (0..60).flat_map(|t| (0..5).map(move |j| Some(1000 * j + t)));
    let rising = compare("five counters", counters);
    assert_eq!((rising.scored, rising.used), (156, 96));
    assert_eq!(rising.loss, [156, 0, 60]);
    let flat = compare("constant", [Some(7); 300]);
    assert_eq!((flat.loss, flat.used), ([0; 3], 0));

    let (mut state, mut level) = (1, 0);
    let walk = (0..5000).map(|_| {
        level += i64::from(draw(&mut state) >> 27) - 16;
        Some(level)
    });
    assert_eq!(compare("seeded walk", walk).loss, [39_148, 51_583, 39_246]);
}

#[test]
fn blind_correction_uses_only_prior_savings_and_restarts_after_a_gap() {
    // Right at the first allowed correction a rising counter stops. The
    // preceding 60 gains compel the wrong forecast despite the flat receipt.
    let end = (2 * WARMUP + TRIAL) as i64;
    let run = (0..end).map(Some).chain([Some(end - 1)]);
    let twice = compare("stop, gap, stop", run.clone().chain([None]).chain(run));
    assert_eq!((twice.scored, twice.used), (122, 2));
    assert_eq!(twice.loss, [120, 2, 122]);
}

#[test]
#[ignore = "pipe the verified Rennes CSV on stdin"]
fn blind_correction_on_rennes() {
    let mut rows = super::super::rennes::recording();
    let ordered = compare("ordered", rows.as_flattened().iter().copied().map(Some));
    let sum = compare("sum", rows.iter().map(|r| Some(r.iter().sum())));
    let mut state = 1;
    for row in &mut rows {
        shuffle(row, &mut state);
    }
    let mixed = compare("shuffled", rows.as_flattened().iter().copied().map(Some));
    assert_eq!(ordered.loss, [63_071_149, 9_769_109, 9_996_554]);
    assert_eq!(sum.loss, [4_755_584, 5_990_577, 4_803_372]);
    assert_eq!(mixed.loss, [23_123_237_068, 35_978_149_470, 23_129_019_858]);
}
