//! The plastic pair laid on the six faces of a cube instead of around an
//! axis: the largest holes on the ball's surface near its poles, along a
//! seam and at a corner where three faces meet, and the closest pair across
//! the seam, beside the same readings of the plastic ball.
use super::{
    Point,
    ball_cells::{largest_hole, unit_ball},
    polar_holes::{CAP, HALF_EXPONENTS, RESOLUTION, WORD, cap, first, sector},
};
use morph::{cover, turn};
use std::collections::HashMap;
use std::f64::consts::{PI, SQRT_2};

#[path = "../../src/experimental/fill/tests/bands/faces.rs"]
mod faces;
use faces::{OnFace, band, band_of, face, on_band, on_face, patch, patch_of};

/// Places on the surface to read about: each with the faces it lies on and
/// its place on each.
fn probes() -> [(&'static str, Point, Vec<OnFace>); 4] {
    let (edge, corner) = (SQRT_2.recip(), 3.0_f64.sqrt().recip());
    [
        ("north", [0.0, 0.0, 1.0], vec![([2, 0], [0.0, 0.0])]),
        ("south", [0.0, 0.0, -1.0], vec![([2, 1], [0.0, 0.0])]),
        (
            "seam",
            [edge, edge, 0.0],
            vec![([0, 0], [1.0, 0.0]), ([1, 0], [0.0, 1.0])],
        ),
        (
            "corner",
            [corner; 3],
            vec![
                ([0, 0], [1.0, 1.0]),
                ([1, 0], [1.0, 1.0]),
                ([2, 0], [1.0, 1.0]),
            ],
        ),
    ]
}

/// The inverse of the face map stretches a length on the sphere at most
/// this much: the patch factor test bounds the inverse stretch below 1.9426.
const UNSTRETCH: f64 = 2.0;

struct Site {
    at: Point,
    face: [usize; 2],
}

/// Every dot of `n` within `reach` of `probe`: those of the outer shell
/// whose turns lie in one of `boxes`, each a range of the first and second
/// share, read in its layout and kept if near enough.
fn near(
    n: u64,
    probe: Point,
    reach: f64,
    boxes: &[[[f64; 2]; 2]],
    place: fn(Point) -> Point,
) -> Vec<Site> {
    let start = ((n as f64 * (1.0 - reach).max(0.0).powi(3)).floor() as u64).saturating_sub(1);
    let step = u128::from(turn::plastic(1).1);
    let mut sites = Vec::new();
    for &[[u0, u1], [v0, v1]] in boxes {
        // Include the full discarded 11-bit bucket of the share at either end.
        let low = ((v0.max(0.0) * WORD as f64).floor() as u128).saturating_sub(2048);
        let high = ((v1.min(1.0) * WORD as f64).ceil() as u128 + 2048).min(WORD - 1);
        let mut i = start;
        while i < n {
            let phase = u128::from(i) * step % WORD;
            let l = (WORD + low - phase) % WORD;
            let r = (WORD + high - phase) % WORD;
            let skip = if l > r {
                0
            } else {
                first(step, WORD, l, r).unwrap()
            };
            if skip >= u128::from(n - i) {
                break;
            }
            i += skip as u64;
            let shares = cover::plastic(i, n);
            if (u0..=u1).contains(&shares[0]) && (v0..=v1).contains(&shares[1]) {
                let at = place(shares);
                if distance(at, probe) <= reach {
                    sites.push(Site {
                        at,
                        face: patch_of([shares[0], shares[1]]).0,
                    });
                }
            }
            i += 1;
        }
    }
    sites
}

fn distance(a: Point, b: Point) -> f64 {
    (0..3).map(|k| (a[k] - b[k]).powi(2)).sum::<f64>().sqrt()
}

/// The share boxes holding every dot within `reach` of a probe in the patch
/// layout: a dot that near has its direction within twice `reach`, and the
/// inverse face map takes that arc to at most `UNSTRETCH` times its length.
fn patch_boxes(on: &[OnFace], reach: f64) -> Vec<[[f64; 2]; 2]> {
    let half = UNSTRETCH * 2.0 * reach.min(1.0).asin();
    on.iter()
        .map(|&([column, row], [a, b])| {
            let (column, row) = (column as f64, row as f64);
            let side = |x: f64, lo: f64, hi: f64| [x - half, x + half].map(|x| x.clamp(lo, hi));
            let [a0, a1] = side(a, -1.0, 1.0);
            let [b0, b1] = side(b, -1.0, 1.0);
            [
                [
                    (a0 + 1.0 + 2.0 * column) / 6.0,
                    (a1 + 1.0 + 2.0 * column) / 6.0,
                ],
                [(b0 + 1.0 + 2.0 * row) / 4.0, (b1 + 1.0 + 2.0 * row) / 4.0],
            ]
        })
        .collect()
}

/// The share box holding every dot within `reach` of a probe in the plastic
/// ball: its height `1 - 2h` times a radius in `[1 - reach, 1]` lies within
/// `reach` of the probe's.
fn axis_box(probe: Point, reach: f64) -> [[f64; 2]; 2] {
    let inner = 1.0 - reach;
    let lo = (probe[2] - reach).min((probe[2] - reach) / inner);
    let hi = (probe[2] + reach).max((probe[2] + reach) / inner);
    [[0.0, 1.0], [(1.0 - hi) / 2.0, (1.0 - lo) / 2.0]]
}

/// The largest distance from a place within `CAP` spacings of `probe` along
/// the surface to its nearest site, in spacings.
fn hole(sites: &[Site], probe: Point, s: f64, reach: f64) -> f64 {
    let across = if probe[2].abs() < 0.9 {
        [0.0, 0.0, 1.0]
    } else {
        [1.0, 0.0, 0.0]
    };
    let cross = |a: Point, b: Point| {
        [
            a[1] * b[2] - a[2] * b[1],
            a[2] * b[0] - a[0] * b[2],
            a[0] * b[1] - a[1] * b[0],
        ]
    };
    let one = cross(across, probe);
    let size = distance(one, [0.0; 3]);
    let one = one.map(|c| c / size);
    let two = cross(probe, one);
    let dot = |a: Point, b: Point| (0..3).map(|k| a[k] * b[k]).sum::<f64>();
    let local: Vec<Point> = sites
        .iter()
        .map(|site| {
            [
                dot(site.at, one) / s,
                dot(site.at, two) / s,
                (dot(site.at, probe) - 1.0) / s,
            ]
        })
        .collect();
    let mut best = 0.0;
    assert!(!local.is_empty());
    sector(
        &local,
        s,
        [0.0, CAP],
        [0.0, std::f64::consts::TAU],
        &mut best,
    );
    // Every omitted site lies farther than reach from the probe.
    assert!(CAP + best + RESOLUTION < reach / s);
    best
}

/// The closest pair of sites, and of sites on different faces, in spacings.
fn closest(sites: &[Site], s: f64) -> [f64; 2] {
    let mut best = [f64::INFINITY; 2];
    for (k, a) in sites.iter().enumerate() {
        for b in &sites[k + 1..] {
            let d = distance(a.at, b.at) / s;
            best[0] = best[0].min(d);
            if a.face != b.face {
                best[1] = best[1].min(d);
            }
        }
    }
    best
}

/// How far a place of the ball lies, in spacings `s`: below the sphere, and
/// along the sphere from the nearest pole of the axis, the nearest seam of the
/// cube and its nearest corner.
fn whereabouts(v: Point, s: f64) -> [f64; 4] {
    let length = distance(v, [0.0; 3]);
    let mut a = v.map(|c| (c / length).abs());
    a.sort_by(|x, y| y.total_cmp(x));
    [
        (1.0 - length) / s,
        (v[2].abs() / length).min(1.0).acos() / s,
        ((a[0] - a[1]) / SQRT_2).asin() / s,
        ((a[0] + a[1] + a[2]) / 3.0_f64.sqrt()).min(1.0).acos() / s,
    ]
}

/// The closest pair of `sites` among those `keep` admits, and which two they
/// are, when it is nearer than `reach`: a pair that near lies in neighbouring
/// cells of side `reach`.
fn closest_pair(
    sites: &[Point],
    reach: f64,
    keep: impl Fn(usize, usize) -> bool,
) -> (f64, [usize; 2]) {
    let mut cells: HashMap<[i64; 3], Vec<usize>> = HashMap::new();
    let mut best = (f64::INFINITY, [0, 0]);
    for (i, &p) in sites.iter().enumerate() {
        let key = p.map(|c| (c / reach).floor() as i64);
        for offset in 0..27 {
            let step = [offset % 3, offset / 3 % 3, offset / 9].map(|k| k - 1);
            let cell = [0, 1, 2].map(|k| key[k] + step[k]);
            for &j in cells.get(&cell).into_iter().flatten() {
                let d = distance(p, sites[j]);
                if d < best.0 && keep(j, i) {
                    best = (d, [j, i]);
                }
            }
        }
        cells.entry(key).or_default().push(i);
    }
    assert!(best.0 < reach);
    best
}

#[test]
fn the_band_continues_its_shares_across_its_four_seams() {
    let mut axes: Vec<Point> = (0..6).map(|k| on_band(k, [0.0, 0.0])).collect();
    axes.sort_by(|a, b| a.partial_cmp(b).unwrap());
    let mut want = vec![[0.0; 3]; 6];
    for k in 0..3 {
        want[2 * k][k] = -1.0;
        want[2 * k + 1][k] = 1.0;
    }
    want.sort_by(|a, b| a.partial_cmp(b).unwrap());
    assert_eq!(axes, want, "the six faces are the cube's six faces");
    for k in 0..4 {
        for step in -8..=8 {
            let b = f64::from(step) / 8.0;
            let gap = distance(on_band(k, [1.0, b]), on_band((k + 1) % 4, [-1.0, b]));
            assert!(gap < 1e-15, "{k} {b} {gap:e}");
        }
    }
}

#[test]
fn faces_meet_along_every_seam_and_keep_area() {
    let ts: Vec<f64> = (-8..=8).map(|k| f64::from(k) / 8.0).collect();
    let mut edges = Vec::new();
    for column in 0..3 {
        for row in 0..2 {
            for &t in &ts {
                for at in [[1.0, t], [-1.0, t], [t, 1.0], [t, -1.0]] {
                    edges.push(([column, row], on_face([column, row], at)));
                }
            }
        }
    }
    for (face, p) in &edges {
        assert!((distance(*p, [0.0; 3]) - 1.0).abs() < 1e-15);
        let other = edges
            .iter()
            .filter(|(f, _)| f != face)
            .map(|(_, q)| distance(*p, *q))
            .fold(f64::INFINITY, f64::min);
        assert!(other < 1e-12, "{face:?} {p:?} {other:e}");
    }
    // Equal area: the map takes the face's area 4 to a sixth of the sphere,
    // so it scales every area element by π/6.
    let h = 1e-6;
    for &a in &ts {
        for &b in &ts {
            let at = [a * 0.999, b * 0.999 + 0.0003];
            let p = face(at);
            let along = |q: Point| [0, 1, 2].map(|k| (q[k] - p[k]) / h);
            let da = along(face([at[0] + h, at[1]]));
            let db = along(face([at[0], at[1] + h]));
            let n = [
                da[1] * db[2] - da[2] * db[1],
                da[2] * db[0] - da[0] * db[2],
                da[0] * db[1] - da[1] * db[0],
            ];
            let area = distance(n, [0.0; 3]);
            assert!((area - PI / 6.0).abs() < 1e-5, "{at:?} {area}");
        }
    }
}

#[test]
#[ignore = "measured: cargo test --release --features experimental --test bend_motions patch_and_axis_holes -- --ignored --nocapture"]
fn patch_and_axis_holes() {
    let reach_in_spacings = 2.0 * CAP + 1.0;
    for half in HALF_EXPONENTS {
        let exponent = f64::from(half) / 2.0;
        let n = 2.0_f64.powf(exponent).round() as u64;
        let s = (4.0 * PI / (3.0 * n as f64)).cbrt();
        let reach = reach_in_spacings * s;
        let mut line = format!("2^{exponent} ({n}):");
        for (name, probe, on) in probes() {
            let patch_sites = near(n, probe, reach, &patch_boxes(&on, reach), patch);
            let patch_hole = hole(&patch_sites, probe, s, reach);
            let axis_hole = match name {
                "north" => cap(n, false, false, None),
                "south" => cap(n, true, false, None),
                _ => hole(
                    &near(n, probe, reach, &[axis_box(probe, reach)], unit_ball),
                    probe,
                    s,
                    reach,
                ),
            };
            line += &format!(" {name} patch {patch_hole:.4} axis {axis_hole:.4};");
            if name == "seam" {
                let [any, across] = closest(&patch_sites, s);
                let axis_sites = near(n, probe, reach, &[axis_box(probe, reach)], unit_ball);
                let [axis, _] = closest(&axis_sites, s);
                line += &format!(
                    " seam closest pair patch {any:.4}, across {across:.4}, axis {axis:.4};"
                );
            }
        }
        println!("{line} each hole adds at most {RESOLUTION} spacing before print rounding");
    }
}

/// A layout: three shares to a place in the ball.
type Layout = fn(Point) -> Point;

/// The largest hole and the closest pair over the whole ball, for both
/// layouts at the same counts, with where each lies.
#[test]
#[ignore = "measured: cargo test --release --features experimental --test bend_motions patch_and_axis_whole_ball -- --ignored --nocapture"]
fn patch_and_axis_whole_ball() {
    for exponent in 12..=20 {
        let n = 1_u64 << exponent;
        let s = (4.0 * PI / (3.0 * n as f64)).cbrt();
        let shares: Vec<Point> = (0..n).map(|i| cover::plastic(i, n)).collect();
        let layouts: [(&str, Layout); 2] = [("patch", patch), ("axis", unit_ball)];
        for (name, place) in layouts {
            let sites: Vec<Point> = shares.iter().map(|&x| place(x)).collect();
            let hole = largest_hole(&sites);
            let (pair, [i, j]) = closest_pair(&sites, 2.0 * s, |_, _| true);
            let middle = [0, 1, 2].map(|k| (sites[i][k] + sites[j][k]) / 2.0);
            let across = patch_of([shares[i][0], shares[i][1]]).0
                != patch_of([shares[j][0], shares[j][1]]).0;
            println!(
                "2^{exponent} {name}: hole {:.4} at {:.2?}; closest pair {:.4} at {:.2?}{}",
                hole.radius / s,
                whereabouts(hole.at, s),
                pair / s,
                whereabouts(middle, s),
                if name == "patch" && across {
                    ", across a seam"
                } else {
                    ""
                },
            );
        }
    }
}

/// The largest hole and the closest pair over the whole ball for the band
/// layout beside the plain patch layout, and the band's closest pairs across
/// its four continued seams and across the seams of its caps.
#[test]
#[ignore = "measured: cargo test --release --features experimental --test bend_motions band_and_patch_whole_ball -- --ignored --nocapture"]
fn band_and_patch_whole_ball() {
    for exponent in 12..=20 {
        let n = 1_u64 << exponent;
        let s = (4.0 * PI / (3.0 * n as f64)).cbrt();
        let shares: Vec<Point> = (0..n).map(|i| cover::plastic(i, n)).collect();
        let mut line = format!("2^{exponent}:");
        let patch_sites: Vec<Point> = shares.iter().map(|&x| patch(x)).collect();
        let (pair, _) = closest_pair(&patch_sites, 2.0 * s, |_, _| true);
        line += &format!(
            " patch hole {:.4}, closest pair {:.4};",
            largest_hole(&patch_sites).radius / s,
            pair / s
        );
        let faces: Vec<usize> = shares.iter().map(|x| band_of([x[0], x[1]]).0).collect();
        let sites: Vec<Point> = shares.iter().map(|&x| band(x)).collect();
        let hole = largest_hole(&sites);
        let (pair, [i, j]) = closest_pair(&sites, 2.0 * s, |_, _| true);
        let middle = [0, 1, 2].map(|k| (sites[i][k] + sites[j][k]) / 2.0);
        let (along, _) = closest_pair(&sites, 2.0 * s, |a, b| {
            faces[a] < 4 && faces[b] < 4 && faces[a].abs_diff(faces[b]) % 2 == 1
        });
        let (capped, _) = closest_pair(&sites, 2.0 * s, |a, b| (faces[a] < 4) != (faces[b] < 4));
        line += &format!(
            " band hole {:.4} at {:.2?}, closest pair {:.4} at {:.2?} on faces {:?}, across band seams {:.4}, across cap seams {:.4}",
            hole.radius / s,
            whereabouts(hole.at, s),
            pair / s,
            whereabouts(middle, s),
            [faces[i], faces[j]],
            along / s,
            capped / s,
        );
        println!("{line}");
    }
}

#[path = "patch_factor.rs"]
mod patch_factor;
