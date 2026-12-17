//! Whole-ball comparison: two counted strips and a direct quartic window.

use super::{Cover, Point, ball, deal, spacing};
use crate::experimental::{
    fill::BallRadii,
    quasicrystal,
    unified::{UnifiedLaw, covers},
};
use std::{println, vec::Vec};

fn report(name: &str, count: u32, points: Option<Vec<Point>>) {
    let Some(points) = points else {
        println!("{count} {name}: refused");
        return;
    };
    assert_eq!(points.len(), count as usize);
    let s = spacing(points.len());
    let cover = Cover::unbanded(points, s);
    let mut pair = f64::INFINITY;
    let mut crowded = 0;
    for i in 0..cover.points.len() {
        if let Some((_, distance)) = cover.nearest(i) {
            pair = pair.min(distance);
            crowded += usize::from(distance < 0.75);
        }
    }
    assert!(pair < 3.); // A missed neighbour farther than three cannot win.
    let hole = BallRadii::new(&cover.points)
        .unwrap()
        .largest(|| false)
        .unwrap()
        / s;
    println!("{count} {name}: pair {pair:.7}, hole {hole:.7}, crowded {crowded}");
}

pub(super) fn other_covers(n: u32, report: impl Fn(&str, u32, Option<Vec<Point>>)) {
    let plastic = UnifiedLaw::forward(1.).unwrap();
    let strip = covers::cubic(plastic, n.into()).map(|dots| ball(&dots.collect::<Vec<_>>()));
    report("plastic", n, strip);
    let direct =
        quasicrystal::cover::<3>(n).map(|dots| dots.into_iter().map(|p| p.place).collect());
    report("quartic", n, direct);
}

#[test]
#[ignore = "measures two cubic walks and the direct quartic in the closed ball"]
fn spiral_readings_in_the_ball() {
    for n in [100_000, 1_048_576] {
        let count = u64::from(n);
        report("crystal", n, Some(ball(&deal(None, count))));
        other_covers(n, report);
    }
}

#[test]
#[ignore = "compares the two Salem windows with the direct quartic and crystal"]
fn salem_windows_in_the_ball() {
    use quasicrystal::Solid;

    for n in [4096, 16_384, 100_000] {
        report("crystal", n, Some(ball(&deal(None, n.into()))));
        let places = |dots: Vec<quasicrystal::Dot<3>>| dots.into_iter().map(|p| p.place).collect();
        for (name, law) in [
            ("quartic", Solid::Quartic),
            ("Salem-507", Solid::Salem507),
            ("Salem-275", Solid::Salem275),
        ] {
            report(name, n, Some(places(law.cover(n).unwrap())));
        }
    }
}
