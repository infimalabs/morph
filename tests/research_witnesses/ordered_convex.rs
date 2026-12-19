//! Compare common-action feasibility with literal truthful probe trees.

use super::ordered_trip::{Literal, Site};

type Support = u64;

fn prefix(cut: u32) -> Support {
    (1 << cut) - 1
}

// Halfspaces in (x, y), with y stored in m−1 coordinates. A block at i
// imposes x <= m*i, then x+L_j(y) >= m*i+1 for the m forms
// (y_1,...,y_{m-1}, -sum(y)). Test an arbitrary subset without using cuts.
fn halfspaces(live: Support, dim: u32, blocks: u32) -> bool {
    let stride = dim + 1;
    let last = |form: u32| {
        (1..=blocks)
            .rev()
            .find(|&i| live & (1 << ((i - 1) * stride + form)) != 0)
    };
    let Some(first_upper) = (1..=blocks).find(|&i| live & (1 << ((i - 1) * stride)) != 0) else {
        return true;
    };
    let Some(sum) = (1..=dim).try_fold(0, |sum, form| last(form).map(|i| sum + dim * i + 1)) else {
        return true; // One missing form always lets the others be satisfied.
    };
    sum <= dim * dim * first_upper
}

fn every_deletion(reads: usize, size: u32, common_action: impl Fn(Support) -> bool) {
    let sites: Vec<Site> = (1..size).map(|cut| (cut as i32, 1)).collect();
    let oracle = Literal {
        sites: &sites,
        left: &|cut| prefix(cut as u32),
        act: &|live, _| common_action(live).then_some(0),
    };
    let all = prefix(size);
    let budget = reads as u32 * size;
    let wins = |live| {
        oracle
            .price(live, Some(0), reads)
            .is_some_and(|p| p <= budget)
    };
    assert!(!wins(all));
    for bit in 0..size {
        assert!(wins(all ^ (1 << bit)), "deletion {bit}, depth {reads}");
    }
}

#[test]
fn ordered_convex_failure_needs_dimension_plus_one_per_leaf() {
    const MAX_DIMENSION: u32 = 4;
    const MAX_DEPTH: usize = 3;
    for dim in 1..=MAX_DIMENSION {
        for reads in 0..=MAX_DEPTH {
            let blocks = 1 << reads;
            let size = blocks * (dim + 1);
            every_deletion(reads, size, |live| halfspaces(live, dim, blocks));
        }
    }
}

#[test]
fn ordered_convex_sparse_menu_counts_travel_and_optional_stop() {
    let price = |sites: &[Site], live, reads| {
        Literal {
            sites,
            left: &|cut| prefix(cut as u32),
            act: &|active, _| halfspaces(active, 2, 1).then_some(0),
        }
        .price(live, Some(0), reads)
    };
    let all = prefix(3);
    // Site 0 is affordable even when the only informative site is not.
    assert_eq!(price(&[(0, 1), (2, 1)], all, 1), Some(3));
    assert_eq!(price(&[], all >> 1, 0), Some(0));
    assert_eq!(price(&[(0, 1), (3, 1)], all, 1), None);
}

type Point = [f64; 2];

fn dot(a: Point, b: Point) -> f64 {
    a[0] * b[0] + a[1] * b[1]
}

fn sub(a: Point, b: Point) -> Point {
    [a[0] - b[0], a[1] - b[1]]
}

// The three inward unit normals after scaling the y axis by 3/4.
const NORMALS: [Point; 3] = [[-1.0, 0.0], [0.6, 0.8], [0.6, -0.8]];
const RELAXATION: f64 = 0.1;

fn disks(blocks: u32) -> (f64, Vec<Point>) {
    let halfspaces: Vec<_> = (1..=blocks)
        .flat_map(|i| {
            let x = 2.0 * f64::from(i);
            [
                (-x, NORMALS[0]),
                (0.6 * (x + 1.0), NORMALS[1]),
                (0.6 * (x + 1.0), NORMALS[2]),
            ]
        })
        .collect();
    // For every displayed deletion point and every unrelaxed halfspace
    // it meets, retain enough radius for the tangent disk to contain it.
    let points = (1..=blocks).flat_map(|i| {
        let x = 2.0 * f64::from(i);
        [[x + 1.0, 0.0], [x, -0.75], [x, 0.75]]
    });
    let mut radius: f64 = 1.0;
    for p in points {
        for &(bound, n) in &halfspaces {
            if dot(n, p) + 1e-10 >= bound {
                let bound = bound - RELAXATION;
                let offset = sub(p, [bound * n[0], bound * n[1]]);
                radius = radius.max(dot(offset, offset) / (2.0 * (dot(n, p) - bound)));
            }
        }
    }
    let radius = radius.ceil() + 1.0;
    let centers = halfspaces
        .into_iter()
        .map(|(bound, n)| {
            let d = bound - RELAXATION + radius;
            [d * n[0], d * n[1]]
        })
        .collect();
    (radius, centers)
}

// A nonempty finite intersection of equal disks contains a center or a
// boundary vertex (coincident disks can be treated as one). Enumerate both
// kinds of points without using the halfspace construction's witnesses.
fn disk_vertices(radius: f64, centers: &[Point]) -> Vec<Support> {
    let mut points = centers.to_vec();
    let square = radius * radius;
    for (i, &a) in centers.iter().enumerate() {
        for &b in &centers[..i] {
            let [dx, dy] = sub(b, a);
            let d2 = dx * dx + dy * dy;
            if d2 == 0.0 || d2 > 4.0 * square {
                continue;
            }
            let offset = (square / d2 - 0.25).sqrt();
            for sign in [-1.0, 1.0] {
                points.push([
                    (a[0] + b[0]) * 0.5 - sign * offset * dy,
                    (a[1] + b[1]) * 0.5 + sign * offset * dx,
                ]);
            }
        }
    }
    points
        .into_iter()
        .map(|p| {
            centers.iter().enumerate().fold(0, |mask, (i, &center)| {
                let delta = sub(p, center);
                // Relative rounding guard for boundary vertices, not a fit tolerance.
                mask | (u64::from(dot(delta, delta) <= square * (1.0 + 1e-12)) << i)
            })
        })
        .collect()
}

#[test]
fn ordered_convex_congruent_disks_preserve_the_sharp_witness() {
    for reads in 0..=2 {
        let blocks = 1 << reads;
        let size = 3 * blocks;
        let (radius, centers) = disks(blocks);
        let vertices = disk_vertices(radius, &centers);
        let actions = |live| vertices.iter().any(|&cover| cover & live == live);
        every_deletion(reads, size, actions);
        for i in (0..size).step_by(3) {
            let triple = prefix(3) << i;
            assert!(!actions(triple));
            for dropped in i..i + 3 {
                assert!(actions(triple ^ (1 << dropped)));
            }
        }
    }
}
