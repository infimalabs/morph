//! Dots a float step apart, read against radii worked from the dots' exact
//! binary values in far more digits than a float holds.

use crate::experimental::fill::{curved_radii, radii, rim_radii};
use std::vec::Vec;

type Dots = &'static [[f64; 2]];

const D: f64 = 1.0 / (1_u64 << 56) as f64;

/// A flat layout and the reach of each of its dots: the largest distance
/// from the dot to a point that every half plane and the disk keep, among
/// every crossing of two bisectors, every crossing of a bisector with the
/// rim and the rim's point opposite the dot, worked in 1,500 decimal
/// digits and then rounded once.
const FLAT: [(&str, Dots, &[f64]); 6] = [
    (
        "a strip across the disk",
        &[
            [0.5, 0.0],
            [0.7071067804794409, 0.7071067804794408],
            [0.5, -3.405493314118966e-101],
            [0.5, -2.142436580114501e-31],
        ],
        &[1.5, 1.3903360675907397, 1.5, 1.5],
    ),
    (
        "least steps at the centre",
        &[
            [0.1275197849116849, 0.48346530843078867],
            [5e-324, 0.0],
            [-0.0, -5e-324],
            [5e-324, 5e-324],
            [5e-324, 1e-323],
        ],
        &[1.0, 1.0, 1.0, 0.9802400473508484, 1.0],
    ),
    (
        "four steps on a column",
        &[
            [0.49033147883532335, 0.8715360238470723],
            [-0.8835931164096864, -0.13862873697724562],
            [0.49033147883532335, 0.8715360238470722],
            [0.49033147883532335, 0.8715360238470721],
            [0.49033147883532335, 0.871536023847072],
            [-1.8266031439421859e-16, -0.9943564382339671],
        ],
        &[
            0.980662957670647,
            1.034929223849774,
            0.9806629576706473,
            0.9806629576706475,
            1.2202095633136043,
            1.2202095633136043,
        ],
    ),
    (
        "the centre between two dots",
        &[[0.0, 0.0], [0.0, D], [19.0 / 32.0, 21.0 / 32.0], [0.0, -D]],
        &[1.0, 1.0, 1.0, 1.0],
    ),
    (
        "three dots off one line",
        &[
            [9.999999999999998e-101, 9.999999999999997e-201],
            [1.0000000000000005e-100, 1.0000000000000003e-200],
            [9.999999999999999e-101, 1.0000000000000006e-200],
            [0.5935682130739446, 0.6765181271985284],
        ],
        &[1.0, 1.0, 0.59865358179996, 1.0],
    ),
    (
        "a needle beside the rim",
        &[[0.9, 0.0], [0.9 - 1e-12, 0.0], [0.9 + 1e-12, 0.0]],
        &[0.43588989435509967, 1.899999999999, 0.43588989435303493],
    ),
];

const LINE: [[f64; 2]; 3] = [
    [0.3, 0.4],
    [0.29999999999999993, 0.4],
    [0.30000000000000004, 0.4],
];
const SIX: [[f64; 2]; 6] = [
    LINE[0],
    LINE[1],
    LINE[2],
    [-0.5, -0.5],
    [0.1, -0.7],
    [-0.6, 0.5],
];
const POLE: [[f64; 2]; 4] = [
    [-0.0, -0.0],
    [-5e-324, -0.0],
    [-5e-324, 5e-324],
    [-0.9045392107934275, 0.30068731385822767],
];

/// A bent layout, its curvature, one of its dots and that dot's chord,
/// worked from every bisector and the rim in 1,400 decimal digits.
const BENT: [(&str, f64, Dots, usize, f64); 6] = [
    ("three on a line", 2.0, &LINE, 0, 1.1851078628778142),
    ("six, spreading", -1.0, &SIX, 0, 0.5772344946584032),
    ("six, closing", 0.5, &SIX, 0, 0.5760387967881746),
    (
        "least steps at the pole",
        3.9999999999999996,
        &POLE,
        1,
        0.7414681348985155,
    ),
    (
        "nine about two places",
        3.2982923297607956,
        &[
            [5e-324, 5e-324],
            [0.8669061727747754, -0.43245491824438975],
            [0.8669061727747754, -0.43245491824438975],
            [0.8669061727747754, -0.4324549182443898],
            [0.0, 5e-324],
            [0.8669061727747756, -0.43245491824438975],
            [0.0, 0.0],
            [1e-160, 0.0],
            [0.8669061727747756, -0.4324549182443898],
        ],
        0,
        0.7789122619655617,
    ),
    (
        "least steps at the pole",
        3.9999999999999996,
        &POLE,
        2,
        0.7552013572093205,
    ),
];

/// How many of the 26 flat reaches `read` returns to the last digit. Any
/// other lies one float step from its reach.
fn exact(read: impl Fn(Dots) -> Option<Vec<f64>>) -> usize {
    let mut exact = 0;
    for (name, dots, reach) in FLAT {
        let got = read(dots).unwrap();
        assert_eq!(got.len(), reach.len(), "{name}");
        for (at, (&got, &want)) in got.iter().zip(reach).enumerate() {
            let off = got.to_bits().abs_diff(want.to_bits());
            assert!(off <= 1, "{name}, dot {at}: {got:?} for {want:?}");
            exact += usize::from(off == 0);
        }
    }
    exact
}

#[test]
fn the_flat_reader_reads_squeezed_dots_to_their_reach() {
    assert_eq!(exact(radii), 23);
}

#[test]
fn the_bent_reader_reads_squeezed_dots_to_their_chord() {
    assert_eq!(exact(|dots| curved_radii(0.0, dots)), 23);
    for (name, k, dots, at, chord) in BENT {
        let got = curved_radii(k, dots).unwrap()[at];
        assert_eq!(got, chord, "{name} at {k}");
    }
}

#[test]
fn the_six_dots_reach_farthest_on_the_rim_at_curvature_one() {
    // On the unit sphere intersect every bisector plane with every other
    // and with z = 1/2. Keep the cap and the first site's five half-spaces.
    // At both 512 and 1024 fractional bits the farther rim end (against
    // site 1) gives 0.60132371326736100305561644, past both corners.
    let chord = 0.601323713267361_f64;
    let whole = curved_radii(1.0, &SIX).unwrap()[0];
    let rim = rim_radii(1.0, &SIX).unwrap()[0].unwrap();
    for got in [whole, rim] {
        assert!(got.to_bits().abs_diff(chord.to_bits()) <= 1, "{got:?}");
    }
}

/// The tests' vector comparison is no referee for these dots: with every
/// cut met it reads past three of the worked radii by a twentieth and more.
#[test]
fn the_vector_comparison_misreads_squeezed_dots() {
    use crate::experimental::fill::curved::met_by_every_cut;
    let (_, dots, reach) = FLAT[4];
    assert!(met_by_every_cut(0.0, dots).unwrap()[2] > 1.05 * reach[2]);
    for (_, k, dots, at, chord) in [BENT[0], BENT[4]] {
        assert!(met_by_every_cut(k, dots).unwrap()[at] > 1.05 * chord);
    }
}
