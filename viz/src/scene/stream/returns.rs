//! Near returns of a whole-number feed, read from the samples alone: each
//! record delay with its distance, and one rate. Proofs are in
//! docs/research/phase/two-tones.md. The record delays are then read as a
//! feed of their own.
use std::f64::consts::{LN_2, TAU};

use morph::experimental::rank::{self, AfterMiss, InferError, Reader, Verdict};

use super::closest::{Record, Returns};

mod linked;
mod measures;

fn returns(feed: &[Option<i64>], longest: usize) -> Returns {
    let mut returns = Returns::new(feed.len(), longest);
    feed.iter().for_each(|&tick| returns.push(tick));
    returns
}

/// Every record delay from 1 through `longest`, compared exactly over the
/// whole feed: a missing tick drops its pairs; it is never closed up.
pub(super) fn records(feed: &[Option<i64>], longest: usize) -> Vec<Record> {
    returns(feed, longest).records().collect()
}

/// What the records alone say about the feed.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Answer {
    /// The returns fall about as one over the delay.
    One,
    /// They fall about as one over its square root.
    Two,
    /// Enough records, but a rate that is neither.
    Neither,
    /// It repeats exactly at this delay.
    Exact(usize),
    /// Too few records above the dirt, and the returns are still falling:
    /// the next near repeat lies past the end.
    Longer,
    /// Too few records above the dirt, and four or more near it: the
    /// repeats have reached the feed's own dirt.
    Cleaner,
}

/// Records at least this many times the least return lie above the dirt.
const DIRT: f64 = 2.0;
/// Records needed above the dirt for a rate.
const ENOUGH: usize = 4;

#[derive(Debug, PartialEq)]
struct Reading {
    records: Vec<Record>,
    /// Records at least `DIRT` times the least return.
    above: usize,
    /// Least-squares slope of log distance against log delay over those.
    rate: Option<f64>,
    answer: Answer,
}

fn slope(points: &[Record]) -> f64 {
    let xy: Vec<_> = points
        .iter()
        .map(|r| ((r.delay as f64).ln(), r.distance().ln()))
        .collect();
    let count = xy.len() as f64;
    let [mx, my] = [0, 1].map(|i| xy.iter().map(|p| [p.0, p.1][i]).sum::<f64>() / count);
    let cross: f64 = xy.iter().map(|(x, y)| (x - mx) * (y - my)).sum();
    let square: f64 = xy.iter().map(|(x, _)| (x - mx).powi(2)).sum();
    cross / square
}

fn read(feed: &[Option<i64>], longest: usize) -> Reading {
    let records = records(feed, longest);
    if let Some(exact) = records.iter().find(|r| r.exact()) {
        let answer = Answer::Exact(exact.delay);
        return Reading {
            above: 0,
            rate: None,
            answer,
            records,
        };
    }
    let least = records.last().map_or(0.0, |r| r.distance());
    let above: Vec<_> = records
        .iter()
        .copied()
        .filter(|r| r.distance() >= DIRT * least)
        .collect();
    let rate = (above.len() >= ENOUGH).then(|| slope(&above));
    let answer = match rate {
        Some(rate) if rate <= -0.75 => Answer::One,
        Some(rate) if rate <= -0.4 => Answer::Two,
        Some(_) => Answer::Neither,
        None if records.len() - above.len() >= ENOUGH => Answer::Cleaner,
        None => Answer::Longer,
    };
    Reading {
        above: above.len(),
        rate,
        answer,
        records,
    }
}

fn squared_pairs(base: &[Option<i64>], other: &[Option<i64>]) -> (i128, i128) {
    let (mut sum, mut pairs) = (0, 0);
    for (a, b) in base.iter().zip(other) {
        if let (Some(a), Some(b)) = (a, b) {
            sum += (i128::from(*b) - i128::from(*a)).pow(2);
            pairs += 1;
        }
    }
    (sum, pairs)
}

/// The least mean squared difference of `other(n)` from `base(n + k)` over
/// `k` from 0 through `longest`: `other` runs that many ticks ahead of
/// `base`. Returns the delay and its root-mean-square difference.
fn lag(base: &[Option<i64>], other: &[Option<i64>], longest: usize) -> (usize, f64) {
    let mut best = (0, 0, 0);
    for k in 0..=longest {
        let (sum, pairs) = squared_pairs(&base[k..], other);
        if pairs > 0 && (best.2 == 0 || sum * best.2 < best.1 * pairs) {
            best = (k, sum, pairs);
        }
    }
    (best.0, (best.1 as f64 / best.2 as f64).sqrt())
}

/// The first tick `n` at or after `calibration` from which `other(n)` and
/// `base(n + k)` are both present and differ by more than twice their largest
/// difference before `calibration`, for `run` ticks in a row. A missing tick
/// ends a run, and a run may end on the last paired tick. None if no such run,
/// or if the calibration prefix holds no pair to measure the allowance.
fn breaks(
    base: &[Option<i64>],
    other: &[Option<i64>],
    k: usize,
    calibration: usize,
    run: usize,
) -> Option<usize> {
    let miss: Vec<_> = base[k..]
        .iter()
        .zip(other)
        .map(|(a, b)| Some((b.as_ref()? - a.as_ref()?).abs()))
        .collect();
    let allowed = 2 * miss.get(..calibration)?.iter().flatten().max()?;
    let off = |m: &Option<i64>| m.is_some_and(|m| m > allowed);
    miss[calibration..]
        .windows(run)
        .position(|window| window.iter().all(off))
        .map(|n| calibration + n)
}

/// A tone `amplitude · cos 2π(turn · n + phase)` summed over parts,
/// rounded to the nearest count.
fn tones(len: usize, parts: &[(f64, f64, f64)]) -> Vec<Option<i64>> {
    (0..len)
        .map(|n| {
            let x: f64 = parts
                .iter()
                .map(|&(amplitude, turn, phase)| {
                    amplitude * (TAU * (turn * n as f64 + phase)).cos()
                })
                .sum();
            Some(x.round() as i64)
        })
        .collect()
}

/// Whole numbers spread evenly from `-level` through `level`, from a fixed
/// linear congruential sequence.
fn noise(len: usize, level: i64, seed: u64) -> impl Iterator<Item = i64> {
    let mut state = seed;
    (0..len).map(move |_| {
        state = state
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        ((state >> 33) % (2 * level as u64 + 1)) as i64 - level
    })
}

fn plastic() -> f64 {
    // The real root of x³ + x² = 1, by bisection.
    let (mut lo, mut hi) = (0.5_f64, 1.0_f64);
    for _ in 0..80 {
        let mid = (lo + hi) / 2.0;
        if mid * mid * (mid + 1.0) < 1.0 {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    lo
}

fn show(name: &str, feed: &[Option<i64>], longest: usize) -> Answer {
    let forward = read(feed, longest);
    let mut backward_feed = feed.to_vec();
    backward_feed.reverse();
    let backward = read(&backward_feed, longest);
    let shown: Vec<_> = forward
        .records
        .iter()
        .map(|r| format!("{}:{:.3}", r.delay, r.distance()))
        .collect();
    println!(
        "{name}: {:?}, rate {}, {} of {} records above the dirt, backwards {}\n  {}",
        forward.answer,
        forward.rate.map_or("none".into(), |r| format!("{r:.3}")),
        forward.above,
        forward.records.len(),
        if backward == forward {
            "the same"
        } else {
            "different"
        },
        shown.join(" "),
    );
    assert_eq!(backward, forward);
    forward.answer
}

/// Highest order the record delays are read for: a cubic, as plastic's list
/// needs. The reader learns from twice that and four more, as `Stream` does.
const SECOND: usize = 3;
pub(super) const SECOND_LEARN: usize = 2 * SECOND + 4;

/// Record delays read as a feed of their own.
#[derive(Debug)]
pub(super) struct Second {
    /// What `rank::infer` learns from the first [`SECOND_LEARN`] delays, an
    /// `x^k` factor dropped as `Stream` drops it.
    pub(super) law: Result<Vec<i64>, InferError>,
    /// Later delays a reader holding that law alone forecast exactly.
    pub(super) kept: usize,
    /// Delays after the first [`SECOND_LEARN`].
    pub(super) later: usize,
    /// Where the law's residual over the delays is not zero: the third level.
    pub(super) off: Vec<usize>,
}

pub(super) fn second(delays: &[i64]) -> Second {
    let law = delays
        .get(..SECOND_LEARN)
        .ok_or(InferError::TooShort)
        .and_then(|window| rank::infer(window, SECOND))
        .map(|found| {
            let excused = found.law.iter().take_while(|&&c| c == 0).count();
            found.law[excused..].to_vec()
        });
    let later = delays.len().saturating_sub(SECOND_LEARN);
    let Ok(learned) = law.as_ref().map(|law| vec![law.clone()]) else {
        return Second {
            law,
            kept: 0,
            later,
            off: Vec::new(),
        };
    };
    let mut reader = Reader::new(
        learned.clone(),
        super::capacity(&learned),
        0,
        AfterMiss::Restart,
    )
    .expect("a learned law of order one or more is monic");
    let mut kept = 0;
    let mut verdict = None;
    for (i, &delay) in delays.iter().enumerate() {
        if let Some(Verdict::Forecast { value, .. } | Verdict::StepDown { value, .. }) = verdict
            && i >= SECOND_LEARN
            && value == delay
        {
            kept += 1;
        }
        verdict = Some(reader.push(delay));
    }
    let off = delays
        .windows(learned[0].len())
        .enumerate()
        .filter(|(_, run)| {
            let residual: i128 = learned[0]
                .iter()
                .zip(*run)
                .map(|(&c, &d)| i128::from(c) * i128::from(d))
                .sum();
            residual != 0
        })
        .map(|(i, _)| i)
        .collect();
    Second {
        law,
        kept,
        later,
        off,
    }
}

/// Prints the record delays of `feed` and what the reader makes of them,
/// then fits the whole list as `rank::infer` allows with four delays checked.
fn show_second(name: &str, feed: &[Option<i64>], longest: usize) -> Vec<i64> {
    let delays: Vec<i64> = records(feed, longest)
        .iter()
        .map(|r| r.delay as i64)
        .collect();
    let found = second(&delays);
    let ceiling = delays.len().saturating_sub(4) / 2;
    let whole = match ceiling {
        0 => "too few to fit".into(),
        _ => format!(
            "through order {ceiling}, {:?}",
            rank::infer(&delays, ceiling).map(|w| w.law)
        ),
    };
    println!(
        "{name}: {} records {delays:?}\n  first {SECOND_LEARN}: {:?}, kept {} of {} later, \
         residual off at {:?}; whole list {whole}",
        delays.len(),
        found.law,
        found.kept,
        found.later,
        found.off,
    );
    delays
}

const LEN: usize = 8192;
const LONGEST: usize = LEN / 2;
/// Long enough for the thirteenth record of √2 − 1, 33,461.
const LONG: usize = 68_000;

#[test]
#[ignore = "prints the record delays read as a feed; run in release"]
fn record_delays_read_as_a_feed() {
    let golden = (3.0 - 5_f64.sqrt()) / 2.0;
    let s = plastic();
    // The reciprocal of 1.247, the positive root of seven's x³ + x² − 2x − 1.
    let r = 0.801_937_735_804_838_3;
    // At amplitude 1,000 golden's return at 2,584 is .77 counts, within the
    // one count rounding can move it.
    let big = 1e6;
    for (name, len, parts) in [
        ("golden", LEN, vec![(big, golden, 0.0)]),
        ("√2 − 1", LONG, vec![(big, 2_f64.sqrt() - 1.0, 0.0)]),
        ("ln 2", LONG, vec![(big, LN_2, 0.0)]),
        ("3/7", LEN, vec![(big, 3.0 / 7.0, 0.0)]),
        ("seven's pair", LONG, vec![(big, r, 0.0), (big, r * r, 0.3)]),
    ] {
        show_second(name, &tones(len, &parts), len / 2);
    }
    let pair = [(big, s, 0.0), (big, s * s, 0.3)];
    let delays = show_second("plastic's pair", &tones(LEN, &pair), LONGEST);
    // Plastic's list by powers: y of α^-k = x + yα^-1 + zα^-2, from (1, 0, 0)
    // by (x, y, z) → (z, x + z, y), as in flat/turns.md.
    let mut list = Vec::new();
    let (mut x, mut y, mut z) = (1, 0, 0);
    while y <= delays[delays.len() - 1] {
        list.push(y);
        (x, y, z) = (z, x + z, y);
    }
    assert!(delays.iter().all(|d| list.contains(d)));
    list.dedup();
    let skipped: Vec<_> = list
        .iter()
        .filter(|&&q| q > 0 && !delays.contains(&q))
        .collect();
    println!("  every record is on plastic's list, which it skips at {skipped:?}");
}

/// On a complete strictly increasing list of two or more delays, every
/// `q`-step difference is a sum of `q` positive gaps, so its square exceeds
/// their squares' sum; the windows cover every gap, and there are fewer of
/// them. Only lag one is a record, whatever law the list obeys.
#[test]
fn a_second_return_search_on_record_delays_has_only_lag_one() {
    let lags = |list: &[i64]| -> Vec<usize> {
        let feed: Vec<_> = list.iter().copied().map(Some).collect();
        records(&feed, list.len()).iter().map(|r| r.delay).collect()
    };
    let mut lists: Vec<Vec<i64>> = vec![vec![3, 10]];
    // Fibonacci and Pell, the golden and √2 − 1 record lists.
    for (p, q) in [(1, 1), (2, 1)] {
        let (mut a, mut b) = (1_i64, 2);
        let mut list = vec![a];
        while b < 1_000_000 {
            list.push(b);
            (a, b) = (b, p * b + q * a);
        }
        lists.push(list);
    }
    // Plastic's list of gaps, repeats dropped.
    let (mut x, mut y, mut z) = (1_i64, 0, 0);
    let mut list: Vec<i64> = Vec::new();
    while y < 1_000_000 {
        if y > list.last().copied().unwrap_or(0) {
            list.push(y);
        }
        (x, y, z) = (z, x + z, y);
    }
    lists.push(list);
    for seed in 0..50 {
        let len = 2 + seed as usize % 40;
        let gaps = noise(len, 20, seed).map(|g| g.abs() + 1);
        let list = gaps.scan(0, |d, g| {
            *d += g;
            Some(*d)
        });
        lists.push(list.collect());
    }
    for list in &lists {
        assert!(list.windows(2).all(|w| w[0] < w[1]), "{list:?}");
        assert_eq!(lags(list), [1], "{list:?}");
    }
    // One delay has no pair, so no record at all.
    assert!(lags(&[5]).is_empty());
    // The hypothesis matters: a list that is not increasing returns later.
    assert_eq!(lags(&[0, 10, 0, 10, 0]), [1, 2]);
}

#[test]
fn a_reversed_feed_returns_exactly_as_it_did() {
    let mut feed: Vec<_> = noise(64, 50, 7).map(Some).collect();
    feed[10] = None;
    let mut reversed = feed.clone();
    reversed.reverse();
    let every = |feed: &[Option<i64>]| returns(feed, 63).every().collect::<Vec<_>>();
    assert_eq!(every(&feed), every(&reversed));
}

#[test]
fn a_tone_with_a_whole_period_repeats_exactly() {
    let feed = tones(200, &[(1000.0, 0.1, 0.0)]);
    assert_eq!(read(&feed, 100).answer, Answer::Exact(10));
}

#[test]
fn only_observed_misses_in_a_row_break_a_match() {
    // Wire `other` runs two ticks ahead of `base`; the first four ticks
    // calibrate an allowance of 2. Only 14 ticks pair at that lag.
    let base = vec![Some(0); 16];
    let calm = |len| {
        let mut other = vec![Some(0); len];
        other[..4].copy_from_slice(&[Some(1), Some(-1), Some(0), Some(1)]);
        other
    };
    let with = |len, changes: &[(usize, Option<i64>)]| {
        let mut other = calm(len);
        for &(n, value) in changes {
            other[n] = value;
        }
        breaks(&base, &other, 2, 4, 3)
    };
    assert_eq!(with(14, &[]), None);
    // Three missing ticks are no evidence of a break.
    assert_eq!(with(14, &[(6, None), (7, None), (8, None)]), None);
    // A gap interrupts a run; the run after it starts again.
    let interrupted = [(6, Some(5)), (7, None), (8, Some(5)), (9, Some(5))];
    assert_eq!(with(14, &interrupted), None);
    assert_eq!(
        with(14, &[interrupted.as_slice(), &[(10, Some(-5))]].concat()),
        Some(8)
    );
    // The final three paired ticks can break.
    let last = [(11, Some(5)), (12, Some(5)), (13, Some(5))];
    assert_eq!(with(14, &last), Some(11));
    // Ticks 14 and 15 have no partner at this lag, so the run is two long.
    let suffix = [(12, Some(5)), (13, Some(5)), (14, Some(5)), (15, Some(5))];
    assert_eq!(with(16, &suffix), None);
    // A prefix with no pair sets no allowance.
    let blind: Vec<_> = (0..4).map(|n| (n, None)).collect();
    assert_eq!(with(14, &[blind.as_slice(), &last].concat()), None);
}

#[test]
#[ignore = "prints the controls; run in release"]
fn two_tones_return_slower_than_one() {
    let golden = (5_f64.sqrt() - 1.0) / 4.0;
    let s = plastic();
    // Plastic's rounder pair: (α, α + α² − 1) over 3α − 1.
    let rounder = [s / (3.0 * s - 1.0), (s + s * s - 1.0) / (3.0 * s - 1.0)];
    let one = [(1000.0, golden, 0.0)];
    let harmonics = [
        (1000.0, golden, 0.0),
        (300.0, 2.0 * golden, 0.1),
        (200.0, 3.0 * golden, 0.2),
    ];
    let two = [(1000.0, s, 0.0), (700.0, s * s, 0.3)];
    let round = [(1000.0, rounder[0], 0.0), (700.0, rounder[1], 0.3)];
    let noisy = |parts: &[(f64, f64, f64)], level: i64| -> Vec<_> {
        let clean = tones(LEN, parts);
        clean
            .iter()
            .zip(noise(LEN, level, 11))
            .map(|(x, e)| Some(x.unwrap() + e))
            .collect()
    };
    let mut answers = vec![
        ("one tone", show("one tone", &tones(LEN, &one), LONGEST)),
        (
            "harmonics",
            show(
                "one tone, harmonics 2 and 3",
                &tones(LEN, &harmonics),
                LONGEST,
            ),
        ),
        (
            "plastic",
            show("two tones, plastic's turns", &tones(LEN, &two), LONGEST),
        ),
        (
            "rounder",
            show("two tones, rounder pair", &tones(LEN, &round), LONGEST),
        ),
    ];
    for level in [1, 10, 100] {
        let name = format!("one tone, noise ±{level}");
        answers.push(("noisy one", show(&name, &noisy(&one, level), LONGEST)));
        let name = format!("two tones, noise ±{level}");
        answers.push(("noisy two", show(&name, &noisy(&two, level), LONGEST)));
    }
    // The turn rises steadily from golden by a thousandth over the record:
    // phase golden·n + n²/(2·1000·LEN).
    let drift: Vec<_> = (0..LEN)
        .map(|n| {
            let n = n as f64;
            let phase = golden * n + n * n / (2000.0 * LEN as f64);
            Some((1000.0 * (TAU * phase).cos()).round() as i64)
        })
        .collect();
    answers.push(("drift", show("one tone, drifting", &drift, LONGEST)));
    for (kind, answer) in answers {
        println!("{kind}: {answer:?}");
    }
}

#[test]
#[ignore = "prints the three-wire controls; run in release"]
fn three_wires_of_one_tone() {
    let turn = (5_f64.sqrt() - 1.0) / 4.0;
    let middle = LEN / 2;
    let wire = |phase: f64, scale: &dyn Fn(usize) -> f64| -> Vec<Option<i64>> {
        (0..LEN)
            .map(|n| {
                let x = scale(n) * 1000.0 * (TAU * (turn * n as f64 - phase)).cos();
                Some(x.round() as i64)
            })
            .collect()
    };
    let whole = |_| 1.0;
    let weakened = |n| if n < middle { 1.0 } else { 0.5 };
    let dropped = |n| if n < middle { 1.0 } else { 0.0 };
    for (name, last) in [
        ("balanced", &whole as &dyn Fn(usize) -> f64),
        ("C weakened to half", &weakened),
        ("C dropped", &dropped),
    ] {
        let wires = [
            wire(0.0, &whole),
            wire(1.0 / 3.0, &whole),
            wire(2.0 / 3.0, last),
        ];
        for (label, feed) in ["A", "B", "C"].iter().zip(&wires) {
            show(&format!("{name}, wire {label}"), feed, LONGEST);
        }
        for (x, y) in [(0, 1), (0, 2), (1, 2)] {
            let [base, other] = [&wires[x], &wires[y]];
            let calibration = LEN / 4;
            let (k, distance) = lag(base, &other[..calibration], LEN / 8);
            let tick = breaks(base, other, k, calibration, 3);
            let [x, y] = [x, y].map(|i| ["A", "B", "C"][i]);
            println!(
                "{name}: wire {y} runs {k} ticks ahead of wire {x}, {distance:.3} apart over the first quarter; breaks at {}",
                tick.map_or("no tick".into(), |t| t.to_string()),
            );
            if name == "balanced" {
                // Read backwards the lead changes hands.
                let [base, other] =
                    [base, other].map(|w| w.iter().rev().copied().collect::<Vec<_>>());
                let (back, _) = lag(&other, &base[..LEN / 4], LEN / 8);
                println!("{name}, backwards: wire {x} runs {back} ticks ahead of wire {y}");
                assert_eq!(back, k);
            }
        }
    }
}

#[test]
#[ignore = "pipe the verified Rennes CSV on stdin"]
fn rennes_returns() {
    let rows = super::rennes::recording();
    let wires: Vec<Vec<_>> = (0..3)
        .map(|i| rows.iter().map(|row| Some(row[i])).collect())
        .collect();
    let len = rows.len();
    for (label, feed) in ["V1", "V2", "V3"].iter().zip(&wires) {
        show(label, feed, len / 2);
        show_second(label, feed, len / 2);
    }
    for (x, y) in [(0, 1), (0, 2), (1, 2), (1, 0), (2, 0), (2, 1)] {
        let calibration = len / 4;
        let (k, distance) = lag(&wires[x], &wires[y][..calibration], len / 2);
        let tick = breaks(&wires[x], &wires[y], k, calibration, 3);
        println!(
            "V{} runs {k} ticks ahead of V{}, {distance:.3} apart over the first quarter; breaks at {}",
            y + 1,
            x + 1,
            tick.map_or("no tick".into(), |t| t.to_string()),
        );
    }
}

/// Ideal samples of `tones`, before rounding.
fn ideal(len: usize, parts: &[(f64, f64, f64)]) -> Vec<f64> {
    (0..len)
        .map(|n| {
            let p = parts.iter();
            p.map(|&(a, turn, phase)| a * (TAU * (turn * n as f64 + phase)).cos())
                .sum()
        })
        .collect()
}

#[test]
fn aliased_returns_keep_the_bound_without_adding_mean_squares() {
    // Average over a whole period, including the wrap at each delay.
    let a = 5.0 / 32.0;
    let tone = (1.0, a, 0.125);
    let half = (1.0, 0.5, 0.0);
    for parts in [
        [tone, tone],
        [tone, (1.0, 1.0 - a, -0.125)],
        [tone, (1.0, a, 0.625)],
        [tone, half],
        [half, (1.0, 0.0, 0.25)],
    ] {
        let y = ideal(32, &parts);
        let rms = |q: usize| {
            let sum: f64 = (0..32).map(|i| (y[(i + q) % 32] - y[i]).powi(2)).sum();
            (sum / 32.0).sqrt()
        };
        if parts[1] == tone || parts[1].1 == 1.0 - a {
            let single = 2.0_f64.sqrt() * (TAU * a / 2.0).sin();
            assert!((rms(1) - 2.0 * single).abs() < 1e-12);
        }
        let step = if parts.contains(&half) { 2 } else { 1 };
        let mut best = f64::INFINITY;
        for limit in 1..=32 {
            if limit % step == 0 {
                best = best.min(rms(limit));
            }
            if limit >= 2 {
                let bound = TAU * 2.0_f64.sqrt() / (limit + 1) as f64;
                assert!(best <= bound && bound <= 2.0 * (TAU / limit as f64).sqrt());
            }
        }
    }
}

#[test]
fn reversing_a_partial_turn_changes_the_common_phase_too() {
    let (n, turn, phase) = (17, 0.1, 0.125);
    let wire = |f| tones(n, &[(1000.0, turn, f)]);
    let reversed = -turn * (n - 1) as f64 - phase;
    assert_ne!(wire(phase), wire(reversed));
    for offset in [0.0, 1.0 / 3.0, 2.0 / 3.0] {
        let mut original = wire(phase - offset);
        original.reverse();
        assert_eq!(original, wire(reversed + offset));
    }
}

/// The long-run mean square `2A₁² sin²(πqa₁) + 2A₂² sin²(πqa₂)`, against the
/// mean over a finite record. The record's mean of `cos 2π(cn + e)` is
/// within `1/(N|sin πc|)` of zero, which bounds the difference.
#[test]
fn a_record_mean_square_is_within_its_bound_of_the_long_run_one() {
    let s = plastic();
    let [(a1, t1, _), (a2, t2, _)] = [(1000.0, s, 0.0), (700.0, s * s, 0.3)];
    let len = 1 << 16;
    let feed = ideal(len + 3000, &[(a1, t1, 0.0), (a2, t2, 0.3)]);
    let sin = |x: f64| (std::f64::consts::PI * x).sin();
    for q in [1, 3, 4, 12, 49, 616, 2513] {
        let mean = (0..len)
            .map(|n| (feed[n + q] - feed[n]).powi(2))
            .sum::<f64>()
            / len as f64;
        let [s1, s2] = [sin(q as f64 * t1), sin(q as f64 * t2)];
        let long_run = 2.0 * (a1 * s1).powi(2) + 2.0 * (a2 * s2).powi(2);
        let bound = (2.0 * (a1 * s1).powi(2) / sin(2.0 * t1).abs()
            + 2.0 * (a2 * s2).powi(2) / sin(2.0 * t2).abs()
            + 4.0
                * a1
                * a2
                * (s1 * s2).abs()
                * (1.0 / sin(t1 - t2).abs() + 1.0 / sin(t1 + t2).abs()))
            / len as f64;
        assert!((mean - long_run).abs() <= bound + 1e-6 * long_run, "{q}");
    }
}

/// Rounding each sample moves each difference by at most one count, so the
/// root-mean-square return by at most one.
#[test]
fn rounding_moves_a_return_by_at_most_one_count() {
    let s = plastic();
    let parts = [(1000.0, s, 0.0), (700.0, s * s, 0.3)];
    let exact = ideal(2048, &parts);
    let rounded = tones(2048, &parts);
    for (delay, r) in (1..).zip(returns(&rounded, 1023).every()) {
        let pairs = exact.iter().zip(&exact[delay..]);
        let ideal =
            (pairs.map(|(a, b)| (b - a).powi(2)).sum::<f64>() / (2048 - delay) as f64).sqrt();
        assert!((r.distance() - ideal).abs() <= 1.0 + 1e-9, "{delay}");
    }
}
