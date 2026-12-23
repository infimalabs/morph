use super::{centers, kinds, referee::chart_cells};
use crate::experimental::fill::{CurvedRadii, curved_radii, radii, sphere_radii, vector_radii};
use core::f64::consts::TAU;
use std::vec::Vec;

#[test]
fn closing_ring_and_golden_interior() {
    use core::f64::consts::FRAC_1_SQRT_2;
    // sin/cos at sixteenths of a turn, as binary64 inputs. A last-bit
    // difference between trig libraries changes which sites hit the pole.
    let mut dots = std::vec![
        [1., 0.],
        [0.9238795325112867, 0.3826834323650898],
        [FRAC_1_SQRT_2, FRAC_1_SQRT_2.next_down()],
        [0.38268343236508984, 0.9238795325112867],
        [6.123233995736766e-17, 1.],
        [-0.3826834323650897, 0.9238795325112867],
        [-FRAC_1_SQRT_2.next_down(), FRAC_1_SQRT_2],
        [-0.9238795325112867, 0.3826834323650899],
        [-1., 1.2246467991473532e-16],
        [-0.9238795325112868, -0.38268343236508967],
        [-0.7071067811865477, -0.7071067811865475],
        [-0.38268343236509034, -0.9238795325112865],
        [-1.8369701987210297e-16, -1.],
        [0.38268343236509, -0.9238795325112866],
        [0.7071067811865474, -0.7071067811865477],
        [0.9238795325112865, -0.3826834323650904],
    ];
    dots.extend(centers(50));
    dots.push([0., 0.]);
    let actual = curved_radii(4., &dots).unwrap();
    let vectors = vector_radii(4., &dots).unwrap();
    // Independently at 72 and 125 decimal digits: lift each exact input
    // p to u=(2p sqrt(g), 2g−1), g=max(0,1−|p|²). Normalize both signs
    // of (u_j−u_i)×(u_k−u_i) for every pair; keep corners nearer i than
    // every other site. Chord on this sphere is sqrt((1−u_i·corner)/2).
    // At 11 the winner is (6,64); at 1 it is (13,63).
    for (i, expected) in [
        (11, 0.115_931_743_810_313_42),
        (1, 0.126_108_004_097_361_74),
    ] {
        for (reader, got) in [("bent", actual[i]), ("vectors", vectors[i])] {
            assert!(
                (got - expected).abs() <= VECTORS_AGREE * expected,
                "{reader} site {i}: {got:e} vs {expected:e}"
            );
        }
    }
}

/// Flat, the reading is the disk's own. Closed, the lift is the sphere of
/// radius one half about height one quarter, and the reading is the
/// sphere's at half the size.
#[test]
fn flat_and_closed_readings_are_the_disk_and_the_sphere() {
    for count in [64, 1_000, 4_096] {
        let dots = centers(count);
        let flat = curved_radii(0.0, &dots).unwrap();
        let disk = radii(&dots).unwrap();
        assert!(flat.iter().zip(&disk).all(|(a, b)| (a - b).abs() <= 1e-9));

        let lifted: Vec<_> = (dots.iter())
            .map(|&[x, y]| {
                let square = x * x + y * y;
                let mu = (1.0 - square).sqrt();
                [x * mu, y * mu, square - 0.5]
            })
            .collect();
        let closed = curved_radii(4.0, &dots).unwrap();
        let sphere = sphere_radii(&lifted).unwrap();
        let near = |(a, b): (&f64, &f64)| (a - 0.5 * b).abs() <= 1e-9;
        assert!(closed.iter().zip(&sphere).all(near));
    }
}

/// The ten nearest disk addresses to one site of a uniform random cloud.
/// Its spherical cell has its farthest corner at the bisectors with dots
/// 3 and 5. At 80 decimal digits the chord there is 0.0058157915124647303:
/// normalize the directions and take the unit cross product of their two
/// differences from dot 0. Interpolating a clipped edge lost over 400 ulp.
#[test]
fn beginning_each_dot_s_neighbours_elsewhere_in_their_turn_preserves_the_radii() {
    use crate::experimental::fill::hull::LATER_START;

    let dots = [
        [0.28030383074306703, 0.2751619753081106],
        [0.2814248494574705, 0.27587055839928887],
        [0.27816156062492436, 0.27550814534654317],
        [0.2783351416168145, 0.2743062486299384],
        [0.2840679672881132, 0.2761132302763438],
        [0.2836031943412022, 0.27213861656719734],
        [0.28053777577278177, 0.2793346232323659],
        [0.28209143819342863, 0.280358877630621],
        [0.2813059554325221, 0.2807601415391161],
        [0.2858009929319228, 0.2769291271530852],
    ];
    let sphere = dots.map(|[x, y]: [f64; 2]| {
        let s = x * x + y * y;
        let m = 2.0 * (1.0 - s).sqrt();
        [m * x, m * y, 1.0 - 2.0 * s]
    });
    let read = || {
        [
            radii(&dots).unwrap(),
            curved_radii(0.0, &dots).unwrap(),
            curved_radii(2.0, &dots).unwrap(),
            curved_radii(4.0, &dots).unwrap(),
            sphere_radii(&sphere).unwrap(),
            crate::experimental::fill::vector_radii(2.0, &dots).unwrap(),
        ]
    };
    let first = read();
    LATER_START.set(true);
    let later = read();
    LATER_START.set(false);
    assert_eq!(first, later);
    // Allow the rounding of the input directions in the spherical reader.
    assert!((first[4][0] - 0.005_815_791_512_464_73).abs() < 1e-16);
}

/// A reader that stops between cells is given each dot's place and the
/// reach [`curved_radii`] gives it, with the cells left counted down.
#[test]
fn cells_read_one_at_a_time_give_the_reaches_read_at_once() {
    let dots = centers(1_000);
    for k in [0.0, 2.0, 4.0] {
        let all = curved_radii(k, &dots).unwrap();
        let mut cells = CurvedRadii::new(k, &dots).unwrap();
        for (at, &reach) in all.iter().enumerate() {
            assert_eq!(cells.unread(), dots.len() - at);
            assert_eq!(cells.next(), Some((at, reach)), "k = {k}");
        }
        assert_eq!(cells.next(), None);
        assert_eq!(cells.unread(), 0);
        assert_eq!(cells.size_hint(), (0, Some(0)));
        assert!(!cells.refused());
    }
}

#[test]
fn a_lost_cell_ends_the_reading_without_consuming_the_unread_sites() {
    let dots = [[-0.5, 0.0], [0.0, 0.0], [0.5, 0.0]];
    for frame in 0..8 {
        let moved = dots.map(|p| super::referee::framed(frame, p));
        let mut cells = CurvedRadii::new(1.0, &moved).unwrap();
        assert_eq!(cells.next().unwrap().0, 0);
        assert!(!cells.refused());

        // The middle site owns an open neighborhood of itself. Inject
        // a lost reach, not an empty cell, leaving one site after it.
        assert_eq!(cells.keep(1, None), None);
        assert!(cells.refused());
        assert_eq!(cells.size_hint(), (0, Some(0)));
        assert_eq!(cells.next(), None);
        assert_eq!(cells.next(), None);
        assert_eq!(cells.unread(), 2);
    }
}

#[test]
fn a_cell_clipped_away_at_the_rim_does_not_lose_the_next_site() {
    // Crowded layout 180276. After the rim projection the second site
    // lies outside. No point on the hemisphere belongs to it.
    let sites = [
        [-0.998_551_751_404_463_8, 0.053_799_626_086_782_76],
        [-0.998_551_751_404_905_4, 0.053_799_626_086_764_016],
        [-0.998_551_751_404_905_5, 0.053_799_626_086_764_016],
        [0.289_593_110_459_132_16, 0.676_745_948_326_256_9],
        [f64::from_bits(1), 0.0],
        [0.289_593_110_459_132_1, 0.676_745_948_326_256_9],
        [-1.233_242_815_757_176_3e-301, -9.923_664_250_536_86e-301],
    ];
    let cells = CurvedRadii::new(2.0, &sites).unwrap();
    super::referee::clipping::assert_surrounded(
        cells.admitted(1),
        [0, 2, 3].map(|i| cells.admitted(i)),
    );
    super::bent_reference::check_frames(2.0, sites, |found| {
        assert_eq!(found[1], 0.);
        assert!((found[2] - 1.).abs() <= f64::EPSILON);
    });
}

/// Each dot's reach read straight off the surface, with no lift and no
/// cutting. The disk's point at radius `p` lies at the distance `r` from
/// the centre whose round patch has area `pi p²`, which is
/// `2 pi (1 - C(r)) / k`, so its cosine `C` is `1 - k p² / 2` and its sine
/// `S` has `k S² = 1 - C²`. Between two points the law of cosines gives the
/// cosine of their distance, `C C' + k S S'` times the cosine of the turn
/// between them. One less that cosine, over `k`, grows with the distance.
/// The two rings repeat after one sector, so assign samples from just
/// that sector to their nearest site, pooling equivalent sites by ring.
fn sampled_rings(k: f64, dots: &[[f64; 2]], sector: f64) -> [f64; 2] {
    let polar = |[x, y]: [f64; 2]| {
        let p = x.hypot(y);
        let c = 1.0 - 0.5 * k * p * p;
        let s = ((1.0 - c * c) / k).sqrt();
        let turn = if p > 0.0 { [x / p, y / p] } else { [1.0, 0.0] };
        (c, turn.map(|v| v * s))
    };
    let sites: Vec<_> = dots.iter().map(|&dot| polar(dot)).collect();
    let mut most = [0.0_f64; 2];
    for sample in (0..=16).flat_map(|a| {
        let (y, x) = (sector * f64::from(a) / 16.0).sin_cos();
        (0..=128).map(move |i| {
            let r = f64::from(i) / 128.0;
            [r * x, r * y]
        })
    }) {
        let (c, v) = polar(sample);
        let versine =
            |&(site, w): &(f64, [f64; 2])| (1.0 - (c * site + k * (v[0] * w[0] + v[1] * w[1]))) / k;
        let (nearest, least) = (sites.iter().map(versine).enumerate())
            .min_by(|a, b| a.1.total_cmp(&b.1))
            .unwrap();
        let ring = nearest % 2;
        most[ring] = most[ring].max(least);
    }
    most.map(|half| (2.0 * half).sqrt())
}

/// The antipode has height 2/k - r²/2. Until it enters the disk (height
/// at most 1/2), the farthest point is on the rim on the opposite meridian.
#[test]
fn one_site_reaches_the_rim_until_its_antipode_enters() {
    let r = 0.5;
    let transition = 4.0 / (1.0 + r * r);
    for k in [2.0_f64, transition, 3.5] {
        let expected = if k < transition {
            (1.0 - k * r * r / 4.0).sqrt() + r * (1.0 - k / 4.0).sqrt()
        } else {
            2.0 / k.sqrt()
        };
        let reach = curved_radii(k, &[[r, 0.0]]).unwrap()[0];
        assert!(
            (reach - expected).abs() < 1e-12,
            "{k}: {reach} != {expected}"
        );
    }
}

/// Three equally spaced rim sites each own a wedge. Its farthest corner
/// is the pole (chord one) or the rim at a sixth of a turn (chord mu).
#[test]
fn rim_wedges_switch_farthest_corner_at_zero_curvature() {
    let y = 3.0_f64.sqrt() / 2.0;
    let sites = [[1.0, 0.0], [-0.5, y], [-0.5, -y]];
    for k in [-16.0_f64, 0.0, 3.5] {
        let expected = (1.0 - k / 4.0).sqrt().max(1.0);
        for reach in curved_radii(k, &sites).unwrap() {
            assert!(
                (reach - expected).abs() < 1e-12,
                "{k}: {reach} != {expected}"
            );
        }
    }
}

/// Four quarter-turns of an interior address enclose the closed pole.
/// Its diagonal corner has tan(theta) = sqrt(2) times the tangent of
/// half the neighbour's polar angle; chord on this sphere is sin(theta/2).
#[test]
fn an_interior_ring_does_not_collapse_onto_the_closed_pole() {
    let x = 1.0_f64.next_down();
    let y = 7.0 * 2.0_f64.powi(-29);
    let gap = 15.0 * 2.0_f64.powi(-58) - 2.0_f64.powi(-106);
    let reach = (0.5 * (2.0 * gap / (1.0 - gap)).sqrt().atan()).sin();
    let dots = [
        [1.0, 0.0],
        [x, y],
        [-y, x],
        [-x, -y],
        [y, -x],
        [0.0, -1.0],
        [0.0, 0.0],
    ];
    // Adding the antipode cannot cut this cell.
    for n in [6, 7] {
        let got = curved_radii(4.0, &dots[..n]).unwrap();
        assert!((got[0] / reach - 1.0).abs() < 1e-9);
        assert_eq!(got[0], got[5]); // Both exact rim addresses are the pole.
    }
}

#[test]
fn curved_readings_match_a_sampled_surface() {
    // Stagger the second ring by half a sector. Both kinds of site
    // have neighbours on their own ring and across the gap.
    let sector = core::f64::consts::TAU / 32.0;
    let dots: Vec<_> = (0..64)
        .map(|i| {
            let (y, x) = (0.5 * f64::from(i) * sector).sin_cos();
            let r = if i % 2 == 0 { 0.3 } else { 0.8 };
            [r * x, r * y]
        })
        .collect();
    for k in [-1.0, 2.0] {
        let found = curved_radii(k, &dots).unwrap();
        let direct = sampled_rings(k, &dots, sector);
        for (i, &reach) in found.iter().enumerate() {
            assert!(
                (reach - direct[i % 2]).abs() <= 0.02,
                "{k} site {i}: {reach} vs {direct:?}"
            );
        }
    }
}

#[test]
fn close_sites_keep_their_own_arc_of_the_rim() {
    let a = 0.9;
    let holds = |k, a, b, inner: f64, outer: f64| {
        // Reversing the input swaps the two answers, not the cells.
        for (xs, want) in [([a, b], [inner, outer]), ([b, a], [outer, inner])] {
            let got = curved_radii(k, &xs.map(|x| [x, 0.0])).unwrap();
            for (r, expected) in got.into_iter().zip(want) {
                assert!(
                    (r - expected).abs() < 1e-9 * expected,
                    "{xs:?}: {r} != {expected}"
                );
            }
        }
    };
    for e in [1e-8, 1e-11, 1e-13] {
        let b = a + e;
        // Flat, the outer cell stops at x=(a+b)/2.
        holds(0.0, a, b, 1.0 + a, (-a).mul_add(b, 1.0).sqrt());
    }
    for steps in [1, 3] {
        let a = f64::from_bits(1.0_f64.to_bits() - steps);
        for k in [-1.0_f64, 0.0, 1.0] {
            let rim = (1.0 - k / 4.0).sqrt();
            let mu = (1.0 - k * a * a / 4.0).sqrt();
            let inner = mu + a * rim;
            // At the rim crossing the dot at 1 and its neighbour at a
            // have equal squared chords. Eliminate the common cosine:
            // outer² = (mu−a rim)² / (1−a mu/rim). Rationalize both gaps.
            let outer = (((1.0 - a) * (1.0 + a)) * rim * (rim + a * mu)
                / (1.0 - k * (1.0 + a * a) / 4.0))
                .sqrt()
                / inner;
            holds(k, a, 1.0, inner, outer);
        }
    }
    assert_eq!(curved_radii(0.0, &[[a, 0.0]; 2]).unwrap(), [1.0 + a; 2]);
}

const NEAR: [[f64; 2]; 5] = [
    [0.3, 0.1],
    [0.3 + 1e-12, 0.1],
    [0.3, 0.1 + 1e-9],
    [-0.5, 0.2],
    [0.1, -0.7],
];

#[test]
fn close_neighbours_meet_the_spreading_rim_at_their_bisector() {
    // At 80 decimal digits site 1 reaches the rim on its bisector with
    // site 0. Check the converted chart and both public readers there.
    let want = chart_cells(-100., &NEAR)(1);
    assert!((want - 0.809_586_891_388_769_7).abs() <= f64::EPSILON);
    let readers = [
        ("hull", curved_radii(-100.0, &NEAR)),
        (
            "vectors",
            crate::experimental::fill::vector_radii(-100.0, &NEAR),
        ),
    ];
    for (name, radii) in readers {
        let found = radii.unwrap()[1];
        let miss = (found - want).abs() / want;
        std::println!("near site 1 at k=-100 by {name}: {found}, {miss:.2e} from {want}");
        assert!(miss <= 1e-9, "{name}: {found}");
    }
}

/// The share of a radius within which the chart-free reader is held to
/// the reading cut by every dot.
pub(super) const VECTORS_AGREE: f64 = 5e-10;

/// The referee checks ownership against all sites, independently of the
/// production fans. The two numerical budgets belong to the readers.
fn beside_referee(k: f64, name: &str, dots: &[[f64; 2]]) {
    let mut judge = chart_cells(k, dots);
    let bent = curved_radii(k, dots).unwrap();
    let vectors = vector_radii(k, dots).unwrap();
    assert_eq!(bent.len(), dots.len());
    assert_eq!(vectors.len(), dots.len());
    for at in 0..dots.len() {
        let want = judge(at);
        for (reader, got, relative) in [
            ("bent", bent[at], 1e-12 * (1.0 - 0.5 * k).max(1.0)),
            ("vectors", vectors[at], VECTORS_AGREE),
        ] {
            assert!(
                (got - want).abs() <= relative * want,
                "{name}, {reader} k={k} site {at}: {got} vs {want}"
            );
        }
    }
}

fn families_beside_referee(count: usize) {
    let mut sets = kinds(count, 7);
    let great = (0..count).map(|i| {
        let (s, c) = (TAU * i as f64 / count as f64).sin_cos();
        [0.5_f64.sqrt() * c, 0.5_f64.sqrt() * s]
    });
    sets.push(("equatorial ring", great.collect()));
    sets.push(("near", NEAR.into()));
    for k in [-100., -1., 0., 2., 3.] {
        for (name, dots) in &sets {
            if *name == "outside" {
                assert!(curved_radii(k, dots).is_none());
                assert!(vector_radii(k, dots).is_none());
            } else {
                beside_referee(k, name, dots);
            }
        }
    }
}

/// At 120 and 200 decimal digits lift the exact inputs to
/// (2p√g, 2g−1), g = 1−|p|². For every triple take both unit normals
/// to its plane; keep the side where the common dot product h is
/// maximal among the sites. The largest √((1−h)/2) gives each radius.
/// The second ring leaves just 3·2⁻¹⁰⁶ − 2⁻¹⁵⁸ of squared stretch.
#[test]
fn the_closed_pole_keeps_its_cell_one_step_from_the_ring() {
    let r = 1.0_f64.next_down();
    for (b, pole, other) in [
        (0., 1.053_671_212_772_350_7e-8, 0.707_106_777_461_257_2),
        (
            2.0_f64.powi(-26).next_down(),
            1.359_739_955_510_518_2e-16,
            0.707_106_781_186_547_5,
        ),
    ] {
        let sites = [
            [1., 0.],
            [r, b],
            [-b, r],
            [-r, -b],
            [b, -r],
            [0., 0.],
            [0., -1.],
        ];
        let want = [pole, other, other, other, other, other, pole];
        for (got, expected) in curved_radii(4., &sites).unwrap().into_iter().zip(want) {
            assert!((got - expected).abs() <= 4. * f64::EPSILON * expected);
        }
    }
}

/// At closure the finite-chart referee has no rim. Four exact equator
/// sites split the sphere into lunes. Each pole is a farthest corner,
/// one quarter turn (chord sqrt(1/2)) from each site, repeats included.
#[test]
fn equatorial_sites_reach_the_closed_poles() {
    let sites = [
        [0.5, 0.5],
        [-0.5, 0.5],
        [-0.5, -0.5],
        [0.5, -0.5],
        [0.5, 0.5],
    ];
    for radii in [curved_radii(4., &sites), vector_radii(4., &sites)] {
        for r in radii.unwrap() {
            assert!((r - core::f64::consts::FRAC_1_SQRT_2).abs() <= VECTORS_AGREE);
        }
    }
}

fn ring_with_interior_beside_referee(ring: usize, inside: u64) {
    let mut sites: Vec<_> = (0..ring)
        .map(|i| {
            let (s, c) = (TAU * i as f64 / ring as f64).sin_cos();
            [0.999 * c, 0.999 * s]
        })
        .collect();
    sites.extend(centers(inside));
    for k in [-100., -1., 0., 2., 3.] {
        beside_referee(k, "rim ring with interior sites", &sites);
    }
}

#[test]
fn bent_cell_families_beside_the_referee() {
    families_beside_referee(6);
    ring_with_interior_beside_referee(6, 3);
}

#[test]
#[ignore = "release replay: exact referee on the full ring and cloud layouts"]
fn full_bent_cell_families_beside_the_referee() {
    families_beside_referee(150);
    for (ring, inside) in [(12, 30), (200, 100)] {
        ring_with_interior_beside_referee(ring, inside);
    }
}

#[test]
fn lifted_bisectors_read_the_interior_of_an_edge_and_refuse_a_lost_sheet() {
    use crate::experimental::fill::vector_radii;

    // A tilted pair on the closed sphere. Its bisector is a whole great
    // circle with no corners. The rim point is not its far point.
    let (x, y) = (0.5_f64, 0.125_f64);
    let mu = (1. - x * x - y * y).sqrt();
    let cosine = (1. - (2. * mu * y).powi(2)).sqrt();
    let want = ((1. + cosine) / 2.).sqrt();
    for r in vector_radii(4., &[[x, y], [x, -y]]).unwrap() {
        assert!((r - want).abs() < 1e-14, "{r} vs {want}");
    }
    let pair = [[0., 0.], [0.25, 0.]];
    // Both cells reach the rim on their common bisector, one pole-chord away.
    let miss = |radii: Option<std::vec::Vec<f64>>| {
        let radii = radii.unwrap();
        radii.iter().map(|r| (r - 1.).abs()).fold(0.0_f64, f64::max)
    };
    let (planes, vectors) = (
        miss(curved_radii(-1e5, &pair)),
        miss(vector_radii(-1e5, &pair)),
    );
    std::println!("pole pair k=-100000: planes {planes:.2e}, vectors {vectors:.2e}");
    assert!(vectors < 1e-10, "{vectors}");
    for k in [-1e200, -f64::MAX] {
        let planes = curved_radii(k, &pair).is_some();
        std::println!("pole pair k={k:e}: planes read {planes}, vectors decline");
        assert!(vector_radii(k, &pair).is_none());
    }
}

#[test]
fn distinct_sites_keep_a_cell_smaller_than_a_squared_chord() {
    // At one and three least steps the half-spacing cannot be represented,
    // but the rounded corner reach can. Conversely, moving only the centre
    // one step off-axis cannot measurably shrink an ordinary square.
    let s = f64::from_bits(1);
    for (p, e) in [
        ([0.0; 2], 1e-200),
        ([0.0; 2], 3.0 * s),
        ([0.0; 2], s),
        ([s; 2], 0.25),
    ] {
        let sites = [p, [e, 0.0], [0.0, -e], [-e, 0.0], [0.0, e], p];
        let reaches = curved_radii(0.0, &sites).unwrap();
        assert_eq!(reaches.len(), sites.len());
        let want = e * core::f64::consts::FRAC_1_SQRT_2;
        assert!((reaches[0] - want).abs() <= 1e-14 * want);
        assert_eq!(reaches[5], reaches[0]);
    }
}

#[test]
fn curvatures_and_dots_off_the_disk_are_refused() {
    let dot = [[0.5, 0.0]];
    for k in [4.0 + 1e-12, f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        assert_eq!(curved_radii(k, &dot), None);
        assert_eq!(curved_radii(k, &[]), None);
    }
    for bad in [[1.0, 1e-5], [f64::NAN, 0.0], [0.0, f64::INFINITY]] {
        assert_eq!(curved_radii(1.0, &[dot[0], bad]), None);
    }
    assert_eq!(curved_radii(1.0, &[]), Some(Vec::new()));
}

/// Far below zero the reaches of symmetric sets are still known in closed
/// form. With `rim = sqrt(1 - k / 4)` and `mu(r) = sqrt(1 - k r² / 4)`, the
/// squared chord from a dot at radius `r` to the rim's point at the angle
/// `t` from it is `r² rim² + mu² - 2 r rim mu cos t`.
#[test]
fn bisectors_and_rim_keep_their_known_reaches_far_below_zero() {
    for k in [-1e5, -1e200, -f64::MAX] {
        let rim = (1.0 - 0.25 * k).sqrt();
        let mu = |r: f64| (1.0 - 0.25 * k * r * r).sqrt();
        let to_rim = |r: f64, cosine: f64| {
            let (a, b) = (r * rim, mu(r));
            // (a - b)² + 2 a b (1 - cosine), with no square that overflows.
            ((a - b).powi(2) + 2.0 * a * (b * (1.0 - cosine))).sqrt()
        };
        let holds = |dots: &[[f64; 2]], reaches: &[f64]| {
            let found = curved_radii(k, dots).unwrap_or_else(|| panic!("{k:e} {dots:?} refused"));
            assert_eq!(found.len(), reaches.len());
            for (a, b) in found.iter().zip(reaches) {
                assert!(
                    (a - b).abs() <= 1e-9 * b,
                    "{k:e} {dots:?}: {found:?} is not {reaches:?}"
                );
            }
        };
        assert_eq!(curved_radii(k, &[]), Some(Vec::new()));
        // Alone, a dot reaches the rim's point opposite it; from the pole
        // every rim point is at chord one.
        holds(&[[0.0, 0.0]], &[1.0]);
        for r in [0.25, 1.0] {
            holds(&[[r, 0.0]], &[to_rim(r, -1.0)]);
            holds(&[[0.0, -r]], &[to_rim(r, -1.0)]);
            // Beside the pole, both cells end where the line midway
            // crosses the rim, at chord one from each.
            holds(&[[0.0, 0.0], [r, 0.0]], &[1.0, 1.0]);
        }
        // At the intersection of the rim and the bisector of two sites
        // on a meridian, their squared chords agree. As a function of
        // 1 - cos(turn) their slopes are in the ratio r mu(r) / rim.
        // This outer cell shrinks while its neighbour's reach grows.
        let r = 0.5;
        let gap = (1.0 - r * r) / (mu(r) + r * rim);
        let narrow = gap / (1.0 - r * mu(r) / rim).sqrt();
        holds(&[[r, 0.0], [1.0, 0.0]], &[to_rim(r, -1.0), narrow]);
        // Three neighbours one curvature-length out enclose the pole.
        // At a vertex the turn to either neighbour is pi/3, giving
        // tanh(distance) = tanh(neighbour_distance/2) / cos(pi/3)
        // = 2/sqrt(5) in curvature units, hence cosh(distance) = sqrt(5).
        let unit = (-k).sqrt().recip();
        let side = 0.5 * 3.0_f64.sqrt() * unit;
        let triangle = [
            [0.0; 2],
            [unit, 0.0],
            [-0.5 * unit, side],
            [-0.5 * unit, -side],
        ];
        let reaches = curved_radii(k, &triangle).unwrap();
        let centre = (2.0 * (5.0_f64.sqrt() - 1.0)).sqrt() * unit;
        assert!(
            (reaches[0] - centre).abs() < 1e-9 * centre,
            "{k:e}: {reaches:?}"
        );
        // Dots evenly round a circle own equal wedges, each ending at the
        // rim half a wedge to either side.
        for (count, r) in [(2, 1.0), (3, 0.5), (5, 0.9), (6, 1.0)] {
            let turn = core::f64::consts::TAU / count as f64;
            let ring: Vec<_> = (0..count)
                .map(|n| {
                    let (sine, cosine) = (turn * n as f64).sin_cos();
                    [r * cosine, r * sine]
                })
                .collect();
            let reach = to_rim(r, (0.5 * turn).cos()).max(r);
            holds(&ring, &std::vec![reach; count]);
        }
    }
}

/// Gives `see` each of `count` layouts of one to nine dots that crowd
/// rounding, with a curvature from flat to closed, from a fixed xorshift
/// stream. A dot stands at a marked radius or a random one, a float step
/// from an earlier dot, or a tiny offset from one. The marked radii and
/// curvatures are the centre, the rim, the hemisphere and closure, and
/// values a float step or less from them.
pub(super) fn crowded(count: usize, mut see: impl FnMut(f64, &[[f64; 2]])) {
    let mut state = 0x9E37_79B9_7F4A_7C15_u64;
    let mut word = move || {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        state
    };
    let share = |word: u64| (word >> 11) as f64 / (1_u64 << 53) as f64;
    let least = f64::from_bits(1);
    let radii = [
        0.0,
        least,
        1e-300,
        1e-160,
        1e-8,
        0.5,
        1.0 - 1e-9,
        1.0 - f64::EPSILON / 2.0,
        1.0,
    ];
    let turns = [0.0, 0.25, 0.5, 0.75, 1e-17, 1e-9, 0.125];
    let steps = [1e-300, 1e-200, 1e-100, 1e-30, 1e-15, 1e-12, 1e-6];
    let bends = [
        0.0,
        least,
        1e-300,
        1e-16,
        0.5,
        1.0,
        2.0_f64.next_down(),
        2.0,
        2.0_f64.next_up(),
        3.0,
        4.0 - 1e-9,
        4.0_f64.next_down(),
        4.0,
    ];
    let mut dots: Vec<[f64; 2]> = Vec::new();
    for _ in 0..count {
        dots.clear();
        for _ in 0..1 + word() % 9 {
            let pick = word();
            let earlier = (!dots.is_empty()).then(|| dots[(pick >> 8) as usize % dots.len()]);
            let dot: [f64; 2] = match (pick % 4, earlier) {
                (0, Some(mut p)) => {
                    let at = ((pick >> 4) & 1) as usize;
                    p[at] = if (pick >> 5) & 1 == 0 {
                        f64::next_up(p[at])
                    } else {
                        f64::next_down(p[at])
                    };
                    p
                }
                (1, Some(p)) => {
                    let step = steps[(pick >> 4) as usize % steps.len()];
                    [
                        p[0] + step * (share(word()) - 0.5),
                        p[1] + step * (share(word()) - 0.5),
                    ]
                }
                _ => {
                    let radius = if (pick >> 4) & 1 == 0 {
                        radii[(pick >> 16) as usize % radii.len()]
                    } else {
                        share(word()).sqrt()
                    };
                    let turn = if (pick >> 5) & 1 == 0 {
                        turns[(pick >> 24) as usize % turns.len()]
                    } else {
                        share(word())
                    };
                    let (sine, cosine) = (TAU * turn).sin_cos();
                    [radius * cosine, radius * sine]
                }
            };
            dots.push(dot);
        }
        let pick = word();
        let k = if pick % 3 == 0 {
            4.0 * share(word())
        } else {
            bends[(pick >> 8) as usize % bends.len()]
        };
        see(k, &dots);
    }
}

/// The outer of two sites separated by a float step has a nonempty
/// sliver. Its bisector crosses the rim one chord of 2^-26.5 away.
#[test]
fn the_outer_rim_sliver_reaches_its_bisector() {
    let sites = [[1., 0.], [1.0_f64.next_down(), 0.]];
    let want = chart_cells(0., &sites)(0);
    assert_eq!(want, 0.5_f64.sqrt() * 2.0_f64.powi(-26));
    let got = curved_radii(0., &sites).unwrap()[0];
    assert!((got - want).abs() <= 1e-9 * want, "{got} vs {want}");
}

/// Whether a second reading moved any radius of `read` by more than one
/// part in 1e9, or `None` when there is no second reading.
fn moved(read: &[f64], again: Option<Vec<f64>>) -> Option<bool> {
    let again = again?;
    Some(
        read.len() != again.len()
            || read
                .iter()
                .zip(again)
                .any(|(a, b)| (a - b).abs() > 1e-9 * a),
    )
}

/// `dots` a quarter turn about the centre, which is exact in floats.
fn quarter_turned(dots: &[[f64; 2]]) -> Vec<[f64; 2]> {
    dots.iter().map(|&[x, y]| [-y, x]).collect()
}

/// An exact quarter turn of each of the three deals preserves its cells.
#[test]
fn dealt_dots_read_alike_after_a_quarter_turn() {
    use crate::cover;
    let place = |[turn, area]: [f64; 2]| {
        let (s, c) = (TAU * turn).sin_cos();
        [area.sqrt() * c, area.sqrt() * s]
    };
    let count = 233;
    let dealt = [
        ("golden", centers(count)),
        (
            "plastic",
            (0..count)
                .map(|i| cover::plastic(i, count))
                .map(|[a, h, _]| place([a, h]))
                .collect(),
        ),
        (
            "crystal",
            cover::crystal(count)
                .map(|[a, h, _]| place([a, h]))
                .collect(),
        ),
    ];
    for k in [-100.0, -1.0, 1.0, 3.0, 4.0] {
        for (name, dots) in &dealt {
            let read = curved_radii(k, dots).unwrap();
            let turned = curved_radii(k, &quarter_turned(dots));
            assert_eq!(
                moved(&read, turned),
                Some(false),
                "{name} turned at k = {k}"
            );
        }
    }
}

/// Count the seeded layouts that move or are refused after a quarter turn.
#[test]
#[ignore = "replay: cargo test --release --features experimental --lib crowded_layouts_read_again -- --ignored --nocapture"]
fn crowded_layouts_read_again_after_a_quarter_turn() {
    let mut seen = [[0_u64; 3]; 2];
    crowded(600_000, |k, dots| {
        let Some(read) = curved_radii(k, dots) else {
            return;
        };
        let side = &mut seen[usize::from(k > 2.0)];
        side[0] += 1;
        match moved(&read, curved_radii(k, &quarter_turned(dots))) {
            Some(false) => {}
            Some(true) => side[1] += 1,
            None => side[2] += 1,
        }
    });
    for (side, [read, turned, refused]) in ["up to", "past"].into_iter().zip(seen) {
        std::println!(
            "{side} the hemisphere: {read} layouts read; after a quarter turn {turned} differ \
             and {refused} are refused"
        );
    }
}

pub(super) fn quarter_turned_strips() -> impl Iterator<Item = [[f64; 2]; 4]> {
    super::four_site_strips()
        .into_iter()
        .flat_map(|dots| [dots, dots.map(|[x, y]| [-y, x])])
}

#[test]
fn four_site_strips_at_zero_are_flat() {
    for sites in quarter_turned_strips() {
        assert_eq!(
            curved_radii(0., &sites),
            Some(radii(&sites).unwrap()),
            "{sites:?}"
        );
    }
}

fn check_strip_cells_at(k: f64) {
    for sites in quarter_turned_strips() {
        let mut judge = chart_cells(k, &sites);
        let got = curved_radii(k, &sites).unwrap();
        assert_eq!(got.len(), sites.len());
        for (at, radius) in got.into_iter().enumerate() {
            let want = judge(at);
            assert!(
                (radius - want).abs() <= 1e-12 * want,
                "k={k} site {at} of {sites:?}: {radius} vs {want}"
            );
        }
    }
}

#[test]
fn four_site_strips_below_flat() {
    check_strip_cells_at(-1.);
}

#[test]
fn four_site_strips_above_flat() {
    check_strip_cells_at(1.);
}

/// Dots evenly round one circle about the centre own wedges that all run
/// out to the rim. Prints how long the reading takes at curvature minus
/// one and how much of that is the neighbour search; each reach is the
/// chord to the rim half a wedge to the side.
#[test]
#[ignore = "timing: cargo test --release --features experimental --lib a_ring_of_thin_wedges_is_read -- --ignored --nocapture"]
fn a_ring_of_thin_wedges_is_read() {
    let (k, r, count) = (-1.0_f64, 0.4_f64, 131_072);
    let turn = core::f64::consts::TAU / count as f64;
    let ring: Vec<_> = (0..count)
        .map(|n| {
            let (sine, cosine) = (turn * n as f64).sin_cos();
            [r * cosine, r * sine]
        })
        .collect();
    let start = std::time::Instant::now();
    let mut cells = CurvedRadii::new(k, &ring).unwrap();
    let search = start.elapsed();
    let found: Vec<_> = cells.by_ref().map(|(_, reach)| reach).collect();
    let took = start.elapsed();
    std::println!("{count} dots at k = {k}: {took:?}, the neighbour search {search:?} of it");
    let (a, b) = (r * (1.0 - 0.25 * k).sqrt(), (1.0 - 0.25 * k * r * r).sqrt());
    let reach = ((a - b).powi(2) + 2.0 * a * (b * (1.0 - (0.5 * turn).cos()))).sqrt();
    assert_eq!(found.len(), count);
    for (at, found) in found.into_iter().enumerate() {
        assert!(
            (found - reach).abs() <= 1e-9 * reach,
            "dot {at}: {found} is not {reach}"
        );
    }
}

/// Dots evenly round one circle about the centre, at curvatures where the
/// edge of a dot's flat picture, the circle of radius `1 / sqrt(-k)` about
/// it on its cube face, touches the face's sides (-1), crosses its corners
/// (-3/4), passes through them (-1/2) and misses the face (-1/4), and on
/// the flat disk. Each reach is the chord to the rim half a wedge to the
/// side, as in [`a_ring_of_thin_wedges_is_read`].
#[test]
fn a_ring_of_dots_reads_its_closed_form_wherever_the_picture_ends() {
    let (r, count) = (0.4_f64, 360);
    let turn = core::f64::consts::TAU / f64::from(count);
    let ring: Vec<_> = (0..count)
        .map(|n| {
            let (sine, cosine) = (turn * f64::from(n)).sin_cos();
            [r * cosine, r * sine]
        })
        .collect();
    for k in [-1.0_f64, -0.75, -0.5, -0.25, 0.0] {
        let (a, b) = (r * (1.0 - 0.25 * k).sqrt(), (1.0 - 0.25 * k * r * r).sqrt());
        let reach = ((a - b).powi(2) + 2.0 * a * (b * (1.0 - (0.5 * turn).cos()))).sqrt();
        for (at, found) in curved_radii(k, &ring).unwrap().into_iter().enumerate() {
            assert!(
                (found - reach).abs() <= 1e-12 * reach,
                "k = {k}, dot {at}: {found} is not {reach}"
            );
        }
    }
}

/// One dot ringed by all the others, at k = -1: an even ring on the circle
/// of radius 0.4 with a dot at its centre, and a ring of the same count at
/// random turns, where a ring dot's cuts pass through the centre.
#[test]
#[ignore = "measured times: cargo test --release --features experimental --lib a_ringed_dot_reads -- --ignored --nocapture"]
fn a_ringed_dot_reads_in_time_that_grows_with_its_ring() {
    for count in [16_384, 65_536] {
        let mut dots = (0..count)
            .map(|i| {
                let (s, c) = (TAU * i as f64 / count as f64).sin_cos();
                [0.4 * c, 0.4 * s]
            })
            .collect::<Vec<_>>();
        dots.push([0.0, 0.0]);
        let start = std::time::Instant::now();
        let found = curved_radii(-1.0, &dots).unwrap();
        let took = start.elapsed().as_secs_f64();
        std::println!(
            "{count} even ring dots and the centre: {took:.3} s, centre reach {:.6}",
            found[count]
        );
        let (_, dots) = (kinds(count, 7).into_iter())
            .find(|(name, _)| *name == "circle")
            .unwrap();
        let start = std::time::Instant::now();
        let cells = CurvedRadii::new(-1.0, &dots).unwrap();
        let found = start.elapsed().as_secs_f64();
        assert_eq!(cells.count(), count);
        let all = start.elapsed().as_secs_f64();
        std::println!(
            "{count} ring dots at random turns: {all:.3} s, neighbours found in {found:.3} s"
        );
    }
}

/// The same golden dots read at each curvature from minus one down to
/// minus a hundred thousand. Prints the total and neighbour-search times.
#[test]
#[ignore = "measured times: cargo test --release --features experimental --lib a_spreading_disk_reads -- --ignored --nocapture"]
fn a_spreading_disk_reads_in_this_time_at_each_curvature() {
    for count in [1_000, 4_000] {
        let dots = centers(count);
        for k in [-1.0, -10.0, -1e2, -1e3, -1e4, -1e5] {
            let start = std::time::Instant::now();
            let mut cells = CurvedRadii::new(k, &dots).unwrap();
            let found = start.elapsed().as_secs_f64();
            assert_eq!(cells.by_ref().count(), dots.len());
            let all = start.elapsed().as_secs_f64();
            std::println!(
                "{count} dots at k = {k:e}: {all:.4} s, neighbours found in {found:.4} s"
            );
        }
    }
}

/// Every reach read for `dots` at curvature `k` is within one part in
/// 1e12 of the one wanted; `wanted` may stop short of the dots.
fn reads(k: f64, dots: &[[f64; 2]], wanted: &[f64]) {
    let found = curved_radii(k, dots).unwrap_or_else(|| panic!("refused at {k}: {dots:?}"));
    for (at, (got, want)) in found.iter().zip(wanted).enumerate() {
        assert!(
            (got / want - 1.0).abs() <= 1e-12,
            "{k}, dot {at}: {got} for {want}"
        );
    }
}

/// Four layouts of five dots. In each, one dot has a neighbour a float
/// step or a subnormal away on either side, the three on one line, and a
/// further dot whose bisector crosses the strip between them: a cell
/// thinner than its bisectors' numbers round. Each is read at its
/// curvature.
///
/// The fixed regression values use the admitted sites, after projecting
/// exterior dots to the rim, not a second rounding of their lifted positions.
pub(super) fn squeezed() -> [(f64, [[f64; 2]; 5], [f64; 5]); 4] {
    let tiny = f64::from_bits(1);
    [
        (
            0.5,
            [
                [-2.751_981_201_567_768e-7, 4.809_129_693_794_076e-7],
                [6.056_840_843_136_808e-17, 0.989_157_175_334_768_7],
                [-1.836_970_198_721_213_3e-16, -1.000_000_000_000_1],
                [-2.751_981_201_567_768_4e-7, 4.809_129_693_794_076e-7],
                [-2.751_981_201_567_767_3e-7, 4.809_129_693_794_076e-7],
            ],
            [
                0.508_274_388_182_823_9,
                1.000_000_042_816_557,
                1.000_000_425_378_823_7,
                0.999_999_960_209_374_4,
                1.000_000_425_378_823_7,
            ],
        ),
        (
            4.0,
            [
                [1.0e-160, 0.0],
                [1.0e-160, 1.0e-300],
                [1.0e-160, 9.999_999_999_999_999e-301],
                [0.195_327_585_726_566_75, 0.460_268_545_801_503_5],
                [tiny, -tiny],
            ],
            [
                0.961_031_735_369_703_8,
                0.468_826_962_133_360_2,
                0.468_826_962_133_360_2,
                0.965_925_826_289_068_3,
                0.965_925_826_289_068_3,
            ],
        ),
        (
            2.000_000_000_000_000_4,
            [
                [0.161_788_706_377_179_99, -0.164_346_203_408_564_3],
                [1.0e-160, -tiny],
                [1.0e-300, -tiny],
                [9.999_999_999_999_999e-301, -tiny],
                [-3.061_109_655_546_354_6e-16, 1.000_000_000_000_000_2],
            ],
            [
                1.0,
                0.685_893_025_339_542_2,
                0.541_196_100_146_197,
                1.0,
                1.0,
            ],
        ),
        (
            2.000_000_000_000_000_4,
            [
                [1.0e-300, -tiny],
                [9.999_999_999_999_999e-301, -tiny],
                [-9.001_082_904_549_524e-155, -4.356_662_317_121_479e-155],
                [0.0, 0.0],
                [0.0, -tiny],
            ],
            [
                1.0,
                1.147_667_557_421_247_4e-154,
                1.0,
                1.0,
                1.147_667_557_421_247_4e-154,
            ],
        ),
    ]
}

#[test]
fn a_cell_squeezed_between_neighbours_a_float_step_away_is_read() {
    for (k, dots, wanted) in squeezed() {
        reads(k, &dots, &wanted);
    }
}

pub(super) const SQUEEZED_ROW: [[f64; 2]; 6] = [
    [0.3, 0.4],
    [0.299_999_999_999_999_93, 0.4],
    [0.300_000_000_000_000_04, 0.4],
    [-0.5, -0.5],
    [0.1, -0.7],
    [-0.6, 0.5],
];

/// A dot a third of the way out with a neighbour one float step off on
/// either side, alone and then with three dots about them. Its cell lies
/// between two bisectors that part by less than their numbers round, and
/// ends where they meet again, at the rim, or at another dot's bisector.
/// Among the three, the dot whose bisector ends it at curvature -1 is one
/// the rounded addresses leave out of its hull neighbours, and at
/// curvature 3 so is the dot that ends the first of the four layouts'
/// squeezed cell.
#[test]
fn a_squeezed_cell_is_read_to_its_ends() {
    for (k, alone, ended) in [
        (0.5, 1.332_583_413_859_338_4, 0.576_038_796_788_174_6),
        (1.0, 1.308_524_090_423_274_2, 0.601_323_713_267_361),
        (2.0, 1.185_107_862_877_814_2, 0.666_042_593_595_404),
        (3.0, 0.994_286_706_658_246_1, 0.543_983_019_160_301_9),
        (4.0, 0.878_310_065_653_679_9, 0.537_699_646_436_086_6),
        (-1.0, 1.391_050_877_212_172_4, 0.577_234_494_658_403_2),
    ] {
        reads(k, &SQUEEZED_ROW[..3], &[alone]);
        reads(k, &SQUEEZED_ROW, &[ended]);
    }
    let first = squeezed()[0].1;
    reads(3.0, &first, &[0.577_350_477_431_029_3]);
}

/// Two layouts at curvature 0 where a dot lies between two neighbours a
/// subnormal or a float step away on one line, so its cell is a strip,
/// and a further dot's bisector meets the strip's sides at a tilt their
/// numbers round away: in the first a dot 1e-300 off, whose way differs
/// from the line's by 5e-24, crosses the strip by the dot, and the
/// strip's other end runs to the rim; in the second a dot 1e-8 off,
/// tilted by 1e-8, ends it at 0.52. A working of every bisector and the
/// rim in 1,100 digits gives the second dot of the first 1 and the fourth of the
/// second 0.5200693894612165.
pub(super) fn strips() -> [[[f64; 2]; 9]; 2] {
    let tiny = f64::from_bits(1);
    [
        [
            [-tiny, -tiny],
            [-2.0 * tiny, -tiny],
            [0.602_184_620_375_515_6, 0.798_356_864_430_435],
            [-3.0 * tiny, -tiny],
            [3.723_676_115_662_215e-201, 8.974_942_163_252_974e-202],
            [-0.943_414_821_613_127_7, -0.331_614_945_943_243_4],
            [1e-300, 0.0],
            [0.522_071_924_157_146_6, 0.0],
            [0.404_432_970_715_204, 2.541_127_299_336_762e-17],
        ],
        [
            [1e-8, 6.283_185_307_179_587e-25],
            [1e-8, 6.283_185_307_179_588e-25],
            [-tiny, tiny],
            [-2.280_774_462_173_912_7e-16, 1.004_891_324_074_215_3e-16],
            [9.999_999_614_059_192e-9, 1.966_301_463_462_837_8e-16],
            [-2.280_774_462_173_912e-16, 1.004_891_324_074_215_3e-16],
            [1e-8, 6.283_185_307_179_587e-25],
            [-2.280_774_462_173_913e-16, 1.004_891_324_074_215_3e-16],
            [1e-8, 6.283_185_307_179_587e-25],
        ],
    ]
}

#[test]
fn a_strip_ended_by_a_bisector_its_sides_nearly_share_is_read() {
    for (dots, (at, wanted)) in strips()
        .into_iter()
        .zip([(1, 1.0), (3, 0.520_069_389_461_216_5)])
    {
        let dots = &dots;
        let flat = radii(dots).unwrap();
        assert!(
            (flat[at] / wanted - 1.0).abs() <= 1e-15,
            "flat {}",
            flat[at]
        );
        // Compare every cell, including those ending on the rim. The
        // ownership tests differ, but the chord of a held crossing is one
        // function of the same two dots.
        let bent = curved_radii(0.0, dots).unwrap();
        assert_eq!(bent, flat, "strip layout {dots:?}");
        let mut judged = chart_cells(0.0, dots);
        for (i, read) in bent.iter().enumerate() {
            let exact = judged(i);
            assert!(
                read.to_bits().abs_diff(exact.to_bits()) <= 1,
                "cell {i} of {dots:?}: {read} for {exact}"
            );
        }
    }
}

/// Prints the time to read 100,000 golden dots flat, bent at curvatures
/// either side of flat and up to closure, and on the sphere: the least of
/// nine readings each, in one sitting, the bent ones also as a share of
/// the flat. Beside each stands a mark of every radius read, their bits
/// folded together, which stays as it was while no radius changes.
#[test]
#[ignore = "replay: cargo test --release --features experimental --lib bent_reading_times -- --ignored --nocapture"]
fn bent_reading_times_beside_the_flat_and_the_sphere() {
    let dots = centers(100_000);
    let lifted: Vec<_> = (dots.iter())
        .map(|&[x, y]| {
            let square = x * x + y * y;
            let mu = (1.0 - square).sqrt();
            [x * mu, y * mu, square - 0.5]
        })
        .collect();
    let least = |read: &dyn Fn() -> Vec<f64>| {
        let (mut best, mut mark) = (f64::INFINITY, 0);
        for _ in 0..9 {
            let start = std::time::Instant::now();
            let found = read();
            best = best.min(start.elapsed().as_secs_f64());
            mark = found.iter().fold(0xcbf2_9ce4_8422_2325_u64, |mark, r| {
                (mark ^ r.to_bits()).wrapping_mul(0x0100_0000_01b3)
            });
        }
        (1e3 * best, mark)
    };
    let (flat, mark) = least(&|| radii(&dots).unwrap());
    std::println!("flat: {flat:.1} ms, mark {mark:016x}");
    for k in [0.0, 1.0, 2.0, 4.0, -1.0] {
        let (bent, mark) = least(&|| curved_radii(k, &dots).unwrap());
        std::println!(
            "bent at k = {k}: {bent:.1} ms, {:.2} of flat, mark {mark:016x}",
            bent / flat
        );
    }
    let (sphere, mark) = least(&|| sphere_radii(&lifted).unwrap());
    std::println!("sphere: {sphere:.1} ms, mark {mark:016x}");
}
