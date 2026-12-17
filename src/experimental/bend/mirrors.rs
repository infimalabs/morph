use super::Chart;
use core::f64::consts::FRAC_PI_2;
use std::vec::Vec;

const PANELS: usize = 8192;
const STEP: f64 = FRAC_PI_2 / PANELS as f64;

/// A disk weighted by `|x|^(2a) |z|^(2b)` on the axes of [`Chart::Disk`].
/// In units of its rim, the exact centred mass is `r^(2+2a+2b)`. Independent
/// of radius, the squared first-axis fraction has the beta law with shapes
/// `a+½,b+½`: its mean is `(a+½)/(a+b+1)`. Each quadrant has equal mass.
/// Prepare once for a whole frame. Both zero strengths recover the ordinary
/// disk, including its floating-point placement.
#[derive(Debug)]
pub struct MirrorDisk {
    radial: f64,
    quarter: Quarter,
}

#[derive(Debug)]
enum Quarter {
    Uniform,
    // One density factor is a cosine: its integral is a power of sine.
    // Interchanging the axes reads the other tail with sine and cosine swapped.
    Power { shape: f64, swapped: bool },
    Concentrated(f64),
    // Log masses through each panel, in both directions. Reading the small
    // tail directly avoids subtracting two probabilities close to one.
    Panels(Vec<[f64; 2]>),
}

fn log_sum(a: f64, b: f64) -> f64 {
    a.max(b) + (-(a - b).abs()).exp().ln_1p()
}

impl MirrorDisk {
    /// Nonnegative finite mirror strengths. With both zero the angle is
    /// uniform. With either strength ½ the angular inverse is a closed form,
    /// up to floating-point evaluation. Other pairs use a table in *angle*
    /// or its concentrated limit, within two panel widths (π/8192 radians)
    /// apart from floating-point evaluation.
    ///
    /// On a quarter the angular density is `sin(θ)^(2a) cos(θ)^(2b)`,
    /// log-concave. Condition on the offset of θ in a panel of width h:
    /// the panel probabilities are proportional to the density on that
    /// shifted lattice. Increasing the offset decreases the likelihood
    /// ratio of later panels to earlier ones (concavity of log density),
    /// so every index quantile moves left. A shift of h just relabels the
    /// lattice by one. Thus every offset, and their continuous mixture,
    /// has its quantile within two widths of the interpolated midpoint rule.
    #[must_use]
    pub fn new(a: f64, b: f64) -> Option<Self> {
        if !(a.is_finite() && a >= 0.0 && b.is_finite() && b >= 0.0) {
            return None;
        }
        let scale = a.max(b).max(1.0);
        let total = a / scale + b / scale + 1.0 / scale;
        let radial = scale.recip() / total;
        let quarter = if a == 0.0 && b == 0.0 {
            Quarter::Uniform
        } else if a == 0.5 || b == 0.5 {
            let swapped = b != 0.5;
            Quarter::Power {
                shape: (if swapped { b } else { a }) + 0.5,
                swapped,
            }
        } else {
            Self::tabulated(a, b, radial)
        };
        Some(Self { radial, quarter })
    }

    fn tabulated(a: f64, b: f64, radial: f64) -> Quarter {
        if 746.0 * radial <= STEP * STEP {
            // Beta is the ratio of independent gammas. Chernoff on their
            // difference gives P(tail at x) <= exp(-n KL(p||x)), n=a+b+1,
            // p=(a+½)/n. Jensen gives KL >= -2 ln cos(θ-θp) >= (θ-θp)².
            // Even the smallest positive binary64 share exceeds exp(-746),
            // so *every interior quantile* is within one panel of θp here.
            let angle = (a + 0.5).sqrt().atan2((b + 0.5).sqrt());
            Quarter::Concentrated(angle / FRAC_PI_2)
        } else {
            let mut sums: Vec<_> = (0..PANELS)
                .map(|i| {
                    let (s, c) = ((i as f64 + 0.5) * STEP).sin_cos();
                    let log = 2.0 * (a * s.ln() + b * c.ln());
                    [log, log]
                })
                .collect();
            // Subtract a common log weight before summation: even the
            // largest lattice weight itself may be below the float range.
            let peak = sums.iter().map(|w| w[0]).fold(f64::NEG_INFINITY, f64::max);
            let mut tail = [f64::NEG_INFINITY; 2];
            for i in 0..PANELS {
                for (side, j) in [i, PANELS - 1 - i].into_iter().enumerate() {
                    tail[side] = log_sum(tail[side], sums[j][side] - peak);
                    sums[j][side] = tail[side];
                }
            }
            Quarter::Panels(sums)
        }
    }

    fn angle(&self, p: f64) -> f64 {
        if p == 0.0 || p == 1.0 {
            return p;
        }
        let sums = match &self.quarter {
            Quarter::Uniform => return p,
            Quarter::Power { shape, swapped } => {
                // sin²(θ) = p^(1/shape), or cos²(θ) = (1-p)^(1/shape).
                let log = if *swapped { -(-p).ln_1p() } else { -p.ln() };
                let t = log / shape;
                let leg = (-0.5 * t).exp();
                let other = if t < f64::MIN_POSITIVE {
                    // 1-exp(-t) = t to rounding here. Its square root
                    // can be representable even when t itself is not.
                    log.sqrt() / shape.sqrt()
                } else {
                    (-(-t).exp_m1()).sqrt()
                };
                return if *swapped {
                    other.atan2(leg)
                } else {
                    leg.atan2(other)
                } / FRAC_PI_2;
            }
            Quarter::Concentrated(at) => return *at,
            Quarter::Panels(sums) => sums,
        };
        let reverse = p > 0.5;
        let tail = |i: usize| {
            if reverse {
                sums[PANELS - 1 - i][1]
            } else {
                sums[i][0]
            }
        };
        let target = tail(PANELS - 1) + if reverse { (-p).ln_1p() } else { p.ln() };
        let mut lo = 0;
        let mut hi = PANELS - 1;
        while lo < hi {
            let mid = lo.midpoint(hi);
            if tail(mid) < target {
                lo = mid + 1
            } else {
                hi = mid
            }
        }
        let before = if lo == 0 {
            f64::NEG_INFINITY
        } else {
            tail(lo - 1)
        };
        let after = tail(lo);
        let fraction =
            (target - after).exp() * (before - target).exp_m1() / (before - after).exp_m1();
        let q = (lo as f64 + fraction.clamp(0.0, 1.0)) / PANELS as f64;
        if reverse { 1.0 - q } else { q }
    }

    /// The ordinary disk address of this weighted disk's turn and mass share.
    /// Keeping this address lets other disk readers see the same sites.
    #[must_use]
    pub fn shares(&self, [turn, order]: [f64; 2]) -> Option<[f64; 2]> {
        if !(0.0..=1.0).contains(&turn) || !(0.0..=1.0).contains(&order) {
            return None;
        }
        if matches!(self.quarter, Quarter::Uniform) {
            return Some([turn, order]);
        }
        let phase = 4.0 * turn;
        let quadrant = phase.floor();
        let local = phase - quadrant;
        let offset = if (quadrant as u8).is_multiple_of(2) {
            self.angle(local)
        } else {
            1.0 - self.angle(1.0 - local)
        };
        Some([(quadrant + offset) * 0.25, order.powf(self.radial)])
    }

    /// Place the two shares in the disk chart's plane and length units.
    #[must_use]
    pub fn place(&self, shares: [f64; 2]) -> Option<[f64; 3]> {
        Chart::Disk.place(&self.shares(shares)?)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn inverse_matches_integrated_quarter_laws() {
        for (a, b) in [(0.0, 0.5), (0.5, 0.0), (0.5, 0.5), (0.0, 0.0)] {
            let disk = MirrorDisk::new(a, b).unwrap();
            for p in [0.0, 1e-12, 0.001, 0.125, 0.5, 0.9, 1.0 - 1e-12, 1.0] {
                let exact = match (a, b) {
                    (0.0, 0.5) => f64::asin(p),
                    (0.5, 0.0) => 2.0 * f64::asin((0.5 * p).sqrt()),
                    (0.5, 0.5) if p > 0.5 => f64::acos((1.0 - p).sqrt()),
                    (0.5, 0.5) => f64::asin(p.sqrt()),
                    _ => FRAC_PI_2 * p,
                };
                assert!((disk.angle(p) * FRAC_PI_2 - exact).abs() <= 4.0 * f64::EPSILON);
            }
        }
    }

    /// Compare the general inverse (including its concentrated limit) with
    /// the integrated law on the half-strength lines, in both orientations.
    #[test]
    fn tabulated_angles_follow_the_half_strength_laws() {
        let switch = 746.0 / (STEP * STEP);
        let least = f64::from_bits(1);
        for strength in [
            0.0,
            0.25,
            1.0,
            7.25,
            1e4,
            1e8,
            0.99 * switch,
            1.01 * switch,
            1e15,
            f64::MAX,
        ] {
            let exact =
                [(strength, 0.5), (0.5, strength)].map(|(a, b)| MirrorDisk::new(a, b).unwrap());
            let tables = [(strength, 0.5), (0.5, strength)].map(|(a, b)| {
                let radial = 1.0 / (strength + 1.5);
                MirrorDisk {
                    radial,
                    quarter: MirrorDisk::tabulated(a, b, radial),
                }
            });
            for p in [
                least,
                1e-300,
                1e-12,
                0.001,
                0.125,
                0.5,
                0.9,
                1.0 - 1e-12,
                1.0 - 0.5 * f64::EPSILON,
            ] {
                for (law, table) in exact.iter().zip(&tables) {
                    assert!((law.angle(p) - table.angle(p)).abs() * FRAC_PI_2 <= 2.0 * STEP);
                }
            }
        }
        let sharp = MirrorDisk::new(0.5, f64::MAX).unwrap();
        // At the least share, p/(b+½) underflows but its square root does not.
        let tip = least.sqrt() / f64::MAX.sqrt() / FRAC_PI_2;
        assert!(sharp.angle(least).to_bits().abs_diff(tip.to_bits()) <= 1);
    }

    #[test]
    fn uniform_end_and_concentrated_limits() {
        let uniform = MirrorDisk::new(0.0, 0.0).unwrap();
        for t in [0.0, 0.1234, 0.25, 0.5, 0.75, 1.0] {
            let shares = [t, 0.375];
            assert_eq!(
                uniform.place(shares).unwrap().map(f64::to_bits),
                Chart::Disk.place(&shares).unwrap().map(f64::to_bits)
            );
        }
        for (a, b, p) in [
            (f64::MAX, f64::MAX, 0.5),
            (0.0, f64::MAX, 0.0),
            (f64::MAX, 0.0, 1.0),
        ] {
            let disk = MirrorDisk::new(a, b).unwrap();
            // The stated bound, two panels of the quarter's 8,192.
            assert!((disk.angle(0.5) - p).abs() <= 2.0 / PANELS as f64);
            assert_eq!(disk.shares([0.5, 0.0]).unwrap(), [0.5, 0.0]);
            assert_eq!(disk.shares([1.0, 1.0]).unwrap(), [1.0, 1.0]);
        }
    }
}
