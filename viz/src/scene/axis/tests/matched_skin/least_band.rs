//! Unit-time uniform bands from *What Morph can carry through a change*, §5.
//! See docs/math/bends.md for the angular lower bound and the pole exception.

use super::{A, Chart, FRAC_PI_2, PI, Route, Shape, Sweep, apply, close, midpoint, squared, view};
use core::f64::consts::FRAC_2_SQRT_PI;

const R: f64 = FRAC_2_SQRT_PI / 2.;
const CELLS: u32 = 4096;

fn population(k: f64) -> f64 {
    if k < 0.01 {
        1. / 3. + k * k / 5. + k.powi(4) / 7.
    } else {
        (k.atanh() - k) / k.powi(3)
    }
}

#[derive(Clone, Copy, Default)]
struct Knot {
    k: f64,
    angle: f64,
    tilt: f64,
}

// Cluster widths quadratically at closure. Sample strictly inside each
// interval: the endpoint has infinite population metric but finite length.
fn knots(cells: u32, p: f64, metric: impl Fn(f64) -> f64) -> impl Iterator<Item = Knot> {
    (1..=cells).scan(Knot::default(), move |state, i| {
        let end = 1. - (1. - f64::from(i) / f64::from(cells)).powi(2);
        let k = state.k.midpoint(end);
        let j = 0.5 + k * k / 6.;
        let arc = (end - state.k) * (metric(k) * j / (j - p * p)).sqrt();
        state.angle += arc;
        state.tilt += arc * p / j;
        state.k = end;
        Some(*state)
    })
}

fn quarter_turn(cells: u32) -> f64 {
    let tilt = |p| knots(cells, p, population).last().unwrap().tilt;
    let (mut lo, mut hi) = (0., 2. / 3.);
    assert!(tilt(hi) > FRAC_PI_2);
    while hi - lo > 1e-14 {
        let p = lo.midpoint(hi);
        if tilt(p) < FRAC_PI_2 {
            lo = p;
        } else {
            hi = p;
        }
    }
    assert!(tilt(lo) <= FRAC_PI_2 && tilt(hi) >= FRAC_PI_2);
    lo.midpoint(hi)
}

struct Path {
    knots: Vec<Knot>,
    dx: f64,
    dy: f64,
}

impl Path {
    fn new(cells: u32, p: f64, metric: impl Fn(f64) -> f64) -> Self {
        let mut table = Vec::with_capacity(cells as usize + 1);
        table.push(Knot::default());
        table.extend(knots(cells, p, metric));
        let (s, c) = table.last().unwrap().angle.sin_cos();
        Self {
            knots: table,
            dx: R * c - A,
            dy: R * s,
        }
    }

    fn action(&self) -> f64 {
        self.dx * self.dx + self.dy * self.dy
    }

    fn at(&self, t: f64) -> Band {
        let x = A + t * self.dx;
        let y = t * self.dy;
        let angle = y.atan2(x);
        let i = self.knots.partition_point(|row| row.angle < angle);
        let i = i.clamp(1, self.knots.len() - 1);
        let [left, right] = [self.knots[i - 1], self.knots[i]];
        let f = (angle - left.angle) / (right.angle - left.angle);
        Band {
            radius: x.hypot(y),
            k: if t == 1. {
                1.
            } else {
                left.k + f * (right.k - left.k)
            },
            tilt: left.tilt + f * (right.tilt - left.tilt),
        }
    }
}

struct Band {
    radius: f64,
    k: f64,
    tilt: f64,
}

impl Band {
    fn place(&self, u: f64, v: f64) -> [f64; 3] {
        let h = self.k * (2. * v - 1.);
        let r = ((1. - h) * (1. + h)).sqrt();
        let (s, c) = (PI * (2. * u - 1.)).sin_cos();
        let (sin, cos) = self.tilt.sin_cos();
        [r * s, sin * h - cos * r * c, cos * h + sin * r * c].map(|x| self.radius * x)
    }
}

// Independently step actual positions. Four longitudes integrate the first
// two harmonics exactly, not a claim about the viewer's finite golden deal.
fn sample(aligned: &Path, turned: &Path, steps: u32, ranks: u32) -> [f64; 4] {
    let count = 4 * ranks;
    let mut last = vec![[[0.; 3]; 4]; count as usize];
    let mut cost = [0.; 4];
    for i in 0..=steps {
        let t = f64::from(i) / f64::from(steps);
        let original = Sweep::new(t, false);
        let auto = view(Chart::Circle, Chart::Sphere, t, "auto");
        let free = aligned.at(t);
        let tip = turned.at(t);
        let mut step = [0.; 4];
        for j in 0..count {
            let u = midpoint(j % 4, 4);
            let v = midpoint(j / 4, ranks);
            let raw = original.frame.place([u, v, 0.]).unwrap();
            let mut moved = tip.place(u, v);
            moved[1] += original.center;
            // Sweep::align holds the final normal (+Y); compare both
            // unturned tracks in the opening circle's frame (+Z).
            let [x, h, z] = original.align(raw);
            let next = [free.place(u, v), [x, -z, h], moved, apply(&auto, raw)];
            if i == 0 || i == steps {
                close(squared(next[0], next[1]), 0., 1e-24);
                close(squared(next[2], next[3]), 0., 1e-24);
            }
            let old = &mut last[j as usize];
            if i != 0 {
                for m in 0..4 {
                    step[m] += squared(old[m], next[m]);
                }
            }
            *old = next;
        }
        for m in 0..4 {
            let mean = step[m] / f64::from(count);
            // Retiming the original shape charges squared RMS path length.
            cost[m] += if m == 1 {
                mean.sqrt()
            } else {
                mean * f64::from(steps)
            };
        }
    }
    cost[1] *= cost[1];
    cost
}

fn retimed(steps: u32) -> f64 {
    let mut length = 0.;
    for i in 0..steps {
        let (s, c) = (FRAC_PI_2 * midpoint(i, steps)).sin_cos();
        let radius = (A * c).hypot(R * s);
        let dr = (R * R - A * A) * c * s / radius;
        let dk = R * A * A * c / radius.powi(3);
        length += dr.hypot(radius * dk * population(R * s / radius).sqrt());
    }
    (length * FRAC_PI_2 / f64::from(steps)).powi(2)
}

#[test]
fn changing_the_band_buys_less_than_retiming_it() {
    let p = quarter_turn(CELLS);
    let aligned = Path::new(CELLS, 0., population);
    let turned = Path::new(CELLS, p, population);
    let coarse_cells = CELLS / 4;
    let coarse_p = quarter_turn(coarse_cells);
    close(p, coarse_p, 1e-6);
    close(turned.at(1.).tilt, FRAC_PI_2, 1e-12);
    for (path, momentum) in [(&aligned, 0.), (&turned, coarse_p)] {
        let coarse = Path::new(coarse_cells, momentum, population);
        close(path.action(), coarse.action(), 1e-6);
        for t in [0.25, 0.5, 0.75] {
            close(path.at(t).tilt, coarse.at(t).tilt, 1e-6);
            close(path.at(t).k, coarse.at(t).k, 1e-6);
        }
    }
    let dip = -A * turned.dx / turned.action();
    assert!((0. ..1.).contains(&dip) && turned.at(dip).radius < A);
    assert!(aligned.dx > 0.);
    let mid = aligned.at(0.5);
    let area = 4. * PI * mid.radius.powi(2) * mid.k;
    let original = Sweep::new(0.5, false);
    let original_area = 4. * PI * original.radius.powi(2) * original.width();
    assert!(area < 2. && original_area > 2.);
    for v in [0., 0.25, 0.5, 0.75, 1.] {
        let point = mid.place(0.25, v);
        close(squared(point, [0.; 3]), mid.radius.powi(2), 1e-14);
        close(point[2], (2. * v - 1.) * mid.k * mid.radius, 1e-14);
    }
    let chord = A * A + R * R - FRAC_PI_2 * A * R;
    let fixed = PI * PI / 8. * chord;
    let best_time = retimed(CELLS);
    close(best_time, retimed(coarse_cells), 1e-6);
    assert!(chord < aligned.action() && aligned.action() < best_time && best_time < fixed);
    let fraction = (fixed - best_time) / (fixed - aligned.action());
    assert!(fraction > 0.9 && fraction < 1.);
    let translation = (R - A).powi(2);
    let auto = fixed + translation + Route(Shape::Circle, Shape::Sphere).costs()[1];
    let joint = turned.action() + translation;
    assert!(joint < auto);
    let targets = [aligned.action(), best_time, joint, auto];
    let coarse = sample(&aligned, &turned, 64, 128);
    let fine = sample(&aligned, &turned, 512, 1024);
    for i in 0..4 {
        close(fine[i], targets[i], 2e-4);
        assert!((fine[i] - targets[i]).abs() < (coarse[i] - targets[i]).abs());
    }
    println!(
        "chord={chord:.8}, original={fixed:.8}, fraction={fraction:.6}, area={area:.6} vs {original_area:.6}"
    );
    println!(
        "p={p:.9}, minimum radius={:.8}, translation={translation:.8}",
        turned.at(dip).radius
    );
    println!(
        "[aligned, retimed, joint + shift, Auto + shift]: {coarse:.8?} → {fine:.8?} vs {targets:.8?}"
    );
}

#[test]
fn the_outer_rank_can_fail_while_mean_action_converges() {
    let paths = [0., quarter_turn(CELLS)].map(|p| Path::new(CELLS, p, population));
    // A final chord is a lower bound on peak speed. Use a longitude along
    // the tilt axis so neither the turn nor the vertical shift masks it.
    for path in &paths {
        for v in [0., 1.] {
            let dt = 1. / 1024.;
            let at = |t| path.at(t).place(0.75, v)[0];
            close(at(0.), A, 1e-14);
            close(at(1.), 0., 1e-14);
            assert!(at(1. - dt) / dt > 1.);
        }
    }
    let mut previous = (0., 0.);
    let mut admitted = Vec::new();
    for n in [16, 64, 256, 1024, 4096] {
        let metric = |k: f64| {
            let mut sum = 0.;
            for i in 0..n {
                let q = 2. * midpoint(i, n) - 1.;
                sum += q * q / (1. - (k * q).powi(2));
            }
            sum / f64::from(n)
        };
        let end = (0..n).map(|i| 1. / f64::from(2 * i + 1)).sum::<f64>() - 1.;
        close(metric(1.), end, 1e-12);
        let path = Path::new(CELLS, 0., metric);
        let angle = path.knots.last().unwrap().angle;
        let v = midpoint(n - 1, n);
        let q = 2. * v - 1.;
        let speed = (R - A * angle.cos()).hypot(A * angle.sin() * q / ((1. - q * q) * end).sqrt());
        let dt = 1e-7;
        for rank in [v, 1. - v] {
            let at = |t| path.at(t).place(0.5, rank);
            close(squared(at(1.), at(1. - dt)).sqrt() / dt, speed, 0.001);
        }
        assert!(previous.0 < path.action() && path.action() < paths[0].action());
        assert!(previous.1 < speed);
        previous = (path.action(), speed);
        if speed <= 1. {
            admitted.push(n);
        }
        println!(
            "{n} midpoints: mean={:.8}, edge arrival={speed:.6}",
            path.action()
        );
    }
    assert_eq!(admitted, [16, 64]);
}

// Morph and the cost of changing your mind, §5: weight the worst action,
// not the peak speed. The same pole is fastest throughout. With k = sin β
// its angular coefficient is 1; the population's is m = cos²β g(k).
// The mixture h = (1-p)m + p again gives a flat sector, dψ = √h dβ.
// Its chord minimizes the mixture, not mean action under a speed cap.
const POLE_WEIGHT: f64 = 0.25;

// Independently integrate displacements, using β to visit the chord in
// angle order. Intersect the ray at ψ with the chord to recover L and t.
fn mixed_bills(n: u32) -> [f64; 3] {
    let arc = |i| {
        let (s, c) = (FRAC_PI_2 * midpoint(i, n)).sin_cos();
        let h = POLE_WEIGHT + (1. - POLE_WEIGHT) * c * c * population(s);
        h.sqrt() * FRAC_PI_2 / f64::from(n)
    };
    let angle: f64 = (0..n).map(arc).sum();
    let mut previous = Band {
        radius: A,
        k: 0.,
        tilt: 0.,
    };
    let (mut psi, mut time) = (0., 0.);
    let (mut mean, mut pole, mut peak) = (0., 0., 0_f64);
    for i in 0..n {
        psi += arc(i);
        let z = R * (angle - psi).sin() + A * psi.sin();
        let t = A * psi.sin() / z;
        let next = Band {
            radius: A * R * angle.sin() / z,
            k: (FRAC_PI_2 * f64::from(i + 1) / f64::from(n)).sin(),
            tilt: 0.,
        };
        let dt = t - time;
        assert!(dt > 0.);
        let cost = |v| squared(previous.place(0., v), next.place(0., v)) / dt;
        // One hemisphere suffices by symmetry. Charge the pole separately.
        mean += (0..n)
            .map(|j| cost(0.5 + 0.5 * midpoint(j, n)))
            .sum::<f64>()
            / f64::from(n);
        let rim = cost(1.);
        pole += rim;
        peak = peak.max((rim / dt).sqrt());
        previous = next;
        time = t;
    }
    close(time, 1., 1e-14);
    close(previous.radius, R, 1e-14);
    let chord = A * A + R * R - 2. * A * R * angle.cos();
    close(mean + POLE_WEIGHT * (pole - mean), chord, 2e-4);
    [mean, pole, peak]
}

// Bound the smooth path independently of the sampled bills. On the dyadic
// grid x = tan(β/2), q = rank magnitude, m integrates an increasing function
// of q, decreasing in x. The numerator and denominator below are exact
// (at most 48 fractional bits). Round the quotient and sums outwards.
const GRID: usize = 256;

fn angular_bounds(i: usize) -> (f64, f64) {
    let up = f64::next_up;
    let down = f64::next_down;
    let n = GRID as f64;
    let x = i as f64 / n;
    let d = 1. + x * x;
    // The right sum replaces the zero at q=0 by 1 at q=1.
    let (mut lo, mut hi) = (0., 1.);
    for j in 1..GRID {
        let q = j as f64 / n;
        let y = q * (1. - x * x);
        let f = y * y / (d * d - 4. * x * x * q * q);
        lo = down(lo + down(f));
        hi = up(hi + up(f));
    }
    let h_min = down(POLE_WEIGHT + down((1. - POLE_WEIGHT) * lo / n));
    let h_max = up(POLE_WEIGHT + up((1. - POLE_WEIGHT) * hi / n));
    // dψ/dx = 2√h/(1+x²) also decreases.
    (h_min, up(2. * up(h_max.sqrt()) / d) / n)
}

// Along the sector chord J = L'² + z² with z = Lψ'. At the rim
// Lβ' = z/√h, so speed² = J + (1/h − 1)z². The coefficients below
// use 3.1415 < π < 3.1416 and bound every β between adjacent nodes.
fn mixed_peak_bound() -> f64 {
    let up = f64::next_up;
    let down = f64::next_down;
    // sin x ≤ x - x³/6 + x⁵/120 ≤ x - 5x³/32 on [0,1.1].
    let sin_upper = |x: f64| up(x - down((5. / 32.) * down(down(x * x) * x)));
    let bounds: [_; GRID + 1] = std::array::from_fn(angular_bounds);
    let mut tail = bounds[..GRID].iter().fold(0., |sum, b| up(sum + b.1));
    assert!(tail < 1.1);
    // J = (R-A)² + 4AR sin²(B/2), with A=1/π and R=1/√π.
    let half = sin_upper(tail / 2.);
    let action = up(0.061 + up(0.72 * up(half * half)));
    let (mut head, mut peak) = (0., 0_f64);
    for pair in bounds.windows(2) {
        let arc = pair[0].1;
        head = up(head + arc);
        // Include this cell in both upper sums for ψ and B−ψ. The chord's
        // transverse speed z = AR sin B / L becomes z/√h at the pole.
        let z = up(up(0.565 * sin_upper(tail)) + up(0.319 * sin_upper(head)));
        let excess = up(up(1. / pair[1].0) - 1.);
        peak = peak.max(up(action + up(excess * up(z * z))));
        tail = up(tail - arc);
    }
    up(peak.sqrt())
}

#[test]
fn changing_the_band_can_meet_a_limit_no_ellipse_clock_can() {
    use crate::scene::sweep_clock::{BandTable, CELLS as CLOCK_CELLS};

    let limit = 0.70;
    assert_eq!(
        BandTable::<CLOCK_CELLS>::under(limit).err(),
        Some("No clock fits: below the polar arc length.")
    );
    let bound = mixed_peak_bound();
    assert!(bound < limit);
    let [mean, pole, peak] = mixed_bills(1024);
    let coarse = mixed_bills(256);
    for (value, estimate) in [mean, pole, peak].into_iter().zip(coarse) {
        close(value, estimate, 2e-4);
    }
    // Zero pole weight loses the speed bound; unit weight gives a straight
    // rim with the smallest possible peak but a higher population bill.
    let free = Path::new(CELLS, 0., population);
    let last = free.at(1. - 1. / 1024.).place(0., 1.);
    assert!(1024. * squared(last, [0., 0., R]).sqrt() > limit);
    let straight = A.hypot(R);
    let straight_mean = straight * straight - PI * PI * A * R / 8.;
    assert!(free.action() < mean && mean < straight_mean);
    assert!(straight * straight < pole && pole <= peak * peak);
    assert!(straight < peak && peak <= bound);
    println!("mean={mean:.6} pole={pole:.6} sampled peak={peak:.6} upper bound={bound:.6}");
}
