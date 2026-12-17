//! Record delays found on the first half of a feed under three measures of
//! difference, each list's last record frozen and tried on the second half
//! beside persistence and the blind lag chooser.
use super::super::closest::{Record, Squares, record_lows};
use super::super::strides::{Lags, WARMUP};
use super::{LEN, noise, plastic, records, second, tones};
use std::f64::consts::TAU;

#[derive(Clone, Copy, Debug, PartialEq)]
enum Measure {
    /// Mean squared difference: the search the proofs describe.
    Squared,
    /// Mean absolute difference.
    Absolute,
    /// Mean absolute difference without the largest tenth of the pairs.
    Trimmed,
}

const MEASURES: [Measure; 3] = [Measure::Squared, Measure::Absolute, Measure::Trimmed];

impl Measure {
    /// Every record delay from 1 through `longest`, compared exactly.
    fn records(self, feed: &[i64], longest: usize) -> Vec<Record> {
        if self == Measure::Squared {
            let feed: Vec<_> = feed.iter().copied().map(Some).collect();
            return records(&feed, longest);
        }
        let mut gaps = Vec::with_capacity(feed.len());
        let losses = (1..=longest).map(|delay| {
            gaps.clear();
            gaps.extend(feed.iter().zip(&feed[delay..]).map(|(a, b)| a.abs_diff(*b)));
            let kept = match self {
                Measure::Trimmed => gaps.len() - gaps.len() / 10,
                _ => gaps.len(),
            };
            if kept < gaps.len() {
                gaps.select_nth_unstable(kept);
            }
            let sum = gaps[..kept].iter().map(|&g| u128::from(g)).sum::<u128>();
            (Squares::from(sum), kept as u64)
        });
        record_lows(losses).collect()
    }

    /// The record's mean difference, the root of it for squares.
    fn mean(self, record: &Record) -> f64 {
        match self {
            Measure::Squared => record.distance(),
            _ => record.mean(),
        }
    }
}

/// Exact hits and total absolute error over `feed[split..]`: each frozen
/// delay, then persistence, then the blind chooser. Every prediction uses
/// earlier samples only; the chooser reads the feed from its start.
fn held(feed: &[i64], split: usize, delays: &[usize]) -> Vec<(usize, u64)> {
    assert!(split >= WARMUP && delays.iter().all(|&d| d <= split));
    let mut scores = vec![(0, 0); delays.len() + 2];
    let mut lags = Lags::new();
    for (t, &actual) in feed.iter().enumerate() {
        let blind = lags.choose();
        lags.settle(i128::from(actual));
        if t < split {
            continue;
        }
        let blind = i64::try_from(blind.unwrap()).unwrap();
        let offers = (delays.iter().map(|&d| feed[t - d])).chain([feed[t - 1], blind]);
        for ((hits, error), offer) in scores.iter_mut().zip(offers) {
            *hits += usize::from(offer == actual);
            *error += offer.abs_diff(actual);
        }
    }
    scores
}

struct Comparison {
    /// Record delays per measure, from the prefix alone.
    lists: [Vec<usize>; 3],
    /// Per measure's frozen delay, then persistence and the blind chooser.
    scores: Vec<(usize, u64)>,
}

/// Records up to half the prefix, so every delay pairs at least half of it.
fn compare(name: &str, feed: &[i64]) -> Comparison {
    let split = feed.len() / 2;
    let prefix = &feed[..split];
    let found = MEASURES.map(|m| m.records(prefix, split / 2));
    println!("{name}: {} samples, prefix {split}", feed.len());
    for (measure, records) in MEASURES.iter().zip(&found) {
        let shown: Vec<_> = (records.iter())
            .map(|r| format!("{}:{:.1}", r.delay, measure.mean(r)))
            .collect();
        let delays: Vec<i64> = records.iter().map(|r| r.delay as i64).collect();
        let law = second(&delays).law;
        println!(
            "  {measure:?} records (delay:mean) {}; law {law:?}",
            shown.join(" ")
        );
    }
    let lists = found.map(|records| records.iter().map(|r| r.delay).collect::<Vec<_>>());
    let only = |a: &[usize], b: &[usize]| a.iter().filter(|d| !b.contains(d)).count();
    println!(
        "  absolute adds {} and drops {} of the squared records",
        only(&lists[1], &lists[0]),
        only(&lists[0], &lists[1])
    );
    let frozen: Vec<_> = lists.iter().map(|list| *list.last().unwrap()).collect();
    let scores = held(feed, split, &frozen);
    let names = MEASURES.map(|m| format!("{m:?} frozen {}", frozen[m as usize]));
    let names = names
        .iter()
        .map(String::as_str)
        .chain(["persistence", "blind 1-12"]);
    for (name, (hits, error)) in names.zip(&scores) {
        println!(
            "  {name}: {hits} exact of {}, total {error}",
            feed.len() - split
        );
    }
    Comparison { lists, scores }
}

/// Four storm surges in each half of the five-sine tide: raised cosines of
/// 1,200 mm over 48 hours. Slow next to the tide, so lag one barely moves.
fn surged() -> Vec<i64> {
    let mut heights = super::super::tide::returns::synthetic();
    for start in [200, 700, 1200, 1700, 2400, 2900, 3400, 3900] {
        for (i, h) in heights[start..start + 48].iter_mut().enumerate() {
            *h += (600.0 * (1.0 - (TAU * i as f64 / 48.0).cos())).round() as i64;
        }
    }
    heights
}

#[test]
fn absolute_differences_find_the_day_repeat_that_surges_hide() {
    let calm = compare("five sines", &super::super::tide::returns::synthetic());
    assert!(calm.lists.iter().all(|list| list[..] == [1, 12, 25]));
    // Eight slow surges, four in the prefix: on squares no delay returns
    // closer than the last reading, so the frozen return is persistence.
    // Absolute and trimmed differences still find 12 and 25 hours.
    let storms = compare("five sines with surges", &surged());
    assert_eq!(storms.lists[0], [1]);
    assert!(storms.lists[1..].iter().all(|list| list[..] == [1, 12, 25]));
    let [squared, absolute, trimmed, persistence, blind] = storms.scores[..] else {
        unreachable!("three frozen delays, persistence and the chooser");
    };
    assert_eq!((squared, absolute), (persistence, trimmed));
    assert!(absolute.1 < blind.1 && blind.1 < persistence.1);
}

#[test]
#[ignore = "prints the tone controls; run in release"]
fn tone_returns_under_three_measures() {
    let golden = (5_f64.sqrt() - 1.0) / 4.0;
    let s = plastic();
    let one = [(1000.0, golden, 0.0)];
    let harmonics = [
        (1000.0, golden, 0.0),
        (300.0, 2.0 * golden, 0.1),
        (200.0, 3.0 * golden, 0.2),
    ];
    let two = [(1000.0, s, 0.0), (700.0, s * s, 0.3)];
    let clean = |parts: &[(f64, f64, f64)]| -> Vec<i64> {
        tones(LEN, parts).into_iter().map(Option::unwrap).collect()
    };
    let noisy = |parts: &[(f64, f64, f64)], level: i64| -> Vec<i64> {
        (clean(parts).into_iter().zip(noise(LEN, level, 11)))
            .map(|(x, e)| x + e)
            .collect()
    };
    compare("one tone", &clean(&one));
    compare("one tone, harmonics 2 and 3", &clean(&harmonics));
    compare("two tones, plastic's turns", &clean(&two));
    for level in [10, 100] {
        compare(&format!("one tone, noise ±{level}"), &noisy(&one, level));
        compare(&format!("two tones, noise ±{level}"), &noisy(&two, level));
    }
}

#[test]
#[ignore = "pipe the verified battery corpus CSV on stdin"]
fn battery_under_three_measures() {
    compare("The Battery, mm above MLLW", &super::super::tide::battery());
}

#[test]
#[ignore = "pipe the verified Rennes CSV on stdin"]
fn rennes_under_three_measures() {
    let rows = super::super::rennes::recording();
    for (i, label) in ["V1", "V2", "V3"].iter().enumerate() {
        let wire: Vec<_> = rows.iter().map(|row| row[i]).collect();
        compare(label, &wire);
    }
}
