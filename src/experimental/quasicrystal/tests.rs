use super::{Frame, SCALE, VOLUME, cover, frame, inner};
use crate::{closest::closest_pair, experimental::fill};
use std::vec::Vec;

mod chords;
mod parent;
mod reciprocal;
mod windows;

impl super::Solid {
    /// Slice the hidden axis one unit at a time. Each inverse row maps
    /// [h,h+1] × ball into an interval containing every possible coefficient.
    pub(crate) fn fixed_ball(self, count: usize) -> std::vec::Vec<[f64; 4]> {
        let salem = match self {
            Self::Quartic => None,
            Self::Salem507 => Some(&super::salem::LAWS[0]),
            Self::Salem275 => Some(&super::salem::LAWS[1]),
        };
        let f = salem.map_or_else(frame::<3>, |law| law.frame());
        let (_, inverse) = readings::<3>(&f);
        let bounds = inverse.map(|[u, x, y, z]| (u, (x * x + y * y + z * z).sqrt()));
        let mut dots = std::vec::Vec::with_capacity(count);
        for h in 0.. {
            let low = f64::from(h);
            let ranges = bounds.map(|(u, r)| {
                let start = u * low;
                let end = u * (low + 1.);
                (start.min(end) - r - 1e-8).ceil() as i64
                    ..=(start.max(end) + r + 1e-8).floor() as i64
            });
            let before = dots.len();
            let [ks, aa, bb, cc] = ranges;
            for k in ks {
                for a in aa.clone() {
                    for b in bb.clone() {
                        for c in cc.clone() {
                            let dot = unzoomed::<3>(&f, [k, a, b, c]);
                            let [w, x, y, z] = dot;
                            let r2 = x * x + y * y + z * z;
                            if (r2 - 1.).abs() <= 1e-8 {
                                // A Salem reading on the unit circle still
                                // has a nonzero axis, hence lies outside.
                                let outside = salem.is_some_and(|law| law.on_circle([k, a, b, c]));
                                assert!(outside, "{dot:?}");
                                continue;
                            }
                            if r2 < 1. && (low..low + 1.).contains(&w) {
                                dots.push(dot);
                            }
                        }
                    }
                }
            }
            dots[before..].sort_unstable_by(|a, b| a[0].total_cmp(&b[0]));
            if dots.len() >= count {
                dots.truncate(count);
                break;
            }
        }
        dots
    }
}

#[test]
fn the_plastic_disk_keeps_each_prefix_in_real_order() {
    use crate::ring::Plastic;
    let address = |dot: &super::Dot<2>| {
        let [a, b, c, _] = dot.coefficients.map(i128::from);
        Plastic([a, b, c])
    };
    for (short, long) in [(0, 1), (1, 2), (17, 65), (1000, 100_000)] {
        let prefix = super::plastic_disk(short).unwrap();
        let dots = super::plastic_disk(long).unwrap();
        assert_eq!(prefix.len(), short as usize);
        assert_eq!(dots.len(), long as usize);
        assert_eq!(address(&dots[0]), Plastic::default());
        for (a, b) in prefix.iter().zip(&dots) {
            assert_eq!(a.coefficients, b.coefficients);
            assert_eq!(a.place.map(f64::to_bits), b.place.map(f64::to_bits));
        }
        for pair in dots.windows(2) {
            let step = address(&pair[1]).checked_sub(address(&pair[0])).unwrap();
            assert!(step.norm().unwrap() > 0);
        }
    }
}

#[test]
fn the_plastic_disk_matches_a_whole_box_through_sixteen() {
    use crate::ring::Plastic;
    // For 0 ≤ h ≤ 16, |c| < (16+4)/4, |b| < 1.33|c|+2 and
    // |a| ≤ 1+|b|+|c| since the complex root has size less than one.
    // Compare each cut by the sign of a norm, without fixed-point steps.
    let mut expected = Vec::new();
    for c in -4..=4 {
        for b in -7..=7 {
            for a in -12..=12 {
                let norm = Plastic([a, b, c]).norm().unwrap();
                if norm >= 0
                    && Plastic([a - 16, b, c]).norm().unwrap() <= 0
                    && Plastic([a - norm, b, c]).norm().unwrap() >= 0
                {
                    expected.push([a as i64, b as i64, c as i64, 0]);
                }
            }
        }
    }
    let dots = super::plastic_disk(expected.len() as u32 + 1).unwrap();
    let f = frame::<2>();
    let mut actual = Vec::new();
    for dot in &dots[..expected.len()] {
        actual.push(dot.coefficients);
        let [_, x, y, _] = unzoomed::<2>(&f, dot.coefficients);
        assert!((dot.place[0] - x).hypot(dot.place[1] - y) < 1e-14);
    }
    actual.sort_unstable();
    expected.sort_unstable();
    assert_eq!(actual, expected);
    let [a, b, c, _] = dots.last().unwrap().coefficients.map(i128::from);
    assert!(Plastic([a - 16, b, c]).norm().unwrap() > 0);
}

fn prefix<const D: usize>() {
    assert!(cover::<D>(0).unwrap().is_empty());
    let origin = cover::<D>(1).unwrap()[0];
    assert_eq!(origin.coefficients, [0; 4]);
    assert_eq!(origin.place, [0.0; D]);
    let few = cover::<D>(500).unwrap();
    let many = cover::<D>(501).unwrap();
    assert_eq!((few.len(), many.len()), (500, 501));
    let norm = |p: [f64; D]| p.iter().map(|x| x * x).sum::<f64>().sqrt();
    let zoom = norm(few[1].place) / norm(many[1].place);
    let mut previous = 0.;
    for (i, dot) in many.iter().enumerate() {
        let r = norm(dot.place);
        assert!(previous <= r + 2e-14 && r <= 1. + 2e-14);
        previous = r;
        if let Some(old) = few.get(i) {
            assert_eq!(dot.coefficients, old.coefficients);
            assert!((0..D).all(|j| (old.place[j] - dot.place[j] * zoom).abs() < 2e-14));
        }
    }
}
#[test]
fn each_added_address_preserves_the_prefix_up_to_zoom() {
    prefix::<1>();
    prefix::<2>();
    prefix::<3>();
}

type Point = [f64; 3];

// A median split only accelerates nearest distance. No site is discarded
// unless even the splitting plane is farther than the best site so far.
fn index(points: &mut [Point], axis: usize) {
    if points.len() < 2 {
        return;
    }
    let (left, _, right) =
        points.select_nth_unstable_by(points.len() / 2, |p, q| p[axis].total_cmp(&q[axis]));
    index(left, (axis + 1) % 3);
    index(right, (axis + 1) % 3);
}
fn nearest(points: &[Point], axis: usize, p: Point, best: &mut f64) {
    let mid = points.len() / 2;
    let Some(q) = points.get(mid) else {
        return;
    };
    let d = [p[0] - q[0], p[1] - q[1], p[2] - q[2]];
    *best = best.min(inner(d, d));
    let (mut near, mut far) = (&points[..mid], &points[mid + 1..]);
    if d[axis] > 0. {
        core::mem::swap(&mut near, &mut far);
    }
    nearest(near, (axis + 1) % 3, p, best);
    if d[axis] * d[axis] < *best {
        nearest(far, (axis + 1) % 3, p, best);
    }
}
/// The largest distance from a point within `radius` of zero to its
/// nearest site, for sites in the first `dims` axes: a lower witness and an
/// upper bound `tol` above it.
fn ball_hole(points: &mut [Point], tol: f64, dims: usize, radius: f64) -> (f64, f64) {
    index(points, 0);
    let distance = |p| {
        let mut best = f64::INFINITY;
        nearest(points, 0, p, &mut best);
        best.sqrt()
    };
    let mut lower = 0.0_f64;
    let mut cubes = std::vec![([0.; 3], radius)];
    while let Some((p, h)) = cubes.pop() {
        let near = p.map(|x: f64| (x.abs() - h).max(0.));
        if inner(near, near) > radius * radius {
            continue;
        }
        let r = inner(p, p).sqrt();
        let d = distance(p);
        lower = lower.max(if r <= radius {
            d
        } else {
            distance(p.map(|x| x * radius / r))
        });
        // Nearest distance is 1-Lipschitz throughout the cube. Only the
        // lower witness must be inside the target; its upper covers the rim.
        if d + h * (dims as f64).sqrt() > lower + tol {
            let half = h / 2.;
            for bits in 0..1 << dims {
                cubes.push((
                    core::array::from_fn(|j| {
                        if j >= dims {
                            0.
                        } else {
                            p[j] + if bits & (1 << j) == 0 { -half } else { half }
                        }
                    }),
                    half,
                ));
            }
        }
    }
    (lower, lower + tol)
}

#[test]
fn closest_pair_and_closed_hole_at_32768() {
    const N: u32 = 32768;
    fn places<const D: usize>(gap: f64) -> (std::vec::Vec<[f64; D]>, f64) {
        let p: std::vec::Vec<_> = cover::<D>(N)
            .unwrap()
            .into_iter()
            .map(|dot| dot.place)
            .collect();
        let s = (VOLUME[D - 1] / f64::from(N)).powf(1. / D as f64);
        let got = closest_pair(&p) / s;
        assert!((got - gap).abs() < 0.0001, "D={D} closest {got}");
        (p, s)
    }
    let (mut line, s) = places::<1>(0.7236);
    line.sort_unstable_by(|a, b| a[0].total_cmp(&b[0]));
    let ends = (1. + line[0][0]).max(1. - line.last().unwrap()[0]);
    let hole = line
        .windows(2)
        .map(|p| (p[1][0] - p[0][0]) / 2.)
        .fold(ends, f64::max)
        / s;
    assert!((0.664..0.666).contains(&hole), "line {hole}");
    let (disk, s) = places::<2>(0.7432);
    let hole = fill::radii(&disk).unwrap().into_iter().fold(0., f64::max) / s;
    assert!((1.33..1.35).contains(&hole), "disk {hole}");
    let (mut ball, s) = places::<3>(0.8212);
    let (lo, hi) = ball_hole(&mut ball, 0.008 * s, 3, 1.);
    assert!(
        lo / s > 1.24 && hi / s < 1.27,
        "ball {}..{}",
        lo / s,
        hi / s
    );
}

/// The turn and place of a whole number before zoom: `[turn, place…]`.
fn unzoomed<const D: usize>(f: &Frame, coefficients: [i64; 4]) -> [f64; 4] {
    let e = coefficients.map(|c| c as f64);
    let mut out = [e[0], 0., 0., 0.];
    for j in 0..D {
        out[0] += e[j + 1] * f.powers[j] as f64 / SCALE as f64;
    }
    for i in 0..D {
        out[i + 1] = e[0] * f.carries[i] + (0..D).map(|j| e[j + 1] * f.columns[j][i]).sum::<f64>();
    }
    out
}

#[test]
fn every_pair_clears_the_floor_the_norm_gives() {
    fn one<const D: usize>(discriminant: f64, pairs: i32) {
        let f = frame::<D>();
        assert!((f.det - discriminant.sqrt() / 2_f64.powi(pairs)).abs() < 1e-12);
        let raw: std::vec::Vec<[f64; D]> = cover::<D>(2000)
            .unwrap()
            .iter()
            .map(|dot| {
                let r = unzoomed::<D>(&f, dot.coefficients);
                core::array::from_fn(|i| r[i + 1])
            })
            .collect();
        // In spacings at bulk density, det^(1/D).
        let floor = (D as f64).sqrt() * discriminant.powf(-0.5 / D as f64);
        assert!(closest_pair(&raw) / f.det.powf(1. / D as f64) > floor);
    }
    one::<1>(5., 0);
    one::<2>(23., 1);
    one::<3>(283., 1);
}

/// The readings of the basis `1, t, …, t^D` as a matrix, turn row first,
/// and its inverse, by Gauss-Jordan elimination with partial pivoting.
fn readings<const D: usize>(f: &Frame) -> ([[f64; 4]; 4], [[f64; 4]; 4]) {
    let n = D + 1;
    let mut e = [[0.; 4]; 4];
    for j in 0..n {
        let mut coefficients = [0; 4];
        coefficients[j] = 1;
        let r = unzoomed::<D>(f, coefficients);
        for (i, row) in e.iter_mut().enumerate().take(n) {
            row[j] = r[i];
        }
    }
    let (mut a, mut inverse) = (e, [[0.; 4]; 4]);
    for (i, row) in inverse.iter_mut().enumerate().take(n) {
        row[i] = 1.;
    }
    for col in 0..n {
        let pivot = (col..n)
            .max_by(|&x, &y| a[x][col].abs().total_cmp(&a[y][col].abs()))
            .unwrap();
        a.swap(col, pivot);
        inverse.swap(col, pivot);
        let lead = a[col][col];
        for j in 0..n {
            a[col][j] /= lead;
            inverse[col][j] /= lead;
        }
        for row in (0..n).filter(|&row| row != col) {
            let factor = a[row][col];
            for j in 0..n {
                a[row][j] -= factor * a[col][j];
                inverse[row][j] -= factor * inverse[col][j];
            }
        }
    }
    (e, inverse)
}

fn sinc2(x: f64) -> f64 {
    if x == 0. {
        1.
    } else {
        let v = (core::f64::consts::PI * x).sin() / (core::f64::consts::PI * x);
        v * v
    }
}

/// The dual waves `c = E^-T m` with `|c[0]| <= hidden` and at most
/// `cycles` per spacing at bulk density, as (cycles, c). Every dot's phase
/// `c . (turn, place)` is whole, so the place wave `c[1..]` sees only the
/// turn, times `-c[0]`.
fn waves<const D: usize>(hidden: f64, cycles: f64) -> std::vec::Vec<(f64, [f64; 4])> {
    let n = D + 1;
    let f = frame::<D>();
    let (e, inverse) = readings::<D>(&f);
    let s = f.det.powf(1. / D as f64);
    let reach = cycles / s;
    // m = E^T c bounds every integer coordinate.
    let bound: std::vec::Vec<i64> = (0..n)
        .map(|j| {
            (e[0][j].abs() * hidden + reach * (1..n).map(|i| e[i][j].abs()).sum::<f64>()).ceil()
                as i64
        })
        .collect();
    let mut m: std::vec::Vec<i64> = bound.iter().map(|b| -b).collect();
    let mut out = std::vec::Vec::new();
    'odometer: loop {
        let c: [f64; 4] =
            core::array::from_fn(|i| (0..n).map(|j| inverse[j][i] * m[j] as f64).sum());
        let length = c[1..n].iter().map(|v| v * v).sum::<f64>().sqrt() * s;
        if length > 1e-9 && length <= cycles && c[0].abs() <= hidden {
            out.push((length, c));
        }
        for j in 0..n {
            if m[j] < bound[j] {
                m[j] += 1;
                continue 'odometer;
            }
            m[j] = -bound[j];
        }
        break;
    }
    out
}

#[test]
fn no_interval_window_or_law_of_this_kind_removes_the_sheets() {
    fn one<const D: usize>(want: [f64; 2]) {
        // Minkowski: some dual wave has hidden frequency at most 1/4
        // within (2^D / (V_D / 4))^(1/D) cycles per spacing.
        let reach = (4. * 2_f64.powi(D as i32) / VOLUME[D - 1]).powf(1. / D as f64);
        assert!(!waves::<D>(0.25, reach).is_empty());
        let (cycles, c) = waves::<D>(1., 1.25)
            .into_iter()
            .max_by(|a, b| sinc2(a.1[0]).total_cmp(&sinc2(b.1[0])))
            .unwrap();
        assert!((cycles - want[0]).abs() <= 0.0005 && (sinc2(c[0]) - want[1]).abs() <= 0.0005);
        // The squared mean amplitude of the 4,096 nearest dots on the wave.
        let f = frame::<D>();
        let dots = cover::<D>(4096).unwrap();
        let (mut re, mut im) = (0., 0.);
        for dot in &dots {
            let r = unzoomed::<D>(&f, dot.coefficients);
            let phase: f64 = (1..=D).map(|i| c[i] * r[i]).sum();
            re += (core::f64::consts::TAU * phase).cos();
            im += (core::f64::consts::TAU * phase).sin();
        }
        let measured = (re * re + im * im) / (dots.len() * dots.len()) as f64;
        assert!((measured - sinc2(c[0])).abs() <= 0.002, "{measured}");
    }
    one::<1>([1.000, 0.493]);
    one::<2>([1.159, 0.720]);
    one::<3>([1.178, 0.882]);
}

fn interior_holes(count: u32) {
    fn one<const D: usize>(count: u32, want: f64) {
        let f = frame::<D>();
        let dots = cover::<D>(count).unwrap();
        let s = (VOLUME[D - 1] / f64::from(count)).powf(1. / D as f64);
        // The picture's zoom is within 1e-4 of the bulk-density radius, so
        // its spacings and bulk-density spacings agree to that ratio.
        let bulk = (f64::from(count) * f.det / VOLUME[D - 1]).powf(1. / D as f64);
        let last = unzoomed::<D>(&f, dots[dots.len() - 1].coefficients);
        let far = last[1..=D].iter().map(|v| v * v).sum::<f64>().sqrt();
        assert!(far.max(bulk) / bulk < 1.0001);
        let mut points: std::vec::Vec<Point> = dots
            .iter()
            .map(|d| core::array::from_fn(|i| if i < D { d.place[i] } else { 0. }))
            .collect();
        let (lo, hi) = ball_hole(&mut points, 0.002 * s, D, 1. - 4. * s);
        assert!(
            lo / s > want - 0.0005 && hi / s < want + 0.0025,
            "D={D} {}",
            lo / s
        );
    }
    one::<1>(count, 0.5854);
    one::<2>(count, 0.7607);
    one::<3>(count, 0.8961);
}

#[test]
fn the_largest_hole_four_spacings_inside() {
    // This smaller cover resolves the same three windows and bulk zoom.
    interior_holes(896);
}

#[test]
#[ignore = "published count: cargo test --release --features experimental --lib the_largest_hole_four_spacings_inside_at_32768 -- --ignored"]
fn the_largest_hole_four_spacings_inside_at_32768() {
    interior_holes(32768);
}
