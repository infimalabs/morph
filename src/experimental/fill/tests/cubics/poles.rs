//! The two covers of discriminant 169 beside the two of 49, and one of
//! discriminant 2233, each at its rests: read in the caps beside the body,
//! and where the dots nearer than three quarters of a spacing to another
//! sit.

use super::super::bands::{Cover, ball, show, spacing};
use super::{COUNTS, Law, discriminant, rests};
use crate::cover;
use std::{format, println, vec::Vec};

const CROWDED: f64 = 0.75;

/// How near the pole axis a dot is counted as on it, in spacings.
const AXIS: f64 = 3.;

/// The laws read: `a b c` and the law, lowest coefficient first. The last
/// is outside the survey's box.
const LAWS: [(&str, Law); 5] = [
    ("1 -2 -1", [-1, -2, 1]),
    ("-1 -2 1", [1, -2, -1]),
    ("-1 -4 -1", [-1, -4, -1]),
    ("1 -4 1", [1, -4, 1]),
    ("1 -8 -1", [-1, -8, 1]),
];

/// Prints where the crowded dots of `shares` sit: by tenth of the height's
/// cosine and by fifth of the volume share, each of which holds as many
/// dots as the next; then the dots within [`AXIS`] of the pole axis; then
/// the dot of the closest pair.
fn locate(name: &str, shares: &[[f64; 3]]) {
    let count = shares.len();
    let cover = Cover::new(shares);
    let places = ball(shares);
    let near: Vec<f64> = (0..count)
        .map(|at| cover.nearest(at).map_or(f64::INFINITY, |found| found.1))
        .collect();
    let cosine = |at: usize| (1. - 2. * shares[at][1]).abs();
    let from_axis = |at: usize| places[at][0].hypot(places[at][2]) / spacing(count);
    let (mut by_height, mut by_volume) = ([0_usize; 10], [0_usize; 5]);
    for at in (0..count).filter(|&at| near[at] < CROWDED) {
        by_height[((cosine(at) * 10.) as usize).min(9)] += 1;
        by_volume[((shares[at][2] * 5.) as usize).min(4)] += 1;
    }
    let mut axis: Vec<f64> = (0..count)
        .filter(|&at| from_axis(at) < AXIS)
        .map(|at| near[at])
        .collect();
    axis.sort_by(f64::total_cmp);
    let closest = (0..count)
        .min_by(|&a, &b| near[a].total_cmp(&near[b]))
        .expect("a dot");
    println!("  {name} crowded by tenth of the cosine, equator first: {by_height:?}");
    println!("  {name} crowded by fifth of the volume, centre first: {by_volume:?}");
    println!(
        "  {name} within {AXIS} spacings of the axis: {} dots, nearest least {:.3} median {:.3}, crowded {}",
        axis.len(),
        axis[0],
        axis[axis.len() / 2],
        axis.partition_point(|&near| near < CROWDED),
    );
    println!(
        "  {name} closest pair {:.3} at radius {:.3}, cosine {:.3}, {:.2} spacings from the axis",
        near[closest],
        shares[closest][2].cbrt(),
        cosine(closest),
        from_axis(closest),
    );
}

/// Replay: `cargo test --release --features experimental --lib
/// the_thirteen_gon_beside_the_crystal_at_the_poles -- --ignored --nocapture`
#[test]
#[ignore = "prints the covers of discriminants 49 and 169 by cap and body"]
fn the_thirteen_gon_beside_the_crystal_at_the_poles() {
    println!(
        "each cover at each count, whole ball, body, caps: dots, closest pair, dots crowded, median neighbour, largest hole, sheet gap"
    );
    for (name, law) in LAWS {
        let found: [f64; 3] = rests(law).try_into().expect("three real rests");
        println!("{name}: discriminant {}", discriminant(law));
        for count in COUNTS {
            let shares: Vec<_> = cover::rests(found, count).expect("a strip").collect();
            let name = format!("{name} {count}");
            show(&name, &shares);
            locate(&name, &shares);
        }
    }
}
