//! Move centres along latitude circles, not along the powers clock.

use super::{Cover, Point, body, deal};
use std::{println, vec::Vec};

/// The positive phase moves even strips east (up crossed with the radius).
/// Reverse both signs to put the odd strips in front instead.
fn stagger(cover: &Cover<'_>, rows: bool, phase: f64) -> Vec<Point> {
    let pitch = 3_f64.sqrt() * cover.spacing / 2.;
    let shift = phase * cover.spacing / 4.;
    let mut points = Vec::with_capacity(cover.points.len());
    for (i, &[x, y, z]) in cover.points.iter().enumerate() {
        let radius = x.hypot(z);
        if radius == 0. {
            points.push([x, y, z]);
            continue;
        }
        let row = if rows {
            (y / pitch).floor() as i64
        } else {
            i as i64
        };
        let arc = if row % 2 == 0 { shift } else { -shift };
        let (sin, cos) = (arc / radius).sin_cos();
        points.push([cos * x + sin * z, y, cos * z - sin * x]);
    }
    points
}

/// Count centres with an overlapping neighbour, not unordered pairs.
/// Keep the original indices when counting newly crowded centres.
fn report(name: &str, shares: &[Point], near: &[f64], original: Option<&[f64]>) {
    let mut distances = Vec::with_capacity(near.len());
    for (band, inside) in [("whole", None), ("body", Some(true)), ("caps", Some(false))] {
        distances.clear();
        let mut new = 0;
        for (i, &d) in near.iter().enumerate() {
            if inside.is_some_and(|b| body(&shares[i]) != b) {
                continue;
            }
            distances.push(d);
            if d < 0.75 && original.is_some_and(|old| old[i] >= 0.75) {
                new += 1;
            }
        }
        distances.sort_unstable_by(f64::total_cmp);
        let pair = distances[0];
        let overlap = [0.5, 0.75, 0.9, 1.].map(|width| distances.partition_point(|&d| d < width));
        let count = distances.len();
        let typical = distances[count / 2];
        assert!(typical < 3., "median outside the search boxes");
        println!("{name} {band} {count} {pair:.6} {typical:.6} {overlap:?} {new}");
    }
}

#[test]
#[ignore = "measures physical half-spacing offsets on the ball"]
fn fourteen_with_staggered_rows() {
    for count in [100_000, 1_048_576] {
        println!("{count}: deal band dots pair median overlaps(.5 .75 .9 1) newly-crowded");
        {
            let crystal = deal(None, count);
            let near = Cover::new(&crystal).distances(|_, _| {});
            report("crystal", &crystal, &near, None);
        }
        let shares = deal(Some([1, -2, -1]), count);
        let cover = Cover::new(&shares);
        let near = cover.distances(|_, _| {});
        report("fourteen", &shares, &near, None);
        for (name, rows, phase) in [
            ("row+", true, 1.),
            ("row-", true, -1.),
            ("index+", false, 1.),
            ("index-", false, -1.),
        ] {
            let points = stagger(&cover, rows, phase);
            let shifted = Cover::placed(&shares, points, cover.spacing).distances(|_, _| {});
            report(name, &shares, &shifted, Some(&near));
        }
    }
}
