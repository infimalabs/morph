mod together;

use super::{BOWL, Bend, Chart, DISK, PI, Route, rise, sinc};
use std::sync::LazyLock;

// Order: min x,y,z, then max x,y,z. Every endpoint chart is symmetric in x,z.
fn extent(x: f64, bottom: f64, top: f64, z: f64) -> [f64; 6] {
    [-x, bottom, -z, x, top, z]
}

fn union(a: [f64; 6], b: [f64; 6]) -> [f64; 6] {
    core::array::from_fn(|i| {
        if i < 3 {
            a[i].min(b[i])
        } else {
            a[i].max(b[i])
        }
    })
}

impl Chart {
    fn bounds(self) -> [f64; 6] {
        let r = 1.0 / PI;
        match self {
            Self::Line => extent(1., 0., 0., 0.),
            Self::Square => extent(1., 0., 0., 1.),
            Self::Circle => extent(r, 0., 2. * r, 0.),
            Self::Cylinder => extent(r, 0., 2. * r, 1.),
            Self::Torus => extent(r, 0., 4. * r, 2. * r),
            Self::Disk => extent(DISK, 0., 0., DISK),
            Self::Bowl => extent(DISK * BOWL, 0., DISK * BOWL, DISK * BOWL),
            Self::Sphere | Self::Ball | Self::Shadow => extent(DISK / 2., 0., DISK, DISK / 2.),
            Self::Cube => extent(1., -1., 1., 1.),
        }
    }
}

// Maximum of a single smooth lobe, including its endpoints. Ternary
// subdivision reduces its argument interval below binary64 resolution.
fn peak(mut lo: f64, mut hi: f64, f: impl Fn(f64) -> f64) -> f64 {
    let mut best = f(lo).max(f(hi));
    for _ in 0..96 {
        let step = (hi - lo) / 3.;
        let (a, b) = (lo + step, hi - step);
        let (left, right) = (f(a), f(b));
        best = best.max(left).max(right);
        if left < right { lo = a } else { hi = b }
    }
    best
}

impl Bend {
    /// Axis-aligned bounds over all shares and all amounts, in [`Bend::place`]
    /// coordinates: `[min_x, min_y, min_z, max_x, max_y, max_z]`. Faces are
    /// extrema of the continuous geometry to floating-point precision.
    #[must_use]
    pub fn bounds(self) -> [f64; 6] {
        let [a, b] = self.ends().map(Chart::bounds);
        let mut bounds = union(a, b);
        match self {
            Self::Roll | Self::Tube => {
                // At fixed curvature k, the top is the rise of the arc tip.
                static TOP: LazyLock<f64> = LazyLock::new(|| peak(0., PI, |k| rise(1., k)));
                bounds[4] = *TOP;
            }
            Self::Torus => {
                // At curvature k the cylinder has radius r about its bending
                // axis. The highest tip is on the inner or outer generator
                // according to the sign of cos(k). The farthest z is on the
                // outer generator at angle min(k, π/2); beyond π/2 its
                // distance 1/k+r decreases.
                static EXTREMES: LazyLock<(f64, f64)> = LazyLock::new(|| {
                    let r = 1. / PI;
                    let top = |k: f64| rise(1., k) + r * (1. + k.cos().abs());
                    (
                        peak(0., PI / 2., top).max(peak(PI / 2., PI, top)),
                        peak(0., PI / 2., |k| sinc(k) + r * k.sin()),
                    )
                });
                let (y, z) = *EXTREMES;
                bounds[4] = y;
                bounds[2] = -z;
                bounds[5] = z;
            }
            Self::Fan => {
                // At half-angle k the lateral support is the outer radius
                // times sin(min(k, π/2)); that radius decreases past π/2.
                // The back is the inner corner up to π/2, the outer corner
                // thereafter. Use the placement itself for the translating
                // centroid. The forward rim reaches its maximum on the disk.
                static EXTREMES: LazyLock<(f64, f64)> = LazyLock::new(|| {
                    let corner = |amount, radial| Bend::Fan.place(&[1., radial], amount).unwrap();
                    let x = peak(0., 0.5, |a| corner(a, 1.)[0]);
                    let back = peak(0., 0.5, |a| -corner(a, 0.)[2])
                        .max(peak(0.5, 1., |a| -corner(a, 1.)[2]));
                    (x, back)
                });
                let (x, back) = *EXTREMES;
                bounds[0] = -x;
                bounds[3] = x;
                bounds[2] = -back;
            }
            // Thickenings stay inside their final chart; for a spherical
            // cap the widest parallel shrinks and the height grows.
            _ => {}
        }
        bounds
    }
}

impl Route {
    /// Union of the boxes of the successive legs of [`Route::place`], or the
    /// chart's own box when stationary. Simultaneous [`Route::together`]
    /// motions can leave this box.
    #[must_use]
    pub fn bounds(&self) -> [f64; 6] {
        self.legs()
            .iter()
            .map(|leg| leg.bend.bounds())
            .reduce(union)
            .unwrap_or_else(|| self.from().bounds())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_face_holds_the_bend_and_is_reached() {
        for bend in Bend::ALL {
            let bounds = bend.bounds();
            let mut observed = [f64::INFINITY; 6];
            observed[3..].fill(f64::NEG_INFINITY);
            for t in 0..=64 {
                for a in 0..=64 {
                    for b in 0..=16 {
                        for c in [0., 1.] {
                            let shares = [f64::from(a) / 64., f64::from(b) / 16., c];
                            let point = bend.place(&shares, f64::from(t) / 64.).unwrap();
                            for (j, v) in point.into_iter().enumerate() {
                                assert!(
                                    bounds[j] - 1e-12 <= v && v <= bounds[j + 3] + 1e-12,
                                    "{bend:?} {point:?} {bounds:?}"
                                );
                                observed[j] = observed[j].min(v);
                                observed[j + 3] = observed[j + 3].max(v);
                            }
                        }
                    }
                }
            }
            assert!(
                observed
                    .into_iter()
                    .zip(bounds)
                    .all(|(p, q)| (p - q).abs() < 0.01),
                "{bend:?} {observed:?} {bounds:?}"
            );
        }
    }

    #[test]
    fn reversed_routes_hold_the_same_sweeps_and_stays_only_the_chart() {
        let sweep = union(Bend::Fan.bounds(), Bend::Cup.bounds());
        for [from, to] in [[Chart::Square, Chart::Bowl], [Chart::Bowl, Chart::Square]] {
            assert_eq!(from.route(to).bounds(), sweep);
        }
        assert_eq!(
            Chart::Line.route(Chart::Line).bounds(),
            [-1., 0., 0., 1., 0., 0.]
        );
    }
}
