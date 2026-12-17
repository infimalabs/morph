//! Largest distance to a nearest centre, restricted to a range of radii.

use super::{Cover, Point, dot, normals, squared};
use std::{println, vec::Vec};

struct Hole {
    inner: f64,
    outer: f64,
    distance: f64,
    at: Point,
}

impl Hole {
    fn new(inner: f64, outer: f64) -> Self {
        Self {
            inner,
            outer,
            distance: 0.,
            at: [inner, 0., 0.],
        }
    }

    fn shift(&self, radius: f64) -> f64 {
        radius.clamp(self.inner, self.outer) - radius
    }
}

/// The distance to the nearest site changes by at most the distance
/// travelled. A box can improve a reading only if its half-diagonal
/// reaches the region and the centre distance plus that diagonal beats
/// the best there. Moving radially into the region costs at most another
/// half-diagonal. This lower bound needs only the centre's nearest site,
/// even when the projected witness lies outside the box.
fn search<const N: usize>(
    sites: &mut [Point],
    centre: Point,
    half: f64,
    room: f64,
    holes: &mut [Hole; N],
) {
    let diagonal = 3_f64.sqrt() * half;
    let radius = dot(centre, centre).sqrt();
    let mut least = f64::INFINITY;
    let mut drift = 0_f64;
    for hole in holes.iter() {
        let shift = hole.shift(radius).abs();
        if shift <= diagonal {
            drift = drift.max(shift);
            least = least.min(hole.distance);
        }
    }
    if !least.is_finite() {
        return;
    }
    let stop = (least + room - diagonal).max(0.).powi(2);
    let mut near = f64::INFINITY;
    for &p in sites.iter() {
        near = near.min(squared(p, centre));
        if near < stop {
            return;
        }
    }
    let distance = near.sqrt();
    for hole in holes.iter_mut() {
        let shift = hole.shift(radius);
        let lower = distance - shift.abs();
        if shift.abs() <= diagonal && lower > hole.distance {
            hole.distance = lower;
            hole.at = if radius == 0. {
                [hole.inner, 0., 0.]
            } else {
                centre.map(|x| x * (1. + shift / radius))
            };
        }
    }
    if diagonal + drift <= room {
        return;
    }
    // Farther sites cannot win anywhere in this box. Partition in place;
    // siblings need all the retained sites but not their original order.
    let limit = (distance + 2. * diagonal).powi(2);
    let mut kept = 0;
    for i in 0..sites.len() {
        if squared(sites[i], centre) <= limit {
            sites.swap(i, kept);
            kept += 1;
        }
    }
    let side = half * 0.5;
    for corner in 0..8 {
        let child =
            [0, 1, 2].map(|k| centre[k] + if corner & (1 << k) == 0 { -side } else { side });
        search(&mut sites[..kept], child, side, room, holes);
    }
}

pub(super) fn cube(points: &mut [Point], room: f64) -> f64 {
    let mut all = [Hole::new(0., f64::INFINITY)];
    search(points, [0.; 3], 1., room, &mut all);
    all[0].distance
}

#[test]
fn a_single_site_leaves_its_hole_opposite_on_each_shell() {
    let mut regions = [Hole::new(0., 0.5), Hole::new(1., 1.)];
    let room = 0.001;
    search(&mut [[0.25, 0., 0.]], [0.; 3], 1., room, &mut regions);
    for (hole, r) in regions.iter().zip([0.5, 1.]) {
        assert!((hole.distance - (r + 0.25)).abs() <= room);
        assert!((dot(hole.at, hole.at).sqrt() - r).abs() <= room);
    }
}

#[test]
#[ignore = "measures three radial phases on the ball, its surface and a spacing inside"]
fn ball_holes_by_radial_phase() {
    normals::deals(|name, shares| {
        let n = shares.len();
        for (i, p) in shares.iter().enumerate() {
            assert_eq!(p[2], (i as f64 + 0.5) / n as f64);
        }
        let mut shifted = Vec::with_capacity(n);
        for phase in [0.5, 0., 1.] {
            let sites = if phase == 0.5 {
                shares
            } else {
                shifted.clear();
                shifted.extend(
                    shares
                        .iter()
                        .enumerate()
                        .map(|(i, &[u, v, _])| [u, v, (i as f64 + phase) / n as f64]),
                );
                &shifted
            };
            let mut cover = Cover::new(sites);
            let mut pair = f64::INFINITY;
            let mut crowded = 0;
            for i in 0..n {
                let (_, d) = cover.nearest(i).expect("neighbour within three spacings");
                pair = pair.min(d);
                crowded += usize::from(d < 0.75);
            }
            // Search permutes the points. Finish using the boxes first.
            let s = cover.spacing;
            let mut regions = [Hole::new(0., 1.), Hole::new(1., 1.), Hole::new(0., 1. - s)];
            search(&mut cover.points, [0.; 3], 1., 1e-7 * s, &mut regions);
            println!("{n} {name} phase {phase}: pair {pair:.7} crowded {crowded}");
            for (part, hole) in ["ball", "surface", "core"].into_iter().zip(regions) {
                let distance = hole.distance / s;
                let radius = dot(hole.at, hole.at).sqrt();
                println!("  {part} {distance:.7} r={radius:.7} at {:.7?}", hole.at);
            }
        }
    });
}
