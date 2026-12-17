//! Fold a square into eight equal spherical triangles, keeping the radius share.

use super::{Cover, Point, ball_radii, deal, dot, squared};
use core::f64::consts::FRAC_PI_2;
use std::{println, vec::Vec};

/// Each quadrant splits along |x| + |z| = 1. Measure from the centre
/// above the equator, from the nearest corner below. Exchange the axes
/// below so the two directions agree along the equator.
pub(super) fn folded([u, v, volume]: Point) -> Point {
    let (x, z) = (2. * u - 1., 2. * v - 1.);
    let (a, b) = (x.abs(), z.abs());
    let (p, q, sign) = if a + b <= 1. {
        (a, b, 1.)
    } else {
        (1. - b, 1. - a, -1.)
    };
    let r = p + q;
    let radius = volume.cbrt();
    if r == 0. {
        return [0., sign * radius, 0.];
    }
    let (sin, cos) = (FRAC_PI_2 * (q / r)).sin_cos();
    let ring = radius * r * (2. - r * r).sqrt();
    [
        (ring * cos).copysign(x),
        sign * radius * (1. - r * r),
        (ring * sin).copysign(z),
    ]
}

#[test]
fn the_square_meets_its_mirror_at_the_fold() {
    assert_eq!(folded([0.5, 0.5, 0.125]), [0., 0.5, 0.]);
    for edge in [0., 1.] {
        for t in [0., 0.125, 0.25, 0.5] {
            let x = folded([edge, t, 1.]);
            let z = folded([t, edge, 1.]);
            assert!(squared(x, folded([edge, 1. - t, 1.])) < 1e-30);
            assert!(squared(z, folded([1. - t, edge, 1.])) < 1e-30);
            assert!((dot(x, x) - 1.).abs() < 1e-15 && (dot(z, z) - 1.).abs() < 1e-15);
        }
        assert_eq!(folded([edge, edge, 1.]), [0., -1., 0.]);
    }
    assert_eq!(folded([0., 0.5, 1.]), [-1., 0., 0.]);
    assert_eq!(folded([1., 0.5, 1.]), [1., 0., 0.]);
    let diagonal = folded([0.75, 0.75, 1.]);
    assert!(squared(diagonal, [0.5_f64.sqrt(), 0., 0.5_f64.sqrt()]) < 1e-30);
}

/// Squared distance to the four quarter disks traced by the square boundary.
pub(super) fn fold_distance_squared([x, y, z]: Point) -> f64 {
    x.abs().min(z.abs()).powi(2) + y.max(0.).powi(2)
}

/// The same physical regions in either chart. The four folds run from
/// the south pole to the four equatorial axes, through all radii.
fn report(name: &str, chart: &str, cover: Cover<'_>) {
    let points = &cover.points;
    let near: Vec<_> = (0..points.len())
        .map(|i| cover.nearest(i).expect("neighbour within three spacings").1)
        .collect();
    let radii = ball_radii(points).expect("finite places");
    let limit = cover.spacing.powi(2);
    let cap = |p: Point| p[1].powi(2) > 0.81 * dot(p, p);
    let fold = |point| fold_distance_squared(point) <= limit;
    let mut band = Vec::new();
    let mut show = |label: &str, inside: &dyn Fn(Point) -> bool| {
        band.clear();
        band.extend((0..points.len()).filter(|&i| inside(points[i])));
        let row = cover.summary(&band, &near, &radii);
        println!(
            "{} {name} {chart} {label} {} {:.3} {} {:.3} {:.3} {:.3}",
            points.len(),
            row.dots,
            row.pair,
            row.crowded,
            row.near,
            row.hole,
            row.sheet
        );
    };
    show("whole", &|_| true);
    show("body", &|p| !cap(p));
    show("caps", &cap);
    show("caps-away", &|p| cap(p) && !fold(p));
    show("fold", &fold);
    show("away", &|p| !fold(p));
    show("corners", &|[x, y, z]| {
        x * x + z * z + y.max(0.).powi(2) <= limit
    });
    show("midpoints", &|[x, y, z]| {
        x.abs().min(z.abs()).powi(2) + y * y <= limit
    });
}

#[test]
#[ignore = "compares the same ball shares on two charts at the survey counts"]
fn the_poles_and_folds_beside_each_other() {
    println!("count law chart band dots pair crowded median hole sheet");
    for count in [4096, 16_384, 65_536, 262_144] {
        for (name, law) in [
            ("fourteen", Some([1, -2, -1])),
            ("plastic", Some([-1, -1, 0])),
            ("crystal", None),
        ] {
            let shares = deal(law, count);
            report(name, "height", Cover::new(&shares));
            let points = shares.iter().copied().map(folded).collect();
            let square = Cover::placed(&shares, points, super::spacing(shares.len()));
            report(name, "square", square);
        }
    }
}
