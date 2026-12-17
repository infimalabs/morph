//! Finite signed and folded readings on the golden disk's short Delaunay edges.
use morph::cover;
use morph::turn::{golden, plastic};
use std::{
    collections::BTreeSet,
    f64::consts::{PI, TAU},
};
#[path = "phase/words.rs"]
mod words;
use words::word;
type Point = [f64; 2];
fn sub(a: Point, b: Point) -> Point {
    [a[0] - b[0], a[1] - b[1]]
}
fn dot(a: Point, b: Point) -> f64 {
    a[0] * b[0] + a[1] * b[1]
}

// All possible empty-circle centres are on the bisector, parametrized by
// midpoint+t*(-dy,dx). Each other point cuts an interval out of that line.
fn empty_circle(i: usize, j: usize, neighbours: &[usize], points: &[Point]) -> Option<f64> {
    let d = sub(points[j], points[i]);
    let (mut low, mut high) = (f64::NEG_INFINITY, f64::INFINITY);
    for &k in neighbours {
        if k == i || k == j {
            continue;
        }
        let v = sub(points[k], points[i]);
        let a = 2.0 * (d[0] * v[1] - d[1] * v[0]);
        let b = dot(v, v) - dot(v, d);
        if a > 0.0 {
            high = high.min(b / a);
        } else if a < 0.0 {
            low = low.max(b / a);
        } else if b < 0.0 {
            return None;
        }
        if low > high {
            return None;
        }
    }
    let t = 0.0_f64.clamp(low, high);
    Some((dot(d, d) * (1.0 + 4.0 * t * t)).sqrt()) // diameter of the smallest candidate
}

fn edges(points: &[Point], cut: f64) -> Vec<(usize, usize)> {
    let mut by_x: Vec<_> = (0..points.len()).collect();
    by_x.sort_unstable_by(|&i, &j| points[i][0].total_cmp(&points[j][0]));
    let mut local = Vec::new();
    let mut edges = Vec::new();
    for (i, &p) in points.iter().enumerate() {
        let scope = 2.0 * cut;
        let lo = by_x.partition_point(|&k| points[k][0] < p[0] - scope);
        let hi = by_x.partition_point(|&k| points[k][0] <= p[0] + scope);
        local.clear();
        local.extend(by_x[lo..hi].iter().copied().filter(|&k| {
            let v = sub(p, points[k]);
            dot(v, v) <= scope * scope
        }));
        for &j in &local {
            let d = sub(p, points[j]);
            if j <= i || dot(d, d) >= cut * cut {
                continue;
            }
            if let Some(diameter) = empty_circle(i, j, &local, points) {
                // Anything outside scope cannot enter this circle if its
                // diameter fits. At the hull, fall back to all sites.
                if diameter <= scope || empty_circle(i, j, &by_x, points).is_some() {
                    edges.push((i, j));
                }
            }
        }
    }
    edges
}

fn signed(x: f64) -> f64 {
    x - x.round_ties_even()
}
fn corr(edges: &[(usize, usize)], width: &[f64], select: impl Fn(usize, usize) -> bool) -> f64 {
    let (mut n, mut x, mut y, mut xx, mut yy, mut xy) = (0., 0., 0., 0., 0., 0.);
    for &(i, j) in edges {
        if select(i, j) {
            let (a, b) = (width[i], width[j]);
            n += 1.;
            x += a;
            y += b;
            xx += a * a;
            yy += b * b;
            xy += a * b;
        }
    }
    (n * xy - x * y) / ((n * xx - x * x) * (n * yy - y * y)).sqrt()
}
fn near(x: f64, y: f64, tol: f64) {
    assert!((x - y).abs() <= tol, "{x} vs {y}");
}

#[test]
fn neighbour_width_correlations_on_the_golden_disk() {
    const N: usize = 20_000;
    let points: Vec<_> = (0..N)
        .map(|i| {
            let [t, s] = cover::golden(i as u64, N as u64);
            let (sin, cos) = (TAU * t).sin_cos();
            [s.sqrt() * cos, s.sqrt() * sin]
        })
        .collect();
    let radii: Vec<_> = points.iter().map(|&p| dot(p, p).sqrt()).collect();
    let edges = edges(&points, 1.6 * (PI / N as f64).sqrt());
    assert_eq!(edges.len(), 59620);
    let rim = |i: usize, j: usize| radii[i] + radii[j] >= 1.8;
    let phi = (1. + 5_f64.sqrt()) / 2.;
    let rho = 1. + word(1, false) as f64 * 2_f64.powi(-64);
    let rate = 1. / phi - 1. / rho;
    let beat: Vec<_> = (0..N).map(|i| 2. * signed(i as f64 * rate).abs()).collect();
    let control: Vec<_> = (0..N)
        .map(|i| 2. * signed(i as f64 / 5_f64.sqrt()).abs())
        .collect();
    let all = |_: usize, _: usize| true;
    near(corr(&edges, &beat, all), -0.11, 0.005);
    near(corr(&edges, &beat, rim), -0.35, 0.005);
    near(corr(&edges, &control, all), -0.28, 0.005);
    let mut signs = [false; 2];
    for &(i, j) in &edges {
        let step = signed(signed(j as f64 * rate) - signed(i as f64 * rate));
        near(step, signed((j - i) as f64 * rate), 1e-12);
        near(-step, signed((i as f64 - j as f64) * rate), 1e-12);
        signs[usize::from(step > 0.)] = true;
    }
    assert_eq!(signs, [true; 2]);
    fibonacci_edges(&edges, &beat, &control, -1. / phi, rho, rate);
    partner_edges(N, &edges, rim);
}

fn fibonacci_edges(
    edges: &[(usize, usize)],
    beat: &[f64],
    control: &[f64],
    psi: f64,
    rho: f64,
    rate: f64,
) {
    let (mut prev, mut g, mut lp, mut luc) = (0, 1, 2, 1);
    for k in 1..=15 {
        assert_eq!(luc % 5, [2, 1, 3, 4][k % 4]);
        if let Some((_, expected)) = [
            (34, -0.55),
            (55, -0.98),
            (89, 0.41),
            (144, -0.26),
            (233, 0.73),
            (377, -0.83),
            (610, -0.99),
        ]
        .into_iter()
        .find(|&(gap, _)| gap == g)
        {
            let subset = |i: usize, j: usize| j - i == g;
            let step = signed(((luc % 5) as f64 - 2. * psi.powi(k as i32)) / 5.).abs();
            near(
                signed(g as f64 * rate),
                signed(-psi.powi(k as i32) - g as f64 / rho),
                2e-13,
            );
            near(corr(edges, beat, subset), expected, 0.015);
            let actual = corr(edges, control, subset);
            near(actual, 1. - 24. * step.powi(2) + 32. * step.powi(3), 0.01);
            if g == 55 {
                near(actual, -0.804, 0.0005);
            }
            if g == 233 {
                near(actual, 0.291487, 0.0000005);
            }
        }
        (prev, g) = (g, prev + g);
        (lp, luc) = (luc, lp + luc);
    }
}

fn partner_edges(n: usize, edges: &[(usize, usize)], rim: impl Fn(usize, usize) -> bool) {
    let all = |_: usize, _: usize| true;
    assert_eq!(word(2, false), golden(1));
    assert_eq!(word(2, true), golden(1));
    assert_eq!(word(1, true), plastic(1).0);
    let mut classes = BTreeSet::new();
    for q in -2..=2 {
        for inv in [false, true] {
            for reversed in [false, true] {
                let partner = word(q, inv);
                let d = if reversed {
                    golden(1).wrapping_add(partner)
                } else {
                    golden(1).wrapping_sub(partner)
                };
                if !classes.insert(d.min(d.wrapping_neg())) || d == 0 {
                    continue;
                }
                let w: Vec<_> = (0..n)
                    .map(|i| {
                        let x = (i as u64).wrapping_mul(d);
                        x.min(x.wrapping_neg()) as f64 * 2_f64.powi(-63)
                    })
                    .collect();
                let values = [
                    corr(edges, &w, all),
                    corr(edges, &w, &rim),
                    corr(edges, &w, |i, j| j - i == 55),
                    corr(edges, &w, |i, j| j - i == 233),
                    corr(edges, &w, |i, j| j - i == 377),
                ];
                assert!(values.iter().all(|x| x.is_finite()));
                std::println!("{q} inverse {inv} reversed {reversed}: {values:.4?}");
                if !reversed {
                    let expected = match (q, inv) {
                        (-2, true) => Some([-0.277, -0.332]),
                        (-2, false) => Some([-0.132, -0.199]),
                        (-1, true) => Some([-0.315, -0.317]),
                        (-1, false) => Some([0.260, 0.410]),
                        _ => None,
                    };
                    if let Some(want) = expected {
                        near(values[0], want[0], 0.0005);
                        near(values[1], want[1], 0.0005);
                    }
                    if q == 1 && inv {
                        for (v, r) in values
                            .into_iter()
                            .zip([-0.1103, -0.3456, -0.9839, 0.7295, -0.8287])
                        {
                            near(v, r, 0.0001);
                        }
                    }
                }
            }
        }
    }
    assert_eq!(classes.len(), 15);
}
