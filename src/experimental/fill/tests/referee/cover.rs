//! Every cell of a dealt cover beside the referee, flat and bent.
//!
//! A reader is given dots of the chart; the referee judges addresses. Flat,
//! a dot is its own address. Bent, the address takes a square root, so it
//! is carried here to twice a float's width, and what a float's rounding
//! of it alone would move is measured beside the reader.

use super::super::centers;
use super::{Beside, Wide, reach_wide, reads};
use crate::experimental::fill::{curved_radii, radii};
use std::{println, vec::Vec};

/// The address `p / sqrt(1 - k |p|² / 4)` of the chart's point `p`, to
/// twice a float's width: the root is a float's and one step of Newton's
/// rule from it, which squares what the float's rounding left.
pub(super) fn address(k: f64, p: [f64; 2]) -> Wide {
    let sum = |a: f64, b: f64| {
        let total = a + b;
        let grown = total - a;
        [total, (a - (total - grown)) + (b - grown)]
    };
    let product = |a: f64, b: f64| [a * b, a.mul_add(b, -(a * b))];
    // `1 - k |p|² / 4`, a head and a tail.
    let ([xx, x], [yy, y]) = (product(p[0], p[0]), product(p[1], p[1]));
    let [square, low] = sum(xx, yy);
    let [bent, lower] = product(-0.25 * k, square);
    let [m, tail] = sum(1.0, bent);
    let tail = tail + (lower - 0.25 * k * (low + (x + y)));
    // `1 / sqrt(m + tail)`: a float `r`, and what `r² (m + tail)` leaves of one.
    let r = 1.0 / m.sqrt();
    let [rr, r_low] = product(r, r);
    let [one, left] = product(m, rr);
    let left = ((1.0 - one) - left) - (m * r_low + tail * rr);
    p.map(|x| {
        let [head, low] = product(x, r);
        sum(head, low + 0.5 * x * r * left)
    })
}

/// The referee's radius of dot `at` among many, from the nearest alone.
/// A dot cuts a cell only where it is nearer some point of it than the
/// cell's own dot is, so no farther from that dot along the surface than
/// twice the cell's reach: in chords, `2 r sqrt(1 - k r² / 4)` for a reach
/// `r` below flat, and from flat up, where chords are lengths in space,
/// less than `2 r`. The nearest dots alone give a cell no smaller, so
/// their reach bounds the cell's, and they are enough once the next dot
/// out is half as far again as that bound. The chords here are floats and
/// choose only which dots the referee is given: the half is far more than
/// their rounding. `order` is room for the choosing.
fn among(k: f64, spots: &[Wide], at: usize, order: &mut Vec<usize>) -> Option<f64> {
    nearest(k, spots, at, order).map(|(radius, _)| radius)
}

/// That radius, and the dots it was read among, the dot itself first.
pub(super) fn nearest(
    k: f64,
    spots: &[Wide],
    at: usize,
    order: &mut Vec<usize>,
) -> Option<(f64, Vec<Wide>)> {
    select(k, spots, at, order, |near, _| reach_wide(k, near, 0))
}

pub(super) fn select(
    k: f64,
    spots: &[Wide],
    at: usize,
    order: &mut Vec<usize>,
    mut judge: impl FnMut(&[Wide], &[usize]) -> Option<f64>,
) -> Option<(f64, Vec<Wide>)> {
    let quarter = 0.25 * k;
    let weight = |[x, y]: &Wide| 1.0 + quarter * (x[0] * x[0] + y[0] * y[0]);
    let own = weight(&spots[at]);
    let away = |other: usize| {
        let (x, y) = (
            spots[other][0][0] - spots[at][0][0],
            spots[other][1][0] - spots[at][1][0],
        );
        ((x * x + y * y) / (own * weight(&spots[other]))).sqrt()
    };
    order.clear();
    order.extend(0..spots.len());
    order.swap(0, at);
    let mut count = 16;
    loop {
        let more = order.len() > count;
        if more {
            // The nearest `count - 1` others, and after them the next out.
            order[1..].select_nth_unstable_by(count - 1, |&a, &b| away(a).total_cmp(&away(b)));
        }
        let near: Vec<Wide> = order.iter().take(count).map(|&spot| spots[spot]).collect();
        let radius = judge(&near, &order[..near.len()])?;
        let bound = 3.0 * radius * (1.0 - quarter.min(0.0) * radius * radius).sqrt();
        if !more || away(order[count]) >= bound {
            return Some((radius, near));
        }
        count *= 2;
    }
}

/// Probe the last ring without having to run the full cover replay. These
/// two curvatures put the rim on opposite sides of the equator condition.
#[test]
fn small_dealt_rim_chords_beside_the_referee() {
    let sites = centers(4096);
    let mut order = Vec::new();
    for k in [-1.0, 3.0] {
        let spots: Vec<_> = sites.iter().map(|&p| address(k, p)).collect();
        let radii = curved_radii(k, &sites).unwrap();
        for at in (3850..sites.len()).step_by(19) {
            let want = among(k, &spots, at, &mut order).unwrap();
            assert!(
                reads(Some(radii[at]), want, 10.0),
                "k={k} cell={at}: {} vs {want}",
                radii[at]
            );
        }
    }
}

/// The outer site of the nearly coincident rim row owns a smaller cap
/// than the crossing selected by the plane cuts. Judging only the chord's
/// arithmetic, not which crossing won, would give about √2 times its reach.
#[test]
fn a_locally_measured_crossing_does_not_certify_a_tiny_rim_cell() {
    let k = 1e-300;
    let sites = [
        [0.43035653038543503, 2.704009828566551e-17],
        [-1.8369701987210294e-16, -0.9999999999999999],
        [0., 0.],
        [0.9283986124465371, 0.37158581297910753],
        [-1.8369701987210294e-16, -0.9999999999999998],
        [-0.5069862355405677, 6.208790705665223e-17],
        [-0.8366042702554052, -0.5162878022918683],
        [-0.8386527966502871, -0.5446663994323974],
        [-1.8369701987210297e-16, -1.],
    ];
    let want = reach_wide(k, &sites.map(|p| address(k, p)), 8).unwrap();
    let got = curved_radii(k, &sites).unwrap()[8];
    assert!(reads(Some(got), want, 10.), "{got} vs {want}");
}

pub(super) const COVERS: [(f64, u64); 10] = [
    (0.0, 4096),
    (-1.0, 4096),
    (3.0, 4096),
    (-64.0, 1024),
    (-8.0, 1024),
    (-0.01, 1024),
    (0.01, 1024),
    (1.0, 1024),
    (2.0, 1024),
    (3.9, 1024),
];

#[test]
#[ignore = "measured: cargo test --release --features experimental --lib every_dealt_cell_beside_the_referee -- --ignored --nocapture"]
fn every_dealt_cell_beside_the_referee() {
    // Each curvature and the golden dots dealt at it. At each the reader
    // is held to ten roundings of the referee's radius.
    let covers = COVERS;
    let mut order = Vec::new();
    let one = std::env::var_os("COVER_CELL").map(|value| {
        let (k, at) = value
            .to_str()
            .and_then(|s| s.split_once(':'))
            .expect("COVER_CELL must be curvature:index");
        let k: f64 = k.parse().expect("expected a curvature");
        let at: usize = at.parse().expect("expected a zero-based cell index");
        assert!(
            (covers.iter()).any(|&(cover, count)| cover == k && (at as u64) < count),
            "unknown cover cell"
        );
        (k, at)
    });
    let report = |k, at, count, read, judged| {
        println!(
            "curvature {k}, cell {at} of {count} dealt golden dots: reader {read:?}, referee {judged:?}"
        );
    };
    let mut broken = Vec::new();
    for (k, count) in covers {
        if one.is_some_and(|(wanted, _)| wanted != k) {
            continue;
        }
        let sites = centers(count);
        let read = if k == 0.0 {
            radii(&sites)
        } else {
            curved_radii(k, &sites)
        }
        .unwrap();
        // Each dot's address to twice a float's width, and the same
        // without the tails. Flat, a dot is its own address.
        let spots: Vec<Wide> = sites.iter().map(|&site| address(k, site)).collect();
        if let Some((_, at)) = one {
            report(
                k,
                at,
                count,
                read[at],
                among(k, &spots, at, &mut order).unwrap(),
            );
            return;
        }
        let heads: Vec<Wide> = (spots.iter())
            .map(|spot| spot.map(|[head, _]| [head, 0.0]))
            .collect();
        let (mut whole, mut moved, mut past) = (Beside::default(), 0_u64, 0_usize);
        let mut worst = None;
        for (at, &radius) in read.iter().enumerate() {
            let judged = among(k, &spots, at, &mut order).unwrap();
            let previous = whole.worst;
            whole.cell(radius, judged);
            if radius != 0.0 && judged != 0.0 && (worst.is_none() || whole.worst > previous) {
                worst = Some((at, radius, judged));
            }
            past += usize::from(!reads(Some(radius), judged, 10.0));
            if k != 0.0 {
                let short = among(k, &heads, at, &mut order).unwrap();
                moved = moved.max(short.to_bits().abs_diff(judged.to_bits()));
            }
        }
        whole.print(format_args!(
            "curvature {k}, every cell of {count} dealt golden dots"
        ));
        println!("  cells past ten roundings of the referee's radius: {past}");
        if let Some((at, read, judged)) = worst {
            report(k, at, count, read, judged);
            println!(
                "  replay: COVER_CELL={k}:{at} cargo test --release --features experimental --lib every_dealt_cell_beside_the_referee -- --ignored --nocapture"
            );
        }
        if k != 0.0 {
            println!(
                "  rounding each address to a float moves the referee's own radius by at most {moved} float steps"
            );
        }
        if past != 0 {
            broken.push(k);
        }
    }
    assert!(broken.is_empty(), "past ten roundings: {broken:?}");
}
