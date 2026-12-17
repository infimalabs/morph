//! Turn the cylinder's rings together. Longitude stays closed, even where
//! the other chart puts its circles in a different plane.

use core::f64::consts::{FRAC_1_PI, FRAC_2_SQRT_PI, FRAC_PI_2, PI};
use morph::experimental::bend::Chart;

const CYLINDER: f64 = FRAC_1_PI;
const DISK: f64 = FRAC_2_SQRT_PI;
const SPHERE: f64 = DISK / 2.;
const BOWL: f64 = DISK * core::f64::consts::FRAC_1_SQRT_2;

#[derive(Clone, Copy, Debug)]
enum Meridian {
    Frustum {
        inner: f64,
        spread: f64,
        rise: f64,
        mean: f64,
    },
    Belt {
        radius: f64,
        half: f64,
        gap: f64,
        both: bool,
    },
    Layers {
        rim2: f64,
        bulge: f64,
        half: f64,
        core: f64,
    },
}

/// One frame of a sweep from the cylinder, prepared once for all dots.
#[derive(Clone, Copy, Debug)]
pub struct Frame {
    meridian: Meridian,
    center: f64,
    sin: f64,
    cos: f64,
}

impl Frame {
    /// The router supplies canonical endpoints and progress in `[0, 1]`.
    pub fn new(from: Chart, to: Chart, t: f64) -> Option<Self> {
        if from != Chart::Cylinder {
            return None;
        }
        let (sin, cos) = (FRAC_PI_2 * t).sin_cos();
        let s = sin * sin;
        let (meridian, end) = match to {
            Chart::Disk => {
                // For axial distance z and radius r, area per unit of v is
                // 2π r hypot(dr/dv, dz/dv). Set r dr/dv = 2s/π and
                // r dz/dv = 2√(1−s²)/π. The generators are straight and
                // the radius squared, not the radius, reads the area share.
                let inner = CYLINDER * cos;
                let spread = 4. * CYLINDER * s;
                let outer = (inner * inner + spread).sqrt();
                let sum = inner + outer;
                let height = 4. * CYLINDER * cos * (1. + s).sqrt() / sum;
                // The centroid along a generator weights each ring by r.
                let mean = height * (inner + 2. * outer) / (3. * sum);
                let rise = height * sum;
                let frustum = Meridian::Frustum {
                    inner,
                    spread,
                    rise,
                    mean,
                };
                (frustum, 0.)
            }
            Chart::Bowl | Chart::Sphere => {
                // Round one rim or both. A spherical collar of radius R
                // and the tangent cylinder each have area 2πR per unit
                // height. The collars grow to meet, never overlapping.
                let both = to == Chart::Sphere;
                let end = if both { SPHERE } else { BOWL };
                let radius = CYLINDER + (end - CYLINDER) * s;
                let belt = Meridian::Belt {
                    radius,
                    half: CYLINDER / radius,
                    gap: radius * cos * cos,
                    both,
                };
                (belt, if both { end } else { end / 2. })
            }
            Chart::Ball => {
                // Before scaling, z = half·p and r² = E² − b p², p = 2v−1.
                // Thus r² − z r dr/dz = E², independent of the band.
                // Choose half·E = 1/π. The volume per unit share cube
                // is (4π/3) half·E² (1−core) = 4E(1−core)/3, increasing
                // from zero to the full ball as E grows and core vanishes.
                let rim2 = (CYLINDER * cos).powi(2);
                let equator = (rim2 + CYLINDER * s).sqrt();
                let layers = Meridian::Layers {
                    rim2,
                    bulge: 4. * CYLINDER * s,
                    half: CYLINDER / equator,
                    core: (1. - t).powi(3),
                };
                (layers, SPHERE)
            }
            _ => return None,
        };
        Some(Self {
            meridian,
            center: CYLINDER + t * (end - CYLINDER),
            sin,
            cos,
        })
    }

    pub(super) fn measure(&self) -> (usize, f64) {
        match self.meridian {
            Meridian::Layers { half, core, .. } => (3, 4. * (CYLINDER / half) * (1. - core) / 3.),
            _ => (2, 4.),
        }
    }

    /// Mean r²/2 + centered height² on the actual meridian.
    #[cfg(any(target_arch = "wasm32", test))]
    pub(super) fn transverse(&self, t: f64) -> f64 {
        match self.meridian {
            Meridian::Frustum {
                inner,
                spread,
                rise,
                ..
            } => {
                // Along a generator the density on [0,1] is 1 + d(2x−1),
                // with mean 1/2 + d/6 and variance 1/12 − d²/36.
                let outer = (inner * inner + spread).sqrt();
                let sum = inner + outer;
                let d = (outer - inner) / sum;
                (inner * inner + spread / 2.) / 2. + (rise / sum).powi(2) * (3. - d * d) / 36.
            }
            Meridian::Belt {
                radius,
                half,
                gap,
                both,
            } => {
                // Each collar removes the integral of squared distance
                // from the tangent circle, over length radius − gap.
                let collars = if both { 2. } else { 1. };
                let r2 = radius * radius - collars * (radius - gap).powi(3) / (6. * half);
                r2 / 2. + half * half / 3.
            }
            Meridian::Layers {
                rim2, bulge, half, ..
            } => {
                // Mean v(1−v) = 1/6 and mean (2v−1)² = 1/3.
                (rim2 / 2. + bulge / 12. + half * half / 3.) * super::axis::shell_moment(t)
            }
        }
    }

    /// Place a retained longitude, band share and (for the ball) volume share.
    pub fn place(&self, [u, v, w]: [f64; 3]) -> [f64; 3] {
        let (r, z) = match self.meridian {
            Meridian::Frustum {
                inner,
                spread,
                rise,
                mean,
            } => {
                let r = (inner * inner + spread * v).sqrt();
                // Rationalized generator distance, finite at the cylinder.
                let run = if v == 0. { 0. } else { rise * v / (inner + r) };
                (r, run - mean)
            }
            Meridian::Belt {
                radius,
                half,
                gap,
                both,
            } => {
                let edge = if both { v.min(1. - v) } else { v };
                // Distance from the pole, saturated at the tangent circle.
                let d = (gap + 2. * half * edge).min(radius);
                ((d * (2. * radius - d)).sqrt(), half * (2. * v - 1.))
            }
            Meridian::Layers {
                rim2,
                bulge,
                half,
                core,
            } => {
                let scale = (w + core * (1. - w)).cbrt();
                let r = (rim2 + bulge * v * (1. - v)).sqrt();
                (scale * r, scale * half * (2. * v - 1.))
            }
        };
        // The same rigid quarter turn for the whole frame: −y → z, z → y.
        let (sin, cos) = (PI * (2. * u - 1.)).sin_cos();
        let radial = r * cos;
        [
            r * sin,
            self.center + self.sin * z - self.cos * radial,
            self.cos * z + self.sin * radial,
        ]
    }
}

/// One camera box for the entire sweep in the cylinder's endpoint order.
pub fn bounds(_from: Chart, to: Chart) -> [f64; 6] {
    let (width, reach, low, high) = if to == Chart::Disk {
        // The farthest point on a straight generator is at a rim. For
        // radii a ≤ b, π(a+b) ≥ 2+s by concavity, so outer |z| ≤ half
        // the height ≤ cos and b²+z² ≤ 4/π. At the inner rim put
        // x=(b−a)/(b+a). Then |z| ≤ (1+x/3)·2/[π(a+b)] ≤ 1 since
        // (2/[π(a+b)])² = (1−x)²+x/π ≤ 1−2x/3.
        (DISK, DISK, 0., CYLINDER)
    } else {
        // R² + (1/πR)² is convex in R and largest at the cylinder.
        // For layers the same bound uses the equatorial radius.
        let (width, high) = if to == Chart::Bowl {
            (BOWL, BOWL / 2.)
        } else {
            (SPHERE, SPHERE)
        };
        (width, CYLINDER.hypot(1.), CYLINDER, high)
    };
    [-width, low - reach, -reach, width, high + reach, reach]
}

#[cfg(test)]
mod tests {
    use super::*;
    use Chart::{Ball, Bowl, Cylinder, Disk, Sphere};
    use core::array::from_fn;

    type Point = [f64; 3];

    fn distance(a: Point, b: Point) -> f64 {
        (a[0] - b[0]).hypot(a[1] - b[1]).hypot(a[2] - b[2])
    }

    #[test]
    fn rational_turn_matches_the_rings_and_bounds_the_price_of_ignoring_fill() {
        // Reconstruct J from the rational density dθ/J in docs/math/bends.md.
        // For the ball this times the outer layer only.
        let mut duration = 0.;
        let mut work = 0.;
        let mut inverse = 0.;
        for to in [Disk, Bowl, Sphere, Ball] {
            for i in 0..=64 {
                let u = f64::from(i) / 64.;
                let b = 1. - u * u;
                let a = if to == Disk { u / PI.sqrt() } else { 2. * u };
                let t = a.atan2(b) / FRAC_PI_2;
                let h = a * a + b * b;
                let moment = match to {
                    Disk => {
                        let d = (1. + u.powi(4)) / (2. * PI * PI)
                            + b * b * (h + a * a) * (3. - u.powi(4)) / 9.;
                        d / h
                    }
                    Bowl | Sphere => {
                        let m = if to == Bowl { 1. } else { 2. };
                        let s = a * a / h;
                        let r = (1. - s) / PI + s * (2. / (m * PI)).sqrt();
                        let half = 1. / (PI * r);
                        r * r / 2. + half * half / 3. - m * (r * s).powi(3) / (12. * half)
                    }
                    Ball => {
                        // Homogenize the quartic at tan θ = a/b, including b = 0.
                        let p = b * b + PI * a * a;
                        let q = b * b / (2. * PI * PI) + a * a / (3. * PI);
                        (p * q + h * h / 3.) / (p * h)
                    }
                    _ => unreachable!(),
                };
                // At 45° longitude a single mark per ring gives the exact
                // angular mean of squared distance from the tipping axis.
                let frame = Frame::new(Cylinder, to, t).unwrap();
                let mut measured = 0.;
                for k in 0..512 {
                    let v = (f64::from(k) + 0.5) / 512.;
                    let [_, y, z] = frame.place([0.625, v, 1.]);
                    measured += ((y - frame.center).powi(2) + z * z) / 512.;
                }
                assert!((measured - moment).abs() < 1e-5, "{to:?} at {t}");
                if to == Ball {
                    let actual = frame.transverse(t);
                    let dt = 1. / (1. + u * u); // common factor cancels
                    duration += dt / moment;
                    work += dt * actual / moment.powi(2);
                    inverse += dt / actual;
                }
            }
        }
        let ratio = work * inverse / duration.powi(2);
        assert!(1. < ratio && ratio <= 16. / 15.);
    }

    #[test]
    fn rational_turn_at_equal_accuracy_uses_fewer_moment_samples() {
        // Positive nodes and weights of the 16-point Gauss–Legendre rule.
        let nodes = [
            (0.095_012_509_837_637_44, 0.189_450_610_455_068_5),
            (0.281_603_550_779_258_9, 0.182_603_415_044_923_6),
            (0.458_016_777_657_227_4, 0.169_156_519_395_002_54),
            (0.617_876_244_402_643_8, 0.149_595_988_816_576_74),
            (0.755_404_408_355_003, 0.124_628_971_255_533_87),
            (0.865_631_202_387_831_8, 0.095_158_511_682_492_78),
            (0.944_575_023_073_232_6, 0.062_253_523_938_647_894),
            (0.989_400_934_991_649_9, 0.027_152_459_411_754_096),
        ];
        for to in [Disk, Bowl, Sphere, Ball] {
            let m: f64 = if to == Bowl { 1. } else { 2. };
            let r1 = (2. * CYLINDER / m).sqrt();
            let sqrt_pi = PI.sqrt();
            let read = |t| Frame::new(Cylinder, to, t).unwrap().transverse(t).recip();
            let density = |u: f64| {
                let v = u * u;
                match to {
                    Disk => {
                        let b = ((1. - u) * (1. + u)).powi(2);
                        let den = (1. + v * v) / (2. * PI * PI)
                            + b * (b + 2. * v / PI) * (3. - v * v) / 9.;
                        (1. + v) / (FRAC_PI_2 * sqrt_pi * den)
                    }
                    Bowl | Sphere => {
                        let s = 4. * v / (1. + v).powi(2);
                        let r = CYLINDER + (r1 - CYLINDER) * s;
                        let h = CYLINDER / r;
                        let j = r * r / 2. + h * h / 3. - m * (r * s).powi(3) / (12. * h);
                        2. / (FRAC_PI_2 * (1. + v) * j)
                    }
                    Ball => read(u), // Still includes the changing shell factor.
                    _ => unreachable!(),
                }
            };
            let split = |t: f64| {
                let (u, tail) = match to {
                    Disk => {
                        let (s, c) = if t <= 0.5 {
                            (FRAC_PI_2 * t).sin_cos()
                        } else {
                            let (c, s) = (FRAC_PI_2 * (1. - t)).sin_cos();
                            (s, c)
                        };
                        let z = sqrt_pi * s;
                        let u = 2. * z / (c + c.hypot(2. * z));
                        let tail = if t <= 0.5 {
                            1. - u
                        } else {
                            c * u / (z * (1. + u))
                        };
                        (u, tail)
                    }
                    Bowl | Sphere if t > 0.5 => {
                        let w = (0.5 * FRAC_PI_2 * (1. - t)).tan();
                        ((1. - w) / (1. + w), 2. * w / (1. + w))
                    }
                    Bowl | Sphere => {
                        let u = (0.5 * FRAC_PI_2 * t).tan();
                        (u, 1. - u)
                    }
                    Ball => (t, 1. - t),
                    _ => unreachable!(),
                };
                let integrate = |a: f64, width: f64| {
                    let mid = a + width / 2.;
                    let half = width / 2.;
                    half * nodes
                        .iter()
                        .map(|&(x, w)| w * (density(mid - half * x) + density(mid + half * x)))
                        .sum::<f64>()
                };
                [integrate(0., u), integrate(1. - tail, tail)]
            };
            let simpson = |a: f64, b: f64, n: u32| {
                let step = (b - a) / f64::from(n);
                let inner = (1..n)
                    .map(|i| {
                        let weight = if i % 2 == 0 { 2. } else { 4. };
                        weight * read(a + f64::from(i) * step)
                    })
                    .sum::<f64>();
                step * (read(a) + inner + read(b)) / 3.
            };
            let correction = |t, [p, q]: [f64; 2]| FRAC_PI_2 * (t * q - (1. - t) * p) / (p + q);
            let mut max_error: f64 = 0.;
            let mut old_max_error: f64 = 0.;
            for t in (0..=64).map(|i| f64::from(i) / 64.).chain(
                [10, 30, 52]
                    .into_iter()
                    .flat_map(|i| [2f64.powi(-i), 1. - 2f64.powi(-i)]),
            ) {
                let reference_split = [simpson(0., t, 4096), simpson(t, 1., 4096)];
                let reference = correction(t, reference_split);
                let split = split(t);
                let p = correction(t, split);
                let old = correction(t, [simpson(0., t, 64), simpson(t, 1., 64)]);
                assert!(read(t) > 0.);
                let error = (p - reference).abs();
                assert!(error < 2e-11, "{to:?} at {t}: {p} vs {reference}");
                let end = t.min(1. - t);
                if end > 0. && end < 0.001 {
                    let i = usize::from(t > 0.5);
                    let ratio = split[i] / reference_split[i];
                    assert!((ratio - 1.).abs() < 5e-13, "{to:?} at {t}");
                }
                max_error = max_error.max(error);
                old_max_error = old_max_error.max((old - reference).abs());
            }
            assert!(max_error < old_max_error, "{to:?}");
        }
    }

    #[test]
    fn rational_turn_splits_the_uncertain_bill_at_the_reciprocal_midpoint() {
        // Price 1 for a quarter of the time and 3 for the rest. Split
        // the turn at this early boundary; the multiplier may swap.
        let ratio = |part: f64, m: f64, n: f64| {
            let cost = |p: f64| m * p.powi(2) / 0.25 + 3. * n * (1. - p).powi(2) / 0.75;
            cost(part) / cost(n / (m + n))
        };
        for i in 0..=32 {
            let part = f64::from(i) / 32.;
            let worst = ratio(part, 3., 5.).max(ratio(part, 5., 3.));
            if part == 0.5 {
                assert!((worst - 16. / 15.).abs() < 1e-14);
            } else {
                assert!(worst > 16. / 15.);
            }
        }
    }

    #[test]
    fn ball_sine_bounds_both_integrals_over_the_entire_bend() {
        // Nonnegative intervals in units of 10^-12. Each bound covers
        // an entire time cell, including both ends; no libm estimates.
        const U: u128 = 1_000_000_000_000;
        const N: u128 = 10_000;
        type Pair = [u128; 2];
        let add = |[a, b]: Pair, [c, d]: Pair| [a + c, b + d];
        let mul = |[a, b]: Pair, [c, d]: Pair| [a * c / U, (b * d).div_ceil(U)];
        let div = |[a, b]: Pair, [c, d]: Pair| [a * U / d, (b * U).div_ceil(c)];
        let square = |x| mul(x, x);
        let complement = |[a, b]: Pair| [U.saturating_sub(b), U - a];
        let one = [U; 2];
        let pi = [3_141_592_653_589, 3_141_592_653_590];
        let a = div([U / 2; 2], square(pi));
        let b = div(one, mul([3 * U; 2], pi));
        let end = div([2 * U / 5; 2], pi);
        for cylinder in [false, true] {
            let third = div(one, [3 * U; 2]);
            let start = if cylinder { add(a, third) } else { a };
            let (mut work, mut even, mut inverse) = (0, 0, 0);
            for i in 0..N {
                let t = [i * U / N, (i + 1) * U / N];
                let x = mul(pi, t.map(|v| v / 2));
                let sinc = (1..=9).rev().fold([0, U], |tail, k| {
                    let denom = 2 * k * (2 * k + 1) * U;
                    complement(div(mul(square(x), tail), [denom; 2]))
                });
                let s = square(mul(x, sinc));
                let c = complement(s);
                let h = complement(t);
                let h3 = mul(square(h), h);
                let extra = div(mul(h3, add(one, h)), add(add(one, h), square(h)));
                let fill = mul([3 * U / 5; 2], add(one, extra));
                let radial = add(mul(a, c), mul(b, s));
                let axial = if cylinder {
                    div(third, add(one, mul(pi.map(|p| p - U), s)))
                } else {
                    mul(b, s)
                };
                let j = mul(fill, add(radial, axial));
                let speed = div(add(mul(end, c), mul(start, s)), add(end, start));
                work += 4 * mul(j, square(speed))[1];
                even += j[0];
                inverse += div(one, j)[1];
            }
            assert!(10 * work < 9 * even);
            assert!(100 * work * inverse < 101 * (N * U).pow(2));
        }
    }

    #[test]
    fn ball_sine_retraces_the_placed_layers() {
        use super::super::direct;
        const N: u32 = 256;
        let area = (1. + 1. / 3_f64.sqrt()) / 2.;
        for chart in [Chart::Circle, Cylinder] {
            let start = CYLINDER.powi(2) / 2. + if chart == Cylinder { 1. / 3. } else { 0. };
            let end = 2. / (5. * PI);
            let d = (end - start) / (end + start);
            let turn = |t: f64, d: f64| t + d * (PI * t).sin() / PI;
            for reverse in [false, true] {
                let (from, to, slope) = if reverse {
                    (Ball, chart, -d)
                } else {
                    (chart, Ball, d)
                };
                let route = from.route(to);
                let (mut work, mut even, mut inverse) = (0., 0., 0.);
                for i in 0..=N {
                    let t = f64::from(i) / f64::from(N);
                    let u = if reverse { 1. - t } else { t };
                    let angle = turn(t, slope);
                    if i == 0 || i == N {
                        assert_eq!(angle, t);
                    }
                    assert!((angle + turn(1. - t, -slope) - 1.).abs() < 1e-14);
                    let (frame, _) = direct::Frame::sweep(&route, t, false).unwrap();
                    // One longitude and latitude give the exact angular
                    // second moments. Sample depth independently.
                    let center = CYLINDER + (SPHERE - CYLINDER) * u;
                    let mut j = 0.;
                    for k in 0..64 {
                        let label = [0.625, area, (f64::from(k) + 0.5) / 64.];
                        let [_, y, z] = frame.place(label).unwrap();
                        j += ((y - center).powi(2) + z * z) / 64.;
                    }
                    let speed = f64::from(N)
                        * (turn(t + 0.5 / f64::from(N), slope)
                            - turn(t - 0.5 / f64::from(N), slope));
                    let weight = if i == 0 || i == N { 0.5 } else { 1. };
                    work += weight * j * speed * speed;
                    even += weight * j;
                    inverse += weight / j;
                }
                let ratio = work * inverse / f64::from(N).powi(2);
                assert!(work < 0.9 * even && 1. < ratio && ratio < 1.01);
            }
        }
    }

    #[test]
    fn rings_stay_closed_and_ordered_until_their_rims_agree() {
        for to in [Disk, Bowl, Sphere, Ball] {
            let bounds = bounds(Cylinder, to);
            for i in 0..=64 {
                let t = i as f64 / 64.;
                let frame = Frame::new(Cylinder, to, t).unwrap();
                for w in [0., 0.25, 1.] {
                    let mut last = None;
                    for v in [0., 0.001, 0.25, 0.5, 0.75, 0.999, 1.] {
                        let at = |u| frame.place([u, v, w]);
                        let axis = |u| {
                            let (a, b) = (at(u), at(u + 0.5));
                            from_fn(|j| (a[j] + b[j]) / 2.)
                        };
                        assert!(distance(at(0.), at(1.)) < 1e-14);
                        assert!(distance(axis(0.), axis(0.31)) < 1e-14);
                        let collapsed = i == 64
                            && (v == 0.
                                || (matches!(to, Sphere | Ball) && v == 1.)
                                || (to == Ball && w == 0.));
                        assert_eq!(distance(at(0.), at(0.5)) < 1e-13, collapsed);
                        // The rotating axis is still ordered in z until
                        // the final quarter turn points it along y.
                        let z = axis(0.)[2];
                        if i < 64
                            && let Some(prev) = last
                        {
                            assert!(z > prev);
                        }
                        last = Some(z);
                        for u in [0., 0.25, 0.38, 0.5, 0.75] {
                            let point = at(u);
                            for j in 0..3 {
                                assert!((bounds[j]..=bounds[j + 3]).contains(&point[j]));
                            }
                            if i == 0 || i == 64 {
                                let chart = if i == 0 { Cylinder } else { to };
                                let expected = chart.place(&[u, v, w]).unwrap();
                                assert!(distance(point, expected) < 1e-12, "{to:?} at {u},{v},{w}");
                            }
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn opening_rims_and_layers_do_not_jump() {
        for to in [Disk, Bowl, Sphere, Ball] {
            for v in [0., 1e-12, 0.2, 0.5, 0.8, 1. - 1e-12, 1.] {
                for w in [0., 1e-12, 1.] {
                    let shares = [0.31, v, w];
                    let mut point = to.place(&shares).unwrap();
                    for i in 1..=512 {
                        let t = 1. - i as f64 / 512.;
                        let next = Frame::new(Cylinder, to, t).unwrap().place(shares);
                        assert!(distance(point, next) < 0.02, "{to:?} {v} {w} at {t}");
                        point = next;
                    }
                }
            }
        }
    }

    #[test]
    fn labelled_patches_keep_equal_area_or_positive_uniform_volume() {
        // Differentiate actual positions, including the moving basis, not
        // the generating radii. A fold reverses the volume determinant.
        for to in [Disk, Bowl, Sphere, Ball] {
            let mut previous = -1.;
            for i in 0..=32 {
                let t = i as f64 / 32.;
                let frame = Frame::new(Cylinder, to, t).unwrap();
                let mut volume = None;
                for p in [[0.1, 0.04, 0.2], [0.62, 0.44, 0.8], [0.92, 0.9, 0.5]] {
                    let derivative = |j: usize| -> Point {
                        let mut a = p;
                        let mut b = p;
                        let h = 1e-6;
                        a[j] += h;
                        b[j] -= h;
                        let (a, b) = (frame.place(a), frame.place(b));
                        from_fn(|k| (a[k] - b[k]) / (2. * h))
                    };
                    let [x, y, z] = derivative(0);
                    let [a, b, c] = derivative(1);
                    let cross = [y * c - z * b, z * a - x * c, x * b - y * a];
                    if to == Ball {
                        let [d, e, f] = derivative(2);
                        let det = cross[0] * d + cross[1] * e + cross[2] * f;
                        assert_eq!(det > 0., i > 0);
                        assert!((det - *volume.get_or_insert(det)).abs() < 1e-8);
                    } else {
                        assert!((distance(cross, [0.; 3]) - 4.).abs() < 1e-8);
                    }
                }
                if let Some(total) = volume {
                    assert!(total > previous);
                    previous = total;
                    if i == 32 {
                        assert!((total - 4. * PI * SPHERE.powi(3) / 3.).abs() < 1e-8);
                    }
                }
            }
        }
    }
}
