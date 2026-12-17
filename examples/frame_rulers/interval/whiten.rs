//! How far below the electrode-motion level a short history of each law can be
//! detected once the noise is whitened with the record's own covariance. The
//! model is stationary noise with the calibration minute's autocovariance C; the
//! scored minute tests it. A detector for a known shape s reads sᵀC⁻¹y, with
//! d² = sᵀC⁻¹s. Over a law's seed histories, the most detectable history per
//! unit energy gives the largest eigenvalue of their whitened Gram matrix after
//! orthonormalizing them. Sign patterns and a constant are the controls.
use super::{LAWS, Law};

/// Words per detection window.
const WORDS: usize = 16;
/// Detection threshold on d.
const DETECTION: f64 = 3.0;
/// Power iterations for the largest eigenvalue of a small symmetric matrix.
const ITERATIONS: usize = 200;
/// False-alarm budget for decisions frozen on the calibration minute.
const FALSE_ALARM: f64 = 0.01;
/// RMS amplitudes, in counts, of the injected templates.
const AMPLITUDES: [f64; 5] = [0.5, 1.0, 1.5, 2.0, 3.0];
/// The law whose most detectable history is the decision template: plastic.
const TEMPLATE: Law = Law::new(1, false);

type Matrix = Vec<Vec<f64>>;

fn dot(a: &[f64], b: &[f64]) -> f64 {
    a.iter().zip(b).map(|(x, y)| x * y).sum()
}

/// Biased sample autocovariance for lags below `WORDS`, which keeps C positive.
fn autocovariance(x: &[f64]) -> Vec<f64> {
    let n = x.len() as f64;
    (0..WORDS).map(|k| dot(x, &x[k..]) / n).collect()
}

/// Lower factor L with C = LLᵀ.
fn cholesky(a: &Matrix) -> Matrix {
    let n = a.len();
    let mut l = vec![vec![0.0; n]; n];
    for i in 0..n {
        for j in 0..=i {
            let s = a[i][j] - dot(&l[i][..j], &l[j][..j]);
            l[i][j] = if i == j { s.sqrt() } else { s / l[j][j] };
        }
    }
    l
}

/// L⁻¹b by forward substitution.
fn whiten(l: &Matrix, b: &[f64]) -> Vec<f64> {
    let mut z = Vec::with_capacity(b.len());
    for (row, &v) in l.iter().zip(b) {
        let s = v - dot(row, &z);
        z.push(s / row[z.len()]);
    }
    z
}

/// An orthonormal basis for the span of `shapes`, by modified Gram–Schmidt.
fn orthonormal(shapes: &[Vec<f64>]) -> Matrix {
    let mut basis: Matrix = Vec::new();
    for s in shapes {
        let mut v = s.clone();
        for q in &basis {
            let c = dot(&v, q);
            v.iter_mut().zip(q).for_each(|(x, y)| *x -= c * y);
        }
        let norm = dot(&v, &v).sqrt();
        basis.push(v.into_iter().map(|x| x / norm).collect());
    }
    basis
}

/// The whitened direction of the most detectable shape in the span, and its
/// d² per unit energy.
fn best(l: &Matrix, shapes: &[Vec<f64>]) -> (Vec<f64>, f64) {
    let white: Matrix = orthonormal(shapes).iter().map(|q| whiten(l, q)).collect();
    let m: Matrix = white
        .iter()
        .map(|a| white.iter().map(|b| dot(a, b)).collect())
        .collect();
    let mut v = vec![1.0; m.len()];
    for _ in 0..ITERATIONS {
        let w: Vec<f64> = m.iter().map(|row| dot(row, &v)).collect();
        let norm = dot(&w, &w).sqrt();
        v = w.into_iter().map(|x| x / norm).collect();
    }
    let gain = dot(&v, &m.iter().map(|row| dot(row, &v)).collect::<Vec<_>>());
    let direction = (0..WORDS)
        .map(|t| white.iter().zip(&v).map(|(w, c)| w[t] * c).sum::<f64>() / gain.sqrt())
        .collect();
    (direction, gain)
}

/// Standard deviation of a unit-variance whitened detector over `windows`.
fn spread(direction: &[f64], windows: &[Vec<f64>]) -> f64 {
    let values: Vec<f64> = windows.iter().map(|z| dot(direction, z)).collect();
    let mean = values.iter().sum::<f64>() / values.len() as f64;
    let square = values.iter().map(|v| (v - mean).powi(2)).sum::<f64>();
    (square / values.len() as f64).sqrt()
}

/// Length of the part of `u` outside the span of the orthonormal `basis`.
fn residual(u: &[f64], basis: &Matrix) -> f64 {
    let inside: f64 = basis.iter().map(|q| dot(u, q).powi(2)).sum();
    (dot(u, u) - inside).max(0.0).sqrt()
}

/// One-sided whitened detector for `shape`, with its threshold frozen at the
/// false-alarm budget over the calibration blocks `first`. Prints held-out null
/// triggers on the scored blocks `second`, then hits per amplitude for each
/// injection; the whitened read is linear, so an injection adds its amplitude
/// times its own read to every block's read.
fn decide(
    l: &Matrix,
    first: &Matrix,
    second: &Matrix,
    shape: &[f64],
    injections: &[(&str, &[f64])],
) {
    let template = whiten(l, shape);
    let norm = dot(&template, &template).sqrt();
    let read = |z: &[f64]| dot(&template, z) / norm;
    let mut null: Vec<f64> = first.iter().map(|z| read(z)).collect();
    null.sort_by(|a, b| b.total_cmp(a));
    let threshold = null[(FALSE_ALARM * null.len() as f64) as usize];
    let held: Vec<f64> = second.iter().map(|z| read(z)).collect();
    let triggers = |shift: f64| held.iter().filter(|&&v| v + shift > threshold).count();
    print!(
        "threshold {threshold:.2}, null {} of {}",
        triggers(0.0),
        held.len()
    );
    for (name, injection) in injections {
        let response = read(&whiten(l, injection));
        let hits: Vec<usize> = AMPLITUDES.iter().map(|a| triggers(a * response)).collect();
        print!("; {name} {hits:?}");
    }
    println!();
}

pub(crate) fn measured(calibration: &[i64], scored: &[i64]) {
    let mean = calibration.iter().sum::<i64>() as f64 / calibration.len() as f64;
    let centered = |x: &[i64]| -> Vec<f64> { x.iter().map(|&v| v as f64 - mean).collect() };
    let r = autocovariance(&centered(calibration));
    let covariance: Matrix = (0..WORDS)
        .map(|i| (0..WORDS).map(|j| r[i.abs_diff(j)]).collect())
        .collect();
    let l = cholesky(&covariance);
    let windows: Matrix = centered(scored)
        .windows(WORDS)
        .map(|w| whiten(&l, w))
        .collect();
    let blocks = |x: &[i64]| -> Matrix {
        centered(x)
            .chunks_exact(WORDS)
            .map(|b| whiten(&l, b))
            .collect()
    };
    let level = r[0].sqrt();
    // The three unit-seed histories of a law, as columns of its span.
    let span = |law: Law| -> Matrix {
        (0..3)
            .map(|seed| {
                let mut h: Vec<i64> = (0..3).map(|j| i64::from(j == seed)).collect();
                while h.len() < WORDS {
                    let n = h.len();
                    h.push(law.next([h[n - 3], h[n - 2], h[n - 1]]));
                }
                h.into_iter().map(|v| v as f64).collect()
            })
            .collect()
    };
    let sign = |odd: bool| if odd { -1.0 } else { 1.0 };
    let alternating: Vec<f64> = (0..WORDS).map(|t| sign(t % 2 == 1)).collect();
    let mut rows: Vec<(String, Matrix)> = LAWS
        .into_iter()
        .map(|law| {
            let (q, side) = law.label();
            (format!("{side}{q}"), span(law))
        })
        .collect();
    rows.extend(
        [
            ("alternating", alternating.clone()),
            (
                "Thue-Morse signs",
                (0..WORDS).map(|t| sign(t.count_ones() % 2 == 1)).collect(),
            ),
            ("constant", vec![1.0; WORDS]),
        ]
        .map(|(name, shape)| (name.to_string(), vec![shape])),
    );
    // Whitened, orthonormal spans of the laws, to price naming the law.
    let names: Vec<String> = rows.iter().map(|(name, _)| name.clone()).collect();
    let spans: Vec<Matrix> = rows[..LAWS.len()]
        .iter()
        .map(|(_, span)| orthonormal(&span.iter().map(|c| whiten(&l, c)).collect::<Matrix>()))
        .collect();
    println!(
        "whitened {WORDS}-word detection, calibration level {level:.1} counts: gain over white dB, RMS counts for d = {DETECTION}, scored spread"
    );
    for (i, (name, span)) in rows.into_iter().enumerate() {
        let (direction, gain) = best(&l, &span);
        let rms = DETECTION / (WORDS as f64 * gain).sqrt();
        let decibels = 10.0 * (gain * r[0]).log10();
        let below = 20.0 * (rms / level).log10();
        let check = spread(&direction, &windows);
        print!("{name}: {decibels:.1} dB, {rms:.2} counts ({below:.1} dB re level), {check:.3}");
        if i < LAWS.len() {
            // The nearest rival keeps the least of this history outside its span.
            let (outside, rival) = spans
                .iter()
                .zip(&names)
                .enumerate()
                .filter(|&(j, _)| j != i)
                .map(|(_, (basis, rival))| (residual(&direction, basis), rival))
                .min_by(|a, b| a.0.total_cmp(&b.0))
                .unwrap();
            let extra = -20.0 * outside.log10();
            print!(
                "; nearest rival {rival}, residual {outside:.3}, naming needs {extra:.1} dB more"
            );
        }
        println!();
    }
    // The plastic template at unit RMS: undo the whitening of its best direction.
    let (direction, _) = best(&l, &span(TEMPLATE));
    let raw: Vec<f64> = l.iter().map(|row| dot(row, &direction)).collect();
    let scale = (dot(&raw, &raw) / WORDS as f64).sqrt();
    let plastic: Vec<f64> = raw.iter().map(|v| v / scale).collect();
    let reversed: Vec<f64> = plastic.iter().rev().copied().collect();
    let late: Vec<f64> = [0.0]
        .into_iter()
        .chain(plastic[..WORDS - 1].iter().copied())
        .collect();
    let (first, second) = (blocks(calibration), blocks(scored));
    println!(
        "held-out decisions at false-alarm budget {FALSE_ALARM} from calibration blocks; full-template RMS {AMPLITUDES:?} counts (late: last sample outside the block)"
    );
    print!("plastic template: ");
    decide(
        &l,
        &first,
        &second,
        &plastic,
        &[
            ("matched", &plastic),
            ("reversed", &reversed),
            ("late", &late),
        ],
    );
    print!("alternating control: ");
    decide(
        &l,
        &first,
        &second,
        &alternating,
        &[("matched", &alternating)],
    );
}
