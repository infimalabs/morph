//! Bend the axis of a family of circles while opening its poles. The first
//! share stays periodic; it never has to cut open, flatten and roll up again.

use morph::experimental::bend::Chart;
use std::f64::consts::{FRAC_PI_2, PI};
use std::sync::LazyLock;

/// One sweep from a bowl, sphere or solid ball to the horn torus.
#[derive(Clone, Copy, Debug)]
pub struct Frame {
    t: f64,
    cos: f64,
    h: f64,
    m: f64,
    scale: f64,
    end: f64,
    solid: bool,
    density: f64,
    tail: f64,
    mass: f64,
}

// Mass within height d of a pole, and its derivative. Integrate from
// q = 1−d to 1, factoring out d rather than subtracting nearby primitives.
fn integral(solid: bool, k: f64, d: f64) -> (f64, f64) {
    let q = 1. - d;
    if solid {
        (d * (1. - k * (1. + q + q * q) / 3.), 1. - k * q * q)
    } else if k == 0. {
        (d, 1.)
    } else {
        // For A=asin(√k), B=asin(q√k), tan((A−B)/2) = d√k/(cos A + cos B).
        let root = k.sqrt();
        let slope = (1. - k * q * q).sqrt();
        let sum = (1. - k).sqrt() + slope;
        let chord = d * (slope - k * (1. + q) / sum);
        (0.5 * chord + (root * d / sum).atan() / root, slope)
    }
}

impl Frame {
    #[must_use]
    pub fn new(from: Chart, to: Chart, progress: f64) -> Option<Self> {
        if to != Chart::Torus || !(0.0..=1.).contains(&progress) {
            return None;
        }
        let (t, cos) = (FRAC_PI_2 * progress).sin_cos();
        // The bowl initially ends at the equator, the sphere at the far pole.
        let end = match from {
            Chart::Bowl => t,
            Chart::Sphere | Chart::Ball => 1.,
            _ => return None,
        };
        let h = 1. + (PI - 1.) * t;
        let b = cos.powi(4);
        let m = b / (h * h);
        let k = b * (1. - m);
        let full = integral(false, k, 1.).0;
        let tail = if end == 1. {
            0.
        } else {
            integral(false, k, 1. - end).0
        };
        let skin = 2. * full - tail;
        // Surface area 2π h ∫sqrt(1−k q²) dq, rescaled to 4.
        let scale = (2. / (PI * h * skin)).sqrt();
        let solid = from == Chart::Ball;
        let (density, mass) = if solid {
            // Integrate the volume derivative in λ from t to 1, cancelling
            // the common factor (1−t) even at the final surface.
            let a = (1. - m) * (1. + t) / 2.;
            let c = m * (1. + t + t * t) / 3.;
            let k = b * a / (a + c);
            (k, 2. * integral(true, k, 1.).0)
        } else {
            (k, skin)
        };
        Some(Self {
            t,
            cos,
            h,
            m,
            scale,
            end,
            solid,
            density,
            tail,
            mass,
        })
    }

    // Solve from the nearer pole. Keep 1−q² separately: even if q rounds
    // to ±1, d(2−d) still resolves the radius of the requested parallel.
    fn latitude(&self, v: f64) -> (f64, f64) {
        if v == 0. {
            return (-1., 0.);
        }
        if v == 1. {
            return (self.end, (1. - self.end) * (1. + self.end));
        }
        let south = v * self.mass;
        let north = (1. - v) * self.mass + self.tail;
        let target = south.min(north);
        // The slope increases from at least 1−k to 1. Start above the
        // root so the Newton steps decrease toward it.
        let mut d = (target / (1. - self.density)).min(1.);
        for _ in 0..6 {
            let (mass, slope) = integral(self.solid, self.density, d);
            let step = (mass - target) / slope;
            d -= step;
            if step.abs() <= 2. * f64::EPSILON * d {
                break;
            }
        }
        let q = if south < north { d - 1. } else { 1. - d };
        (q, d * (2. - d))
    }

    // Invert a λ² + c λ³ on [t, 1]. Either term alone gives an upper
    // bound; the tighter of the two is at most sqrt(2) times the root.
    fn layer(&self, r2: f64, w: f64) -> f64 {
        if !self.solid || w == 1. || self.t == 1. {
            return 1.;
        }
        if w == 0. {
            return self.t;
        }
        if self.m == 1. {
            return w.cbrt();
        }
        let a = (1. - self.m) * r2 / 2.;
        let c = self.m / 3.;
        let low = self.t * self.t * (a + c * self.t);
        let mass = (1. - w) * low + w * (a + c);
        let mut l = (mass / a).sqrt().min((mass / c).cbrt()).min(1.);
        for _ in 0..6 {
            let step = (l * l * (a + c * l) - mass) / (l * (2. * a + 3. * c * l));
            l -= step;
            if step.abs() <= 2. * f64::EPSILON * l {
                break;
            }
        }
        l.clamp(self.t, 1.)
    }

    pub(super) fn measure(&self) -> (usize, f64) {
        if !self.solid {
            return (2, 4.);
        }
        // Restore the common factor cancelled when normalizing latitude.
        let a = (1. - self.m) * self.cos.powi(2) / 2.;
        let c = self.m * (1. - self.t.powi(3)) / 3.;
        (
            3,
            2. * PI * self.h * self.scale.powi(3) * self.mass * (a + c),
        )
    }

    // There is also no global overlap before closure (apart from the periodic
    // label). Fix x and distance R to the bend axis. With p=λq, the radial
    // component D=d+λr cos φ is positive. Then
    // D²=R²−(mh p)²,  λ²=(D−d)²+x²+b p².
    // λ increases with |p|. The polar angle αp/λ + asin(mh p/R), α=ht(1−m),
    // stays within ±h since m≤(1−t)². Its derivative times Dλ³ is
    // αD[(D−d)²+x²] + mh λ³[1+αmh (D−d)q²/λ] > 0:
    // |D−d|≤λ and αmh q²=t(1−m)bq²<1. Thus the angle identifies p,
    // then λ,q and φ.
    // For the skin restrict λ to 1. At closure d=1 the inner edge pinches
    // and the two end rings agree; the argument no longer applies.
    /// With N the outward radial unit and T its angle derivative, place
    ///
    /// `d(N−N₀) + λ [m h q T + r (cos φ N + sin φ X)]`,
    ///
    /// then scale and lift by one scaled unit. Here d=1/t, r²=1−bq²,
    /// ψ=h t (1−m) q turns N. The tangent offset is essential: differentiating
    /// at λ=1 gives area h sqrt(1−b(1−m)q²) (1+e cos φ), e=t(1−m)r.
    /// On the solid, the volume derivative instead is
    /// `h λ [(1−m)r²+λm] (1+e cos φ)` with the adjusted e below. Kepler's
    /// area turn cancels the last factor in both. The third share remains
    /// available when the layer thickness goes to zero.
    #[must_use]
    pub fn place(&self, [u, v, w]: [f64; 3]) -> [f64; 3] {
        let (q, parallel) = self.latitude(v);
        let r2 = parallel + (q * self.t).powi(2) * (2. - self.t * self.t);
        let r = r2.sqrt();
        let l = self.layer(r2, w);
        let a = 1. - self.m;
        let mut e = self.t * a * r;
        if l < 1. && e != 0. {
            e *= l * (a * r2 + self.m) / (a * r2 + l * self.m);
        }
        let (sin_phi, cos_phi) = super::direct::longitude(u, e);
        let radial = l * r * cos_phi;
        let along = l * self.m * self.h * q;
        let run = self.h * a * q;
        let psi = self.t * run;
        let (sin, cos) = psi.sin_cos();
        // Resolve d(N−N₀) at zero curvature without subtracting cosines.
        let rise = if cos > 0. {
            sin * sin / (1. + cos)
        } else {
            1. - cos
        };
        let (arc_y, arc_z) = if self.t == 0. {
            (0., 0.)
        } else {
            (rise / self.t, sin / self.t)
        };
        let y = arc_y + along * sin - radial * cos;
        let z = arc_z + along * cos + radial * sin;
        // Turn the frame itself: at departure T₀ is +Y, at arrival +Z.
        [
            self.scale * l * r * sin_phi,
            self.scale * (1. + self.t * y + self.cos * z),
            self.scale * (self.t * z - self.cos * y + self.t * self.cos),
        ]
    }
}

/// Fixed envelope for the entire sweep. Bound intervals, not sampled dots.
#[must_use]
pub fn bounds(from: Chart, _to: Chart) -> [f64; 6] {
    static BOWL: LazyLock<[f64; 6]> = LazyLock::new(|| envelope(true));
    static FULL: LazyLock<[f64; 6]> = LazyLock::new(|| envelope(false));
    if from == Chart::Bowl { *BOWL } else { *FULL }
}

fn envelope(bowl: bool) -> [f64; 6] {
    let mut extent = [0_f64; 6];
    for i in 0..32 {
        let lo = i as f64 / 32.;
        let hi = (i + 1) as f64 / 32.;
        let h = |t: f64| 1. + (PI - 1.) * t;
        let b = |t: f64| (1. - t * t).powi(2);
        let a = 1. - b(hi) / h(hi).powi(2);
        // sqrt(1−kq²) ≥ 1−kq² and the mean of q² is at most 1/3.
        let span = if bowl { 1. + lo } else { 2. };
        let scale = (2. / (PI * h(lo) * span * (1. - b(lo) * a / 3.))).sqrt();
        // The bracketed vector has squared norm 1−b(1−m)q² ≤ 1.
        // Bound the arc by its length and by its enclosing circle:
        // after rotation its centre has (y,z) = (1, −cos/t).
        let run = h(hi) * a;
        let low = run.min(1. / lo - 1.);
        let high = run.min(1. / lo + 1.);
        let back = run.min((1. + (1. - lo * lo).sqrt()) / lo);
        let front = hi / (1. + (1. - hi * hi).sqrt());
        // Depth also follows the bend centre partway (+t cos).
        let near = lo * (1. - hi * hi).sqrt();
        let far = hi * (1. - lo * lo).sqrt();
        for (bound, size) in
            extent
                .iter_mut()
                .zip([1., low, 1. + back - near, 1., 2. + high, 1. + front + far])
        {
            *bound = bound.max(scale * size);
        }
    }
    let [x, y, z, u, v, w] = extent;
    [-x, -y, -z, u, v, w]
}

#[cfg(test)]
mod tests {
    use super::*;

    const SOURCES: [Chart; 3] = [Chart::Bowl, Chart::Sphere, Chart::Ball];

    fn delta(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
        std::array::from_fn(|i| a[i] - b[i])
    }

    fn cross([x, y, z]: [f64; 3], [a, b, c]: [f64; 3]) -> [f64; 3] {
        [y * c - z * b, z * a - x * c, x * b - y * a]
    }

    fn length([x, y, z]: [f64; 3]) -> f64 {
        x.hypot(y).hypot(z)
    }

    #[test]
    fn tiny_parallel_survives_departure_from_the_pole() {
        for from in SOURCES {
            for v in [0., 2.0_f64.powi(-55), 1e-14, 1e-9] {
                // At a quarter turn the x coordinate is the ring radius
                // at rest, independent of the frame's tilt and translation.
                let shares = [0.75, v, 1.];
                let radius = from.place(&shares).unwrap()[0];
                for progress in [0., 1e-18, 1e-14] {
                    let frame = Frame::new(from, Chart::Torus, progress).unwrap();
                    let x = frame.place(shares)[0];
                    assert!((x - radius).abs() <= 1e-13 * radius + 3. * progress);
                }
            }
        }
    }

    #[test]
    fn both_limits_carry_every_share_in_one_envelope() {
        let near = 1e-9;
        let edge = [0., near, 0.17, 0.5, 0.84, 1. - near, 1.];
        for from in SOURCES {
            let bounds = bounds(from, Chart::Torus);
            for p in [
                0.,
                1e-7,
                0.001,
                0.08,
                0.3,
                0.5,
                0.75,
                0.91,
                0.999,
                1. - 1e-7,
                1.,
            ] {
                let frame = Frame::new(from, Chart::Torus, p).unwrap();
                for v in edge {
                    for w in [0., near, 0.5, 1.] {
                        let seam = frame.place([0., v, w]);
                        for u in edge {
                            let shares = [u, v, w];
                            let point = frame.place(shares);
                            for i in 0..3 {
                                assert!(
                                    (bounds[i]..=bounds[i + 3]).contains(&point[i]),
                                    "{from:?} {p} {point:?}"
                                );
                            }
                            // The first turn meets continuously, with a cube-root
                            // modulus at the horn where its area derivative vanishes.
                            let gap = u.min(1. - u);
                            if gap <= near {
                                assert!(length(delta(point, seam)) <= 4. * gap.cbrt() + 1e-14);
                            }
                            for (chart, dt) in [(from, p), (Chart::Torus, 1. - p)] {
                                if dt <= 1e-6 {
                                    let expected = chart.place(&shares).unwrap();
                                    let err = length(delta(point, expected));
                                    assert!(
                                        err < 1e-13 + 12. * dt,
                                        "{from:?} {p} {shares:?}: {point:?} vs {expected:?}"
                                    );
                                }
                            }
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn poles_open_on_distinct_tilted_rings_before_the_ends_meet() {
        for from in SOURCES {
            for p in [0.01, 0.25, 0.5, 0.75, 0.99] {
                let f = Frame::new(from, Chart::Torus, p).unwrap();
                let diameter = |v| delta(f.place([0.5, v, 1.]), f.place([0., v, 1.]));
                let start = diameter(0.);
                let middle = diameter(0.5);
                // A cylinder has parallel equal diameters. A flat sheet
                // cannot contain two circles with different normal planes.
                assert!(length(start) > 0. && length(start) < length(middle));
                assert!(length(cross(start, middle)) > 1e-7);
                assert!(length(delta(f.place([0.5, 0., 1.]), f.place([0.5, 1., 1.]))) > 1e-6);
            }
        }
    }

    #[test]
    fn differential_measure_is_uniform_and_keeps_its_orientation() {
        // Integrate the unscaled solid in φ, λ, q. The cosine vanishes;
        // ∫r² dq = 2(1−b/3). This volume is NOT a constant target:
        // it starts at 4/(3√π) and disappears on the horn.
        for from in SOURCES {
            for p in [0., 0.01, 0.125, 0.37, 0.63, 0.85, 0.98, 1.] {
                let f = Frame::new(from, Chart::Torus, p).unwrap();
                let b = (1. - f.t * f.t).powi(2);
                let volume = 4.
                    * PI
                    * f.h
                    * f.scale.powi(3)
                    * ((1. - f.m) * (1. - b / 3.) * (1. - f.t * f.t) / 2.
                        + f.m * (1. - f.t.powi(3)) / 3.);
                for [u, v, w] in [
                    [0.023, 0.006, 0.04],
                    [0.25, 0.82, 0.51],
                    [0.5, 0.5, 0.75],
                    [0.986, 0.997, 0.99],
                ] {
                    let derivative = |axis: usize| {
                        let mut s = [u, v, w];
                        let step = 1e-6;
                        s[axis] += step;
                        let plus = f.place(s);
                        s[axis] -= 2. * step;
                        delta(plus, f.place(s)).map(|x| x / (2. * step))
                    };
                    let normal = cross(derivative(0), derivative(1));
                    if from == Chart::Ball && p < 1. {
                        let det: f64 = normal
                            .into_iter()
                            .zip(derivative(2))
                            .map(|(a, b)| a * b)
                            .sum();
                        assert!(
                            det > 0. && (det / volume - 1.).abs() < 2e-6,
                            "{p} {u} {v} {w}: {det} vs {volume}"
                        );
                    } else {
                        assert!(
                            (length(normal) - 4.).abs() < 1e-6,
                            "{from:?} {p} {u} {v}: {normal:?}"
                        );
                        assert_eq!(length(derivative(2)), 0.);
                    }
                }
            }
        }
    }
}
