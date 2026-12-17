//! A tone with no short whole-number law, read from the delays at which it
//! nearly repeats.
use super::*;
use std::f64::consts::TAU;

#[test]
fn can_agreement_predict_before_the_shift_is_known() {
    let mains = tone(MAINS.0, 100, 1, 2000);
    let quiet = tone(golden().0, 10, 1, 2000);
    phase::early::compare(mains, &quiet);
}

/// Samples each replay reads.
const SAMPLES: usize = 10_000;

/// A binary64 sine at `rate` cycles per frame, starting 1/37 turn in and
/// rounded once to counts. With three `phases`, B and C lead A by a third and
/// two thirds of a turn and the three are interleaved sample by sample.
fn tone(rate: f64, amplitude: i64, phases: usize, count: usize) -> Vec<i64> {
    (0..count)
        .map(|i| {
            let (frame, phase) = (i / phases, i % phases);
            let turn = rate * frame as f64 + phase as f64 / 3.0 + 1.0 / 37.0;
            (amplitude as f64 * (TAU * turn).sin()).round() as i64
        })
        .collect()
}

/// The shortest delay q whose residual x[n + q] - x[n] is within twice
/// `error` at every sample: the test `rank::Reader` applies to x^q - 1.
/// Step by the phase count to compare each channel only with itself.
fn least_return(words: &[i64], error: u64, step: usize) -> Option<usize> {
    (step..words.len()).step_by(step).find(|&q| {
        (words.iter().zip(&words[q..]))
            .all(|(a, b)| u128::from(a.abs_diff(*b)) <= 2 * u128::from(error))
    })
}

/// A rate known to lie between two fractions, numerator and denominator.
#[derive(Clone, Copy)]
struct Rate {
    lo: [i128; 2],
    hi: [i128; 2],
}

/// Fractions bracketing π: 333/106 < π < 355/113.
const PI_LO: [i128; 2] = [333, 106];
const PI_HI: [i128; 2] = [355, 113];

/// Whether `amplitude` · sin(π d) < `error` for d, the distance from `q`
/// times the rate to the nearest whole number. Sufficient for every residual
/// of x^q - 1 on the rounded tone to stay within twice `error`. `None` when
/// the brackets are too wide to tell.
fn bound_allows(rate: Rate, q: i128, amplitude: i128, error: i128) -> Option<bool> {
    // q·rate lies in [k + f_lo, k + f_hi] with k whole.
    let [a, b] = rate.lo;
    let [c, e] = rate.hi;
    let k = (q * a).div_euclid(b);
    let f_lo = [q * a - k * b, b];
    let f_hi = [q * c - k * e, e];
    if f_hi[0] >= f_hi[1] {
        // A whole number may lie inside: no lower bound on d.
        return None;
    }
    // d = min(f, 1 - f) over [f_lo, f_hi].
    let less = |[p, r]: [i128; 2], [s, t]: [i128; 2]| p * t < s * r;
    let flip = |[p, r]: [i128; 2]| [r - p, r];
    let half = [1, 2];
    let d = |f: [i128; 2]| if less(half, f) { flip(f) } else { f };
    let (d_lo, d_hi) = if !less(f_lo, half) || !less(half, f_hi) {
        let (x, y) = (d(f_lo), d(f_hi));
        if less(x, y) { (x, y) } else { (y, x) }
    } else {
        let (x, y) = (f_lo, flip(f_hi));
        (if less(x, y) { x } else { y }, half)
    };
    // sin x <= x.
    if amplitude * PI_HI[0] * d_hi[0] < error * PI_HI[1] * d_hi[1] {
        return Some(true);
    }
    // For 0 <= y <= 1/10, sin y >= y - y^3/6 >= y · 599/600, and sin rises
    // on [0, π/2], which holds every π d.
    let x = [PI_LO[0] * d_lo[0], PI_LO[1] * d_lo[1]];
    let y = if less(x, [1, 10]) { x } else { [1, 10] };
    if amplitude * y[0] * 599 >= error * y[1] * 600 {
        return Some(false);
    }
    None
}

/// The least delay the bound allows, a multiple of `phases`: every shorter
/// multiple is decided against.
fn least_allowed(rate: Rate, phases: usize, amplitude: i64, error: u64) -> usize {
    let (amplitude, error) = (i128::from(amplitude), i128::from(error));
    (1..)
        .find(|&m| {
            bound_allows(rate, m, amplitude, error)
                .unwrap_or_else(|| panic!("brackets too wide at {m}"))
        })
        .map(|m| m as usize * phases)
        .unwrap()
}

/// 60 Hz at 1 kHz: three cycles in 50 samples.
const MAINS: (f64, Rate) = (
    0.06,
    Rate {
        lo: [3, 50],
        hi: [3, 50],
    },
);

/// 2 - φ cycles per sample, between consecutive Fibonacci ratios
/// F28/F30 < 2 - φ < F29/F31.
fn golden() -> (f64, Rate) {
    let rate = (3.0 - 5f64.sqrt()) / 2.0;
    let bracket = Rate {
        lo: [317_811, 832_040],
        hi: [514_229, 1_346_269],
    };
    let ratio = |[p, q]: [i128; 2]| p as f64 / q as f64;
    assert!(ratio(bracket.lo) < rate && rate < ratio(bracket.hi));
    (rate, bracket)
}

#[test]
fn a_tone_returns_at_the_delay_its_bound_allows() {
    for (name, (rate, bracket), records, exact_frames) in [
        ("mains", MAINS, [[50, 50], [50, 50]], Some(50)),
        ("golden", golden(), [[144, 89], [1597, 987]], None),
    ] {
        for (amplitude, expected) in [100, 1000].into_iter().zip(records) {
            for phases in [1, 3] {
                let words = tone(rate, amplitude, phases, SAMPLES);
                let exact = least_return(&words, 0, phases);
                assert_eq!(
                    exact,
                    exact_frames.map(|q| q * phases),
                    "{name} A={amplitude}, {phases} phases"
                );
                let fit = [1, 2].map(|error| {
                    let allowed = least_allowed(bracket, phases, amplitude, error);
                    // Keep the stronger check that not even an earlier
                    // cross-channel delay fits the tolerance on this feed.
                    let found = least_return(&words, error, 1).unwrap();
                    assert_eq!(found, allowed);
                    found
                });
                assert_eq!(fit, expected.map(|q| q * phases));
                let pairs = exact.map(|q| (q, words.len() - q));
                println!(
                    "{name} A={amplitude}, {phases} phases: exact (delay, pairs) {pairs:?}; allowed = fitting at 1, 2: {fit:?}"
                );
            }
        }
    }
}

/// A stream with the default laws and `error`, fed `words`.
fn fed(error: u64, words: &[i64]) -> Stream {
    let settings = Settings {
        error,
        ..Settings::default()
    };
    let mut stream = Stream::new(&settings, &[1.0], 1).unwrap();
    for &word in words {
        stream.push(word);
    }
    stream
}

/// The learned laws of a stream, with their forecasts and how many the next
/// sample kept.
fn learned(s: &Stream) -> Vec<(String, u64, u64)> {
    (s.given..s.laws.len())
        .map(|k| (polynomial(&s.laws[k]), s.forecasts[k], s.kept[k]))
        .collect()
}

#[test]
fn the_stream_adds_the_delay_a_tone_returns_at() {
    const READ: usize = 2000;
    let mains = tone(MAINS.0, 100, 1, READ);
    let mut dropped = mains.clone();
    dropped.remove(READ / 2);
    for error in 0..=2 {
        // Learned once 124 samples repeat at 50: every window of x^50 - 1 the
        // reader holds, and 20 more. Every forecast after that is kept.
        let law = "x^50 - 1".to_string();
        let clean = (READ - 124 + 1) as u64;
        assert_eq!(
            learned(&fed(error, &mains)),
            [(law.clone(), clean, clean - 1)]
        );
        // The first 49 words after the slip cannot certify a whole cycle.
        let at = READ / 2;
        let mut s = fed(error, &dropped[..at]);
        let k = s.given;
        assert_eq!(s.pending, Some((k, mains[at])));
        assert_ne!(mains[at], dropped[at]);
        for &word in &dropped[at..at + 49] {
            s.push(word);
            assert_eq!(s.pending, None);
        }
        s.push(dropped[at + 49]);
        let mut summary = String::new();
        s.summary(&mut summary);
        assert!(summary.contains("shift +1 modulo 50"), "{summary}");
        for &word in &dropped[at + 50..] {
            assert_eq!(s.pending, Some((k, word)));
            s.push(word);
        }
        let after = clean - 50;
        assert_eq!(learned(&s), [(law, after, after - 2)]);
    }
    // Given as a candidate with learning off, the same law forecasts from the
    // 51st sample on, and every forecast a sample arrives for is kept.
    let mut laws = parse_laws(LAWS).unwrap();
    let mut delay = vec![0; 51];
    (delay[0], delay[50]) = (-1, 1);
    laws.push(delay);
    let settings = Settings {
        laws: Ok(laws),
        learn: false,
        ..Settings::default()
    };
    let mut given = Stream::new(&settings, &[1.0], 1).unwrap();
    for &word in &mains {
        given.push(word);
    }
    let made = (READ - 50) as u64;
    assert_eq!((given.forecasts[3], given.kept[3]), (made, made - 1));
    assert_eq!(given.forecasts.iter().sum::<u64>(), made);
    // Interleaving triples the delay. Its first eligible prefix has
    // 2 * 150 + 4 held samples plus the 20-sample margin.
    let three = tone(MAINS.0, 100, 3, READ);
    let mut stream = fed(0, &three[..323]);
    assert!(learned(&stream).is_empty());
    stream.push(three[323]);
    assert_eq!(stream.pending, Some((stream.given, three[324])));
    for &word in &three[324..] {
        stream.push(word);
    }
    assert_eq!(learned(&stream), [("x^150 - 1".into(), 1677, 1676)]);
    // A gap invalidates both the suffix evidence and its retry times.
    let mut split = fed(0, &three[..323]);
    split.miss();
    for &word in &three[323..646] {
        split.push(word);
    }
    assert!(learned(&split).is_empty());
    split.push(three[646]);
    assert_eq!(learned(&split), [("x^150 - 1".into(), 1, 0)]);
    let bright = tone(golden().0, 100, 1, READ);
    for (error, q) in [(1, 144), (2, 89)] {
        let stream = fed(error, &bright);
        let laws = learned(&stream);
        assert_eq!(laws.len(), 1);
        assert_eq!(laws[0].0, format!("x^{q} - 1"));
        assert!(laws[0].1 > laws[0].2);
    }
    // At amplitude 10 delay 21 returns within twice the error. A forecast is
    // kept only when the residual is zero, not merely within the error, and
    // each other forecast restarts the reader.
    let quiet = tone(golden().0, 10, 1, READ);
    let law = "x^21 - 1".to_string();
    let stream = fed(1, &quiet);
    assert_eq!(learned(&stream), [(law, 106, 19)]);
    let mut summary = String::new();
    stream.summary(&mut summary);
    assert!(!summary.contains("Delay returns:"), "{summary}");
}

#[test]
fn only_one_uninterrupted_phase_can_bridge_a_restart() {
    let settings = Settings {
        laws: Ok(vec![vec![-1, 0, 0, 0, 1]]),
        error: 1,
        learn: false,
        ..Settings::default()
    };
    for (cycle, returning, gap) in [
        ([1, 8, 15, 22], [8, 15, 22, 2], false), // within allowance, not kept
        ([1, 3, 1, 3], [3, 1, 3, 1], false),     // shifts one and three tie
        ([1, 3, 5, 7], [3, 5, 7, 1], true),      // a marked gap breaks the run
    ] {
        let mut s = Stream::new(&settings, &[1.0], 1).unwrap();
        for word in cycle.into_iter().cycle().take(8) {
            s.push(word);
        }
        assert_eq!(s.pending, Some((0, 1)));
        for (i, word) in returning.into_iter().enumerate() {
            if gap && i == 2 {
                s.miss();
            }
            s.push(word);
            assert_eq!(s.pending, None);
        }
        s.push(returning[0]);
        assert_eq!(s.pending, (!gap).then_some((0, returning[1])));
    }
}
