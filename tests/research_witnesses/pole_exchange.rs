use std::f64::consts::{PI, TAU};

use morph::search::{CapFit, CapSummary};

type Point = [f64; 2];

const POLE_CENTER_Y: f64 = 0.77;
const POLE_RADIUS: f64 = 0.01;
const PHASE_UNIT: i32 = 16;

fn difference([x, y]: Point, [u, v]: Point) -> Point {
    [x - u, y - v]
}

fn norm([x, y]: Point) -> f64 {
    x.hypot(y)
}

fn pair(angle: f64) -> [Point; 2] {
    let (y, x) = (angle / 2.0).sin_cos();
    [
        [POLE_RADIUS * x, POLE_CENTER_Y + POLE_RADIUS * y],
        [-POLE_RADIUS * x, POLE_CENTER_Y - POLE_RADIUS * y],
    ]
}

fn squared_gap([a, b]: [Point; 2]) -> Point {
    let [x, y] = difference(a, b);
    let squared_diameter = (2.0 * POLE_RADIUS).powi(2);
    [
        (x * x - y * y) / squared_diameter,
        2.0 * x * y / squared_diameter,
    ]
}

fn increment([x, y]: Point, [u, v]: Point) -> f64 {
    (x * v - y * u).atan2(x * u + y * v)
}

fn close(a: f64, b: f64) {
    assert!((a - b).abs() < 2e-12, "{a} != {b}");
}

fn continue_label(previous: Point, frame: Option<[Point; 2]>, cap: u128) -> Option<Point> {
    // Enclose the represented scaled distances, not arbitrary true positions.
    let roots = frame?;
    let bands = roots.map(|p| {
        let d = 1_000_000.0 * norm(difference(previous, p));
        (d.floor() as u128, d.ceil() as u128)
    });
    match CapSummary::prepare(&bands).unwrap().at(cap) {
        CapFit::Guaranteed { slot } => Some(roots[slot]),
        _ => None,
    }
}

#[test]
fn a_returning_pair_can_exchange_labels_in_either_direction() {
    let opening = pair(0.0);
    let mut quadratures = [0.0; 2];
    for (orientation, read) in [1.0, -1.0].into_iter().zip(&mut quadratures) {
        let mut tracked = opening[0];
        let mut carried = opening[0];
        let mut phase = squared_gap(opening);
        let mut turn = 0.0;
        for j in 1..=8 {
            let t = f64::from(j) * PI / 4.0;
            let mut roots = pair(orientation * t);
            if j % 2 == 1 {
                roots.swap(0, 1);
            }
            close(norm(difference(roots[0], roots[1])), 0.02);
            assert_eq!(continue_label(carried, None, 5_000), None);
            assert_eq!(continue_label(carried, Some(roots), 3_000), None);
            assert_eq!(continue_label(carried, Some(roots), 20_000), None);
            carried = continue_label(carried, Some(roots), 5_000).unwrap();
            let mut distances = roots.map(|p| norm(difference(tracked, p)));
            if distances[0] > distances[1] {
                roots.swap(0, 1);
                distances.swap(0, 1);
            }
            close(distances[0], 0.02 * (PI / 16.0).sin());
            close(distances[1], 0.02 * (PI / 16.0).cos());
            tracked = roots[0];
            assert_eq!(carried, tracked);
            let next = squared_gap(roots);
            turn += increment(phase, next);
            phase = next;
            if j == 2 {
                *read = phase[1];
            }
            if j % 4 == 0 {
                for root in roots {
                    let [d0, d1] = pair(t).map(|p| norm(difference(root, p)));
                    close(d0.min(d1), 0.0);
                }
            }
        }
        close(turn / TAU, orientation);
        close(norm(difference(tracked, opening[1])), 0.0);
        // The direct endpoint choice moves zero but selects the wrong label.
        // The single-step motion bound is not valid across the unobserved loop.
        let end = pair(orientation * TAU);
        let [a, b] = end.map(|p| norm(difference(opening[0], p)));
        close(a.min(b), 0.0);
        let nearest = end[usize::from(a > b)];
        close(norm(difference(nearest, carried)), 0.02);
    }
    close(quadratures[0], 1.0);
    close(quadratures[1], -1.0);
    close(quadratures[0] - quadratures[1], 2.0);
    let midpoint = (quadratures[0] + quadratures[1]) / 2.0;
    close((quadratures[0] - midpoint).abs(), 1.0);
    close((quadratures[1] - midpoint).abs(), 1.0);

    let initial = pair(1.0);
    let mut tracked = initial[0];
    let mut phase = squared_gap(initial);
    let mut turn = 0.0;
    for j in 1..=8 {
        let roots = pair((f64::from(j) * PI / 4.0).cos());
        let [d0, d1] = roots.map(|p| norm(difference(tracked, p)));
        assert!(d0 < d1);
        tracked = roots[0];
        let next = squared_gap(roots);
        turn += increment(phase, next);
        phase = next;
    }
    close(turn, 0.0);
    close(norm(difference(tracked, initial[0])), 0.0);
}

// Units are sixteenths of a radian. Each allowed quarter is half open;
// the base-slip support and measurement intervals are closed.
fn supports([x, y]: [i32; 2], error: i32, left: bool, inner_retains: bool) -> bool {
    (0..4).any(|quarter| {
        let middle = quarter == 1 || quarter == 2;
        if (middle == inner_retains) != left {
            return false;
        }
        let shift = if quarter < 2 {
            PHASE_UNIT / 2
        } else {
            -PHASE_UNIT / 2
        };
        let width = PHASE_UNIT / 4;
        let lo = (width * quarter)
            .max(x - error - PHASE_UNIT)
            .max(y - error - shift - PHASE_UNIT);
        let end = width * (quarter + 1);
        let hi = end.min(x + error).min(y + error - shift);
        lo <= hi && lo < end
    })
}

// Independent enumeration at half a grid unit: every nonempty interval
// with integer endpoints contains a lattice point on this refined grid.
fn enumerate([x, y]: [i32; 2], error: i32, left: bool, inner_retains: bool) -> bool {
    let turn = 2 * PHASE_UNIT;
    (0..turn).any(|s| {
        let middle = (turn / 4..3 * turn / 4).contains(&s);
        let other = (s + turn / 2) % turn;
        (middle == inner_retains) == left
            && s <= 2 * (x + error)
            && s + turn >= 2 * (x - error)
            && other <= 2 * (y + error)
            && other + turn >= 2 * (y - error)
    })
}

#[test]
fn paired_phase_and_mark_distinguish_histories_that_marginals_alias() {
    let phases = [0.0, 0.0, PI / 3.0, -PI / 3.0];
    let mean = |marks: [u8; 4], t: f64| -> Point {
        let mut total = [0.0, 0.0];
        for (phase, mark) in phases.into_iter().zip(marks) {
            let (y, x) = (phase + f64::from(mark) * t).sin_cos();
            total[0] += x / 4.0;
            total[1] += y / 4.0;
        }
        total
    };
    let a = [1, 1, 0, 0];
    let b = [0, 0, 1, 1];
    close(norm(difference(mean(a, 0.0), mean(b, 0.0))), 0.0);
    close(mean(a, 0.0)[0], 0.75);
    close(norm(difference(mean(a, PI / 2.0), [0.25, 0.5])), 0.0);
    close(norm(difference(mean(b, PI / 2.0), [0.5, 0.25])), 0.0);
    for (marks, winding) in [(a, 1.0), (b, 0.0)] {
        let mut phase = mean(marks, 0.0);
        let mut turn = 0.0;
        for j in 1..=8 {
            let next = mean(marks, f64::from(j) * TAU / 8.0);
            turn += increment(phase, next);
            phase = next;
        }
        close(turn / TAU, winding);
    }

    let decide = |point, error| [true, false].map(|law| supports(point, error, true, law));
    let forced = [3 * PHASE_UNIT / 8, 5 * PHASE_UNIT / 8];
    assert_eq!(decide(forced, 0), [false, true]);
    assert_eq!(decide(forced, 1), [false, true]);
    assert_eq!(decide(forced, PHASE_UNIT / 8), [true, true]);
    assert_eq!(decide([PHASE_UNIT; 2], 0), [true, true]);
    assert_eq!(decide([0, 0], 0), [false, false]);
    for x in 0..2 * PHASE_UNIT {
        for y in 0..2 * PHASE_UNIT {
            for error in [0, 1, 2] {
                for left in [false, true] {
                    for law in [false, true] {
                        assert_eq!(
                            supports([x, y], error, left, law),
                            enumerate([x, y], error, left, law)
                        );
                    }
                }
            }
        }
    }
}
