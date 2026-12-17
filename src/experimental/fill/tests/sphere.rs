use crate::cover;
use crate::experimental::fill::cells::tangent;
use crate::experimental::fill::sphere::around;
use crate::experimental::fill::{SphereRadii, sphere_radii};
use core::f64::consts::{PI, TAU};
use std::{vec, vec::Vec};

type Point = [f64; 3];

fn sub(a: Point, b: Point) -> Point {
    [0, 1, 2].map(|k| a[k] - b[k])
}

fn dot(a: Point, b: Point) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

fn cross(a: Point, b: Point) -> Point {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

fn unit(x: Point) -> Point {
    let length = dot(x, x).sqrt();
    x.map(|v| v / length)
}

/// Dot `i` of `count` at height `1 - (2i + 1) / count` and the golden turn
/// of `i`.
pub(super) fn golden(count: u64) -> Vec<Point> {
    (0..count)
        .map(|i| {
            let [turn, order] = cover::golden(i, count);
            let round = (4.0 * order * (1.0 - order)).sqrt();
            let (s, c) = (TAU * turn).sin_cos();
            [round * c, round * s, 1.0 - 2.0 * order]
        })
        .collect()
}

/// Points spread at random over the sphere, the same on every run.
fn scattered(count: usize, seed: u64) -> Vec<Point> {
    let mut state = seed;
    let mut next = move || {
        state = state.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = state;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        (z ^ (z >> 31)) as f64 / 2.0_f64.powi(64)
    };
    (0..count)
        .map(|_| {
            let height = 2.0 * next() - 1.0;
            let round = (1.0 - height * height).sqrt();
            let (s, c) = (TAU * next()).sin_cos();
            [round * c, round * s, height]
        })
        .collect()
}

/// A turn about a slanted axis, so no site lies along the cube's axes.
fn turned(points: &[Point]) -> Vec<Point> {
    let axis = unit([1.0, 2.0, 3.0]);
    let (s, c) = 0.7_f64.sin_cos();
    (points.iter())
        .map(|&p| {
            let across = cross(axis, p);
            let along = dot(axis, p) * (1.0 - c);
            [0, 1, 2].map(|k| p[k] * c + across[k] * s + axis[k] * along)
        })
        .collect()
}

/// Each site's reach from its share's candidate farthest points: the
/// points equidistant from it and two others, the points of each bisecting
/// great circle farthest from it, and its opposite point, kept where no
/// other site lies nearer.
fn enumerated(sites: &[Point]) -> Vec<f64> {
    let apart = |a: Point, b: Point| dot(sub(a, b), sub(a, b));
    (sites.iter())
        .map(|&p| {
            let owns = |y: Point| sites.iter().all(|&s| apart(y, p) <= apart(y, s) + 1e-12);
            let mut best = 0.0_f64;
            let mut offer = |y: Point| {
                let y = unit(y);
                if owns(y) {
                    best = best.max(apart(y, p).sqrt());
                }
            };
            offer(p.map(|v| -v));
            for (j, &q) in sites.iter().enumerate() {
                let n = sub(q, p);
                let w = [0, 1, 2].map(|k| n[k] * (dot(p, n) / dot(n, n)) - p[k]);
                if dot(w, w) > 1e-24 {
                    offer(w);
                } else {
                    // The circle is square to `p`: all of it lies as far.
                    offer(cross(n, [n[1], n[2], -n[0]]));
                }
                for &r in &sites[j + 1..] {
                    let corner = cross(sub(q, p), sub(r, p));
                    if dot(corner, corner) > 1e-24 {
                        offer(corner);
                        offer(corner.map(|v| -v));
                    }
                }
            }
            best
        })
        .collect()
}

#[test]
fn regular_sites_reach_as_far_as_their_solids_say() {
    let third = 1.0 / 3.0_f64.sqrt();
    let axes = [
        [1.0, 0.0, 0.0],
        [-1.0, 0.0, 0.0],
        [0.0, 1.0, 0.0],
        [0.0, -1.0, 0.0],
        [0.0, 0.0, 1.0],
        [0.0, 0.0, -1.0],
    ];
    let corners: Vec<Point> = (0..8)
        .map(|k| [1, 2, 4].map(|bit| if k & bit == 0 { third } else { -third }))
        .collect();
    let tetrahedron: Vec<Point> = (corners.iter())
        .copied()
        .filter(|c| c[0] * c[1] * c[2] > 0.0)
        .collect();
    let toward_corner = (2.0 - 2.0 * third).sqrt();
    // Without the south pole, the north cell still ends at |x|=|y|=z,
    // but all four equatorial cells reach the vacant pole at chord √2.
    // Restoring it gives the octahedron below: only the boundary cells shrink.
    // The first direction sets the projection pole, not the geometry.
    let mut cap: [Point; 5] = axes[..5].try_into().unwrap();
    for _ in 0..cap.len() {
        let found = sphere_radii(&cap).unwrap();
        assert_eq!(found.len(), cap.len());
        for (site, reach) in cap.iter().zip(found) {
            let expected = if site[2] == 1.0 {
                toward_corner
            } else {
                2.0_f64.sqrt()
            };
            assert!(
                (reach - expected).abs() <= 1e-12,
                "pole {:?}, site {site:?}: {reach}",
                cap[0]
            );
        }
        cap.rotate_left(1);
    }
    let cases: [(&str, Vec<Point>, f64); 5] = [
        ("one", Vec::from([unit([0.3, -0.4, 0.5])]), 2.0),
        ("opposite", Vec::from([axes[0], axes[1]]), 2.0_f64.sqrt()),
        ("tetrahedron", tetrahedron, (4.0_f64 / 3.0).sqrt()),
        ("octahedron", Vec::from(axes), toward_corner),
        ("cube", corners, toward_corner),
    ];
    for (name, sites, reach) in cases {
        for sites in [turned(&sites), sites] {
            let found = sphere_radii(&sites).unwrap();
            assert_eq!(found.len(), sites.len());
            for r in found {
                assert!((r - reach).abs() <= 1e-12, "{name} {r} {reach}");
            }
        }
    }
}

#[test]
fn adding_two_poles_to_a_fixed_ring_prices_the_longest_gap() {
    use crate::experimental::arc::Facing;

    let worst = |sites: &[Point]| {
        let chord = sphere_radii(sites).unwrap().into_iter().fold(0.0, f64::max);
        1.0 - chord * chord / 2.0
    };
    let ring = |turn: f64| {
        let (y, x) = (TAU * turn).sin_cos();
        [x, y, 0.0]
    };
    let [a, b, c, d, e] = [0, 1, 2, 3, 4].map(|i| ring(cover::golden(i, 5)[0]));
    let north = [0.0, 0.0, 1.0];
    let south = [0.0, 0.0, -1.0];
    assert!(worst(&[a, b, c, d, north]).abs() < 1e-12);

    // A chord of one requires a cosine of at least one half.
    let g = (3.0 - 5.0_f64.sqrt()) / 2.0;
    for (sites, gap) in [
        (&[a, b, c, d, north, south][..], g),
        (&[a, b, c, d, e, north, south][..], 1.0 - 2.0 * g),
    ] {
        let h = (PI * gap).cos();
        let found = worst(sites);
        assert!((found - h / (1.0 + h * h).sqrt()).abs() < 1e-12);
        assert_eq!(found >= 0.5, sites.len() == 7);
    }

    // Fold a copy of the longest edge at right angles about its midpoint.
    let x = (b[0] + c[0]) / 2.0;
    let y = (b[1] + c[1]) / 2.0;
    let z = (1.0 - x * x - y * y).sqrt();
    let leaned = [a, b, c, d, [x, y, z], [x, y, -z]];
    // Read the planes from the old edges in circular order. Their normals
    // start at the chord midpoint and gain one component per new axis.
    let reach = |layers: f64| {
        [(a, d), (d, b), (b, c), (c, a)].map(|(p, q)| {
            let mid = [0, 1, 2].map(|i| (p[i] + q[i]) / 2.0);
            let offset = dot(mid, p);
            let rise = (offset - dot(mid, [x, y, 0.0])) / z;
            offset / (dot(mid, mid) + layers * rise * rise).sqrt()
        })
    };
    let h = (PI * g).cos();
    assert!((worst(&leaned) - h).abs() < 1e-12);
    for k in 0..=2 {
        let found = reach(k as f64).into_iter().fold(1.0, f64::min);
        assert!((found - h).abs() < 1e-12);
    }
    let [short, left, long, right] = reach(3.0);
    assert!(short < h && left > h && right > h && (long - h).abs() < 1e-12);
    let opposite = [a, b, c, d, [x, y, z], [-x, -y, -z]];
    assert!(worst(&opposite) < worst(&[a, b, c, d, north, south]));

    let mut even = [ring(0.0), ring(0.25), ring(0.5), ring(0.75), north, south];
    assert!((worst(&even) - 1.0 / 3.0_f64.sqrt()).abs() < 1e-12);
    even[4..].copy_from_slice(&leaned[4..]);
    assert!(worst(&even) < 1.0 / 3.0_f64.sqrt());

    // Same gap lengths in eighths, but only the second ring has both
    // long gaps incident on the sensor at zero. Lean toward it in both.
    let h = (3.0 * PI / 8.0).cos();
    let vertical = h / (1.0 + h * h).sqrt();
    let z = 3.0_f64.sqrt() / 2.0;
    for (eighths, touch) in [([0, 3, 4, 7], false), ([0, 3, 4, 5], true)] {
        let [a, b, c, d] = eighths.map(|i| (i as u64) << 61);
        let views = [(a, b), (b, c), (c, d), (d, a)]
            .into_iter()
            .filter(|&(p, q)| q.wrapping_sub(p) == 3 << 61)
            .map(|(p, _)| Facing::toward(p.wrapping_add(3 << 60)))
            .reduce(Facing::intersect)
            .unwrap();
        assert_eq!(views.bounds(), touch.then_some([15 << 60, 1 << 60]));
        let [a, b, c, d] = eighths.map(|i| ring(f64::from(i) / 8.0));
        assert!((worst(&[a, b, c, d, north, south]) - vertical).abs() < 1e-12);
        let found = worst(&[a, b, c, d, [0.5, 0.0, z], [0.5, 0.0, -z]]);
        // Each limiting edge meets the first site or its antipode, so
        // the squared extra normal component is (1 ∓ 1/2)² / (3/4).
        let cost = if touch { 1.0 / 3.0 } else { 3.0 };
        assert!((found - h / (1.0 + cost * h * h).sqrt()).abs() < 1e-12);
    }

    // Same unique widest gap around zero. A finite lean can expose
    // the next widest gap even though the best initial direction agrees.
    let x = 3.0_f64 / 8.0;
    let z = (1.0 - x * x).sqrt();
    for back in [10.0, 11.0] {
        let sites = [
            ring(-3.0 / 16.0),
            ring(3.0 / 16.0),
            ring(0.5 - back / 64.0),
            ring(0.5 + back / 64.0),
            [x, 0.0, z],
            [x, 0.0, -z],
        ];
        assert_eq!(worst(&sites) > vertical, back == 10.0);
    }
}

#[test]
fn scattered_sites_reach_their_shares_farthest_corners() {
    let mut sets: Vec<Vec<Point>> = Vec::new();
    for count in (1..=8).chain([12, 20, 33, 60]) {
        sets.push(scattered(count, count as u64));
    }
    for count in [3, 9, 24, 60] {
        let all = scattered(count, 100 + count as u64);
        // All to one side, the upper half sphere.
        sets.push(all.iter().map(|p| [p[0], p[1], p[2].abs()]).collect());
        // All within a small cap about the pole.
        sets.push(
            all.iter()
                .map(|p| unit([0.2 * p[0], 0.2 * p[1], 1.0]))
                .collect(),
        );
        // All on one great circle: each share a lune between the poles.
        sets.push(all.iter().map(|p| unit([p[0], p[1], 0.0])).collect());
    }
    for sites in &sets {
        let (found, expected) = (sphere_radii(sites).unwrap(), enumerated(sites));
        for (i, (r, e)) in found.iter().zip(&expected).enumerate() {
            assert!((r - e).abs() <= 1e-12, "{} {i} {r} {e}", sites.len());
        }
    }
}

#[test]
fn a_narrow_equatorial_lune_still_ends_at_the_poles() {
    for u in [1e-8, 1e-9, 1e-10] {
        let sites = [[1., -u, 0.], [1., 0., 0.], [1., u, 0.]];
        // The middle site owns |longitude| <= atan(u)/2 at every latitude.
        let reach = sphere_radii(&sites).unwrap()[1];
        assert!((reach - 2.0_f64.sqrt()).abs() <= 1e-12, "{u}: {reach}");
    }
}

#[test]
fn a_small_share_longer_than_its_sites_lie_apart_keeps_its_digits() {
    // Three neighbours a tilt of 1e-8 from the pole, two of them nearly
    // opposite: the pole's share is a sliver far longer than the sites lie
    // apart, its far corner where the midway lines of that pair meet. Each
    // line passes the tangent of half the tilt from the pole.
    let tilt = 1e-8_f64;
    let toward = |degrees: f64| {
        let (sine, cosine) = degrees.to_radians().sin_cos();
        [tilt.tan() * cosine, tilt.tan() * sine, 1.0]
    };
    let sites = [[0., 0., 1.], toward(0.), toward(174.), toward(267.)];
    let corner = (tilt / 2.0).tan() / 87.0_f64.to_radians().cos();
    let root = (1.0 + corner * corner).sqrt();
    let reach = (2.0 * corner * corner / (root * (root + 1.0))).sqrt();
    let found = sphere_radii(&sites).unwrap()[0];
    assert!((found / reach - 1.0).abs() <= 1e-6, "{found} {reach}");
}

#[test]
fn two_sites_reach_the_far_side_of_their_midway_circle_however_turned() {
    let near = |found: Vec<f64>, reach: f64, what: &str| {
        for r in found {
            assert!((r - reach).abs() <= 1e-12, "{what} {r} {reach}");
        }
    };
    // Opposite sites split the sphere along the circle square to both.
    for p in scattered(1_000, 7) {
        near(
            sphere_radii(&[p, p.map(|v| -v)]).unwrap(),
            2.0_f64.sqrt(),
            "opposite",
        );
    }
    // Sites an angle apart each reach 2 cos(angle / 4), the root of two and
    // the length of their sum, and a site along a face diagonal of the cube
    // meets a cube edge square to it.
    let half = 0.5_f64.sqrt();
    let diagonals = [[half, half, 0.0], [0.0, -half, half], [-half, 0.0, -half]];
    for (i, q) in scattered(1_000, 8).into_iter().enumerate() {
        for p in [scattered(1, 9 + i as u64)[0], diagonals[i % 3]] {
            let sum = [0, 1, 2].map(|k| p[k] + q[k]);
            near(
                sphere_radii(&[p, q]).unwrap(),
                (2.0 + dot(sum, sum).sqrt()).sqrt(),
                "pair",
            );
        }
    }
}

#[test]
fn one_direction_given_at_two_lengths_is_one_site() {
    for (i, d) in scattered(1_000, 11).into_iter().enumerate() {
        let third = scattered(1, 12 + i as u64)[0];
        let once = sphere_radii(&[d, third]).unwrap()[0];
        for (a, b) in [(1.0, 3.0), (0.3, 10.0)] {
            let (low, high) = (d.map(|v| a * v), d.map(|v| b * v));
            for (sites, reach) in [
                (Vec::from([low, high]), 2.0),
                (Vec::from([low, high, third]), once),
            ] {
                let found = sphere_radii(&sites).unwrap();
                let larger = found[0].max(found[1]);
                assert!(
                    (larger - reach).abs() <= 1e-12,
                    "{i} {a} {b} {found:?} {reach}"
                );
            }
        }
    }
}

#[test]
fn an_opposite_pair_beside_a_third_site_reads_as_enumerated() {
    for (i, p) in scattered(1_000, 13).into_iter().enumerate() {
        let sites = [p, p.map(|v| -v), scattered(1, 14 + i as u64)[0]];
        let (found, expected) = (sphere_radii(&sites).unwrap(), enumerated(&sites));
        for (r, e) in found.iter().zip(&expected) {
            assert!((r - e).abs() <= 1e-12, "{i} {r} {e}");
        }
    }
}

/// Measured: the largest reach of golden sites, in spacings.
#[test]
#[ignore = "measured figures: cargo test --release --features experimental --lib the_largest_golden_reach -- --ignored"]
fn the_largest_golden_reach_is_as_the_docs_state() {
    for (count, most) in [(1_000, 0.7694), (4_096, 0.7695), (32_768, 0.7696)] {
        let found = sphere_radii(&golden(count)).unwrap();
        let spacing = (4.0 * PI / count as f64).sqrt();
        let largest = found.iter().copied().fold(0.0, f64::max) / spacing;
        assert!((largest - most).abs() <= 5e-5, "{count} {largest}");
    }
}

#[test]
fn sites_stand_for_their_directions_and_repeats_share() {
    let axes = [
        [1.0, 0.0, 0.0],
        [-1.0, 0.0, 0.0],
        [0.0, 1.0, 0.0],
        [0.0, -1.0, 0.0],
        [0.0, 0.0, 1.0],
        [0.0, 0.0, -1.0],
    ];
    let at = sphere_radii(&axes).unwrap();
    let longer: Vec<Point> = axes.iter().map(|p| p.map(|v| 4.0 * v)).collect();
    assert_eq!(sphere_radii(&longer).unwrap(), at);
    let repeated = [axes.as_slice(), &axes[..2]].concat();
    assert_eq!(
        sphere_radii(&repeated).unwrap(),
        [at.as_slice(), &at[..2]].concat()
    );
    assert_eq!(sphere_radii(&[]), Some(Vec::new()));
    for bad in [[0.0; 3], [f64::NAN, 0.0, 1.0], [f64::INFINITY, 0.0, 0.0]] {
        assert_eq!(sphere_radii(&[axes[0], bad]), None, "{bad:?}");
    }
}

/// Measured natively in release: the time to read 32,768 golden sites.
#[test]
#[ignore = "measured: cargo test --release --features experimental --lib golden_sites_take -- --ignored --nocapture"]
fn golden_sites_take_this_long_to_read() {
    let sites = golden(32_768);
    let start = std::time::Instant::now();
    let found = sphere_radii(&sites).unwrap();
    let took = start.elapsed();
    std::println!("{} sites in {took:?}", found.len());
}

/// Print the face queries per site of the hull search and the time of the
/// whole read. The queries measure the hull search, not sorting, cache
/// misses or polygon clipping.
fn sphere_search_cost(sites: &[Point]) {
    use crate::experimental::fill::hull::FACE_QUERIES;

    FACE_QUERIES.set(0);
    let start = std::time::Instant::now();
    let found = sphere_radii(sites).unwrap();
    let took = start.elapsed();
    let queries = FACE_QUERIES.get();
    assert_eq!(found.len(), sites.len());
    assert!(queries > 0, "the fixture must exercise the hull search");
    let per_site = queries as f64 / sites.len() as f64;
    std::println!(
        "{} sites: {queries} face queries ({per_site:.3}/site), {took:?}",
        sites.len()
    );
}

/// Measured: golden sites query 16.253, 16.340, 16.365 and 16.336 faces a
/// site at 32,768, 131,072, 524,288 and 1,048,576 sites. Replay the
/// command below.
#[test]
#[ignore = "measured: cargo test --release --features experimental --lib golden_sites_query -- --ignored --nocapture"]
fn golden_sites_query_these_faces_each() {
    for count in [32_768, 131_072, 524_288, 1_048_576] {
        sphere_search_cost(&golden(count));
    }
}

/// Measured: sites scattered on the upper half of the sphere query 16.438,
/// 16.463 and 16.525 faces a site at 60,000, 150,000 and 250,000 sites.
/// Replay the command below.
#[test]
#[ignore = "measured: cargo test --release --features experimental --lib sites_on_half_the_sphere_query -- --ignored --nocapture"]
fn sites_on_half_the_sphere_query_these_faces_each() {
    // Shares on the half's edge reach across the bare half.
    for count in [60_000, 150_000, 250_000] {
        let sites: Vec<Point> = (scattered(count, 11).iter())
            .map(|p| [p[0], p[1], p[2].abs()])
            .collect();
        sphere_search_cost(&sites);
    }
}

/// Sites evenly spaced on one great circle each read a quarter turn, to
/// rounding; measured natively in release, the time the reading takes.
#[test]
#[ignore = "measured: cargo test --release --features experimental --lib a_ring_of_sites_reads -- --ignored --nocapture"]
fn a_ring_of_sites_reads_a_quarter_turn_each() {
    // Evenly spaced on one great circle: each share a lune between its
    // poles, a quarter turn from every site.
    let count = 2_048;
    let sites: Vec<Point> = (0..count)
        .map(|i| {
            let turn = 2.0 * PI * f64::from(i) / f64::from(count);
            [turn.cos(), turn.sin(), 0.0]
        })
        .collect();
    let start = std::time::Instant::now();
    let found = sphere_radii(&sites).unwrap();
    let took = start.elapsed();
    std::println!("{} sites in {took:?}", found.len());
    let worst = (found.iter())
        .map(|r| (r - 2.0_f64.sqrt()).abs())
        .fold(0.0, f64::max);
    assert!(worst <= 1e-12, "{worst}");
}

#[test]
fn shares_along_a_bare_part_of_the_sphere_read_as_cut_by_every_site() {
    // A share at the edge of the bare part reaches across it, far past the
    // sites about its own, and past its half sphere when the sites lie all
    // to one side.
    let all = scattered(2_000, 7);
    let sets: [Vec<Point>; 3] = [
        // The upper half sphere.
        all.iter().map(|p| [p[0], p[1], p[2].abs()]).collect(),
        // All but a cap about one pole.
        all.iter().copied().filter(|p| p[2] < 0.75).collect(),
        // A band between two bare caps.
        all.iter().copied().filter(|p| p[2].abs() < 0.5).collect(),
    ];
    let (mut by, mut cuts) = (Vec::new(), Vec::new());
    for sites in &sets {
        // The batch reader collects this iterator by index. Walk it once,
        // checking each reach against the independent all-sites cut directly.
        let mut cells = SphereRadii::new(sites).unwrap();
        let mut seen = vec![false; sites.len()];
        let mut far = 0;
        for left in (0..sites.len()).rev() {
            let (at, reach) = cells.next().unwrap();
            assert!(!core::mem::replace(&mut seen[at], true));
            assert_eq!(cells.len(), left);

            let p = sites[at];
            by.clear();
            by.extend(sites.iter().enumerate().map(|(j, &q)| {
                let d = sub(q, p);
                (dot(d, d), j)
            }));
            let plane = tangent(p.map(|v| -v)).unwrap();
            let whole = around(sites, &by, p, plane, &mut cuts);
            assert!(
                (reach - whole).abs() <= 1e-9 * whole,
                "{at}: {reach} {whole}"
            );
            far += usize::from(whole > 0.5);
        }
        assert!(cells.next().is_none());
        assert!(far >= 10, "{far}");
    }
}
