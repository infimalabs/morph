use super::centers;
use crate::experimental::fill::{SQUARE, clip_half_plane, farthest, radii};
use core::f64::consts::{PI, TAU};
use std::vec::Vec;

type Point = [f64; 2];

// Only nearby half-planes are necessary for the certificate: omitting
// any cuts enlarges the cells, hence overestimates the radius needed.
fn nearby(points: &[Point], limit: f64) -> Vec<Vec<usize>> {
    let mut order: Vec<_> = (0..points.len()).collect();
    order.sort_unstable_by(|&a, &b| points[a][0].total_cmp(&points[b][0]));
    points
        .iter()
        .enumerate()
        .map(|(i, &[x, y])| {
            let lo = order.partition_point(|&j| points[j][0] < x - limit);
            order[lo..]
                .iter()
                .copied()
                .take_while(|&j| points[j][0] <= x + limit)
                .filter(|&j| {
                    j != i
                        && (points[j][0] - x).powi(2) + (points[j][1] - y).powi(2) <= limit * limit
                })
                .collect()
        })
        .collect()
}

fn power_reach(points: &[Point], near: &[Vec<usize>], sizes: &[f64]) -> Vec<f64> {
    let (mut cell, mut spare) = (Vec::new(), Vec::new());
    points
        .iter()
        .enumerate()
        .map(|(i, &p)| {
            cell.clear();
            cell.extend_from_slice(&SQUARE);
            for &j in &near[i] {
                let q = points[j];
                let d = [q[0] - p[0], q[1] - p[1]];
                let offset =
                    0.5 * (d[0] * d[0] + d[1] * d[1] + sizes[i].powi(2) - sizes[j].powi(2));
                clip_half_plane(&mut cell, &mut spare, None, |x| {
                    (x[0] - p[0]) * d[0] + (x[1] - p[1]) * d[1] - offset
                });
            }
            farthest(&cell, p)
        })
        .collect()
}

// Distinct witnesses more than two cap radii apart need distinct dots.
// Even at its smallest admissible radius, a dot at p covering z spills
// the triangle beyond the supporting tangent at z. Only excess ink is
// counted, so overlapping spilled triangles on different dots are fine.
fn spill_floor(points: &[Point], cap: f64) -> f64 {
    let witnesses = (2. / cap).floor() as usize;
    assert!((PI / witnesses as f64).sin() > cap);
    let spill: f64 = (0..witnesses)
        .map(|i| {
            let (s, c) = (TAU * i as f64 / witnesses as f64).sin_cos();
            let least = points
                .iter()
                .filter_map(|&[x, y]| {
                    let d = (x - c).hypot(y - s);
                    let height = 1. - (x * c + y * s);
                    let halfbase = (x * s - y * c).abs();
                    (d <= cap + 1e-12).then_some(halfbase * (d - height).max(0.))
                })
                .fold(f64::INFINITY, f64::min);
            assert!(least.is_finite());
            least
        })
        .sum();
    1. + spill / PI
}

/// The ink of `n` golden dots capped at 1.03 spacings, in disk areas: the
/// spill floor, the total of the capped sizes found, and the own-cell total.
/// The sizes found are held to the cap and to cover: each reaches the
/// farthest point of its power cell among the final sizes.
fn capped_ink(n: u64) -> [f64; 3] {
    let points = centers(n);
    let spacing = (PI / n as f64).sqrt();
    let cap = 1.03 * spacing;
    let near = nearby(&points, 3. * cap);
    let mut sizes = radii(&points).unwrap();
    let ink = |r: &[f64]| r.iter().map(|x| x * x).sum::<f64>();
    let own = ink(&sizes);
    for _ in 0..6 {
        sizes = power_reach(&points, &near, &sizes);
    }
    // Equal squared padding does not move a power bisector. Check the
    // new weights against the whole clipped polygon, not just old cells.
    sizes
        .iter_mut()
        .for_each(|r| *r = (r.powi(2) + 1e-9 * spacing * spacing).sqrt());
    assert!(sizes.iter().all(|r| *r <= cap));
    assert!(
        power_reach(&points, &near, &sizes)
            .iter()
            .zip(&sizes)
            .all(|(d, r)| d <= r)
    );
    [spill_floor(&points, cap), ink(&sizes), own]
}

/// Capped sizes that cover the disk take less ink than giving every dot
/// its own cell, and more than the spill floor.
///
/// Proved in the research notes: no capped cover takes less than the
/// floor, and the floor is no less than the disk's own area. Measured
/// here: the sizes found cover, the floor lies above the disk's area, and
/// the total found lies below the own-cell total. Only that order is held,
/// and no figure: the notes' table replays on request with
/// [`capped_power_cells_ink_at_three_sizes`]. The dots are 1,000, the
/// fewest of that table, whose three sizes all show the same order.
#[test]
fn capped_power_cells_cover_with_less_than_own_cell_ink() {
    let [lower, measured, own] = capped_ink(1000);
    assert!(1. < lower && lower < measured && measured < own);
}

/// The research notes' table of capped ink, printed, and held to its
/// figures: lower bounds rounded down and totals rounded up, as measured.
#[test]
#[ignore = "measured figures; prints the research notes' table"]
fn capped_power_cells_ink_at_three_sizes() {
    for (n, floor, ceiling) in [
        (1000, 1.000582, 1.491945),
        (5000, 1.000609, 1.395667),
        (20000, 1.000364, 1.407248),
    ] {
        let [lower, measured, own] = capped_ink(n);
        std::println!("{n} lower {lower:.9} upper {measured:.9} own {own:.9}");
        assert!(floor <= lower && measured <= ceiling && ceiling < own);
    }
}
