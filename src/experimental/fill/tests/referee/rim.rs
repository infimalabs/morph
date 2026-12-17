//! What a cell holds of the rim, judged in whole numbers, beside the rim
//! reach the readers are given.
//!
//! The referee works over the address plane, where a cell is cut by
//! planes and the rim is one more; the reach works in the rim's own plane,
//! where a cell is cut by lines and the rim is a circle. They share no
//! step.

use super::super::centers;
use super::cover::{address, select};
use super::{Plane, Point, Stage, Sum, Wide, meet, radius_figure, reach_wide, stage};
use crate::experimental::fill::hull::rim::{Dot, Rim};
use crate::experimental::fill::{curved_radii, radii, rim_radii};
use core::cmp::Ordering::{Equal, Greater, Less};
use std::{println, vec, vec::Vec};

/// What the cell of one dot holds of the rim.
#[derive(Debug, PartialEq)]
struct Held {
    /// For each site at another address, in the order given: how many
    /// points its bisector shares with the rim, and how many of those the
    /// cell holds.
    crossings: Vec<[usize; 2]>,
    /// Whether the cell holds the rim's point opposite the dot; for a dot
    /// on the axis, the rim's point opposite the first axis.
    far: bool,
    /// The chord to the farthest of those points and of the rim's nearest
    /// point that the cell holds.
    reach: Option<f64>,
}

/// The referee's judgement of the dot at address `sites[at]`.
fn held(k: f64, sites: &[Wide], at: usize) -> Option<Held> {
    let Stage {
        planes,
        gauge,
        depth,
        own,
        heavy,
        step,
        halved,
        ..
    } = stage(k, sites, at)?;
    let (rim, others) = planes.split_last()?;
    let mut reach = None::<f64>;
    let mut holds = |point: &Point| {
        let inside = planes.iter().all(|plane| point.side(plane) != Greater);
        if inside {
            let chord = radius_figure(
                point.above(&gauge),
                point.above(&depth),
                &point.under,
                &heavy,
                step + halved,
            );
            reach = Some(reach.map_or(chord, |most| most.max(chord)));
        }
        inside
    };
    let mut crossings = Vec::with_capacity(others.len());
    for plane in others {
        let met = meet(plane, rim);
        let kept = met.iter().map(&mut holds).filter(|&kept| kept).count();
        crossings.push([met.len(), kept]);
    }
    // The rim's nearest and farthest points from the dot lie on the
    // upright plane through the axis and the dot.
    let none = Sum::default;
    let (upright, toward): (Plane, Plane) = if own.iter().all(|part| part.sign() == Equal) {
        (
            [none(), Sum::one(), none(), none()],
            [Sum::one(), none(), none(), none()],
        )
    } else {
        (
            [own[1].clone(), own[0].turned(), none(), none()],
            [own[0].clone(), own[1].clone(), none(), none()],
        )
    };
    let mut far = false;
    for point in meet(rim, &upright) {
        let kept = holds(&point);
        if point.side(&toward) == Less {
            far = kept;
        }
    }
    Some(Held {
        crossings,
        far,
        reach,
    })
}

/// The rim at curvature `k` and each of `sites` of the chart as the rim
/// reads it, also where a site lies past the rim.
fn marks(k: f64, sites: &[[f64; 2]]) -> (Rim, Vec<Dot>) {
    let rim = Rim::new(k).unwrap();
    let dots = (sites.iter())
        .map(|&p| {
            let square = p[0] * p[0] + p[1] * p[1];
            let length = square.sqrt();
            let out = if length == 0.0 {
                [1.0, 0.0]
            } else {
                p.map(|v| v / length)
            };
            // One less the squared length, with what its squares round off.
            let (x, y) = if p[0].abs() >= p[1].abs() {
                (p[0], p[1])
            } else {
                (p[1], p[0])
            };
            let wide = x * x;
            let left = 1.0 - wide;
            let gap = ((-y).mul_add(y, left) - x.mul_add(x, -wide)) + ((1.0 - left) - wide);
            rim.dot(
                p,
                (1.0 - 0.25 * k * square).sqrt(),
                gap,
                1.0 - 0.5 * k * square,
                length,
                out,
            )
        })
        .collect();
    (rim, dots)
}

/// The roundings the reach's chord is allowed beside the referee's, which
/// is rounded once: its low part, its swing and its half angle are each a
/// few products, quotients and roots of figures themselves a few
/// roundings from the dots.
const ROUNDINGS: f64 = 24.0;

/// How many roundings `read` stands from `judged`.
fn apart(read: f64, judged: f64) -> f64 {
    (read - judged).abs() / (judged * f64::EPSILON / 2.0)
}

fn agrees(read: Option<f64>, judged: Option<f64>) -> bool {
    match (read, judged) {
        (None, None) => true,
        (Some(read), Some(judged)) => apart(read, judged) <= ROUNDINGS,
        _ => false,
    }
}

/// Reads the dot `at` among `sites`, which are at distinct addresses, and
/// holds every crossing, the opposite point and the reach to the
/// referee's judgement, which it returns.
fn beside(k: f64, sites: &[[f64; 2]], at: usize) -> Held {
    let (rim, dots) = marks(k, sites);
    let others: Vec<Dot> = (0..sites.len())
        .filter(|&other| other != at)
        .map(|other| dots[other])
        .collect();
    let spots: Vec<Wide> = sites.iter().map(|&p| address(k, p)).collect();
    let judged = held(k, &spots, at).unwrap();
    let (crossings, far) = rim.held(&dots[at], &others);
    assert_eq!(
        (&crossings, far),
        (&judged.crossings, judged.far),
        "curvature {k}, dot {at} of {sites:?}"
    );
    let read = rim.reach(&dots[at], others.into_iter(), &mut Vec::new());
    assert!(
        agrees(read, judged.reach),
        "curvature {k}, dot {at} of {sites:?}: {read:?} beside {:?}",
        judged.reach
    );
    judged
}

/// The eight ways to mirror and swap the axes.
fn frames(sites: &[[f64; 2]]) -> impl Iterator<Item = Vec<[f64; 2]>> + '_ {
    (0..8).map(move |frame| {
        (sites.iter())
            .map(|&[x, y]| {
                let [x, y] = if frame & 4 == 0 { [x, y] } else { [y, x] };
                [
                    if frame & 1 == 0 { x } else { -x },
                    if frame & 2 == 0 { y } else { -y },
                ]
            })
            .collect()
    })
}

/// Flat, the line halfway between the centre and a dot two away touches
/// the rim: the cell past it holds that one point, a float's step farther
/// out nothing, and a step nearer the arc between two crossings.
#[test]
fn a_flat_bisector_crosses_the_rim_twice_touches_it_or_misses_it() {
    let step = 2.0 * f64::EPSILON;
    for (out, crossings, reach) in [
        (2.0, [1, 1], Some(1.0)),
        (2.0 + step, [0, 0], None),
        (2.0 - step, [2, 2], Some(1.0)),
    ] {
        for sites in frames(&[[out, 0.0], [0.0, 0.0]]) {
            let judged = beside(0.0, &sites, 0);
            assert_eq!(judged.crossings, [crossings], "{sites:?}");
            assert!(agrees(reach, judged.reach), "{sites:?}: {judged:?}");
            // The centre's cell holds every point the line shares.
            assert_eq!(beside(0.0, &sites, 1).crossings, [crossings]);
        }
    }
}

/// On the sphere of curvature three the bisector of the pole and a dot on
/// the rim touches the rim opposite that dot: the pole's cell holds that
/// one point, and the dot's the whole rim, with that point its farthest.
/// A dot past the rim, or short of it, gives two crossings or none, and
/// so does the like bisector at curvature minus one, which touches the
/// rim for a dot the square root of five from the centre.
#[test]
fn a_bent_bisector_crosses_the_rim_twice_touches_it_or_misses_it() {
    for sites in frames(&[[0.0, 0.0], [1.0, 0.0]]) {
        let pole = beside(3.0, &sites, 0);
        assert_eq!((pole.crossings, pole.reach), (vec![[1, 1]], Some(1.0)));
        let dot = beside(3.0, &sites, 1);
        assert!(dot.far);
        assert_eq!((dot.crossings, dot.reach), (vec![[1, 1]], Some(1.0)));
    }
    let (mut twice, mut never) = (0, 0);
    for unit in centers(64).into_iter().skip(1) {
        let length = unit[0].hypot(unit[1]);
        for (k, touching) in [(3.0, 1.0), (-1.0, 5.0_f64.sqrt())] {
            for hop in -4_i64..=4 {
                let out = f64::from_bits((touching.to_bits() as i64 + hop) as u64);
                let sites = [[0.0, 0.0], unit.map(|v| v / length * out)];
                let pole = beside(k, &sites, 0).crossings[0];
                assert_eq!(beside(k, &sites, 1).crossings[0][0], pole[0]);
                match pole {
                    [2, 2] => twice += 1,
                    [0, 0] => never += 1,
                    other => assert_eq!(other, [1, 1], "{sites:?}"),
                }
            }
        }
    }
    assert!(twice > 200 && never > 200, "{twice} {never}");
}

/// A flat bisector a few float steps either side of touching the rim, in
/// many directions: the same two crossings or none for both cells.
#[test]
fn an_oblique_flat_bisector_is_placed_either_side_of_touching() {
    let (mut twice, mut never) = (0, 0);
    for unit in centers(64).into_iter().skip(1) {
        let length = unit[0].hypot(unit[1]);
        for hop in -4_i64..=4 {
            let foot = f64::from_bits((1.0_f64.to_bits() as i64 + hop) as u64);
            for half in [0.375, 2.0_f64.powi(-26)] {
                let sites = [foot + half, foot - half].map(|r| unit.map(|v| v / length * r));
                let outer = beside(0.0, &sites, 0).crossings[0];
                assert_eq!(beside(0.0, &sites, 1).crossings[0][0], outer[0]);
                match outer {
                    [2, 2] => twice += 1,
                    [0, 0] => never += 1,
                    other => assert_eq!(other, [1, 1], "{sites:?}"),
                }
            }
        }
    }
    assert!(twice > 400 && never > 400, "{twice} {never}");
}

/// Three dots about the centre, two of them nearly opposite the first:
/// the first's edge of the centre's cell crosses the rim twice with both
/// its corners outside, and the cell holds both crossings.
#[test]
fn an_edge_with_both_corners_outside_gives_both_its_crossings() {
    let about: Vec<[f64; 2]> = [0.0_f64, 160.0, 200.0]
        .iter()
        .map(|turn| {
            let (sine, cosine) = turn.to_radians().sin_cos();
            [0.9 * cosine, 0.9 * sine]
        })
        .collect();
    for k in [0.0, -1.0, 3.0, -64.0] {
        for sites in frames(&[vec![[0.0, 0.0]], about.clone()].concat()) {
            let judged = beside(k, &sites, 0);
            if k <= 0.0 {
                assert_eq!(judged.crossings[0], [2, 2], "curvature {k}: {judged:?}");
            }
            for at in 1..sites.len() {
                beside(k, &sites, at);
            }
        }
    }
}

/// The rim's point opposite a dot stays the dot's where a neighbour is
/// exactly as far from it, or a float's step farther, and is lost to one
/// a step nearer.
#[test]
fn the_opposite_rim_point_is_held_up_to_an_exact_tie() {
    // Flat, (0.25, 0) and (0, 0.75) are both 1.25 from (-1, 0).
    let step = f64::EPSILON;
    for (up, kept) in [(0.75, true), (0.75 + step, true), (0.75 - step, false)] {
        for sites in frames(&[[0.25, 0.0], [0.0, up]]) {
            let judged = beside(0.0, &sites, 0);
            assert_eq!(judged.far, kept, "{sites:?}");
        }
    }
    // At curvature three the pole and a dot on the rim tie at the rim's
    // point opposite the dot; a dot short of the rim leaves it the pole's.
    for (out, kept) in [(1.0, true), (1.0 - step, false)] {
        for sites in frames(&[[out, 0.0], [0.0, 0.0]]) {
            assert_eq!(beside(3.0, &sites, 0).far, kept, "{sites:?}");
        }
    }
}

/// The reader's rim reaches for `sites`, each beside the referee's among
/// all of them.
fn read_beside(k: f64, sites: &[[f64; 2]]) -> Vec<Option<f64>> {
    let read = rim_radii(k, sites).unwrap();
    let spots: Vec<Wide> = sites.iter().map(|&p| address(k, p)).collect();
    for (at, &reach) in read.iter().enumerate() {
        let judged = held(k, &spots, at).unwrap().reach;
        assert!(
            agrees(reach, judged),
            "curvature {k}, dot {at} of {sites:?}: {reach:?} beside {judged:?}"
        );
    }
    read
}

/// Dots a float's step apart on one meridian, or nearly on one, by the
/// rim of the hemisphere. Check both readers against fixed chord lengths.
#[test]
fn squeezed_cells_reach_the_rim_beside_the_referee() {
    let below = f64::from_bits(1.0_f64.to_bits() - 1);
    let read = read_beside(2.0, &[[1.0, 0.0], [below, 0.0]]);
    assert!(apart(read[0].unwrap(), 1.0) <= ROUNDINGS);
    assert!(apart(read[1].unwrap(), 2.0_f64.sqrt()) <= ROUNDINGS);
    for (inner, outer, reach) in [
        (
            [0.9950041651621921, 0.09983341663520602],
            [0.9950041652780258, 0.09983341664682815],
            1.3974087489034674,
        ),
        (
            [0.9999983341525459, 0.001825228561658915],
            [0.999998334268961, 0.0018252285618713996],
            1.293952093990781,
        ),
    ] {
        let read = read_beside(2.0, &[inner, outer]);
        assert!(apart(read[0].unwrap(), 2.0_f64.sqrt()) <= ROUNDINGS);
        assert!(apart(read[1].unwrap(), reach) <= ROUNDINGS, "{read:?}");
    }
}

/// A dot with a neighbour a float's step to either side on one row. The
/// cell between is a strip whose sides turn from each other by about a
/// rounding: at curvature one it keeps both its ends on the rim, at two
/// only the nearer. These chords are a reference's at 120 digits on the
/// dots as given. The referee is not asked: its addresses are rounded at
/// `2^-106` of their size, about what three such dots stand off one line
/// by, and it judges a row of its own.
#[test]
fn a_strip_a_float_step_wide_ends_where_its_dots_say() {
    let step = f64::EPSILON / 4.0;
    let row = [[0.3, 0.4], [0.3 - step, 0.4], [0.3 + step, 0.4]];
    for (k, reaches) in [
        (
            1.0,
            [1.3085240904232742, 1.4012585384440734, 1.3085240904232742],
        ),
        (
            2.0,
            [0.666042593595404, 1.2889677372867592, 1.2475525093224362],
        ),
    ] {
        let read = rim_radii(k, &row).unwrap();
        for (read, reach) in read.iter().zip(reaches) {
            assert!(
                apart(read.unwrap(), reach) <= ROUNDINGS,
                "curvature {k}: {read:?} beside {reach}"
            );
        }
    }
}

/// Two dots on one meridian, the outer on the rim and the inner one or
/// three float steps short of it: the inner reaches the rim's far side,
/// and the outer the crossing of their bisector, where the two squared
/// chords agree.
#[test]
fn a_dot_steps_from_the_rim_leaves_the_rim_dot_its_own_arc() {
    for steps in [1, 3] {
        let a = f64::from_bits(1.0_f64.to_bits() - steps);
        for k in [-1.0_f64, 0.0, 1.0] {
            let rim = (1.0 - k / 4.0).sqrt();
            let mu = (1.0 - k * a * a / 4.0).sqrt();
            let inner = mu + a * rim;
            let outer = (((1.0 - a) * (1.0 + a)) * rim * (rim + a * mu)
                / (1.0 - k * (1.0 + a * a) / 4.0))
                .sqrt()
                / inner;
            let read = read_beside(k, &[[a, 0.0], [1.0, 0.0]]);
            assert!(apart(read[0].unwrap(), inner) <= ROUNDINGS);
            assert!(apart(read[1].unwrap(), outer) <= ROUNDINGS, "{read:?}");
        }
    }
}

/// The cells of a dealt cover that end on the rim, and a sample of those
/// that do not, far below flat, where every line all but touches the
/// rim, and at curvatures either side of it: each beside the referee's
/// judgement among the dots near enough to cut it.
#[test]
fn dealt_rim_reaches_beside_the_referee() {
    let sites = centers(4096);
    let mut order = Vec::new();
    let flat = radii(&sites).unwrap();
    let bent = curved_radii(0., &sites).unwrap();
    for k in [-1000.0, -1.0, 0.0, 3.0] {
        let spots: Vec<Wide> = sites.iter().map(|&p| address(k, p)).collect();
        let read = rim_radii(k, &sites).unwrap();
        let (mut on_rim, mut worst) = (0, 0.0_f64);
        for at in (0..3850).step_by(97).chain((3850..sites.len()).step_by(3)) {
            // An omitted dot can only shrink the held arc. The same
            // distance bound as for a whole cell therefore works with
            // its rim reach alone, and an empty arc stays empty.
            let mut judged = None;
            let (radius, _) = select(k, &spots, at, &mut order, |near, _| {
                judged = held(k, near, 0)?.reach;
                match judged {
                    None => Some(0.),
                    Some(_) if k == 0. => reach_wide(k, near, 0),
                    Some(reach) => Some(reach),
                }
            })
            .unwrap();
            // Compare the complete readers when the referee says the
            // cell's farthest point is on the rim, not an inner corner.
            if k == 0. && judged == Some(radius) {
                assert_eq!(flat[at], bent[at], "rim cell {at}");
                assert!(agrees(Some(flat[at]), judged), "rim cell {at}");
            }
            assert!(
                agrees(read[at], judged),
                "curvature {k}, cell {at}: {:?} beside {judged:?}",
                read[at]
            );
            if let (Some(read), Some(judged)) = (read[at], judged) {
                on_rim += 1;
                worst = worst.max(apart(read, judged));
            }
        }
        println!("curvature {k}: {on_rim} rim cells, at most {worst:.1} roundings apart");
        assert!(on_rim > 0);
    }
}

/// With a separation too small to square, the two bisectors through the
/// central pairs still split the rim. At x=1/2 the bisector y=h/2 keeps
/// the crossing nearest (-1,0), one and a half from either dot to rounding.
#[test]
fn rim_lines_keep_the_scale_of_the_smallest_site_step() {
    let h = f64::from_bits(1);
    for (sites, translated) in [
        ([[0.0, 0.0], [h, 0.0]], false),
        ([[h, 0.0], [0.0, h]], false),
        ([[0.5, 0.0], [0.5, h]], true),
    ] {
        for mut pair in frames(&sites) {
            for _ in 0..2 {
                for k in [-1.0, 0.0, 1.0, 2.0, 3.0] {
                    let far = if translated {
                        (1.0_f64 - k / 16.0).sqrt() + 0.5 * (1.0_f64 - k / 4.0).sqrt()
                    } else {
                        1.0
                    };
                    for read in rim_radii(k, &pair).unwrap() {
                        assert!(agrees(read, Some(far)), "{k}: {pair:?}: {read:?} vs {far}");
                    }
                }
                pair.reverse();
            }
        }
    }
}

/// The two tiny cuts admit only |y| <= h/2; the inner dot excludes
/// the left rim crossing. The right crossing's chord rounds to h/2
/// even though h squared underflows and the crossing's x rounds to 1.
#[test]
fn a_tiny_rim_arc_keeps_its_near_crossing() {
    let h = 2.0_f64.powi(-600);
    for sites in frames(&[[1.0, 0.0], [1.0, h], [1.0, -h], [0.5, 0.0]]) {
        let read = rim_radii(0.0, &sites).unwrap()[0];
        assert!(agrees(read, Some(0.5 * h)), "{sites:?}: {read:?}");
    }
}

/// At closure the rim is the far pole: no cell holds an arc of it.
#[test]
fn the_closed_sphere_has_no_rim_to_hold() {
    let sites = centers(64);
    assert_eq!(rim_radii(4.0, &sites).unwrap(), vec![None; 64]);
    assert_eq!(rim_radii(4.0 + f64::EPSILON * 4.0, &sites), None);
    assert_eq!(rim_radii(4.0, &[[0.0; 2], [f64::NAN, 0.0]]), None);
    assert_eq!(
        rim_radii(4.0_f64.next_down(), &[[0.0; 2]]).unwrap(),
        [Some(1.0)]
    );
}

/// Far below zero the rim reaches of symmetric sets are still known in
/// closed form. With `rim = sqrt(1 - k / 4)` and `mu(r) = sqrt(1 - k r² /
/// 4)`, the squared chord from a dot at radius `r` to the rim's point at
/// the angle `t` from it is `r² rim² + mu² - 2 r rim mu cos t`.
#[test]
fn rim_reaches_keep_their_known_values_far_below_zero() {
    for k in [-1e5, -1e200, -f64::MAX] {
        let rim = (1.0 - 0.25 * k).sqrt();
        let mu = |r: f64| (1.0 - 0.25 * k * r * r).sqrt();
        let to_rim = |r: f64, cosine: f64| {
            let (a, b) = (r * rim, mu(r));
            ((a - b).powi(2) + 2.0 * a * (b * (1.0 - cosine))).sqrt()
        };
        let holds = |dots: &[[f64; 2]], reaches: &[f64]| {
            let found = rim_radii(k, dots).unwrap();
            assert_eq!(found.len(), reaches.len());
            for (read, &known) in found.iter().zip(reaches) {
                assert!(
                    read.is_some_and(|read| apart(read, known) <= 2.0 * ROUNDINGS),
                    "{k:e} {dots:?}: {found:?} is not {reaches:?}"
                );
            }
        };
        // Alone, a dot reaches the rim's point opposite it; from the pole
        // every rim point is at chord one.
        holds(&[[0.0, 0.0]], &[1.0]);
        for r in [0.25, 1.0] {
            holds(&[[r, 0.0]], &[to_rim(r, -1.0)]);
            holds(&[[0.0, -r]], &[to_rim(r, -1.0)]);
            // Beside the pole, both cells end where the line midway
            // crosses the rim, at chord one from each.
            holds(&[[0.0, 0.0], [r, 0.0]], &[1.0, 1.0]);
        }
        // Where the rim meets the bisector of two dots on a meridian
        // their squared chords agree.
        let r = 0.5;
        let gap = (1.0 - r * r) / (mu(r) + r * rim);
        let narrow = gap / (1.0 - r * mu(r) / rim).sqrt();
        holds(&[[r, 0.0], [1.0, 0.0]], &[to_rim(r, -1.0), narrow]);
        // Dots evenly round a circle own equal wedges, each ending at the
        // rim half a wedge to either side.
        for (count, r) in [(2, 1.0), (3, 0.5), (5, 0.9), (6, 1.0)] {
            let turn = core::f64::consts::TAU / f64::from(count);
            let ring: Vec<_> = (0..count)
                .map(|n| {
                    let (sine, cosine) = (turn * f64::from(n)).sin_cos();
                    [r * cosine, r * sine]
                })
                .collect();
            let reach = to_rim(r, (0.5 * turn).cos());
            holds(&ring, &vec![reach; ring.len()]);
        }
    }
}
