//! Enclose the continuous placement, not just the points on a grid. Each
//! cell represents an interval of progress, longitude and meridional share.
//! The relay only reparametrizes longitude; the third share ranges over a
//! segment along the cap normal. Neither inverse needs to be enclosed.

use super::{Route, union};
use crate::experimental::bend::{Chart, DISK, Form, PI, bow, sinc};
use core::ops::{Add, Mul, Sub};
use std::sync::OnceLock;

/// How to cut a range for a closer look: not at all, into its two ends,
/// or into its two halves.
#[derive(Clone, Copy)]
enum Cut {
    Whole,
    Ends,
    Halves,
}

#[derive(Clone, Copy)]
struct Range(f64, f64);

impl Range {
    fn span(a: f64, b: f64) -> Self {
        Self(a.min(b), a.max(b))
    }
    fn times(self, c: f64) -> Self {
        self * Self(c, c)
    }
    fn intersect(self, b: Self) -> Self {
        Self(self.0.max(b.0), self.1.min(b.1))
    }
    fn reciprocal(self) -> Self {
        Self(1. / self.1, 1. / self.0)
    }
    fn sqrt(self) -> Self {
        Self(self.0.max(0.).sqrt(), self.1.max(0.).sqrt())
    }
    // A derivative bound encloses the function on the entire interval.
    fn image(self, f: fn(f64) -> f64, slope: f64) -> Self {
        let center = f(self.0.midpoint(self.1));
        let radius = slope * (self.1 - self.0) / 2.;
        Self(center - radius, center + radius)
    }
    fn trig(self, f: fn(f64) -> f64, slope: f64) -> Self {
        let Self(a, b) = self.image(f, slope);
        Self(a.max(-1.), b.min(1.))
    }
    fn parts(self, cut: Cut) -> impl Iterator<Item = Self> + Clone {
        let middle = self.0.midpoint(self.1);
        let (parts, count) = match cut {
            Cut::Whole => ([self, self], 1),
            Cut::Ends => ([Self(self.0, self.0), Self(self.1, self.1)], 2),
            Cut::Halves => ([Self(self.0, middle), Self(middle, self.1)], 2),
        };
        parts.into_iter().take(count)
    }
}

const ONE: Range = Range(1., 1.);
impl Add for Range {
    type Output = Self;
    fn add(self, b: Self) -> Self {
        Self(self.0 + b.0, self.1 + b.1)
    }
}
impl Sub for Range {
    type Output = Self;
    fn sub(self, b: Self) -> Self {
        Self(self.0 - b.1, self.1 - b.0)
    }
}
impl Mul for Range {
    type Output = Self;
    fn mul(self, b: Self) -> Self {
        let p = self.0 * b.0;
        let q = self.0 * b.1;
        let r = self.1 * b.0;
        let s = self.1 * b.1;
        Self(p.min(q).min(r).min(s), p.max(q).max(r).max(s))
    }
}

// Bend an arc coordinate x carrying a normal offset h. sinc(x) is the
// integral of cos(tx) for 0 <= t <= 1, so |sinc'| <= 1/2. Similarly bow(x)
// is the integral of (1-t)sin(tx), with |bow'| <= 1/6.
fn arc(x: Range, h: Range, curvature: Range) -> (Range, Range) {
    if curvature.1 == 0. {
        return (x, h);
    }
    let a = x * curvature;
    let half = a.times(0.5);
    let sin = a.trig(f64::sin, 1.);
    let cos = a.trig(f64::cos, 1.);
    let across = x * a.trig(sinc, 0.5) - h * sin;
    let up = x * half.trig(f64::sin, 1.) * half.trig(sinc, 0.5) + h * cos;
    if curvature.0 == 0. {
        (across, up)
    } else {
        let r = curvature.reciprocal();
        let arm = r - h;
        (across.intersect(arm * sin), up.intersect(r - arm * cos))
    }
}

/// A stretch of progress in which no leg starts or stops, with a range of
/// the longitude, of the meridional share and of the depth, each as a share
/// of its own run.
#[derive(Clone, Copy)]
struct Cell {
    progress: Range,
    across: Range,
    meridian: Range,
    layer: Range,
}

impl Cell {
    /// Halve the progress and the longitude, and cut the meridian and the
    /// depth as told.
    fn split(self, tall: Cut, deep: Cut, cells: &mut std::vec::Vec<Self>) {
        for progress in self.progress.parts(Cut::Halves) {
            for across in self.across.parts(Cut::Halves) {
                for meridian in self.meridian.parts(tall) {
                    cells.extend(self.layer.parts(deep).map(|layer| Self {
                        progress,
                        across,
                        meridian,
                        layer,
                    }));
                }
            }
        }
    }
    /// The one point halfway along each of its ranges.
    fn middle(self) -> Self {
        let middle = |range: Range| Range(range.0.midpoint(range.1), range.0.midpoint(range.1));
        Self {
            progress: middle(self.progress),
            across: middle(self.across),
            meridian: middle(self.meridian),
            layer: middle(self.layer),
        }
    }
}

/// Where every placement of a cell lies on each axis, and how to cut its
/// meridian and its depth.
fn enclose(route: &Route, cell: Cell) -> ([Range; 3], Cut, Cut) {
    let a = route.together(cell.progress.0).unwrap();
    let b = route.together(cell.progress.1).unwrap();
    // On a compatible sweep the ratio itself is affine and leaves zero.
    // Between staggered starts/stops it is a monotone quotient of affine
    // motions; the cap is still zero when the fan starts.
    let motion = |f: fn(Form) -> f64| Range::span(f(a), f(b));
    let fan = motion(|f| f.fan);
    let cap = motion(|f| f.cap);
    let cap_per_fan = motion(|f| if f.fan == 0. { 0. } else { f.cap / f.fan });
    let reach = (cap_per_fan * cap_per_fan).times(0.25 / PI);
    let k = fan.times(PI);
    let inner = ONE - fan;
    let outer = (k.times(4.) + inner * inner).sqrt();
    let sum = outer + inner;
    let inv_sum = Range(1. / sum.1, 1. / sum.0);
    let centroid = if fan.0 == fan.1 && (fan.0 == 0. || fan.0 == 1.) {
        Range(0., 0.)
    } else {
        let square = outer * sum + inner * inner;
        ((outer.times(2.) + inner).times(4.) * inv_sum - square.times(2.) * k.image(bow, 1. / 6.))
            * inv_sum.times(1. / 3.)
            - inner
    };
    let rim = inner * inner * reach;
    let edge = (ONE - rim).sqrt();
    let curve = cap.times(2. / DISK);
    let slab = motion(|f| f.slab);
    let depth = Range(-slab.1, slab.1 + motion(|f| f.fill).1 * DISK / 2.);
    let roll = motion(|f| f.roll).times(PI);
    let wind = motion(|f| f.ring).times(PI);
    let axis = roll.image(bow, 1. / 6.);
    let height = motion(|f| f.height);
    let second = ONE.times(0.5) + height * (cell.meridian - ONE.times(0.5));
    let radius = (k * second.times(4.) + inner * inner).sqrt();
    // Meridional advance grows with the share and shrinks with
    // either k or the inner radius. Rationalization also covers k=0.
    let advance = |s: f64, k: f64, i: f64| {
        if s == 0. {
            0.
        } else {
            4. * s / ((4. * k * s + i * i).sqrt() + i)
        }
    };
    let out = Range(
        advance(second.0, k.1, inner.1),
        advance(second.1, k.0, inner.0),
    );
    let cosine = (ONE - (radius * radius) * reach).sqrt();
    let denom = edge + cosine;
    let chord = out * edge + (inner * second * reach).times(4.) * Range(1. / denom.1, 1. / denom.0);
    let turn = cosine * edge + radius * inner * reach;
    // Odd in the first coordinate, even in the other two.
    let across = cell.across;
    let angle = k * across;
    let half = angle.times(0.5);
    let h = half.trig(sinc, 0.5);
    let swing = radius * across * cosine;
    let x = swing * angle.trig(sinc, 0.5);
    let y = cap.times(1. / DISK) * (chord * chord + swing * edge * inner * across * h * h);
    let z = chord * turn - inner - (ONE - rim.times(2.)) * swing * half.trig(f64::sin, 1.) * h;
    // In the tilted cap's meridian frame the two coordinates are its
    // parallel radius and its height above the foot. This equivalent
    // enclosure avoids subtracting two wide intervals on the far side of a
    // nearly closed fan, and reads the first coordinate off one sine.
    let (x, y, z) = if k.0 > 0. {
        let parallel = radius * cosine * k.reciprocal();
        let delta = parallel * angle.trig(f64::cos, 1.) - inner * edge * k.reciprocal();
        let lift = cap_per_fan * second.times(4. / (PI * DISK));
        let sin = inner * reach.sqrt() * edge.times(2.);
        let cos = ONE - rim.times(2.);
        (
            x.intersect(parallel * angle.trig(f64::sin, 1.)),
            y.intersect(lift * cos - delta * sin),
            z.intersect(delta * cos + lift * sin - inner),
        )
    } else {
        (x, y, z)
    };
    // Offset along (-curve*x, 1-curve*y, -curve*(z+inner)).
    let d = Range(depth.0, depth.0) + cell.layer.times(depth.1 - depth.0);
    let radial = ONE - d * curve;
    let px = x * radial;
    let py = (y * radial + d).intersect(y + d * (ONE - curve * y));
    let pz = z * radial - d * curve * inner - centroid;
    let (x, y) = arc(px, py, roll);
    let (z, y) = if wind.1 == 0. {
        (pz, y)
    } else {
        let (z, relative) = arc(pz, y - axis, wind);
        (z, relative + axis)
    };
    let tall = if height.1 > 0. {
        Cut::Halves
    } else {
        Cut::Whole
    };
    // With no cap, or with neither roll nor ring, every coordinate is
    // affine in the depth, so it is furthest at one end of the depth.
    let deep = if depth.0 == depth.1 || cell.layer.0 == cell.layer.1 {
        Cut::Whole
    } else if curve.1 == 0. || (roll.1 == 0. && wind.1 == 0.) {
        Cut::Ends
    } else {
        Cut::Halves
    };
    ([x, y, z], tall, deep)
}

/// A face may stand off the furthest placement by this share of the
/// longest side before its cells are halved again.
const SLACK: f64 = 0.01;
/// How many times a cell is halved at most.
const HALVINGS: usize = 8;
/// How many cells one route encloses at most.
const CELLS: usize = 1 << 16;

/// Enclose the route's cells, halving those that would hold a face off the
/// furthest placement found, until none would or the limits are met. Every
/// cell is kept in the box, however far it was halved.
fn sweep(route: &Route) -> [f64; 6] {
    let whole = Range(0., 1.);
    // The first cells run from one leg's start or stop to the next, so
    // each motion is affine on every cell, to the rounding of where its
    // turn falls, and on every part a cell is halved into.
    let mut ends: std::vec::Vec<f64> = [0., 1.].into_iter().chain(route.turns()).collect();
    ends.sort_by(f64::total_cmp);
    ends.dedup();
    let mut front: std::vec::Vec<Cell> = ends
        .windows(2)
        .map(|end| Cell {
            progress: Range(end[0], end[1]),
            across: whole,
            meridian: whole,
            layer: whole,
        })
        .collect();
    // Both charts are placements, so no face lies inside either's box.
    let mut reached = union(route.from().bounds(), route.to().bounds());
    let mut bounds = reached;
    let mut spent = 0;
    let outside = |faces: [f64; 6], reached: [f64; 6], slack: f64| {
        (0..3).any(|i| faces[i] < reached[i] - slack || faces[i + 3] > reached[i + 3] + slack)
    };
    for halving in 0..=HALVINGS {
        let held: std::vec::Vec<_> = front
            .iter()
            .map(|&cell| {
                let ([x, y, z], tall, deep) = enclose(route, cell);
                let w = x.0.abs().max(x.1.abs());
                ([-w, y.0, z.0, w, y.1, z.1], tall, deep)
            })
            .collect();
        spent += held.len();
        // The middle of a cell is a placement, reaching at least as far
        // as the near end of each range that encloses it.
        for (cell, &(faces, ..)) in front.iter().zip(&held) {
            if outside(faces, reached, 0.) {
                let ([x, y, z], ..) = enclose(route, cell.middle());
                let w = x.0.max(-x.1).max(0.);
                reached = union(reached, [-w, y.1, z.1, w, y.0, z.0]);
                spent += 1;
            }
        }
        let slack = SLACK
            * (0..3)
                .map(|i| reached[i + 3] - reached[i])
                .fold(0., f64::max);
        let mut next = std::vec::Vec::new();
        for (cell, (faces, tall, deep)) in front.iter().zip(held) {
            if outside(faces, reached, slack) && halving < HALVINGS && spent + next.len() < CELLS {
                cell.split(tall, deep, &mut next);
            } else {
                bounds = union(bounds, faces);
            }
        }
        front = next;
    }
    // Numerical guard on the final world-space faces; cell widths, not
    // this guard, account for the geometry between subdivision endpoints.
    core::array::from_fn(|i| bounds[i] + if i < 3 { -1e-10 } else { 1e-10 })
}

impl Route {
    /// A fixed world box containing all placements of [`Route::together`].
    /// Unlike [`Route::bounds`], multi-leg motions are enclosed jointly,
    /// and closely: cells of the motion are halved wherever a face would
    /// still stand more than a hundredth of the longest side beyond a
    /// placement. The enclosure of each ordered chart pair is computed
    /// only once, in a few milliseconds.
    #[must_use]
    pub fn together_bounds(&self) -> [f64; 6] {
        if self.legs().len() <= 1 {
            return self.bounds();
        }
        const N: usize = Chart::ALL.len();
        static BOXES: [[OnceLock<[f64; 6]>; N]; N] = [const { [const { OnceLock::new() }; N] }; N];
        *BOXES[self.from() as usize][self.to() as usize].get_or_init(|| sweep(self))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::experimental::bend::Bend;

    #[test]
    fn ordinary_frames_keep_the_unsplit_quotient() {
        let bits = |v: Option<([f64; 3], f64)>| v.map(|(p, s)| (p.map(f64::to_bits), s.to_bits()));
        for from in Chart::ALL {
            for to in Chart::ALL {
                for t in [0., 0.3, 0.7, 1.] {
                    let form = from.route(to).together(t).unwrap();
                    let frame = form.prepare().unwrap();
                    let mut before = frame;
                    before.reach = if before.dome == 0. {
                        0.
                    } else {
                        before.dome / (4. * PI * form.fan * form.fan)
                    };
                    before.rim = before.inner * before.inner * before.reach;
                    before.edge = (1. - before.rim).sqrt();
                    for u in [0., 0.2, 0.5, 0.8, 1.] {
                        for v in [0., 0.5, 1.] {
                            for w in [0., 0.5, 1.] {
                                let shares = [u, v, w];
                                assert_eq!(bits(frame.lay(&shares)), bits(before.lay(&shares)));
                            }
                        }
                    }
                }
            }
        }
    }

    /// A fan and cap grown together from the square by a subnormal or tiny
    /// amount keep the represented cap-to-fan ratio before squaring it.
    #[test]
    fn tiny_cap_keeps_the_represented_ratio_before_squaring() {
        for t in [
            f64::from_bits(1),
            f64::from_bits(2),
            1.571934987635847e-162,
            1e-155,
        ] {
            let form = Form::of(Chart::Square)
                .bent(Bend::Fan, t)
                .bent(Bend::Cap, t);
            let p = form.place(&[0.5, 1.]).unwrap();
            // At these scales inner=radius=1. The outer meridian advances
            // two units divided by the cap's half-angle cosine.
            let ratio = form.cap / form.fan;
            let limit = 2. / (1. - ratio.powi(2) / (4. * PI)).sqrt() - 1.;
            assert!((p[2] - limit).abs() < 2e-15, "{t:e}: {p:?}");
        }
    }

    /// The furthest any face stands beyond the grid's placements, in the
    /// grid's longest sides; every placement of the grid lies inside.
    fn compare(route: Route, steps: [usize; 4]) -> f64 {
        let bounds = route.together_bounds();
        let mut sampled = [f64::INFINITY; 6];
        sampled[3..].fill(f64::NEG_INFINITY);
        let [nt, nu, nv, nw] = steps;
        for t in 0..=nt {
            let frame = route
                .together(t as f64 / nt as f64)
                .unwrap()
                .prepare()
                .unwrap();
            let nv = if frame.reads() >= 2 { nv } else { 0 };
            let nw = if frame.reads() >= 3 { nw } else { 0 };
            for u in 0..=nu {
                for v in 0..=nv {
                    for w in 0..=nw {
                        let shares = [
                            u as f64 / nu as f64,
                            v as f64 / nv.max(1) as f64,
                            w as f64 / nw.max(1) as f64,
                        ];
                        let p = frame.lay(&shares).unwrap().0;
                        sampled = union(sampled, [p[0], p[1], p[2], p[0], p[1], p[2]]);
                    }
                }
            }
        }
        for i in 0..3 {
            assert!(
                bounds[i] <= sampled[i] + 1e-12 && bounds[i + 3] >= sampled[i + 3] - 1e-12,
                "{:?} -> {:?}: {sampled:?} outside {bounds:?}",
                route.from(),
                route.to()
            );
        }
        let side = (0..3)
            .map(|i| sampled[i + 3] - sampled[i])
            .fold(0., f64::max);
        (0..3)
            .map(|i| (sampled[i] - bounds[i]).max(bounds[i + 3] - sampled[i + 3]))
            .fold(0., f64::max)
            / side
    }

    #[test]
    fn simultaneous_torus_to_ball_holds_intermediate_layers() {
        assert!(compare(Chart::Torus.route(Chart::Ball), [8, 16, 8, 4]) < 0.1);
    }

    #[test]
    fn a_vanishing_fan_holds_the_first_nonzero_cap_square() {
        let route = Chart::Square.route(Chart::Sphere);
        let bounds = route.together_bounds();
        let tiny = f64::from_bits(1).sqrt();
        for t in [tiny / 2., tiny, 2. * tiny, 1e-100] {
            let frame = route.together(t).unwrap().prepare().unwrap();
            for u in [0., 0.5, 1.] {
                for v in [0., 0.5, 1.] {
                    let p = frame.lay(&[u, v]).unwrap().0;
                    assert!((0..3).all(|i| (bounds[i]..=bounds[i + 3]).contains(&p[i])));
                }
            }
        }
    }

    #[test]
    #[ignore = "fine four-dimensional replay; run in release"]
    fn every_together_box_holds_the_fine_grid() {
        let mut worst = (0., Chart::Line, Chart::Line);
        for from in Chart::ALL {
            for to in Chart::ALL {
                let excess = compare(from.route(to), [64, 64, 32, 16]);
                if excess > worst.0 {
                    worst = (excess, from, to);
                }
            }
        }
        std::println!("furthest face beyond the grid, in longest sides: {worst:?}");
        assert!(worst.0 < 0.02);
    }

    #[test]
    #[ignore = "times every enclosure; run in release"]
    fn the_slowest_together_box_takes_a_few_milliseconds() {
        let mut slowest = (0., Chart::Line, Chart::Line);
        for from in Chart::ALL {
            for to in Chart::ALL {
                let route = from.route(to);
                if route.legs().len() > 1 {
                    let start = std::time::Instant::now();
                    core::hint::black_box(sweep(&route));
                    let seconds = start.elapsed().as_secs_f64();
                    if seconds > slowest.0 {
                        slowest = (seconds, from, to);
                    }
                }
            }
        }
        std::println!("slowest enclosure, in seconds: {slowest:?}");
        assert!(slowest.0 < 0.05);
    }
}
