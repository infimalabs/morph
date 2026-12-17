//! An offline comparison with the same cached dot product after every uncertain round.
use super::*;
use std::{hint::black_box, time::Instant};

const PERIOD: usize = 8;
const LIMIT: f64 = 32.;

fn mul([a, b]: [f64; 2], [u, v]: [f64; 2]) -> [f64; 2] {
    [a * u - b * v, a * v + b * u]
}

struct Guard {
    inv: [f64; 2],
    radius: f64,
}
impl Guard {
    fn new(a: f64, b: f64, weights: &[[f64; 2]], norm: f64) -> Self {
        let inv = [a / (a * a + b * b), -b / (a * a + b * b)];
        // Infinity norm of the rounded inverse multiplication, not the ideal |1/z|.
        let q = inv[0].abs() + inv[1].abs();
        assert!(q < 1.5 && weights[0] == [1., 0.]);
        let eps = f64::EPSILON;
        let mut defect = 0.;
        for pair in weights.windows(2) {
            let p = mul(inv, pair[1]);
            defect += (p[0] - pair[0][0]).abs().max((p[1] - pair[0][1]).abs());
        }
        // Measured coefficient defects plus slack for rounding their measurement,
        // the slide, and envelope arithmetic. Restricted to these finite kernels.
        let direct = 8. * weights.len() as f64 * eps * LIMIT * norm;
        let local = LIMIT * (defect + 64. * eps * norm);
        let mut err = direct;
        for _ in 1..PERIOD {
            err = 1.5 * err + local;
        }
        assert!(err < LIMIT * norm);
        let radius = (err + direct) / norm * 1e9 + 16. * eps * LIMIT * 1e9;
        Self { inv, radius }
    }
}

#[derive(Default)]
struct Work {
    refresh: usize,
    outside: usize,
    slides: usize,
    near: usize,
}

fn sliding(
    x: &[f64],
    weights: &[[f64; 2]],
    norm: f64,
    g: &Guard,
    mut emit: impl FnMut([i64; 2]),
) -> Work {
    let w = weights.len();
    let last = weights[w - 1];
    let mut sum = [0.; 2];
    let mut work = Work::default();
    let mut safe_at = 0;
    for (k, &v) in x.iter().take(w - 1).enumerate() {
        if v.abs() > LIMIT {
            safe_at = k + 2;
        }
    }
    for (i, win) in x.windows(w).enumerate() {
        let new = win[w - 1];
        if new.abs() > LIMIT {
            safe_at = i + w + 1;
        }
        if i < safe_at {
            work.outside += 1;
        } else if i % PERIOD == 0 {
            work.refresh += 1;
        } else {
            work.slides += 1;
            let [u, v] = mul(g.inv, [sum[0] - x[i - 1], sum[1]]);
            sum = [u + new * last[0], v + new * last[1]];
            let scaled = sum.map(|y| y / norm * 1e9);
            let rounded = scaled.map(f64::round);
            if (0..2).all(|j| (scaled[j] - rounded[j]).abs() < 0.5 - g.radius) {
                emit(rounded.map(|y| y as i64));
                continue;
            }
            work.near += 1;
        }
        sum = dot(win, weights);
        emit(stamp(sum, norm));
    }
    work
}

fn ns(mut run: impl FnMut(), n: usize) -> f64 {
    let mut times = [0.; 5];
    for t in &mut times {
        let start = Instant::now();
        for _ in 0..32 {
            run();
        }
        *t = start.elapsed().as_secs_f64() * 1e9 / (32 * n) as f64;
    }
    times.sort_by(f64::total_cmp);
    times[2]
}

pub(super) fn trial(name: &str, x: &[f64]) {
    for r in [Pisot, GoldenAngle, Ordinary] {
        for w in [4, 8, 16] {
            let (a, b) = spiral(r);
            let (weights, norm) = kernel(w, a, b);
            let g = Guard::new(a, b, &weights, norm);
            let direct = features(x, w, r);
            let mut rolled = Vec::with_capacity(direct.len());
            let work = sliding(x, &weights, norm, &g, |p| rolled.push(p));
            assert_eq!(direct, rolled);
            let matrix: Vec<_> = x.windows(w).map(|v| stamp(horner(v, a, b), norm)).collect();
            let matrix_keys = direct.iter().zip(&matrix).filter(|(a, b)| a != b).count();
            let mut matrix_picks = 0;
            for t in WARM..x.len() - 1 {
                for lags in [&NEAR, &MIXED] {
                    let pick = choose(&x[..=t], &direct, r, w, lags);
                    assert_eq!(pick, choose(&x[..=t], &rolled, r, w, lags));
                    matrix_picks += usize::from(pick != choose(&x[..=t], &matrix, r, w, lags));
                }
            }
            let n = direct.len();
            let dots = work.refresh + work.outside + work.near;
            assert_eq!(dots + work.slides - work.near, n);
            println!(
                "{name} {r:?} w={w} refresh={} outside={} attempted={} near={} mul/add dot={}/{} guarded={}/{} independent Horner key/pick differences={matrix_keys}/{matrix_picks}",
                work.refresh,
                work.outside,
                work.slides,
                work.near,
                2 * w * n,
                2 * w * n,
                2 * w * dots + 6 * work.slides,
                2 * w * dots + 5 * work.slides
            );
            if name == "Google/0 ordered" {
                let sample = &x[..512];
                let n = sample.len() + 1 - w;
                let direct_ns = ns(
                    || {
                        for win in black_box(sample).windows(w) {
                            black_box(stamp(dot(win, &weights), norm));
                        }
                    },
                    n,
                );
                let sliding_ns = ns(
                    || {
                        sliding(black_box(sample), &weights, norm, &g, |p| {
                            black_box(p);
                        });
                    },
                    n,
                );
                let matrix_ns = ns(
                    || {
                        for win in black_box(sample).windows(w) {
                            black_box(stamp(horner(win, a, b), norm));
                        }
                    },
                    n,
                );
                println!(
                    "  cached dot / guarded slide / real Horner ns/window {direct_ns:.2} {sliding_ns:.2} {matrix_ns:.2}"
                );
                let mut half = vec![0.; 2 * w];
                half[1] = 0.5 * norm / 1e9;
                for (control, y) in [
                    ("half", half),
                    (
                        "wide",
                        (0..4 * w)
                            .map(|k| if k == w { 1e8 } else { 1e-10 })
                            .collect(),
                    ),
                    ("flat", vec![2.; 4 * w]),
                ] {
                    let direct = features(&y, w, r);
                    let mut k = 0;
                    let count = sliding(&y, &weights, norm, &g, |p| {
                        assert_eq!(p, direct[k]);
                        k += 1;
                    });
                    assert_eq!(k, direct.len());
                    assert!(control != "half" || count.near > 0);
                    assert!(control != "wide" || count.outside > 0);
                }
            }
        }
    }
}
