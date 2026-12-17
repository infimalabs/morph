//! Price a batch of sphere cells on the same face primitive as a one-cell read.
//! Both covers include the poles and four meridians at one latitude. Their
//! convex hull contains the sphere centre strictly, hence each nearest-site
//! cell lies in its owner's open hemisphere. On any great-circle edge there,
//! the owner's dot product is positive and concave; its minimum is at an end.
//! Thus these complete radii need no candidates other than face corners.

use super::super::hull::{Neighbours, face};
use super::centers;
use std::{
    println,
    time::{Duration, Instant},
    vec,
    vec::Vec,
};

struct Read {
    radii: Vec<f64>,
    calls: usize,
    exact: usize,
    elapsed: Duration,
}

// Independent construction on each call: timing includes depths, building
// the neighbour lists, reading the faces and materializing the output.
fn read(points: &[[f64; 2]], count: usize, share: bool) -> Read {
    let start = Instant::now();
    let depth: Vec<_> = points
        .iter()
        .map(|[x, y]| (1. - (x * x + y * y)).sqrt())
        .collect();
    let near = Neighbours::bent(4., points, |i| depth[i]);
    assert!(near.turned());
    let mut radii = vec![0.0_f64; count];
    let (mut calls, mut exact) = (0, 0);
    for i in 0..count {
        let ring = near.get(i);
        for (n, &j) in ring.iter().enumerate() {
            let k = ring[(n + 1) % ring.len()];
            // Three cyclic starts of one oriented triangle, not the reverse
            // order. A coplanar polygon instead links its vertices in a ring:
            // two neighbours need not themselves share an edge. Don't merge
            // distinct triples simply because their planes might coincide.
            let distribute = share && ring.len() > 2;
            if distribute && (i > j || i > k) {
                continue;
            }
            let (corner, fallback) =
                face::from_sites(4., [i, j, k].map(|a| (points[a], depth[a])), false);
            let radius = corner.expect("supporting triangle on a closed sphere");
            calls += 1;
            exact += usize::from(fallback);
            radii[i] = radii[i].max(radius);
            if distribute {
                for a in [j, k] {
                    if let Some(r) = radii.get_mut(a) {
                        *r = r.max(radius);
                    }
                }
            }
        }
    }
    Read {
        radii,
        calls,
        exact,
        elapsed: start.elapsed(),
    }
}

#[test]
fn sharing_does_not_identify_the_two_sides_of_a_coplanar_ring() {
    let ring = [[0.5, 0.], [0., 0.5], [-0.5, 0.], [0., -0.5]];
    let want = [0.75_f64.sqrt(); 4];
    for share in [false, true] {
        assert_eq!(read(&ring, 4, share).radii, want);
    }
}

#[test]
#[ignore = "release replay: whole cost including the hull, no timing assertion"]
fn price_one_corner_per_face() {
    for crowded in [false, true] {
        let mut points = centers(512);
        if crowded {
            for pair in points.chunks_exact_mut(2).step_by(4) {
                pair[1] = [pair[0][0] + 2.0_f64.powi(-36), pair[0][1]];
            }
        }
        points.extend([
            [0., 0.],
            [1., 0.],
            [0.5, 0.],
            [0., 0.5],
            [-0.5, 0.],
            [0., -0.5],
        ]);
        for count in [1, points.len()] {
            let direct = read(&points, count, false);
            let shared = read(&points, count, true);
            assert!(
                direct
                    .radii
                    .iter()
                    .zip(&shared.radii)
                    .all(|(a, b)| a.to_bits() == b.to_bits())
            );
            assert_eq!(direct.calls, shared.calls * if count == 1 { 1 } else { 3 });
            println!(
                "{}: {count}/{} cell radii bit-identical; incident {} evaluations ({} exact), {:?}; shared {} ({} exact), {:?}; no face cache, 0 additional heap bytes over the {}-byte output, including hull construction in both times",
                if crowded { "crowded" } else { "dealt" },
                points.len(),
                direct.calls,
                direct.exact,
                direct.elapsed,
                shared.calls,
                shared.exact,
                shared.elapsed,
                shared.radii.capacity() * size_of::<f64>()
            );
        }
    }
}
