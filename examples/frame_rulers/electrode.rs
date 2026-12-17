//! The five-sample forecast against one recorded minute of electrode motion.
//! Input: `em.dat` and `em.hea` from PhysioNet's MIT-BIH Noise Stress Test
//! Database v1.0.0, in one directory. Nothing is fitted to the scored minute.
use super::split;
use std::path::Path;

#[path = "electrode/dither.rs"]
mod dither;

/// The published v1.0.0 header, line for line: record, then one line per signal
/// (file, format, gain, resolution, ADC zero, initial value, checksum, block, name).
const HEADER: [&str; 3] = [
    "em 2 360 650000",
    "em.dat 212 0 12 0 5 -5959 0 noise1",
    "em.dat 212 0 12 0 -21 -26067 0 noise2",
];
/// Format 212 packs one frame, a 12-bit sample per signal, into three bytes.
const FRAME_BYTES: usize = 3;
/// The sign bit of a 12-bit two's-complement sample.
const SIGN: u16 = 1 << 11;
/// Format 212 marks a missing sample with the most negative 12-bit value.
const MISSING: i64 = -(SIGN as i64);
/// Seconds in the calibration span and in the scored span that follows it.
const SPAN_SECONDS: usize = 60;
/// Five revealed counts and the next one.
const WINDOW: usize = 6;

fn field(line: &str, index: usize) -> i64 {
    line.split_whitespace().nth(index).unwrap().parse().unwrap()
}

fn twelve(low: u8, high_nibble: u8) -> i64 {
    i64::from((u16::from(high_nibble) << 8 | u16::from(low)) ^ SIGN) - i64::from(SIGN)
}

// Byte 1 of each frame holds the high nibble of both samples.
fn decode(bytes: &[u8]) -> [Vec<i64>; 2] {
    let frames = bytes.chunks_exact(FRAME_BYTES);
    [
        frames.clone().map(|f| twelve(f[0], f[1] & 0x0F)).collect(),
        frames.map(|f| twelve(f[2], f[1] >> 4)).collect(),
    ]
}

/// Round `num / den` to the nearest integer, ties to even, as NumPy's `rint`.
fn nearest(num: i128, den: i128) -> i128 {
    let (q, r) = (num.div_euclid(den), num.rem_euclid(den));
    q + i128::from(2 * r > den || (2 * r == den && q % 2 != 0))
}

/// Mean absolute error and rounded matches for predictions `num / den`.
fn exact(windows: &[&[i64]], den: i128, predict: impl Fn(&[i64]) -> i128) -> (f64, usize) {
    let (mut error, mut matches) = (0, 0);
    for &w in windows {
        let (num, y) = (predict(w), i128::from(w[WINDOW - 1]));
        error += (y * den - num).abs();
        matches += usize::from(nearest(num, den) == y);
    }
    (error as f64 / (den * windows.len() as i128) as f64, matches)
}

/// The sixth word both declared laws predict once five are revealed.
fn sixth(w: &[i64]) -> i128 {
    let mut parts = split(w[..WINDOW - 1].try_into().unwrap());
    for _ in 1..WINDOW {
        parts = parts.step().unwrap();
    }
    parts.sample().unwrap()
}

/// An intercept, then the five revealed counts.
fn regressors(w: &[i64]) -> [i128; WINDOW] {
    core::array::from_fn(|i| if i == 0 { 1 } else { i128::from(w[i - 1]) })
}

// Least squares: normal equations summed exactly in integers, then solved in
// binary64 by elimination with partial pivoting.
fn regression(windows: &[&[i64]]) -> [f64; WINDOW] {
    let mut system = [[0i128; WINDOW + 1]; WINDOW];
    for &w in windows {
        let r = regressors(w);
        for (i, equation) in system.iter_mut().enumerate() {
            for (j, &rj) in r.iter().enumerate() {
                equation[j] += r[i] * rj;
            }
            equation[WINDOW] += r[i] * i128::from(w[WINDOW - 1]);
        }
    }
    let mut m = system.map(|equation| equation.map(|v| v as f64));
    for c in 0..WINDOW {
        let largest = (c..WINDOW).max_by(|&a, &b| m[a][c].abs().total_cmp(&m[b][c].abs()));
        m.swap(c, largest.unwrap());
        let pivot = m[c];
        for row in &mut m[c + 1..] {
            let k = row[c] / pivot[c];
            for (x, p) in row[c..].iter_mut().zip(&pivot[c..]) {
                *x -= k * p;
            }
        }
    }
    let mut weights = [0.0; WINDOW];
    for r in (0..WINDOW).rev() {
        let solved: f64 = (r + 1..WINDOW).map(|j| m[r][j] * weights[j]).sum();
        weights[r] = (m[r][WINDOW] - solved) / m[r][r];
    }
    weights
}

/// Mean absolute error and rounded matches for the fitted regression.
fn fitted(windows: &[&[i64]], weights: [f64; WINDOW]) -> (f64, usize) {
    let (mut error, mut matches) = (0.0, 0);
    for &w in windows {
        let r = regressors(w);
        let p: f64 = r.iter().zip(weights).map(|(&v, k)| v as f64 * k).sum();
        let y = w[WINDOW - 1] as f64;
        error += (y - p).abs();
        matches += usize::from(p.round_ties_even() == y);
    }
    (error / windows.len() as f64, matches)
}

// Refuse anything but the published record before scoring it.
fn signals(dir: &Path) -> Result<[Vec<i64>; 2], String> {
    let read = |name: &str| std::fs::read(dir.join(name)).map_err(|e| format!("{name}: {e}"));
    let header = String::from_utf8(read("em.hea")?).map_err(|e| format!("em.hea: {e}"))?;
    if !header.lines().eq(HEADER) {
        return Err("em.hea differs from the published v1.0.0 header".into());
    }
    let bytes = read("em.dat")?;
    let expected = field(HEADER[0], 3) as usize * FRAME_BYTES;
    let len = bytes.len();
    if len != expected {
        return Err(format!("em.dat holds {len} bytes, not {expected}"));
    }
    let signals = decode(&bytes);
    for (index, (samples, line)) in signals.iter().zip(&HEADER[1..]).enumerate() {
        // The WFDB checksum is the 16-bit wrapping sum of every sample.
        let sum = samples.iter().fold(0i16, |s, &v| s.wrapping_add(v as i16));
        if i64::from(sum) != field(line, 6) || samples[0] != field(line, 5) {
            return Err(format!("signal {index}: checksum or initial value differs"));
        }
    }
    Ok(signals)
}

pub(crate) fn run(dir: &Path) -> Result<(), String> {
    let [samples, _] = signals(dir)?;
    let rate = field(HEADER[0], 2) as usize;
    let span = SPAN_SECONDS * rate;
    let (calibration, scored) = samples[..2 * span].split_at(span);
    if scored.contains(&MISSING) || calibration.contains(&MISSING) {
        return Err("a calibration or scored sample is marked missing".into());
    }
    let test: Vec<&[i64]> = scored.windows(WINDOW).collect();
    let fit: Vec<&[i64]> = calibration.windows(WINDOW).collect();
    let count = span as i128;
    let total = i128::from(calibration.iter().sum::<i64>());
    let last = |w: &[i64]| i128::from(w[WINDOW - 2]);
    let slope = |w: &[i64]| 2 * last(w) - i128::from(w[WINDOW - 3]);
    let rows = [
        (
            "golden + plastic, recorded ADC zero",
            exact(&test, 1, sixth),
        ),
        (
            "same law, calibration mean as baseline",
            exact(&test, count, |w| sixth(w) * count + total),
        ),
        (
            "same law, last observation as baseline",
            exact(&test, 1, |w| sixth(w) + last(w)),
        ),
        ("repeat last observation", exact(&test, 1, last)),
        ("continue last slope", exact(&test, 1, slope)),
        (
            "five-lag regression with intercept, fit on minute one",
            fitted(&test, regression(&fit)),
        ),
    ];
    let targets = test.len();
    println!("em signal 0 at {rate} Hz in digital counts: {targets} scored targets");
    for (name, (mae, matches)) in rows {
        println!("{name}: mean absolute error {mae:.3}, rounded matches {matches}");
    }
    super::drift::measured(scored);
    crate::interval::recorded::run(scored);
    crate::interval::trace::measured(calibration, scored);
    crate::interval::whiten::measured(calibration, scored);
    dither::run(calibration, scored);
    Ok(())
}
