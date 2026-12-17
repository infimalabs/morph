//! A law's two turns by powers and exchanged: in the ball, where the chart
//! gives the first to longitude and the second to height, and on the disk,
//! where it gives the first to the angle and the second to the area.

use super::super::super::{Point, ball, crowded_count, sextic::figures, squared};
use super::super::{CIRCLE, FOURTEEN, PLASTIC, SEVEN};
use super::{POWERS, Pair, SWAPPED, shares, turns};
use crate::experimental::bend::Chart;
use crate::experimental::fill::{self, Radii, SphereRadii, closest_pair};
use core::f64::consts::{PI, TAU};
use std::{format, println, vec::Vec};

mod rings;

pub(super) const LAWS: [(&str, [i64; 3]); 3] = [
    ("seven", SEVEN),
    ("fourteen", FOURTEEN),
    ("plastic", PLASTIC),
];
pub(super) const COUNTS: [u64; 3] = [100_000, 256_000, 1_048_576];
/// Fourteen's two turns exchanged, in the heptagon's `α` with both turns
/// reversed.
const MIRRORED_SWAPPED: Pair = [[3, 2], [1, 1]];

/// The unit disk's dot at `turn` of the way round holding `area` of it.
fn disk(turn: f64, area: f64) -> [f64; 2] {
    let (sin, cos) = (TAU * turn).sin_cos();
    [area.sqrt() * cos, area.sqrt() * sin]
}

/// The disk of `count` dots, in spacings, that takes its angle from turn
/// `which` of `law` by powers and its area from the order. The order gives
/// dot `i` the share `(i + ½)/count` of the area, which puts it
/// `√((i + ½)/π)` spacings from the centre whatever the count: a larger
/// count only adds dots outside.
fn spun(law: [i64; 3], which: usize, count: u32) -> Vec<[f64; 2]> {
    (shares(law, POWERS, u64::from(count)).iter().zip(0..count))
        .map(|(dot, i)| {
            let (sin, cos) = (TAU * dot[which]).sin_cos();
            let radius = ((f64::from(i) + 0.5) / PI).sqrt();
            [radius * cos, radius * sin]
        })
        .collect()
}

/// The side of a square that holds one dot's share of the unit disk.
fn spacing(count: usize) -> f64 {
    (PI / count as f64).sqrt()
}

/// Closest pair and largest hole in spacings, and the dots with another
/// nearer than 0.75 spacings, on the closed unit disk.
fn flat(dots: &[[f64; 2]]) -> (f64, f64, usize) {
    let spacing = spacing(dots.len());
    let hole = Radii::new(dots).unwrap().largest(|| false).unwrap();
    (
        closest_pair(dots) / spacing,
        hole / spacing,
        crowded_count(dots, 0.75 * spacing),
    )
}

#[test]
fn fourteens_exchanged_turns_dealt_by_the_library_crowd_3_566_of_100_000() {
    let (_, _, crowded, caps) = figures(ball(&shares(FOURTEEN, SWAPPED, 100_000)));
    assert_eq!((crowded, caps), (3_566, 3_565));
}

/// The cube reads its three shares alike, so exchanging two of them is a
/// reflection.
#[test]
fn exchanging_the_turns_keeps_every_distance_in_the_cube() {
    for (name, law) in LAWS {
        let [dealt, exchanged] = [POWERS, SWAPPED].map(|pair| shares(law, pair, 1_024));
        for i in 0..dealt.len() {
            for j in 0..i {
                let [by_powers, swapped] =
                    [&dealt, &exchanged].map(|dots| squared(dots[i], dots[j]).to_bits());
                assert_eq!(by_powers, swapped, "{name}: {i} {j}");
            }
        }
    }
}

/// Divide `r³ + c₂r² + c₁r + c₀ = 0` by `r³`: with `α = 1/r`,
/// `α²(c₁ + c₀α) + 1 + c₂α = 0`. The dealer's steps `a` and `b` lie within
/// one of `2⁶⁴α` and `2⁶⁴α²`, and `α` between zero and one, so
/// `b(2⁶⁴c₁ + c₀a) + 2⁶⁴(2⁶⁴ + c₂a)` is at most
/// `2⁶⁴(2|c₀| + |c₁| + |c₂|) + |c₀|` in size. It is `2⁶⁴` times
/// `bc₁ + 2⁶⁴ + c₂a + c₀⌊ab/2⁶⁴⌋` plus `c₀` times a whole number below
/// `2⁶⁴`, so that sum is at most `3|c₀| + |c₁| + |c₂|` in size.
#[test]
fn each_laws_squared_turn_is_a_whole_fraction_of_its_turn_with_determinant_one() {
    for ((name, law), determinant) in LAWS.into_iter().zip([1, -1, -1]) {
        let [constant, linear, square] = law.map(i128::from);
        assert_eq!(constant - linear * square, determinant, "{name}");
        let [first, second] = turns(law, POWERS);
        let high = ((u128::from(first) * u128::from(second)) >> 64) as u64;
        let [first, second, high] = [first, second, high].map(i128::from);
        let sum = second * linear + (1 << 64) + square * first + constant * high;
        assert!(
            sum.abs() <= 3 * constant.abs() + linear.abs() + square.abs(),
            "{name}: {sum}"
        );
    }
}

/// Two dots `q` apart in index whose angles differ by `δ` of a turn come
/// nearest where the index is near `q/(4πδ)`, at `√(2qδ)` spacings to
/// first order. The least of these over the strides whose nearest place
/// lies within `count` dots.
fn nearest_by_one_stride(turn: f64, count: u64) -> f64 {
    (1..2_000)
        .filter_map(|stride| {
            let stride = f64::from(stride);
            let part = (stride * turn).fract();
            let apart = part.min(1. - part);
            (stride / (4. * PI * apart) + stride < count as f64)
                .then(|| (2. * stride * apart).sqrt())
        })
        .fold(f64::INFINITY, f64::min)
}

/// The closest pair of each disk by one turn and the order lies among its
/// first 25,000 dots, at the page's figure in ten-thousandths of a spacing.
#[test]
fn a_disk_by_one_turn_and_the_order_keeps_its_closest_pair_as_the_count_grows() {
    let expected = [[3_112., 3_111.], [3_111., 3_110.], [3_946., 3_944.]];
    for ((name, law), expected) in LAWS.into_iter().zip(expected) {
        for (which, expected) in expected.into_iter().enumerate() {
            let dots = spun(law, which, 100_000);
            let [few, many] = [25_000, 100_000].map(|count| closest_pair(&dots[..count]));
            assert_eq!(few.to_bits(), many.to_bits(), "{name} {which}");
            assert_eq!((many * 1e4).round(), expected, "{name} {which}: {many}");
        }
    }
}

/// The four pairs of shares a chart that reads two can be handed from a
/// cubic's deal by powers: which share it reads first and which second.
const READINGS: [(&str, usize, usize); 4] = [
    ("first turn, second turn", 0, 1),
    ("second turn, first turn", 1, 0),
    ("first turn, order", 0, 2),
    ("second turn, order", 1, 2),
];

/// The places of `shares` on the unit sphere, by [`Chart::Sphere`]: the
/// first share is the longitude and the second the height.
fn sphere(shares: &[[f64; 2]]) -> Vec<Point> {
    let place = |shares: &[f64; 2]| Chart::Sphere.place(shares).expect("two shares");
    let [x, center, _] = place(&[0.25, 0.5]);
    let radius = x.abs();
    (shares.iter().map(place))
        .map(|[x, y, z]| [x / radius, (y - center) / radius, z / radius])
        .collect()
}

/// Closest pair in spacings, the dots with another nearer than 0.75
/// spacings, and those of them in the caps: the twentieth of the sphere's
/// area about each pole. A spacing is the side of a square that holds one
/// dot's share of the unit sphere, and distances are chords.
fn round(shares: &[[f64; 2]]) -> (f64, usize, usize, Vec<Point>) {
    let dots = sphere(shares);
    let spacing = (4. * PI / dots.len() as f64).sqrt();
    let marks = fill::crowded(&dots, 0.75 * spacing);
    let crowded = marks.iter().filter(|&&mark| mark).count();
    let caps = (marks.iter().zip(shares))
        .filter(|&(&mark, share)| mark && !(0.05..=0.95).contains(&share[1]))
        .count();
    (closest_pair(&dots) / spacing, crowded, caps, dots)
}

/// The shares of each dot of `dealt` that a chart is handed when it reads
/// share `first` and then share `second`.
fn read(dealt: &[Point], first: usize, second: usize) -> Vec<[f64; 2]> {
    (dealt.iter().map(|dot| [dot[first], dot[second]])).collect()
}

#[test]
fn a_chart_that_reads_two_shares_places_a_cubics_deal_by_its_two_turns_alone() {
    let two = [
        Chart::Square,
        Chart::Cylinder,
        Chart::Torus,
        Chart::Disk,
        Chart::Bowl,
        Chart::Sphere,
    ];
    assert!(
        Chart::ALL
            .into_iter()
            .filter(|chart| chart.reads() == 2)
            .eq(two)
    );
    for (name, law) in LAWS {
        for chart in two {
            let mut turned = false;
            for [first, second, order] in shares(law, POWERS, 1_024) {
                let bits = |shares: &[f64]| chart.place(shares).map(|at| at.map(f64::to_bits));
                let placed = bits(&[first, second, order]);
                assert!(placed.is_some(), "{name} {chart:?}");
                assert_eq!(
                    placed,
                    bits(&[first, second, 1. - order]),
                    "{name} {chart:?}"
                );
                assert_eq!(placed, bits(&[first, second]), "{name} {chart:?}");
                turned |= placed != bits(&[first, order]);
            }
            assert!(turned, "{name} {chart:?}");
        }
    }
}

#[test]
fn plastics_shares_dealt_by_the_library_crowd_the_sphere_as_the_page_lists() {
    let dealt = shares(PLASTIC, POWERS, 100_000);
    let (_, crowded, caps, _) = round(&read(&dealt, 0, 1));
    assert_eq!((crowded, caps), (66_030, 7_081));
    let (_, crowded, caps, _) = round(&read(&dealt, 0, 2));
    assert_eq!((crowded, caps), (7_362, 6_156));
}

/// In spacings, with `v` a dot's height share: the sphere's dot `i` lies
/// `√((i + ½)(1 − v)/π)` from the axis, the disk's `√((i + ½)/π)` shortened
/// by `√(1 − v)`, at the disk's angle, and two dots `q` apart in index lie
/// `q/√(πn)` apart in height. Since `1 − √(1 − v) ≤ v`, for `i < j` the
/// chord on the sphere differs from the distance on the disk by at most
/// `2(j + ½)^(3/2)/(n√π) + (j − i)/√(πn)`, which vanishes as `n` grows.
/// Dot `n − 1 − i` has height share `1 − v` and turns back from the last
/// dot by the angle dot `i` turns on from the first, so the last dots
/// about the other pole are the first ones mirrored and keep the bound.
#[test]
fn about_a_pole_the_sphere_by_one_turn_and_the_order_tends_to_the_disk() {
    for (name, law) in LAWS {
        for count in [100_000, 1_048_576] {
            let n = count as f64;
            let dealt = shares(law, POWERS, count);
            let first = &dealt[..64];
            let last: Vec<Point> = dealt.iter().rev().take(64).copied().collect();
            for which in 0..2 {
                let on_disk: Vec<_> = (first.iter()).map(|dot| disk(dot[which], dot[2])).collect();
                let mut widest: f64 = 0.;
                for pole in [first, &last] {
                    let on_sphere = sphere(&read(pole, which, 2));
                    for j in 0..pole.len() {
                        for i in 0..j {
                            let chord =
                                squared(on_sphere[i], on_sphere[j]).sqrt() * (n / (4. * PI)).sqrt();
                            let [u, w] = on_disk[i];
                            let [s, t] = on_disk[j];
                            let level = (u - s).hypot(w - t) / spacing(count as usize);
                            let height = (j - i) as f64 / (PI * n).sqrt();
                            let bound = 2. * (j as f64 + 0.5).powf(1.5) / (n * PI.sqrt()) + height;
                            widest = widest.max((chord - level).abs());
                            assert!((chord - level).abs() <= bound, "{name} {count} {i} {j}");
                        }
                    }
                }
                println!(
                    "{name} turn {which} at {count}: 64 dots about each pole differ by at most {widest:.5}"
                );
            }
        }
    }
}

/// **Measured** at 100,000 dots: the sphere's closest pair prints as the
/// disk's by the same turn, to four places.
#[test]
fn the_sphere_by_one_turn_and_the_order_prints_the_disks_closest_pair() {
    let printed = [
        ["0.3112", "0.3111"],
        ["0.3111", "0.3110"],
        ["0.3946", "0.3944"],
    ];
    for ((name, law), printed) in LAWS.into_iter().zip(printed) {
        let dealt = shares(law, POWERS, 100_000);
        for (which, printed) in printed.into_iter().enumerate() {
            let (on_sphere, ..) = round(&read(&dealt, which, 2));
            let on_disk = closest_pair(&spun(law, which, 100_000));
            assert_eq!(format!("{on_sphere:.4}"), printed, "{name} {which}");
            assert_eq!(format!("{on_disk:.4}"), printed, "{name} {which}");
        }
    }
}

pub(super) fn show_sphere(name: &str, reading: &str, two: &[[f64; 2]]) {
    let count = two.len();
    let (pair, crowded, caps, dots) = round(two);
    let hole = (SphereRadii::new(&dots).unwrap())
        .map(|(_, reach)| reach)
        .fold(0., f64::max)
        / (4. * PI / count as f64).sqrt();
    println!(
        "  {count:>9} {name:>8} {reading:>23}: {crowded:>7} {:.3}%, caps {caps:>6}, pair {pair:.4}, hole {hole:.4}",
        100. * crowded as f64 / count as f64
    );
}

pub(super) fn show_disk(name: &str, reading: &str, two: impl Iterator<Item = [f64; 2]>) {
    let dots: Vec<_> = two.map(|[turn, area]| disk(turn, area)).collect();
    let count = dots.len();
    let (pair, hole, crowded) = flat(&dots);
    println!(
        "  {count:>9} {name:>8} {reading:>24}: {crowded:>7} {:.3}%, pair {pair:.4}, hole {hole:.4}",
        100. * crowded as f64 / count as f64
    );
}

/// Run with:
/// `cargo test --release --features experimental --lib -- --ignored a_laws_two_turns_on_the_sphere --nocapture --test-threads=1`
#[test]
#[ignore = "survey: deals the sphere from three laws' shares by powers, four readings each"]
fn a_laws_two_turns_on_the_sphere() {
    println!(
        "on the sphere: crowded and its share, of them in the caps, closest pair, largest hole"
    );
    for count in COUNTS {
        for (name, law) in LAWS {
            let dealt: Vec<Point> = shares(law, POWERS, count);
            for (reading, longitude, height) in READINGS {
                show_sphere(name, reading, &read(&dealt, longitude, height));
            }
        }
    }
}

/// Run with:
/// `cargo test --release --features experimental --lib -- --ignored a_laws_two_turns_by_powers_and_exchanged --nocapture --test-threads=1`
#[test]
#[ignore = "survey: deals three laws by powers and with their turns exchanged, in the ball and on the disk"]
fn a_laws_two_turns_by_powers_and_exchanged() {
    println!("in the ball: crowded and its share, of them in the caps, closest pair, largest hole");
    for count in COUNTS {
        let rows = (LAWS.into_iter())
            .flat_map(|(name, law)| {
                [
                    (name, "by powers", law, POWERS),
                    (name, "exchanged", law, SWAPPED),
                ]
            })
            .chain([("seven", "(3,2) (1,1)", SEVEN, MIRRORED_SWAPPED)]);
        for (name, order, law, pair) in rows {
            let (pair, hole, crowded, caps) = figures(ball(&shares(law, pair, count)));
            println!(
                "  {count:>9} {name:>8} {order:>11}: {crowded:>7} {:.3}%, caps {caps:>6}, pair {pair:.4}, hole {hole:.4}",
                100. * crowded as f64 / count as f64
            );
        }
    }
    println!("on the disk: crowded and its share, closest pair, largest hole");
    for count in COUNTS {
        for (name, law) in LAWS {
            let dealt: Vec<Point> = shares(law, POWERS, count);
            let readings = [
                ("angle first, area second", 0, 1),
                ("angle second, area first", 1, 0),
                ("angle first, area order", 0, 2),
                ("angle second, area order", 1, 2),
            ];
            for (reading, angle, area) in readings {
                let two = dealt.iter().map(|dot| [dot[angle], dot[area]]);
                show_disk(name, reading, two);
            }
        }
    }
    println!("a disk by one turn and the order: first-order closest pair within 100,000 dots");
    for (name, law) in LAWS {
        let [first, second] =
            turns(law, POWERS).map(|step| nearest_by_one_stride(step as f64 / CIRCLE, 100_000));
        println!("  {name:>8}: by the first turn {first:.4}, by the second {second:.4}");
    }
}
