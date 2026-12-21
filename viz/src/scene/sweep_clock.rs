//! Clocks change the time assigned to each frame, never the placement.
use super::{Bends, Chart, Lab, Source, corner_clock::CornerClock};
use core::f64::consts::{FRAC_PI_2, PI};
use morph::experimental::bend::leg_durations;
use std::rc::Rc;

pub(crate) const CELLS: usize = 1024;
const A: f64 = 1. / PI;
const R2: f64 = A;
const BELOW: &str = "No clock fits: below the polar arc length.";
const UNRESOLVED: &str = "This mesh cannot certify the limit. Try a larger limit.";

pub(crate) enum SweepClock {
    Corner(CornerClock),
    Band(Rc<BandTable<CELLS>>, bool),
}

impl SweepClock {
    pub(crate) fn elapsed(&self, progress: f64) -> f64 {
        match self {
            Self::Corner(clock) => clock.elapsed(progress).unwrap(),
            Self::Band(table, false) => table.elapsed(progress),
            Self::Band(table, true) => 1. - table.elapsed(1. - progress),
        }
    }

    pub(crate) fn progress(&self, elapsed: f64) -> f64 {
        match self {
            Self::Corner(clock) => clock.progress(elapsed).unwrap(),
            Self::Band(table, false) => table.progress(elapsed),
            Self::Band(table, true) => 1. - table.progress(1. - elapsed),
        }
    }
}

pub(crate) fn band_available(lab: &Lab) -> bool {
    lab.source != Source::PlasticDisk
        && matches!(
            (lab.chart, lab.bends),
            (Chart::Circle, Bends::Together(Chart::Sphere))
                | (Chart::Sphere, Bends::Together(Chart::Circle))
        )
}

pub(crate) fn limit(text: &str) -> Result<f64, &'static str> {
    text.parse::<f64>()
        .ok()
        .filter(|n| n.is_finite() && *n > 0.)
        .ok_or("Enter a positive finite speed limit, or clear it for uniform progress.")
}

fn belt_metric(k: f64) -> f64 {
    if k < 0.01 {
        let k2 = k * k;
        1. / 3. + k2 / 5. + k2 * k2 / 7.
    } else {
        (k.atanh() - k) / k.powi(3)
    }
}

pub(super) struct BandRate {
    pub(super) l: f64,
    pub(super) l_prime: f64,
    pub(super) k: f64,
    pub(super) k_prime: f64,
}

impl BandRate {
    // Per unit geometric progress, at interior quadrature nodes.
    pub(super) fn at(progress: f64) -> Self {
        let (s, c) = (FRAC_PI_2 * progress).sin_cos();
        let l = (A * c).hypot(R2.sqrt() * s);
        Self {
            l,
            l_prime: FRAC_PI_2 * (R2 - A * A) * s * c / l,
            k: R2.sqrt() * s / l,
            k_prime: FRAC_PI_2 * R2.sqrt() * A * A * c / l.powi(3),
        }
    }

    pub(super) fn mean_square(&self) -> f64 {
        self.l_prime.powi(2) + (self.l * self.k_prime).powi(2) * belt_metric(self.k)
    }
}

// The even Taylor order in cos bounds it above; the odd order below.
// Round the argument, nested subtractions, and remaining positive terms
// outwards. The endpoint at π/2 allows a zero lower bound for cosine.
fn polar_bound(progress: f64, upper: bool) -> f64 {
    let high = f64::next_up;
    let low = f64::next_down;
    let outward = if upper { high } else { low };
    let inward = if upper { low } else { high };
    let x = inward(FRAC_PI_2 * progress).max(0.);
    let mut cosine = 1.;
    for j in (1..=if upper { 6 } else { 5 }).rev() {
        let (toward, opposite) = if j % 2 == 1 {
            (outward, inward)
        } else {
            (inward, outward)
        };
        let divisor = f64::from(2 * j * (2 * j - 1));
        let term = opposite(opposite(x * x).max(0.) / divisor);
        cosine = toward(1. - opposite(term * cosine));
    }
    let cosine = cosine.max(0.);
    let excess = outward(outward(outward(PI) - 1.) * outward(cosine * cosine));
    outward(outward(1. + excess).sqrt()) / 2.
}

// Right knot times on equal progress cells. The polar speed decreases, so
// each cell's left endpoint bounds the actual piecewise-linear interpolant.
pub(crate) struct BandTable<const N: usize>([f64; N]);

impl<const N: usize> BandTable<N> {
    pub(crate) fn under(limit: f64) -> Result<Self, &'static str> {
        assert!(N.is_power_of_two());
        let n = N as f64;
        let cells: [_; N] = core::array::from_fn(|i| {
            let rms = BandRate::at((i as f64 + 0.5) / n).mean_square().sqrt();
            (rms / n, polar_bound(i as f64 / n, true) / n)
        });
        // Pad prefix rounding, then check the actual stored time differences,
        // including the forced last endpoint. The pad alone proves nothing.
        if let Some(mut ends) = leg_durations(&cells, limit * (1. - 8. * n * f64::EPSILON)) {
            let mut start = 0.;
            for (i, end) in ends.iter_mut().enumerate() {
                *end = if i + 1 == N { 1. } else { start + *end };
                let available = ((*end - start).next_down() * limit).next_down();
                if available < cells[i].1 {
                    return Err(UNRESOLVED);
                }
                start = *end;
            }
            return Ok(Self(ends));
        }
        // A right Riemann sum is a lower bound on the analytic arc. Between
        // this bound and the table's feasibility, do not declare impossibility.
        let lower = (1..=N).fold(0_f64, |sum, i| {
            (sum + polar_bound(i as f64 / n, false) / n).next_down()
        });
        Err(if limit < lower { BELOW } else { UNRESOLVED })
    }

    pub(super) fn interval(&self, i: usize) -> (f64, f64) {
        let start = if i == 0 { 0. } else { self.0[i - 1] };
        (start, self.0[i] - start)
    }

    pub(super) fn progress(&self, elapsed: f64) -> f64 {
        let i = self.0.partition_point(|&end| end < elapsed);
        let (start, dt) = self.interval(i);
        (i as f64 + (elapsed - start) / dt) / N as f64
    }

    pub(super) fn elapsed(&self, progress: f64) -> f64 {
        let cell = progress * N as f64;
        let i = (cell as usize).min(N - 1);
        let (start, dt) = self.interval(i);
        start + (cell - i as f64) * dt
    }
}
