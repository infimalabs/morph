use super::{
    Exact, FIRST, Hull, Neighbours, Number, Slab, Spot, Whole, Wide, asked, circle, held,
    keeps_opposite,
};
use core::f64::consts::TAU;
use std::vec::Vec;

fn addresses(points: &[[f64; 2]]) -> Vec<Spot> {
    (points.iter())
        .map(|p| Spot::new([p[0], 0.0], [p[1], 0.0]))
        .collect()
}

#[test]
fn oriented_faces_survive_a_closed_pole_and_coplanar_ties() {
    // Inputs in half units. Scale their finite addresses by √3, so
    // that each lies at zero or a signed unit axis. The projective
    // map (x,y,z,w) -> 2(x,y,z)/(w+z) then makes all the lifted
    // controls integral, including the true pole (0,0,1,0).
    let tetra = [[0, 0], [2, 0], [1, 0], [0, 1], [0, -2]];
    let circle = [[1, 0], [0, 1], [-1, 0], [0, -1]];
    let line = [[-1, 0], [0, 0], [1, 0], [0, 2]];
    for (layout, degree) in [
        (tetra.as_slice(), 3),
        (&tetra[..3], 2),
        (&tetra[..2], 1),
        (&tetra[..1], 0),
        (circle.as_slice(), 2),
        (line.as_slice(), 2),
    ] {
        for (sx, sy) in [(1, 1), (-1, 1), (1, -1), (-1, -1)] {
            for swap in [false, true] {
                let mut frame: Vec<_> = layout
                    .iter()
                    .map(|&[a, b]| {
                        if swap {
                            [b * sy, a * sx]
                        } else {
                            [a * sx, b * sy]
                        }
                    })
                    .collect();
                for _ in 0..frame.len() {
                    frame.rotate_left(1);
                    let dots: Vec<_> = frame.iter().map(|p| p.map(|v| f64::from(v) / 2.)).collect();
                    let lifts: Vec<_> = frame
                        .iter()
                        .map(|&[x, y]| match x * x + y * y {
                            0 => [0, 0, 0],
                            1 => [x, y, 1],
                            _ => [0, 0, 2],
                        })
                        .collect();
                    let near =
                        Neighbours::bent(4., &dots, |i| if lifts[i][2] == 2 { 0. } else { 1. });
                    for (i, &a) in lifts.iter().enumerate() {
                        let (ring, _) = near.fan(i);
                        assert_eq!(ring.len(), degree);
                        if degree < 2 {
                            continue;
                        }
                        for j in 0..degree {
                            let [b, c] = [ring[j], ring[(j + 1) % degree]].map(|v| lifts[v]);
                            let u = [0, 1, 2].map(|d| b[d] - a[d]);
                            let v = [0, 1, 2].map(|d| c[d] - a[d]);
                            let n = [0, 1, 2].map(|d| {
                                u[(d + 1) % 3] * v[(d + 2) % 3] - u[(d + 2) % 3] * v[(d + 1) % 3]
                            });
                            assert_ne!(n, [0; 3]);
                            for p in &lifts {
                                let side: i32 = (0..3).map(|d| n[d] * (p[d] - a[d])).sum();
                                if degree == 3 && ![a, b, c].contains(p) {
                                    assert!(side < 0);
                                } else {
                                    assert_eq!(side, 0);
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

#[test]
fn a_flat_shear_can_hide_one_edge_loss_per_extra_site() {
    // Sweep t = tick/d. Each upper site cuts the shared bisector of
    // 0 and 1 at a different time k/d. Scale by d*q so that even the
    // event slices go into the hull as exact integers.
    for m in 1..=8_i32 {
        let d = 2 * m;
        for loss in [-1, 0, 1] {
            let q = d * d + loss;
            let a = d * q;
            for tick in -d..=d {
                let sites = [[a, 0], [-a, 0], [-tick * q, -a]];
                let centers = (0..m).map(|i| 4 * i + 2 - d);
                let upper = centers.clone().map(|k| {
                    let h = d * d - k * k;
                    [tick * h - k * (q + h), d * h]
                });
                let points: Vec<_> = sites
                    .into_iter()
                    .chain(upper)
                    .map(|p| p.map(f64::from))
                    .collect();
                // The circle through 0,1,2 is centred at the lowest
                // allowed point. A rival inside it excludes every
                // higher point too. Zero leaves just that one corner.
                let spots = addresses(&points);
                let hull = Hull::new(&spots, false);
                let mut gap = 1;
                for (i, k) in centers.enumerate() {
                    let sign = ((tick - k).pow(2) - loss).signum();
                    assert_eq!(hull.side([0, 1, 2], i + 3), f64::from(sign));
                    gap = gap.min(sign);
                }
                // A triangulated tie need not represent a real edge.
                if gap != 0 {
                    let near = Neighbours::flat(&points);
                    let (ring, lower) = near.fan(0);
                    let edge = ring
                        .iter()
                        .position(|&j| j == 1)
                        .is_some_and(|i| lower[i] && lower[(i + ring.len() - 1) % ring.len()]);
                    assert_eq!(edge, gap > 0, "{m} {loss} {tick}");
                }
            }
        }
    }
}

#[test]
fn the_least_bend_picks_the_diagonal_of_a_flat_square() {
    // In the address plane the opposite corner moves farther out
    // than the two axial ones for k > 0, and less far for k < 0.
    let dots = [[0., 0.], [0.5, 0.], [0., 0.5], [0.5, 0.5]];
    let step = f64::from_bits(1);
    for k in [-step, step] {
        let near = Neighbours::bent(k, &dots, |_| 1.);
        let (ring, lower) = near.fan(0);
        let triangles = lower.iter().filter(|&&below| below).count();
        assert_eq!(triangles, if k < 0. { 2 } else { 1 }, "{k} {ring:?}");
    }
}

#[test]
fn finite_depths_at_one_rounded_address_keep_their_faces() {
    let k = -2.0_f64.powi(1000);
    for (x, y) in [(1., 1.), (-1., 1.), (1., -1.), (-1., -1.)] {
        for swap in [false, true] {
            let points = [[1., 0.], [0.5, 0.], [0., 0.75], [-0.5, 0.], [0.5, 0.]]
                .map(|[a, b]| if swap { [b * y, a * x] } else { [a * x, b * y] });
            let near = Neighbours::bent(k, &points, |_| 1.);
            // The inner of the two sites on one ray is a hull corner
            // in its own right, not a site joined after triangulation.
            // In the plane it is between sites 0 and 3. Its two lower
            // triangles meet both of those sites and the off-axis site.
            let (ring, lower) = near.fan(1);
            let mut faces = (0..ring.len())
                .filter(|&i| lower[i])
                .map(|i| {
                    let mut edge = [ring[i], ring[(i + 1) % ring.len()]];
                    edge.sort_unstable();
                    edge
                })
                .collect::<Vec<_>>();
            faces.sort_unstable();
            assert_eq!(faces, [[0, 2], [2, 3]]);
            assert_eq!(near.fan(4), near.fan(1));
        }
    }
}

/// A neighbour exactly as far as its site from the rim point opposite
/// the site leaves that point the site's, as does one a float's step
/// farther; a step nearer takes it.
#[test]
fn the_opposite_rim_point_is_kept_up_to_an_exact_tie() {
    // Both are 1.625 from (−0.6, −0.8).
    let step = 2.0 * f64::EPSILON;
    for (lower, kept) in [
        (-2.375, true),
        (-2.375 - step, true),
        (-2.375 + step, false),
    ] {
        assert_eq!(keeps_opposite([0.375, 0.5], [-1.0, lower]), kept);
    }
    // About the centre, the bisector with (2, 0) passes through (1, 0).
    for (out, kept) in [(2.0, true), (2.0 + step, true), (2.0 - f64::EPSILON, false)] {
        assert_eq!(keeps_opposite([0.0; 2], [out, 0.0]), kept);
    }
}

/// Four addresses on one circle tie exactly, and a fifth a float's
/// step inside or outside it lies on its own side, where the rounded
/// sum cannot tell; so do all the sums that can.
#[test]
fn the_side_test_is_exact_where_rounding_loses_the_sign() {
    let step = f64::EPSILON;
    let points = [
        [0.6, 0.8],
        [-0.8, 0.6],
        [-0.6, -0.8],
        [0.8, -0.6],
        [1.0 - step, 0.0],
        [1.0 + step, 0.0],
        [0.0, 0.0],
    ];
    let spots = addresses(&points);
    let hull = Hull::new(&spots, false);
    // 0.6 and 0.8 round, but their squares' sum is the same on all four.
    assert_eq!(hull.side([0, 1, 2], 3), 0.0);
    let turn = hull.side([0, 1, 2], spots.len());
    assert_eq!(turn, 1.0);
    let inside = hull.side([0, 1, 2], 6);
    assert_ne!(inside, 0.0);
    assert_eq!(hull.side([0, 2, 1], 6), -inside);
    let corners = hull.turned([0, 1, 2]);
    for (p, side) in [(4, inside), (5, -inside), (6, inside), (3, 0.0)] {
        assert_eq!(hull.side([0, 1, 2], p), side, "{p}");
        let exact = hull.lifted::<Exact>(corners, p, [1.0; 4], ()).sign();
        assert_eq!(exact, Some(side), "{p}");
        let whole = asked(|room| hull.lifted::<Whole>(corners, p, [1.0; 4], room).sign());
        assert_eq!(whole, exact, "{p}");
        let wide = hull.lifted::<Wide>(corners, p, [1.0; 4], ()).sign();
        assert!(wide.is_none() || wide == exact, "{p}: {wide:?}");
    }
    // A square a float's step wide, far from the origin: its corners
    // tie, and its centre lies inside their circle.
    let (x, y) = (0.5, 0.25);
    let square = [
        [x, y],
        [x + 2.0 * step, y],
        [x + 2.0 * step, y + 2.0 * step],
        [x, y + 2.0 * step],
        [x + step, y + step],
    ];
    let spots = addresses(&square);
    let hull = Hull::new(&spots, false);
    assert_eq!(hull.side([0, 1, 2], 3), 0.0);
    assert_eq!(hull.side([0, 1, 2], 4), inside);
    assert_eq!(hull.side([0, 2, 1], 4), -inside);
}

#[test]
fn a_step_along_the_tangent_leaves_the_circle_even_when_its_square_vanishes() {
    let tiny = 2.0_f64.powi(-600);
    assert_eq!(super::two_product(tiny, tiny), (0., 0.));
    for t in [0., 2.0_f64.powi(-100), tiny, -tiny] {
        // The plane of the first three lifts is z = 1. The fourth
        // is above it by t², not on it, for either sign of t.
        let spots = addresses(&[[1., 0.], [0., 1.], [-1., 0.], [t, -1.]]);
        let hull = Hull::new(&spots, false);
        let side = if t == 0. { 0. } else { 1. };
        let corners = [0, 1, 2];
        let scale = hull.scale(corners, 3);
        let wide = hull.lifted::<Wide>(corners, 3, scale, ()).sign();
        let expanded = hull.lifted::<Exact>(corners, 3, scale, ()).sign();
        assert!(wide.is_none() || wide == Some(side));
        assert_eq!(expanded, (t.abs() != tiny).then_some(side));
        assert_eq!(hull.side([0, 1, 2], 3), side);
        assert_eq!(hull.side([0, 2, 1], 3), -side);
    }
}

/// Dots 1e-143 apart beside one a third of the way across: measured
/// from the far one, the least terms of the sum lie below every
/// float, and an expansion says that it has lost them. The sign is
/// still that of the dots: it turns as one of four moves from last to
/// first, whichever the sum measures from, and a face's own corner
/// lies on its plane.
#[test]
fn the_side_test_is_exact_where_an_expansion_loses_a_product() {
    let points = [
        [0.0, 0.0],
        [4.023_734_131_826_588_4e-143, -3.930_242_926_871_392e-143],
        [-6.239_009_454_770_636e-143, 8.992_881_537_491_313e-144],
        [-1.241_184_264_336_724_2e-142, 1.191_441_342_367_008_8e-141],
        [2.537_326_514_506_186_7e-139, -1.211_613_600_749_314_1e-139],
        [-0.366_892_481_423_338_5, -0.266_262_929_510_934_8],
    ];
    let spots = addresses(&points);
    let hull = Hull::new(&spots, false);
    let lost = hull.lifted::<Exact>([5, 1, 2], 3, [1.0; 4], ()).sign();
    assert_eq!(lost, None);
    let n = points.len();
    for a in 0..n {
        for b in a + 1..n {
            for c in b + 1..n {
                for corner in [a, b, c] {
                    assert_eq!(hull.side([a, b, c], corner), 0.0, "{a} {b} {c}");
                    assert_eq!(hull.side([b, c, a], corner), 0.0, "{a} {b} {c}");
                    assert_eq!(hull.side([c, a, b], corner), 0.0, "{a} {b} {c}");
                }
                for d in c + 1..n {
                    let side = hull.side([a, b, c], d);
                    assert_ne!(side, 0.0, "{a} {b} {c} {d}");
                    assert_eq!(hull.side([b, c, d], a), -side, "{a} {b} {c} {d}");
                    assert_eq!(hull.side([c, d, a], b), side, "{a} {b} {c} {d}");
                    assert_eq!(hull.side([d, a, b], c), -side, "{a} {b} {c} {d}");
                }
            }
        }
    }
}

fn sphere(count: usize) -> Vec<[f64; 3]> {
    (0..count)
        .map(|i| {
            let z = 1.0 - (2 * i + 1) as f64 / count as f64;
            let (s, c) = (TAU * i as f64 * 0.618_033_988_749_895).sin_cos();
            let r = (1.0 - z * z).sqrt();
            [r * c, r * s, z]
        })
        .collect()
}

/// Spread points of a sphere are all corners of one triangulated
/// hull, and each edge is listed both ways.
#[test]
fn spread_points_list_the_corners_their_hull_edges_join() {
    let points = sphere(300);
    let near = Neighbours::on_sphere(&points, [0.0; 3]);
    let total: usize = (0..points.len()).map(|i| near.get(i).len()).sum();
    // Euler: a triangulated sphere of n corners has 3n - 6 edges.
    assert_eq!(total, 2 * (3 * points.len() - 6));
    for i in 0..points.len() {
        for &j in near.get(i) {
            assert!(near.get(j).contains(&i));
        }
    }
}

/// A lattice a billionth of its distance from the origin apart keeps
/// every point a corner: each joins the four beside it, and the count
/// of edges is a triangulation's.
#[test]
fn a_close_lattice_far_from_the_origin_keeps_every_point_a_corner() {
    let (side, gap) = (9_usize, 2.0_f64.powi(-30));
    let points = (0..side * side)
        .map(|i| {
            [
                0.5 + gap * (i % side) as f64,
                0.25 + gap * (i / side) as f64,
            ]
        })
        .collect::<Vec<_>>();
    let near = Neighbours::flat(&points);
    let total: usize = (0..points.len()).map(|i| near.get(i).len()).sum();
    assert_eq!(total, 2 * (3 * points.len() - 6));
    for i in 0..points.len() {
        let (x, y) = (i % side, i / side);
        let beside = [
            (x > 0).then(|| i - 1),
            (x + 1 < side).then(|| i + 1),
            (y > 0).then(|| i - side),
            (y + 1 < side).then(|| i + side),
        ];
        for j in beside.into_iter().flatten() {
            assert!(near.get(i).contains(&j), "{i} lacks {j}");
        }
    }
}

/// A number from zero up to one that scatters with `k`: the last step
/// of splitmix64.
fn scattered(k: u64) -> f64 {
    let mut x = (k + 1).wrapping_mul(0x9e37_79b9_7f4a_7c15);
    x = (x ^ x >> 30).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    x = (x ^ x >> 27).wrapping_mul(0x94d0_49bb_1331_11eb);
    ((x ^ x >> 31) >> 11) as f64 / (1_u64 << 53) as f64
}

/// Checks the surface of the hull grown over `points`, with the far
/// dot if `distant`: every dot is a corner, every edge runs once each
/// way, the faces number twice the corners less four, and no dot
/// stands above a face. A corner's edges come together, each with the
/// next and the corner a face anticlockwise seen from outside.
fn surface(points: &[[f64; 2]], distant: bool) {
    let spots = addresses(points);
    let mut edges = Vec::new();
    Hull::new(&spots, distant).join(&mut edges, &mut Vec::new());
    let hull = Hull::new(&spots, distant);
    let count = points.len() + usize::from(distant);
    for fan in edges.chunk_by(|a, b| a[0] == b[0]) {
        for (i, &[corner, next]) in fan.iter().enumerate() {
            let corners = [corner, next, fan[(i + 1) % fan.len()][1]];
            for q in 0..count {
                assert!(
                    corners.contains(&q) || hull.side(corners, q) <= 0.0,
                    "of {count} dots, {q} stands above the face {corners:?}"
                );
            }
        }
    }
    let faces = edges.len() / 3;
    edges.sort_unstable();
    for pair in edges.windows(2) {
        assert_ne!(pair[0], pair[1], "of {count} dots, an edge runs twice");
    }
    for &[a, b] in &edges {
        assert!(
            edges.binary_search(&[b, a]).is_ok(),
            "of {count} dots, the edge from {a} to {b} does not run back"
        );
    }
    let mut corners = edges.iter().map(|edge| edge[0]).collect::<Vec<_>>();
    corners.dedup();
    assert_eq!(corners.len(), count, "of {count} dots");
    assert_eq!(faces, 2 * count - 4, "of {count} dots");
}

/// The hull is whole however its faces are numbered. The faces a dot
/// sees give their places to the new ones before these are added, so
/// a new face may carry the number of a seen face that a face beyond
/// the rim still lists. Each hull is closed and convex with every dot
/// a corner: of a spiral, of a square grid whose fours lie on one
/// circle, of dots scattered, and of dots gathered a billionth apart
/// beside four spread ones; with the far dot and without, in the
/// order given and reversed.
#[test]
fn a_hull_is_whole_where_the_faces_a_dot_sees_make_room_for_the_new() {
    let strewn = |i: u64| [0, 1].map(|d| 2.0 * scattered(2 * i + d) - 1.0);
    let shapes: [&dyn Fn(usize) -> Vec<[f64; 2]>; 4] = [
        &|count| {
            (0..count)
                .map(|i| {
                    let r = ((i as f64 + 0.5) / count as f64).sqrt();
                    let (s, c) = (TAU * i as f64 * 0.618_033_988_749_895).sin_cos();
                    [r * c, r * s]
                })
                .collect()
        },
        &|count| {
            let side = count.isqrt();
            (0..side * side)
                .map(|i| [(i % side) as f64, (i / side) as f64])
                .collect()
        },
        &|count| (0..count as u64).map(strewn).collect(),
        &|count| {
            (0..count as u64)
                .map(|i| {
                    let [x, y] = strewn(i);
                    if i < 4 {
                        [x, y]
                    } else {
                        [0.5 + 1e-9 * x, 0.3 + 1e-9 * y]
                    }
                })
                .collect()
        },
    ];
    for shape in shapes {
        for count in [9, 49, 100] {
            let given = shape(count);
            let reversed = given.iter().rev().copied().collect::<Vec<_>>();
            for points in [given, reversed] {
                for distant in [false, true] {
                    surface(&points, distant);
                }
            }
        }
    }
}

/// What `ask` is answered on a slab handed in of each of `counts`
/// limbs, and on a grown one.
fn handed<T>(
    counts: impl IntoIterator<Item = usize>,
    ask: impl for<'s> Fn(&'s Slab<'s>) -> T,
) -> (Vec<Option<T>>, T) {
    let given = (counts.into_iter())
        .map(|count| held(&mut std::vec![0; count], &ask))
        .collect();
    (given, asked(ask))
}

#[test]
fn a_corner_rounded_to_the_rim_can_be_on_either_side() {
    let p = [9.0 / 16.0, 0.25];
    let q = [p[0], -p[1]];
    let h = 1.0_f64 / 16.0;
    for (height, expected) in [(h.next_down(), -1.0), (h, 0.0), (h.next_up(), 1.0)] {
        let t = height - h;
        assert_eq!(1.0 - t - 8.0 * t * t, 1.0);
        let r = [0.5, height];
        for (a, b) in [(p, q), (q, p)] {
            assert_eq!(super::corner_signs(a, b, r).unwrap().0, expected);
        }
    }
    assert_eq!(super::corner_signs(p, q, [p[0], 0.0]), None);
}

#[test]
fn disk_sign_scratch_covers_tangency_and_the_full_exponent_span() {
    let u = f64::from_bits(1);
    let (given, grown) = handed([932, 933, 941], |room| {
        let (_, margin) = super::disk_support::<Whole>([f64::MAX; 2], [u; 2], room);
        margin.signum()
    });
    assert_eq!(grown, -1.0);
    assert_eq!(given, [None, Some(grown), Some(grown)]);

    // The bisector x = 1 + shift/2 rounds to 1 in all three cases.
    for (shift, expected) in [(-u, 1.0), (0.0, 0.0), (u, -1.0)] {
        let p = [shift, 0.0];
        let q = [2.0, 0.0];
        assert_eq!(super::misses_disk(p, q), shift > 0.0);
        let sign = held(&mut [0; 933], &|room| {
            super::disk_support::<Whole>(p, q, room).1.signum()
        });
        assert_eq!(sign, Some(expected));
    }
}

#[test]
fn a_slab_handed_in_answers_as_a_grown_one_or_not_at_all() {
    let step = f64::from_bits(1);
    for [p, q, r] in [
        [[0.25, 0.5], [-0.5, 0.125], [0.75, -0.25]],
        [[0.5, 0.0], [0.5, step], [1.0, 0.0]],
    ] {
        let (given, grown) = handed(0..FIRST, |room| {
            let (twice, _, centre) = circle(p, q, r, room)?;
            Some((twice.signum(), centre.map(|part| part.lead())))
        });
        assert!(grown.is_some());
        // No slab answers before the first that holds the question,
        // and each from there on answers the same.
        let fewest = given.iter().position(Option::is_some).unwrap();
        assert!(fewest > 0);
        assert!(given[fewest..].iter().all(|answer| *answer == Some(grown)));
    }
}

#[test]
fn a_question_past_its_first_slab_is_asked_again_of_a_larger() {
    // Each sum takes a limb, so this many outgrow the first slab.
    let (given, grown) = handed([FIRST], |room| {
        let one = Whole::of(1.0, room);
        let sum = (0..2 * FIRST).fold(Whole::zero(room), |sum, _| sum.plus(&one));
        sum.lead().0
    });
    assert_eq!(given, [None]);
    assert_eq!(grown, 2.0 * FIRST as f64);
}
