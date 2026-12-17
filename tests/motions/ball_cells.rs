//! Farthest points of a Voronoi cell clipped to the unit ball (numerical).
use super::{Point, cross, distance, norm};
use morph::cover;
use morph::experimental::layered::cover_ball;
use std::f64::consts::{PI, TAU};

fn dot(a: Point, b: Point) -> f64 {
    a.iter().zip(b).map(|(x, y)| x * y).sum()
}
fn shift(a: Point, t: f64, b: Point) -> Point {
    [0, 1, 2].map(|k| a[k] + t * b[k])
}
const EPS: f64 = 1e-10;

type Plane = (Point, f64);
#[derive(Default)]
struct Peak {
    radius: f64,
    tied: Vec<(Point, f64)>,
}

impl Peak {
    fn offer(&mut self, v: Point, r: f64) {
        if r > self.radius {
            self.radius = r;
            self.tied.retain(|&(_, other)| other >= r - EPS);
        }
        if r >= self.radius - EPS && !self.tied.iter().any(|&(w, _)| distance(w, v) <= EPS) {
            self.tied.push((v, r));
        }
    }
}

// Solid and sphere, in that order. Points are relative to the ball centre.
fn clipped_peaks(p: Point, planes: &[Plane]) -> [Peak; 2] {
    let mut best: [Peak; 2] = Default::default();
    let mut candidate = |v: Point| {
        if dot(v, v) <= 1.0 + EPS && planes.iter().all(|&(n, h)| dot(n, v) <= h + EPS) {
            let r = distance(v, p);
            best[0].offer(v, r);
            if (norm(v) - 1.).abs() <= EPS {
                best[1].offer(v, r);
            }
        }
    };
    let length = norm(p);
    candidate(if length == 0.0 {
        [1., 0., 0.]
    } else {
        p.map(|v| -v / length)
    });
    for (i, &(a, ha)) in planes.iter().enumerate() {
        // Antipode on the circle where one face meets the sphere. If the
        // objective is constant there, any point or a surviving arc end works.
        let center = a.map(|v| ha * v);
        let mut tangent = shift(p, -dot(p, a), a);
        if norm(tangent) < 1e-14 {
            let axis = if a[0].abs() < 0.8 {
                [1., 0., 0.]
            } else {
                [0., 1., 0.]
            };
            tangent = cross(a, axis);
        }
        candidate(shift(
            center,
            -(1. - ha * ha).max(0.).sqrt() / norm(tangent),
            tangent,
        ));
        for (j, &(b, hb)) in planes[..i].iter().enumerate() {
            let line = cross(a, b);
            let den = dot(line, line);
            if den < 1e-28 {
                continue;
            }
            let base = shift(
                cross(b, line).map(|v| v * ha / den),
                hb / den,
                cross(line, a),
            );
            let rem = 1. - dot(base, base);
            if rem < -EPS {
                continue;
            }
            let t = (rem.max(0.) / den).sqrt();
            candidate(shift(base, t, line));
            candidate(shift(base, -t, line));
            for &(c, hc) in &planes[..j] {
                let slope = dot(line, c);
                if slope.abs() > 1e-14 * den.sqrt() {
                    candidate(shift(base, (hc - dot(base, c)) / slope, line));
                }
            }
        }
    }
    best
}

fn cells(points: &[Point]) -> Option<Vec<[Peak; 2]>> {
    if points.is_empty()
        || points
            .iter()
            .any(|&p| !p.iter().all(|v| v.is_finite()) || norm(p) > 1.0)
    {
        return None;
    }
    let mut faces = Vec::with_capacity(points.len() - 1);
    let mut planes = Vec::new();
    let order = |a: &(f64, usize), b: &(f64, usize)| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1));
    points
        .iter()
        .enumerate()
        .map(|(i, &p)| {
            faces.clear();
            planes.clear();
            for (j, &q) in points.iter().enumerate() {
                if i == j {
                    continue;
                }
                let d = distance(p, q);
                if d <= EPS {
                    return None;
                }
                faces.push((d, j));
            }
            let plane = |(d, j)| {
                let delta = shift(points[j], -1., p);
                let n = delta.map(|v| v / d);
                (n, dot(n, shift(p, 0.5, delta)))
            };
            // Bound the cell with the nearest planes. Only sites within twice
            // that reach can cut it, so sort and construct the planes we use.
            let first = faces.len().min(12);
            if first < faces.len() {
                faces.select_nth_unstable_by(first, order);
            }
            faces[..first].sort_unstable_by(order);
            planes.extend(faces.drain(..first).map(plane));
            let rough = clipped_peaks(p, &planes);
            faces.retain(|&(d, _)| d <= 2. * rough[0].radius + EPS);
            Some(if faces.is_empty() {
                rough
            } else {
                faces.sort_unstable_by(order);
                planes.extend(faces.iter().copied().map(plane));
                clipped_peaks(p, &planes)
            })
        })
        .collect()
}

fn radii(points: &[Point]) -> Option<Vec<f64>> {
    Some(cells(points)?.iter().map(|c| c[0].radius).collect())
}

fn domain_peaks(cells: &[[Peak; 2]]) -> [Peak; 2] {
    core::array::from_fn(|domain| {
        let mut peak = Peak::default();
        for cell in cells {
            for &(p, r) in &cell[domain].tied {
                peak.offer(p, r);
            }
        }
        peak
    })
}

#[test]
fn ball_cells_distinguish_surface_and_interior_maxima_including_a_tie() {
    // Six sites at ±a on the axes. At radius u the squared distance to
    // the nearest site is at most u²+a²−2au/√3, attained on a diagonal.
    // Convexity puts the solid maximum at u=0 or u=1.
    for a in [1., 3_f64.sqrt() / 2.] {
        let sites: Vec<_> = (0..3)
            .flat_map(|k| {
                [-a, a].map(|s| {
                    let mut p = [0.; 3];
                    p[k] = s;
                    p
                })
            })
            .collect();
        let [solid, surface] = domain_peaks(&cells(&sites).unwrap());
        let edge = (1. + a * a - 2. * a / 3_f64.sqrt()).sqrt();
        assert!((surface.radius - edge).abs() < EPS && surface.tied.len() == 8);
        assert!((solid.radius - a).abs() < EPS && solid.tied.iter().any(|&(v, _)| norm(v) < EPS));
        assert_eq!(solid.tied.len(), if a == 1. { 1 } else { 9 });
    }
}

#[test]
fn ball_cells_clip_planes_and_spherical_faces() {
    assert!(radii(&[]).is_none());
    for bad in [[1.1, 0., 0.], [f64::NAN, 0., 0.], [1e-11, 0., 0.]] {
        assert!(radii(&[[0.; 3], bad]).is_none());
    }
    let r = radii(&[[0.25, 0., 0.]]).unwrap();
    assert!((r[0] - 1.25).abs() < EPS);
    let hemispheres = radii(&[[-0.5, 0., 0.], [0.5, 0., 0.]]).unwrap();
    assert!(
        hemispheres
            .iter()
            .all(|r| (r - 1.25_f64.sqrt()).abs() < EPS)
    );
    let mut sites = vec![[0.; 3]];
    for axis in 0..3 {
        for sign in [-1., 1.] {
            let mut p = [0.; 3];
            p[axis] = sign * 0.5;
            sites.push(p);
        }
    }
    assert!((radii(&sites).unwrap()[0] - 0.25 * 3.0_f64.sqrt()).abs() < EPS);
}

pub(super) fn unit_ball([turn, height, volume]: Point) -> Point {
    let (sin, cos) = (TAU * turn).sin_cos();
    let ring = 2. * (height * (1. - height)).sqrt();
    [ring * cos, ring * sin, 1. - 2. * height].map(|v| v * volume.cbrt())
}

/// The largest hole of the ball over a set of sites: its radius, where it
/// lies, the site whose cell holds it, every site that near it, and how many
/// bisectors were enumerated to check it.
pub(super) struct Hole {
    pub(super) radius: f64,
    pub(super) at: Point,
    pub(super) owner: usize,
    pub(super) nearest: Vec<usize>,
    pub(super) cuts: usize,
}

/// [`Hole`] by the library's cell reader, checked by enumerating all nearby
/// sphere and bisector intersections independently of its spatial search.
pub(super) fn largest_hole(sites: &[Point]) -> Hole {
    let (owner, radius) = morph::experimental::fill::ball_radii(sites)
        .unwrap()
        .into_iter()
        .enumerate()
        .max_by(|(_, a), (_, b)| a.total_cmp(b))
        .unwrap();
    let p = sites[owner];
    let cutoff = 2.0 * radius + EPS;
    let mut planes = Vec::new();
    for (j, &q) in sites.iter().enumerate() {
        let d = distance(q, p);
        if j != owner && d <= cutoff {
            let normal = shift(q, -1.0, p).map(|v| v / d);
            planes.push((normal, dot(normal, shift(p, 0.5, shift(q, -1.0, p)))));
        }
    }
    let [peak, _] = clipped_peaks(p, &planes);
    // The restricted cell contains the full one. No site farther
    // than twice its independently measured reach can cut it.
    assert!(2.0 * peak.radius <= cutoff);
    assert!((peak.radius - radius).abs() <= EPS);
    let &(at, _) = peak.tied.iter().max_by(|a, b| a.1.total_cmp(&b.1)).unwrap();
    let nearest = sites
        .iter()
        .map(|&q| distance(q, at))
        .fold(f64::INFINITY, f64::min);
    assert!((nearest - radius).abs() <= EPS);
    Hole {
        radius,
        at,
        owner,
        nearest: sites
            .iter()
            .enumerate()
            .filter_map(|(i, &q)| (distance(q, at) <= nearest + EPS).then_some(i))
            .collect(),
        cuts: planes.len(),
    }
}

/// The largest plastic-ball cell at three counts.
#[test]
#[ignore = "measured: cargo test --release --features experimental --test bend_motions plastic_ball_holes -- --ignored --nocapture"]
fn plastic_ball_holes() {
    for n in [262_144, 524_288, 1_048_576] {
        let sites: Vec<_> = (0..n).map(|i| unit_ball(cover::plastic(i, n))).collect();
        let Hole {
            radius,
            at: v,
            owner,
            nearest: ties,
            cuts,
        } = largest_hole(&sites);
        let p = sites[owner];
        let spacing = (4.0 * PI / (3.0 * n as f64)).cbrt();
        println!(
            "{n}: R={radius:.9}, spacing={spacing:.9}, R/spacing={:.6}, owner={owner} |p|={:.8}, hole={v:.8?} |v|={:.8}, nearest={ties:?}, {cuts} cuts",
            radius / spacing,
            norm(p),
            norm(v),
        );
        for i in ties {
            let r = norm(sites[i]);
            let h = norm(v);
            let radial = (h - r) / spacing;
            let angular =
                (h * r).sqrt() * distance(v.map(|x| x / h), sites[i].map(|x| x / r)) / spacing;
            println!("  site {i}: radial {radial:.6}, angular {angular:.6} spacings");
        }
    }
}

#[test]
fn ball_cells_compare_skin_and_bulk_ink() {
    for n in [256, 512] {
        let spacing = (4. * PI / (3. * n as f64)).cbrt();
        for (name, points) in [
            (
                "three",
                (0..n)
                    .map(|i| unit_ball(cover::plastic(i, n)))
                    .collect::<Vec<_>>(),
            ),
            ("clocks", cover::crystal(n).map(unit_ball).collect()),
            (
                "layered",
                (0..n).map(|i| cover_ball(i, n).unwrap()).collect(),
            ),
        ] {
            let public = morph::experimental::fill::ball_radii(&points).unwrap();
            let cells = cells(&points).unwrap();
            assert!(
                public
                    .iter()
                    .zip(&cells)
                    .all(|(r, c)| (r - c[0].radius).abs() < EPS)
            );
            let owners: &[[usize; 3]] = match (n, name) {
                (256, "three") => &[[93, 200, 207]],
                (256, "clocks") => &[[156, 176, 214]],
                (256, "layered") => &[[109, 110, 112], [251, 253, 254]],
                (512, "three") => &[[251, 358, 430]],
                (512, "clocks") => &[[263, 318, 468]],
                (512, "layered") => &[[263, 264, 266], [507, 509, 510]],
                _ => unreachable!(),
            };
            let peaks = domain_peaks(&cells);
            assert!((peaks[0].radius - peaks[1].radius).abs() <= EPS);
            for (domain, peak) in ["solid", "sphere"].into_iter().zip(peaks) {
                let mut observed = Vec::new();
                for (p, r) in peak.tied {
                    let nearest = points
                        .iter()
                        .map(|&q| distance(p, q))
                        .fold(f64::INFINITY, f64::min);
                    assert!((nearest - r).abs() <= EPS);
                    let sites: Vec<_> = (0..points.len())
                        .filter(|&i| distance(p, points[i]) <= nearest + EPS)
                        .collect();
                    assert!((norm(p) - 1.).abs() <= EPS);
                    println!(
                        "hole {name} {n} {domain}: {:.6} spacings at {p:.6?}, |p|={:.6}, nearest={sites:?}",
                        r / spacing,
                        norm(p)
                    );
                    observed.push(<[usize; 3]>::try_from(sites).expect("three nearest sites"));
                }
                observed.sort_unstable();
                assert_eq!(observed, owners, "{name} {n} {domain}");
            }
            let (high, costs) = sizing(&points, &public, spacing);
            let (zones, expected) = match (n, name) {
                (256, "three") => ([1.178, 1.085, 1.178, 1.125], [6.848, 5.583, 4.064]),
                (256, "clocks") => ([1.101, 0.897, 0.975, 0.936], [5.593, 3.911, 3.350]),
                (256, "layered") => ([0.956, 0.836, 0.898, 0.898], [3.659, 2.898, 2.632]),
                (512, "three") => ([1.202, 1.085, 1.125, 1.202], [7.275, 6.378, 4.335]),
                (512, "clocks") => ([1.105, 0.937, 0.937, 1.022], [5.649, 4.244, 3.207]),
                (512, "layered") => ([0.947, 0.839, 0.849, 0.849], [3.560, 2.699, 2.565]),
                _ => unreachable!(),
            };
            assert!(
                high.iter()
                    .zip(zones)
                    .all(|(r, target)| (r / spacing - target).abs() <= 0.00051)
            );
            assert!(
                costs
                    .iter()
                    .zip(expected)
                    .all(|(value, target)| (value - target).abs() <= 0.00051)
            );
            if name == "three" {
                let other = if n == 256 { 2 } else { 3 };
                assert!((high[0] - high[other]).abs() < EPS);
            }
            println!(
                "{name} {n}: zone maxima {:?}, costs {costs:?}",
                high.map(|r| r / spacing)
            );
            assert!(costs[2] <= costs[1] + EPS && costs[1] <= costs[0] + EPS);
        }
    }
}

#[test]
fn ball_radii_share_the_disk_domain_contract() {
    use morph::experimental::fill::ball_radii;
    assert_eq!(ball_radii(&[]), Some(vec![]));
    assert_eq!(ball_radii(&[[0.; 3], [0., 0., f64::NAN]]), None);
    assert_eq!(ball_radii(&[[0.25, 0., 0.]; 2]), Some(vec![1.25; 2]));
    assert_eq!(ball_radii(&[[0.; 3], [4., 0., 0.]]), Some(vec![1., 0.]));
    assert_eq!(
        ball_radii(&[[f64::MAX, 0., 0.], [f64::MAX, 2., 0.]]),
        Some(vec![f64::MAX, f64::MAX])
    );
    assert_eq!(
        ball_radii(&[[f64::MAX, 0., 0.], [f64::MAX, 3., 0.]]),
        Some(vec![f64::MAX, 0.])
    );
}

#[test]
fn repeated_sites_keep_the_cells_of_the_distinct_sites() {
    use morph::experimental::fill::ball_radii;
    let mut seed = 153_u64;
    let mut coordinate = || {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
        ((seed >> 11) as f64) * 2.0_f64.powi(-52) - 1.
    };
    for scale in [0.55, 2.] {
        for _ in 0..128 {
            let [p, q] = [(); 2].map(|_| [(); 3].map(|_| coordinate() * scale));
            let pair = ball_radii(&[p, q]).unwrap();
            assert_eq!(ball_radii(&[p, q, q]).unwrap(), [pair[0], pair[1], pair[1]]);
        }
    }
    let points: Vec<_> = cover::crystal(100).map(unit_ball).collect();
    let doubled: Vec<_> = points.iter().copied().cycle().take(200).collect();
    let single = ball_radii(&points).unwrap();
    for (r, expected) in ball_radii(&doubled)
        .unwrap()
        .iter()
        .zip(single.iter().cycle())
    {
        assert!((r - expected).abs() < EPS);
    }
}

#[test]
fn the_full_cell_search_keeps_a_diameter_rounded_above_two() {
    let points = [
        [
            -0.8347918661507785,
            -0.550329825943252,
            -0.016112817437393814,
        ],
        [0.8347918661507784, 0.5503298259432521, 0.016112817437393817],
        [0., 0., 0.5],
        [0., 0., 0.75],
        [0., 0., 1.],
    ];
    let delta = shift(points[0], -1., points[1]);
    assert!(points.iter().all(|&p| dot(p, p) <= 1.) && dot(delta, delta) > 4.);
    let all_planes = radii(&points).unwrap();
    for (r, expected) in morph::experimental::fill::ball_radii(&points)
        .unwrap()
        .into_iter()
        .zip(all_planes)
    {
        assert!((r - expected).abs() < EPS, "{r} vs {expected}");
    }
}

// Radii and ink in unit-ball coordinates; only the printed zone columns
// are converted to spacings. An owner belongs to its first matching zone.
fn sizing(points: &[Point], radii: &[f64], spacing: f64) -> ([f64; 4], [f64; 3]) {
    let mut high = [0.0_f64; 4];
    let (mut own, mut shell, mut inner_count) = (0., 0., 0);
    for (&p, &r) in points.iter().zip(radii) {
        let len = norm(p);
        let zone = if 1. - len < spacing {
            0
        } else if len < spacing {
            1
        } else if p[0].hypot(p[1]) < spacing {
            2
        } else {
            3
        };
        high[zone] = high[zone].max(r);
        own += r.powi(3);
        if zone == 0 {
            shell += r.powi(3);
        } else {
            inner_count += 1;
        }
    }
    let bulk = high[1..].iter().copied().fold(0., f64::max);
    (
        high,
        [
            points.len() as f64 * high[0].max(bulk).powi(3),
            shell + f64::from(inner_count) * bulk.powi(3),
            own,
        ],
    )
}

#[test]
fn ball_radii_at_viewer_counts() {
    for (n, expected) in [
        (4096, [1.118, 0.935, 0.935, 1.084, 5.849, 4.988, 2.813]),
        (32768, [1.133, 1.002, 1.001, 1.052, 6.095, 4.775, 2.402]),
    ] {
        let points: Vec<_> = cover::crystal(n).map(unit_ball).collect();
        let t = std::time::Instant::now();
        let radii = morph::experimental::fill::ball_radii(&points).unwrap();
        let elapsed = t.elapsed();
        let s = (4. * PI / (3. * n as f64)).cbrt();
        let (high, costs) = sizing(&points, &radii, s);
        let zones = high.map(|r| r / s);
        println!("ball_radii {n}: {zones:?} {costs:?} {elapsed:?}");
        for (got, target) in zones.into_iter().chain(costs).zip(expected) {
            assert!((got - target).abs() < 0.0005, "{n}: {got} vs {target}");
        }
    }
}

/// Moving one of 32,768 sites from the sphere to a rounding outside it moves
/// no radius by more than 1e-12. The times printed are a measurement.
#[test]
fn ball_radii_with_a_site_a_rounding_outside_the_sphere() {
    use morph::experimental::fill::ball_radii;
    let mut points: Vec<_> = cover::crystal(32768).map(unit_ball).collect();
    let last = points.len() - 1;
    let mut timed = |site| {
        points[last] = site;
        let t = std::time::Instant::now();
        (ball_radii(&points).unwrap(), t.elapsed())
    };
    let (on, on_time) = timed([1., 0., 0.]);
    let (outside, outside_time) = timed([1. + f64::EPSILON, 0., 0.]);
    println!("ball_radii 32768: on the sphere {on_time:?}, a rounding outside {outside_time:?}");
    let moved = on
        .iter()
        .zip(&outside)
        .map(|(a, b)| (a - b).abs())
        .fold(0., f64::max);
    assert!(moved <= 1e-12, "{moved}");
}

#[test]
fn small_ball_cells_resolve_both_a_corner_and_a_spherical_crossing() {
    for d in [1.0_f64 / 32., 1. / 256., 1. / 4096.] {
        // The five cuts are x >= s-d and |y|, |z| <= d. The remaining
        // boundary is spherical, or a sixth plane for the central cell.
        for s in [0., 1. - d / 2., 1. - 2. * d] {
            let mut points = vec![
                [s, 0., 0.],
                [s - 2. * d, 0., 0.],
                [s, 2. * d, 0.],
                [s, -2. * d, 0.],
                [s, 0., 2. * d],
                [s, 0., -2. * d],
            ];
            let mut expected = 3.0_f64.sqrt() * d;
            if s == 0. {
                points.push([2. * d, 0., 0.]);
            } else {
                let x = (1. - 2. * d * d).sqrt();
                let rim = ((1. - s).powi(2) + 4. * s * d * d / (1. + x)).sqrt();
                expected = expected.max(rim);
            }
            let r = morph::experimental::fill::ball_radii(&points).unwrap()[0];
            if s == 1. - 2. * d {
                // At the rim, x = (1+s²-r²)/(2s). Check the crossing
                // in the unit sphere's squared lengths, not ulps of r:
                // the face disk can be orders of magnitude larger than r.
                assert!((r * r - expected * expected).abs() <= 4. * f64::EPSILON);
            } else {
                assert!(r.to_bits().abs_diff(expected.to_bits()) <= 4);
            }
        }
    }
}
