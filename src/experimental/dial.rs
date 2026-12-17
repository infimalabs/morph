#![doc = ::core::include_str!("../../docs/proofs/dial.md")]

use crate::cubic::{CubicStep, Orientation};

/// Nearest `f64` to `3/∛2`, the charge where the dial conic is a unit circle.
/// Its curvature `4q³/27 − 1` is one in exact arithmetic.
///
/// ```
/// use morph::experimental::dial::{at, UNIT_CURVATURE_CHARGE};
/// let circle = at(UNIT_CURVATURE_CHARGE).unwrap();
/// assert!((circle.curvature() - 1.0).abs() < 4.0 * f64::EPSILON);
/// ```
pub const UNIT_CURVATURE_CHARGE: f64 = 2.381_101_577_952_299;

/// Canonical labeling of the hidden pair. Rapidity is dimensionless; the turn
/// stores a positive angle in radians. Unity is a limit, not a finite rapidity.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Height {
    Overdrawn(f64),
    Unity,
    Split(f64),
    Fold,
    Turn(f64),
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Chart {
    /// Forward, positive rest (never the Newton state of a running pump).
    pub rest: f64,
    /// Magnitude of the centered share: real unless `height` is `Turn`,
    /// where the canonical share is imaginary with positive imaginary part.
    pub center: f64,
    pub height: Height,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Error {
    InvalidInput,
    /// The mathematical result exists, but a required coordinate or its
    /// inverse is not sufficiently resolved by this binary64 calculation.
    Unrepresentable,
}

/// Read charge from a positive scalar in the **supplied** orientation.
/// Unity maps to zero in both; the observation alone cannot supply this tag.
pub fn charge(rest: f64, orientation: Orientation) -> Result<f64, Error> {
    if !rest.is_finite() || rest <= 0.0 {
        return Err(Error::InvalidInput);
    }
    let inv = 1.0 / rest;
    let q = match orientation {
        Orientation::Forward => (rest - 1.0) * (rest + 1.0 + inv),
        Orientation::Reciprocal => (1.0 - rest) * inv.mul_add(inv, 1.0 + inv),
    };
    q.is_finite().then_some(q).ok_or(Error::Unrepresentable)
}

/// Exact landmark by identity; the irrational fold charge has no `f64`
/// representation. The returned positive rest is rounded, as for `at`.
pub fn fold() -> Chart {
    Chart {
        rest: 4.0_f64.cbrt(),
        center: 0.0,
        height: Height::Fold,
    }
}

fn positive_rest(q: f64) -> Option<f64> {
    if let Some(step) = CubicStep::new(q, Orientation::Forward) {
        return step.scale().factor();
    }
    // From above the positive root, on the convex increasing branch. For
    // negative charge, 1/|q| has positive cubic residual in exact arithmetic.
    let mut r = if q < 0.0 { -1.0 / q } else { q.sqrt() + 1.0 };
    for _ in 0..16 {
        let shifted = r.mul_add(r, -q);
        let next = r - shifted.mul_add(r, -1.0) / r.mul_add(3.0 * r, -q);
        if next == r {
            break;
        }
        r = next;
    }
    Some(r)
}

/// Read the static split, with no pump ticks. Returns `Unrepresentable` rather
/// than guessing the regime at a lost coordinate. See DIAL.CHART.M/G below.
pub fn at(q: f64) -> Result<Chart, Error> {
    if !q.is_finite() {
        return Err(Error::InvalidInput);
    }
    if q == 0.0 {
        return Ok(Chart {
            rest: 1.0,
            center: 0.5,
            height: Height::Unity,
        });
    }
    // Keep the low part of q² for the center's magnitude near the fold.
    let sq = q * q;
    let high = sq.mul_add(q, -6.75);
    let low = q.mul_add(q, -sq) * q;
    let distance = (high + low).abs();
    if !distance.is_finite() || distance <= 4.0 * f64::EPSILON * (high.abs() + low.abs()) {
        return Err(Error::Unrepresentable);
    }
    let center = (distance / 27.0).sqrt();
    let p = q.abs() / 3.0;
    let cube_radius = p * p.sqrt();
    let height = if q < 0.0 {
        if center <= 0.5 {
            return Err(Error::Unrepresentable);
        }
        Height::Overdrawn((0.5 / cube_radius).asinh())
    } else if super::pump::below_fold(q) {
        if center >= 0.5 {
            return Err(Error::Unrepresentable);
        }
        Height::Split((center / cube_radius).asinh())
    } else {
        let angle = (2.0 * center).atan();
        if angle >= std::f64::consts::FRAC_PI_2 {
            return Err(Error::Unrepresentable);
        }
        Height::Turn(angle)
    };
    let double_radius = match height {
        Height::Overdrawn(h) => h.sinh(),
        Height::Split(h) => h.cosh(),
        Height::Turn(h) => h.cos(),
        Height::Unity | Height::Fold => unreachable!(),
    };
    let from_height = q.signum() * 3.0 * (0.5 / double_radius).cbrt().powi(2);
    if !from_height.is_finite() || (from_height - q).abs() > 2e-12 * q.abs() {
        return Err(Error::Unrepresentable);
    }
    let rest = positive_rest(q).ok_or(Error::Unrepresentable)?;
    let back = charge(rest, Orientation::Forward).map_err(|_| Error::Unrepresentable)?;
    if rest == 1.0 || (back - q).abs() > 32.0 * f64::EPSILON * q.abs().max(1.0) {
        return Err(Error::Unrepresentable);
    }
    Ok(Chart {
        rest,
        center,
        height,
    })
}

impl Chart {
    /// Curvature of this charge's conic, κ = −4c²: the sign of the
    /// Cardano discriminant read as geometry. Positive past the fold (turn,
    /// J² = −1), zero at it, negative before it (split, unity and
    /// overdrawn, K² = +1); exactly 1 where c = i/2, at q = 3/∛2.
    pub fn curvature(&self) -> f64 {
        match self.height {
            Height::Fold => 0.0,
            Height::Turn(_) => 4.0 * self.center * self.center,
            Height::Overdrawn(_) | Height::Unity | Height::Split(_) => {
                -4.0 * self.center * self.center
            }
        }
    }

    /// Place `share` on this charge's conic `x² + κy² = 2y`, the curve
    /// through the origin with unit curvature there and curvature κ =
    /// [`Chart::curvature`] as its Cayley–Klein constant. Share 0 and 1 are
    /// arc parameter ∓π and ½ is the origin: past the fold an ellipse (the
    /// unit circle about (0, 1) at κ = 1, traversed once), at the fold
    /// the parabola y = x²/2, before it a hyperbola branch. The point is
    /// (S_κ(φ), V_κ(φ)), the generalized sine and versine, so every frame of
    /// a charge sweep is one entire function of κ, continuous through the
    /// fold. See DIAL.CHART.C.
    pub fn place(&self, share: f64) -> Result<[f64; 2], Error> {
        if !share.is_finite() {
            return Err(Error::InvalidInput);
        }
        let phi = core::f64::consts::PI * (2.0 * share - 1.0);
        conic_point(self.curvature(), phi)
    }
}

/// Generalized sine and versine at arc parameter `phi`. The dial gets its
/// curvature from the cubic charge; the star walk gets it from a Coxeter trace.
pub(super) fn conic_point(kappa: f64, phi: f64) -> Result<[f64; 2], Error> {
    let scale = kappa.abs().sqrt();
    let sinc = |a: f64| {
        if a == 0.0 {
            1.0
        } else if kappa > 0.0 {
            a.sin() / a
        } else {
            a.sinh() / a
        }
    };
    let half = sinc(scale * phi / 2.0);
    let point = [phi * sinc(scale * phi), phi * phi / 2.0 * half * half];
    point
        .iter()
        .all(|coordinate| coordinate.is_finite())
        .then_some(point)
        .ok_or(Error::Unrepresentable)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The residual of `x² + κy² = 2y`, relative to the point's size.
    fn off(chart: &Chart, [x, y]: [f64; 2]) -> f64 {
        (x * x + chart.curvature() * y * y - 2.0 * y).abs() / (1.0 + x * x + y.abs())
    }

    const SHARES: [f64; 7] = [0.0, 0.1, 0.25, 0.5, 0.6, 0.9, 1.0];

    #[test]
    fn curvature_follows_the_sign_of_c_squared() {
        for k in -40..=40 {
            let q = f64::from(k) / 10.0;
            let chart = at(q).unwrap();
            let c2 = -crate::cubic::real_discriminant([-1., -q, 0.]) / 108.0;
            let kappa = chart.curvature();
            assert!((kappa + 4.0 * c2).abs() < 1e-12 * (1.0 + c2.abs()), "{q}");
            for share in SHARES {
                let point = chart.place(share).unwrap();
                assert!(off(&chart, point) < 1e-12, "{q} {share} {point:?}");
            }
        }
        assert_eq!(fold().curvature(), 0.0);
    }

    #[test]
    fn circle_past_the_fold() {
        let chart = at(UNIT_CURVATURE_CHARGE).unwrap();
        assert!(matches!(chart.height, Height::Turn(_)));
        assert!((chart.curvature() - 1.0).abs() < 1e-12);
        for share in SHARES {
            let [x, y] = chart.place(share).unwrap();
            assert!((x.hypot(y - 1.0) - 1.0).abs() < 1e-12, "{share}");
        }
        // The circle closes: its two ends meet at the top.
        let [start, end] = [0.0, 1.0].map(|share| chart.place(share).unwrap());
        assert!((start[0] - end[0]).abs() < 1e-12 && (start[1] - 2.0).abs() < 1e-12);
        // Further past the fold, a smaller ellipse wraps more than once.
        assert!(at(3.0).unwrap().curvature() > 1.0);
    }

    #[test]
    fn parabola_at_the_fold() {
        let chart = fold();
        for share in SHARES {
            let [x, y] = chart.place(share).unwrap();
            assert_eq!(x, core::f64::consts::PI * (2.0 * share - 1.0));
            assert!((y - x * x / 2.0).abs() < 1e-15 * (1.0 + y), "{share}");
        }
        // The binary64 charges beside the fold land on either side of it.
        let q = crate::experimental::pump::FOLD_CHARGE;
        let [below, above] = [q * (1.0 - 1e-9), q * (1.0 + 1e-9)].map(|q| at(q).unwrap());
        assert!(below.curvature() < 0.0 && above.curvature() > 0.0);
        let ends = [below, above].map(|chart| chart.place(1.0).unwrap());
        assert!(
            (ends[0][1] - ends[1][1]).abs() < 1e-6,
            "continuous through the fold"
        );
    }

    #[test]
    fn hyperbola_before_the_fold() {
        // Unity: c = 1/2, the rectangular hyperbola x² − y² = 2y.
        let unity = at(0.0).unwrap();
        assert_eq!(unity.curvature(), -1.0);
        let [x, y] = unity.place(1.0).unwrap();
        assert!((x - core::f64::consts::PI.sinh()).abs() < 1e-12);
        assert!((y - (core::f64::consts::PI.cosh() - 1.0)).abs() < 1e-12);
        for q in [-3.0, 1.0, 1.8] {
            let chart = at(q).unwrap();
            assert!(chart.curvature() < 0.0, "{q}");
            // One branch: y never goes negative, and x keeps rising.
            let xs = SHARES.map(|share| chart.place(share).unwrap());
            assert!(
                xs.windows(2)
                    .all(|pair| pair[0][0] < pair[1][0] && pair[1][1] >= 0.0)
            );
        }
    }

    #[test]
    fn refuses_what_it_cannot_place() {
        assert_eq!(fold().place(f64::NAN), Err(Error::InvalidInput));
        assert_eq!(at(-1e10).unwrap().place(1.0), Err(Error::Unrepresentable));
    }

    /// The rim `2π f(r)` and area `2π a(r)` of a geodesic disk of radius `r`
    /// in curvature `kappa`, from the polar metric `dr² + f² dθ²`: the
    /// Jacobi equation `f'' = −κf` from `f(0) = 0, f'(0) = 1`, with
    /// `a' = f`, stepped by fourth-order Runge–Kutta.
    fn geodesic_disk(kappa: f64, r: f64) -> [f64; 2] {
        const STEPS: u32 = 4096;
        let h = r / f64::from(STEPS);
        let slope = |[f, df, _]: [f64; 3]| [df, -kappa * f, f];
        let ahead = |y: [f64; 3], d: [f64; 3], by: f64| core::array::from_fn(|i| y[i] + by * d[i]);
        let mut y = [0.0, 1.0, 0.0];
        for _ in 0..STEPS {
            let k1 = slope(y);
            let k2 = slope(ahead(y, k1, h / 2.0));
            let k3 = slope(ahead(y, k2, h / 2.0));
            let k4 = slope(ahead(y, k3, h));
            y = core::array::from_fn(|i| y[i] + h / 6.0 * (k1[i] + 2.0 * (k2[i] + k3[i]) + k4[i]));
        }
        [
            2.0 * core::f64::consts::PI * y[0],
            2.0 * core::f64::consts::PI * y[2],
        ]
    }

    /// Before the cut locus, reversing the arc reverses x, not the
    /// circumference or the area of the disk of radius |φ|.
    #[test]
    fn a_disk_of_any_curvature_has_the_conic_for_its_rim_and_area() {
        use core::f64::consts::PI;
        // κ = (4q³ − 27)/27, so q = ∛(27(κ + 1)/4).
        for want in [-1.0, -0.25, 0.0, 0.5, 1.0] {
            let chart = if want == 0.0 {
                fold()
            } else {
                at((27.0 * (want + 1.0) / 4.0_f64).cbrt()).unwrap()
            };
            let kappa = chart.curvature();
            assert!((kappa - want).abs() < 1e-12, "{want}: {kappa}");
            // Radii up to π, where the disk of curvature one closes.
            for r in [0.25, 0.5, 1.0, PI / 2.0, 2.0, 3.0, PI] {
                let [c, a] = geodesic_disk(kappa, r);
                for sign in [-1.0, 1.0] {
                    let [x, y] = chart.place((sign * r / PI + 1.0) / 2.0).unwrap();
                    assert!((2.0 * PI * x - sign * c).abs() <= 1e-9, "{want} {r}: {x}");
                    assert!((2.0 * PI * y - a).abs() <= 1e-9, "{want} {r}: {y}");
                }
                assert!((c * c - (4.0 * PI * a - kappa * a * a)).abs() <= 1e-9);
            }
        }
    }
}
