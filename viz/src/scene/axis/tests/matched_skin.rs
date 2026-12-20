mod clock;
mod collapse;

use super::{Chart, Frame, PI, Route, Shape, apply, held, squared, view};
use core::f64::consts::FRAC_PI_2;
use morph::experimental::bend::Bend;

const A: f64 = 1. / PI;
const R2: f64 = A;
const LATITUDES: u32 = 256;

struct Sweep {
    frame: Frame,
    center: f64,
    radius: f64,
    sin: f64,
    cos: f64,
}

impl Sweep {
    fn new(share: f64, reverse: bool) -> Self {
        let (from, to, t) = if reverse {
            (Shape::Sphere, Shape::Circle, 1. - share)
        } else {
            (Shape::Circle, Shape::Sphere, share)
        };
        let (sin, cos) = (FRAC_PI_2 * t).sin_cos();
        Self {
            frame: Frame::sweep(&from.route(to), share, false).unwrap().0,
            center: A + t * (R2.sqrt() - A),
            radius: (A * cos).hypot(R2.sqrt() * sin),
            sin,
            cos,
        }
    }

    fn width(&self) -> f64 {
        R2.sqrt() * self.sin / self.radius
    }

    fn align(&self, [x, y, z]: [f64; 3]) -> [f64; 3] {
        let y = y - self.center;
        [x, self.sin * y + self.cos * z, self.sin * z - self.cos * y]
    }

    fn place(&self, [x, h, z]: [f64; 3]) -> [f64; 3] {
        [
            x,
            self.center + self.sin * h - self.cos * z,
            self.cos * h + self.sin * z,
        ]
    }

    fn fractional(&self, u: f64, v: f64) -> [f64; 3] {
        let q = 2. * v - 1.;
        let width2 = self.width().powi(2);
        let (h, r) = if width2 == 0. || q == 0. {
            (0., 1.)
        } else {
            let log = q.abs().ln() * ((3. - width2) / (2. * width2));
            (log.exp().copysign(q), (-(2. * log).exp_m1()).sqrt())
        };
        let (s, c) = (PI * (2. * u - 1.)).sin_cos();
        [r * s, h, r * c].map(|x| self.radius * x)
    }

    fn uniform(&self, u: f64, v: f64) -> [f64; 3] {
        self.align(self.frame.place([u, v, 0.]).unwrap())
    }
}

fn midpoint(i: u32, n: u32) -> f64 {
    (f64::from(i) + 0.5) / f64::from(n)
}

fn close(actual: f64, expected: f64, tolerance: f64) {
    assert!(
        (actual - expected).abs() < tolerance,
        "{actual} vs {expected}"
    );
}

fn check_covariance(sweep: &Sweep, sample: impl Fn(f64, f64) -> [f64; 3], fourth: f64) -> usize {
    let mut mean = [0.; 3];
    let mut second = [[0.; 3]; 3];
    let mut fourth_sum = 0.;
    let mut beyond = 0;
    let width = sweep.width();
    for i in 0..LATITUDES {
        for u in [0., 0.25, 0.5, 0.75] {
            let p = sample(u, midpoint(i, LATITUDES));
            close(squared(p, [0.; 3]), sweep.radius.powi(2), 1e-12);
            let h = p[1] / sweep.radius;
            beyond += usize::from(h.abs() > width);
            fourth_sum += h.powi(4);
            for j in 0..3 {
                mean[j] += p[j];
                for k in 0..3 {
                    second[j][k] += p[j] * p[k];
                }
            }
        }
    }
    let n = f64::from(4 * LATITUDES);
    let p = width.powi(2) / 3.;
    let variance = [(1. - p) / 2., p, (1. - p) / 2.].map(|x| x * sweep.radius.powi(2));
    for j in 0..3 {
        close(mean[j] / n, 0., 1e-12);
        for k in 0..3 {
            let expected = if j == k { variance[j] } else { 0. };
            close(
                second[j][k] / n - mean[j] * mean[k] / n.powi(2),
                expected,
                2e-5,
            );
        }
    }
    close(fourth_sum / n, fourth, 8e-5);
    beyond / 4
}

#[test]
fn matched_skin_moments_do_not_fix_support() {
    let t = (3. / (2. * PI)).sqrt().atan() / FRAC_PI_2;
    let sweep = Sweep::new(t, false);
    close(sweep.width().powi(2), 3. / 5., 1e-14);
    let [even, low] = Route(Shape::Circle, Shape::Sphere).costs();
    let j0 = A * A / 2.;
    let j1 = 2. * R2 / 3.;
    close(even, FRAC_PI_2.powi(2) * (j0 + j1) / 2., 1e-14);
    close(low, FRAC_PI_2.powi(2) * (j0 * j1).sqrt(), 1e-14);
    let counts = [
        check_covariance(&sweep, |u, v| sweep.uniform(u, v), 9. / 125.),
        check_covariance(
            &sweep,
            |u, v| sweep.align(sweep.place(sweep.fractional(u, v))),
            1. / 9.,
        ),
    ];
    assert_eq!(counts, [0, 30]);
    let theta = FRAC_PI_2 * t;
    let angle = (j1.sqrt() * theta.sin()).atan2(j0.sqrt() * theta.cos());
    let pose = view(Chart::Circle, Chart::Sphere, t, "low");
    close(
        f64::from(pose[6]).atan2(f64::from(pose[5])),
        theta - angle,
        1e-7,
    );
    println!("beyond band: {counts:?} of {LATITUDES} latitudes");
}

#[test]
fn matched_skin_preserves_tracks_but_not_the_launch_tail() {
    for t in [0., 0.125, 0.5, 0.875, 1.] {
        let forward = Sweep::new(t, false);
        let reverse = Sweep::new(1. - t, true);
        let level = held(Chart::Circle, Chart::Sphere, t);
        let low = view(Chart::Circle, Chart::Sphere, t, "low");
        assert_eq!(low, view(Chart::Sphere, Chart::Circle, 1. - t, "low"));
        for u in [0., 0.125, 0.5] {
            for v in [1. - f64::EPSILON / 2., 0.75, 0.5, 0.25, f64::EPSILON] {
                let label = [u, v, 0.];
                let point = forward.frame.place(label).unwrap();
                assert_eq!(point, reverse.frame.place(label).unwrap());
                let [x, y, z] = apply(&level, point);
                assert!(squared([x, y - forward.center, z], forward.align(point)) < 1e-14);
                let [x, h, z] = forward.align(point);
                close(h, forward.radius * forward.width() * (2. * v - 1.), 1e-12);
                let (sin, cos) = (PI * (2. * u - 1.)).sin_cos();
                close(x * cos - z * sin, 0., 1e-12);
                assert!(x * sin + z * cos >= 0.);
                let shape = forward.fractional(u, v);
                let placed = forward.place(shape);
                assert_eq!(placed, reverse.place(reverse.fractional(u, v)));
                let [x, y, z] = apply(&level, placed);
                assert!(squared([x, y - forward.center, z], shape) < 1e-14);
                if t == 0. || t == 1. {
                    let chart = if t == 0. {
                        Shape::Circle
                    } else {
                        Shape::Sphere
                    };
                    assert_eq!(point, chart.place(&label).unwrap());
                    assert!(squared(placed, point) < 1e-26);
                }
            }
        }
    }
    let launch = Sweep::new(0.001, false);
    let k = launch.width();
    let e = 2. * k * k / (3. - k * k);
    let continuum_tail = -(e * k.ln()).exp_m1();
    assert!(continuum_tail > 0. && continuum_tail < 0.5 / f64::from(LATITUDES));
    assert!(
        (0..LATITUDES)
            .all(|i| launch.fractional(0., midpoint(i, LATITUDES))[1].abs() < k * launch.radius)
    );
    let start = Sweep::new(0., false);
    assert_eq!(start.fractional(0., 1.)[1], 0.);
    for (v, sign) in [(0., -1.), (1., 1.)] {
        assert_eq!(launch.fractional(0., v), [0., sign * launch.radius, 0.]);
    }
    let v = 1. - f64::EPSILON / 2.;
    let [x, h, z] = launch.fractional(0.125, v);
    assert!(h > 0.99 * launch.radius && x.hypot(z) > 0.);
}

// The first midpoint approaches both the inner radial tail (Project)
// and the south pole (fractional). A failed search is not clearance.
fn first_conflict(gap: impl Fn(f64) -> f64, threshold: f64) -> Option<(u32, f64, f64)> {
    (1..=16).find_map(|extra| {
        let rank = midpoint(0, LATITUDES << extra);
        let moved = gap(rank);
        (moved > threshold).then_some((extra, rank, moved))
    })
}

#[test]
fn launch_cost_can_hide_between_midpoints() {
    let elapsed = 1. / 1024.;
    let allowance = 16.;
    let sweep = Sweep::new(elapsed, false);
    let sphere = Shape::Sphere.place(&[0.5, 0.5]).unwrap();
    let radial = |w| {
        let inside = Bend::Project.place(&[0.5, 0.5, w], elapsed).unwrap();
        squared(sphere, inside).sqrt()
    };
    let height = |v| sweep.fractional(0.5, v)[1].abs();
    let check = |name: &str, gap: &dyn Fn(f64) -> f64, scale: f64| {
        let threshold = scale / 2.;
        assert!(threshold.powi(2) > allowance * elapsed);
        // No sampled displacement refutes the allowance at this instant.
        for i in 0..LATITUDES {
            assert!(gap(midpoint(i, LATITUDES)).powi(2) < allowance * elapsed);
        }
        let (probes, rank, moved) = first_conflict(gap, threshold).unwrap();
        assert!(rank > 0. && rank < midpoint(0, LATITUDES));
        let lower = moved.powi(2) / elapsed;
        assert!(lower > allowance);
        println!("{name}: {probes} extra probes, rank {rank}, action at least {lower}");
    };
    check("Project", &radial, R2.sqrt());
    check("matched skin", &height, A);
}

fn sampled_shape(steps: u32, dots: usize) -> [f64; 2] {
    let mut last = vec![[[0.; 3]; 2]; dots];
    let mut cost = [0.; 2];
    for i in 0..=steps {
        let sweep = Sweep::new(f64::from(i) / f64::from(steps), false);
        for (j, old) in last.iter_mut().enumerate() {
            let v = (j as f64 + 0.5) / dots as f64;
            let actual = sweep.align(sweep.frame.place([0.5, v, 0.]).unwrap());
            let next = [actual, sweep.fractional(0.5, v)];
            if i != 0 {
                for a in 0..2 {
                    cost[a] += squared(old[a], next[a]);
                }
            }
            *old = next;
        }
    }
    cost.map(|x| x * f64::from(steps) / dots as f64)
}

fn belt_metric(k: f64) -> f64 {
    if k < 0.01 {
        let k2 = k * k;
        1. / 3. + k2 / 5. + k2 * k2 / 7.
    } else {
        (k.atanh() - k) / k.powi(3)
    }
}

struct BandRate {
    l: f64,
    l_prime: f64,
    k: f64,
    k_prime: f64,
}

impl BandRate {
    // Per unit geometric progress, at interior quadrature nodes.
    fn at(progress: f64) -> Self {
        let (s, c) = (FRAC_PI_2 * progress).sin_cos();
        let l = (A * c).hypot(R2.sqrt() * s);
        Self {
            l,
            l_prime: FRAC_PI_2 * (R2 - A * A) * s * c / l,
            k: R2.sqrt() * s / l,
            k_prime: FRAC_PI_2 * R2.sqrt() * A * A * c / l.powi(3),
        }
    }

    fn mean_square(&self) -> f64 {
        self.l_prime.powi(2) + (self.l * self.k_prime).powi(2) * belt_metric(self.k)
    }
}

// Integrate speeds by differentiating the population laws instead of stepping dots.
fn shape_quadrature(steps: u32) -> [f64; 2] {
    let mut sum = [0.; 2];
    for i in 0..steps {
        let rate = BandRate::at(midpoint(i, steps));
        let BandRate {
            l,
            l_prime,
            k,
            k_prime,
        } = rate;
        let k2 = k * k;
        let e = 2. * k2 / (3. - k2);
        let e_prime = 12. * k * k_prime / (3. - k2).powi(2);
        // The omitted sum is smaller than integral_128^infinity x^-3 dx.
        let power = (1..=128)
            .map(|m| (f64::from(m) + e / 2.).powi(-3))
            .sum::<f64>();
        sum[0] += rate.mean_square();
        sum[1] += l_prime.powi(2) + (l * e_prime).powi(2) * power / (4. * e);
    }
    sum.map(|x| x / f64::from(steps))
}

#[test]
fn matched_skin_prices_shape_without_charging_rigid_motion() {
    let coarse = sampled_shape(64, 128);
    let fine = sampled_shape(256, 4096);
    let integral = shape_quadrature(2048);
    let belt = PI.powi(2) / 8. * (A * A + R2 - PI / 2. * A * R2.sqrt());
    close(integral[0], belt, 2e-7);
    for i in 0..2 {
        assert!((fine[i] - integral[i]).abs() < (coarse[i] - integral[i]).abs());
    }
    close(fine[0], integral[0], 1e-5);
    close(fine[1], integral[1], 0.004);
    assert!(fine[1] > fine[0] + 0.08);
    println!("centered shape action: {coarse:.6?} → {fine:.6?}; quadrature {integral:.6?}");
}

mod least_band;
