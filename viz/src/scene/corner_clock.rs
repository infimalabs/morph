//! Retiming only: the centered shell dispatch still prepares every frame.
use super::{Chart, Lab, Source};
use std::f64::consts::FRAC_PI_6;

#[derive(Clone, Copy)]
pub(crate) struct CornerClock {
    width: bool,
    reverse: bool,
    ball: f64,
    travel: f64,
}

const INVERSE_STEPS: usize = f64::MANTISSA_DIGITS as usize - 4;

impl CornerClock {
    pub(crate) fn for_lab(lab: &Lab) -> Option<Self> {
        Self::available(lab).then(|| Self::new(lab.fixed_width, lab.chart == Chart::Ball))
    }

    pub(crate) fn available(lab: &Lab) -> bool {
        lab.shell_pair() && lab.source != Source::PlasticDisk
    }

    fn new(width: bool, reverse: bool) -> Self {
        let ball = if width { 1. } else { FRAC_PI_6.recip().cbrt() };
        Self {
            width,
            reverse,
            ball,
            travel: 3_f64.sqrt() - ball,
        }
    }

    pub(crate) fn elapsed(self, progress: f64) -> Option<f64> {
        if !(0. ..=1.).contains(&progress) {
            return None;
        }
        if progress == 0. || progress == 1. {
            return Some(progress);
        }
        let root = 3_f64.sqrt();
        let a = if self.reverse {
            1. - progress
        } else {
            progress
        };
        let r = (1. + 2. * a).sqrt();
        let distance = if self.width {
            if self.reverse {
                2. * progress / (r * (root + r))
            } else {
                root * (2. * a / (r * (1. + r)))
            }
        } else if self.reverse && progress <= 0.5 {
            // B^3 = r^3 Z/a, Z = 2 atan((r-1)/(r+1)). Factor both
            // differences at the ball so tiny departures survive.
            let dr = 2. * progress / (root + r);
            let q = 2. * a / (1. + r).powi(2);
            let q_end = 2. / (1. + root).powi(2);
            let dq = 2. * dr / ((1. + root) * (1. + r));
            let dz = 2. * (dq / (1. + q_end * q)).atan();
            let delta = dr * (3. + root * r + r * r) * FRAC_PI_6
                + r.powi(3) * (dz - progress * FRAC_PI_6) / a;
            let end = root / self.ball;
            let b = (end.powi(3) - delta).cbrt();
            self.ball * delta / (b * (end * end + end * b + b * b))
        } else {
            let delta = volume_ratio_offset(a, r);
            let b = (1. + delta).cbrt();
            let from_cube = root * delta / (b * (1. + b + b * b));
            if self.reverse {
                self.travel - from_cube
            } else {
                from_cube
            }
        };
        Some((distance / self.travel).clamp(0., 1.))
    }

    pub(crate) fn progress(self, elapsed: f64) -> Option<f64> {
        if !(0. ..=1.).contains(&elapsed) {
            return None;
        }
        if elapsed == 0. || elapsed == 1. {
            return Some(elapsed);
        }
        let distance = elapsed * self.travel;
        if self.width {
            // Factor 1-c² (or c²-1 in reverse) before rounding c.
            let progress = if self.reverse {
                1.5 * distance * (2. + distance) / (1. + distance).powi(2)
            } else {
                let x = distance / 3_f64.sqrt();
                x * (2. - x) / (2. * (1. - x).powi(2))
            };
            return Some(progress.min(1.));
        }
        // The corner speed lies in [ball/6, √3]. A scaled bracket also
        // resolves very small elapsed shares without an absolute cutoff.
        let mut lo: f64 = 0.;
        let mut hi = (6. * distance / self.ball).min(1.);
        for _ in 0..INVERSE_STEPS {
            let mid = lo.midpoint(hi);
            if self.elapsed(mid)? < elapsed {
                lo = mid;
            } else {
                hi = mid;
            }
        }
        Some(lo.midpoint(hi))
    }
}

// B^3 - 1 at the cube, factored before the subtraction. For small q,
// the first omitted term of the alternating atan series is q^8/9.
fn volume_ratio_offset(a: f64, r: f64) -> f64 {
    let k = 2. * a / (1. + r);
    let q = k / (1. + r);
    let s = q * q;
    let atan_offset = if q < 1. / 128. {
        s * (-1. / 3. + s * (1. / 5. - s / 7.))
    } else {
        q.atan() / q - 1.
    };
    let offset = k * (2. + k * (2.75 + k)) / (1. + k / 2.).powi(2);
    (1. + offset).mul_add(atan_offset, offset)
}

#[cfg(test)]
#[path = "corner_clock/tests.rs"]
mod tests;
