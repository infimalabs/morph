//! Keep the Lab frames, not the time spent between them. See docs/math/bends.md.

use super::{A, BandRate, FRAC_PI_2, PI, R2, Sweep, close, midpoint, squared};
use morph::experimental::bend::leg_durations;

// Per unit progress, not per radian. The maximum on a cell is at its left
// end. Bound cos from above by its degree-12 Taylor polynomial at a slightly
// smaller argument. Round the nested differences alternately outwards.
fn polar_upper(progress: f64) -> f64 {
    let x = (FRAC_PI_2 * progress).next_down().max(0.);
    let mut cosine = 1.;
    for j in (1..=6).rev() {
        let divisor = f64::from(2 * j * (2 * j - 1));
        cosine = if j % 2 == 0 {
            let term = ((x * x).next_up() / divisor).next_up();
            (1. - (term * cosine).next_up()).next_down()
        } else {
            let term = ((x * x).next_down().max(0.) / divisor).next_down();
            (1. - (term * cosine).next_down()).next_up()
        };
    }
    let excess = ((PI.next_up() - 1.) * (cosine * cosine).next_up()).next_up();
    (1. + excess).next_up().sqrt().next_up() / 2.
}

// Right knot times on equal progress cells. None withholds the table: a
// continuum solution need not fit on this mesh, especially at equality.
struct Clock<const N: usize>([f64; N]);

impl<const N: usize> Clock<N> {
    fn under(limit: f64) -> Option<Self> {
        assert!(N.is_power_of_two());
        let n = N as f64;
        let cells: [_; N] = core::array::from_fn(|i| {
            let rms = BandRate::at((i as f64 + 0.5) / n).mean_square().sqrt();
            (rms / n, polar_upper(i as f64 / n) / n)
        });
        // Allow for prefix rounding, then check the actual stored intervals,
        // including the forced last endpoint. No trust in the size of the pad.
        let mut ends = leg_durations(&cells, limit * (1. - 8. * n * f64::EPSILON))?;
        let mut start = 0.;
        for (i, end) in ends.iter_mut().enumerate() {
            *end = if i + 1 == N { 1. } else { start + *end };
            let available = ((*end - start).next_down() * limit).next_down();
            if available < cells[i].1 {
                return None;
            }
            start = *end;
        }
        Some(Self(ends))
    }

    fn interval(&self, i: usize) -> (f64, f64) {
        let start = if i == 0 { 0. } else { self.0[i - 1] };
        (start, self.0[i] - start)
    }

    fn progress(&self, elapsed: f64) -> f64 {
        let i = self.0.partition_point(|&end| end < elapsed);
        let (start, dt) = self.interval(i);
        (i as f64 + (elapsed - start) / dt) / N as f64
    }

    fn elapsed(&self, progress: f64) -> f64 {
        let cell = progress * N as f64;
        let i = (cell as usize).min(N - 1);
        let (start, dt) = self.interval(i);
        start + (cell - i as f64) * dt
    }
}

const LIMIT: f64 = 0.8;
const COARSE_CELLS: usize = 64;
const CELLS: usize = 1024;
const REFERENCE_STEPS: u32 = 16 * CELLS as u32;
const ACTION_TOLERANCE: f64 = 0.0001;

fn polar(p: f64) -> f64 {
    let (s, c) = (FRAC_PI_2 * p).sin_cos();
    FRAC_PI_2 * (A * s).hypot(R2.sqrt() * c)
}

// Reference: solve the continuous normalization by quadrature and bisection,
// independently of the sorted cell allocation and its one-sided floors.
fn reference(steps: u32) -> (f64, [f64; 4], Vec<f64>) {
    let n = f64::from(steps);
    let rates: Vec<_> = (0..steps)
        .map(|i| {
            let p = midpoint(i, steps);
            (BandRate::at(p).mean_square().sqrt(), polar(p))
        })
        .collect();
    let integral =
        |f: &dyn Fn(f64, f64) -> f64| rates.iter().map(|&(m, e)| f(m, e)).sum::<f64>() / n;
    let length = integral(&|_, e| e);
    let mean_speed = integral(&|m, _| m);
    let (mut lo, mut hi) = (0., mean_speed.recip());
    for _ in 0..f64::MANTISSA_DIGITS {
        let c = (lo + hi) / 2.;
        if integral(&|m, e| (m * c).max(e / LIMIT)) < 1. {
            lo = c;
        } else {
            hi = c;
        }
    }
    let density = |m: f64, e: f64| (m * hi).max(e / LIMIT);
    let costs = [
        integral(&|m, _| m * m),
        integral(&|m, e| m * m * length / e),
        mean_speed.powi(2),
        integral(&|m, e| m * m / density(m, e)),
    ];
    let mut elapsed = 0.;
    let times = rates
        .into_iter()
        .map(|(m, e)| {
            elapsed += density(m, e) / n;
            elapsed
        })
        .collect();
    close(elapsed, 1., 1e-12);
    (length, costs, times)
}

fn compare<const N: usize>(times: &[f64], optimum: f64) -> (f64, f64) {
    let clock = Clock::<N>::under(LIMIT).unwrap();
    let mut peak = 0_f64;
    for i in 0..N {
        let speed = polar(i as f64 / N as f64) / (N as f64 * clock.interval(i).1);
        peak = peak.max(speed);
    }
    assert!(peak <= LIMIT && peak > LIMIT - 1e-6);
    let mut error = 0_f64;
    let mut action = 0.;
    for (i, &t) in times.iter().enumerate() {
        let p = (i + 1) as f64 / times.len() as f64;
        error = error.max((clock.progress(t.min(1.)) - p).abs());
        let dt = clock.interval(i * N / times.len()).1;
        let rate = BandRate::at((i as f64 + 0.5) / times.len() as f64);
        action += rate.mean_square() / (N as f64 * dt * times.len() as f64);
    }
    println!("{N} cells: peak {peak:.10}, action {action:.10}, max progress error {error:.3e}");
    assert!(action > optimum);
    (error, action - optimum)
}

#[test]
fn the_polar_arc_sets_the_budget_not_its_chord() {
    let (length, costs, times) = reference(REFERENCE_STEPS);
    let [original, edge, rms, bounded] = costs;
    println!("polar length {length:.10}; original, polar, RMS, capped: {costs:.10?}");
    close(
        original,
        PI.powi(2) / 8. * (A * A + R2 - FRAC_PI_2 * A * R2.sqrt()),
        1e-12,
    );
    assert!(rms < bounded && bounded < edge && bounded < original);
    assert!(length < LIMIT && LIMIT < polar(0.));
    let below = (A.hypot(R2.sqrt()) + length) / 2.;
    assert!(Clock::<CELLS>::under(below).is_none());
    // Equality needs exact arc time. Even one constant-angle segment with
    // its correct integrated time exceeds the cap on its faster side.
    assert!(Clock::<CELLS>::under(length).is_none());
    let coarse = compare::<COARSE_CELLS>(&times, bounded);
    let fine = compare::<CELLS>(&times, bounded);
    assert!(fine.0 < coarse.0 && fine.0 < 0.0005);
    assert!(fine.1 < coarse.1 && fine.1 < ACTION_TOLERANCE);
}

// Independent action from actual displacements. Longitude is immaterial
// after alignment. Reweight q = 1 - u² to resolve the thin polar tail.
fn placed_action(clock: &Clock<CELLS>, steps: u32, dots: u32) -> f64 {
    let mut previous = Sweep::new(0., false);
    let mut sum = 0.;
    for i in 1..=steps {
        let next = Sweep::new(clock.progress(f64::from(i) / f64::from(steps)), false);
        for j in 0..dots {
            let u = midpoint(j, dots);
            let v = 1. - u * u / 2.;
            let d2 = squared(previous.uniform(0.5, v), next.uniform(0.5, v));
            assert!(d2.sqrt() * f64::from(steps) <= LIMIT);
            sum += 2. * u * d2;
        }
        previous = next;
    }
    sum * f64::from(steps) / f64::from(dots)
}

#[test]
fn resume_and_reverse_at_the_same_lab_frame() {
    let clock = Clock::<CELLS>::under(LIMIT).unwrap();
    let rebuilt = Clock::<CELLS>::under(LIMIT).unwrap();
    for p in [0., 0.125, 0.41, 0.875, 1. - 1e-6, 1. - 1e-10, 1.] {
        let saved = clock.elapsed(p);
        let resumed = rebuilt.progress(saved);
        close(resumed, p, 1e-15);
        let forward = Sweep::new(resumed, false);
        let back = 1. - saved;
        let reverse = Sweep::new(1. - rebuilt.progress(1. - back), true);
        let (s, c) = (FRAC_PI_2 * p).sin_cos();
        for v in [0., f64::EPSILON, 0.25, 0.5, 1. - f64::EPSILON, 1.] {
            let q = 2. * v - 1.;
            let h = R2.sqrt() * s;
            let r = (A * c).hypot(h * (1. - q * q).sqrt());
            for u in [0.125, 0.5, 0.75] {
                let (sin, cos) = (PI * (2. * u - 1.)).sin_cos();
                let target = [r * sin, h * q, r * cos];
                for placed in [forward.uniform(u, v), reverse.uniform(u, v)] {
                    // A last-bit change of area share can move the polar
                    // radius by order sqrt(epsilon), not epsilon.
                    assert!(squared(placed, target).sqrt() < 3e-8);
                }
            }
        }
    }
    let coarse = placed_action(&clock, 64, 32);
    let fine = placed_action(&clock, 512, 256);
    let (_, costs, _) = reference(REFERENCE_STEPS);
    println!("placed action {coarse:.10} -> {fine:.10}");
    assert!((fine - costs[3]).abs() < (coarse - costs[3]).abs());
    close(fine, costs[3], ACTION_TOLERANCE);
}
