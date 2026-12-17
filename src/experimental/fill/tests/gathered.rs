//! Tight clusters, lattices, rings and polar sites. Flat and closed
//! references take every site; the vector reference shares the finder
//! but takes intersections without using the order of its faces.

use super::centers;
use super::curved::VECTORS_AGREE;
use super::referee::chart_cells;
use crate::experimental::fill::curved::met_by_every_cut;
use crate::experimental::fill::sphere::met_by_every_site;
use crate::experimental::fill::{
    SQUARE, curved_radii, cut, farthest, radii, sphere_radii, vector_radii,
};
use core::f64::consts::TAU;
use std::vec::Vec;

const CURVATURES: [f64; 5] = [-100.0, -1.0, 0.0, 2.0, 4.0];

/// Shares of one from a fixed xorshift stream.
fn shares(seed: u64) -> impl FnMut() -> f64 {
    let mut state = seed;
    move || {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        (state >> 11) as f64 / (1u64 << 53) as f64
    }
}

/// `count` dots scattered in the box about `at` that reaches `half` each way.
fn boxed(count: usize, seed: u64, at: [f64; 2], half: f64) -> Vec<[f64; 2]> {
    let mut share = shares(seed);
    (0..count)
        .map(|_| at.map(|v| v + half * (2.0 * share() - 1.0)))
        .collect()
}

#[derive(Clone, Copy)]
enum Gathering {
    Inside,
    Rim,
    Lattice,
    Ring,
}

use Gathering::{Inside, Lattice, Rim, Ring};

const LAYOUTS: [Gathering; 4] = [Inside, Rim, Lattice, Ring];

/// Two hundred golden dots joined by one gathering: two hundred dots
/// scattered in a box 2e-9 wide inside the disk and at its rim, a lattice
/// of fifteen by fifteen at spacing 1e-9, and two hundred dots on a circle
/// of radius 1e-9 with a dot at its centre.
fn gatherings() -> Vec<(&'static str, Vec<[f64; 2]>)> {
    LAYOUTS.map(Gathering::full).into()
}

impl Gathering {
    fn full(self) -> (&'static str, Vec<[f64; 2]>) {
        self.make(200, 200, 15)
    }

    fn make(self, spread: u64, count: usize, side: usize) -> (&'static str, Vec<[f64; 2]>) {
        let (name, more) = match self {
            Inside => ("a box inside", boxed(count, 11, [0.5, 0.3], 1e-9)),
            Rim => ("a box at the rim", boxed(count, 12, [0.9, 0.3], 1e-9)),
            Lattice => {
                let dots = (0..side * side)
                    .map(|i| {
                        [
                            0.5 + 1e-9 * (i % side) as f64,
                            0.3 + 1e-9 * (i / side) as f64,
                        ]
                    })
                    .collect();
                ("a lattice", dots)
            }
            Ring => {
                let mut dots = (0..count)
                    .map(|i| {
                        let (s, c) = (TAU * i as f64 / count as f64).sin_cos();
                        [0.5 + 1e-9 * c, 0.3 + 1e-9 * s]
                    })
                    .collect::<Vec<_>>();
                dots.push([0.5, 0.3]);
                ("a ring", dots)
            }
        };
        (name, centers(spread).into_iter().chain(more).collect())
    }
}

/// The dots on the sphere the disk closes to at curvature four.
fn closed(dots: &[[f64; 2]]) -> Vec<[f64; 3]> {
    dots.iter()
        .map(|&[x, y]| {
            let square = x * x + y * y;
            let depth = (1.0 - square).sqrt();
            [x * depth, y * depth, square - 0.5]
        })
        .collect()
}

/// Each flat cell cut by every other dot.
fn flat_by_every_dot(dots: &[[f64; 2]]) -> Vec<f64> {
    let (mut polygon, mut spare) = (Vec::new(), Vec::new());
    dots.iter()
        .map(|&p| {
            polygon.clear();
            polygon.extend_from_slice(&SQUARE);
            for &q in dots.iter().filter(|&&q| q != p) {
                cut(&mut polygon, &mut spare, p, q);
            }
            farthest(&polygon, p)
        })
        .collect()
}

/// Only the flat disk polygon and the closed sphere cut by all sites
/// are independent of neighbour selection. The unordered vector reader
/// shares the finder, not the face reader's arithmetic. Its crossings
/// round, so it is a reference only for layouts such as these, whose
/// closest dots lie a billionth apart, millions of float steps; dots a
/// step apart are pinned to worked radii in `squeezed`.
pub(super) fn comparison(k: f64, dots: &[[f64; 2]]) -> Vec<f64> {
    if k == 0.0 {
        flat_by_every_dot(dots)
    } else if k == 4.0 {
        let mut chords = met_by_every_site(&closed(dots)).unwrap();
        chords.iter_mut().for_each(|r| *r *= 0.5);
        chords
    } else {
        met_by_every_cut(k, dots).unwrap()
    }
}

/// Every radius found is within `share` of the one wanted.
fn agree(name: &str, found: Option<Vec<f64>>, wanted: &[f64], share: f64) {
    let found = found.unwrap_or_else(|| panic!("{name}: no reading"));
    agree_slice(name, &found, wanted, share);
}

fn agree_slice(name: &str, found: &[f64], wanted: &[f64], share: f64) {
    assert_eq!(found.len(), wanted.len(), "{name}");
    for (i, (a, b)) in found.iter().zip(wanted).enumerate() {
        assert!(
            (a - b).abs() <= share * b,
            "{name}: dot {i} reads {a} for {b}"
        );
    }
}

#[test]
fn a_tied_square_grid_keeps_its_radii_when_relabelled_or_reflected() {
    // Off centre so a rim cell's reach also distinguishes which site it is.
    let grid: [[f64; 2]; 20] =
        core::array::from_fn(|i| [(i % 5) as f64 / 8.0 - 0.125, (i / 5) as f64 / 8.0 - 0.25]);
    let flat = flat_by_every_dot(&grid);
    let bent: Vec<_> = (0..grid.len()).map(chart_cells(-1.0, &grid)).collect();
    for sign in [1.0, -1.0] {
        // Reflection also reverses the handedness of the geometric insertion
        // order. Neither ordering is required to produce a particular diagonal.
        for stride in [1, 7] {
            let order: [usize; 20] = core::array::from_fn(|i| i * stride % grid.len());
            let dots = order.map(|i| [sign * grid[i][0], grid[i][1]]);
            agree("flat grid", radii(&dots), &order.map(|i| flat[i]), 1e-12);
            agree(
                "bent grid",
                curved_radii(-1.0, &dots),
                &order.map(|i| bent[i]),
                1e-12,
            );
        }
    }
}

#[test]
fn flat_radii_of_gathered_dots_are_those_cut_by_every_dot() {
    for (name, dots) in gatherings() {
        agree(name, radii(&dots), &flat_by_every_dot(&dots), 1e-3);
    }
}

#[test]
fn bent_radii_of_gathered_dots_match_the_comparison_readers_inside() {
    compare_gathering(Inside);
}

#[test]
fn bent_radii_of_gathered_dots_match_the_comparison_readers_at_the_rim() {
    compare_gathering(Rim);
}

#[test]
fn bent_radii_of_gathered_dots_match_the_comparison_readers_on_a_lattice() {
    compare_gathering(Lattice);
}

#[test]
fn bent_radii_of_gathered_dots_match_the_comparison_readers_on_a_ring() {
    compare_gathering(Ring);
}

fn compare_gathering(layout: Gathering) {
    // Keep the rim and ring witnesses small; the full-size fixtures
    // remain available to the flat, sphere and exact replays.
    let spread = if matches!(layout, Rim | Ring) {
        48
    } else {
        200
    };
    let (name, dots) = layout.make(spread, spread as usize, 15);
    for k in CURVATURES {
        let label = std::format!("{name} k={k}");
        let found = curved_radii(k, &dots).unwrap();
        if k == 4. {
            // Rounding the lift to three sphere coordinates can tilt
            // the sides of a narrow cell enough to move its distant end.
            // The spread sites still have a well-scaled every-site check.
            let sphere = comparison(k, &dots);
            let spread = spread as usize;
            agree_slice(&label, &found[..spread], &sphere[..spread], 1e-3);
            if matches!(layout, Lattice) {
                // Five vertices from clipping all great-circle half-planes
                // in the owner's tangent chart on the 90-digit lift.
                assert!((found[209] - 0.03429044851661662).abs() < 1e-14);
            }
            agree_slice(&label, &found, &met_by_every_cut(k, &dots).unwrap(), 1e-3);
        } else {
            agree_slice(&label, &found, &comparison(k, &dots), 1e-3);
        }
    }
}

#[test]
fn sphere_radii_of_gathered_dots_are_those_cut_by_every_site() {
    for (name, dots) in gatherings() {
        let sites = closed(&dots);
        let every = met_by_every_site(&sites).unwrap();
        agree(name, sphere_radii(&sites), &every, 1e-3);
    }
}

/// Three hundred sites within 1e-9 of a pole, where every height rounds to
/// one: at either pole, and with a first site a quarter turn away, so that
/// the far dot of the search lies in the gathering and outside it.
#[test]
fn sphere_radii_of_sites_beside_a_pole_are_those_cut_by_every_site() {
    let mut share = shares(15);
    let beside = (0..300)
        .map(|_| {
            let r = 1e-9 * share().sqrt();
            let (s, c) = (TAU * share()).sin_cos();
            [r * c, r * s]
        })
        .collect::<Vec<_>>();
    for pole in [-1.0, 1.0] {
        let sites = (beside.iter())
            .map(|&[x, y]| [x, y, pole * (1.0 - x * x - y * y).sqrt()])
            .collect::<Vec<_>>();
        let every = met_by_every_site(&sites).unwrap();
        agree("at the pole", sphere_radii(&sites), &every, 1e-3);
        let apart = [[1.0, 0.0, 0.0]]
            .into_iter()
            .chain(sites)
            .collect::<Vec<_>>();
        let every = met_by_every_site(&apart).unwrap();
        agree("with a site apart", sphere_radii(&apart), &every, 1e-3);
    }
}

/// A gathering by name, its dots, and for some of them their reach.
type Known = (&'static str, &'static [[f64; 2]], &'static [(usize, f64)]);

/// Gatherings far below the disk's rounding, each with a reach known from
/// exact arithmetic on its dots: five dots within 1e-303 of the centre,
/// whose squared distances are smaller than any float; five within 1e-7
/// and five within 1e-15 of one place, a few steps of the floats there
/// apart; and dots 1e-143 apart at the centre beside one a third of the
/// way out, where a side test spans more orders of size than an exact
/// sum of floats can hold. The bent reader finds each cell's neighbours
/// at every curvature; both public disk readers retain the relative
/// accuracy of the known flat radii, even when their squares underflow.
#[test]
fn radii_hold_for_gatherings_far_below_the_disk_s_rounding() {
    let cases: [Known; 4] = [
        (
            "below the floats' squares",
            &[
                [8.077_963_560_727_465e-306, -1.807_974_007_258_318_2e-305],
                [-1.374_685_435_101_307_4e-305, 1.421_288_588_510_789e-304],
                [-1.038_359_054_309_012_7e-303, 1.253_808_192_891_041_2e-303],
                [-2.217_383_816_639_428_6e-304, -5.694_404_816_469_088e-305],
                [-2.448_207_885_897_273_6e-305, 3.599_827_120_449_39e-305],
            ],
            &[(4, 1.679_490_254_470_571_5e-304)],
        ),
        (
            "within 1e-7",
            &[
                [-0.717_051_941_267_598_3, -0.697_019_734_087_829_6],
                [-0.717_051_941_277_754_6, -0.697_019_734_091_572_8],
                [-0.717_051_941_267_599, -0.697_019_734_087_819_4],
                [-0.717_051_983_774_303_5, -0.697_019_619_511_296_2],
                [-0.717_051_911_492_136_4, -0.697_019_751_214_322_1],
            ],
            &[(0, 2.062_914_927_093_147e-8)],
        ),
        (
            "within 1e-15",
            &[
                [0.421_548_541_746_965_27, -0.296_100_431_014_744],
                [0.421_548_541_746_965_7, -0.296_100_431_014_743_04],
                [0.421_548_541_746_965_77, -0.296_100_431_014_744_4],
                [0.421_548_541_746_964_27, -0.296_100_431_014_745_26],
                [0.421_548_541_746_965_27, -0.296_100_431_014_742_87],
            ],
            &[(0, 2.099_336_768_015_228e-15)],
        ),
        (
            "1e-143 apart beside a third",
            &[
                [0.0, 0.0],
                [4.023_734_131_826_588_4e-143, -3.930_242_926_871_392e-143],
                [-6.239_009_454_770_636e-143, 8.992_881_537_491_313e-144],
                [-1.241_184_264_336_724_2e-142, 1.191_441_342_367_008_8e-141],
                [2.537_326_514_506_186_7e-139, -1.211_613_600_749_314_1e-139],
                [-0.366_892_481_423_338_5, -0.266_262_929_510_934_8],
            ],
            &[
                (0, 9.713_928_492_243_692e-142),
                (1, 2.514_831_789_961_020_3e-137),
            ],
        ),
    ];
    // Regression radii at k=4 for the binary chart coordinates. At this
    // scale the lift to three floats can lose a cell's width or square it to zero.
    let closed: [&[f64]; 4] = [
        &[1., 1., 1., 1., 1.6794902544705715e-304],
        &[
            0.7068904775326261,
            0.9999999916364729,
            0.7069151459685238,
            0.9999999916364729,
            0.707511331647378,
        ],
        &[1.5272909082901523e-15, 1., 1., 1., 1.],
        &[
            9.713928492243692e-142,
            2.5148317899610203e-137,
            0.2691560448245267,
            0.9658999840824342,
            0.9724566587723626,
            0.9724566587723626,
        ],
    ];
    for ((name, dots, known), closed) in cases.into_iter().zip(closed) {
        let bent = curved_radii(0.0, dots).unwrap();
        for k in CURVATURES {
            let judged: Vec<_>;
            let reference = if k == 4.0 {
                closed
            } else {
                judged = (0..dots.len()).map(chart_cells(k, dots)).collect();
                &judged
            };
            let found;
            let radii = if k == 0.0 {
                bent.as_slice()
            } else {
                found = curved_radii(k, dots).unwrap();
                &found
            };
            agree_slice(&std::format!("{name} k={k}"), radii, reference, 1e-9);
        }
        let flat = radii(dots).unwrap();
        for &(dot, reach) in known {
            // Even when the rim clips the cell, its interior corners are
            // measured from the dot, not rounded in disk-sized lengths.
            for (reader, got) in [("curvature zero", bent[dot]), ("flat", flat[dot])] {
                assert!(
                    (got / reach - 1.0).abs() <= 1e-12,
                    "{name}, {reader}: dot {dot} reads {got} for {reach}"
                );
            }
        }
    }
}

/// Use the disk reader for a high-accuracy flat comparison: the clipping
/// polygon works in disk-sized lengths and is only a 1e-3 control here.
/// Bent, the vector reader uses the same neighbours in two different ways.
#[test]
fn lifted_vectors_read_gathered_dots_in_hull_order() {
    for (name, dots) in gatherings() {
        for k in CURVATURES {
            let reference = if k == 0.0 {
                radii(&dots).unwrap()
            } else {
                met_by_every_cut(k, &dots).unwrap()
            };
            agree(
                &std::format!("{name} k={k}"),
                vector_radii(k, &dots),
                &reference,
                VECTORS_AGREE,
            );
        }
    }
}

/// Dots on a circle that holds no other share one face of the hull, which
/// has no diagonals of its own: the hull draws some, and the cut across a
/// diagonal is a side of no width, between two edges that are one ray.
/// The cuts before and after such a side leave its whole line, whose far
/// half is no part of the cell.
#[test]
fn lifted_vectors_keep_a_side_of_no_width_to_its_ray() {
    let mut dots = (0..12)
        .map(|i| {
            let (s, c) = (TAU * f64::from(i) / 12.0).sin_cos();
            [0.5 * c, 0.5 * s]
        })
        .collect::<Vec<_>>();
    let beyond = |p: &[f64; 2]| p[0].hypot(p[1]) > 0.55;
    dots.extend(centers(200).into_iter().filter(beyond));
    for k in CURVATURES {
        let every = comparison(k, &dots);
        let name = std::format!("an empty ring at k = {k}");
        agree(&name, vector_radii(k, &dots), &every, VECTORS_AGREE);
    }
}

fn small_layouts(k: f64) {
    let layouts = LAYOUTS.map(|layout| layout.make(4, 4, 2));
    exact_layouts(layouts.into(), 5, &[k]);
}

/// Exact all-site checks on four spread sites plus a four-site gathering
/// (with a hub on the ring), and on every site of the six-site chord.
#[test]
fn gathered_and_chord_cells_beside_the_referee_far_below_flat() {
    small_layouts(-100.);
}

#[test]
fn gathered_and_chord_cells_beside_the_referee_below_flat() {
    small_layouts(-1.);
}

#[test]
fn gathered_and_chord_cells_beside_the_referee_above_flat() {
    small_layouts(2.);
}

/// Same judgment at the original sizes; certified nearest subsets may
/// suffice, but the chord hub can require all sites.
#[test]
#[ignore = "cargo test --release --features experimental --lib full_gathered_and_chord_cells -- --ignored --nocapture"]
fn full_gathered_and_chord_cells() {
    exact_layouts(gatherings(), 300, &[-100., -1., 2.]);
}

fn exact_layouts(mut layouts: Vec<(&str, Vec<[f64; 2]>)>, count: usize, curvatures: &[f64]) {
    let mut chord = super::chord::sliver(count, 13, 1e-12);
    chord.push([0., 0.4]);
    layouts.push(("chord", chord));
    for (name, dots) in layouts {
        for &k in curvatures {
            let reference: Vec<_> = (0..dots.len()).map(chart_cells(k, &dots)).collect();
            let tolerance = if name == "chord" { 1e-6 } else { 1e-3 };
            let label = std::format!("{name} k={k}");
            agree(&label, curved_radii(k, &dots), &reference, tolerance);
            if name != "chord" {
                agree(&label, vector_radii(k, &dots), &reference, VECTORS_AGREE);
            }
        }
    }
}
