//! Two free-vector diagrams on one scale. Translation separates the
//! stations on screen; it never enters the reports or the inferred map.
use super::marks::{Vector, point, strip, xyz};
use super::registration::{
    Beacon, Estimate, GROWTH, Registration, apply, basis, cross, direct, dot, observe,
};
use super::{Label, PALETTE, Scene, Side};
use crate::camera::Orbit;
use std::array::from_fn;
use std::f64::consts::TAU;
use std::fmt::Write;

type Point = [f32; 3];
const SEND: Point = [-3.5, 0., 0.];
const RECEIVE: Point = [0.; 3];

// The turning plane is perpendicular to the left eigenvector (1, ρ², ρ).
pub(crate) const PROBES: [Vector; 4] = [
    [1., 0., 0.],
    [GROWTH[1] * 0.75, 0., -0.75],
    [0.25, GROWTH[1] * 0.25, GROWTH[2] * 0.25],
    [0.; 3],
];

// Both candidate operators and their inverses commute with T. Knowing Av
// therefore gives the entire image [Av, TAv, T²Av] without another solve.
#[derive(Clone, Copy)]
pub(crate) struct Probe {
    axes: [Vector; 3],
}

impl Probe {
    fn new(v: Vector) -> Self {
        Self { axes: basis(v) }
    }

    // Volume in unit balls. Slider values round-trip through decimal
    // strings (about 15 significant digits). Compare against the product
    // of lengths so the display precision doesn't depend on probe size.
    pub fn volume(self) -> Option<f64> {
        let [a, b, c] = self.axes;
        let det = dot(a, cross(b, c)).abs();
        let uncertainty = 1e-13 * (dot(a, a) * dot(b, b) * dot(c, c)).sqrt();
        (det > uncertainty || a == [0.; 3]).then_some(det)
    }

    /// The silhouette is the envelope of supporting lines, not the image
    /// of any one equator. Return its centre and two pixel semiaxes.
    pub fn outline(self, origin: Point, m: &[f32; 16], size: [f32; 2]) -> Option<[[f64; 2]; 3]> {
        let row = |i: usize| {
            let v = [m[i], m[i + 4], m[i + 8]].map(f64::from);
            (
                dot(v, origin.map(f64::from)) + f64::from(m[i + 12]),
                self.axes.map(|a| dot(v, a)),
            )
        };
        let (w, c) = row(3);
        let d = w * w - dot(c, c);
        if w <= 0. || d <= 0. {
            return None; // Crosses the eye plane: no bounded ellipse.
        }
        // Relative to the projected origin the image is B u / (w + c·u)
        // for |u|≤1. A support value h along n solves |Bᵀn − hc|² = h²w².
        // Its two roots give the centre shift and squared half-width.
        let mut center = [0.; 2];
        let mut shift = [0.; 2];
        let [x, y] = [0, 1].map(|i| {
            let (offset, v) = row(i);
            let half = f64::from(size[i]) / 2.;
            let scale = if i == 0 { half } else { -half };
            let b = from_fn(|k| scale * (v[k] - c[k] * offset / w));
            shift[i] = -dot(b, c) / d;
            center[i] = half + scale * offset / w + shift[i];
            b
        });
        let xx = dot(x, x) / d + shift[0].powi(2);
        let yy = dot(y, y) / d + shift[1].powi(2);
        let xy = dot(x, y) / d + shift[0] * shift[1];
        let gap = (xx - yy).hypot(2. * xy);
        let major = ((xx + yy + gap) / 2.).sqrt();
        let minor = ((xx + yy - gap).max(0.) / 2.).sqrt();
        let (s, c) = (0.5 * (2. * xy).atan2(xx - yy)).sin_cos();
        Some([center, [major * c, major * s], [-minor * s, minor * c]])
    }

    fn draw(self, scene: &mut Scene, origin: Point, color: Point, circle: &[(f64, f64)]) {
        let [a, b, c] = self.axes;
        if a == [0.; 3] {
            return;
        }
        let o = origin.map(f64::from);
        // A tilted graticule in coefficient space keeps depth visible
        // from Front, even when two arrow tips project to the same pixel.
        let p: Vector = from_fn(|i| (a[i] - b[i]) / 2_f64.sqrt());
        let q: Vector = from_fn(|i| (a[i] + b[i] - 2. * c[i]) / 6_f64.sqrt());
        let n: Vector = from_fn(|i| (a[i] + b[i] + c[i]) / 3_f64.sqrt());
        let mut ring = |center: Vector, x: Vector, y: Vector, intensity| {
            strip(
                scene,
                circle
                    .iter()
                    .map(|&(s, t)| from_fn(|i| center[i] + s * x[i] + t * y[i])),
                color.map(|f| f * intensity),
            );
        };
        for j in 0..6 {
            let (s, t) = circle[4 * j];
            ring(o, from_fn(|i| s * p[i] + t * q[i]), n, 0.62);
        }
        for j in [0, 4, 8, 40, 44] {
            let (h, r) = circle[j];
            ring(
                from_fn(|i| o[i] + h * n[i]),
                p.map(|x| r * x),
                q.map(|x| r * x),
                0.76,
            );
        }
        for (i, v) in self.axes.into_iter().enumerate() {
            let end = from_fn(|k| o[k] + v[k]);
            strip(scene, [o, end], color);
            if i > 0 {
                point(scene, end, color, if i == 1 { 0.82 } else { 0.53 });
            }
        }
    }

    // Return labels on the coefficient sphere, even for a flat probe.
    fn boundary(self, weights: Vector, cutoff: f64) -> Option<Cut> {
        let normal = self.axes.map(|a| dot(a, weights));
        let length = dot(normal, normal).sqrt();
        if length == 0. || cutoff.abs() > length {
            return None;
        }
        let n = normal.map(|x| x / length);
        let h = cutoff / length;
        let radius = (1. - h * h).sqrt();
        let axis = if n[0].abs() < 0.8 {
            [1., 0., 0.]
        } else {
            [0., 1., 0.]
        };
        let u = cross(n, axis);
        let norm = dot(u, u).sqrt();
        let u = u.map(|x| x / norm);
        let v = cross(n, u);
        Some(Cut {
            center: n.map(|x| h * x),
            sine: u.map(|x| radius * x),
            cosine: v.map(|x| radius * x),
        })
    }
}

// Map the circle's centre and two radii once, not every vertex separately.
struct Cut {
    center: Vector,
    sine: Vector,
    cosine: Vector,
}

impl Cut {
    fn at(&self, (s, c): (f64, f64)) -> Vector {
        from_fn(|i| self.center[i] + s * self.sine[i] + c * self.cosine[i])
    }

    fn draw(
        &self,
        scene: &mut Scene,
        probe: Probe,
        origin: Point,
        circle: &[(f64, f64)],
        copied: bool,
    ) {
        let center = apply(probe.axes, self.center);
        let image = Cut {
            center: from_fn(|i| f64::from(origin[i]) + center[i]),
            sine: apply(probe.axes, self.sine),
            cosine: apply(probe.axes, self.cosine),
        };
        let color = if copied { [1., 0.37, 0.65] } else { [1.; 3] };
        // A tangent has no radius. On Line even an interior circle maps
        // to one point, up to the same slider precision as Probe::volume.
        let extent = dot(image.sine, image.sine) + dot(image.cosine, image.cosine);
        let scale = probe.axes.into_iter().map(|v| dot(v, v)).sum::<f64>();
        if extent <= 1e-26 * scale {
            point(scene, image.center, color, if copied { 1.6 } else { 1.2 });
        } else if copied {
            for arc in circle.windows(2).step_by(2) {
                strip(scene, arc.iter().map(|&p| image.at(p)), color);
            }
        } else {
            strip(scene, circle.iter().map(|&p| image.at(p)), color);
        }
    }
}

#[derive(Clone, Copy)]
pub(crate) struct Study {
    pub capture: Registration,
    pub arrow: [f64; 3],
    pub reads: usize,
    pub stations: bool,
    pub weights: Vector,
    pub cutoff: f64,
    carried: bool,
    mix: f64,
}

impl Study {
    pub fn new(beacon: Beacon, arrow: [f64; 3], reads: usize, mix: f64) -> Self {
        Self {
            capture: observe(beacon, arrow, reads, mix),
            arrow,
            reads,
            stations: false,
            weights: [0., 0., 1.],
            cutoff: 0.5,
            carried: matches!(beacon, Beacon::Carried(_)),
            mix,
        }
    }

    /// Only the evidence fixes the map. Unlocated captures still need
    /// their rival or blind-mark calculation; never promote one to a map.
    pub fn reuse(mut self, beacon: Beacon, arrow: Vector, reads: usize, mix: f64) -> Option<Self> {
        let map = self.capture.transfer.as_ref()?;
        if self.reads != reads || self.mix != mix || beacon != Beacon::Fixed(self.capture.mark) {
            return None;
        }
        if arrow != self.arrow {
            self.arrow = arrow;
            self.capture.estimate = Estimate::Located(map.sample(arrow));
            self.capture.actual = direct(&self.capture.frames, arrow);
        }
        Some(self)
    }

    // Mark and outgoing arrow are draggable; the other tips are predictions.
    pub fn handles(&self) -> [Point; 2] {
        [tip(RECEIVE, self.capture.mark), tip(SEND, self.arrow)]
    }

    fn images(&self) -> [Option<Vector>; 2] {
        match self.capture.estimate {
            Estimate::Rivals(pair) => pair.map(Some),
            Estimate::Located(v) => [Some(v), None],
            Estimate::Carried | Estimate::Unresolved => [None; 2],
        }
    }

    pub fn destinations(&self) -> [Option<Point>; 2] {
        self.images().map(|v| v.map(|x| tip(RECEIVE, x)))
    }

    pub fn probes(&self) -> [Option<Probe>; 3] {
        let [a, b] = self.images();
        [Some(self.arrow), a, b].map(|v| v.map(Probe::new))
    }

    /// Start at the captured tip, not the pointer: grabbing off-centre
    /// preserves that offset, including through the perspective lens.
    pub fn grab(&self, index: usize) -> Grab {
        Grab {
            index,
            point: self.handles()[index],
            ticks: if self.carried { self.reads - 1 } else { 0 },
        }
    }

    pub fn draw(&self, scene: &mut Scene) {
        scene.clear();
        scene.spacing = None;
        scene.summary.clear();
        scene.watch.library = 0.;
        // Cover all three captures without chasing a tip during a drag.
        scene.bounds = if self.stations {
            [-5.25, -2.4, -4., 7.5, 10., 10.]
        } else {
            [-5.25, -2.4, -3., 3.6, 4.6, 5.5]
        };
        let guide = [0.21, 0.26, 0.32];
        strip(scene, [[-4., 0., 0.], [4., 0., 0.]], guide);
        for i in -4..=4 {
            let x = f64::from(i);
            strip(scene, [[x, -0.07, 0.], [x, 0.07, 0.]], guide);
        }
        let circle: [_; 49] = from_fn(|i| (TAU * (i % 48) as f64 / 48.).sin_cos());
        let first = if matches!(self.capture.estimate, Estimate::Located(_)) {
            [0.46, 0.98, 0.68]
        } else {
            [1., 0.59, 0.38]
        };
        let colors = [[0.35, 0.84, 0.86], first, [0.75, 0.61, 1.]];
        let probes = self.probes();
        // K(Av) = A K(v), so the adapted alarm cuts exactly the same
        // labels. Classify tangencies and choose a starting angle only once.
        let shared = probes[0]
            .filter(|_| self.capture.transfer.is_some())
            .and_then(|p| p.boundary(self.weights, self.cutoff));
        for (i, probe) in probes.into_iter().enumerate() {
            if let Some(probe) = probe {
                let origin = if i == 0 { SEND } else { RECEIVE };
                probe.draw(scene, origin, colors[i], &circle);
                if let Some(edge) = &shared {
                    edge.draw(scene, probe, origin, &circle, false);
                }
                if i == 1
                    && self.capture.transfer.is_some()
                    && let Some(edge) = probe.boundary(self.weights, self.cutoff)
                {
                    edge.draw(scene, probe, origin, &circle, true);
                }
            }
        }
        for (station, origin) in [SEND, RECEIVE].into_iter().enumerate() {
            let color = [PALETTE[6], PALETTE[1]][station];
            let name = ["S", "R"][station];
            super::put(&mut scene.labels, [origin[0], -1.85, 0.], name);
            let origin = origin.map(f64::from);
            point(scene, origin, color, 0.55);
            if !self.stations {
                continue;
            }
            let ends =
                self.capture.frames[station].map(|v| std::array::from_fn(|i| origin[i] + v[i]));
            let [a, b, c] = ends;
            strip(scene, [a, b, c, a], color.map(|x| x * 0.55));
            for (i, end) in ends.into_iter().enumerate() {
                strip(scene, [origin, end], color);
                point(scene, end, color, 0.55 + 0.22 * i as f32);
                scene.labels.push(Label {
                    at: xyz(end),
                    text: format!("\u{2003}{name}{}", i + 1),
                    side: Side::Right,
                });
            }
        }
        let _ = writeln!(
            scene.summary,
            "T(x,y,z) = (y,z,x+y) · tick {}",
            self.reads - 1
        );
        let _ = writeln!(scene.summary, "Mark now: {:.4?}", self.capture.mark);
        let _ = writeln!(scene.summary, "Sent from S: {:.4?}", self.arrow);
        if let Estimate::Located(v) = self.capture.estimate {
            let error = (0..3)
                .map(|i| (v[i] - self.capture.actual[i]).abs())
                .fold(0., f64::max);
            let _ = writeln!(
                scene.summary,
                "Max error vs direct basis transfer: {error:.2e}"
            );
        }
    }
}

fn tip(origin: Point, vector: [f64; 3]) -> Point {
    std::array::from_fn(|i| origin[i] + vector[i] as f32)
}

#[derive(Clone, Copy)]
pub(crate) struct Grab {
    pub index: usize,
    point: Point,
    ticks: usize,
}

impl Grab {
    pub fn drag(&mut self, orbit: &Orbit, dx: f32, dy: f32, height: f32) -> [f64; 3] {
        self.point = orbit.drag_point(self.point, dx, dy, height);
        let origin = ORIGINS[self.index];
        let mut v = std::array::from_fn(|i| f64::from(self.point[i] - origin[i]));
        if self.index == 0 {
            // Edit the launch, not a later mark that would jump on replay.
            for _ in 0..self.ticks {
                let [x, y, z] = v;
                v = [z - x, x, y];
            }
        }
        v
    }
}

pub(crate) const ORIGINS: [Point; 2] = [RECEIVE, SEND];

#[cfg(test)]
mod tests {
    use super::*;
    use crate::camera::{Pose, project};

    #[test]
    fn the_rim_hugs_the_projected_ball_under_both_lenses() {
        for ortho in [true, false] {
            let camera = Orbit::fit([-5., -3., -3., 3., 3., 3.], 1.5, Pose::Iso, ortho);
            let matrix = camera.matrix(1.5);
            let probe = Probe::new([1., 0., 1.]);
            let [center, a, b] = probe.outline(SEND, &matrix, [900., 600.]).unwrap();
            let mut scene = Scene::default();
            let circle: [_; 49] = from_fn(|i| (TAU * i as f64 / 48.).sin_cos());
            probe.draw(&mut scene, SEND, PALETTE[6], &circle);
            let mut outer = 0_f64;
            for point in scene.lines.chunks_exact(super::super::STRIDE) {
                let [x, y] = project(&matrix, [point[0], point[1], point[2]]).unwrap();
                let dx = (1. + f64::from(x)) * 450. - center[0];
                let dy = (1. - f64::from(y)) * 300. - center[1];
                let coordinate = |[u, v]: [f64; 2]| (dx * u + dy * v) / (u * u + v * v);
                let radius = coordinate(a).hypot(coordinate(b));
                assert!(radius <= 1.00001);
                outer = outer.max(radius);
            }
            assert!(outer > 0.999);
        }
    }

    #[test]
    fn threshold_cut_follows_the_sample_not_the_channel_name() {
        let study = Study::new(Beacon::Fixed([2., 2., 3.]), PROBES[0], 3, 1.);
        let [Some(source), Some(target), _] = study.probes() else {
            panic!("expected a receiver");
        };
        let map = study.capture.transfer.unwrap();
        let z = study.weights;
        let ported = map.weights(z);
        for cutoff in [-1., -0.5, 0., 0.5, 1.] {
            let edge = source.boundary(z, cutoff).unwrap();
            let mapped = target.boundary(ported, cutoff).unwrap();
            for j in 0..48 {
                let angle = (TAU * f64::from(j) / 48.).sin_cos();
                let label = edge.at(angle);
                let v = apply(source.axes, label);
                assert!((dot(v, v) - 1.).abs() < 1e-12);
                assert_eq!(v[2], cutoff);
                let image = apply(target.axes, label);
                assert_eq!(image, apply(target.axes, mapped.at(angle)));
                assert!((dot(ported, image) - cutoff).abs() < 1e-12);
                for (x, y) in map.sample(v).into_iter().zip(image) {
                    assert!((x - y).abs() < 1e-12);
                }
            }
        }
        assert!(source.boundary(z, 1.01).is_none());
        assert!(target.boundary(z, 1.01).is_some());
        assert!(Probe::new(PROBES[3]).boundary(z, 0.).is_none());
    }

    #[test]
    fn the_drawn_tangent_appears_at_both_stations_or_neither() {
        let mut scene = Scene::default();
        for i in 0..=100 {
            let mix = f64::from(i) / 100.;
            let mut study = Study::new(Beacon::Fixed([2., 2., 3.]), PROBES[0], 3, mix);
            for cutoff in [1., 1_f64.next_up()] {
                study.cutoff = cutoff;
                study.draw(&mut scene);
                let mut white = scene
                    .points
                    .chunks_exact(super::super::STRIDE)
                    .filter(|p| p[3..] == [1.; 3]);
                if cutoff == 1. {
                    assert!(white.any(|p| p[..3] == tip(SEND, [0., 0., 1.])));
                    // A e₃ = (0,m,1). The copied rule is a different curve.
                    assert!(
                        white.any(|p| p[0].abs() < 1e-6
                            && (p[1] - mix as f32).abs() < 1e-6
                            && (p[2] - 1.).abs() < 1e-6),
                        "mix={mix}"
                    );
                } else {
                    assert!(white.next().is_none(), "mix={mix}");
                }
            }
        }
    }

    #[test]
    fn a_cut_across_the_line_is_a_single_point_even_away_from_tangency() {
        let mut scene = Scene::default();
        let mut study = Study::new(Beacon::Fixed([2., 2., 3.]), PROBES[2], 3, 1.);
        // The adapted cut is at z = 0.5 on S, and at z = 0.5(1+ρ) on R.
        // Copying the same rule at R cuts the line instead at z = 0.5.
        let white = [1.; 3];
        let pink = [1., 0.37, 0.65];
        let cuts = |scene: &Scene, color: Point| {
            scene
                .points
                .chunks_exact(super::super::STRIDE)
                .filter(|p| p[3..] == color)
                .map(|p| p[2])
                .collect::<Vec<_>>()
        };
        study.draw(&mut scene);
        assert_eq!(cuts(&scene, white), [0.5, (0.5 * (1. + GROWTH[1])) as f32]);
        assert_eq!(cuts(&scene, pink), [0.5]);
        study.cutoff = 1.5;
        study.draw(&mut scene);
        assert!(cuts(&scene, white).is_empty());
        assert_eq!(cuts(&scene, pink), [1.5]);
        study.weights = [0.; 3];
        study.cutoff = 0.;
        study.draw(&mut scene);
        assert!(cuts(&scene, white).is_empty() && cuts(&scene, pink).is_empty());
    }

    #[test]
    fn one_calibration_carries_the_cut_down_and_back_without_inverting_the_shape() {
        let mark = Beacon::Fixed([2., 2., 3.]);
        let z = [0., 0., 1.];
        let close = |a: Vector, b: Vector| {
            for (x, y) in a.into_iter().zip(b) {
                assert!((x - y).abs() < 1e-10, "{a:?} != {b:?}");
            }
        };
        let tick = |[x, y, z]: Vector| [y, z, x + y];
        for mix in [0., 0.5, 1.] {
            let mut study = Study::new(mark, PROBES[0], 3, mix);
            let map = study.capture.transfer.unwrap();
            let ported = map.weights(z);
            for index in [0, 1, 2, 3, 2, 1, 0] {
                let arrow = PROBES[index];
                study = study.reuse(mark, arrow, 3, mix).unwrap();
                assert_eq!(study.capture, observe(mark, arrow, 3, mix));
                let [Some(source), Some(target), _] = study.probes() else {
                    panic!("a rank drop must not lose the calibration");
                };
                let normal = source.axes.map(|p| p[2]);
                let radius = dot(normal, normal).sqrt();
                assert!(source.boundary(z, radius.next_up()).is_none());
                if index == 3 {
                    assert!(source.boundary(z, 0.).is_none());
                    assert_eq!(target.axes, [[0.; 3]; 3]);
                    continue;
                }
                for cutoff in [radius, 0.5 * radius] {
                    let edge = source.boundary(z, cutoff).unwrap();
                    for j in 0..48 {
                        let label = edge.at((TAU * f64::from(j) / 48.).sin_cos());
                        let x = apply(source.axes, label);
                        let y = apply(target.axes, label);
                        close(y, from_fn(|i| x[i] + mix * tick(x)[i]));
                        assert!((dot(ported, y) - cutoff).abs() < 1e-10);
                        close(tick(y), map.sample(tick(x)));
                        assert!((dot(ported, tick(y)) - tick(x)[2]).abs() < 1e-10);
                    }
                }
            }
        }

        // The two opposite labels collide on the sheet, even after a step.
        let [one, p, pp] = GROWTH;
        let label = [one, pp, p].map(|x| x / dot(GROWTH, GROWTH).sqrt());
        let alarms = [label, label.map(|x| -x)].map(|u| {
            let sheet = apply(basis(PROBES[1]), u);
            close(sheet, [0.; 3]);
            close(tick(sheet), [0.; 3]);
            apply(basis(PROBES[0]), u)[2] >= 0.5
        });
        assert_eq!(alarms, [true, false]);
    }

    #[test]
    fn changed_evidence_releases_the_arrow_map_not_a_changed_alarm() {
        let mark = Beacon::Fixed([2., 2., 3.]);
        let v = PROBES[0];
        let mut study = Study::new(mark, v, 3, 1.);
        study.weights = [1., 2., 0.];
        study.cutoff = -1.;
        let held = study.reuse(mark, v, 3, 1.).unwrap();
        assert_eq!(
            held.capture.transfer.unwrap().weights(held.weights),
            [2., 1., -1.]
        );
        for (beacon, reads, mix) in [
            (mark, 2, 1.),
            (mark, 3, 0.5),
            (Beacon::Fixed(v), 3, 1.),
            (Beacon::Fixed(GROWTH), 3, 1.),
            (Beacon::Carried([2., 2., 3.]), 3, 1.),
        ] {
            assert!(held.reuse(beacon, v, reads, mix).is_none());
            let next = Study::new(beacon, v, reads, mix);
            if next.capture.transfer.is_none() {
                assert!(next.reuse(beacon, PROBES[1], reads, mix).is_none());
            }
        }
    }

    #[test]
    fn equal_volume_does_not_identify_the_transfer() {
        let mark = Beacon::Fixed([2., 2., 3.]);
        for (v, volume) in [(PROBES[0], 1.), ([2., -3., 1.], 17.)] {
            let [Some(sent), Some(a), Some(b)] = Study::new(mark, v, 2, 1.).probes() else {
                panic!("missing rival");
            };
            assert_eq!(a.axes, sent.axes);
            assert_ne!(a.axes, b.axes);
            assert_eq!(a.volume(), b.volume());
            assert_eq!(a.volume(), Some(volume));
            let [_, Some(located), None] = Study::new(mark, v, 3, 1.).probes() else {
                panic!("expected a single solution");
            };
            assert_eq!(b.axes, located.axes);
            for (input, image) in sent.axes.into_iter().zip(located.axes) {
                assert_eq!(image, observe(mark, input, 3, 1.).actual);
            }
        }
    }

    #[test]
    fn a_collapsed_probe_is_not_a_blind_measurement() {
        let mark = Beacon::Fixed([2., 2., 3.]);
        for v in [PROBES[1], PROBES[2]] {
            let [Some(sent), Some(image), None] = Study::new(mark, v, 3, 1.).probes() else {
                panic!("the mark still resolves all directions");
            };
            for probe in [sent, image] {
                assert_eq!(probe.volume(), None);
                let [a, b, _] = probe.axes;
                let normal = cross(a, b);
                assert_eq!(dot(normal, normal) < 1e-24, v == PROBES[2]);
            }
        }
        // Browser range serialization must not turn a sheet into a
        // thin solid, nor hide a deliberate departure from the plane.
        let mut sheet = PROBES[1].map(|x| format!("{x:.14}").parse().unwrap());
        for expected_flat in [true, false] {
            let study = Study::new(mark, sheet, 3, 1.);
            for probe in study.probes().into_iter().flatten() {
                assert_eq!(probe.volume().is_none(), expected_flat);
            }
            sheet[1] += 1e-8;
        }
        let zero = Study::new(mark, PROBES[3], 2, 1.);
        assert_eq!(zero.destinations(), [Some(RECEIVE); 2]);
        for blind in [Beacon::Fixed(GROWTH), Beacon::Carried([2., 2., 3.])] {
            let study = Study::new(blind, PROBES[0], 3, 1.);
            assert_eq!(study.destinations(), [None; 2]);
        }
    }

    #[test]
    fn orbit_separates_the_rivals_without_another_read() {
        let study = Study::new(Beacon::Fixed([2., 2., 3.]), [1., 0., 0.], 2, 1.);
        let mut scene = Scene::default();
        study.draw(&mut scene);
        let mut camera = Orbit::fit(scene.extent(), 1., Pose::Front, true);
        let projected = |camera: Orbit| {
            study
                .destinations()
                .map(|p| project(&camera.matrix(1.), p.unwrap()).unwrap())
        };
        let [a, b] = projected(camera);
        assert_eq!(a, b);
        camera.rotate(100., 0.);
        let [a, b] = projected(camera);
        assert!((a[0] - b[0]).abs() > 0.1);
    }

    #[test]
    fn editing_a_late_mark_or_translated_arrow_replays_the_grabbed_tip() {
        let arrow = [1., 0., 0.];
        let mark = Beacon::Carried([2., 2., 3.]);
        for reads in 1..=3 {
            let study = Study::new(mark, arrow, reads, 1.);
            let mut scene = Scene::default();
            study.draw(&mut scene);
            for orthographic in [true, false] {
                let camera = Orbit::fit(scene.extent(), 1., Pose::Iso, orthographic);
                for (i, tip) in study.handles().into_iter().enumerate() {
                    let v = study.grab(i).drag(&camera, 24., -12., 480.);
                    let replay = if i == 0 {
                        Study::new(Beacon::Carried(v), arrow, reads, 1.)
                    } else {
                        Study::new(mark, v, reads, 1.)
                    };
                    assert_eq!(replay.handles()[1 - i], study.handles()[1 - i]);
                    let [x, y] = project(&camera.matrix(1.), tip).unwrap();
                    let [u, v] = project(&camera.matrix(1.), replay.handles()[i]).unwrap();
                    assert!((u - x - 0.1).abs() < 1e-5 && (v - y - 0.05).abs() < 1e-5);
                }
            }
        }
    }
}
