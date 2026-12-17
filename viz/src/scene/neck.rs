//! Bend the disk's concentric circles into the circular sections of a horn.
//!
//! Work in lengths multiplied by π. Write N(ψ) for a rotating unit vector
//! in the yz plane. Up to a common translation each section is
//! `r sinφ X + (R + r cosφ) N(ψ)`. For radial share v take
//!
//! ```text
//! r² = b² + 4π C v,    R² = b⁻² + 4π C v,    ψ' = 2π S/(r R).
//! ```
//!
//! Thus R² − r² is fixed within a frame. Since r r' = R R' = 2π C and
//! C² + S² = 1, the area per (φ,v) is
//! `r hypot(r' + R' cosφ, (R + r cosφ) ψ') = 2π(1 + r/R cosφ)`.
//! Laying longitude u by the torus's Kepler law φ + (r/R)sinφ = π(2u−1)
//! cancels that factor. Returning to world units gives area 4 per (u,v).
//!
//! Until b=1, R>r and ψ traverses less than one turn: rR ≥ 1 and S<1.
//! The polar direction about the common axis therefore identifies v. At
//! b=1 the two ends meet and all inner tangencies become the horn point.

use core::f64::consts::{FRAC_2_SQRT_PI, PI};
use morph::experimental::bend::Chart;

#[derive(Clone, Copy, Debug)]
pub struct Frame {
    b: f64,
    c: f64,
    spread: f64,
    swing: f64,
    mid_r: f64,
    mid_l: f64,
}

impl Frame {
    pub fn new(from: Chart, to: Chart, t: f64) -> Option<Self> {
        if (from, to) != (Chart::Disk, Chart::Torus) || !(0.0..=1.0).contains(&t) {
            return None;
        }
        // Turn the middle radius from +z to −y. b opens the inner circle
        // linearly; C=c² closes quadratically. In particular 1−(r/R)² =
        // c²(1+b²)/(bR)², so even the largest Kepler speed |e'|/√(1−e²)
        // stays bounded at the closing seam (e=r/R).
        let length = t.hypot(1.0 - t);
        let (b, c) = (t / length, (1.0 - t) / length);
        let spread = 4.0 * PI * c * c;
        Some(Self {
            b,
            c,
            spread,
            swing: b * (1.0 + c * c).sqrt(),
            mid_r: (b * b + spread / 2.0).sqrt(),
            mid_l: (1.0 + b * b * spread / 2.0).sqrt(),
        })
    }

    pub fn place(&self, [u, v, _]: [f64; 3]) -> [f64; 3] {
        let Self {
            b,
            c,
            spread,
            swing,
            mid_r,
            mid_l,
        } = *self;
        // L=bR remains finite even on the disk. Never construct the
        // diverging centre; subtract the middle section's centre first.
        let r = (b * b + spread * v).sqrt();
        let l = (1.0 + b * b * spread * v).sqrt();
        let (sin_phi, cos_phi) = super::direct::longitude(u, b * r / l);
        let radial = r * cos_phi;
        let delta = (v - 0.5) / (l + mid_l);
        let offset = b * spread * delta + radial;

        // Integrating ψ' from the middle gives 2S/C atanh((r−rₘ)/(R+Rₘ)).
        // Rationalize r−rₘ and keep ψ/(2b) to cover both C=0 and b=0.
        let w = 4.0 * PI * delta / (r + mid_r);
        let z = b * c * c * w;
        let half = swing * w * if z == 0.0 { 1.0 } else { z.atanh() / z };
        let angle = b * half;
        let (sin, cos) = angle.sin_cos();
        let chord = 2.0 * (l + b * radial) * half * if angle == 0.0 { 1.0 } else { sin / angle };
        let normal = offset - chord * sin;
        let tangent = chord * cos;
        [
            r * sin_phi / PI,
            (b - b * normal + c * tangent) / PI,
            (c * normal + b * tangent) / PI,
        ]
    }
}

/// The outer radius is largest on the disk. The yz support is enclosed
/// over continuous intervals of b and v in `camera_contains_whole_sections`.
pub fn bounds(_: Chart, _: Chart) -> [f64; 6] {
    [-FRAC_2_SQRT_PI, -0.55, -1.35, FRAC_2_SQRT_PI, 1.65, 1.35]
}

#[cfg(test)]
mod tests {
    use super::*;
    use Chart::{Disk, Torus};

    fn frame(t: f64) -> Frame {
        Frame::new(Disk, Torus, t).unwrap()
    }

    fn distance(a: [f64; 3], b: [f64; 3]) -> f64 {
        (a[0] - b[0]).hypot(a[1] - b[1]).hypot(a[2] - b[2])
    }

    #[test]
    fn closed_longitudes_land_without_a_rim_or_horn_rush() {
        let bounds = bounds(Disk, Torus);
        for v in [0.0, 1e-18, 1e-14, 0.1, 0.5, 0.9, 1.0 - 1e-14, 1.0] {
            for i in 0..=32 {
                let f = frame(i as f64 / 32.0);
                assert!(distance(f.place([0.0, v, 0.0]), f.place([1.0, v, 0.0])) < 1e-14);
                for u in [0.0, 1e-14, 0.1, 0.5, 0.75, 1.0 - 1e-14, 1.0] {
                    let p = f.place([u, v, 0.0]);
                    assert!((0..3).all(|k| (bounds[k]..=bounds[k + 3]).contains(&p[k])));
                }
            }
            for (chart, t) in [(Disk, 0.0), (Torus, 1.0)] {
                for u in [0.0, 1e-18, 1e-9, 0.125, 0.5, 0.98, 1.0 - 1e-14, 1.0] {
                    let s = [u, v, 0.0];
                    let end = chart.place(&s).unwrap();
                    assert!(distance(frame(t).place(s), end) < 1e-13, "{chart:?} {s:?}");
                    for h in [1e-3, 1e-5, 1e-7] {
                        assert!(distance(frame((t - h).abs()).place(s), end) < 5.0 * h);
                    }
                }
            }
        }
    }

    #[test]
    fn every_patch_keeps_its_area_and_sections_keep_their_order() {
        let h = 1e-6;
        for t in [0.0, 0.01, 0.25, 0.5, 0.75, 0.99, 1.0] {
            let f = frame(t);
            for u in [0.01, 0.2, 0.5, 0.875] {
                let mut last = f64::NEG_INFINITY;
                for v in [0.01, 0.125, 0.5, 0.9, 0.99] {
                    let p = |u, v| f.place([u, v, 0.0]);
                    let du = p(u + h, v);
                    let dv = p(u, v + h);
                    let a = p(u - h, v);
                    let d = p(u, v - h);
                    let [x, y, z] = core::array::from_fn(|i| (du[i] - a[i]) / (2.0 * h));
                    let [l, m, n] = core::array::from_fn(|i| (dv[i] - d[i]) / (2.0 * h));
                    let area = (y * n - z * m).hypot(z * l - x * n).hypot(x * m - y * l);
                    assert!((area - 4.0).abs() < 1e-6, "{t} {u} {v}: {area}");
                    if t > 0.0 {
                        // Polar angle measured from the middle generator,
                        // independently of the angular integral in place().
                        let [_, y, z] = p(u, v);
                        let (y, z) = (PI * y - f.b, PI * z);
                        let angle = (f.c * y + f.b * z).atan2(f.c * z - f.b * y + f.mid_l / f.b);
                        assert!(angle > last);
                        last = angle;
                    }
                }
            }
        }
    }

    #[test]
    fn camera_contains_whole_sections() {
        // Enclose cells, not a point cloud. Lower and upper bounds below
        // combine extrema of positive factors independently, including
        // atanh(z)/z which increases with |z|. All lengths still scaled by π.
        let [_, bottom, back, _, top, front] = bounds(Disk, Torus).map(|x| x * PI);
        for i in 0..128 {
            let (a, b) = (i as f64 / 128.0, (i + 1) as f64 / 128.0);
            let (lo, hi) = (1.0 - b * b, 1.0 - a * a);
            let radii = |s: f64, c: f64, v: f64| {
                let w = 4.0 * PI * c * v;
                ((s * s + w).sqrt(), (1.0 + s * s * w).sqrt())
            };
            let (mid_r, mid_l) = radii(a, lo, 0.5);
            let (_, upper_mid_l) = radii(b, hi, 0.5);
            for j in 0..16 {
                let (v, end) = (j as f64 / 16.0, (j + 1) as f64 / 16.0);
                let (min_r, min_l) = radii(a, lo, v);
                let (r, l) = radii(b, hi, end);
                let delta = (end - 0.5).max(0.5 - v) / (min_l + mid_l);
                let dr = b * 4.0 * PI * hi * delta;
                let w = 4.0 * PI * delta / (min_r + mid_r);
                let z = b * hi * w;
                let p = 2.0 * b * (1.0 + hi).sqrt() * w * z.atanh() / z;
                // Cosine rule about the middle section. Its angular term
                // uses 2|sin(ψ/2)| ≤ min(2,|ψ|), with |ψ|/b bounded by p.
                let outer = l + b * r;
                let radius = (dr + r).hypot((outer * upper_mid_l).sqrt() * p.min(2.0 / a));
                assert!(-radius >= back && radius <= front && b + radius <= top);
                // Below the middle share the radial offset R−Rₘ is negative;
                // above it 0≤ψ≤π. Bound y from both the common axis and
                // the translated middle section, using the better limit.
                let radial = b * (r + if j >= 8 { dr } else { 0.0 });
                let fall = if j < 8 { hi.sqrt() * outer * p } else { 0.0 };
                assert!(a - (radial + fall).min(l / a + r - mid_l) >= bottom);
            }
        }
    }
}
