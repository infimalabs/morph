//! Spread a circle at every longitude. The second share selects a parallel
//! of a growing band, even when the entire band is just one circle.
//!
//! With uniform shares the cap skin has area 4. Restricting its second
//! share to width k and scaling by f gives area 4 k f². Filling from
//! relative radius h = 1 − c t to 1 at curvature c/R integrates that area
//! against squared relative radius: volume 4 k f³ R t (1+h+h²)/3.
//! Thus each frame has uniform density, not necessarily the same measure.
//!
//! Why the opening disk keeps one plane, and when a turning band need
//! not: docs/math/bend-motions.md, “Can each circle choose its own turn?”

use core::f64::consts::{FRAC_1_PI, FRAC_1_SQRT_2, FRAC_2_SQRT_PI, FRAC_PI_2, FRAC_PI_4};
use morph::experimental::bend::{Bend, Chart, Form, Prepared};

const R: f64 = FRAC_2_SQRT_PI / 2.0;

fn angle(chart: Chart) -> f64 {
    match chart {
        Chart::Disk => 0.0,
        Chart::Bowl => FRAC_PI_4,
        Chart::Sphere | Chart::Ball => FRAC_PI_2,
        _ => unreachable!(),
    }
}

/// One moving band or cap, prepared for the entire deal.
pub struct Frame {
    cap: Prepared,
    band: Option<Band>,
    shift: f64,
}

struct Band {
    start: f64,
    width: f64,
    scale: f64,
    middle: f64,
    sin: f64,
    cos: f64,
}

impl Frame {
    /// Canonical pairs in order Circle, Disk, Bowl, Sphere, Ball.
    pub fn new(from: Chart, to: Chart, t: f64) -> Option<Self> {
        use Chart::*;
        if !matches!(
            (from, to),
            (Circle, Disk | Bowl | Sphere | Ball)
                | (Disk, Bowl | Sphere | Ball)
                | (Bowl, Sphere | Ball)
                | (Sphere, Ball)
        ) || !(0.0..=1.0).contains(&t)
        {
            return None;
        }
        let fill = if to == Ball { t } else { 0.0 };
        let end = R * angle(to).sin();
        if from == Circle {
            // In the final cap, start at the widest parallel m. Scale the
            // whole cap by f and expand the interval of area shares about m.
            // With s = sin(πt/2), this adds (cos(πt/2)/π)² to every squared
            // radius of the s-scaled cap. Disk radius² is linear in v;
            // on the curved caps it is quadratic about m, hence width s/f.
            let (sin, cos) = (FRAC_PI_2 * t).sin_cos();
            let (m, radius) = match to {
                Disk => (1.0, 2.0 * R),
                Bowl => (1.0, 2.0 * R * FRAC_1_SQRT_2),
                _ => (0.5, R),
            };
            let a = FRAC_1_PI * cos / radius;
            let scale = sin.hypot(a);
            let k = sin / scale;
            let width = if to == Disk { k * k } else { k };
            // Rationalize m(1-width) at the closing inner rim.
            let gap = (a / scale).powi(2);
            let start = if to == Disk { gap } else { m * gap / (1.0 + k) };
            let band = Band {
                start,
                width,
                scale,
                middle: end * (2.0 * start + width),
                sin,
                cos,
            };
            return Some(Self {
                cap: Form::of(to).bent(Bend::Fill, fill).prepare()?,
                band: Some(band),
                shift: FRAC_1_PI + t * (end - FRAC_1_PI),
            });
        }

        // A linear cap amount would send the last rim to its pole at
        // infinite speed. Advance its angle instead, keeping the fill law.
        let first = angle(from);
        // When filling, a linear angle overfills the solid near arrival:
        // the factor 1/c grows quadratically away from the ball, while
        // the missing core h³ only grows cubically. Instead leave angle
        // Δ(1−t)² to go, so c' ≤ 2Δ²(1−t)³. From the volume above,
        // V'/(4R) = (1−tc)² − c' t²(1−2tc/3)
        //         ≥ (1−t)²(1−2Δ²·4/27) > 0 for t < 1, Δ ≤ π/2.
        let progress = if to == Ball { t * (2.0 - t) } else { t };
        let c = (first + progress * (angle(to) - first)).sin();
        let cap = Form::of(from)
            .bent(Bend::Cap, c)
            .bent(Bend::Fill, fill)
            .prepare()?;
        // Translate the centroid uniformly. Shell radii have density ∝ r²
        // on [h,1]; their mean inward depth times the mean normal component
        // (1-c²) is the shift of the solid relative to its skin.
        let h = 1.0 - c * fill;
        let depth = R * fill * (1.0 + 2.0 * h + 3.0 * h * h) / (4.0 * (1.0 + h + h * h));
        let begin = R * first.sin();
        let shift = begin + t * (end - begin) - R * c - (1.0 - c * c) * depth;
        Some(Self {
            cap,
            band: None,
            shift,
        })
    }

    pub(super) fn measure(&self) -> (usize, f64) {
        let rank = self.cap.reads();
        let scale = self
            .band
            .as_ref()
            .map_or(1., |b| b.width * b.scale.powi(rank as i32));
        (rank, scale * self.cap.measure().unwrap())
    }

    /// Place valid shares. An affine restriction of the second share keeps
    /// area uniform within the band; only a ball also reads a volume share.
    pub fn place(&self, mut shares: [f64; 3]) -> [f64; 3] {
        let Some(b) = &self.band else {
            let [x, y, z] = self.cap.lay(&shares).unwrap().0;
            return [x, y + self.shift, z];
        };
        shares[1] = (b.start + b.width * shares[1]).min(1.0);
        let [x, y, z] = self.cap.lay(&shares).unwrap().0;
        let y = y - b.middle;
        [
            b.scale * x,
            self.shift + b.scale * (b.sin * y - b.cos * z),
            b.scale * (b.cos * y + b.sin * z),
        ]
    }
}

/// Fixed box for a whole canonical sweep, in `Route::bounds` order.
pub fn bounds(from: Chart, to: Chart) -> [f64; 6] {
    if from != Chart::Circle {
        let mut bounds = from.route(to).bounds();
        // The cap stays inside the endpoint box before translation: filling
        // moves inward by at most R, and even y/R ≤ 2c + max(0,1-2c²) ≤ 2.
        // The concave sine sits above its chord by at most Δangle²/8.
        // For a ball finish, advancing the angle early adds (1−c₀)t(1−t)
        // above the chord in t. The inward shift in units of R costs at
        // most t(1−c²)/2 ≤ (1−c₀)t(1−t), since c ≥ c₀ + t(1−c₀).
        // Together these fit the original (1−c₀²)/2 allowance.
        let span = angle(to) - angle(from);
        let fill = if to == Chart::Ball { 0.5 } else { 0.0 };
        bounds[1] -= R * (span * span / 8.0 + fill * angle(from).cos().powi(2));
        return bounds;
    }
    // About the moving center, squared length is (cos/π)² plus sin²
    // times its final value. The farthest point is on the final rim.
    let end = R * angle(to).sin();
    let extent = (4.0 * R * R - 3.0 * end * end).sqrt();
    let height = if to == Chart::Disk {
        // The tilted disk contributes at most 2R sin cos to height.
        R.hypot(FRAC_1_PI)
    } else {
        extent
    };
    [
        -extent,
        end.min(FRAC_1_PI) - height,
        -extent,
        extent,
        end.max(FRAC_1_PI) + height,
        extent,
    ]
}

#[cfg(test)]
mod tests {
    use super::*;
    use Chart::*;
    use core::f64::consts::PI;

    const CHARTS: [Chart; 5] = [Circle, Disk, Bowl, Sphere, Ball];

    fn distance(a: [f64; 3], b: [f64; 3]) -> f64 {
        (a[0] - b[0]).hypot(a[1] - b[1]).hypot(a[2] - b[2])
    }

    #[test]
    fn finite_deal_can_reverse_the_preferred_turn() {
        // Each tuple is (longitude share, disk share, weight).
        let totals = |dots: &[(f64, f64, f64)]| {
            dots.iter().fold((0., 0.), |(a, b), &(u, v, w)| {
                let arm = w * (2. * PI * u).cos().powi(2);
                (a + arm, b + 4. * PI * v * arm)
            })
        };
        // Measure full 3D displacements. Change only the shared tilt,
        // not the original shape clock or any label.
        let sweep = |dots: &[(f64, f64, f64)], p: f64, reverse: bool| {
            const STEPS: u32 = 2048;
            let frame = |i| {
                let t = f64::from(i) / f64::from(STEPS);
                let t = if reverse { 1. - t } else { t };
                let mut f = Frame::new(Circle, Disk, t).unwrap();
                let band = f.band.as_mut().unwrap();
                // p scales the tangent of the angle travelled from departure.
                if reverse {
                    band.cos *= p;
                } else {
                    band.sin *= p;
                }
                let len = band.cos.hypot(band.sin);
                band.cos /= len;
                band.sin /= len;
                f
            };
            let mut sum = 0.;
            let (from, to) = if reverse {
                (Disk, Circle)
            } else {
                (Circle, Disk)
            };
            let mut last = frame(0);
            for i in 1..=STEPS {
                let next = frame(i);
                for &(u, v, w) in dots {
                    let label = [u, v, 0.];
                    let a = last.place(label);
                    let b = next.place(label);
                    if i == 1 {
                        assert!(distance(a, from.place(&label).unwrap()) < 1e-12);
                    }
                    if i == STEPS {
                        assert!(distance(b, to.place(&label).unwrap()) < 1e-12);
                    }
                    sum += w * distance(a, b).powi(2);
                }
                last = next;
            }
            sum * f64::from(STEPS)
        };
        let energy = |dots: &[(f64, f64, f64)], p| sweep(dots, p, false);

        let low = (2. * PI).sqrt();
        for (v, low_wins) in [(0., false), (0.5, true)] {
            let dots = [(0.5, v, 1.), (1. / 6., 0.5 - v, 1.)];
            let (a, b) = totals(&dots[..1]);
            let (c, d) = totals(&dots[1..]);
            let fit = ((b + d) / (a + c)).sqrt();
            let best = energy(&dots, fit);
            let even = energy(&dots, 1.);
            let uniform = energy(&dots, low);
            assert_eq!(uniform < even, low_wins);
            for (p, measured) in [(1., even), (low, uniform)] {
                let penalty = (a + c) * (p - fit).powi(2) / (8. * p);
                assert!(best < measured);
                assert!((measured - best - penalty).abs() < 2e-6);
            }
        }

        // A tie on one ring, a label on the axis and a collapsing radius.
        for dot in [(0., 0.5 / low, 1.), (0.25, 1., 1.)] {
            assert!((energy(&[dot], low) - energy(&[dot], 1.)).abs() < 2e-6);
        }
        let center = [(0., 0., 2.)];
        let saving = energy(&center, 1.) - energy(&center, 0.25);
        assert!((saving - 2. * 0.75 / 8.).abs() < 2e-6);

        // Opposing changes in radius. Score each label, not just the sum.
        let ring = 0.25 / PI;
        let inner = (0., 0., 1.);
        let outer = (0.5, 3. * ring, 1.);
        let best_outer = 3_f64.sqrt();
        for reverse in [false, true] {
            let cost = |dot, p: f64| sweep(&[dot], if reverse { p.recip() } else { p }, reverse);
            let pair = |p| [cost(inner, p), cost(outer, p)];
            let even = pair(1.);
            let fit = pair(best_outer);
            let uniform = pair(low);
            let constant = (0., ring, 1.);
            let steady = cost(constant, 1.);
            let slow = pair(0.5);
            let cases = [
                (0.5, slow),
                (1.5, pair(1.5)),
                (best_outer, fit),
                (low, uniform),
            ];
            for (p, [i, o]) in cases {
                let di = i - even[0];
                let du = o - even[1];
                assert!((di - (p - 1.) / 8.).abs() < 2e-6);
                assert!((du - (p + 3. / p - 4.) / 8.).abs() < 2e-6);
                assert!(2. * di + du > 0.);
                assert!(cost(constant, p) > steady);
            }
            assert!(fit[0] < uniform[0] && fit[1] < uniform[1]);
            assert!(fit[1] < even[1]);
            assert!(cost(inner, 0.25) < slow[0]);
            let axis = (0.25, 1., 1.);
            assert!((cost(axis, low) - cost(axis, 1.)).abs() < 2e-6);
        }
    }

    #[test]
    fn chart_limits_and_closed_longitudes_stay_in_one_box() {
        for (i, &from) in CHARTS.iter().enumerate() {
            for &to in &CHARTS[i + 1..] {
                let box_ = bounds(from, to);
                for t in [0.0, 1e-6, 0.125, 0.5, 0.875, 1.0 - 1e-6, 1.0] {
                    let frame = Frame::new(from, to, t).unwrap();
                    for v in [0.0, 0.1, 0.5, 0.9, 1.0] {
                        for w in [0.0, 0.4, 1.0] {
                            let seam = frame.place([0.0, v, w]);
                            for u in [0.0, 1e-10, 0.25, 0.5, 0.75, 1.0 - 1e-10, 1.0] {
                                let shares = [u, v, w];
                                let p = frame.place(shares);
                                for j in 0..3 {
                                    assert!(p[j] >= box_[j] - 1e-12 && p[j] <= box_[j + 3] + 1e-12);
                                }
                                assert!(distance(p, seam) <= 8.0 * u.min(1.0 - u) + 1e-12);
                                let dt = t.min(1.0 - t);
                                if dt < 1e-5 {
                                    let chart = if t < 0.5 { from } else { to };
                                    let rest = chart.place(&shares).unwrap();
                                    assert!(distance(p, rest) < 6.0 * dt + 1e-12);
                                }
                                if from == Sphere {
                                    assert_eq!(p, Bend::Fill.place(&shares, t).unwrap());
                                }
                            }
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn the_whole_circle_opens_and_opposite_longitudes_stay_opposite() {
        for to in [Disk, Bowl, Sphere, Ball] {
            let c = angle(to).sin();
            for t in [0.0, 0.125, 0.5, 0.75] {
                let frame = Frame::new(Circle, to, t).unwrap();
                let (s, d) = (FRAC_PI_2 * t).sin_cos();
                let cy = (1.0 - t) / PI + t * R * c;
                for v in [0.0, 0.25, 0.5, 1.0] {
                    let height = 2.0 * R * s * c * (v - 0.5);
                    let radius2 = (d / PI).powi(2) + (2.0 * R * s).powi(2) * v * (1.0 - c * c * v);
                    let center = [0.0, cy + s * height, d * height];
                    for u in [0.0, 0.125, 0.25, 0.375] {
                        let a = frame.place([u, v, 1.0]);
                        let b = frame.place([u + 0.5, v, 1.0]);
                        let mid = core::array::from_fn(|j| (a[j] + b[j]) / 2.0);
                        assert!(distance(center, mid) < 1e-12);
                        assert!((distance(a, center).powi(2) - radius2).abs() < 1e-12);
                        assert!(((a[1] - cy) * s + a[2] * d - height).abs() < 1e-12);
                    }
                }
            }
        }
    }

    fn density(p: [f64; 3], volume: bool, place: impl Fn([f64; 3]) -> [f64; 3]) -> f64 {
        let derivative = |i: usize| -> [f64; 3] {
            let mut q = p;
            let h = 1e-5;
            q[i] += h;
            let a = place(q);
            q[i] -= 2. * h;
            let b = place(q);
            core::array::from_fn(|j| (a[j] - b[j]) / (2. * h))
        };
        let [x, y, z] = derivative(0);
        let [a, b, c] = derivative(1);
        let [l, m, n] = [y * c - z * b, z * a - x * c, x * b - y * a];
        if volume {
            let [i, j, k] = derivative(2);
            (l * i + m * j + n * k).abs()
        } else {
            l.hypot(m).hypot(n)
        }
    }

    #[test]
    fn turning_normals_need_matching_center_motion_for_uniform_area() {
        for speed in [1., 0.5] {
            let sheet = |[phi, v, _]: [f64; 3]| {
                let (s, c) = phi.sin_cos();
                [c * v.cos(), speed * v + s, -c * v.sin()]
            };
            for phi in [0., FRAC_PI_4, FRAC_PI_2] {
                let area = density([phi, 0.5, 0.], false, sheet);
                let expected = phi.cos().hypot(speed * phi.sin());
                assert!((area - expected).abs() < 1e-8);
            }
        }
    }

    #[test]
    fn turning_each_ring_separately_saves_motion_but_loses_uniform_area() {
        let q = (2. * PI).sqrt();
        let positions = |t: f64, u, v| {
            let frame = Frame::new(Circle, Disk, t).unwrap();
            let even @ [x, y, z] = frame.place([u, v, 0.]);
            let theta = FRAC_PI_2 * t;
            let (s, c) = theta.sin_cos();
            let tip = |b: f64| {
                let (sin, cos) = (theta - (b * s).atan2(c)).sin_cos();
                let h = y - frame.shift;
                [x, frame.shift + cos * h - sin * z, sin * h + cos * z]
            };
            [even, tip(q), tip((4. * PI * v).sqrt())]
        };

        // Antipodes with cos² φ = 1/2 integrate longitude. These two
        // weighted rings integrate 1, √v and v, hence all three actions.
        let steps = 512;
        let mut cost = [0.; 3];
        for (v, weight) in [(0., 1. / 9.), (9. / 16., 8. / 9.)] {
            let scale = weight * f64::from(steps) / 2.;
            for u in [0.125, 0.625] {
                let mut last = positions(0., u, v);
                for i in 1..=steps {
                    let next = positions(f64::from(i) / f64::from(steps), u, v);
                    for j in 0..3 {
                        cost[j] += scale * distance(last[j], next[j]).powi(2);
                    }
                    last = next;
                }
                for end in last {
                    assert!(distance(end, Disk.place(&[u, v, 0.]).unwrap()) < 1e-12);
                }
            }
        }
        let base = FRAC_1_PI.powi(2) + (1. + q * q - 8. * PI.sqrt() / 3.) / 8.;
        let turns = [(1. + q * q) / 16., q / 8., PI.sqrt() / 6.];
        for (paid, turn) in cost.into_iter().zip(turns) {
            assert!((paid - base - turn).abs() < 1e-5);
        }

        // At A = B only the independent tilt changes area with longitude.
        let area = |u, j: usize| {
            density([u, 1. / (4. * PI), 0.], false, |[u, v, _]| {
                positions(0.5, u, v)[j]
            })
        };
        for (j, ratio) in [1., 1., 2_f64.sqrt()].into_iter().enumerate() {
            assert!((area(0.5, j) / area(0.25, j) - ratio).abs() < 1e-8);
        }
    }

    #[test]
    fn area_and_volume_per_share_are_uniform_but_grow_with_rank() {
        for (i, &from) in CHARTS.iter().enumerate() {
            for &to in &CHARTS[i + 1..] {
                for t in [0.125, 0.5, 0.875] {
                    let frame = Frame::new(from, to, t).unwrap();
                    let (s, d) = (FRAC_PI_2 * t).sin_cos();
                    let expected = if from == Circle {
                        // For radius² H and axial height z, divide the surface
                        // of revolution into bands of area π√(H′²+4Hz′²).
                        let b = 2.0 * R * s;
                        let area = PI * b * b.hypot(2.0 * d * angle(to).sin() / PI);
                        if to == Ball {
                            let outer = (d / PI).hypot(b / 2.0);
                            area * outer * (1.0 - (1.0 - t).powi(3)) / 3.0
                        } else {
                            area
                        }
                    } else if to == Ball {
                        let c = ((FRAC_PI_2 - angle(from)) * (1.0 - t).powi(2)).cos();
                        4.0 * R * (1.0 - (1.0 - t * c).powi(3)) / (3.0 * c)
                    } else {
                        4.0
                    };
                    for p in [[0.1, 0.2, 0.3], [0.37, 0.6, 0.85], [0.8, 0.9, 0.1]] {
                        let jacobian = density(p, to == Ball, |q| frame.place(q));
                        assert!((jacobian / expected - 1.0).abs() < 1e-7);
                    }
                }
            }
        }
    }

    #[test]
    fn filling_caps_never_have_to_shed_volume_to_reach_the_ball() {
        for from in [Disk, Bowl] {
            let mut previous = 0.0;
            let mut linear_peak = 0.0_f64;
            for step in 1..=128 {
                let t = step as f64 / 128.0;
                let frame = Frame::new(from, Ball, t).unwrap();
                // Read the shell thickness and cap height from the points,
                // independent of the angle clock and the centroid shift.
                let y = |v, w| frame.place([0.5, v, w])[1];
                let depth = y(0.0, 0.0) - y(0.0, 1.0);
                let height = y(1.0, 1.0) - y(0.0, 1.0);
                let h = 1.0 - depth * height / (2.0 * R * R);
                let volume = 4.0 * depth * (1.0 + h + h * h) / 3.0;
                assert!(volume > previous);
                previous = volume;

                let c = ((1.0 - t) * angle(from) + t * FRAC_PI_2).sin();
                let linear = 4.0 * R * (1.0 - (1.0 - t * c).powi(3)) / (3.0 * c);
                linear_peak = linear_peak.max(linear);
            }
            assert!((previous - 4.0 * PI * R.powi(3) / 3.0).abs() < 1e-12);
            assert!(linear_peak > previous);
        }
    }

    #[test]
    fn rim_clock_removes_the_last_pole_burst() {
        let rim = [0.25, 1.0, 1.0];
        let pole = Sphere.place(&rim).unwrap();
        for dt in [1e-3, 1e-5, 1e-7] {
            let linear = Bend::Cap.place(&rim, 1.0 - dt).unwrap();
            let timed = Frame::new(Disk, Sphere, 1.0 - dt).unwrap().place(rim);
            assert!(distance(linear, pole) > dt.sqrt());
            assert!(distance(timed, pole) < 2.0 * dt);
        }
    }

    #[test]
    fn sampled_turn_through_the_half_open_disk() {
        use morph::experimental::arc::Alignment;

        let frame = Frame::new(Circle, Disk, 0.5).unwrap();
        let center = FRAC_1_PI / 2.;
        // Exact uniform-share averages of sqrt(1+x²) and x sqrt(1+x²),
        // x = sqrt(4πv). Rotate back by the frame's existing eighth turn.
        let l = (4. * PI).sqrt();
        let h = l.hypot(1.);
        let a = 2. * (h.powi(3) - 1.) / (3. * l * l);
        let b = (l * h * (1. + 2. * l * l) - l.asinh()) / (4. * l * l);
        let correction = |x: f64, y: f64| {
            let norm = 2_f64.sqrt() * x.hypot(y);
            [(x + y) / norm, (y - x) / norm]
        };
        let jump = |[x, y, z]: [f64; 3], [a, b, d]: [f64; 3], [c, s]: [f64; 2]| {
            (x - a).powi(2) + (c * y - s * z - b).powi(2) + (s * y + c * z - d).powi(2)
        };
        let axes = [[1., 0.], [-1., 0.], [0., 1.], [0., -1.]];
        let low = correction(1., (2. * PI).sqrt());
        let best = [correction(a, b), correction(3. * a, b)];
        let turns = [axes[0], axes[1], axes[2], axes[3], low, best[0], best[1]];
        let mut legs = [Alignment::default(); 2];
        let mut jumps = [[0.; 7]; 2];
        // v = t² removes the square-root endpoint from the quadrature.
        let steps = 2048;
        for i in 0..steps {
            let t = (f64::from(i) + 0.5) / f64::from(steps);
            let mass = 2. * t / (4. * f64::from(steps));
            for u in [0., 0.25, 0.5, 0.75] {
                let shares = [u, t * t, 0.];
                let [x, y, z] = frame.place(shares);
                let r = center - y;
                for (i, end) in [Circle, Disk].into_iter().enumerate() {
                    let [a, b, d] = end.place(&shares).unwrap();
                    let b = center - b;
                    legs[i] = legs[i].with_pair([r, z], [b, d], mass).unwrap();
                    for (sum, turn) in jumps[i].iter_mut().zip(turns) {
                        *sum += mass * jump([x, r, z], [a, b, d], turn);
                    }
                }
            }
        }

        let score = |[i, j]: [usize; 2], [left, right]: [f64; 2]| {
            let weighted = Alignment {
                dot: legs[i].dot / left + legs[j].dot / right,
                cross: legs[i].cross / left + legs[j].cross / right,
            };
            let cost: [f64; 7] = core::array::from_fn(|k| jumps[i][k] / left + jumps[j][k] / right);
            (weighted, cost)
        };
        for (i, left) in [0.5, 0.25].into_iter().enumerate() {
            let right = 1. - left;
            let (weighted, cost) = score([0, 1], [left, right]);
            assert_eq!(score([1, 0], [right, left]), (weighted, cost));
            let [c, s] = weighted.rotation().unwrap();
            assert!((best[i][0] - c).hypot(best[i][1] - s) < 1e-7);

            // Independently recover the minimum from four actual 3D costs.
            // The constant part cancels in each pair of opposite turns.
            let [even, opposite, quarter, minus_quarter, smooth, ..] = cost;
            let (x, y) = (opposite - even, minus_quarter - quarter);
            let length = x.hypot(y);
            assert!((x / length - c).hypot(y / length - s) < 1e-12);
            let sampled = cost[5 + i];
            assert!(sampled < even.min(smooth));
            assert_eq!(smooth < even, left == 0.5);
            let strength = weighted.dot.hypot(weighted.cross);
            for ([a, b], e) in turns.into_iter().zip(cost) {
                let excess = strength * ((a - c).powi(2) + (b - s).powi(2));
                assert!((e - sampled - excess).abs() < 1e-12);
            }
        }
        // Exact cancellation: the targets are equal and opposite transversely
        // and neither leg is empty. Paying more for one jump breaks the tie.
        let p = [0., 1., 0.];
        let q = [[2., 1., 0.], [2., -1., 0.]];
        let tie_control = |left: f64| {
            Alignment::default()
                .with_pair([1., 0.], [1., 0.], 1. / left)
                .unwrap()
                .with_pair([1., 0.], [-1., 0.], 1. / (1. - left))
                .unwrap()
                .rotation()
        };
        assert_eq!(tie_control(0.5), None);
        assert_eq!(tie_control(0.25), Some(axes[0]));
        for turn in axes {
            assert_eq!(2. * jump(p, q[0], turn) + 2. * jump(p, q[1], turn), 24.);
        }
        let uneven = |turn| 4. * jump(p, q[0], turn) + 4. / 3. * jump(p, q[1], turn);
        assert!(uneven(axes[0]) < uneven(axes[1]));
    }
}
