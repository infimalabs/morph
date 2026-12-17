use crate::experimental::fill::{curved_radii, vector_radii};
use std::vec::Vec;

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
    // These six admitted layouts once lost a cell in at least one frame.
    let mut draw = 0;
    super::curved::crowded(465_804, |k, dots| {
        draw += 1;
        let empty = match draw {
            180_276 => Some(1),
            273_944 => Some(3),
            460_959 => Some(5),
            340_393 | 423_065 | 465_804 => None,
            _ => return,
        };
        let original = curved_radii(k, dots).unwrap();
        assert_eq!(original.len(), dots.len());
        if let Some(i) = empty {
            assert_eq!(original[i], 0., "draw {draw}");
        }
        for frame in 1..8 {
            let moved: Vec<_> = dots
                .iter()
                .map(|&p| super::referee::framed(frame, p))
                .collect();
            let radii = curved_radii(k, &moved).unwrap();
            assert_eq!(radii.len(), dots.len());
            for (&r, &s) in original.iter().zip(&radii) {
                assert!((r - s).abs() <= 1e-9 * r, "draw {draw}, frame {frame}");
            }
        }
    });
}
