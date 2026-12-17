//! Forecast counts on equal clock bins with the library's adaptive reader.
//!
//! The replay reads one bin per line on stdin: a whole count, or `-` for a
//! bin nobody observed. The source's own adapter bins its events and drops
//! partial end bins; the reader receives only the counts, one at a time.

use morph::experimental::stream::{Adaptive, Method};
use morph::turn::golden;
use std::io::BufRead;

mod family;
mod feedback;
mod origins;
mod permutations;

/// The online port replay's limits: delays one through eight, 60 losses.
const DELAYS: usize = 8;
pub(super) const HORIZON: usize = 60;

/// One absolute difference fits u64; even usize::MAX of them fit u128.
#[derive(Debug, Default, PartialEq)]
struct Loss {
    chosen: u128,
    mean: u128,
    median: u128,
    repeats: [u128; DELAYS],
    lines: [u128; DELAYS],
}

#[derive(Debug, Default, PartialEq)]
struct Score {
    observed: usize,
    gaps: usize,
    /// Forecasts charged: every observed bin after the first of its run.
    scored: usize,
    /// Charged bins whose count differs from the bin before.
    changes: usize,
    loss: Loss,
    at_changes: Loss,
    /// Chosen method: persistence, a longer repeat, a line, the recurrence.
    chosen: [usize; 4],
    races: family::Races,
}

fn parse(line: &str) -> Option<i64> {
    match line.trim() {
        "-" => None,
        count => Some(count.parse().expect("a whole count or -")),
    }
}

/// Issue every forecast before reading its bin. A gap starts a fresh reader.
fn replay(bins: &[Option<i64>]) -> Score {
    let mut score = Score::default();
    let mut reader = None;
    let mut sorted = Vec::with_capacity(HORIZON);
    let mut sum = 0i128;
    for (i, &bin) in bins.iter().enumerate() {
        let Some(count) = bin else {
            score.gaps += 1;
            reader = None;
            score.races.gap();
            sorted.clear();
            sum = 0;
            continue;
        };
        score.observed += 1;
        let reader =
            reader.get_or_insert_with(|| Adaptive::new(DELAYS, 0, DELAYS, HORIZON).unwrap());
        if let Some(chosen) = reader.forecast() {
            let n = sorted.len() as i128;
            let mean = (2 * sum + n).div_euclid(2 * n) as i64;
            let median = sorted[(sorted.len() - 1) / 2];
            let choices = score.races.issue(reader, median);
            score.races.settle(choices, median, count);
            let changed = bins[i - 1] != Some(count);
            score.scored += 1;
            score.changes += usize::from(changed);
            let charge = |total: &mut u128, changes: &mut u128, forecast: i64| {
                let error = u128::from(count.abs_diff(forecast));
                *total += error;
                if changed {
                    *changes += error;
                }
            };
            let (all, changes) = (&mut score.loss, &mut score.at_changes);
            charge(&mut all.chosen, &mut changes.chosen, chosen.value);
            charge(&mut all.mean, &mut changes.mean, mean);
            charge(&mut all.median, &mut changes.median, median);
            // The offered value already charges persistence for a silence.
            for offer in reader.offers() {
                let (totals, subset, k) = match offer.method {
                    Method::Repeat(k) => (&mut all.repeats, &mut changes.repeats, k),
                    Method::Line(k) => (&mut all.lines, &mut changes.lines, k),
                    Method::Recurrence => continue,
                };
                charge(&mut totals[k - 1], &mut subset[k - 1], offer.value);
            }
            score.chosen[match chosen.method {
                Method::Repeat(1) => 0,
                Method::Repeat(_) => 1,
                Method::Line(_) => 2,
                Method::Recurrence => 3,
            }] += 1;
        }
        reader.push(count);
        if sorted.len() == HORIZON {
            let old = bins[i - HORIZON].unwrap();
            sorted.remove(sorted.binary_search(&old).unwrap());
            sum -= i128::from(old);
        }
        sorted.insert(sorted.partition_point(|&x| x < count), count);
        sum += i128::from(count);
    }
    score
}

/// Sum each `k` adjacent bins; a gap anywhere leaves the wide bin unobserved.
/// Drop a partial end bin. On overflow return the first offending wide bin
/// (one-based). Even a slice full of i64 extrema sums exactly in i128.
fn wider(bins: &[Option<i64>], k: usize) -> Result<Vec<Option<i64>>, usize> {
    bins.chunks_exact(k)
        .enumerate()
        .map(|(i, chunk)| {
            let total: Option<i128> = chunk.iter().map(|c| c.map(i128::from)).sum();
            total.map(i64::try_from).transpose().map_err(|_| i + 1)
        })
        .collect()
}

/// Reorder the observed counts by the golden position of their index,
/// keeping every gap in place.
fn shuffled<T: Copy>(bins: &[Option<T>]) -> Vec<Option<T>> {
    let mut keyed: Vec<_> = (0..)
        .zip(bins)
        .filter_map(|(i, b)| Some((golden(i), (*b)?)))
        .collect();
    keyed.sort_unstable_by_key(|&(key, _)| key);
    let mut counts = keyed.into_iter().map(|(_, c)| c);
    bins.iter().map(|b| b.and_then(|_| counts.next())).collect()
}

fn report(name: &str, bins: &[Option<i64>]) -> Score {
    let s = replay(bins);
    println!(
        "{name}: {} bins, {} gaps, {} of {} observed scored; {} changes; \
         chosen persistence/repeat/line/recurrence {:?}",
        bins.len(),
        s.gaps,
        s.scored,
        s.observed,
        s.changes,
        s.chosen
    );
    println!("overall {:?}\nat changes {:?}", s.loss, s.at_changes);
    s.races.report();
    s
}

#[test]
fn counts_keep_gaps_widths_and_order_apart() {
    let rhythm = [0, 3, 1, 4, 1];
    let mut bins: Vec<_> = rhythm.iter().cycle().take(200).map(|&c| Some(c)).collect();
    bins.push(parse(" - "));
    bins.extend(rhythm.iter().cycle().take(40).map(|&c| Some(c)));
    assert_eq!(parse("7"), Some(7));

    let s = replay(&bins);
    assert_eq!((s.observed, s.gaps, s.scored), (240, 1, 238));
    // A learned rhythm, not the grid, beats persistence and the mean.
    assert!(s.loss.chosen < s.loss.repeats[0] && s.loss.chosen < s.loss.mean);
    assert!(2 * s.chosen[1] > s.scored);

    let mixed = shuffled(&bins);
    assert_eq!(mixed, shuffled(&bins));
    assert_eq!(mixed[200], None);
    let sorted = |b: &[Option<i64>]| {
        let mut b = b.to_vec();
        b.sort_unstable();
        b
    };
    assert_eq!(sorted(&mixed), sorted(&bins));
    let m = replay(&mixed);
    assert_eq!((m.observed, m.gaps, m.scored), (240, 1, 238));
    assert!(m.loss.chosen > s.loss.chosen);

    let wide = wider(&bins, 2).unwrap();
    assert_eq!(wide.len(), 120);
    assert_eq!(&wide[..3], [Some(3), Some(5), Some(1)]);
    assert_eq!(wide[100], None);
    assert_eq!(wide.iter().flatten().count(), 119);
}

#[test]
fn counts_keep_the_same_receipts_for_every_delay() {
    // The four lower medians are 0, 0, 4, 0. Only the second target
    // repeats its predecessor. The last target lies on the delay-two line.
    let s = replay(&[0, 4, 4, 0, 8].map(Some));
    assert_eq!((s.loss.median, s.at_changes.median), (20, 16));
    assert_eq!(s.loss.repeats, [16, 16, 8, 16, 16, 16, 16, 16]);
    assert_eq!(s.at_changes.repeats, [16, 12, 8, 16, 16, 16, 16, 16]);
    assert_eq!(s.loss.lines, [24, 8, 16, 16, 16, 16, 16, 16]);
    assert_eq!(s.at_changes.lines, [20, 8, 16, 16, 16, 16, 16, 16]);

    // After the first zero ages out, ones have a strict majority.
    let mut bins = [Some(1); HORIZON + 2];
    bins[..HORIZON / 2].fill(Some(0));
    assert_eq!(replay(&bins).loss.median, (HORIZON / 2 + 1) as u128);
    let gap = [Some(9), Some(9), None, Some(0), Some(0)];
    assert_eq!(replay(&gap).loss.median, 0);
}

#[test]
fn counts_keep_numeric_refusals_distinct_from_gaps() {
    let high = Some(i64::MAX);
    let low = Some(i64::MIN);
    assert_eq!(wider(&[high, Some(1)], 2), Err(1));
    assert_eq!(wider(&[None, high, low, Some(-1)], 2), Err(2));
    // Only complete, observed sums must fit, not intermediate prefixes.
    assert_eq!(
        wider(
            &[high, Some(1), None, high, Some(1), Some(-1), high, Some(1)],
            3
        ),
        Ok(vec![None, high])
    );
}

#[test]
#[ignore = "pipe counts on stdin, one bin per line, - for an unobserved bin"]
fn count_replay() -> Result<(), String> {
    let bins: Vec<_> = std::io::stdin()
        .lock()
        .lines()
        .map(|line| parse(&line.unwrap()))
        .collect();
    report("received", &bins);
    report("shuffled", &shuffled(&bins));
    let wide = wider(&bins, 2).map_err(|i| format!("wide bin {i}: sum outside i64"))?;
    report("twice as wide", &wide);
    Ok(())
}
