//! Four readings of one velocity, before and after removing the moving basis.
use super::marks::{Vector, point, strip, xyz};
use super::ringdown::Measure;
use super::{PALETTE, Scene, put, ringdown};
use std::array::from_fn;
use std::fmt::Write;

#[derive(Clone, Copy)]
pub(crate) struct Settings {
    pub sample: usize,
    pub spacing: f64,
    pub tilt: f64,
    pub drift: f64,
    pub matched: bool,
    pub locked: bool,
}

const O: Vector = [0.; 3];
const WHITE: [f32; 3] = [0.95, 0.97, 1.];
const MODEL: [f32; 3] = [0.2, 1., 0.8];

fn scale(v: Vector, t: f64) -> Vector {
    v.map(|x| t * x)
}

// The same edge from the middle pair belongs to both triples. Hatch the
// shared triangular face in its plane, not in the camera's image plane.
fn triples(scene: &mut Scene, [a, b, c, d]: [Vector; 4]) {
    for (tip, color) in [(a, PALETTE[6]), (d, PALETTE[1])] {
        strip(scene, [O, tip, b], color.map(|v| v * 0.65));
        strip(scene, [tip, c], color.map(|v| v * 0.65));
    }
    strip(scene, [O, b, c, O], [0.56, 0.62, 0.72]);
    for n in 1..12 {
        let t = f64::from(n) / 12.;
        strip(scene, [scale(b, t), scale(c, t)], [0.24, 0.31, 0.39]);
    }
}

// In the turning plane the two triangles share the ray to tip 1.
fn triangles(scene: &mut Scene, [a, b, c, _]: [Vector; 4]) {
    for (tip, color) in [(a, PALETTE[6]), (c, PALETTE[1])] {
        strip(scene, [O, tip, b], color);
        for j in 1..10 {
            let t = f64::from(j) / 10.;
            strip(scene, [scale(tip, t), scale(b, t)], color.map(|x| x * 0.5));
        }
    }
    strip(scene, [O, b], WHITE);
}

// Offset the two length rulers to either side of the same line. Short
// witness lines join their ends to the true positions of the tips.
fn lengths(scene: &mut Scene, [a, b, _, _]: [Vector; 4]) {
    for (tip, s, color) in [(a, 0.09, PALETTE[6]), (b, -0.09, PALETTE[1])] {
        let offset = [s * a[1], -s * a[0], 0.];
        let end = from_fn(|i| tip[i] + offset[i]);
        strip(scene, [O, offset, end, tip], color);
    }
}

impl Settings {
    pub(crate) fn draw(self, scene: &mut Scene) -> ringdown::Trace {
        let trace = ringdown::capture(self.spacing, self.tilt, self.drift, self.matched);
        scene.clear();
        scene.spacing = None;
        scene.summary.clear();
        scene.watch.library = 0.;
        // Keep the scale and origin fixed as the detector and sample move.
        scene.bounds = [-0.48, -0.48, -0.48, 1.08, 1.08, 1.08];
        let path = if self.locked {
            trace.locked
        } else {
            trace.observed.each_ref().map(|arrows| arrows[3])
        };
        let n = self.sample;
        // Label the endpoints first: projection can put the start almost
        // on A, or a late capture in front of the end.
        if self.locked && self.matched {
            put(&mut scene.labels, xyz(path[n]), "0–3");
        } else {
            for i in [0, 3, 1, 2] {
                let name = ["0 start", "1", "2", "3 end"][i];
                put(&mut scene.labels, xyz(path[i]), name);
            }
        }
        for (i, label) in ["A", "B", "C"].into_iter().enumerate() {
            let tip = if self.locked {
                trace.observed[0][i]
            } else {
                strip(
                    scene,
                    trace.observed.iter().map(|frame| frame[i]),
                    [0.2, 0.26, 0.35],
                );
                trace.observed[n][i]
            };
            let color = [0.44, 0.58, 0.76];
            strip(scene, [O, tip], color);
            // Arrowheads follow each reference under every detector change.
            let base = scale(tip, 0.92);
            for j in 0..3 {
                let mut wing = O;
                wing[(j + 1) % 3] = tip[(j + 2) % 3] * 0.035;
                wing[(j + 2) % 3] = -tip[(j + 1) % 3] * 0.035;
                let end = |s: f64| from_fn(|k| base[k] + s * wing[k]);
                strip(scene, [end(-1.), tip, end(1.)], color);
            }
            put(&mut scene.labels, xyz(scale(tip, 0.5)), label);
        }
        if self.locked {
            match trace.measure {
                Measure::Volume => triples(scene, path),
                Measure::Area => triangles(scene, path),
                Measure::Length => lengths(scene, path),
                Measure::Frozen => {}
            }
        }
        let colors = [PALETTE[6], [0.65, 0.9, 1.], [1., 0.8, 0.48], PALETTE[1]];
        if self.locked {
            // Fit only 0 and 2. Keep 1 and 3 as independent dots, never
            // restarting the model at a measured tip along the curve.
            const PER_GAP: u32 = 16;
            if !self.matched
                && let Some(step) = ringdown::calibrated_step(path[0], path[2], 2 * PER_GAP)
            {
                let curve = std::iter::successors(Some(path[0]), |&tip| Some(step(tip)));
                strip(scene, curve.take(3 * PER_GAP as usize + 1), MODEL);
            }
        } else {
            for (pair, color) in path.windows(2).zip([colors[0], WHITE, colors[3]]) {
                strip(scene, pair.iter().copied(), color);
            }
        }
        strip(scene, [O, path[n]], WHITE);
        point(scene, O, WHITE, 0.42);
        point(scene, path[n], WHITE, 0.65);
        for (i, tip) in path.into_iter().enumerate() {
            if self.locked && self.matched && i != n {
                continue;
            }
            point(scene, tip, colors[i], if i == n { 1.38 } else { 0.88 });
        }
        let _ = writeln!(scene.summary, "In A, B, C coordinates:");
        for (k, [x, y, z]) in trace.locked.iter().enumerate() {
            let _ = writeln!(scene.summary, "{k}: {x:+.4}  {y:+.4}  {z:+.4}");
        }
        if trace.interval.is_some() {
            let [a, b] = trace.measures;
            let _ = write!(
                scene.summary,
                "Δ = −ln({b:+.5e} / {a:+.5e}) / {:.6}",
                trace.measure.rate()
            );
        }
        trace
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn two_locked_tips_fill_the_gap_and_predict_the_fourth() {
        use crate::scene::STRIDE;

        let mut scene = Scene::default();
        let model = |s: &Scene| {
            s.lines
                .chunks_exact(STRIDE)
                .filter(|p| p[3..6] == MODEL)
                .map(|p| [p[0], p[1], p[2]])
                .collect::<Vec<_>>()
        };
        for tilt in [0., 1e-12, 0.4, 1. - 1e-12, 1.] {
            for spacing in [0.2, 0.85, 1.] {
                let settings = Settings {
                    sample: 1,
                    spacing,
                    tilt,
                    drift: -1.,
                    matched: false,
                    locked: true,
                };
                let trace = settings.draw(&mut scene);
                let curve = model(&scene);
                let gap = (curve.len() - 1) / 3;
                let midway = ringdown::capture(spacing / 2., tilt, 1., false).locked[1];
                let checks = [
                    (gap / 2, midway),
                    (gap, trace.locked[1]),
                    (3 * gap, trace.locked[3]),
                ];
                for (index, expected) in checks {
                    for (value, target) in curve[index].into_iter().zip(expected) {
                        assert!((f64::from(value) - target).abs() < 1e-6);
                    }
                }
                for (locked, matched) in [(true, true), (false, false)] {
                    Settings {
                        locked,
                        matched,
                        ..settings
                    }
                    .draw(&mut scene);
                    assert!(model(&scene).is_empty());
                }
            }
        }
    }

    #[test]
    fn locking_removes_drift_without_fitting_each_sample() {
        let mut scene = Scene::default();
        for spacing in [0.5, 1.] {
            for sample in 0..4 {
                let mut settings = Settings {
                    sample,
                    spacing,
                    tilt: 0.4,
                    drift: 0.,
                    matched: false,
                    locked: true,
                };
                let trace = settings.draw(&mut scene);
                let points = scene.points.clone();
                let lines = scene.lines.clone();
                settings.drift = 1.;
                let moved = settings.draw(&mut scene);
                assert_eq!(points, scene.points);
                assert_eq!(lines, scene.lines);
                assert!((moved.interval.unwrap() - spacing).abs() < 1e-9);
                settings.locked = false;
                settings.draw(&mut scene);
                assert_ne!(lines, scene.lines);
                for (i, tip) in moved.observed.iter().enumerate() {
                    let [x, y, z] = trace.locked[i];
                    let [a, b, c, p] = *tip;
                    for k in 0..3 {
                        assert!((x * a[k] + y * b[k] + z * c[k] - p[k]).abs() < 1e-9);
                    }
                }
            }
        }
    }
}
