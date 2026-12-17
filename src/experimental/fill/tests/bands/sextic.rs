//! Six rests in the ball: three place a dot directly and three window it.

use super::{Cover, Point, ball, body, deal, dot, spacing, spiral::other_covers};
use crate::{
    cover,
    experimental::{
        fill::BallRadii,
        quasicrystal::sextic::{
            ROOT, ROOT_28, Round, Split, TWENTY_EIGHT, TWENTY_ONE, direct, room, seven_in_21,
            seven_in_28,
        },
    },
};
use core::f64::consts::PI;
use std::{println, vec::Vec};

/// The heptagon's law `x³ + x² − 2x − 1`.
const SEVEN: [i64; 3] = [-1, -2, 1];

/// Three rests in a row under doubling of k: 1, 2, 4 beside 8, 5, 10.
const ROW: Split = [(0, 4), (1, 3), (2, 5)];

/// Generator (1−g)(c²+c−1), with g golden and c a heptagon rest.
/// Shown g = φ, hidden g = 1−φ; heptagon rests greatest first on each side.
const JOIN: [i64; 6] = [-1, -2, 7, 2, -7, -1];
const GOLDEN: Split = [(4, 0), (1, 5), (3, 2)];

fn seven_in_join(t: f64) -> f64 {
    value([-5., -10., 10., 15., 0., -2.], t)
}

fn value(powers: [f64; 6], t: f64) -> f64 {
    powers.iter().rev().fold(0., |sum, c| sum * t + c)
}

fn length(v: Point) -> f64 {
    dot(v, v).sqrt()
}

/// The lengths of the 21-gon's whole number `x + ty` in the rests that keep
/// `√21` and in the other three.
fn lengths(rests: [f64; 6], x: [i32; 3], y: [i32; 3]) -> (f64, f64) {
    let read = |at: usize| {
        let c = seven_in_21(rests[at]);
        let heptagon = |a: [i32; 3]| dot(a.map(f64::from), [1., c, c * c]);
        heptagon(x) + rests[at] * heptagon(y)
    };
    (
        length(ROOT.map(|(at, _)| read(at))),
        length(ROOT.map(|(_, at)| read(at))),
    )
}

/// Closest pair and largest hole in spacings, dots with a neighbour nearer
/// than 0.75, and those of them in the two cones about the second axis
/// that the band reader calls caps.
pub(super) fn figures(points: Vec<Point>) -> (f64, f64, usize, usize) {
    let s = spacing(points.len());
    // The same nearest distances give both the closest pair and the cap count.
    let cover = Cover::unbanded(points, s);
    let (mut pair, mut crowded, mut caps) = (f64::INFINITY, 0, 0);
    for (i, p) in cover.points.iter().enumerate() {
        if let Some((_, distance)) = cover.nearest(i) {
            pair = pair.min(distance);
            if distance < 0.75 {
                crowded += 1;
                caps += usize::from(p[1].abs() > 0.9 * length(*p));
            }
        }
    }
    assert!(pair < 3.); // A missed neighbour farther than three cannot win.
    let hole = BallRadii::new(&cover.points)
        .unwrap()
        .largest(|| false)
        .unwrap()
        / s;
    (pair, hole, crowded, caps)
}

fn show(name: &str, points: Vec<Point>) {
    let count = points.len();
    let (pair, hole, crowded, caps) = figures(points);
    println!("{count} {name}: pair {pair:.7}, hole {hole:.7}, crowded {crowded}, in caps {caps}");
}

#[test]
fn the_twenty_one_has_six_rests_in_two_triples() {
    let rests = cover::real_rests(TWENTY_ONE).expect("six real rests");
    for (rest, k) in rests.into_iter().zip([1., 2., 4., 5., 8., 10.]) {
        assert!((rest - 2. * (2. * PI * k / 21.).cos()).abs() < 1e-14);
    }
    let seven = cover::real_rests(SEVEN).expect("three real rests");
    let root = 21f64.sqrt();
    for (split, signs) in [(ROOT, [1.; 3]), (ROW, [1., -1., 1.])] {
        for (i, (shown, hidden)) in split.into_iter().enumerate() {
            // √21 and the unit (5 + √21)/2 as whole numbers of the law.
            let read = |at: usize| value([3., 12., -8., -10., 2., 2.], rests[at]);
            assert!((read(shown) - signs[i] * root).abs() < 1e-12);
            assert!((read(hidden) + signs[i] * root).abs() < 1e-12);
            let unit = |at: usize| value([4., 6., -4., -5., 1., 1.], rests[at]);
            assert!((unit(shown) - (5. + signs[i] * root) / 2.).abs() < 1e-12);
            assert!((unit(shown) * unit(hidden) - 1.).abs() < 1e-12);
            // Both rests of a pair read the heptagon's number alike.
            let c = seven_in_21(rests[shown]);
            assert!((c - seven_in_21(rests[hidden])).abs() < 1e-12);
            assert!(seven.iter().any(|rest| (rest - c).abs() < 1e-12));
        }
        // Each side of a split meets all three rests of the heptagon.
        let c = split.map(|(shown, _)| seven_in_21(rests[shown]));
        assert!(c[0] != c[1] && c[1] != c[2] && c[0] != c[2]);
    }
    let rests = cover::real_rests(TWENTY_EIGHT).expect("six real rests");
    for (shown, hidden) in ROOT_28 {
        let c = seven_in_28(rests[shown]);
        assert!((c - seven_in_28(rests[hidden])).abs() < 1e-12);
        assert!(seven.iter().any(|rest| (rest - c).abs() < 1e-12));
        // The 28-gon's law is even: a rest's partner is its negative.
        assert!((rests[shown] + rests[hidden]).abs() < 1e-12);
    }
}

#[test]
fn round_deals_bound_the_window_before_searching() {
    for law in [Round::TwentyOne, Round::TwentyEight] {
        for radius in [
            f64::from_bits(1),
            1e-200,
            0.25_f64.next_down(),
            5.0_f64.next_up(),
            1e200,
            f64::MAX,
            f64::INFINITY,
            f64::NAN,
            0.0,
            -1.0,
        ] {
            assert_eq!(law.ball(radius, 1), None);
        }
        for radius in [0.25, law.radius(0.), law.radius(1.), 5.] {
            assert_eq!(law.ball(radius, 1).unwrap(), [[0.; 3]]);
        }
    }
}

#[test]
fn the_unit_shrinks_the_window_and_keeps_the_ball_round() {
    let rests = cover::real_rests(TWENTY_ONE).unwrap();
    let unit = Round::TwentyOne.unit();
    let wide = figures(Round::TwentyOne.ball(2., 4096).unwrap());
    let narrow = figures(Round::TwentyOne.ball(2. / unit, 4096).unwrap());
    assert!((wide.0 - narrow.0).abs() < 1e-9 && (wide.1 - narrow.1).abs() < 1e-9);
    // Six places share each radius, so the cut may keep a different few.
    assert!(wide.2.abs_diff(narrow.2) <= 6 && wide.3.abs_diff(narrow.3) <= 6);
    // Three rests in a row have no such unit: the same shrink changes the set.
    let wide = figures(direct(rests, seven_in_21, ROW, 2., 4096));
    let narrow = figures(direct(rests, seven_in_21, ROW, 2. / unit, 4096));
    assert!((wide.0 - narrow.0).abs() > 1e-3 || (wide.1 - narrow.1).abs() > 1e-3);
}

#[test]
fn four_steps_crowd_every_ball_window() {
    let rests = cover::real_rests(TWENTY_ONE).unwrap();
    let unit = Round::TwentyOne.unit();
    // A spacing is `scale` over the window's radius.
    let scale = (room(rests) / (4. * PI / 3.)).cbrt();
    // Whole numbers x + ty. Each parts two dots once the window's diameter
    // exceeds its windowed length.
    let steps = [
        ([1, 0, 0], [0, 0, 0]),
        ([-1, 1, 1], [2, -1, -1]),
        ([-1, -1, 0], [-2, 1, 1]),
        ([-1, -1, 0], [0, 1, 0]),
    ]
    .map(|(x, y)| lengths(rests, x, y));
    // From the radius where one enters to its return a unit later, each
    // step holds the closest pair under 0.68 spacings until the next enters.
    let mut enters = steps.map(|(_, hidden)| hidden / 2.).to_vec();
    enters.push(unit * enters[0]);
    for (i, (shown, _)) in steps.into_iter().enumerate() {
        assert!(enters[i] < enters[i + 1]);
        assert!(shown * enters[i + 1] / scale < 0.68);
    }
}

#[test]
#[ignore = "measures balls dealt from the 21-gon's six rests beside the crystal"]
fn twenty_one_in_the_ball() {
    let rests = cover::real_rests(TWENTY_ONE).unwrap();
    for n in [100_000_usize, 1_048_576] {
        let shares = deal(None, n as u64);
        let (_, _, _, caps) = figures(ball(&shares));
        assert_eq!(caps, Cover::new(&shares).extremes(|p| !body(p)).2);
        show("crystal", ball(&shares));
        other_covers(n as u32, |name, _, points| match points {
            Some(points) => show(name, points),
            None => println!("{n} {name}: refused"),
        });
        // The walk at rests: a turn, four heights and an order. First the
        // rests greatest first, showing each height in turn; then k = 1, 4
        // and 5 as turn, first height and climb.
        for (name, order, heights) in [
            ("in order", [0, 1, 2, 3, 4, 5], 1..5),
            ("by root", [0, 2, 1, 4, 5, 3], 1..2),
        ] {
            let Some(dots) = cover::rests(order.map(|at| rests[at]), n as u64) else {
                println!("{n} 21 walked {name}: refused");
                continue;
            };
            let dots: Vec<[f64; 6]> = dots.collect();
            for height in heights {
                let shares: Vec<Point> = dots.iter().map(|s| [s[0], s[height], s[5]]).collect();
                show(
                    &std::format!("21 walked {name}, height {height}"),
                    ball(&shares),
                );
            }
        }
        // One enlargement by the unit in twelve equal ratios, then the
        // least crowded radius of a finer sampled sweep.
        let ratios = (0..12).map(|step| Round::TwentyOne.radius(f64::from(step) / 12.));
        for radius in ratios.chain([3.4]) {
            show(
                &std::format!("21 by root, window {radius:.4}"),
                Round::TwentyOne.ball(radius, n).unwrap(),
            );
        }
        for step in 0..6 {
            let radius = Round::TwentyOne.radius(f64::from(step) / 6.);
            show(
                &std::format!("21 in a row, window {radius:.4}"),
                direct(rests, seven_in_21, ROW, radius, n),
            );
        }
        for step in 0..6 {
            let radius = Round::TwentyEight.radius(f64::from(step) / 6.);
            show(
                &std::format!("28 by root, window {radius:.4}"),
                Round::TwentyEight.ball(radius, n).unwrap(),
            );
        }
    }
}

#[test]
fn golden_pairs_each_heptagon_reading_with_its_reverse() {
    let rests = cover::real_rests(JOIN).unwrap();
    let seven = cover::real_rests(SEVEN).unwrap();
    let phi = (1. + 5f64.sqrt()) / 2.;
    assert!((room(rests) - 49. * 5. * 5f64.sqrt()).abs() < 1e-9);
    for ((shown, hidden), c) in GOLDEN.into_iter().zip(seven) {
        for (at, g) in [(shown, phi), (hidden, 1. - phi)] {
            let t = rests[at];
            assert!((seven_in_join(t) - c).abs() < 1e-11);
            // (c²−1) is the inverse of c²+c−1, so 1,t span 1,g and conversely.
            assert!((1. - (c * c - 1.) * t - g).abs() < 1e-12);
            for a in [1., c, c * c] {
                // On each pair of basis vectors multiply (a,0) to (0,a)
                // and (0,a) to (a,a), using the same g in all three axes.
                let read = |x, y| x + (1. - (c * c - 1.) * t) * y;
                assert!((read(0., a) - g * a).abs() < 1e-12);
                assert!((read(a, a) - g * read(0., a)).abs() < 1e-12);
            }
        }
    }
}

#[test]
fn golden_midpoint_and_shortest_neighbour_are_different() {
    use crate::ring::Golden;

    // A constant heptagon register has the same value in all three readings.
    // Divide both squared lengths by three before comparing.
    let one = Golden([1, 0]);
    let phi = Golden([0, 1]);
    let step = |x: Golden| x.checked_mul(phi).unwrap();
    let square = |x: Golden| x.checked_mul(x).unwrap();
    let inside = |x: Golden| {
        let twice_hidden = x.checked_add(x).unwrap().galois().unwrap();
        let gap = square(twice_hidden).checked_sub(square(phi)).unwrap();
        gap.signum() < 0
    };
    let middle = step(step(phi));
    let end = step(middle);
    assert_eq!(phi.checked_add(end), middle.checked_add(middle));
    assert!([phi, middle, end].into_iter().all(inside));
    assert!(inside(phi.checked_add(one).unwrap()));
    assert!(!inside(phi.checked_sub(one).unwrap()));
    assert_eq!(middle.checked_sub(phi), Some(square(phi)));

    // The last tick is exactly on the closed crop at R²/3 = 13 + 21φ.
    let rim = Golden([13, 21]);
    assert_eq!(square(end), rim);
    let smaller = rim.checked_sub(one).unwrap();
    let side = |x| square(x).checked_sub(smaller).unwrap().signum();
    assert_eq!([phi, middle, end].map(side), [-1, -1, 1]);
}

#[test]
#[ignore = "compares a round golden range of ball windows with twenty_one_in_the_ball"]
fn golden_with_seven_in_the_ball() {
    let rests = cover::real_rests(JOIN).unwrap();
    let phi = (1. + 5f64.sqrt()) / 2.;
    for n in [100_000, 1_048_576] {
        for step in 0..6 {
            let radius = phi.powf(f64::from(step) / 6.);
            show(
                &std::format!("golden with seven, window {radius:.4}"),
                direct(rests, seven_in_join, GOLDEN, radius, n),
            );
        }
    }
}
