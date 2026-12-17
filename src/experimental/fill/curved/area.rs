use super::Site;
use crate::cover;
use core::f64::consts::TAU;
use std::vec::Vec;

const CURVATURES: [f64; 5] = [-3., 0., 1., 2., 4.];

// A straight segment in the meridian sweeps a frustum. Its area divided by
// pi is the sum of the two radii times the segment length in the metric.
fn strip(k: f64, a: &Site, b: &Site) -> (f64, f64) {
    let dr = b.s - a.s;
    let dy = b.y - a.y;
    let chord2 = dr * dr + k * dy * dy;
    ((a.s + b.s) * chord2.sqrt(), chord2)
}

#[test]
fn meridian_strips_measure_each_centred_disk() {
    for k in CURVATURES {
        let mut prev = Site::lift(k, [0., 0.]).unwrap();
        let (mut area, mut longest2) = (0., 0.0_f64);
        for j in 1..=128 {
            let p = f64::from(j) / 128.;
            let next = Site::lift(k, [p, 0.]).unwrap();
            let (strip, chord2) = strip(k, &prev, &next);
            area += strip;
            longest2 = longest2.max(chord2);
            // Subtract the surface equation at the endpoints: the ratio
            // of frustum area to true strip area is sqrt(1 - k*chord²/4).
            // |sqrt(1+x)-1| <= |x|, so the longest step bounds the whole
            // sum's relative error. Flat, all operations here are dyadic.
            let bound = p * p * k.abs() * longest2 / 4.;
            assert!(
                (area - p * p).abs() <= bound,
                "k={k}, p={p}, area/pi={area}"
            );
            prev = next;
        }
    }
}

#[test]
fn golden_sites_share_rings_of_measured_area() {
    const COUNT: u64 = 512;
    const RINGS: usize = 8;
    for k in CURVATURES {
        let mut prev = Site::lift(k, [0., 0.]).unwrap();
        let mut area = 0.;
        let cumulative: Vec<_> = (0..COUNT)
            .map(|i| {
                let [turn, order] = cover::golden(i, COUNT);
                let (sin, cos) = (TAU * turn).sin_cos();
                let next = Site::lift(k, [cos, sin].map(|v| v * order.sqrt())).unwrap();
                area += strip(k, &prev, &next).0;
                prev = next;
                area
            })
            .collect();
        area += strip(k, &prev, &Site::lift(k, [1., 0.]).unwrap()).0;
        // Measure each edge by accumulated strip area, not by dot number
        // or chart height. At most one midpoint can straddle each edge.
        for edge in 1..=RINGS {
            let inside = cumulative
                .iter()
                .filter(|&&a| a <= area * edge as f64 / RINGS as f64)
                .count();
            assert!(
                inside.abs_diff(COUNT as usize * edge / RINGS) <= 1,
                "k={k}, edge={edge}, inside={inside}"
            );
        }
    }
}
