//! A chosen turn, not a fitted law. Each point compares the three successive
//! thirds ending at that tick. Their mean carries the level; the two contrasts
//! carry a turn without putting the tick itself on a circle.

use core::fmt::Write;

use super::{Chart, Hue, Shape, Stream, push};
#[cfg(any(target_arch = "wasm32", test))]
use crate::scene::Scene;

// A moving time axis and a common scale require repositioning old dots. Bound
// this work even on a million-tick feed; neither the reader nor its scores roll.
const HISTORY: usize = 32_768;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Wave {
    pub(super) lag: usize,
    wrap: u8,
}

impl Shape {
    pub(crate) fn tuned(self, lag: usize, wrap: u8) -> Option<Self> {
        if !matches!(self, Self::Wave(_)) {
            return Some(self);
        }
        ((3..=2880).contains(&lag) && lag.is_multiple_of(3) && wrap <= 100)
            .then_some(Self::Wave(Wave { lag, wrap }))
    }
}

#[derive(Debug, Default)]
pub(super) struct Frame {
    // Sums, not rounded means. Subtract the offset before converting to float.
    low: i128,
    high: i128,
    pub(super) first: usize,
    last: usize,
}

impl Wave {
    pub(super) const SIX: Self = Self { lag: 6, wrap: 100 };

    fn displayed(self, s: &Stream) -> impl Iterator<Item = (usize, usize, [i128; 3])> + '_ {
        let first = (s.words.len() + s.missed()).saturating_sub(HISTORY);
        self.samples(s, s.words.len().saturating_sub(HISTORY))
            .filter(move |&(_, tick, _)| tick >= first)
    }

    /// Complete windows only, newest third first. Re-seed after a missing
    /// tick; otherwise just the four words at the boundaries change the sums.
    pub(super) fn samples(
        self,
        s: &Stream,
        from: usize,
    ) -> impl Iterator<Item = (usize, usize, [i128; 3])> + '_ {
        let width = self.lag / 3;
        let mut sums = [0; 3];
        (from..s.words.len()).filter_map(move |i| {
            let (start, missed) = s.run(i);
            if i + 1 - start < self.lag {
                return None;
            }
            if i == from || i + 1 - start == self.lag {
                sums = self.sums(&s.words[i + 1 - self.lag..i], s.words[i]);
            } else {
                let mut enter = i128::from(s.words[i]);
                for (j, sum) in sums.iter_mut().enumerate() {
                    let leave = i128::from(s.words[i - (j + 1) * width]);
                    *sum += enter - leave;
                    enter = leave;
                }
            }
            Some((i, i + missed, sums))
        })
    }

    fn sums(self, previous: &[i64], word: i64) -> [i128; 3] {
        let mut sums = [i128::from(word), 0, 0];
        for (j, third) in previous.chunks(self.lag / 3).enumerate() {
            sums[2 - j] += third.iter().copied().map(i128::from).sum::<i128>();
        }
        sums
    }

    pub(super) fn point(self, frame: &Frame, tick: usize, sums: [i128; 3]) -> [f32; 3] {
        let t = 2.0 * (tick - frame.first) as f64 / (frame.last - frame.first).max(1) as f64 - 1.0;
        let [a, b, c] = sums.map(|x| {
            (2 * x - frame.high - frame.low) as f64 / (frame.high - frame.low).max(1) as f64
        });
        let across = (2.0 * a - b - c) / 3.0;
        let up = (b - c) / 3.0_f64.sqrt();
        let level = (a + b + c) / 3.0;
        // Lift chronology out of the plane during the fold. Only a complete
        // fold removes time, letting identical triples occupy one point.
        let p = f64::from(self.wrap) / 100.0;
        let q = 1.0 - p;
        [
            q * t + p * across,
            q * a + p * up,
            p * (2.0 * q * t + p * level),
        ]
        .map(|x| x as f32)
    }

    #[cfg(any(target_arch = "wasm32", test))]
    pub(super) fn guide(self, s: &Stream, frame: &Frame, i: usize, word: i64) -> [f32; 3] {
        let sums = self.sums(&s.words[i + 1 - self.lag..i], word);
        self.point(frame, i + s.missed(), sums)
    }

    pub(super) fn report(self, s: &Stream, out: &mut String) {
        let n = s.words.len();
        let run = &s.words[s.run(n).0..];
        let lag = self.lag;
        if run.len() < lag {
            let _ = write!(out, "\nGathering one turn · {}/{lag} ticks", run.len());
            return;
        }
        let count = (run.len() - lag).min(lag);
        if count == 0 {
            let _ = write!(out, "\nFirst {lag} ticks · no return yet");
            return;
        }
        let mut equal = 0;
        let mut error = 0_u128;
        for i in run.len() - count..run.len() {
            let diff = run[i].abs_diff(run[i - lag]);
            equal += usize::from(diff == 0);
            error += u128::from(diff);
        }
        let mean = error as f64 / count as f64;
        let _ = write!(
            out,
            "\nLag {lag} · {equal}/{count} raw matches · mean |Δ| {mean:.2}"
        );
    }
}

impl Chart {
    pub(super) fn lay_wave(
        &mut self,
        strands: &[Stream],
        wave: Wave,
        hue: Hue,
        points: &mut Vec<f32>,
    ) {
        self.shape = Some(Shape::Wave(wave));
        points.clear();
        let frame = &mut self.wave;
        *frame = Frame {
            low: i128::MAX,
            high: i128::MIN,
            first: usize::MAX,
            last: 0,
        };
        for s in strands {
            for (_, tick, sums) in wave.displayed(s) {
                frame.first = frame.first.min(tick);
                frame.last = frame.last.max(tick);
                for x in sums {
                    frame.low = frame.low.min(x);
                    frame.high = frame.high.max(x);
                }
            }
        }
        for s in strands {
            for (i, tick, sums) in wave.displayed(s) {
                let [x, y, z] = wave.point(frame, tick, sums);
                let tint = s.color(s.marks[i], hue).map(|c| c * 0.58);
                push(points, x, y, z, tint);
            }
        }
    }
}

#[cfg(any(target_arch = "wasm32", test))]
impl Scene {
    /// A slider changes the measurement, not the clock. Never replay a feed
    /// or read even one new sample to change the turn or unwind the path.
    pub(crate) fn retune_wave(&mut self, shape: Option<Shape>) -> bool {
        let Some(shape @ Shape::Wave(_)) = shape else {
            return false;
        };
        if let Some(s) = &mut self.stream {
            if s.shape == shape {
                return false;
            }
            s.shape = shape;
            s.lay(&mut self.points, &mut self.labels);
        } else if let Some(rows) = &mut self.strands {
            if rows.shape == Some(shape) {
                return false;
            }
            rows.shape = Some(shape);
            rows.lay(&mut self.points, &mut self.labels);
        } else {
            return false;
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::link;
    use crate::scene::{STRIDE, View, parse_rows, tests::params};

    fn probe(lag: usize, wrap: u8) -> Option<Shape> {
        Shape::Wave(Wave::SIX).tuned(lag, wrap)
    }

    #[test]
    fn only_the_matched_turn_lies_on_a_level_circle() {
        let mut scene = Scene::default();
        let mut setup = params(View::Stream);
        setup.stream.shape = probe(6, 100);
        scene.build(&setup).unwrap();
        // Integer samples proportional to sin(t π/3), including a large DC offset.
        let wave = [0, 1, 1, 0, -1, -1];
        scene.feed(18, |v| Some((i64::MAX - 1) + wave[v.len() % 6]));
        let dots = scene.points.chunks_exact(STRIDE);
        assert_eq!(dots.len(), 13);
        for (i, p) in dots.enumerate() {
            let theta = std::f32::consts::TAU * i as f32 / 6.;
            assert!((p[0] + theta.cos()).abs() < 1e-5);
            assert!((p[1] + theta.sin()).abs() < 1e-5);
            assert_eq!(p[2], 0.);
        }
        let first = scene.points.clone();
        let mut report = String::new();
        scene.forecast(&mut report);
        assert!(report.contains("6/6 raw matches"));
        scene.retune_wave(probe(6, 0));
        assert_eq!(&scene.points[..3], &[-1., -1., 0.]);
        assert_eq!(&scene.points[12 * STRIDE..][..3], &[1., -1., 0.]);
        scene.retune_wave(probe(6, 50));
        assert_eq!(scene.points[2], -0.5);
        assert_eq!(scene.points[12 * STRIDE + 2], 0.5);
        scene.retune_wave(probe(3, 100));
        assert!(scene.points.chunks_exact(STRIDE).any(|p| p[2] > 0.5));
        report.clear();
        scene.forecast(&mut report);
        assert!(report.contains("1/3 raw matches"));
        scene.retune_wave(probe(6, 100));
        assert_eq!(scene.points, first);
        assert_eq!(scene.fed(), 18);
    }

    #[test]
    fn a_collapse_does_not_grant_raw_matches_or_score_forecasts() {
        let mut scene = Scene::default();
        let mut setup = params(View::Stream);
        setup.stream.shape = probe(6, 100);
        scene.build(&setup).unwrap();
        scene.feed(12, |_| Some(7));
        assert!(scene.points.chunks_exact(STRIDE).all(|p| p[..3] == [0.; 3]));
        let predicted = scene.guides().next().unwrap().next().unwrap();
        scene.feed(1, |_| Some(8));
        let guide = scene.guides().next().unwrap();
        assert_ne!(guide.miss().unwrap(), guide.observed());
        assert_eq!(guide.miss().unwrap()[..2], predicted[..2]);
        assert_eq!(guide.observed(), scene.points[7 * STRIDE..][..3]);
        let mut report = String::new();
        scene.forecast(&mut report);
        assert!(report.contains("miss: expected 7"));
        assert!(report.contains("5/6 raw matches"));
    }

    #[test]
    fn a_gap_restarts_only_its_own_path_including_the_warmup() {
        let mut scene = Scene::default();
        let mut setup = params(View::Stream);
        setup.stream.rows = parse_rows("channels 1 2");
        setup.stream.shape = probe(3, 100);
        scene.build(&setup).unwrap();
        scene.feed_rows(6, |i, row| {
            row.extend([(i != 3).then_some(i as i64), Some(7)]);
            true
        });
        assert_eq!(scene.points.len(), 5 * STRIDE);
        let mut display = String::new();
        scene.forecast(&mut display);
        assert!(display.contains("Gathering one turn · 2/3"));
        assert!(display.contains("3/3 raw matches"));
        assert_eq!(scene.guides().count(), 1);
        scene.feed_rows(1, |_, row| {
            row.extend([Some(6), Some(7)]);
            true
        });
        let mut guides = scene.guides();
        let restarted = guides.next().unwrap();
        assert_eq!(restarted.tail().count(), 1);
        assert_eq!(restarted.observed(), scene.points[STRIDE..][..3]);
        assert_eq!(guides.next().unwrap().tail().count(), 4);
    }

    #[test]
    fn replaying_a_wave_tests_the_same_prediction_as_time() {
        let mut scene = Scene::default();
        for stop in [495, 496, 721] {
            let link = format!("#view=stream&stop={stop}");
            link::stream(&link, &mut scene).unwrap();
            let mut expected = String::new();
            scene.forecast(&mut expected);
            link::stream(&format!("{link}&shape=wave&lag=3&wrap=75"), &mut scene).unwrap();
            let mut report = String::new();
            scene.forecast(&mut report);
            assert!(report.starts_with(&expected));
            let guide = scene.guides().next().unwrap();
            assert_eq!(guide.tail().last().unwrap().1, guide.observed());
            assert_eq!(guide.miss().is_some(), stop == 721);
        }
        for bad in ["lag=0", "lag=4", "lag=2883", "wrap=101"] {
            assert!(
                link::stream(
                    &format!("#view=stream&stop=30&shape=wave&{bad}"),
                    &mut scene
                )
                .is_err()
            );
        }
    }
}
