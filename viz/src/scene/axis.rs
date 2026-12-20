//! Separate a rigid turn from the bend of a family of parallel rings.
//!
//! Hold the clock, shares and centroid path fixed, but leave orientation
//! free. With uniform independent shares, relative to that centroid the
//! aligned points are p = (r sin φ, h, r cos φ). Here φ is uniform and
//! fixed in time; r and h depend only on the other shares and time. So
//! mean(p × p′) = 0: the cross product runs round the ring with φ.
//! Any rigid spin adds exactly mean |ω × p|² to mean squared speed; the
//! mixed term vanishes by that cross product, and translation separates
//! because mean p = 0. No spin is therefore optimal among these turns.
//! This is not a shortest path claim, or a fit to a finite or warped deal.
//!
//! With both frames fixed, the ring normal must travel at least π/2.
//! The added cost is J times its squared speed, plus nonnegative spin
//! about it, where J = mean(r²/2 + h²) about a transverse axis. Even a
//! tall cylinder with cheaper axial spin cannot use that spin to tip.
//! Cauchy–Schwarz bounds the integral below by (π/2)² / ∫(1/J) dt.
//! Rotate about X at speed proportional to 1/J to attain this bound.
//! Constant angular speed ties only for constant J. The bend clock stays fixed.
//!
//! For circle → disk, bowl or sphere the squared radii blend as cos²
//! and sin² and centered heights scale with sine. Thus J obeys the
//! library's `QuarterTurn` law. Filling the ball changes that moment.

use super::{Bends, Lab, Source, lab::routed};
#[cfg(any(target_arch = "wasm32", test))]
use core::f64::consts::{FRAC_1_PI, FRAC_1_SQRT_2, FRAC_2_SQRT_PI, FRAC_PI_2};
use morph::experimental::bend::Chart;
#[cfg(any(target_arch = "wasm32", test))]
use morph::experimental::bend::QuarterTurn;

/// A quarter turn in canonical order, independent of progress and direction.
#[derive(Clone, Copy, PartialEq)]
pub(crate) struct Route(Chart, Chart);

/// Rolled end, cap and progress from the rolled end, in either direction.
pub(crate) fn alignment(lab: &Lab) -> Result<(Route, f64), &'static str> {
    use Chart::*;
    if lab.source == Source::PlasticDisk {
        return Err("For Tilt, change Source from fixed disk to a moving source.");
    }
    let (to, direct) = match lab.bends {
        Bends::Together(to) => (to, true),
        Bends::Route(to) => (to, false),
        Bends::Straight(_) | Bends::Via(_) => {
            return Err("Straight keeps one frame. Choose One sweep to compare turns.");
        }
        _ => return Err("For Tilt, choose circle and disk, then One sweep."),
    };
    let turn = match (routed(lab.chart), routed(to)) {
        (a @ (Circle | Cylinder), b @ (Disk | Bowl | Sphere | Ball)) => (Route(a, b), lab.share),
        (b @ (Disk | Bowl | Sphere | Ball), a @ (Circle | Cylinder)) => {
            (Route(a, b), 1. - lab.share)
        }
        _ => {
            return Err(
                "Tilt needs a sweep between circle or cylinder and disk, bowl, sphere or ball, either way.",
            );
        }
    };
    if !direct {
        return Err("Choose One sweep to compare Tilt on these dots.");
    }
    Ok(turn)
}

/// Squared scale averaged over uniform shell volume, inner radius h = 1−t.
#[cfg(any(target_arch = "wasm32", test))]
pub(super) fn shell_moment(t: f64) -> f64 {
    let h = 1. - t;
    0.6 * (1. + h.powi(3) * (1. + h) / (1. + h + h * h))
}

#[cfg(any(target_arch = "wasm32", test))]
fn cap_moment(to: Chart) -> f64 {
    use Chart::*;
    // belt::Frame adds (cos θ / π)² to the sin θ-scaled cap's r²,
    // scaling its centered height by sin θ. The bowl has mean r² = 4/3π
    // and mean h² = 1/6π. The sphere has both transverse variances 1/3π.
    match to {
        Disk => FRAC_1_PI,
        Bowl => 5. * FRAC_1_PI / 6.,
        Sphere | Ball => 2. * FRAC_1_PI / 3.,
        _ => unreachable!(),
    }
}

impl Route {
    pub(crate) fn closed(self) -> bool {
        self.0 == Chart::Circle && self.1 != Chart::Ball
    }

    pub(crate) fn effective(self, mode: &str) -> &'static str {
        match mode {
            "1" => "hold",
            "auto" if self.closed() => "low",
            "low" => "low",
            _ => "even",
        }
    }
}

#[cfg(any(target_arch = "wasm32", test))]
impl Route {
    const RING: f64 = FRAC_1_PI * FRAC_1_PI / 2.;

    fn analytic(self) -> Option<QuarterTurn> {
        self.closed()
            .then(|| QuarterTurn::new(Self::RING, cap_moment(self.1)).unwrap())
    }

    // Simpson weights and transverse moments, independent of dot count.
    fn moments(self, a: f64, b: f64) -> impl Iterator<Item = (f64, f64)> {
        let Self(from, to) = self;
        let step = (b - a) / 64.;
        (0..=64).map(move |i| {
            let weight = match i {
                0 | 64 => 1.,
                _ if i % 2 == 0 => 2.,
                _ => 4.,
            };
            let u = a + f64::from(i) * step;
            let moment = if from == Chart::Cylinder {
                super::tube::Frame::new(from, to, u).unwrap().transverse(u)
            } else {
                let (s, c) = (FRAC_PI_2 * u).sin_cos();
                // Only a filled ball still needs sampling on a circle route.
                (Self::RING * c * c + cap_moment(Chart::Ball) * s * s) * shell_moment(u)
            };
            (weight * step / 3., moment)
        })
    }

    fn low(self, t: f64) -> (f64, f64) {
        // Undo α − θ. At either end leave even the chart's rounding alone.
        if t == 0. || t == 1. {
            return (0., 1.);
        }
        if let Some(turn) = self.analytic() {
            return turn.correction(t).unwrap();
        }
        let integrate = |a, b| self.moments(a, b).map(|(dt, j)| dt / j).sum::<f64>();
        let before = integrate(0., t);
        (FRAC_PI_2 * t - FRAC_PI_2 * before / (before + integrate(t, 1.))).sin_cos()
    }

    /// Integrated squared speed added by Even and Low, for a unit-time bend.
    pub(crate) fn costs(self) -> [f64; 2] {
        if let Some(turn) = self.analytic() {
            return turn.costs();
        }
        let angle2 = FRAC_PI_2.powi(2);
        let (mut mean, mut inverse) = (0., 0.);
        for (dt, j) in self.moments(0., 1.) {
            mean += dt * j;
            inverse += dt / j;
        }
        [angle2 * mean, angle2 / inverse]
    }
}

#[cfg(any(target_arch = "wasm32", test))]
#[derive(Clone, Copy)]
pub(crate) struct Turn {
    center: f32,
    sin: f32,
    cos: f32,
}

#[cfg(any(target_arch = "wasm32", test))]
impl Turn {
    pub fn correction((route, t): (Route, f64), mode: &str) -> Option<Self> {
        let (sin, cos) = match route.effective(mode) {
            "hold" => {
                let (s, c) = (FRAC_PI_2 * t).sin_cos();
                (-c, s)
            }
            "low" => route.low(t),
            _ => return None,
        };
        let end = match route.1 {
            Chart::Disk => 0.,
            Chart::Bowl => FRAC_2_SQRT_PI * FRAC_1_SQRT_2 / 2.,
            Chart::Sphere | Chart::Ball => FRAC_2_SQRT_PI / 2.,
            _ => unreachable!(),
        };
        let center = FRAC_1_PI + t * (end - FRAC_1_PI);
        Some(Turn {
            center: center as f32,
            sin: sin as f32,
            cos: cos as f32,
        })
    }
}

/// Rotate the view around the centroid before the lens, not after
/// perspective division. The chart-space knife, distances and dots stay put.
#[cfg(any(target_arch = "wasm32", test))]
pub(crate) fn align(matrix: &mut [f32; 16], Turn { center, sin, cos }: Turn) {
    for i in 0..4 {
        let (y, z) = (matrix[4 + i], matrix[8 + i]);
        matrix[4 + i] = cos * y + sin * z;
        matrix[8 + i] = cos * z - sin * y;
        matrix[12 + i] += center * (y - matrix[4 + i]);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scene::Chart;
    use crate::scene::direct::Frame;
    use core::f64::consts::PI;
    use morph::experimental::bend::Chart as Shape;

    mod matched_skin;
    mod shared_origin;

    fn view(from: Chart, to: Chart, t: f64, mode: &str) -> [f32; 16] {
        let mut matrix = core::array::from_fn(|i| if i % 5 == 0 { 1. } else { 0. });
        let lab = Lab {
            chart: from,
            bends: Bends::Together(to),
            share: t,
            ..Lab::default()
        };
        if let Some(turn) = Turn::correction(alignment(&lab).unwrap(), mode) {
            align(&mut matrix, turn);
        }
        matrix
    }

    fn held(from: Chart, to: Chart, t: f64) -> [f32; 16] {
        view(from, to, t, "1")
    }

    type Point = [f64; 3];
    fn apply(matrix: &[f32; 16], [x, y, z]: Point) -> Point {
        [0, 1, 2].map(|i| {
            x * f64::from(matrix[i])
                + y * f64::from(matrix[4 + i])
                + z * f64::from(matrix[8 + i])
                + f64::from(matrix[12 + i])
        })
    }

    fn squared(a: Point, b: Point) -> f64 {
        (0..3).map(|i| (a[i] - b[i]).powi(2)).sum()
    }

    // Straight tracks minimize energy for *any* deal once the poses are
    // fixed. These origins and axes answer a different question, using
    // independent uniform shares, not the barycenter of a particular deal.
    #[test]
    fn a_common_longitude_is_not_always_the_cheapest_endpoint_pose() {
        use Shape::*;
        let fits = endpoint_fits();

        // Disk -> torus -> bowl with fixed disk and bowl axes. Both
        // travel legs take one unit. Rotating the torus uses the opposite
        // angle from rotating either cap toward the torus.
        let [(d0, m0), (d1, m1)] = fits;
        let [a, b, shared] = [-m0.atan2(d0), -m1.atan2(d1), -(m0 + m1).atan2(d0 + d1)];
        let price = |cap, angle| {
            deal()
                .map(|u| squared(common(cap, u), turn_x(common(Torus, u), angle)))
                .sum::<f64>()
        };
        let separate = price(Disk, a) + price(Bowl, b);
        let held = price(Disk, shared) + price(Bowl, shared);
        assert!(separate < held && held < price(Disk, 0.) + price(Bowl, 0.));

        // Hold one pose per shape on disk -> torus -> bowl -> disk.
        // Compare positions by their original labels on all three legs.
        let loop_price = |torus| {
            deal()
                .map(|u| {
                    let p = common(Disk, u);
                    let q = turn_x(common(Torus, u), torus);
                    let r = common(Bowl, u);
                    squared(p, q) + squared(q, r) + squared(r, p)
                })
                .sum::<f64>()
        };
        let common_loop = loop_price(0.);
        let held_loop = loop_price(shared);
        assert!(held_loop < common_loop);
        let (d, m) = (d0 + d1, m0 + m1);
        assert!((common_loop - held_loop - 2. * (d.hypot(m) - d)).abs() < 1e-11);

        let returned = |steps: [f64; 3], p| steps.into_iter().fold(p, turn_x);
        for e in [[1., 0., 0.], [0., 1., 0.], [0., 0., 1.]] {
            assert!(squared(e, returned([shared, -shared, 0.], e)) < 1e-28);
        }
        // The independently best bowl -> disk fit is identity (the
        // nonnegative diagonal case above), so it cannot undo a - b.
        let e = [0., 1., 0.];
        let missed = squared(e, returned([a, -b, 0.], e));
        assert!(missed > 1e-6);
        assert!((missed - 4. * ((a - b) / 2.).sin().powi(2)).abs() < 1e-14);
        println!(
            "128 labelled points: common loop {common_loop:.6}, held loop {held_loop:.6}, independent closure error {:.6} radians",
            (a - b).abs()
        );
        timed_reset(a, b, held, separate);
        pinned_torus();
    }

    fn common(chart: Shape, shares: Point) -> Point {
        use Shape::*;
        let [x, y, z] = Shape::place(chart, &shares).unwrap();
        match chart {
            Line | Square | Cube => [x, y, z],
            Circle | Cylinder => [x, y - 1. / PI, z],
            Torus => [x, y - 2. / PI, z],
            Disk => [x, -z, y],
            Bowl => [x, -z, y - (2. * PI).sqrt().recip()],
            Sphere | Ball => [x, -z, y - PI.sqrt().recip()],
            Shadow => unreachable!(),
        }
    }

    // Product midpoints pair both reflections and every quarter turn.
    fn deal() -> impl Iterator<Item = Point> {
        (0..128).map(|i| {
            let mid = |j, n| (f64::from(j) + 0.5) / n;
            [mid(i % 8, 8.), mid(i / 8 % 8, 8.), mid(i / 64, 2.)]
        })
    }

    fn turn_x([x, y, z]: Point, angle: f64) -> Point {
        let (s, c) = angle.sin_cos();
        [x, c * y - s * z, s * y + c * z]
    }

    fn endpoint_fits() -> [(f64, f64); 2] {
        use Shape::*;
        let charts = [
            Torus, Line, Square, Cube, Circle, Cylinder, Disk, Bowl, Sphere, Ball,
        ];
        let mut fits = [(0., 0.); 2];
        for (index, &a) in charts.iter().enumerate() {
            for &b in &charts[index + 1..] {
                if let Some(fit) = endpoint_fit(a, b) {
                    fits[usize::from(b == Bowl)] = fit;
                }
            }
        }
        fits
    }

    fn endpoint_fit(a: Shape, b: Shape) -> Option<(f64, f64)> {
        use Shape::*;
        let mut cross = [[0.; 3]; 3];
        let mut cost = 0.;
        for shares in deal() {
            let p = common(a, shares);
            let q = common(b, shares);
            cost += squared(p, q);
            for i in 0..3 {
                for j in 0..3 {
                    cross[i][j] += p[i] * q[j];
                }
            }
        }
        let skew = a == Torus && matches!(b, Disk | Bowl);
        check_cross(a, b, skew, &cross);
        if (a, b) == (Torus, Cube) {
            let raw: f64 = deal()
                .map(|s| squared(a.place(&s).unwrap(), b.place(&s).unwrap()))
                .sum();
            assert!(((raw - cost) / 128. - (2. / PI).powi(2)).abs() < 1e-13);
        }
        if !skew {
            return None;
        }
        let price = |angle| {
            deal()
                .map(|u| squared(common(a, u), turn_x(common(b, u), angle)))
                .sum::<f64>()
        };
        let d = cross[1][1] + cross[2][2];
        let m = cross[2][1];
        let angle = m.atan2(d);
        let best = price(angle);
        let quarter = price(-PI / 2.);
        // The turned YZ block is symmetric with nonnegative eigenvalues:
        // its trace hypot(d, m) bounds the score of every 3D rotation.
        assert!((cost - best - 2. * (d.hypot(m) - d)).abs() < 1e-11);
        assert!(best < cost.min(quarter));
        assert_eq!(quarter < cost, b == Disk);
        Some((d, m))
    }

    fn check_cross(a: Shape, b: Shape, skew: bool, cross: &[[f64; 3]; 3]) {
        // Reflection in u separates X. With a nonnegative diagonal
        // and no mixed terms, no rotation can raise the dot sum.
        for (i, row) in cross.iter().enumerate() {
            for (j, &c) in row.iter().enumerate() {
                if i == j {
                    assert!(c >= -1e-12, "{a:?} {b:?} {cross:?}");
                } else if skew && (i, j) == (2, 1) {
                    // Torus Z is odd in v−½; disk and bowl widen with v.
                    assert!(c < -1e-12);
                } else {
                    assert!(c.abs() < 1e-12, "{a:?} {b:?} {cross:?}");
                }
            }
        }
    }

    fn timed_reset(a: f64, b: f64, held: f64, separate: f64) {
        use Shape::Torus;
        // Charge a timed rigid reset, not a free cut. A direct chord gives
        // a lower bound even if its path can leave the torus.
        let mut chord = 0.;
        let mut moment = 0.;
        for u in deal() {
            let p = common(Torus, u);
            chord += squared(turn_x(p, a), turn_x(p, b));
            moment += p[1] * p[1] + p[2] * p[2];
        }
        let rigid = moment * (b - a).powi(2);
        assert!(0. < chord && chord < rigid);
        let savings = held - separate;
        let steps = 64;
        let energy = |time| {
            deal()
                .map(|u| {
                    let p = common(Torus, u);
                    (0..steps)
                        .map(|i| {
                            let at = |i| turn_x(p, a + (b - a) * f64::from(i) / f64::from(steps));
                            squared(at(i), at(i + 1)) * f64::from(steps) / time
                        })
                        .sum::<f64>()
                })
                .sum::<f64>()
        };
        let short = chord / (2. * savings);
        let long = 2. * rigid / savings;
        assert!(held < separate + chord / short);
        assert!(held < separate + energy(short));
        assert!(separate + energy(long) <= separate + rigid / long);
        assert!(separate + rigid / long < held);
        // Chord speed underestimates arc speed by sinc(delta / (2n)).
        let deficit = 1. - energy(long) * long / rigid;
        let bound = ((b - a) / f64::from(steps)).powi(2) / 12.;
        assert!((0. ..=bound).contains(&deficit), "{deficit} vs {bound}");
    }

    fn pinned_torus() {
        use Shape::Torus;

        // Flipping both product coordinates describes the same torus
        // after a half turn about Y, but it sends pinned labels elsewhere.
        let mut pinned = 0.;
        for [u, v, w] in deal() {
            let [x, y, z] = common(Torus, [u, v, w]);
            let moved = [-x, y, -z];
            assert!(squared(moved, common(Torus, [1. - u, 1. - v, w])) < 1e-24);
            pinned += squared(moved, [x, y, z]);
        }
        assert!(pinned > 0.);
    }

    #[test]
    fn every_ring_keeps_its_plane_and_longitude_in_both_directions() {
        use Chart::*;
        for (start, a) in [(Circle, Shape::Circle), (Cylinder, Shape::Cylinder)] {
            for (end, b) in [
                (Disk, Shape::Disk),
                (Bowl, Shape::Bowl),
                (Sphere, Shape::Sphere),
                (Ball, Shape::Ball),
            ] {
                for t in [0., 0.125, 0.5, 0.875, 1.] {
                    let (frame, bounds) = Frame::sweep(&a.route(b), t, false).unwrap();
                    let matrix = held(start, end, t);
                    assert_eq!(matrix, held(end, start, 1. - t));
                    let p = frame.place([0.25, 0.2, 0.3]).unwrap();
                    for v in [0., 0.375, 1.] {
                        let q = |u| frame.place([u, v, 0.8]).unwrap();
                        let [x, height, z] = apply(&matrix, q(0.5));
                        assert!(x.abs() < 1e-6 && z >= -1e-6);
                        for u in [0., 0.125, 0.75, 1.] {
                            let point = apply(&matrix, q(u));
                            let (s, c) = (PI * (2. * u - 1.)).sin_cos();
                            assert!(squared(point, [z * s, height, z * c]) < 1e-12);
                            let chord = squared(apply(&matrix, p), point);
                            assert!((chord - squared(p, q(u))).abs() < 1e-6);
                            for i in 0..3 {
                                assert!(point[i] >= bounds[i] - 1e-6);
                                assert!(point[i] <= bounds[i + 3] + 1e-6);
                            }
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn each_direct_turn_reaches_the_sampled_energy_bound() {
        use Chart::*;
        for from in [Circle, Cylinder] {
            for to in [Disk, Bowl, Sphere, Ball] {
                let route = routed(from).route(routed(to));
                let angle = |t: f64| {
                    let m = view(from, to, t, "low");
                    assert_eq!(m, view(to, from, 1. - t, "low"));
                    let auto = view(from, to, t, "auto");
                    assert_eq!(auto, view(to, from, 1. - t, "auto"));
                    if from == Circle && matches!(to, Disk | Bowl | Sphere) {
                        assert_eq!(auto, m);
                    } else {
                        assert_eq!(apply(&auto, [1., 2., 3.]), [1., 2., 3.]);
                    }
                    if t == 0. || t == 1. {
                        assert_eq!(apply(&m, [1., 2., 3.]), [1., 2., 3.]);
                    }
                    FRAC_PI_2 * t - f64::from(m[6]).atan2(f64::from(m[5]))
                };
                // Independently measure transverse inertia from actual dots.
                // Opposite longitudes cancel translation after centering;
                // the other two complete the exact angular average.
                let mut previous = angle(0.);
                let (mut low, mut even, mut inverse) = (0., 0., 0.);
                let steps = 128;
                let dt = 1. / f64::from(steps);
                for step in 1..=steps {
                    let t = f64::from(step) * dt;
                    let mid = t - dt / 2.;
                    let frame = Frame::sweep(&route, mid, false).unwrap().0;
                    let m = view(from, to, mid, "low");
                    let mut sum = [0.; 3];
                    let shells = if to == Ball { 16 } else { 1 };
                    for j in 0..32 {
                        let v = (f64::from(j) + 0.5) / 32.;
                        for k in 0..shells {
                            let w = (f64::from(k) + 0.5) / f64::from(shells);
                            for u in [0., 0.25, 0.5, 0.75] {
                                let p = frame.place([u, v, w]).unwrap();
                                let [_, y, z] = p;
                                sum[0] += y;
                                sum[1] += z;
                                sum[2] += y * y + z * z;
                                if j == 0 && k == 0 {
                                    let q = frame.place([0.375, 0.75, 0.5]).unwrap();
                                    let chord = squared(apply(&m, p), apply(&m, q));
                                    assert!((chord - squared(p, q)).abs() < 1e-6);
                                }
                            }
                        }
                    }
                    let [y, z, second] = sum.map(|v| v / f64::from(128 * shells));
                    let moment = second - y * y - z * z;
                    let next = angle(t);
                    assert!(next > previous);
                    low += moment * (next - previous).powi(2) / dt;
                    even += moment * FRAC_PI_2.powi(2) * dt;
                    inverse += dt / moment;
                    previous = next;
                }
                assert!(low < even, "{from:?} → {to:?}: {low} vs {even}");
                assert!((low * inverse - FRAC_PI_2.powi(2)).abs() < 1e-5);
                for (chart, end) in [(from, to), (to, from)] {
                    let lab = Lab {
                        chart,
                        bends: Bends::Together(end),
                        ..Lab::default()
                    };
                    let [steady, optimized] = alignment(&lab).unwrap().0.costs();
                    assert!((steady - even).abs() < 0.001);
                    assert!((optimized - low).abs() < 0.001);
                    assert!(optimized < steady);
                }
            }
        }
    }

    #[test]
    fn removing_the_turn_saves_mean_energy_but_can_cost_one_dot() {
        // On circle → disk, r² = cos²(πt/2)/π² + 4v sin²(πt/2)/π.
        // Integrate (π/2)² r² cos² φ over u, v and t for the exact saving.
        let route = Shape::Circle.route(Shape::Disk);
        let positions = |t| {
            let frame = Frame::sweep(&route, t, false).unwrap().0;
            let matrix = held(Chart::Circle, Chart::Disk, t);
            let pair = |u, v| {
                let p = frame.place([u, v, 0.]).unwrap();
                [p, apply(&matrix, p)]
            };
            // Four longitudes cancel translation; the last label is a
            // counterexample: the chart turn cancels its descent at t=1.
            [
                pair(0., 0.5),
                pair(0.25, 0.5),
                pair(0.5, 0.5),
                pair(0.75, 0.5),
                pair(0.5, PI.powi(-3)),
            ]
        };
        let mut last = positions(0.);
        let mut saving = 0.;
        let steps = 256;
        for i in 1..=steps {
            let next = positions(f64::from(i) / f64::from(steps));
            let difference =
                |j: usize| squared(last[j][0], next[j][0]) - squared(last[j][1], next[j][1]);
            saving += (0..4).map(difference).sum::<f64>() * f64::from(steps) / 4.;
            if i == steps {
                // A tracker accepting steps of at most 0.001 world units.
                let limit2 = 0.001_f64.powi(2);
                assert!(squared(last[4][0], next[4][0]) <= limit2);
                assert!(squared(last[4][1], next[4][1]) > limit2);
            }
            last = next;
        }
        assert!((saving - (1. + 2. * PI) / 16.).abs() < 1e-5);
    }

    #[test]
    fn same_end_frames_spend_less_on_the_turn_but_more_at_departure() {
        use Chart::{Circle, Disk};
        let route = Shape::Circle.route(Shape::Disk);
        let positions = |t| {
            let frame = Frame::sweep(&route, t, false).unwrap().0;
            let low = view(Circle, Disk, t, "auto");
            let level = held(Circle, Disk, t);
            let dot = |u, v| {
                let p = frame.place([u, v, 0.]).unwrap();
                let q = apply(&low, p);
                if t == 0. || t == 1. {
                    assert_eq!(q, p);
                }
                if t == 0.5 && u == 0.5 {
                    // Halfway: tan α = √(2π) from the measured y and z.
                    let rise = 0.5 / PI - q[1];
                    assert!((q[2] - (2. * PI).sqrt() * rise).abs() < 1e-6);
                }
                [p, q, apply(&level, p)]
            };
            // On the fifth dot r = 1/π throughout. Even minimizes its
            // angular cost; the linear centroid contributes the same
            // cross term to both paths because their endpoints agree.
            [
                dot(0., 0.5),
                dot(0.25, 0.5),
                dot(0.5, 0.5),
                dot(0.75, 0.5),
                dot(0.5, 1. / (4. * PI)),
            ]
        };
        // Four longitudes integrate the angular moments exactly. In the
        // continuous limit the added cost is linear in v, so use its mean.
        let mut last = positions(0.);
        let mut cost = [0.; 3];
        let mut inner = [0.; 2];
        let steps = 512;
        for i in 1..=steps {
            let next = positions(f64::from(i) / f64::from(steps));
            for (k, sum) in cost.iter_mut().enumerate() {
                for j in 0..4 {
                    *sum += squared(last[j][k], next[j][k]) * f64::from(steps) / 4.;
                }
            }
            for (k, sum) in inner.iter_mut().enumerate() {
                *sum += squared(last[4][k], next[4][k]) * f64::from(steps);
            }
            if i == 1 {
                assert!(cost[1] > cost[0]);
            }
            last = next;
        }
        let [even, low, free] = cost;
        assert!(free < low && low < even);
        assert!(inner[0] < inner[1]);
        assert!((even - free - (1. + 2. * PI) / 16.).abs() < 1e-5);
        assert!((low - free - (2. * PI).sqrt() / 8.).abs() < 1e-5);
        let [steady, optimized] = Route(Shape::Circle, Shape::Disk).costs();
        assert!((steady - (1. + 2. * PI) / 16.).abs() < 1e-12);
        assert!((optimized - (2. * PI).sqrt() / 8.).abs() < 1e-12);
    }

    #[test]
    fn whole_turn_includes_expansion_and_centroid_travel() {
        use Chart::*;
        let a = FRAC_1_PI;
        let r = a.sqrt();
        for (cap, c, mean_b) in [
            (Disk, 0., 4. * r / 3.),
            (Bowl, FRAC_1_SQRT_2, PI * r * FRAC_1_SQRT_2 / 2.),
            (Sphere, 1., PI * r / 4.),
        ] {
            let height = r * c;
            let baseline = (height - a).powi(2)
                + PI.powi(2) / 8. * (a * a - 2. * a * mean_b + 2. * a - height * height);
            let q = (2. * PI * (1. - c * c / 3.)).sqrt();
            let even = baseline + (1. + q * q) / 16.;
            let low = baseline + q / 8.;
            if cap == Disk {
                assert_eq!((1000. * (1. - low / even)).round(), 162.);
                assert_eq!((1000. * (1. - 2. * q / (1. + q * q))).round(), 312.);
            }

            // Antipodes at 45° integrate the longitude terms exactly.
            // Sum squared displacements, without subtracting the center.
            for (from, to) in [(Circle, cap), (cap, Circle)] {
                let route = routed(from).route(routed(to));
                let mut last = [[[0.; 3]; 2]; 256];
                let mut cost = [0.; 2];
                for step in 0..=256 {
                    let t = f64::from(step) / 256.;
                    let frame = Frame::sweep(&route, t, false).unwrap().0;
                    let m = view(from, to, t, "low");
                    for (i, prev) in last.iter_mut().enumerate() {
                        let u = if i % 2 == 0 { 0.125 } else { 0.625 };
                        let v = ((i / 2) as f64 + 0.5) / 128.;
                        let p = frame.place([u, v, 0.]).unwrap();
                        let next = [p, apply(&m, p)];
                        if step == 0 || step == 256 {
                            assert_eq!(next[0], next[1]);
                        }
                        if step != 0 {
                            for k in 0..2 {
                                cost[k] += squared(prev[k], next[k]);
                            }
                        }
                        *prev = next;
                    }
                }
                // 1/dt cancels the number of samples.
                assert!((cost[0] - even).abs() < 0.0002);
                assert!((cost[1] - low).abs() < 0.0002);
            }
        }
    }
}
