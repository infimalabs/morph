//! Which close neighbours of a pair of turns survive a change of chart?

use super::super::super::{
    Cover, Point, ball, ball_radii, cross, deal, dot, faces, folds, spacing,
};
use super::super::{FOURTEEN, PLASTIC, SEVEN, basis, reduced, shorten, square, steps, stretched};
use super::{Complex, POWERS, SWAPPED, along, axes, crossings, floor, shares, turns};
use core::{array::from_fn, f64::consts::PI};
use std::{println, vec::Vec};

mod joined;

#[derive(Clone, Copy, Debug)]
enum Layout {
    Axis,
    Fold,
    Patch,
    Band,
    Joined,
}

impl Layout {
    /// The outer edges of the folded square, or all twelve cube seams
    /// (including continued ones), through all radii.
    fn at_join(self, point: Point, spacing: f64) -> bool {
        match self {
            Self::Axis => false,
            Self::Fold => folds::fold_distance_squared(point) <= spacing * spacing,
            Self::Patch | Self::Band | Self::Joined => {
                let mut axes = point.map(f64::abs);
                axes.sort_by(f64::total_cmp);
                (axes[2] - axes[1]).powi(2) <= 2. * spacing * spacing
            }
        }
    }
}

/// Both angular derivatives in space, including their relative angle.
/// The two grid sizes keep the centres off face cuts and triangle edges.
fn tangent(place: fn(Point) -> Point, u: f64, v: f64) -> [Point; 3] {
    let h = 1e-6;
    let chord = |du, dv| {
        let a = place([u - du, v - dv, 1.]);
        let b = place([u + du, v + dv, 1.]);
        from_fn(|k| (b[k] - a[k]) / (2. * h))
    };
    let du = chord(h, 0.);
    let dv = chord(0., h);
    let ray = place([u, v, 1.]);
    let area = dot(cross(du, dv), ray).abs();
    assert!((area - 4. * PI).abs() < 1e-5, "{u} {v}: {area}");
    [du, dv, ray]
}

/// Equal volume per sample. A step (a,b,c) maps to the sum of a tangent
/// vector scaled by radius and a radial vector scaled by dR/d(volume).
fn model(place: fn(Point) -> Point, basis: [Point; 3], limit: f64) -> f64 {
    let radii: [f64; 160] = from_fn(|i| ((i as f64 + 0.5) / 160.).cbrt());
    let mut crowded = 0;
    for i in 0..48 {
        for j in 0..36 {
            let u = (f64::from(i) + 0.5) / 48.;
            let v = (f64::from(j) + 0.5) / 36.;
            let [du, dv, ray] = tangent(place, u, v);
            let angular: [Point; 3] = basis.map(|[a, b, _]| from_fn(|k| a * du[k] + b * dv[k]));
            for &radius in &radii {
                let dr = 1. / (3. * radius * radius);
                let local = from_fn(|m| {
                    let radial = basis[m][2] * dr;
                    from_fn(|k| radius * angular[m][k] + radial * ray[k])
                });
                crowded += usize::from(reduced(local)[0] < limit);
            }
        }
    }
    crowded as f64 / (48 * 36 * radii.len()) as f64
}

/// Sample the chart's stretch ratio after dividing the second column by
/// the ratio of crossing lengths, and the pair's residual squeeze. Return
/// both sample maxima and the fraction meeting the angular floor, before
/// the order correction. The equal-area grid avoids cuts.
fn squeezes(place: fn(Point) -> Point, law: [i64; 3], [theta, eta]: [Complex; 2]) -> [f64; 3] {
    let ratio = (along(theta, theta) / along(eta, eta)).sqrt();
    let (mut chart, mut pair, mut held) = (1f64, 1f64, 0u32);
    for i in 0..240 {
        for j in 0..180 {
            let u = (f64::from(i) + 0.5) / 240.;
            let v = (f64::from(j) + 0.5) / 180.;
            let [du, dv, _] = tangent(place, u, v);
            // The two derivatives in a frame of the tangent plane whose
            // first axis lies along the first of them.
            let first = dot(du, du).sqrt();
            let lean = dot(du, dv) / first;
            let rise = (dot(dv, dv) - lean * lean).sqrt();
            let (long, short) = axes([first, lean / ratio], [0., rise / ratio]);
            chart = chart.max(long / short);
            let (long, short) = axes(
                from_fn(|k| first * theta[k] + lean * eta[k]),
                eta.map(|part| rise * part),
            );
            pair = pair.max(long / short);
            held += u32::from(floor(law) / (long / short).cbrt() >= 0.75);
        }
    }
    [chart, pair, f64::from(held) / (240. * 180.)]
}

/// The grid tests the angular prediction, not a bound between samples or
/// on finite chords. The bound on a face uses the analytic derivative.
#[test]
fn only_plastics_exchanged_turns_hold_every_sample_on_the_six_faces() {
    let fold = folds::folded as fn(Point) -> Point;
    for (name, place, pair, expected) in [
        ("fold", fold, SWAPPED, [3.3569, 3.8564, 0.7417]),
        ("fold", fold, POWERS, [3.3792, 3.8838, 0.7417]),
        ("patch", faces::patch, SWAPPED, [1.7383, 1.8954, 1.]),
        ("patch", faces::patch, POWERS, [3.0431, 3.1233, 0.6911]),
        ("band", faces::band, SWAPPED, [3.0920, 3.1732, 0.6722]),
        ("band", faces::band, POWERS, [5.4230, 5.5290, 0.3698]),
    ] {
        let read = squeezes(place, PLASTIC, crossings(PLASTIC, pair));
        for k in 0..3 {
            assert!(
                (read[k] - expected[k]).abs() < 5e-4,
                "{name} {pair:?} {read:?}"
            );
        }
    }
}

struct Region {
    dots: usize,
    crowded: usize,
    pair: f64,
    hole: f64,
}

impl Region {
    fn empty() -> Self {
        Self {
            dots: 0,
            crowded: 0,
            pair: f64::INFINITY,
            hole: 0.,
        }
    }

    fn add(&mut self, near: f64, radius: f64) {
        self.dots += 1;
        self.crowded += usize::from(near < 0.75);
        self.pair = self.pair.min(near);
        self.hole = self.hole.max(radius);
    }
}

/// Each site competes with the entire ball, including across the band edges.
fn measure(name: &str, layout: Layout, dots: &[Point], points: Vec<Point>, prediction: f64) {
    let n = points.len();
    let s = spacing(n);
    let radii = ball_radii(&points).expect("finite places");
    // Each region needs its own shortest distance, not just the crowded marks.
    let cover = Cover::unbanded(points, s);
    let mut all = Region::empty();
    let mut caps = Region::empty();
    let mut away = Region::empty();
    let mut both = 0;
    let mut links = [0_usize; 3];
    for (i, radius) in radii.into_iter().enumerate() {
        let p = cover.points[i];
        let cap = p[1].powi(2) > 0.81 * dot(p, p);
        let join = layout.at_join(p, s);
        let (other, near) = cover.nearest(i).expect("neighbour within three spacings");
        if matches!(layout, Layout::Joined) && near < 0.75 {
            links[joined::link(dots[i], dots[other])] += 1;
        }
        all.add(near, radius / s);
        if cap {
            caps.add(near, radius / s);
        }
        if !join {
            away.add(near, radius / s);
        } else if cap && near < 0.75 {
            both += 1;
        }
    }
    if matches!(layout, Layout::Joined) {
        println!("{n} crowded by nearest face [same, continued, cut]: {links:?}");
    }
    println!(
        "{n} {name} {layout:?} | {:.3} {:.3} {} {:.4} {:.4} | {} {} {:.4} {:.4} | {} {} {} {:.4} {:.4}",
        100. * prediction,
        100. * all.crowded as f64 / n as f64,
        all.crowded,
        all.pair,
        all.hole,
        caps.dots,
        caps.crowded,
        caps.pair,
        caps.hole,
        n - away.dots,
        all.crowded - away.crowded,
        both,
        away.pair,
        away.hole,
    );
}

fn compare(name: &str, source: impl Fn(u64) -> (Vec<Point>, [Point; 3])) {
    for count in [100_000, 256_000, 1_048_576] {
        let (dots, lattice) = source(count);
        let basis = shorten(lattice);
        let room = dot(cross(basis[0], basis[1]), basis[2]).abs();
        assert!((room * count as f64 - 1.).abs() < 1e-9);
        let prediction = stretched(basis, count);
        measure(name, Layout::Axis, &dots, ball(&dots), prediction);
        for (layout, place) in [
            (Layout::Fold, folds::folded as fn(Point) -> Point),
            (Layout::Patch, faces::patch),
            (Layout::Band, faces::band),
        ] {
            let prediction = model(place, basis, 0.75 * spacing(dots.len()));
            let points = dots.iter().copied().map(place).collect();
            measure(name, layout, &dots, points, prediction);
        }
    }
}

#[test]
#[ignore = "ball survey through four charts"]
fn heptagon_pair() {
    let pair = [[0, 1], [1, -4]];
    compare("pair", |n| {
        (shares(SEVEN, pair, n), basis(turns(SEVEN, pair), n))
    });
}

#[test]
#[ignore = "ball survey through four charts"]
fn plastic() {
    compare("plastic", |n| {
        (deal(Some(PLASTIC), n), basis(steps(PLASTIC), n))
    });
}

#[test]
#[ignore = "ball survey through four charts"]
fn plastic_exchanged() {
    compare("exchange", |n| {
        (
            shares(PLASTIC, SWAPPED, n),
            basis(turns(PLASTIC, SWAPPED), n),
        )
    });
}

#[test]
#[ignore = "ball survey through four charts"]
fn crystal() {
    compare("crystal", |n| (deal(None, n), square(n as f64)));
}

#[test]
#[ignore = "ball survey through four charts"]
fn seven() {
    compare("seven", |n| (deal(Some(SEVEN), n), basis(steps(SEVEN), n)));
}

#[test]
#[ignore = "ball survey through four charts"]
fn fourteen() {
    compare("fourteen", |n| {
        (deal(Some(FOURTEEN), n), basis(steps(FOURTEEN), n))
    });
}
