//! A pair of triples sweeps an ellipse. Its oriented area, in units of π/2
//! after joint normalization, is the three-ball reading Q.
use super::marks::{Vector, point, strip, xyz};
use super::mixer::{self, dot};
use super::{CubicStep, GUIDE, Orientation, PALETTE, Scene, put};
use std::array::from_fn;
use std::f64::consts::TAU;
use std::fmt::Write;

#[derive(Clone, Copy, PartialEq)]
pub(crate) struct Clock([u8; 24]);

impl Clock {
    pub const PLASTIC: Self = Self([b'T'; 24]);
    pub const RETURN: Self = Self(*b"TTGTGGTTGTGGTTGTGGTTGTGG");

    pub fn parse(name: &str) -> Option<Self> {
        match name {
            "plastic" => Some(Self::PLASTIC),
            "circuit" => Some(Self::RETURN),
            _ => {
                let steps: [u8; 24] = name.as_bytes().try_into().ok()?;
                steps
                    .iter()
                    .all(|&s| s == b'T' || s == b'G')
                    .then_some(Self(steps))
            }
        }
    }

    pub fn steps(&self) -> &str {
        std::str::from_utf8(&self.0).unwrap()
    }

    // T = R G with R(x,y,z) = (x,-z,y). Read the alternate
    // output along z without advancing the launch again.
    pub fn swapped_z(self, index: usize, q: Vector) -> f64 {
        if self.0[index] == b'T' { -q[1] } else { q[1] }
    }

    pub fn swapped(mut self, index: usize) -> Self {
        let step = &mut self.0[index];
        *step = if *step == b'T' { b'G' } else { b'T' };
        self
    }
}

#[derive(Clone, Copy, PartialEq)]
pub(crate) struct Launch {
    /// Common angle in degrees, in the same units as the offsets.
    pub phase: f64,
    pub tick: usize,
    pub clock: Clock,
    /// Signed scalar, x fraction, y fraction of the rest, y and z phase offsets (degrees).
    pub shape: [f64; 5],
}

impl Default for Launch {
    fn default() -> Self {
        let rho = plastic();
        let p = rho.powi(-2);
        let angle = (3. * rho * rho - 4.).sqrt().atan2(-rho).to_degrees();
        Self {
            tick: 0,
            phase: 0.,
            clock: Clock::PLASTIC,
            shape: [0., 1. - p, p, angle, 2. * angle - 360.],
        }
    }
}

#[derive(Clone, Copy)]
struct Pair {
    t: f64,
    u: Vector,
    v: Vector,
}

fn scale(v: Vector, k: f64) -> Vector {
    v.map(|x| x * k)
}

fn add(u: Vector, v: Vector) -> Vector {
    from_fn(|i| u[i] + v[i])
}

fn unit(v: Vector) -> Vector {
    let length = v[0].hypot(v[1]).hypot(v[2]);
    if length == 0. {
        v
    } else {
        v.map(|x| x / length)
    }
}

impl Pair {
    // Each complex channel uses one phase and one share of the power
    // left by t. Two successive splits cover the entire closed simplex.
    fn lengths([t, x, y, ..]: [f64; 5]) -> Vector {
        [x, (1. - x) * y, (1. - x) * (1. - y)].map(|s| ((1. - t * t) * s).sqrt())
    }

    fn seed(shape: [f64; 5], phase: f64) -> Self {
        let [t, _, _, b, c] = shape;
        let lengths = Self::lengths(shape);
        let angles = [0., b, c].map(|offset| sin_cos(phase, offset));
        Self {
            t,
            u: from_fn(|i| lengths[i] * angles[i].1),
            v: from_fn(|i| lengths[i] * angles[i].0),
        }
    }

    fn power(self) -> f64 {
        self.t * self.t + dot(self.u, self.u) + dot(self.v, self.v)
    }

    #[cfg(test)]
    fn area(self) -> Vector {
        let [a, b, c] = self.u;
        let [x, y, z] = self.v;
        scale([b * z - c * y, c * x - a * z, a * y - b * x], 2.)
    }
}

fn plastic() -> f64 {
    CubicStep::new(1., Orientation::Forward)
        .unwrap()
        .scale()
        .factor()
        .unwrap()
}

// Reduce the larger angle first. This keeps both exact cancellations
// (60° + 120°) and tiny departures that rounding the sum to 180° loses.
// Even a tiny nonzero v defines a full reflection.
fn sin_cos(a: f64, b: f64) -> (f64, f64) {
    let (a, b) = if a.abs() >= b.abs() { (a, b) } else { (b, a) };
    let quarter = ((a + b) / 90.).round();
    let (s, c) = ((a - 90. * quarter) + b).to_radians().sin_cos();
    match (quarter as i32).rem_euclid(4) {
        0 => (s, c),
        1 => (c, -s),
        2 => (-s, -c),
        _ => (-c, s),
    }
}

pub(crate) fn orthogonal_phase(shape: [f64; 5]) -> f64 {
    let Pair { u, v, .. } = Pair::seed(shape, 0.);
    // Put the longer column in v: even a rank-one input then has a
    // well-defined reflection axis instead of normalizing roundoff.
    (2. * dot(u, v)).atan2(dot(v, v) - dot(u, u)).to_degrees() / 2.
}

#[derive(Clone, Copy)]
pub(crate) struct Reading {
    pub power: f64,
    pub radius: f64,
    pub q: Vector,
    pub scalar: f64,
    pub ellipse: Ellipse,
}

#[derive(Clone, Copy)]
pub(crate) struct Ellipse {
    center: Vector,
    u: Vector,
    v: Vector,
}

struct Frame {
    pairs: [Pair; 2],
    area: Vector,
}

impl Frame {
    fn readings(&self) -> [Reading; 2] {
        self.pairs.map(|pair| {
            let power = pair.power();
            let gain = power.sqrt().recip();
            let q = scale(self.area, power.recip());
            let scalar = pair.t * gain;
            Reading {
                power,
                radius: dot(q, q).sqrt(),
                q,
                scalar,
                ellipse: Ellipse {
                    center: [0., scalar, 0.],
                    u: scale(pair.u, gain),
                    v: scale(pair.v, gain),
                },
            }
        })
    }
}

impl Launch {
    // Reference t and complex channels (1, 1, ±1+i, 0)/2.
    pub const DETECTOR: Self = Self {
        phase: 0.,
        tick: 0,
        clock: Clock::PLASTIC,
        shape: [0.5, 1. / 3., 1., 45., 0.],
    };

    // Phase differences survive the common rotation. Read them before
    // the clock makes the columns nearly parallel, then transport the
    // area by the inverse transpose (both steps have determinant one).
    fn frames(self) -> impl Iterator<Item = Frame> {
        let [_, _, _, b, c] = self.shape;
        let [u, v, w] = Pair::lengths(self.shape);
        let area = scale(
            [
                v * w * sin_cos(c, -b).0,
                -u * w * sin_cos(c, 0.).0,
                u * v * sin_cos(b, 0.).0,
            ],
            2.,
        );
        let seed = Pair::seed(self.shape, self.phase);
        // Reflect once at launch. A zero v leaves the launch unchanged.
        let axis = unit(seed.v);
        let reflected = add(seed.u, scale(axis, -2. * dot(seed.u, axis)));
        mixer::prefixes(self.clock.0.into_iter()).map(move |map| {
            let area = map.area(area);
            let v = map.apply(seed.v);
            let pairs = [seed.u, reflected].map(|u| Pair {
                t: seed.t,
                u: map.apply(u),
                v,
            });
            Frame { pairs, area }
        })
    }

    fn current(self) -> Frame {
        self.frames().nth(self.tick).unwrap()
    }

    pub(crate) fn trace(self) -> [[[f64; 2]; 2]; 25] {
        let mut frames = self.frames();
        from_fn(|_| {
            let frame = frames.next().unwrap();
            let radius = dot(frame.area, frame.area).sqrt();
            frame.pairs.map(|pair| {
                let power = pair.power();
                [radius / power, frame.area[2] / power]
            })
        })
    }

    pub(crate) fn draw(self, scene: &mut Scene) -> [Reading; 2] {
        scene.clear();
        scene.spacing = None;
        scene.summary.clear();
        scene.watch.library = 0.;
        // The centre rides the y axis. |t| + sqrt(1-t²) ≤ sqrt(2).
        scene.bounds = [-1.1, -1.42, -1.1, 1.1, 1.42, 1.1];
        let frame = self.current();
        let area = frame.area;
        for j in 0..3 {
            let mut e = [0.; 3];
            e[j] = 1.;
            strip(scene, [scale(e, -1.), e], [0.18, 0.21, 0.26]);
            put(&mut scene.labels, xyz(scale(e, 1.06)), ["x", "y", "z"][j]);
        }
        if area != [0.; 3] {
            let axis = unit(area);
            let spoke = unit(frame.pairs[0].v);
            strip(scene, [[0.; 3], axis], PALETTE[9]);
            for n in 1..=10 {
                let at = scale(axis, n as f64 / 10.);
                let d = scale(spoke, if n % 5 == 0 { 0.03 } else { 0.015 });
                strip(scene, [add(at, d), add(at, scale(d, -1.))], GUIDE);
            }
            put(&mut scene.labels, xyz(scale(axis, 1.09)), "Q");
        }
        let _ = writeln!(
            scene.summary,
            "2u × v = ({:.4}, {:.4}, {:.4})",
            area[0], area[1], area[2]
        );
        let _ = writeln!(
            scene.summary,
            "Q = (2u × v) / power · power = t² + |u|² + |v|²"
        );
        let _ = writeln!(
            scene.summary,
            "T: (b, c, a+b) · G: (b, a+b, −c) on both triples"
        );
        let readings = frame.readings();
        for (i, reading) in readings.iter().enumerate() {
            let color = [PALETTE[6], PALETTE[1]][i];
            // At a tie the smaller disc sits inside the larger one.
            point(scene, reading.q, color, [0.85, 1.55][i]);
            let Ellipse { center, u, v } = reading.ellipse;
            if reading.scalar != 0. {
                point(scene, center, color, [0.6, 1.][i]);
            }
            strip(
                scene,
                (0..=128).map(|j| {
                    let (s, c) = (TAU * j as f64 / 128.).sin_cos();
                    add(center, add(scale(u, c), scale(v, s)))
                }),
                color,
            );
            let (a, b) = (add(center, u), add(center, v));
            strip(scene, [a, center, b], color);
            point(scene, a, color, 0.7);
            point(scene, b, color, [0.58, 0.88][i]);
            let shares = add(u.map(|x| x * x), v.map(|x| x * x));
            let _ = writeln!(
                scene.summary,
                "{} xyz power shares: {:.4}  {:.4}  {:.4}",
                ["Pair", "Twin"][i],
                shares[0],
                shares[1],
                shares[2]
            );
        }
        readings
    }
}

type Pixel = [f64; 2];

#[derive(Clone, Copy)]
pub(crate) struct Projected {
    pub transform: [f64; 6],
    pub tip: Pixel,
    origin: Pixel,
    u: Pixel,
    v: Pixel,
}

fn det([x, y]: Pixel, [a, b]: Pixel) -> f64 {
    x * b - y * a
}

impl Ellipse {
    /// In pixels the rim is O + B n / (1 + k·n), with n on the unit circle.
    /// Completing the square gives an affine map of the circle for the
    /// filled face. Its centre need not be the projected spoke origin.
    pub fn project(self, matrix: &[f32; 16], [w, h]: [f32; 2]) -> Option<Projected> {
        let row = |i: usize| [0, 4, 8].map(|j| f64::from(matrix[i + j]));
        let at = |i| dot(row(i), self.center) + f64::from(matrix[12 + i]);
        let depth = at(3);
        if depth <= 0. {
            return None;
        }
        let [a, b] = [self.u, self.v].map(|p| dot(row(3), p) / depth);
        let d = 1. - a * a - b * b;
        if d <= 0. {
            return None; // The eye cuts the rim; leave the clipped WebGL outline.
        }
        let span = [f64::from(w) / 2., -f64::from(h) / 2.];
        let offset: Pixel = from_fn(|i| span[i] * at(i) / depth);
        let origin: Pixel = from_fn(|i| span[i].abs() + offset[i]);
        let column = |p, k: f64| from_fn(|i| span[i] * dot(row(i), p) / depth - k * offset[i]);
        let (u, v): (Pixel, Pixel) = (column(self.u, a), column(self.v, b));
        let tip = from_fn(|i| origin[i] + u[i] / (1. + a));
        let shift: Pixel = from_fn(|i| (a * u[i] + b * v[i]) / d);
        let r = d.sqrt();
        let axis = |p: Pixel, k: f64| -> Pixel { from_fn(|i| p[i] / r + shift[i] * k / (1. + r)) };
        let [xx, xy] = axis(u, a);
        let [yx, yy] = axis(v, b);
        Some(Projected {
            transform: [xx, xy, yx, yy, origin[0] - shift[0], origin[1] - shift[1]],
            tip,
            origin,
            u,
            v,
        })
    }
}

impl Projected {
    /// Require a few pixels of transverse travel to resolve the two
    /// directions. An edge-on orbit or a collapsed pair gives no handle.
    pub fn editable(self) -> bool {
        let span = self.u[0].hypot(self.u[1]).hypot(self.v[0].hypot(self.v[1]));
        det(self.u, self.v).abs() > 4. * span
    }

    pub fn grab(self, phase: f64, [x, y]: [i32; 2]) -> Option<Grab> {
        let [dx, dy] = [self.tip[0] - f64::from(x), self.tip[1] - f64::from(y)];
        (self.editable() && dx.hypot(dy) <= 21.).then_some(Grab {
            phase,
            delta: [self.tip[0] - self.origin[0], self.tip[1] - self.origin[1]],
            u: self.u,
            v: self.v,
        })
    }
}

#[derive(Clone, Copy)]
pub(crate) struct Grab {
    phase: f64,
    delta: Pixel,
    u: Pixel,
    v: Pixel,
}

impl Grab {
    pub fn drag(&mut self, dx: f32, dy: f32) -> Option<f64> {
        self.delta[0] += f64::from(dx);
        self.delta[1] += f64::from(dy);
        if self.delta[0].hypot(self.delta[1]) < 3. {
            return None;
        }
        // A common phase change δ replaces u by u cos δ − v sin δ.
        // The positive perspective denominator cancels in atan2.
        let sign = det(self.u, self.v).signum();
        let turn = (sign * det(self.delta, self.u)).atan2(sign * det(self.delta, self.v));
        Some((self.phase + turn.to_degrees() + 180.).rem_euclid(360.) - 180.)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn close(a: Vector, b: Vector) {
        for i in 0..3 {
            assert!((a[i] - b[i]).abs() < 1e-10, "{a:?} ≠ {b:?}");
        }
    }

    #[test]
    fn equivalent_zero_axes_leave_both_spokes_alone() {
        let r = std::f64::consts::FRAC_1_SQRT_2;
        for (tick, u) in [(0, [0., -r, r]), (2, [r, -r, 0.])] {
            let launch = Launch {
                tick,
                phase: 60.,
                shape: [0., 0., 0.5, 120., -60.],
                clock: Clock::PLASTIC,
            };
            let aligned = Launch {
                phase: 0.,
                shape: [0., 0., 0.5, 180., 0.],
                ..launch
            };
            let pairs = launch.current().pairs;
            for pair in pairs.into_iter().chain(aligned.current().pairs) {
                close(pair.u, u);
                assert_eq!(pair.v, [0.; 3]);
                assert!((pair.power() - 1.).abs() < 1e-14);
            }

            // One representable increment turns v parallel to u, not zero.
            let adjacent = Launch {
                phase: launch.phase.next_up(),
                ..launch
            };
            let [pair, twin] = adjacent.current().pairs;
            close(pair.u, u);
            close(twin.u, scale(u, -1.));
            assert_ne!(pair.v, [0.; 3]);
            assert_eq!(pair.v, twin.v);
        }
    }

    #[test]
    fn two_launches_agree_on_area_not_on_power() {
        let mut scene = Scene::default();
        let mut launch = Launch::default();
        let initial = launch.draw(&mut scene);
        assert!((initial[0].radius - initial[1].radius).abs() < 1e-12);
        let rho = plastic();
        let p = rho.powi(-2);
        let q = 1. - p;
        let right = orthogonal_phase(launch.shape);
        for phase in [0., 1_f64.to_degrees(), right] {
            launch.phase = phase;
            let mut direct = launch.current().pairs;
            for tick in 0..=24 {
                launch.tick = tick;
                let frame = launch.current();
                let [a, b] = frame.pairs;
                close(a.area(), b.area());
                close(a.area(), frame.area);
                close(a.u, direct[0].u);
                close(b.u, direct[1].u);
                close(a.v, direct[0].v);
                close(
                    from_fn(|j| (a.u[j].powi(2) + a.v[j].powi(2)) / a.power()),
                    [q, p * p, p * q],
                );
                let [first, twin] = launch.draw(&mut scene);
                assert!((first.radius - 0.88204225).abs() < 1e-7);
                if phase == 0. && tick == 1 {
                    assert!((twin.radius - 0.61480449).abs() < 1e-7);
                    assert!(twin.power > first.power);
                }
                if phase == right {
                    close(a.u, b.u);
                }
                let t = |[x, y, z]: Vector| [y, z, x + y];
                direct = direct.map(|pair| Pair {
                    t: pair.t,
                    u: t(pair.u),
                    v: t(pair.v),
                });
            }
            launch.tick = 0;
        }
        let reset = Launch::default().draw(&mut scene);
        assert_eq!(reset[1].q, initial[1].q);
    }

    #[test]
    fn forward_switch_changes_direction_before_radius_and_restores_both_pairs() {
        let mut scene = Scene::default();
        let right = orthogonal_phase(Launch::default().shape);
        for phase in [0., -1.2_f64.to_degrees(), right] {
            let launch = Launch {
                phase,
                ..Launch::default()
            };
            for tick in 0..=24 {
                let straight = Launch { tick, ..launch };
                let circuit = Launch {
                    clock: Clock::RETURN,
                    ..straight
                };
                let first = straight.draw(&mut scene);
                let other = circuit.draw(&mut scene);
                let frame = circuit.current();
                for pair in frame.pairs {
                    close(pair.area(), frame.area);
                }
                if tick <= 3 {
                    for i in 0..2 {
                        assert!((first[i].radius - other[i].radius).abs() < 1e-12);
                    }
                }
                if tick == 3 {
                    assert_eq!(&circuit.clock.steps()[..tick], "TTG");
                    assert!(first[0].q[2] > 0. && other[0].q[2] < 0.);
                }
                if tick == 4 {
                    assert!((other[0].radius - 0.55312468).abs() < 1e-7);
                }
                if tick <= 2 || tick == 24 {
                    let expected = if tick == 24 { launch } else { straight };
                    for (a, b) in frame.pairs.into_iter().zip(expected.current().pairs) {
                        close(a.u, b.u);
                        close(a.v, b.v);
                    }
                }
            }
        }
    }

    #[test]
    fn scalar_sign_moves_the_ellipse_not_the_shadow() {
        let mut scene = Scene::default();
        let mut launch = Launch {
            shape: [0.6, 0.5, 1., 90., 0.],
            ..Launch::default()
        };
        let up = launch.draw(&mut scene);
        assert!((up[0].q[2] - 0.64).abs() < 1e-12);
        assert_eq!(up[0].scalar, 0.6);
        launch.shape[0] = -0.6;
        let down = launch.draw(&mut scene);
        assert_eq!(up[0].radius, down[0].radius);
        assert_eq!(down[0].scalar, -up[0].scalar);
        let end = Launch {
            tick: 24,
            clock: Clock::RETURN,
            ..launch
        };
        for (a, b) in end.current().pairs.into_iter().zip(launch.current().pairs) {
            close(a.u, b.u);
            close(a.v, b.v);
            assert_eq!(a.t, b.t);
        }
        for t in [-1., 0., 1.] {
            launch.shape = [t, 0.5, 1., 180., 0.];
            launch.phase = 0.37_f64.to_degrees();
            launch.tick = 7;
            let [a, b] = launch.draw(&mut scene);
            assert_eq!((a.radius, b.radius), (0., 0.));
            assert!(
                scene
                    .lines
                    .iter()
                    .chain(&scene.points)
                    .all(|v| v.is_finite())
            );
        }
    }

    #[test]
    fn drag_recovers_launch_phase_after_the_clock_and_projection() {
        use crate::camera::{Orbit, Pose, project};
        let size = [800., 600.];
        let bounds = [-1., -1.5, -1., 1., 1.5, 1.];
        for ortho in [false, true] {
            let matrix = Orbit::fit(bounds, 4. / 3., Pose::Front, ortho).matrix(4. / 3.);
            for (circuit, tick, lift) in [(false, 1, -0.4), (true, 3, 0.2), (true, 24, 0.)] {
                let mut launch = Launch {
                    tick,
                    clock: if circuit {
                        Clock::RETURN
                    } else {
                        Clock::PLASTIC
                    },
                    phase: 133.,
                    ..Launch::default()
                };
                launch.shape[0] = lift;
                let face = launch.current().readings()[0]
                    .ellipse
                    .project(&matrix, size)
                    .unwrap();
                let [a, b, c, d, x, y] = face.transform;
                let start = face.tip.map(|x| x.round() as i32 + 4);
                for phase in [-170., -80., 0., 93.] {
                    let mut grab = face.grab(launch.phase, start).unwrap();
                    let goal = Launch { phase, ..launch }.current().readings()[0].ellipse;
                    let [s, t] = project(&matrix, xyz(add(goal.center, goal.u))).unwrap();
                    let px = 400. * (1. + f64::from(s));
                    let py = 300. * (1. - f64::from(t));
                    let offset = [px - x, py - y];
                    let r = det(offset, [c, d]).hypot(det([a, b], offset));
                    assert!((r / (a * d - b * c).abs() - 1.).abs() < 1e-5);
                    let got = grab
                        .drag((px - face.tip[0]) as f32, (py - face.tip[1]) as f32)
                        .unwrap();
                    assert!((got - phase).abs() < 1e-3, "{phase} vs {got}");
                }
            }
            for shape in [
                [1., 0., 0., 0., 0.],
                [0., 0.5, 0., 90., 90.],
                [0.5, 0.5, 1., 0., 0.],
            ] {
                let launch = Launch {
                    shape,
                    ..Launch::default()
                };
                let e = launch.current().readings()[0].ellipse;
                assert!(!e.project(&matrix, size).unwrap().editable());
            }
        }
    }

    #[test]
    fn traces_keep_the_tie_and_distinguish_direction_from_radius() {
        let launch = Launch::default();
        let right = Launch {
            phase: orthogonal_phase(launch.shape),
            ..launch
        };
        let switched = Launch {
            clock: Clock::RETURN,
            ..launch
        };
        let a = launch.trace();
        let b = switched.trace();
        for [p, q] in right.trace() {
            assert!((p[0] - q[0]).abs() < 1e-10);
        }
        assert_eq!(a[..3], b[..3]);
        assert!((a[3][0][0] - b[3][0][0]).abs() < 1e-12);
        assert!(a[3][0][1] > 0. && b[3][0][1] < 0.);
        assert!((b[4][0][0] - 0.55312468).abs() < 1e-7);
        assert_eq!(b[24], b[0]);
    }

    #[test]
    fn detector_ports_agree_until_the_mixer_changes_the_total_power() {
        // Power in the two outputs (z_i ∓ i z_j)/√2, directly from the waves.
        let ports = |Pair { u, v, .. }: Pair, i: usize, j: usize| {
            [1., -1.].map(|s| ((u[i] + s * v[j]).powi(2) + (v[i] - s * u[j]).powi(2)) / 2.)
        };
        let [a, b] = Launch::DETECTOR.current().pairs;
        for i in 0..3 {
            let j = (i + 1) % 3;
            assert_eq!(ports(a, i, j), ports(b, i, j));
        }
        for (clock, direction) in [
            (Clock::PLASTIC, [0., 1., 0.]),
            (Clock::PLASTIC.swapped(0), [0., 0., -1.]),
        ] {
            let frame = Launch {
                clock,
                tick: 1,
                ..Launch::DETECTOR
            }
            .current();
            for ((pair, launch), expected) in frame.pairs.into_iter().zip([a, b]).zip([2., 1.]) {
                let differences = from_fn(|k| {
                    let [p, q] = ports(pair, (k + 1) % 3, (k + 2) % 3);
                    let total = p + q + pair.u[k].powi(2) + pair.v[k].powi(2) + pair.t.powi(2);
                    assert!((total - expected).abs() < 1e-14);
                    p - q
                });
                close(differences, frame.area);
                let q = scale(direction, 0.5 / expected);
                close(scale(frame.area, 1. / pair.power()), q);
                let replay =
                    mixer::measure(launch.t, launch.u, launch.v, &clock.steps()[..1]).unwrap();
                close(replay.q, q);
                assert!((replay.power - expected).abs() < 1e-14);
            }
        }

        // In the six-slot product register, swapping two multiplications
        // has no effect. Here even the detector radii depend on order.
        let read = |word| mixer::measure(a.t, a.u, a.v, word).unwrap().q;
        close(read("TG"), [0.25, 0., 0.]);
        close(read("GT"), [0., -2. / 19., 0.]);
    }

    #[test]
    fn replay_accepts_a_general_launch_and_rejects_an_undefined_contrast() {
        let launch = Launch {
            shape: [-0.35, 0.2, 0.8, -70., 20.],
            phase: 55.,
            clock: Clock::parse("GTTGGTGTGTGTTGTTGTTTGGTG").unwrap(),
            ..Launch::default()
        };
        let Pair { t, u, v } = launch.current().pairs[0];
        for (i, frame) in launch.frames().enumerate() {
            let result = mixer::measure(t, u, v, &launch.clock.steps()[..i]).unwrap();
            let pair = frame.pairs[0];
            assert_eq!(result.power, pair.power());
            close(result.q, scale(pair.area(), 1. / pair.power()));
        }
        assert!(mixer::measure(t, u, v, "TX").is_none());
        assert!(mixer::measure(t, u, v, "GTTGGTGTGTGTTGTTGTTTGGTGG").is_none());
        assert!(mixer::measure(0., [0.; 3], [0.; 3], "").is_none());
        assert!(mixer::measure(f64::NAN, u, v, "G").is_none());
    }

    #[test]
    fn changing_only_the_last_step_turns_each_frame_without_rescaling_it() {
        let clock = Clock::parse("GTTGGTGTGTGTTGTTGTTTGGTG").unwrap();
        assert!(Clock::parse("TTG").is_none());
        assert!(Clock::parse("GTTGGTGTGTGTTGTTGTTTGGTX").is_none());
        let turn = |[x, y, z]: Vector| [x, -z, y];
        let mut launch = Launch {
            clock,
            phase: 19.,
            ..Launch::default()
        };
        for lift in [0., 0.4, 1.] {
            launch.shape[0] = lift;
            let trace = launch.trace();
            launch.shape[0] = -lift;
            assert_eq!(launch.trace(), trace);
            for tick in 1..=24 {
                let original = Launch { tick, ..launch };
                let changed = Launch {
                    clock: clock.swapped(tick - 1),
                    ..original
                };
                assert_eq!(changed.trace()[..tick], trace[..tick]);
                let readings = original.current().readings();
                for (now, alt) in readings.into_iter().zip(changed.current().readings()) {
                    let predicted = clock.swapped_z(tick - 1, now.q);
                    assert!((predicted - alt.q[2]).abs() < 1e-12);
                    assert!((now.radius - alt.radius).abs() < 1e-12);
                }
                let (plastic, golden) = if clock.0[tick - 1] == b'T' {
                    (original.current(), changed.current())
                } else {
                    (changed.current(), original.current())
                };
                close(plastic.area, turn(golden.area));
                for (t, g) in plastic.pairs.into_iter().zip(golden.pairs) {
                    close(t.u, turn(g.u));
                    close(t.v, turn(g.v));
                    assert!((t.power() / g.power() - 1.).abs() < 1e-14);
                }
            }
        }

        let plain = Launch::default();
        let swapped = Launch {
            clock: plain.clock.swapped(2),
            ..plain
        };
        assert!((plain.trace()[4][0][0] - swapped.trace()[4][0][0]).abs() > 0.3);
    }
}
