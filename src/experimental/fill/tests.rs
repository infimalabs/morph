use super::{Radii, closest_pair, largest::Search, radii};
use crate::cover;
use core::f64::consts::{PI, TAU};
use std::vec::Vec;

fn centers(count: u64) -> Vec<[f64; 2]> {
    (0..count)
        .map(|i| {
            let [turn, area] = cover::golden(i, count);
            let (s, c) = (TAU * turn).sin_cos();
            [area.sqrt() * c, area.sqrt() * s]
        })
        .collect()
}

mod axes;
mod bands;
mod bent_reference;
mod capped;
mod cells;
mod chord;
mod cubics;
mod curved;
mod cylinder;
mod dealt;
mod floor;
mod gathered;
mod growth;
mod referee;
mod rings;
mod round;
mod shared_faces;
mod sphere;
mod squeezed;

/// Sets of `count` points by kind, from a fixed xorshift stream: spread
/// over the disk, on a diameter, on a chord, on a circle about the
/// centre less than half the disk's, on a circle off the centre, with
/// points outside near and far, and a few places repeated.
fn kinds(count: usize, seed: u64) -> Vec<(&'static str, Vec<[f64; 2]>)> {
    let mut state = seed;
    let mut share = move || {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        (state >> 11) as f64 / (1u64 << 53) as f64
    };
    let mut set = |site: &mut dyn FnMut(&mut dyn FnMut() -> f64) -> [f64; 2]| {
        (0..count).map(|_| site(&mut share)).collect::<Vec<_>>()
    };
    let round = |s: &mut dyn FnMut() -> f64, r: f64| {
        let (y, x) = (TAU * s()).sin_cos();
        [r * x, r * y]
    };
    let spread = set(&mut |s| {
        let r = s().sqrt();
        round(s, r)
    });
    let line = set(&mut |s| [2.0 * s() - 1.0, 0.0]);
    let chord = set(&mut |s| {
        let t = 1.6 * s() - 0.8;
        [0.3 + 0.1 * t, t]
    });
    let circle = set(&mut |s| round(s, 0.4));
    let aside = set(&mut |s| {
        let [x, y] = round(s, 0.5);
        [x + 0.2, y]
    });
    let mut outside = spread.clone();
    for at in (0..count).step_by(3) {
        outside[at] = round(&mut share, if at % 2 == 0 { 1.05 } else { 4.0 });
    }
    let repeated = (0..count).map(|at| spread[at % 5]).collect();
    Vec::from([
        ("spread", spread),
        ("line", line),
        ("chord", chord),
        ("circle", circle),
        ("circle aside", aside),
        ("outside", outside),
        ("repeated", repeated),
    ])
}

/// Pruning and resuming must return the same bits as reading every cell,
/// even when all squared distances overflow. Singletons and pairs cover
/// empty competitors; seven sites include repeats and both near and far
/// outsiders. Seed the pause at a sibling boundary, not with a big cloud.
#[test]
fn the_largest_radius_is_the_largest_of_every_cell() {
    let (far, max) = (1e200, f64::MAX);
    let mut sets: Vec<(&str, Vec<[f64; 2]>)> = Vec::from([
        ("empty", Vec::new()),
        ("far", Vec::from([[far, 0.0]])),
        ("far pair", Vec::from([[far, 1.0], [far, 2.0]])),
        (
            "extremes",
            Vec::from([[-max, 0.0], [0.5, 0.0], [-0.5, 0.0], [max, 0.0]]),
        ),
        ("overflow", Vec::from([[max, max]])),
        ("beside", Vec::from([[2.0, 0.0], [0.0, 0.0]])),
    ]);
    for (count, seed) in [(1, 2), (2, 3), (7, 4)] {
        sets.extend(kinds(count, 0x9E37_79B9_7F4A_7C15 + seed));
    }
    for (kind, points) in sets {
        let count = points.len();
        let every = radii(&points).unwrap().into_iter().fold(0.0, f64::max);
        let largest = Radii::new(&points).unwrap().largest(|| false);
        let same = |r: Option<f64>| r.map(f64::to_bits) == Some(every.to_bits());
        assert!(same(largest), "{kind} {count}: {largest:?} for {every}");
        let mut cells = Radii::new(&points).unwrap();
        cells.search = Some(Search::pause_at_first_child(count));
        let paused = loop {
            if let Some(found) = cells.largest(|| true) {
                break found;
            }
        };
        assert!(same(Some(paused)), "{kind} {count}: paused {paused}");
    }
    // The origin is one unit from every axis site. Everywhere else,
    // the nearest signed axis has squared distance |x|² + 1 − 2 max |xᵢ| ≤ 1.
    let axes = [[1., 0.], [-1., 0.], [0., 1.], [0., -1.]];
    let hole = Radii::new(&axes).unwrap().largest(|| false).unwrap();
    assert!((hole - 1.0).abs() < 1e-14);
}

/// At 16,384 points the largest radius is read from no more than a
/// hundredth of the cells, whether the points are spread, part outside
/// the disk, or on a line, a chord, or a circle off the centre.
#[test]
fn the_largest_radius_reads_few_cells() {
    for (kind, points) in kinds(1 << 14, 0xD1B5_4A32_D192_ED03) {
        // A circle about the centre leaves the hole as large all round
        // the rim, and repeats share it: all are read.
        if kind == "circle" || kind == "repeated" {
            continue;
        }
        let mut cells = Radii::new(&points).unwrap();
        let largest = cells.largest(|| false).unwrap();
        let read = cells.search.as_ref().unwrap().read;
        assert!(read <= points.len() / 100, "{kind}: {read} cells read");
        assert!(largest > 0.0);
    }
}

/// Fixed centres and minimum ink alone do not require visible dots.
/// The first site's clipped power cell is the disk; all others are empty.
#[test]
fn one_active_site_covers_the_disk_below_the_own_cell_budget() {
    const Q: u128 = 1 << 24;
    for (n, upper_millionths) in [(1000, 1_045_222), (5000, 1_020_101), (20_000, 1_010_026)] {
        let [_, order] = cover::golden(0, n);
        let twice_n = 2 * u128::from(n);
        let k = (Q * Q / twice_n).isqrt() + 1;
        // Radius (Q+k)/Q at site zero, zero elsewhere. The maximum
        // distance on the closed disk is 1+sqrt(order). Check both the
        // emitted placement and the exact order 1/(2n).
        assert!(order.sqrt() < k as f64 / Q as f64);
        assert!(twice_n * k * k > Q * Q);
        // Thus the first power is strictly negative everywhere, all
        // others nonnegative. The exact total ink is the one square.
        assert!(1_000_000 * (Q + k).pow(2) < upper_millionths * Q.pow(2));
    }
}

fn widest(radii: &[f64]) -> f64 {
    radii.iter().copied().fold(0.0, f64::max)
}

fn is_fibonacci(n: usize) -> bool {
    let (mut low, mut high) = (1, 2);
    while high < n {
        (low, high) = (high, low + high);
    }
    n <= 2 || high == n || low == n
}

#[test]
fn known_cells_give_their_exact_radii() {
    assert_eq!(radii(&[]), Some(Vec::new()));
    assert_eq!(radii(&[[0.0, f64::NAN]]), None);
    assert_eq!(radii(&[[f64::INFINITY, 0.0]]), None);
    // A lone dot reaches the rim opposite it; the centre reaches all of it.
    assert_eq!(radii(&[[0.0, 0.0]]), Some(Vec::from([1.0])));
    let lone = radii(&[[0.3, 0.4]]).unwrap()[0];
    assert!((lone - 1.5).abs() <= 1e-12, "{lone}");
    // A repeated dot shares its cell, and a dot whose cell misses the
    // disk needs nothing.
    assert_eq!(
        radii(&[[0.25, 0.0], [0.25, 0.0], [9.0, 0.0], [12.0, 0.0]]),
        Some(Vec::from([1.25, 1.25, 0.0, 0.0]))
    );
    // On a square grid a cell well inside is a square, reached at its
    // corners.
    let step = 0.05;
    let grid: Vec<[f64; 2]> = (-20..=20)
        .flat_map(|i| (-20..=20).map(move |j| [f64::from(i) * step, f64::from(j) * step]))
        .collect();
    for (p, radius) in grid.iter().zip(radii(&grid).unwrap()) {
        let inside = p[0].hypot(p[1]) <= 0.8;
        let corner = (radius - step * 0.5_f64.sqrt()).abs() <= 1e-12;
        assert!(!inside || corner, "{p:?} {radius}");
    }
}

#[test]
fn collapsed_corner_misses_the_disk_but_a_rim_tangency_counts() {
    let mut sites = [[3.0, 3.0], [1.0, 3.0], [3.0, 1.0]];
    for _ in 0..3 {
        for _ in 0..2 {
            let corner = sites.iter().position(|p| *p == [3.0, 3.0]).unwrap();
            assert_eq!(radii(&sites).unwrap()[corner], 0.0);
            sites.swap(1, 2);
        }
        sites.rotate_left(1);
    }
    // The site at (2,0) owns only (1,0) in the closed disk.
    assert_eq!(radii(&[[2.0, 0.0], [0.0, 0.0]]).unwrap(), [1.0, 1.0]);
}

// Rounding the corners before deciding the faces can swap the ends of these strips.
fn four_site_strips() -> [[[f64; 2]; 4]; 2] {
    let d = 2.0_f64.powi(-56);
    let first = [[0.0, 0.0], [0.0, d], [19.0 / 32.0, 21.0 / 32.0], [0.0, -d]];
    let second = [
        [9.999_999_999_999_998e-101, 9.999_999_999_999_997e-201],
        [1.000_000_000_000_000_5e-100, 1.000_000_000_000_000_3e-200],
        [9.999_999_999_999_999e-101, 1.000_000_000_000_000_6e-200],
        [0.593_568_213_073_944_6, 0.676_518_127_198_528_4],
    ];
    [first, second]
}

/// The reference radii are worked at 250 digits from the dots as
/// exact binary fractions over every bisector crossing, rim crossing
/// and opposite rim point: 1 for every dot of the first, and for the
/// second 1, 1, 0.598653581799960003533… and 1.
#[test]
fn four_site_strips_keep_their_reach_under_quarter_turns() {
    let reach = [1.0, 1.0, 0.598_653_581_799_96, 1.0];
    let mut layouts = four_site_strips();
    for _ in 0..4 {
        for (layout, expected) in layouts.iter().zip([[1.0; 4], reach]) {
            let got = radii(layout).unwrap();
            for (got, expected) in got.into_iter().zip(expected) {
                let ulp = expected - f64::next_down(expected);
                assert!((got - expected).abs() <= 2. * ulp, "{layout:?}: {got}");
            }
        }
        for layout in &mut layouts {
            *layout = layout.map(|[x, y]| [-y, x]);
        }
    }
}

/// The dot (2,0) beside (0,0) owns the single rim point (1,0); a float
/// further out it owns nothing. A cell whose bisector crosses the
/// rim between two corners outside the disk reaches that crossing.
#[test]
fn a_cell_reaches_the_rim_along_an_edge_whose_corners_lie_outside() {
    assert_eq!(radii(&[[2.0, 0.0], [0.0, 0.0]]).unwrap()[0], 1.0);
    assert_eq!(
        radii(&[[2.0_f64.next_up(), 0.0], [0.0, 0.0]]).unwrap()[0],
        0.0
    );
    // Bisectors y = 0.9 and x = ±1.5 meet at (±1.5, 0.9), outside the
    // disk; the cap above y = 0.9 is reached where the line crosses
    // the rim, at (±√0.19, 0.9).
    let got = radii(&[[0.0, 1.4], [0.0, 0.4], [-3.0, 1.4], [3.0, 1.4]]).unwrap()[0];
    let expected = 0.44_f64.sqrt();
    assert!((got - expected).abs() <= 1e-15, "{got}");
}

#[test]
fn equal_pair_gaps_leave_different_disk_holes() {
    let symmetric = [[-0.5, 0.0], [0.5, 0.0]];
    let centred = [[0.0, 0.0], [1.0, 0.0]];
    assert_eq!(closest_pair(&symmetric), 1.0);
    assert_eq!(closest_pair(&centred), 1.0);

    fn covering_radius(sites: &[[f64; 2]]) -> f64 {
        radii(sites).unwrap().into_iter().fold(0.0, f64::max)
    }

    assert_eq!(covering_radius(&symmetric), 1.25_f64.sqrt());
    assert_eq!(covering_radius(&centred), 1.0);
}

#[test]
fn distant_cells_keep_their_finite_radii_and_empty_cells_stay_empty() {
    let far = 1e200;
    assert_eq!(radii(&[[far, 0.0]]).unwrap(), [far]);
    assert_eq!(radii(&[[far, 0.0]; 2]).unwrap(), [far; 2]);
    assert_eq!(radii(&[[far, 1.0], [far, 2.0]]).unwrap(), [far, 0.0]);
    // Opposite extremes overflow an unscaled lift and normal.
    let max = f64::MAX;
    assert_eq!(radii(&[[-max, 0.0], [max, 0.0]]).unwrap(), [max; 2]);
    let got = radii(&[[-max, 0.0], [0.5, 0.0], [-0.5, 0.0], [max, 0.0]]).unwrap();
    assert_eq!(got, [0.0, 1.25_f64.sqrt(), 1.25_f64.sqrt(), 0.0]);
    assert_eq!(radii(&[[max, max]]).unwrap(), [f64::INFINITY]);
}

#[test]
fn exterior_bisectors_distinguish_the_two_sides_of_a_tangent() {
    for x in [3., 1e200, f64::MAX] {
        for sign in [-1., 1.] {
            for swap in [false, true] {
                let point = |h| if swap { [sign * h, x] } else { [x, sign * h] };
                let owner = |a, b| radii(&[point(a), point(b)]).unwrap()[0];
                assert_eq!(owner(1.0_f64.next_up(), 1.), 0.);
                assert_eq!(owner(2., 0.), x.hypot(1.));
                // At the cap's end x = -sqrt(1-(1-2^-54)^2).
                let chord = (2.0_f64.powi(-53) - 2.0_f64.powi(-108)).sqrt();
                assert_eq!(owner(1., 1.0_f64.next_down()), x + chord);
            }
        }
    }
    // A non-axis tangent: 3x+4y=5 touches the disk at (3/5,4/5).
    let r = radii(&[[6., 3.], [0., -5.]]).unwrap()[0];
    assert_eq!(r, (6.0_f64 - 0.6).hypot(3. - 0.8));
}

#[test]
fn the_original_sites_decide_a_disk_support_tie() {
    // Against (0,-1), the cell of (t,3) needs tx+4y >= 4+t²/2.
    // Squaring leaves 3t²+t⁴/4 beyond the disk's support, even
    // when t² cannot be stored. At t=0 the singleton is real.
    for t in [0., 2.0_f64.powi(-80), 2.0_f64.powi(-600)] {
        for sign in [-1., 1.] {
            for swap in [false, true] {
                let point = |x, y| if swap { [sign * y, x] } else { [x, sign * y] };
                let got = radii(&[point(t, 3.), point(0., -1.)]).unwrap();
                assert_eq!(got, [if t == 0. { 2. } else { 0. }, 2.]);
            }
        }
    }
}

// Three dots outside the square, the owner beside two a hair nearer
// the disk and mirrored in the axis through it: its cell in the disk
// is a thin wedge whose tip, inside the disk, is the centre of the
// circle through the three. Worked in 70 digits from these inputs the
// tip lies 3.5004971609352022 from the owner.
#[test]
fn a_thin_wedge_from_outside_the_square_reaches_its_tip() {
    let units = |got: f64, want: f64| ((got - want) / (want.next_up() - want)).abs();
    let near = 3.0 - 3.571e-12;
    let got = radii(&[[3.0, 0.0], [near, 5e-6], [near, -5e-6]]).unwrap()[0];
    assert!(units(got, 3.500_497_160_935_202_2) <= 2., "{got:e}");
}

// Circumcentre distance computed from the exact binary64 inputs.
// Move the wedge off the axis: the two bisector offsets are now
// disk-sized, although their difference still determines the tip.
#[test]
fn a_translated_exterior_wedge_keeps_its_tip_under_reflection() {
    let sites = [
        [3., 0.25],
        [3. - 3.571e-12, 0.250005],
        [3. - 3.3e-12, 0.2499952],
    ];
    let want = 3.495_780_405_062_927_f64;
    for swap in [false, true] {
        for sx in [-1., 1.] {
            for sy in [-1., 1.] {
                let dots = sites.map(|[x, y]| {
                    if swap {
                        [sy * y, sx * x]
                    } else {
                        [sx * x, sy * y]
                    }
                });
                let got = radii(&dots).unwrap()[0];
                assert!(
                    got.to_bits().abs_diff(want.to_bits()) <= 2,
                    "{dots:?}: {got}"
                );
            }
        }
    }
}

#[test]
fn a_site_on_the_circle_reaches_the_root_of_its_last_steps() {
    let within = |got: f64, want: f64| (got - want).abs() <= 2. * f64::EPSILON * want;
    for end in [[1., 0.], [-1., 0.], [0., 1.], [0., -1.]] {
        let mut a = 1.0_f64;
        for _ in 1..=16 {
            a = a.next_down();
            let sites = [end, end.map(|v| v * a)];
            let got = radii(&sites).unwrap();
            // The cell of the site on the circle is a cap whose chord ends
            // lie at the square root of the separation, `1 - a` exactly.
            assert!(within(got[0], (1. - a).sqrt()), "{end:?} {a} {got:?}");
            assert!(within(got[1], 1. + a), "{end:?} {a} {got:?}");
        }
    }
}

#[test]
fn a_boxed_centre_reaches_its_corners_at_every_spacing() {
    let least = f64::from_bits(1);
    for e in [1e-2, 1e-8, 1e-12, 1e-16, 1e-100, 1e-162, least] {
        let sites = [[0., 0.], [e, 0.], [-e, 0.], [0., e], [0., -e]];
        let got = radii(&sites).unwrap()[0];
        let want = e * core::f64::consts::FRAC_1_SQRT_2;
        assert!(
            (got - want).abs() <= 2. * f64::EPSILON * want,
            "{e:e} {got:e}"
        );
    }
}

/// A site near the circle with a neighbour a few steps inside it, off
/// the radius, against a 90-digit reading of the same binary sites.
#[test]
fn a_site_near_the_circle_reads_its_cap_off_the_axes() {
    for (p, q, want) in [
        (
            [0.0034110130007461714, -0.9999941824782326],
            [0.0034110130007461653, -0.9999941824782308],
            1.3871779722621142e-05,
        ),
        (
            [0.9999965816926749, 0.0026146898411374695],
            [0.9999965816926746, 0.0026146898411374686],
            2.1064097093626765e-05,
        ),
        (
            [-0.9990802511582586, 0.04287950262714107],
            [-0.9990802511582568, 0.04287950262714099],
            9.936216209768974e-05,
        ),
    ] {
        let got = radii(&[p, q]).unwrap()[0];
        assert!(
            (got - want).abs() <= 2. * f64::EPSILON * want,
            "{p:?} {got:e}"
        );
    }
}

/// The farthest rim crossing on each side of a crowded site, then
/// an interior corner whose two cuts are nearly parallel. References
/// use the exact binary inputs, not their displayed decimal geometry.
#[test]
fn crowded_disk_cells_keep_near_rim_crossings_and_shallow_corners() {
    let check = |sites: &[[f64; 2]], at: usize, want: f64| {
        let got = radii(sites).unwrap()[at];
        assert!(
            got.to_bits().abs_diff(want.to_bits()) <= 4,
            "{got:e} vs {want:e}"
        );
    };
    check(
        &[
            [0.37190215103042995, -0.9282719375586764],
            [0.3719021510304257, -0.9282719375586742],
            [0.37190215103042895, -0.9282719375586735],
            [0.371902151030428, -0.9282719375586748],
        ],
        3,
        3.815020901997422e-15,
    );
    check(
        &[
            [-0.9995488349668359, -0.030035421009817948],
            [-0.9995491587811705, -0.030037803951076664],
            [-0.999548834966806, -0.030035421009841426],
            [-0.9995488349667901, -0.030035421009779906],
            [-0.9965390732776004, -0.030598048755821155],
        ],
        0,
        1.0157040522508949e-12,
    );
    check(
        &[
            [0., 0.],
            [1.9771613198102456e-152, 1.229209087958494e-150],
            [-1.2745659904830718e-152, -1.7273223327918774e-151],
            [-4.307701849435116e-152, -1.017637126648322e-151],
            [4.296442690294564e-152, 5.120462605917069e-154],
            [-2.3159275043089577e-151, -8.604321840316078e-151],
        ],
        2,
        1.491644867297358e-148,
    );
}

/// On an uneven set, part of it outside the disk, every probe of the
/// disk is covered from its nearest dot, and no radius is larger than
/// the probes about its cell allow.
#[test]
fn uneven_points_are_covered_and_no_radius_is_too_large() {
    let mut points: Vec<[f64; 2]> = (0..60)
        .map(|dot| {
            let [a, b, c] = cover::plastic(dot, 60);
            [(2.4 * a - 1.2) * c, (2.4 * b - 1.2) * c]
        })
        .collect();
    points.extend([[1.5, 0.2], [3.0, 3.0]]);
    let radii = radii(&points).unwrap();
    assert!(radii.iter().all(|r| r.is_finite()));
    // A probe lies within `slack / 2` of any point of the disk.
    let side = 2.0 / 300.0;
    let slack = 2.0 * side * 2_f64.sqrt();
    let mut near = std::vec![0.0_f64; points.len()];
    for (i, j) in (0..300).flat_map(|i| (0..300).map(move |j| (i, j))) {
        let probe = [i, j].map(|k| (f64::from(k) + 0.5) * side - 1.0);
        if probe[0].hypot(probe[1]) > 1.0 {
            continue;
        }
        let away = |p: &[f64; 2]| (p[0] - probe[0]).hypot(p[1] - probe[1]);
        let (nearest, least) = (points.iter().map(away).enumerate())
            .min_by(|a, b| a.1.total_cmp(&b.1))
            .unwrap();
        assert!(least <= radii[nearest] + 1e-12, "{probe:?}");
        for (far, p) in near.iter_mut().zip(&points) {
            if away(p) <= least + slack {
                *far = far.max(away(p));
            }
        }
    }
    for ((radius, near), p) in radii.iter().zip(near).zip(&points) {
        assert!(*radius <= near + slack, "{p:?}: {radius} {near}");
    }
    assert!(radii[..60].iter().any(|&r| r > 0.0) && radii[61] == 0.0);
}

// Replay the rim-band policy measured in fill-sizes.md. Only centres in
// the last 4 sqrt(pi n) area slots keep their own cell radius.
struct EdgeSizes {
    radii: Vec<f64>,
    edge_count: usize,
    inner_radius: f64,
    largest_radius: f64,
    spacing: f64,
    ink: f64,
    equal_ink: f64,
}

fn edge_sizes(points: &[[f64; 2]]) -> EdgeSizes {
    let mut radii = radii(points).unwrap();
    let n = points.len() as f64;
    let spacing = (PI / n).sqrt();
    let inside = 1.0 - 4.0 * spacing;
    let is_edge = |[x, y]: [f64; 2]| x * x + y * y > inside;
    let inner_radius = points
        .iter()
        .zip(&radii)
        .filter(|(p, _)| !is_edge(**p))
        .fold(0.0, |largest, (_, &r)| f64::max(largest, r));
    let (mut edge_count, mut largest_radius, mut ink) = (0, 0.0_f64, 0.0);
    for (&p, r) in points.iter().zip(&mut radii) {
        if is_edge(p) {
            edge_count += 1;
        } else {
            *r = inner_radius;
        }
        largest_radius = largest_radius.max(*r);
        ink += *r * *r;
    }
    EdgeSizes {
        radii,
        edge_count,
        inner_radius,
        largest_radius,
        spacing,
        ink,
        equal_ink: n * largest_radius * largest_radius,
    }
}

/// `edge_sizes` by its definition, on golden disks
/// with no dot inside the band of the last `4 sqrt(pi n)`, with one, and
/// with many: an edge dot keeps its own cell radius, the rest share the
/// largest cell radius among them, and the inks are the sums of the
/// drawn radii squared.
#[test]
fn edge_dots_keep_their_own_radius_and_the_rest_share_the_largest_inside() {
    for (count, inside) in [(51_u64, 0), (52, 1), (256, 143)] {
        let points = centers(count);
        let cells = radii(&points).unwrap();
        let sized = edge_sizes(&points);
        let n = count as f64;
        // Dot `i` lies at squared radius `(i + 1/2) / n`.
        let band = 4.0 * (PI * n).sqrt();
        let within = (0..points.len()).filter(|&i| n - i as f64 - 0.5 >= band);
        assert_eq!(within.count(), inside, "{count}");
        let inner = cells[..inside].iter().copied().fold(0.0, f64::max);
        assert_eq!(sized.inner_radius, inner, "{count}");
        assert_eq!(sized.edge_count, points.len() - inside, "{count}");
        assert!(sized.radii[..inside].iter().all(|&r| r == inner));
        assert_eq!(sized.radii[inside..], cells[inside..], "{count}");
        let largest = sized.radii.iter().copied().fold(0.0, f64::max);
        assert_eq!(sized.largest_radius, largest, "{count}");
        assert_eq!(sized.spacing, (PI / n).sqrt(), "{count}");
        let ink: f64 = sized.radii.iter().map(|r| r * r).sum();
        assert!((sized.ink - ink).abs() <= 1e-12 * ink, "{count}");
        let equal = n * largest * largest;
        assert!((sized.equal_ink - equal).abs() <= 1e-12 * equal, "{count}");
    }
}

/// Compare equal, edge-only and individual sizing on the same centres.
/// Count the two cells that reach the maximum by later arrivals, not
/// by position in the sorted list of radii.
#[test]
#[ignore = "measured tables: cargo test --release --features experimental --lib only_the_edge_of_the_golden_disk -- --ignored"]
fn only_the_edge_of_the_golden_disk_needs_larger_dots() {
    for (count, costs, largest, pair, flat, curved) in [
        (
            1_000_u64,
            [3.118, 1.879, 1.553],
            0.9962,
            [54, 88],
            0.037,
            0.0048,
        ),
        (
            5_000,
            [3.282, 1.856, 1.431],
            1.0221,
            [143, 232],
            0.013,
            0.0004,
        ),
        (
            20_000,
            [3.165, 1.866, 1.434],
            1.0037,
            [232, 376],
            0.012,
            0.0009,
        ),
    ] {
        let points = centers(count);
        let mut cells = radii(&points).unwrap();
        let sized = edge_sizes(&points);
        let n = count as f64;
        let band = 4.0 * (PI * n).sqrt();
        let mut edges = 0;
        for (i, (&drawn, &cell)) in sized.radii.iter().zip(&cells).enumerate() {
            // For this disk each centre is at the middle of its area slot.
            if (n - i as f64 - 0.5) < band {
                edges += 1;
                assert_eq!(drawn, cell);
            } else {
                assert_eq!(drawn, sized.inner_radius);
            }
            assert!(drawn >= cell);
        }
        assert_eq!(sized.edge_count, edges);
        let (top, within) = (
            sized.largest_radius / sized.spacing,
            sized.inner_radius / sized.spacing,
        );
        let measured = [
            sized.equal_ink,
            sized.ink,
            cells.iter().map(|r| r * r).sum(),
        ];
        for (cost, want) in measured.into_iter().zip(costs) {
            assert!((cost - want).abs() <= 0.005, "{count}: {measured:?}");
        }
        assert!(within <= 0.771, "{count}: {within}");
        assert!((top - largest).abs() <= 5e-5, "{count}: {top}");
        let spacing = (PI / n).sqrt();
        for r in &mut cells {
            assert!(r.is_finite() && *r > 0.0, "{count}");
            *r /= spacing;
        }
        assert_eq!(reaching(&cells, top), pair, "{count}");
        assert!(pair.iter().all(|later| is_fibonacci(later + 1)));
        let rim = &cells[cells.len() - band.ceil() as usize..];
        check_rim_models(rim, band / 2.0, widest(&cells), pair, flat, curved);
        if count == 5_000 {
            // Compare equal numbers of later arrivals at adjacent counts.
            let next = radii(&centers(count + 1)).unwrap();
            assert!(next.iter().all(|r| r.is_finite() && *r > 0.0), "5001");
            let spacing = (PI / (n + 1.0)).sqrt();
            for (a, b) in rim.iter().rev().zip(next.iter().rev()) {
                assert!((a - b / spacing).abs() <= 0.001);
            }
            assert!((rim[rim.len() - 377] - 0.656).abs() <= 0.002);
        } else if count == 20_000 {
            assert!((rim[rim.len() - 377] - 1.004).abs() <= 0.002);
            check_index_correlations(count, rim);
        }
    }
}

/// The later arrivals of the dots whose radius is within 1e-9 of `top`.
fn reaching(all: &[f64], top: f64) -> Vec<usize> {
    let near = all
        .iter()
        .rev()
        .enumerate()
        .filter(|(_, r)| top - **r <= 1e-9);
    near.map(|(later, _)| later).collect()
}

/// Measured at 20,000 dots: no size read off the index follows what an
/// edge dot needs. The size is the folded difference between the golden
/// turn and a partner's turn of the same index; the partners are `1/r`
/// for plastic, supergolden, supersilver, silver and root five, `1/r^2`
/// for the three cubics, and each with its turn reversed. No correlation
/// with the edge radii passes 0.02.
fn check_index_correlations(count: u64, rim: &[f64]) {
    let mean = |x: &[f64]| x.iter().sum::<f64>() / x.len() as f64;
    let link = |x: &[f64], y: &[f64]| {
        let (mx, my) = (mean(x), mean(y));
        let dot = |a: &[f64], ma: f64, b: &[f64], mb: f64| {
            a.iter()
                .zip(b)
                .map(|(a, b)| (a - ma) * (b - mb))
                .sum::<f64>()
        };
        dot(x, mx, y, my) / (dot(x, mx, x, mx) * dot(y, my, y, my)).sqrt()
    };
    // The growing root of x^3 = a x^2 + b x + 1.
    let root = |a: f64, b: f64| (0..128).fold(1.5_f64, |x, _| (a * x * x + b * x + 1.0).cbrt());
    let phi = (1.0 + 5_f64.sqrt()) / 2.0;
    let cubics = [root(0.0, 1.0), root(1.0, 0.0), root(2.0, 0.0)];
    let partners = cubics
        .iter()
        .flat_map(|r| [1.0 / r, 1.0 / (r * r)])
        .chain([2_f64.sqrt() - 1.0, 1.0 / 5_f64.sqrt()]);
    for partner in partners {
        for rate in [1.0 / phi - partner, 1.0 / phi + partner] {
            let sizes: Vec<f64> = (count - rim.len() as u64..count)
                .map(|dot| {
                    let beat = (dot as f64 * rate).rem_euclid(1.0);
                    2.0 * beat.min(1.0 - beat)
                })
                .collect();
            let found = link(&sizes, rim);
            assert!(found.abs() <= 0.02, "{partner} {rate}: {found}");
        }
    }
}

/// The cell radius, in spacings, of the dot with `later` later arrivals
/// on the edge of a golden disk whose rim is `length` spacings long: the
/// farthest corner of its cell in the flat golden lattice, cut by the
/// rim. The dot `m` places later sits `length * ((m / phi))` along the
/// rim, `(( ))` the signed distance to the nearest whole number, and
/// `m / length` nearer it. It cuts with Fibonacci offsets `m` only, later
/// dots at most `later`, earlier ones within three rim lengths; measured,
/// cutting with every offset in that range gives the same largest errors.
fn lattice_edge_radius(later: usize, length: f64) -> f64 {
    let turn = 2.0 / (1.0 + 5_f64.sqrt());
    let depth = (later as f64 + 0.5) / length;
    let mut cell = std::vec![
        [-length, -length],
        [length, -length],
        [length, depth],
        [-length, depth],
    ];
    let mut spare = Vec::new();
    let (mut low, mut high) = (1, 2);
    while low as f64 <= 3.0 * length {
        for m in [low as f64, -(low as f64)] {
            if m <= later as f64 {
                let along = m * turn - (m * turn).round();
                super::cut(
                    &mut cell,
                    &mut spare,
                    [0.0; 2],
                    [length * along, m / length],
                );
            }
        }
        (low, high) = (high, low + high);
    }
    cell.iter().map(|p| p[0].hypot(p[1])).fold(0.0, f64::max)
}

/// The cell radius, in spacings, of the dot with `later` later arrivals
/// on the edge of a golden disk whose rim is `length` spacings long, to
/// second order: the rim is the circle of radius `length / tau` and the
/// dot `j` lies `(j + 1/2) / length + pi (j + 1/2)^2 / length^3` below
/// it. The dot `m` places later sits `length * ((m / phi))` along the
/// rim; that arc shrinks by its own depth over the radius, and the rim's
/// bend lowers it by the arc squared over twice the radius. With `exact`
/// it is placed exactly instead. It cuts with the same Fibonacci offsets
/// as [`lattice_edge_radius`].
fn curved_edge_radius(later: usize, length: f64, exact: bool) -> f64 {
    let turn = 2.0 / (1.0 + 5_f64.sqrt());
    let big = length / TAU;
    let depth = |j: f64| {
        if exact {
            big * (1.0 - (1.0 - (j + 0.5) / (big * big * PI)).sqrt())
        } else {
            (j + 0.5) / length + PI * (j + 0.5).powi(2) / length.powi(3)
        }
    };
    let z = depth(later as f64);
    // In units of the disk's radius, about its centre.
    let p = [0.0, 1.0 - z / big];
    let mut cell = super::SQUARE.to_vec();
    let mut spare = Vec::new();
    let (mut low, mut high) = (1, 2);
    while low as f64 <= 3.0 * length {
        for m in [low as f64, -(low as f64)] {
            if m <= later as f64 {
                let a = length * (m * turn - (m * turn).round());
                let below = depth(later as f64 - m);
                let q = if exact {
                    let (sin, cos) = (a / big).sin_cos();
                    [(big - below) * sin / big, (big - below) * cos / big]
                } else {
                    let x = a * (1.0 - below / big);
                    let y = z - below - a * a / (2.0 * big);
                    [x / big, p[1] + y / big]
                };
                super::cut(&mut cell, &mut spare, p, q);
            }
        }
        (low, high) = (high, low + high);
    }
    super::farthest(&cell, p) * big
}

/// Compare every rim radius with the flat, second-order and exact
/// Fibonacci-neighbour models. The flat maximum must also pick one
/// of the two sites whose cells share the farthest corner.
fn check_rim_models(rim: &[f64], length: f64, top: f64, pair: [usize; 2], flat: f64, curved: f64) {
    let mut peak = (0.0, 0);
    for (j, &r) in rim.iter().rev().enumerate() {
        let model = lattice_edge_radius(j, length);
        assert!((model - r).abs() <= flat, "flat: {length} {j}");
        if model > peak.0 {
            peak = (model, j);
        }
        for (exact, bound) in [(false, curved), (true, 1e-11)] {
            assert!(
                (curved_edge_radius(j, length, exact) - r).abs() <= bound,
                "curved: {length} {j} {exact}"
            );
        }
    }
    assert!((peak.0 - top).abs() <= 0.005 && pair.contains(&peak.1));
}
