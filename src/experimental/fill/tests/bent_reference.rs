use super::referee::{clipping, framed};
use crate::experimental::fill::{CurvedRadii, curved_radii, vector_radii};

// An off-axis site within a few float steps of the rim, with a cell cut
// by three nearby sites and a fourth toward the centre.
fn rim_cluster() -> [[f64; 2]; 5] {
    let x = 0.6;
    let y = f64::from_bits(0.8_f64.to_bits() - 6);
    let u = f64::EPSILON / 2.;
    [
        [x, y],
        [x + u, y],
        [x, y + u],
        [x - 2. * u, y - u],
        [0., 0.],
    ]
}

#[test]
fn one_step_between_sites_keeps_their_bisector_vertical() {
    for d in [f64::from_bits(1), 1e-250] {
        let sites = [[d, d], [2. * d, d], [-0.02, 0.], [0., -0.4], [0., 0.4]];
        // The first two sites cut at x=3d/2. The leftmost corners are
        // at (-0.01, ±0.2) up to O(d), far larger than the sites' spacing.
        let expected = 0.01_f64.hypot(0.2);
        let radius = curved_radii(0., &sites).unwrap()[0];
        assert!(
            (radius - expected).abs() <= 2. * f64::EPSILON * expected,
            "{radius}"
        );
    }
}

#[test]
fn a_bent_cell_keeps_a_chord_whose_square_underflows() {
    let d = 2.0_f64.powi(-540);
    let dots = [[0., 0.], [d, 0.], [-d, 0.], [0., d], [0., -d], [0.5, 0.]];
    let got = curved_radii(-1e4, &dots).unwrap()[0];
    let want = d * core::f64::consts::FRAC_1_SQRT_2;
    assert!((got - want).abs() <= d.next_up() - d, "{got:e} vs {want:e}");
}

#[test]
fn mirrored_latitudes_have_no_rim_crossing() {
    // At 64/17 the two meridian sites have unit directions
    // (8/17, 0, ±15/17). Their common far corner is (-1, 0, 0)
    // on the equator. With a tiny sideways lean, both radii must still
    // agree with the equatorial distance to rounding accuracy.
    let k = 64.0_f64 / 17.0;
    let expected = (50.0_f64 / 64.0).sqrt();
    for k in [k.next_down(), k, k.next_up()] {
        let a = [0.25, 2.0_f64.powi(-700)];
        let b = [1.0, 0.0];
        for sites in [[a, b], [b, a]] {
            for r in curved_radii(k, &sites).unwrap() {
                assert!((r - expected).abs() <= 4. * f64::EPSILON, "{k}: {r}");
            }
        }
    }
}

#[test]
fn hemisphere_rim_owner_stops_at_the_quarter_circle() {
    let rim = [1., 0.];
    let inner = [1.0_f64.next_down(), 0.];
    for sites in [[rim, inner], [inner, rim]] {
        let public = curved_radii(2., &sites).unwrap();
        let vectors = vector_radii(2., &sites).unwrap();
        for (i, p) in sites.into_iter().enumerate() {
            // At z>=0 the outer owner's bisector requires x>=0; on
            // the equator both perpendicular directions are ties. The
            // inner owner retains the opposite equatorial point.
            let expected = if p == rim { 1. } else { 2.0_f64.sqrt() };
            for got in [public[i], vectors[i]] {
                assert!((got - expected).abs() <= 2. * f64::EPSILON, "{p:?}: {got}");
            }
        }
    }
}

// Fixed regression values for the outer owner's equatorial chord.
#[test]
fn hemisphere_rim_crossings_keep_the_pairs_sideways_lean() {
    for (inner, outer, radius) in [
        (
            [0.9950041651621921, 0.09983341663520602],
            [0.9950041652780258, 0.09983341664682815],
            1.3974087489034674,
        ),
        (
            [0.9999983341525459, 0.001825228561658915],
            [0.999998334268961, 0.0018252285618713996],
            1.293952093990781,
        ),
    ] {
        for sites in [[inner, outer], [outer, inner]] {
            for got in [curved_radii(2., &sites), vector_radii(2., &sites)] {
                for (&p, r) in sites.iter().zip(got.unwrap()) {
                    let expected = if p == inner { 2.0_f64.sqrt() } else { radius };
                    assert!((r - expected).abs() <= 4. * f64::EPSILON, "{p:?}: {r}");
                }
            }
        }
    }
}

// Check the actual radius, not agreement between two ways of selecting cuts.
#[test]
fn close_bent_rim_owner_reaches_its_reference_radius() {
    let expected = 1.064_960_856_393_561_3e-14;
    let got = curved_radii(-100., &rim_cluster()).unwrap()[0];
    assert!((got - expected).abs() < 1e-9 * expected, "{got:e}");
}

// At k=4 the rim has closed to a point. This owner's far corner lies a
// quarter of the way round, where the bisectors with the two dots beside
// it on its own meridian meet; they lean from that meridian by parts in
// 10^15.
#[test]
fn close_owner_beside_the_closed_pole_reaches_its_reference_radius() {
    let expected = 0.707_106_758_051_648_7;
    let got = curved_radii(4., &rim_cluster()).unwrap()[0];
    assert!((got - expected).abs() < 1e-9 * expected, "{got:e}");
}

#[test]
fn bent_rim_cell_ends_at_its_two_neighbour_corner() {
    // Bisectors of sites 0 and 3 meet at this chord. Both intersections
    // with the rim are closer.
    let expected = 9.184_776_244_123_226e-16;
    let got = curved_radii(-100., &rim_cluster()).unwrap()[2];
    assert!((got - expected).abs() < 1e-9 * expected, "{got:e}");
}

#[test]
fn clipping_preserves_the_other_cells_in_every_frame() {
    // Round-trip coordinates and curvature captured from crowded draw
    // 465804. Its sin_cos can move the input by a float step, so the
    // draw number is not evidence that site 2 is held or empty.
    let k = 0.635_622_916_784_335_2;
    let dots: [[f64; 2]; 5] = [
        [0.719_779_531_561_203_8, -0.694_202_726_835_276_8],
        [0.719_779_531_560_942_3, -0.694_202_726_835_310_5],
        [0.719_779_531_561_203_8, -0.694_202_726_835_277],
        [0.719_779_531_561_203_3, -0.694_202_726_835_276_5],
        [0.719_779_531_561_203_9, -0.694_202_726_835_277_3],
    ];
    let mut moved = dots;
    moved[2][0] = dots[2][0].next_up();
    check_frames(k, dots, |r| {
        assert!(r.iter().all(|&s| s > 0.0));
        assert!(r[2] < 4.0 * f64::EPSILON, "{r:?}");
    });
    check_frames(k, moved, |r| {
        assert_eq!(r[2], 0.0);
        assert!(r[3..].iter().all(|&s| s > 0.0));
    });
}

// Round-trip inputs from the fixed xorshift stream in curved::crowded.
// Keep the represented coordinates, not a platform's choice of sin_cos.
#[test]
fn clipping_near_the_hemisphere_and_near_flat() {
    // 273944
    let near_half = [
        [-0.8177010035033928, -0.5756431784270049],
        [-0.8177010035033927, -0.5756431784270049],
        [-0.8177010035029748, -0.5756431784272776],
        [-0.8177010035033928, -0.575643178427005],
        [-0.6326161633174112, -0.31222837576438356],
        [0.5, 3.141592653589793e-9],
        [-0.8177010035033931, -0.5756431784270053],
    ];
    let k = 1.9869949456788545;
    check_frames(k, near_half, |r| assert_eq!(r[3], 0.0));
    // One step in the common horizontal input moves the cut inside.
    let mut shifted = near_half;
    for i in [0, 1, 2, 3, 6] {
        shifted[i][0] = shifted[i][0].next_up();
    }
    check_frames(k, shifted, |r| assert!(r[3] > 0.0));

    // 460959
    let near_flat = [
        [-0.34824146553394497, -0.9374048654038286],
        [-0.34824146553394497, -0.9374048654038286],
        [-0.3482414655339453, -0.9374048654038291],
        [1.0, 6.283185307179586e-9],
        [-0.34824146553394525, -0.9374048654038291],
        [-0.3482414655339452, -0.9374048654038291],
        [-0.34824146553347574, -0.9374048654041075],
    ];
    check_frames(1e-300, near_flat, |r| assert_eq!(r[5], 0.0));
}

#[test]
fn crowded_coincidences_keep_their_reaches_across_frames() {
    // 340393 and 423065 from curved::crowded, including repeated sites.
    let a = [-0.03392812751275004, -0.9994242753523043];
    let below = [
        a,
        [-0.033928127512729646, -0.9994242753524184],
        a,
        [0.0, -0.0],
        [-0.03392812751275004, -0.9994242753523044],
        [-0.033928127512729646, -0.9994242753524185],
        [-0.659474573497983, -0.5371618215079372],
        [-0.9590392682810606, -0.28327315420796234],
        a,
    ];
    check_frames(1.4157443444489615, below, |r| {
        assert_eq!([r[0], r[2]], [r[8]; 2]);
    });

    let b = [1.0, 6.283185307179586e-9];
    let c = [0.5519581559368882, 0.8338718091497934];
    let near_closed = [
        b,
        [4.930936882625179e-17, 0.8052831046565082],
        [1.0, 6.2831853071795855e-9],
        [1.0000000000000002, 6.283185078121307e-9],
        c,
        c,
        b,
        [1.0000000000000002, 6.283185541690968e-9],
        [-f64::from_bits(1), 0.0],
    ];
    check_frames(4.0 - 1e-9, near_closed, |r| {
        assert_eq!(r[0], r[6]);
        assert_eq!(r[4], r[5]);
    });
}

pub(super) fn check_frames<const N: usize>(k: f64, dots: [[f64; 2]; N], check: impl Fn(&[f64])) {
    let cells = CurvedRadii::new(k, &dots).unwrap();
    let admitted: [_; N] = core::array::from_fn(|i| cells.admitted(i));
    for frame in 0..8 {
        let framed_dots = dots.map(|p| framed(frame, p));
        let cells = CurvedRadii::new(k, &framed_dots).unwrap();
        for (i, p) in admitted.iter().enumerate() {
            assert_eq!(
                cells.admitted(i),
                framed(frame, *p),
                "frame {frame}, site {i}"
            );
        }
    }
    let base: std::vec::Vec<_> = cells.map(|(_, r)| r).collect();
    assert_eq!(base.len(), N);
    if k < 2.0 {
        for (i, &r) in base.iter().enumerate() {
            assert_eq!(clipping::holds(k, &admitted, i), Some(r > 0.0), "site {i}");
        }
    }
    for frame in 0..8 {
        let framed_dots = dots.map(|p| framed(frame, p));
        let reaches = curved_radii(k, &framed_dots).unwrap();
        assert_eq!(reaches.len(), dots.len());
        check(&reaches);
        for (i, (&r, &s)) in reaches.iter().zip(&base).enumerate() {
            if s > 0.0 {
                assert!(
                    r > 0.0 && (r - s).abs() <= 1e-9 * s,
                    "frame {frame}, site {i}"
                );
            } else {
                assert_eq!(r, 0.0, "frame {frame}, site {i}");
            }
        }
    }
}

#[test]
fn isolated_rim_ties_are_held_in_every_frame() {
    // On the hemisphere's equator the centre ties with both axial sites
    // exactly at x=0. Those two boundary points are held, not clipped.
    let dots = [[0.0, 0.0], [-1.0, 0.0], [1.0, 0.0]];
    for frame in 0..8 {
        let moved = dots.map(|p| framed(frame, p));
        let reaches = curved_radii(2.0, &moved).unwrap();
        assert_eq!(reaches[0], 1.0);
    }
}
