//! Forecast a switched four-volume without reading the marker or edges.
#[cfg(test)]
#[path = "volume_tape/adaptive.rs"]
mod adaptive;
#[cfg(test)]
#[path = "volume_tape/decoder.rs"]
mod decoder;
#[cfg(test)]
#[path = "volume_tape/fixed.rs"]
mod fixed;
#[cfg(test)]
#[path = "volume_tape/survivors.rs"]
mod survivors;

use super::{Even, volume_sq, zorn, zorn_norm};
use morph::determinant_in_place;
use morph::experimental::frame::FrameStep::{PaddedGolden, Plastic};
use std::array::from_fn;

type Row = [i128; 12];

// Each symmetric block has six distinct two-by-two minors. Expand them on
// linear forms in N variables (include 1 as a variable for affine entries).
#[cfg(test)]
fn minor_terms<const N: usize>(
    entries: &[[i128; N]; 12],
    mut add: impl FnMut(usize, usize, usize, i128),
) {
    for (block, x) in entries.chunks_exact(6).enumerate() {
        // ab-d², ac-e², bc-f², af-de, be-df, cd-ef for (a,b,c,d,e,f).
        let products = [
            (0, 1, 3, 3),
            (0, 2, 4, 4),
            (1, 2, 5, 5),
            (0, 5, 3, 4),
            (1, 4, 3, 5),
            (2, 3, 4, 5),
        ];
        for (n, (a, b, c, d)) in products.into_iter().enumerate() {
            for i in 0..N {
                for j in 0..N {
                    add(6 * block + n, i, j, x[a][i] * x[b][j] - x[c][i] * x[d][j]);
                }
            }
        }
    }
}

pub(super) fn step(plastic: bool, [a, x, y, w, f, g, h, b]: Even) -> Even {
    let command = if plastic { Plastic } else { PaddedGolden };
    let [x, y, w, f, g, h] = command.pair([x, y, w, f, g, h]).unwrap();
    [a, x, y, w, f, g, h, b]
}

// Six diagonals, then three upper-triangle entries per block. The dyad
// coordinates paired with these last six entries already include the two.
fn row(columns: &[Even; 6]) -> Row {
    let dot = |i: usize, j: usize| {
        columns[i]
            .iter()
            .zip(&columns[j])
            .map(|(&a, &b)| i128::from(a) * i128::from(b))
            .sum::<i128>()
    };
    let mut r = [0; 12];
    for (i, d) in r[..6].iter_mut().enumerate() {
        *d = dot(i, i) - 1;
    }
    let pairs = [(0, 1), (0, 2), (1, 2), (3, 4), (3, 5), (4, 5)];
    r[6..].copy_from_slice(&pairs.map(|(i, j)| dot(i, j)));
    r
}

// The bordered determinant is -det(R) times target · R⁻¹ · (V - V₀).
// Return the forecast in units of det(R), with no rounding or division.
fn forecast(rows: &[Row; 12], det: i128, target: Row, volumes: [i128; 13]) -> i128 {
    let mut border = [[0; 13]; 13];
    for ((out, r), &v) in border.iter_mut().zip(rows).zip(&volumes[1..]) {
        out[..12].copy_from_slice(r);
        out[12] = v - volumes[0];
    }
    border[12][..12].copy_from_slice(&target);
    det * volumes[0] - determinant_in_place(&mut border).unwrap()
}

// Report initial, switched and uninterrupted volumes for one checked cell.
pub(super) fn check() -> [i128; 3] {
    let axis = |j: usize| from_fn(|i| i64::from(i == j));
    let plastic = |x| step(true, x);
    let switched = |x| plastic(step(false, x));
    let mut columns = from_fn(|i| axis(i + 1));
    let rows = from_fn(|_| {
        columns = columns.map(plastic);
        row(&columns)
    });
    let mut scratch = rows;
    let det = determinant_in_place(&mut scratch).unwrap();
    assert_eq!(det.abs(), 15_680);
    let target = row(&columns.map(switched));
    let continued = row(&columns.map(|x| plastic(plastic(x))));

    let volume = |edges: &[Even; 4]| {
        let squared = volume_sq(edges);
        let v = squared.isqrt();
        assert_eq!(v * v, squared);
        v
    };
    // The two sphere states in dimension-dial.md give this same area line.
    // Multiply E, F, U₃, V₂ on the left by its null marker to get four edges.
    let marker = [0, 0, 1, 0, 0, 0, 1, 0];
    let cell = [0, 7, 3, 5].map(|i| zorn(&marker, &axis(i)));
    let golden = |x| step(false, x);
    let p = cell.map(plastic);
    let g = cell.map(golden);
    assert_eq!([volume(&cell), volume(&p), volume(&g)], [2, 3, 3]);
    assert_eq!(volume(&p.map(golden)), 3);
    assert_eq!(volume(&g.map(plastic)), 6);

    let mut reference = None;
    // All eight projective labels with these dyads, on both hands. The first
    // probe separates all sixteen. The second has negative norm, yet its gain
    // is positive: Gram volumes are Euclidean, so |N(p)|³ predicts it and the
    // signed N(p)³ cannot.
    let probes = [[1, 1, 2, 0, 0, 0, 0, 4], [1, 1, 2, 0, 0, 0, 0, -3]];
    assert!(zorn_norm(&probes[0]) > 0 && zorn_norm(&probes[1]) < 0);
    let mut readings = [[0; 2]; 8];
    for (i, pair) in readings.iter_mut().enumerate() {
        let a = [1, 2, -1, -2][i % 4];
        let e = if i < 4 { 1 } else { -1 };
        let z = [a, 1, 2, -1, e, e, e, 2 * e / a];
        assert_eq!(zorn_norm(&z), 0);
        let images = probes.map(|p| [zorn(&p, &z), zorn(&z, &p)]);
        for (hand, (reading, mut edges)) in pair
            .iter_mut()
            .zip([
                [0, 1, 2, 3].map(|i| zorn(&z, &axis(i))),
                [0, 4, 5, 6].map(|i| zorn(&axis(i), &z)),
            ])
            .enumerate()
        {
            // Reset to the starting edges. Probe p scales their volume by |N(p)|³ times
            // ‖pz‖²/‖z‖² on the left hand or ‖zp‖²/‖z‖² on the right; every z has ‖z‖² = 14.
            let moved = probes.map(|p| edges.map(|x| zorn(&zorn(&p, &x), &p)));
            let squares = images.map(|image| {
                image[hand]
                    .into_iter()
                    .map(|x| i128::from(x).pow(2))
                    .sum::<i128>()
            });
            *reading = squares[0];
            let tape = from_fn(|n| {
                if n != 0 {
                    edges = edges.map(plastic);
                }
                volume(&edges)
            });
            assert!(tape[0] > 0);
            for ((p, moved), square) in probes.iter().zip(&moved).zip(squares) {
                let (norm, actual) = (i128::from(zorn_norm(p)), 14 * volume(moved));
                assert_eq!(actual, tape[0] * norm.abs().pow(3) * square);
                assert_eq!(actual == tape[0] * norm.pow(3) * square, norm > 0);
            }
            let prediction = forecast(&rows, det, target, tape);
            let control = forecast(&rows, det, continued, tape);
            let turned = volume(&edges.map(switched));
            let uninterrupted = volume(&edges.map(plastic).map(plastic));
            assert_eq!(prediction, det * turned);
            assert_eq!(control, det * uninterrupted);
            assert_ne!(turned, uninterrupted);
            let (first, _) =
                reference.get_or_insert_with(|| (tape, [tape[0], turned, uninterrupted]));
            assert_eq!(tape.map(|v| v * first[0]), first.map(|v| v * tape[0]));
        }
    }
    let scores = readings.as_flattened_mut();
    scores.sort_unstable();
    assert!(scores.windows(2).all(|pair| pair[0] < pair[1]));
    reference.unwrap().1
}
