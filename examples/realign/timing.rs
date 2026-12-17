//! Compare evaluators without changing the adaptive reader's policy.
use super::{Mode, Reader, Score, fixtures, next_word, run};
use crate::specialized::{check_boundaries, evaluate, table_bytes};
use std::{collections::BTreeSet, hint::black_box, time::Instant};

type Fixture = (&'static str, Vec<i64>, Option<usize>);
type Forecast = Option<i64>;

struct Call<'a> {
    law: usize,
    evidence: &'a [i64],
}

#[derive(Default)]
struct Trace<'a> {
    laws: Vec<Vec<i64>>,
    calls: Vec<Call<'a>>,
    peak: usize,
    ranks: BTreeSet<usize>,
}

fn tapes() -> [Fixture; 7] {
    let [a, b, c, d, e, f] = fixtures();
    let mut changed = run(&[-1, -1, 1], &[1, 1], 24).unwrap();
    changed.extend(run(&[-1, -1, 0, 1], &[1, 2, 4], 24).unwrap());
    [a, b, c, d, e, f, ("golden to plastic", changed, Some(24))]
}

fn capture(input: &[Fixture]) -> Trace<'_> {
    let mut trace = Trace::default();
    for (name, words, _) in input {
        let mut generic = Reader::new(Mode::Adaptive);
        let mut specialized = Reader::new(Mode::Adaptive);
        for (t, &word) in words.iter().enumerate() {
            let left = generic.push_using(t, word, |law, evidence| {
                if trace.laws.last().is_none_or(|prev| prev != law) {
                    trace.laws.push(law.to_vec());
                }
                trace.ranks.insert(law.len() - 1);
                trace.calls.push(Call {
                    law: trace.laws.len() - 1,
                    evidence: &words[t + 1 - evidence.len()..=t],
                });
                next_word(law, evidence)
            });
            let right = specialized.push_using(t, word, evaluate);
            assert_eq!(left, right, "{name}, delivery {t}");
            trace.peak = trace.peak.max(left.state_words);
        }
    }
    trace
}

fn forecasts(trace: &Trace<'_>, eval: impl Fn(&[i64], &[i64]) -> Forecast) {
    for call in &trace.calls {
        black_box(eval(&trace.laws[call.law], call.evidence));
    }
}

fn read(input: &[Fixture], eval: impl Fn(&[i64], &[i64]) -> Forecast + Copy) {
    for (_, words, edge) in input {
        let mut reader = Reader::new(Mode::Adaptive);
        let mut score = Score::default();
        for (t, &word) in words.iter().enumerate() {
            score.record(t, *edge, &reader.push_using(t, word, eval));
        }
        black_box(score);
    }
}

fn paired<const N: usize>(mut left: impl FnMut(), mut right: impl FnMut()) -> [[u128; 2]; 8] {
    fn measure<const N: usize>(run: &mut impl FnMut()) -> u128 {
        let start = Instant::now();
        for _ in 0..N {
            run();
        }
        start.elapsed().as_nanos()
    }
    // Warm both paths before alternating their position within each pair.
    left();
    right();
    std::array::from_fn(|i| {
        if i % 2 == 0 {
            [measure::<N>(&mut left), measure::<N>(&mut right)]
        } else {
            let second = measure::<N>(&mut right);
            [measure::<N>(&mut left), second]
        }
    })
}

pub(crate) fn compare_evaluators() {
    check_boundaries();
    let input = tapes();
    let trace = capture(&input);
    let ticks: usize = input.iter().map(|(_, words, _)| words.len()).sum();
    println!(
        "Parity: {ticks} adaptive deliveries, {} forecast calls, ranks {:?}, peak live state {} words in both arms.",
        trace.calls.len(),
        trace.ranks,
        trace.peak
    );
    println!(
        "Boundary parity: rank zero, orders 1–24, generic fallback at 25, short history, invalid leading term, checked overflow."
    );
    let exe_bytes = std::env::current_exe()
        .and_then(std::fs::metadata)
        .map(|m| m.len())
        .ok();
    println!(
        "Dispatch table: {} bytes, excluding function bodies; executable including both arms: {exe_bytes:?} bytes.",
        table_bytes()
    );
    let eval = paired::<256>(
        || forecasts(black_box(&trace), next_word),
        || forecasts(black_box(&trace), evaluate),
    );
    println!(
        "Evaluation only: {} forecasts per sample; paired wall ns [generic, specialized]: {eval:?}",
        256 * trace.calls.len()
    );
    let reader = paired::<32>(
        || read(black_box(&input), next_word),
        || read(black_box(&input), evaluate),
    );
    println!(
        "Whole reader including fits: {} deliveries per sample; paired wall ns [generic, specialized]: {reader:?}",
        32 * ticks
    );
}

#[cfg(test)]
#[test]
fn specialized_reader_forecasts_match_through_rank_changes_and_refusals() {
    let input = tapes();
    let (_, changed, edge) = &input[6];
    let trace = capture(&input);
    assert!(trace.ranks.is_superset(&BTreeSet::from([1, 2, 3, 4])));
    let mut reader = Reader::new(Mode::Adaptive);
    let rows: Vec<_> = changed
        .iter()
        .enumerate()
        .map(|(t, &word)| reader.push_using(t, word, evaluate))
        .collect();
    assert!(
        rows[..edge.unwrap()]
            .iter()
            .any(|tick| tick.trigger == super::Trigger::Fit(2))
    );
    assert!(
        rows[edge.unwrap()..]
            .iter()
            .any(|tick| tick.trigger == super::Trigger::Fit(3))
    );
    assert!(
        rows[edge.unwrap()..]
            .iter()
            .any(|tick| matches!(tick.tested, Some((_, false))))
    );
}
