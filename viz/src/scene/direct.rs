//! One addressed sweep. Choose the family and camera box before looking at
//! progress, so exchanging the controls cannot change either one.

use super::{belt, fan, horn, neck, roll, tube};
use Chart::*;
use core::f64::consts::{FRAC_1_PI, FRAC_1_SQRT_2, FRAC_2_SQRT_PI, PI};
use core::fmt::Write;
use morph::experimental::bend::{Bend, Chart, Form, Prepared, Route, ShellCube};
use std::sync::OnceLock;

/// At the middle section of the torus bend, x and y encode the sine and
/// cosine of the area longitude, including the cube-root limit at the seam.
pub(super) fn longitude(u: f64, eccentricity: f64) -> (f64, f64) {
    let [x, y, _] = Bend::Torus.place(&[u, 0.5], eccentricity.min(1.)).unwrap();
    (PI * x, 1. - PI * y)
}

fn order(chart: Chart) -> u8 {
    match chart {
        Line => 0,
        Square => 1,
        Cube => 2,
        Circle => 3,
        Cylinder => 4,
        Disk => 5,
        Bowl => 6,
        Sphere => 7,
        Ball => 8,
        Torus => 9,
        Shadow => unreachable!("not a Lab chart"),
    }
}

// One fixed placement per chart, independent of the other endpoint and the
// deal. Put the uniform centre at zero and the cylinder's axis along +Z.
const R: f64 = FRAC_2_SQRT_PI / 2.;

fn aligned(chart: Chart, [x, y, z]: [f64; 3]) -> [f64; 3] {
    match chart {
        Line | Square | Cube => [x, y, z],
        Circle | Cylinder => [x, y - FRAC_1_PI, z],
        Torus => [x, y - 2. * FRAC_1_PI, z],
        Disk => [x, -z, y],
        Bowl => [x, -z, y - R * FRAC_1_SQRT_2],
        Sphere | Ball => [x, -z, y - R],
        Shadow => unreachable!("not a Lab chart"),
    }
}

pub(super) fn extent(chart: Chart) -> [f64; 3] {
    match chart {
        Line => [1., 0., 0.],
        Square => [1., 0., 1.],
        Cube => [1.; 3],
        Circle => [FRAC_1_PI, FRAC_1_PI, 0.],
        Cylinder => [FRAC_1_PI, FRAC_1_PI, 1.],
        Torus => [FRAC_1_PI, 2. * FRAC_1_PI, 2. * FRAC_1_PI],
        Disk => [2. * R, 2. * R, 0.],
        Bowl => [2., 2., 1.].map(|x| x * R * FRAC_1_SQRT_2),
        Sphere | Ball => [R; 3],
        Shadow => unreachable!("not a Lab chart"),
    }
}

// The endpoint layout never depends on progress, the label or its partner.
fn endpoint(chart: Chart) -> &'static Prepared {
    static FORMS: [OnceLock<Prepared>; Chart::ALL.len()] =
        [const { OnceLock::new() }; Chart::ALL.len()];
    FORMS[chart as usize].get_or_init(|| Form::of(chart).prepare().unwrap())
}

pub(super) enum Frame {
    Straight {
        start: (Chart, &'static Prepared),
        end: Option<(Chart, &'static Prepared, f64)>,
    },
    Standard(Prepared),
    Solid {
        shell: ShellCube,
        width_scale: Option<f64>,
    },
    Roll(roll::Frame),
    Fan(fan::Frame),
    Belt(belt::Frame),
    Tube(tube::Frame),
    Neck(neck::Frame),
    Horn(horn::Frame),
}

impl Frame {
    pub(super) fn straight(route: &Route, t: f64) -> (Self, [f64; 6]) {
        let (a, b) = (route.from(), route.to());
        // A box containing both ends contains every chord. Do not refit it
        // on the way through, even when the drawings temporarily collapse.
        let (lo, hi) = (extent(a), extent(b));
        let [x, y, z] = core::array::from_fn(|i| lo[i].max(hi[i]));
        let first = if t == 1. { b } else { a };
        let start = (first, endpoint(first));
        let end = (t != 0. && t != 1. && a != b).then(|| (b, endpoint(b), t));
        (Self::Straight { start, end }, [-x, -y, -z, x, y, z])
    }

    pub(super) fn sweep(route: &Route, share: f64, fixed_width: bool) -> Option<(Self, [f64; 6])> {
        let (a, b) = (route.from(), route.to());
        // Only the standalone solid comparison uses shell addresses.
        // At a shared stop, a cube must always read Cartesian depth.
        if matches!((a, b), (Cube, Ball) | (Ball, Cube)) {
            let t = if a == Cube { share } else { 1. - share };
            let r = (6. / PI).cbrt();
            let shell = ShellCube::equal_volume(1. - t)?;
            // The outer pole is exactly one half-width from the centre.
            // Read it once, independently of which dots the deal contains.
            let width_scale = fixed_width.then(|| half_width(&shell).recip());
            return Some((Self::Solid { shell, width_scale }, [-r, -r, -r, r, r, r]));
        }
        let (bounds, place) = Self::leg(a, b);
        Some((place(share)?, bounds))
    }

    /// Choose the enclosure for every leg, but prepare only the one on screen.
    pub(super) fn leg(a: Chart, b: Chart) -> ([f64; 6], impl FnOnce(f64) -> Option<Self>) {
        let reverse = order(a) > order(b);
        let (from, to) = if reverse { (b, a) } else { (a, b) };
        macro_rules! family {
            ($module:ident, $variant:ident) => {
                ($module::bounds(from, to), |a, b, t| {
                    $module::Frame::new(a, b, t).map(Self::$variant)
                })
            };
        }
        type Prepare = fn(Chart, Chart, f64) -> Option<Frame>;
        let (bounds, prepare): (_, Prepare) = match (from, to) {
            _ if from == to => (a.route(a).bounds(), |a, _, _| {
                Form::of(a).prepare().map(Self::Standard)
            }),
            (Disk, Torus) => family!(neck, Neck),
            (Bowl | Sphere | Ball, Torus) => family!(horn, Horn),
            (Line | Square | Cube, Disk | Bowl | Sphere | Ball) => family!(fan, Fan),
            (Cylinder, Disk | Bowl | Sphere | Ball) => family!(tube, Tube),
            (Circle | Disk | Bowl | Sphere, Disk | Bowl | Sphere | Ball) => family!(belt, Belt),
            _ => family!(roll, Roll),
        };
        (bounds, move |share| {
            let t = if reverse { 1. - share } else { share };
            if t == 0. || t == 1. {
                Form::of(if t == 0. { from } else { to })
                    .prepare()
                    .map(Self::Standard)
            } else {
                prepare(from, to, t)
            }
        })
    }

    pub(super) fn place(&self, shares: [f64; 3]) -> Option<[f64; 3]> {
        Some(match self {
            Self::Straight { start, end } => {
                let a = aligned(start.0, start.1.lay(&shares)?.0);
                let Some((chart, form, t)) = end else {
                    return Some(a);
                };
                let b = aligned(*chart, form.lay(&shares)?.0);
                core::array::from_fn(|i| (1. - t) * a[i] + t * b[i])
            }
            Self::Standard(form) => form.lay(&shares)?.0,
            Self::Solid { shell, width_scale } => {
                let p = shell.place(shares)?;
                match width_scale {
                    Some(s) => p.map(|x| x * s),
                    None => p,
                }
            }
            Self::Roll(f) => f.place(shares),
            Self::Fan(f) => f.place(shares),
            Self::Belt(f) => f.place(shares),
            Self::Tube(f) => f.place(shares),
            Self::Neck(f) => f.place(shares),
            Self::Horn(f) => f.place(shares),
        })
    }

    pub(super) fn shell_volume(&self) -> Option<f64> {
        match self {
            Self::Solid { width_scale, .. } => Some(8. * width_scale.unwrap_or(1.).powi(3)),
            _ => None,
        }
    }

    /// Uncut continuous geometry, never a density estimate from the dots.
    pub(super) fn describe(&self, out: &mut String, route: &Route) {
        let (rank, amount) = match self {
            Self::Straight { .. } => {
                out.push_str("Same labels · straight tracks · no shape constraint");
                return;
            }
            Self::Solid { shell, width_scale } => {
                match width_scale {
                    Some(_) => {
                        let volume = self.shell_volume().unwrap();
                        let _ = write!(
                            out,
                            "Shell labels · width 2 fixed · uncut volume {volume:.3}"
                        );
                    }
                    None => {
                        let width = 2. * half_width(shell);
                        let _ =
                            write!(out, "Shell labels · volume 8 fixed · axis width {width:.3}");
                    }
                }
                return;
            }
            Self::Standard(form) => (form.reads(), form.measure().unwrap()),
            Self::Roll(f) => f.measure(),
            Self::Fan(f) => f.measure(),
            Self::Belt(f) => f.measure(),
            Self::Tube(f) => f.measure(),
            Self::Neck(_) => (2, 4.),
            Self::Horn(f) => f.measure(),
        };
        let unit = match rank {
            1 => "length",
            2 => "area",
            _ => "volume",
        };
        out.push_str("Same labels · uncut ");
        if amount > 0. && amount < 0.0005 {
            let _ = write!(out, "{unit} {amount:.2e}");
        } else {
            let _ = write!(out, "{unit} {amount:.3}");
        }
        // The solid shell comparison is handled above. A shared cube–ball
        // leg uses the fan, whose volume changes between canonical charts.
        let kind = |chart: Chart| match chart.reads() {
            1 => "curve",
            2 => "surface",
            _ => "solid",
        };
        let (a, b) = (kind(route.from()), kind(route.to()));
        if a != b {
            let _ = write!(out, " · {a} → {b}");
        } else if matches!((route.from(), route.to()), (Cube, Ball) | (Ball, Cube)) {
            out.push_str(" · volume varies");
        } else {
            out.push_str(" fixed");
        }
    }
}

fn half_width(shell: &ShellCube) -> f64 {
    shell.place([0.5, 1., 1.]).unwrap()[1]
}

#[test]
fn straight_tracks_retrace_every_pair_in_one_box() {
    let charts = [
        Line, Square, Cube, Circle, Cylinder, Disk, Bowl, Sphere, Ball, Torus,
    ];
    for (i, a) in charts.into_iter().enumerate() {
        for &b in &charts[i..] {
            let [start, mid, end, back] = [(a, b, 0.), (a, b, 0.25), (a, b, 1.), (b, a, 0.75)]
                .map(|(x, y, t)| Frame::straight(&x.route(y), t));
            for bounds in [start.1, end.1, back.1] {
                assert_eq!(bounds, mid.1);
            }
            for label in [[0.; 3], [1.; 3], [0.5; 3], [0.25, 0.75, 0.125]] {
                let p = start.0.place(label).unwrap();
                let q = end.0.place(label).unwrap();
                let m = mid.0.place(label).unwrap();
                assert_eq!(m, back.0.place(label).unwrap());
                for k in 0..3 {
                    assert!(p[k].abs().max(q[k].abs()) <= mid.1[k + 3] + 1e-14);
                    assert!((4. * (m[k] - p[k]) - (q[k] - p[k])).abs() < 1e-14);
                }
            }
        }
    }
}

#[cfg(test)]
mod pairing {
    use super::*;

    type Point = [f64; 3];

    fn squared([x, y, z]: Point, [u, v, w]: Point) -> f64 {
        (x - u).powi(2) + (y - v).powi(2) + (z - w).powi(2)
    }

    fn deal<const N: usize>(a: Chart, b: Chart, labels: [Point; N]) -> [[Point; N]; 2] {
        [0., 1.].map(|t| {
            let frame = Frame::straight(&a.route(b), t).0;
            labels.map(|label| frame.place(label).unwrap())
        })
    }

    // Check every permutation, including exchanges of coincident dots.
    fn no_cheaper(a: &[Point], b: &mut [Point], remaining: f64) {
        let Some((first, rest)) = a.split_first() else {
            assert!(remaining < 1e-13);
            return;
        };
        for j in 0..b.len() {
            b.swap(0, j);
            let cost = squared(*first, b[0]);
            no_cheaper(rest, &mut b[1..], remaining - cost);
            b.swap(0, j);
        }
    }

    #[test]
    fn only_anonymous_destinations_fit_the_trip_budget() {
        let labels = [0., 0.25, 0.375, 0.5, 0.75, 1.].map(|u| [u, 0., 0.]);
        let [line, circle] = deal(Line, Circle, labels);
        let [mut back, mut home] = deal(Circle, Line, labels);
        let fixed = [0, 1, 2, 3, 4, 5];
        let mut sorted = fixed;
        sorted.sort_by(|&i, &j| circle[i][0].total_cmp(&circle[j][0]));
        let cost = |order: [usize; 6]| {
            order
                .into_iter()
                .enumerate()
                .map(|(i, j)| squared(line[i], circle[j]))
                .sum::<f64>()
        };
        let budget = line.len() as f64 / 3.;
        assert!(cost(fixed) > budget);
        let best = cost(sorted);
        assert!(best < budget);
        no_cheaper(&line, &mut back, best);
        no_cheaper(&circle, &mut home, best);

        // Invert the actual assignment, not the order of the original labels.
        let mut inverse = fixed;
        for (i, j) in sorted.into_iter().enumerate() {
            inverse[j] = i;
        }
        let at_quarter =
            |a: Point, b: Point| -> Point { core::array::from_fn(|k| 0.75 * a[k] + 0.25 * b[k]) };
        let quarter = Frame::straight(&Line.route(Circle), 0.25).0;
        for (j, i) in inverse.into_iter().enumerate() {
            let out = at_quarter(line[i], circle[sorted[i]]);
            assert_eq!(out, at_quarter(home[i], back[j]));
            if i == 0 {
                assert_eq!(j, 1);
                assert_ne!(out, quarter.place(labels[i]).unwrap());
            }
        }
        // The seam and the opposite point tie horizontally but not vertically.
        sorted.swap(inverse[0], inverse[3]);
        assert!((cost(sorted) - best).abs() < 1e-14);
        let i = inverse[0];
        assert_ne!(
            at_quarter(line[i], circle[sorted[i]]),
            at_quarter(home[i], back[0])
        );
    }

    #[test]
    fn midpoint_deal_approaches_both_uniform_costs() {
        const N: usize = 1024;
        let labels = core::array::from_fn::<_, N, _>(|i| [(i as f64 + 0.5) / N as f64, 0., 0.]);
        let [line, mut circle] = deal(Line, Circle, labels);
        let mean = |targets: &[Point; N]| {
            line.iter()
                .zip(targets)
                .map(|(&a, &b)| squared(a, b))
                .sum::<f64>()
                / N as f64
        };
        let fixed = 1. / 3. - PI.powi(-2);
        let anonymous = 1. / 3. + PI.powi(-2) - 8. * PI.powi(-3);
        assert!((mean(&circle) - fixed).abs() < 1e-5);
        circle.sort_unstable_by(|a, b| a[0].total_cmp(&b[0]));
        assert!((mean(&circle) - anonymous).abs() < 1e-5);
    }

    #[test]
    fn nearest_starts_already_fit_every_target() {
        for (a, b) in [(Line, Cube), (Circle, Sphere), (Circle, Ball)] {
            for shift in 0..6 {
                let labels = core::array::from_fn::<_, 6, _>(|i| {
                    let u = ((5 * i + shift) % 6) as f64 / 6.;
                    [u, i as f64 / 5., ((i + 3) % 6) as f64 / 5.]
                });
                let [start, end] = deal(a, b, labels);
                let [mut back, mut home] = deal(b, a, labels);
                assert_eq!(back, end);
                assert_eq!(home, start);
                let mut cost = 0.;
                for (i, target) in end.into_iter().enumerate() {
                    let here = squared(start[i], target);
                    cost += here;
                    for source in start {
                        let gap = squared(source, target) - here;
                        assert!(gap >= -1e-14);
                        if a == Circle && (i == 0 || i == 5 || (b == Ball && i == 3)) {
                            assert!(gap.abs() < 1e-14);
                        }
                    }
                }
                no_cheaper(&start, &mut back, cost);
                no_cheaper(&end, &mut home, cost);
            }
        }
    }
}

#[test]
fn the_ball_opens_from_the_equator_without_tipping_or_reversing_in_side_view() {
    for t in [0., 0.25, 0.5, 0.75, 1.] {
        let frame = Frame::straight(&Circle.route(Ball), t).0;
        // The middle longitude starts on -Y. At half radius, only the
        // latitude can take it off the equatorial plane.
        for v in [0., 0.5, 1.] {
            let [x, y, z] = frame.place([0.5, v, 0.125]).unwrap();
            let h = 2. * v - 1.;
            let radius = (1. - t) / PI + t * R * 0.5 * (1. - h * h).sqrt();
            assert!(x.abs() < 1e-14);
            assert!((y + radius).abs() < 1e-14);
            assert!((z - t * R * 0.5 * h).abs() < 1e-14);
        }
    }
}

#[test]
fn peak_speed_on_linear_tracks_needs_the_chord() {
    // Two projected coordinates suffice: a centred array and its target
    // span at most a plane in the RMS inner product.
    fn clock([x, y]: [f64; 2], [u, v]: [f64; 2], t: f64) -> Option<f64> {
        let r = x.hypot(y);
        let end = u.hypot(v);
        let d = (x - u).hypot(y - v);
        if d >= r + end {
            return None;
        }
        if d == 0. {
            return Some(t / r);
        }
        let radius = ((1. - t) * r * r + t * end * end - t * (1. - t) * d * d).sqrt();
        Some(2. * (t * d / (r + radius)).atanh() / d)
    }

    let p = [1., 0.];
    assert!(clock(p, [-2., 0.], 1.).is_none());
    assert!(clock(p, [0., 0.], 1.).is_none());
    for (q, duration) in [
        (p, 1.),
        ([2., 0.], 2_f64.ln()),
        ([0., 1.], 2_f64.sqrt() * 1_f64.asinh()),
    ] {
        let h = clock(p, q, 1.).unwrap();
        assert!((h - duration).abs() < 1e-14);
        let first = clock(p, q, 0.5).unwrap();
        let forced = 0.5 / first.min(h - first);
        if q == [2., 0.] {
            assert!((forced - 0.5 / (4_f64 / 3.).ln()).abs() < 1e-14);
            assert!(forced > 1. / h);
        } else {
            assert!((forced - 1. / h).abs() < 1e-14);
        }
        for i in 0..256 {
            let t = f64::from(i) / 256.;
            let at = clock(p, q, t).unwrap();
            assert!((at + clock(q, p, 1. - t).unwrap() - h).abs() < 1e-14);
            let rate = (clock(p, q, t + 1. / 256.).unwrap() - at) * 256. / h;
            let mid = t + 1. / 512.;
            let arm = (1. + mid * (q[0] - 1.)).hypot(mid * q[1]);
            assert!((arm * rate - 1. / duration).abs() < 3e-6);
        }
    }
}

#[test]
fn a_quarter_turn_under_a_peak_speed_limit() {
    use morph::experimental::bend::QuarterTurn;

    // Measure the squared lever arm on the actual moving band. Four
    // longitudes cancel the cross terms; after that the second moment
    // is quadratic at most in the area share, so two Gauss nodes suffice.
    fn inertia(frame: &Frame) -> f64 {
        let mut sum = [0.; 3];
        for sign in [-1., 1.] {
            let v = 0.5 + sign / 12_f64.sqrt();
            for u in [0., 0.25, 0.5, 0.75] {
                let [_, y, z] = frame.place([u, v, 0.]).unwrap();
                sum[0] += y;
                sum[1] += z;
                sum[2] += y * y + z * z;
            }
        }
        let [y, z, second] = sum.map(|x| x / 8.);
        second - y * y - z * z
    }

    for (cap, ratio) in [
        (Disk, 2. * PI),
        (Bowl, 5. * PI / 3.),
        (Sphere, 4. * PI / 3.),
    ] {
        let q = ratio.sqrt();
        let a = (1. + q.recip()) / 2.;
        let b = q.sqrt().recip();
        let lower = (a * b).sqrt();
        let upper = (a + b) / 2.;
        assert!(upper < 0.75 && upper < 1.0014 * lower);
        for (from, to) in [(Circle, cap), (cap, Circle)] {
            let route = from.route(to);
            let moment = |t| inertia(&Frame::sweep(&route, t, false).unwrap().0);
            let turn = QuarterTurn::new(moment(0.), moment(1.)).unwrap();
            let directions = |t: f64| {
                let (s, c) = (t * PI / 2.).sin_cos();
                let tip = |(sin, cos)| {
                    let x = c * cos + s * sin;
                    let y = s * cos - c * sin;
                    if from == Circle { [x, y] } else { [y, x] }
                };
                [
                    tip((0., 1.)),
                    tip(turn.correction(t).unwrap()),
                    tip(turn.peak_correction(t).unwrap()),
                ]
            };
            // At the midpoint the arm alone rules out saving the
            // second 45 degrees for the half nearest the cap.
            let cap_end = if from == Circle { 1. } else { 0. };
            assert!(moment(0.5).sqrt() > 0.75 * moment(cap_end).sqrt());
            let [c, s] = directions(0.5)[2];
            assert!(s > c);
            let mut last = directions(0.);
            assert_eq!(last, [last[0]; 3]);
            let mut peak = [0_f64; 3];
            let mut energy = [0.; 3];
            let steps = 1024;
            let dt = 1. / f64::from(steps);
            for i in 1..=steps {
                let t = f64::from(i) * dt;
                let arm = moment(t - dt / 2.).sqrt();
                let next = directions(t);
                for k in 0..3 {
                    let [x, y] = last[k];
                    let speed = arm * (next[k][0] - x).hypot(next[k][1] - y) / dt;
                    peak[k] = peak[k].max(speed);
                    energy[k] += speed * speed * dt;
                }
                last = next;
            }
            assert_eq!(last, [last[0]; 3]);
            let [even, low, limited] = peak.map(|x| x / peak[0]);
            assert!((low - even).abs() < 1e-5);
            assert!((limited - upper).abs() < 1e-5);
            let [even, low, limited] = energy.map(|x| x / peak[0].powi(2));
            assert!((limited - (upper * upper + lower * lower) / 2.).abs() < 1e-5);
            assert!(low < limited && limited - low < (even - low) / 4.);
        }
    }
}
