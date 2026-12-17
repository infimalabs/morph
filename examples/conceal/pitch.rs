//! Concealment has access to received history only: no labels, target or burst length.
use morph::cubic::{CubicStep, Orientation};

pub(super) const FRAME: usize = 320;
pub(super) const HISTORY: usize = 2;
pub(super) const BURST: usize = 3;
pub(super) type History = [i16; HISTORY * FRAME];
const PAIRS: usize = 40;
const SAMPLES: usize = BURST * FRAME;

struct Window([usize; PAIRS]);

impl Window {
    fn new(width: usize) -> Self {
        Self(std::array::from_fn(|i| {
            HISTORY * FRAME - 1 - i * (width - 1) / (PAIRS - 1)
        }))
    }

    fn read<'a>(&'a self, h: &'a History) -> impl Fn(usize) -> f64 + 'a {
        let x = self.0.map(|i| i64::from(h[i]));
        let sx = x.iter().sum::<i64>();
        let vx = PAIRS as i64 * x.iter().map(|a| a * a).sum::<i64>() - sx * sx;
        move |lag| {
            let (mut sy, mut yy, mut xy) = (0, 0, 0);
            for (&i, &a) in self.0.iter().zip(&x) {
                let b = i64::from(h[i - lag]);
                sy += b;
                yy += b * b;
                xy += a * b;
            }
            let vy = PAIRS as i64 * yy - sy * sy;
            let scale = i128::from(vx) * i128::from(vy);
            if scale == 0 {
                0.0
            } else {
                (PAIRS as i64 * xy - sx * sy) as f64 / (scale as f64).sqrt()
            }
        }
    }
}

pub(super) struct Bank {
    pitch: Window,
    full: Window,
    quarter: Window,
    plastic: [Window; 2],
}

pub(super) struct Choice {
    pub scores: [f64; 3],
    pub candidates: [[f64; SAMPLES]; 2], // repeat, fade
}

fn best(lags: impl Iterator<Item = usize>, corr: &impl Fn(usize) -> f64) -> (f64, usize) {
    // Ascending scan and strict improvement choose the shortest lag on a tie.
    lags.map(|lag| (corr(lag), lag))
        .reduce(|a, b| if b.0 > a.0 { b } else { a })
        .unwrap()
}

impl Bank {
    pub(super) fn new() -> Self {
        let rho = CubicStep::new(1.0, Orientation::Forward)
            .unwrap()
            .scale()
            .factor()
            .unwrap();
        Self {
            pitch: Window::new(FRAME / 2),
            full: Window::new(FRAME),
            quarter: Window::new(FRAME / 4),
            plastic: [1, 2].map(|i| Window::new((FRAME as f64 / rho.powi(i)).round() as usize)),
        }
    }

    pub(super) fn predict(&self, h: &History) -> Choice {
        let corr = self.pitch.read(h);
        let (_, coarse) = best((40..=240).step_by(4), &corr);
        let (pitch, lag) = best(40.max(coarse - 3)..=240.min(coarse + 3), &corr);
        let full = self.full.read(h)(lag);
        let dyadic = full.min(pitch).min(self.quarter.read(h)(lag));
        let plastic = self.plastic.iter().fold(full, |s, w| s.min(w.read(h)(lag)));
        let repeat = std::array::from_fn(|i| f64::from(h[h.len() - lag + i % lag]));
        let fade = std::array::from_fn(|i| repeat[i] * (1.0 - i as f64 / FRAME as f64).max(0.0));
        Choice {
            scores: [pitch, dyadic, plastic],
            candidates: [repeat, fade],
        }
    }
}

pub(super) fn errors(target: &[i16], choice: &Choice) -> [f64; 2] {
    std::array::from_fn(|arm| {
        target
            .iter()
            .zip(&choice.candidates[arm])
            .map(|(&x, &y)| (f64::from(x) - y).powi(2))
            .sum::<f64>()
            / 32768.0_f64.powi(2)
    })
}

pub(super) fn identical_prefix(bank: &Bank) -> f64 {
    let prefix = std::array::from_fn(|i| ((i % 73) as i16 - 36) * 512);
    let Choice {
        candidates: [a, b], ..
    } = bank.predict(&prefix);
    let mut sums = [0.0; 3];
    for (&a, &b) in a[..FRAME].iter().zip(&b) {
        let mid = (a + b) / 2.0;
        for (sum, diff) in sums.iter_mut().zip([a - b, a - mid, b - mid]) {
            *sum += diff * diff;
        }
    }
    let [gap, left, right] = sums.map(|s| s / (FRAME as f64 * 32768.0_f64.powi(2)));
    let bound = gap / 4.0;
    assert!((left - bound).abs() < 1e-14 && (right - bound).abs() < 1e-14);
    bound
}
