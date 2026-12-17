//! Equal-area cube layouts shared by the band and surface-hole replays.

use super::Point;
use core::f64::consts::{PI, SQRT_2};

/// Roşca and Plonka's equal-area map from the face `[-1, 1]²` to the part of
/// the unit sphere about `+z` cut off by the planes `z = ±x` and `z = ±y`.
pub(super) fn face([a, b]: [f64; 2]) -> Point {
    let swap = b.abs() > a.abs();
    let (a, b) = if swap { (b, a) } else { (a, b) };
    if a == 0.0 {
        return [0.0, 0.0, 1.0];
    }
    let (sin, cos) = (PI * b / (12.0 * a)).sin_cos();
    let reach = 2.0_f64.powf(0.25) * a / (SQRT_2 - cos).sqrt();
    let (x, y) = (reach * (SQRT_2 * cos - 1.0), reach * SQRT_2 * sin);
    let (x, y) = if swap { (y, x) } else { (x, y) };
    let r2 = x * x + y * y;
    let k = (1.0 - r2 / 4.0).sqrt();
    [k * x, k * y, 1.0 - r2 / 2.0]
}

/// A face, as column `0..3` naming the axis and row `0..2` its sign, with a
/// place on that face.
pub(super) type OnFace = ([usize; 2], [f64; 2]);

/// The face holding a share pair and the pair's place on it.
pub(super) fn patch_of([u, v]: [f64; 2]) -> OnFace {
    let column = ((3.0 * u) as usize).min(2);
    let row = ((2.0 * v) as usize).min(1);
    (
        [column, row],
        [
            6.0 * u - 2.0 * column as f64 - 1.0,
            4.0 * v - 2.0 * row as f64 - 1.0,
        ],
    )
}

/// A point of a face on the unit sphere.
pub(super) fn on_face([column, row]: [usize; 2], at: [f64; 2]) -> Point {
    let [x, y, z] = face(at);
    let mut p = [0.0; 3];
    p[(column + 1) % 3] = x;
    p[(column + 2) % 3] = y;
    p[column] = if row == 0 { z } else { -z };
    p
}

/// The patch layout: the two turns as a place on a face, the order as
/// volume, as the plastic ball takes it.
pub(super) fn patch([u, v, volume]: Point) -> Point {
    let (which, at) = patch_of([u, v]);
    on_face(which, at).map(|c| c * volume.cbrt())
}

/// The band layout's face for a share pair and the pair's place on it. Below
/// `v = 2/3` the shares run along a band of four faces about the second axis,
/// `0..4`, each a `1/4 × 2/3` rectangle. Above it two `1/2 × 1/3` rectangles
/// give the faces on that axis, `4` and `5`.
pub(super) fn band_of([u, v]: [f64; 2]) -> (usize, [f64; 2]) {
    if v < 2.0 / 3.0 {
        let k = ((4.0 * u) as usize).min(3);
        (k, [8.0 * u - 2.0 * k as f64 - 1.0, 3.0 * v - 1.0])
    } else {
        let k = ((2.0 * u) as usize).min(1);
        (4 + k, [4.0 * u - 2.0 * k as f64 - 1.0, 6.0 * v - 5.0])
    }
}

/// A point of a band layout face on the unit sphere. Around the band the
/// first face coordinate turns about the second axis and the second runs
/// along it, so each band face's far edge is the next one's near edge, at
/// the same second coordinate.
pub(super) fn on_band(index: usize, at: [f64; 2]) -> Point {
    let [x, y, z] = face(at);
    match index {
        0 => [x, y, z],
        1 => [z, y, -x],
        2 => [-x, y, -z],
        3 => [-z, y, x],
        4 => [x, z, y],
        _ => [x, -z, y],
    }
}

/// The band layout: the two turns as a place on a band face or a cap, the
/// order as volume.
pub(super) fn band([u, v, volume]: Point) -> Point {
    let (index, at) = band_of([u, v]);
    on_band(index, at).map(|c| c * volume.cbrt())
}
