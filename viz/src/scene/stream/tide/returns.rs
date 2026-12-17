//! Near returns found in the first half of the tide record, frozen, then
//! tried on the second half beside persistence, fixed half-day and day
//! repeats and the blind lag chooser.
use super::super::closest::Record;
use super::super::returns::{SECOND_LEARN, records, second};
use super::super::strides::{Lags, WARMUP};

/// What the prefix alone shows: every record delay up to half its length,
/// so each delay pairs at least half the prefix, and the record delays read
/// as a feed by the law check used for tones.
struct Discovery {
    records: Vec<Record>,
    law: String,
    /// The last record: the least mean squared difference found.
    lag: usize,
    /// The least mean squared difference over delays two and up, with its
    /// root in millimetres: a near repeat that need not beat lag one.
    next: (usize, f64),
}

fn discover(prefix: &[i64]) -> Discovery {
    let half = prefix.len() / 2;
    let feed: Vec<_> = prefix.iter().copied().map(Some).collect();
    let records = records(&feed, half);
    let delays: Vec<i64> = records.iter().map(|r| r.delay as i64).collect();
    let found = second(&delays);
    let law = match found.law {
        Ok(law) => format!(
            "{law:?}, kept {} of {} later, residual off at {:?}",
            found.kept, found.later, found.off
        ),
        Err(error) => format!("none ({error:?}) from the first {SECOND_LEARN}"),
    };
    // Squared differences fit i128 exactly; ties keep the shorter delay.
    let mut best = (0, 0_i128, 1_i128);
    for delay in 2..=half {
        let pairs = (prefix.len() - delay) as i128;
        let sum: i128 = (prefix.iter().zip(&prefix[delay..]))
            .map(|(&a, &b)| (i128::from(b) - i128::from(a)).pow(2))
            .sum();
        if best.0 == 0 || sum * best.2 < best.1 * pairs {
            best = (delay, sum, pairs);
        }
    }
    Discovery {
        lag: records.last().unwrap().delay,
        next: (best.0, (best.1 as f64 / best.2 as f64).sqrt()),
        records,
        law,
    }
}

const NAMES: [&str; 6] = [
    "frozen return",
    "frozen next-best return",
    "blind 1-12",
    "last reading",
    "12 h",
    "24 h",
];

/// Predictions for every hour from `split` on, each from earlier heights
/// only. The blind chooser reads the whole record from the start, choosing
/// before each height and settling after it.
fn predict(heights: &[i64], split: usize, found: &Discovery) -> Vec<[i64; 6]> {
    let (lag, next) = (found.lag, found.next.0);
    assert!(split >= WARMUP.max(lag).max(next).max(24));
    let mut lags = Lags::new();
    let mut out = Vec::with_capacity(heights.len() - split);
    for (t, &height) in heights.iter().enumerate() {
        let blind = lags.choose();
        lags.settle(i128::from(height));
        if t >= split {
            let blind = i64::try_from(blind.unwrap()).unwrap();
            let back = |d: usize| heights[t - d];
            out.push([back(lag), back(next), blind, back(1), back(12), back(24)]);
        }
    }
    out
}

/// Exact hits and total absolute error in millimetres per predictor.
fn score(heights: &[i64], split: usize, predictions: &[[i64; 6]]) -> [(usize, u64); 6] {
    let mut scores = [(0, 0); 6];
    for (&actual, row) in heights[split..].iter().zip(predictions) {
        for ((hits, error), &p) in scores.iter_mut().zip(row) {
            *hits += usize::from(p == actual);
            *error += p.abs_diff(actual);
        }
    }
    scores
}

fn replay(name: &str, heights: &[i64]) -> (Discovery, [(usize, u64); 6]) {
    let split = heights.len() / 2;
    let found = discover(&heights[..split]);
    let shown: Vec<_> = (found.records.iter())
        .map(|r| format!("{}:{}:{:.1}", r.delay, r.pairs, r.distance()))
        .collect();
    println!(
        "{name}: {} hours, prefix {split}; records (delay:pairs:rms mm) {}",
        heights.len(),
        shown.join(" ")
    );
    println!("  record delays as a feed: {}", found.law);
    let prefix = &heights[..split];
    let absolute = |d: usize| -> u64 {
        let sum: u64 = prefix
            .iter()
            .zip(&prefix[d..])
            .map(|(a, b)| a.abs_diff(*b))
            .sum();
        sum / (prefix.len() - d) as u64
    };
    println!(
        "  frozen lag {}, next best {} at {:.1} mm; prefix mean absolute difference {} and {} mm",
        found.lag,
        found.next.0,
        found.next.1,
        absolute(found.lag),
        absolute(found.next.0)
    );
    let scores = score(heights, split, &predict(heights, split, &found));
    for (name, (hits, error)) in NAMES.iter().zip(scores) {
        println!(
            "  {name}: {hits} exact of {}, {error} mm",
            heights.len() - split
        );
    }
    (found, scores)
}

/// Hourly heights from five sines at the published Battery amplitudes and
/// speeds, used only to make the feed; nothing downstream receives them.
pub(in crate::scene::stream) fn synthetic() -> Vec<i64> {
    let parts = [
        (671.0, 28.984104_f64, 0.0),
        (128.0, 30.0, 1.0),
        (156.0, 28.43973, 2.0),
        (103.0, 15.041069, 3.0),
        (51.0, 13.943035, 4.0),
    ];
    (0..4344)
        .map(|t| {
            let sum: f64 = (parts.iter())
                .map(|&(a, speed, phase)| a * (speed.to_radians() * t as f64 + phase).cos())
                .sum();
            (800.0 + sum).round() as i64
        })
        .collect()
}

#[test]
fn tide_returns_freeze_on_the_prefix() {
    let heights = synthetic();
    let split = heights.len() / 2;
    let (found, scores) = replay("five sines", &heights);
    let delays: Vec<_> = found.records.iter().map(|r| r.delay).collect();
    assert_eq!((delays, found.lag, found.next.0), (vec![1, 12, 25], 25, 25));
    assert!(found.law.starts_with("none (TooShort)"));
    assert!(found.records.iter().all(|r| 2 * r.pairs >= split as u64));
    // On five steady sines the frozen return, here also the next best,
    // beats every other predictor.
    assert!(scores[2..].iter().all(|s| scores[0].1 < s.1));
    // Negating every height from hour split + 100 on leaves every
    // prediction issued before that height arrives unchanged.
    let mut altered = heights.clone();
    for h in &mut altered[split + 100..] {
        *h = -*h;
    }
    let a = predict(&heights, split, &found);
    let b = predict(&altered, split, &found);
    assert_eq!(a[..=100], b[..=100]);
    assert!(b[101..].iter().zip(&a[101..]).all(|(x, y)| x[3] != y[3]));
}

#[test]
#[ignore = "pipe the verified battery corpus CSV on stdin"]
fn battery_returns() {
    let (found, scores) = replay("The Battery, mm above MLLW", &super::battery());
    // No delay up to 1,086 hours returns closer than the last reading.
    assert_eq!(found.records.len(), 1);
    assert_eq!(found.lag, 1);
    assert_eq!(scores[0], scores[3]);
}
