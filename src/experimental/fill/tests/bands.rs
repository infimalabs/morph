//! A ball cover read by height: for the whole ball, for the body with the
//! polar caps left out and for the caps, its closest pair, median nearest
//! neighbour, largest hole and sheet gap, in spacings.

use super::super::{ball_radii, closest_pair, crowded};
use crate::cover;
use crate::experimental::bend::Chart;
use core::f64::consts::PI;
use std::{collections::BTreeMap, println, vec, vec::Vec};

mod arcs;
mod climb;
mod directions;
mod exchange;
mod faces;
mod folds;
mod halves;
mod holes;
mod iso;
mod kept;
mod laws;
mod midpoints;
mod normals;
mod orbit;
mod sextic;
mod shape;
mod shears;
mod shifts;
mod spiral;
mod split;
mod stagger;
mod widen;

type Point = [f64; 3];

/// The places of `shares` in the unit ball, by [`Chart::Ball`].
pub(super) fn ball(shares: &[Point]) -> Vec<Point> {
    let place = |shares: &Point| Chart::Ball.place(shares).expect("three shares");
    let [x, center, z] = place(&[0., 0.5, 1.]);
    let rim = x.hypot(z);
    (shares.iter().map(place))
        .map(|[x, y, z]| [x / rim, (y - center) / rim, z / rim])
        .collect()
}

/// The side of a cube that holds one dot's share of the unit ball.
pub(super) fn spacing(count: usize) -> f64 {
    (4. * PI / 3. / count as f64).cbrt()
}

pub(super) fn crowded_count<const D: usize>(points: &[[f64; D]], reach: f64) -> usize {
    crowded(points, reach)
        .into_iter()
        .filter(|&mark| mark)
        .count()
}

/// Whether a dot lies in the body: within 0.9 of the radius of the
/// equator's plane, so that each polar cap holds a twentieth of the shares.
pub(super) fn body(shares: &Point) -> bool {
    (0.05..=0.95).contains(&shares[1])
}

pub(super) fn squared(p: Point, q: Point) -> f64 {
    (0..3).map(|k| (p[k] - q[k]).powi(2)).sum()
}

pub(super) fn dot(u: Point, v: Point) -> f64 {
    (0..3).map(|k| u[k] * v[k]).sum()
}

fn cross(u: Point, v: Point) -> Point {
    [
        u[1] * v[2] - u[2] * v[1],
        u[2] * v[0] - u[0] * v[2],
        u[0] * v[1] - u[1] * v[0],
    ]
}

fn median(mut values: Vec<f64>) -> f64 {
    values.sort_by(f64::total_cmp);
    values.get(values.len() / 2).copied().unwrap_or(f64::NAN)
}

struct Sheet {
    gap: f64,
    // Opposite waves give the same planes. Distinct shortest lines
    // give a gap but no unique normal.
    normal: Option<Point>,
    // The next distinct primitive line and its gap, unless tied.
    second: Option<(Point, f64)>,
}

/// The widest gap between neighbouring planes of the lattice that `steps`
/// make: the differences from one dot to the others near it, in spacings.
/// The three shortest steps that span it are its basis, and the gap is one
/// over the shortest whole combination of the dual basis. `None` where
/// those steps do not hold one dot to a cubic spacing within a quarter: the
/// dots make no lattice there. No lattice reads below `2^(-1/6)`, and a
/// cubic one reads 1.
/// Leaves `steps` in increasing length order even on a refused fit.
fn widest(steps: &mut [Point]) -> Option<Sheet> {
    steps.sort_by(|u, v| dot(*u, *u).total_cmp(&dot(*v, *v)));
    let first = *steps.first()?;
    let apart = |v: &&Point| {
        4. * dot(cross(first, **v), cross(first, **v)) >= dot(first, first) * dot(**v, **v)
    };
    let second = *steps.iter().find(apart)?;
    let across = cross(first, second);
    let third = *steps.iter().find(|v| dot(across, **v).abs() >= 0.5)?;
    let volume = dot(across, third);
    if (volume.abs() - 1.).abs() > 0.25 {
        return None;
    }
    let dual = [cross(second, third), cross(third, first), across];
    let whole = || -3_i32..=3;
    let mut best = [(f64::INFINITY, [0.; 3]); 3];
    for m in whole()
        .flat_map(|a| whole().flat_map(move |b| whole().map(move |c| [a, b, c])))
        .filter(|m| *m > [0; 3])
        // In this box 2 and 3 are the only possible common prime
        // factors. A harmonic of the first line is not a second family.
        .filter(|m| [2, 3].iter().all(|p| m.iter().any(|v| v % p != 0)))
    {
        let m = m.map(f64::from);
        let wave: Point = core::array::from_fn(|k| (0..3).map(|j| m[j] * dual[j][k]).sum());
        let square = dot(wave, wave);
        if square < best[2].0 {
            let at = best.partition_point(|&(d, _)| d < square);
            best[at..].rotate_right(1);
            best[at] = (square, wave);
        }
    }
    let [(shortest, normal), (next, runner), (third, _)] = best;
    let length = shortest.sqrt();
    Some(Sheet {
        gap: volume.abs() / length,
        normal: (next > shortest * (1. + 1e-12)).then(|| normal.map(|x| x / length)),
        second: (third > next * (1. + 1e-12)).then(|| {
            let length = next.sqrt();
            (runner.map(|x| x / length), volume.abs() / length)
        }),
    })
}

/// A cover in [-1, 1]³, in boxes three spacings across: every
/// dot within three spacings of another lies in its box or the 26 round it.
/// Unlike the library's crowded marks, a band reading also needs the
/// nearest dot's index and distance and the steps to nearby dots.
pub(super) struct Cover<'a> {
    shares: &'a [Point],
    points: Vec<Point>,
    spacing: f64,
    across: usize,
    start: Vec<usize>,
    boxed: Vec<usize>,
}

impl<'a> Cover<'a> {
    pub(super) fn new(shares: &'a [Point]) -> Self {
        Self::placed(shares, ball(shares), spacing(shares.len()))
    }

    fn cube(shares: &'a [Point]) -> Self {
        let points = shares
            .iter()
            .map(|p| Chart::Cube.place(p).expect("three shares"))
            .collect();
        Self::placed(shares, points, 2. / (shares.len() as f64).cbrt())
    }

    fn placed(shares: &'a [Point], points: Vec<Point>, spacing: f64) -> Self {
        Self {
            shares,
            ..Self::unbanded(points, spacing)
        }
    }

    /// Direct placements need no chart shares for whole-ball distances.
    fn unbanded(points: Vec<Point>, spacing: f64) -> Self {
        let n = points.len();
        let across = (2. / (3. * spacing)).ceil().max(1.) as usize;
        let mut cover = Self {
            shares: &[],
            points,
            spacing,
            across,
            start: vec![0; across.pow(3) + 1],
            boxed: vec![0; n],
        };
        for at in 0..n {
            let k = cover.home(cover.points[at]);
            cover.start[k + 1] += 1;
        }
        for k in 0..across.pow(3) {
            cover.start[k + 1] += cover.start[k];
        }
        let mut next = cover.start.clone();
        for at in 0..n {
            let k = cover.home(cover.points[at]);
            cover.boxed[next[k]] = at;
            next[k] += 1;
        }
        cover
    }

    fn along(&self, v: f64) -> usize {
        (((v + 1.) / (3. * self.spacing)) as usize).min(self.across - 1)
    }

    fn home(&self, p: Point) -> usize {
        p.iter().fold(0, |k, &v| k * self.across + self.along(v))
    }

    /// The other dots in the box of dot `at` and the boxes round it.
    fn round(&self, at: usize) -> impl Iterator<Item = usize> + '_ {
        self.around(self.points[at]).filter(move |&i| i != at)
    }

    fn around(&self, p: Point) -> impl Iterator<Item = usize> + '_ {
        let [x, y, z] = p.map(|v| {
            let k = self.along(v);
            k.saturating_sub(1)..(k + 2).min(self.across)
        });
        x.flat_map(move |i| {
            let z = z.clone();
            (y.clone()).flat_map(move |j| {
                z.clone()
                    .map(move |k| (i * self.across + j) * self.across + k)
            })
        })
        .flat_map(|k| self.boxed[self.start[k]..self.start[k + 1]].iter().copied())
    }

    /// The nearest other dot to dot `at` within three spacings: which, and
    /// how far in spacings.
    pub(super) fn nearest(&self, at: usize) -> Option<(usize, f64)> {
        self.round(at)
            .map(|other| (other, squared(self.points[at], self.points[other])))
            .min_by(|a, b| a.1.total_cmp(&b.1))
            .map(|(other, squared)| (other, squared.sqrt() / self.spacing))
            .filter(|found| found.1 <= 3.)
    }

    pub(super) fn nearest_pair(&self, at: usize) -> (Point, Point) {
        let (other, _) = self.nearest(at).expect("neighbour within three spacings");
        (self.points[at], self.points[other])
    }

    fn steps(&self, at: usize) -> impl Iterator<Item = Point> + '_ {
        let step = move |other: usize| -> Point {
            core::array::from_fn(|k| (self.points[other][k] - self.points[at][k]) / self.spacing)
        };
        self.round(at).map(step).filter(|v| dot(*v, *v) < 9.)
    }

    /// The sheet gap at dot `at` from the other dots within three spacings.
    pub(super) fn gap(&self, at: usize) -> Option<f64> {
        widest(&mut self.steps(at).collect::<Vec<_>>()).map(|sheet| sheet.gap)
    }

    /// The sheet gap of `band`: the median of [`Cover::gap`] over every
    /// k-th of its dots, so that about four thousand are read.
    pub(super) fn sheet(&self, band: &[usize]) -> f64 {
        let stride = (band.len() / 4000).max(1);
        median(
            band.iter()
                .step_by(stride)
                .filter_map(|&at| self.gap(at))
                .collect(),
        )
    }

    /// The whole ball, then the body, then the caps.
    pub(super) fn read(&self) -> [Reading; 3] {
        self.measure(|_, _| {})
    }

    fn measure(&self, link: impl FnMut(usize, usize)) -> [Reading; 3] {
        self.by_band(&self.distances(link))
    }

    fn distances(&self, mut link: impl FnMut(usize, usize)) -> Vec<f64> {
        (0..self.points.len())
            .map(|at| {
                self.nearest(at).map_or(f64::INFINITY, |(other, distance)| {
                    link(at, other);
                    distance
                })
            })
            .collect()
    }

    fn by_band(&self, near: &[f64]) -> [Reading; 3] {
        let radii = ball_radii(&self.points).expect("finite places");
        [None, Some(true), Some(false)].map(|part| {
            let band: Vec<usize> = (0..self.points.len())
                .filter(|&at| part.is_none_or(|inside| body(&self.shares[at]) == inside))
                .collect();
            self.summary(&band, near, &radii)
        })
    }

    /// Pair and hole over the whole ball, and crowded centres in the
    /// selected band. No median, sheet fit or array of distances needed.
    pub(super) fn extremes(&self, include: impl Fn(&Point) -> bool) -> (f64, f64, usize) {
        let mut pair = f64::INFINITY;
        let mut crowded = 0;
        for (i, p) in self.shares.iter().enumerate() {
            if let Some((_, distance)) = self.nearest(i) {
                pair = pair.min(distance);
                crowded += usize::from(distance < 0.75 && include(p));
            }
        }
        let hole = ball_radii(&self.points)
            .unwrap()
            .into_iter()
            .reduce(f64::max)
            .unwrap()
            / self.spacing;
        (pair, hole, crowded)
    }

    fn summary(&self, band: &[usize], near: &[f64], radii: &[f64]) -> Reading {
        let over = |values: &[f64], least: bool| {
            let pick = if least { f64::min } else { f64::max };
            band.iter()
                .map(|&at| values[at])
                .reduce(pick)
                .unwrap_or(f64::NAN)
        };
        Reading {
            dots: band.len(),
            pair: over(near, true),
            crowded: band.iter().filter(|&&at| near[at] < 0.75).count(),
            near: median(band.iter().map(|&at| near[at]).collect()),
            hole: over(radii, false) / self.spacing,
            sheet: self.sheet(band),
        }
    }
}

/// One band of a cover, in spacings.
#[derive(Clone, Copy, Debug)]
pub(super) struct Reading {
    pub dots: usize,
    /// The least distance from a dot of the band to any other dot.
    pub pair: f64,
    /// How many of the band's dots lie nearer than three quarters of a
    /// spacing to another dot.
    pub crowded: usize,
    /// The median of that distance over the band's dots.
    pub near: f64,
    /// The greatest cell radius among the band's dots.
    pub hole: f64,
    /// The band's sheet gap, by [`Cover::sheet`].
    pub sheet: f64,
}

/// [`Cover::read`] of `shares`.
pub(super) fn read(shares: &[Point]) -> [Reading; 3] {
    Cover::new(shares).read()
}

/// Prints the three bands of `shares` under `name`: dots, closest pair,
/// dots crowded, median neighbour, largest hole and sheet gap.
pub(super) fn show(name: &str, shares: &[Point]) {
    print_bands(name, read(shares));
}

fn print_bands(name: &str, readings: [Reading; 3]) {
    for (band, reading) in ["whole", "body", "caps"].into_iter().zip(readings) {
        let Reading {
            dots,
            pair,
            crowded,
            near,
            hole,
            sheet,
        } = reading;
        println!(
            "  {name:<21}{band:<6}{dots:>7} {pair:.3} {crowded:>6} {near:.3} {hole:.3} {sheet:.3}"
        );
    }
}

/// The shares of `count` dots: a law read by the powers of its rest, lowest
/// coefficient first, or the crystal at its rests.
fn deal(law: Option<[i64; 3]>, count: u64) -> Vec<Point> {
    let Some(law) = law else {
        return cover::crystal(count).collect();
    };
    let turns = cover::powers(law).expect("a rest above one");
    (0..count).map(|dot| turns.dot(dot, count)).collect()
}

const SUPERSILVER: [i64; 3] = [-1, 0, -2];
/// The crystal's law with every rest moved up by one: `x³ − 2x² − x + 1`.
const MOVED: [i64; 3] = [1, -1, -2];

#[test]
fn a_sheet_gap_is_the_widest_gap_between_lattice_planes() {
    let lattice = |sides: Point| -> Vec<Point> {
        let whole = || (-6..=6).map(f64::from);
        whole()
            .flat_map(|a| whole().flat_map(move |b| whole().map(move |c| [a, b, c])))
            .filter(|m| *m != [0.; 3])
            .map(|m| core::array::from_fn(|k| m[k] * sides[k]))
            .filter(|v| dot(*v, *v) < 9.)
            .collect()
    };
    let cube = widest(&mut lattice([1., 1., 1.])).unwrap();
    assert_eq!(cube.gap, 1.);
    assert_eq!(cube.normal, None);
    // Planes two spacings apart, each four times as crowded.
    let stretched = widest(&mut lattice([2., 0.5, 1.])).unwrap();
    assert_eq!(stretched.gap, 2.);
    assert_eq!(stretched.normal.unwrap().map(f64::abs), [1., 0., 0.]);
    let (second, gap) = stretched.second.unwrap();
    assert_eq!(second.map(f64::abs), [0., 0., 1.]);
    assert_eq!(gap, 1.);
    // Two dots' room to each dot is no cover's lattice.
    assert!(widest(&mut lattice([2., 1., 1.])).is_none());
}

#[test]
fn a_reading_splits_the_whole_ball_between_body_and_caps() {
    let shares = deal(Some(SUPERSILVER), 1024);
    let [whole, body, caps] = read(&shares);
    assert_eq!(whole.pair, closest_pair(&ball(&shares)) / spacing(1024));
    assert_eq!(body.dots + caps.dots, whole.dots);
    assert_eq!(body.pair.min(caps.pair), whole.pair);
    assert_eq!(body.hole.max(caps.hole), whole.hole);
}

/// Replay: supersilver beside the crystal, the crystal's law moved up by
/// one, plastic and supergolden on the still ball; then supersilver against
/// the moved crystal dot by dot; then supersilver and the crystal by radius.
/// `cargo test --release --features experimental --lib
/// supersilver_prints_beside_the_crystal -- --ignored --nocapture`
#[test]
#[ignore = "prints tables; judges nothing"]
fn supersilver_prints_beside_the_crystal() {
    let laws = [
        ("supersilver", Some(SUPERSILVER)),
        ("crystal", None),
        ("crystal moved up one", Some(MOVED)),
        ("plastic", Some([-1, -1, 0])),
        ("supergolden", Some([-1, 0, -1])),
    ];
    for count in [4096, 16384, 65536, 262_144] {
        println!(
            "{count} dots: band, dots, closest pair, dots crowded, median neighbour, largest hole, sheet gap"
        );
        for (name, law) in laws {
            show(name, &deal(law, count));
        }
    }

    let count = 262_144;
    let turns = |law: [i64; 3]| {
        let [first, second, _] = cover::powers(law).unwrap().dot(1, 1);
        [first, second]
    };
    println!(
        "turns: supersilver {:?}, crystal moved up one {:?}",
        turns(SUPERSILVER),
        turns(MOVED)
    );
    let [silver, moved] = [SUPERSILVER, MOVED].map(|law| ball(&deal(Some(law), count)));
    let apart = |dot: usize| squared(silver[dot], moved[dot]).sqrt() / spacing(silver.len());
    let first = |more: f64| (0..silver.len()).find(|&dot| apart(dot) > more);
    println!(
        "dot by dot they first part by more than half a spacing at dot {:?}, one at {:?}, two at {:?}",
        first(0.5),
        first(1.),
        first(2.)
    );

    for (name, law) in &laws[..2] {
        println!(
            "{name} at {count} dots, body by radius in spacings: dots, median neighbour, sheet gap, commonest index step to the nearest neighbour and its share of those read"
        );
        let shares = deal(*law, count);
        let cover = Cover::new(&shares);
        let mut rings = BTreeMap::<i32, Vec<usize>>::new();
        for at in (0..shares.len()).filter(|&at| body(&shares[at])) {
            let radius = dot(cover.points[at], cover.points[at]).sqrt() / cover.spacing;
            rings
                .entry((4. * radius.log2()).floor() as i32)
                .or_default()
                .push(at);
        }
        for (ring, band) in rings.range(8..) {
            let found: Vec<_> = band
                .iter()
                .filter_map(|&at| Some((at, cover.nearest(at)?)))
                .collect();
            let mut steps = BTreeMap::<usize, usize>::new();
            for (at, (other, _)) in &found {
                *steps.entry(at.abs_diff(*other)).or_default() += 1;
            }
            let (step, times) = steps.into_iter().max_by_key(|&(_, times)| times).unwrap();
            println!(
                "  {:>5.1}..{:<5.1}{:>7} {:.3} {:.3} {step:>6} {:.2}",
                2f64.powf(f64::from(*ring) / 4.),
                2f64.powf(f64::from(ring + 1) / 4.),
                band.len(),
                median(found.iter().map(|found| found.1.1).collect()),
                cover.sheet(band),
                times as f64 / found.len() as f64,
            );
        }
    }
}

/// A nearest link in the local frame: outward, east and north. Skip
/// points on the polar axis, where east is undefined.
fn local(p: Point, q: Point) -> Option<Point> {
    let link = unit(core::array::from_fn(|k| q[k] - p[k]))?;
    components(p, [0., 1., 0.], link)
}

fn unit(v: Point) -> Option<Point> {
    let length = dot(v, v).sqrt();
    (length > 0.).then(|| v.map(|x| x / length))
}

fn components(p: Point, pole: Point, direction: Point) -> Option<Point> {
    let radial = unit(p)?;
    let east = unit(cross(pole, radial))?;
    let north = cross(radial, east);
    Some([radial, east, north].map(|axis| dot(direction, axis)))
}

/// Fourth moment of unoriented links. Pack uuᵀ in an orthonormal
/// basis of symmetric matrices, so the squared norm of the average
/// outer product below is the average (u·v)⁴ over all ordered pairs.
#[derive(Default)]
struct Directions {
    moment: [[f64; 6]; 6],
    tilt: f64,
    count: usize,
}

impl Directions {
    fn add(&mut self, [r, e, n]: Point) {
        let s = core::f64::consts::SQRT_2;
        let row = [r * r, e * e, n * n, s * r * e, s * r * n, s * e * n];
        for (axis, a) in self.moment.iter_mut().zip(row) {
            for (entry, b) in axis.iter_mut().zip(row) {
                *entry += a * b;
            }
        }
        self.tilt += 2. * e * n;
        self.count += 1;
    }

    fn fourth(&self) -> f64 {
        let square: f64 = self.moment.iter().flatten().map(|x| x * x).sum();
        square / (self.count as f64).powi(2)
    }

    fn figures(&self) -> (f64, f64) {
        // The isotropic average of cos⁴ is 1/5, a single line gives 1.
        let bias = ((5. * self.fourth() - 1.) / 4.).max(0.).sqrt();
        (bias, self.tilt / self.count as f64)
    }
}

#[test]
fn a_mirror_reverses_the_tilt_but_not_the_preference() {
    let mut directions = Directions::default();
    for axis in [[1., 0., 0.], [0., 1., 0.], [0., 0., 1.]] {
        directions.add(axis);
    }
    // The second moment alone would miss three equally strong axes.
    assert!((directions.figures().0 - 1. / 6_f64.sqrt()).abs() < 1e-14);
    let read = |z: f64| {
        let mut directions = Directions::default();
        directions.add(local([1., 0., 0.], [1., 1., z]).unwrap());
        directions.figures()
    };
    let (bias, tilt) = read(1.);
    assert!((bias - 1.).abs() < 1e-14 && (tilt + 1.).abs() < 1e-14);
    assert_eq!(read(-1.), (bias, -tilt));
}

fn neighbours(near: Vec<f64>) -> (f64, usize, f64) {
    let pair = near.iter().copied().fold(f64::INFINITY, f64::min);
    let crowded = near.iter().filter(|&&d| d < 0.75).count();
    let typical = median(near);
    assert!(typical < 3., "median outside the search boxes");
    (pair, crowded, typical)
}

#[test]
#[ignore = "pole-free control for the two readings of the fourteen-gon"]
fn fourteen_in_the_cube() {
    let fourteen = [1, -2, -1];
    let roots = cover::real_rests(fourteen).unwrap();
    for count in [100_000, 1_048_576] {
        let show_cube = |name: &str, shares: &[Point]| {
            let cover = Cover::cube(shares);
            let (pair, crowded, typical) = neighbours(cover.distances(|_, _| {}));
            println!("{count} {name}: pair {pair:.6}, crowded {crowded}, median {typical:.6}");
        };
        show_cube("crystal", &deal(None, count));
        show_cube("14 by powers", &deal(Some(fourteen), count));
        let rests: Vec<_> = cover::rests(roots, count).unwrap().collect();
        show_cube("14 at rests", &rests);
    }
}

/// Equal volumes, from the equator to both poles and from centre to rim.
/// Count the nearest neighbour anywhere, not just within the same band.
fn crowding_profile(shares: &[Point], near: &[f64]) {
    let mut latitude = [(0, 0); 10];
    let mut radius = [(0, 0); 10];
    for (&[_, height, order], &distance) in shares.iter().zip(near) {
        let bin = |share: f64| ((share * 10.) as usize).min(9);
        let belt = &mut latitude[bin((2. * height - 1.).abs())];
        let shell = &mut radius[bin(order)];
        for (crowded, total) in [belt, shell] {
            *crowded += usize::from(distance < 0.75);
            *total += 1;
        }
    }
    for (name, bins) in [("latitude", latitude), ("radius", radius)] {
        let fraction = bins.map(|(crowded, total)| crowded as f64 / total as f64);
        println!("  {name} crowded fraction {fraction:.7?}");
    }
}

/// The additional counts beside `supersilver_prints_beside_the_crystal`
/// and the cubic box. Change the reading at fixed law, then change
/// the field and the binary return while keeping the reading at rests.
#[test]
#[ignore = "release measurement of ball covers and polar controls"]
fn fourteen_beside_crystal() {
    use std::time::Instant;
    for count in [1024, 100_000, 131_072, 1_048_576] {
        let controls = matches!(count, 100_000 | 1_048_576);
        let fourteen = [1, -2, -1];
        println!("{count} dots: band, dots, pair, crowded, median, hole, sheet gap");
        for (name, law) in [
            ("crystal", None),
            ("fourteen", Some(fourteen)),
            ("seven", Some([-1, -2, 1])),
        ] {
            let start = Instant::now();
            let shares = deal(law, count);
            let dealt = start.elapsed();
            let cover = Cover::new(&shares);
            let mut directions = Directions::default();
            let start = Instant::now();
            let near = cover.distances(|at, other| {
                if let Some(link) = local(cover.points[at], cover.points[other]) {
                    directions.add(link);
                }
            });
            let readings = cover.by_band(&near);
            let measured = start.elapsed();
            print_bands(name, readings);
            let (bias, tilt) = directions.figures();
            if controls && law == Some(fourteen) {
                crowding_profile(&shares, &near);
            }
            println!(
                "  {} links: preference {bias:.5}, tilt {tilt:+.5}; deal {dealt:?}, bands {measured:?}",
                directions.count
            );
            if count == 1_048_576 {
                let mut shells: [Vec<usize>; 4] = Default::default();
                for (at, p) in cover.points.iter().enumerate() {
                    if body(&shares[at]) {
                        let shell = (4. * dot(*p, *p).sqrt()) as usize;
                        shells[shell.min(3)].push(at);
                    }
                }
                let gaps = shells.each_ref().map(|s| cover.sheet(s));
                println!("  body by quarter radius: {gaps:.3?}");
            }
        }
        if controls {
            for law in [fourteen, [1, -3, 0], [-1, -3, 1]] {
                let roots = cover::real_rests(law).expect("three real rests");
                let shares: Vec<_> = cover::rests(roots, count).unwrap().collect();
                let cover = Cover::new(&shares);
                let near = cover.distances(|_, _| {});
                let [c, b, a] = law;
                let discriminant = crate::cubic::discriminant(law).unwrap();
                let floor = 3_f64.sqrt() / (discriminant as f64).powf(1. / 6.);
                println!("  {a} {b} {c} at rests, D={discriminant}, reading floor {floor:.6}");
                print_bands("at rests", cover.by_band(&near));
                if law == fourteen {
                    crowding_profile(&shares, &near);
                }
            }
        }
    }
}

/// Keep each walk fixed when moving from the middle to the lower edge
/// of an order slot. Moving the window instead requires a fresh walk.
#[test]
#[ignore = "release measurement of window and order placement in the ball"]
fn window_and_order_at_the_edge() {
    let roots = cover::real_rests([1, -2, -1]).unwrap();
    for count in [100_000, 1_048_576] {
        println!("{count}: law, window, order, pair, hole, crowded in caps / cap dots");
        for edge in [false, true] {
            let window = if edge { "zero" } else { "inset" };
            let mut crystal = cover::crystal(count);
            let mut fourteen = cover::rests(roots, count).unwrap();
            if edge {
                crystal = crystal.at_window_edge();
                fourteen = fourteen.at_window_edge();
            }
            let measure = |law: &str, mut shares: Vec<Point>| {
                let caps = shares.iter().filter(|p| !body(p)).count();
                for (order, lower) in [("middle", false), ("lower", true)] {
                    if lower {
                        for (rank, p) in shares.iter_mut().enumerate() {
                            p[2] = rank as f64 / count as f64;
                        }
                    }
                    let (pair, hole, crowded) = Cover::new(&shares).extremes(|p| !body(p));
                    println!("{law} {window} {order} {pair:.6} {hole:.6} {crowded}/{caps}");
                }
            };
            measure("7", crystal.collect());
            measure("14", fourteen.collect());
        }
    }
}

/// What `ball_radii` does for each cell of a cover, beside what dealing the
/// cover takes. It first gathers the sites within twice a reach of 1.05
/// spacings, and a cell that reaches past 1.05 spacings is read again from
/// its polytope. Prints, for the crystal at its rests and the 14-gon's and
/// the heptagon's laws by powers: sites gathered a cell, cells read again,
/// and the least of three timings of dealing and of reading the radii.
/// `cargo test --release --features experimental --lib
/// the_fourteen_gon_prints_its_neighbour_work_beside_the_crystal -- --ignored --nocapture`
#[test]
#[ignore = "prints tables; judges nothing"]
fn the_fourteen_gon_prints_its_neighbour_work_beside_the_crystal() {
    let least = |run: &mut dyn FnMut()| {
        let once = |run: &mut dyn FnMut()| {
            let start = std::time::Instant::now();
            run();
            start.elapsed().as_secs_f64() * 1e3
        };
        (0..3).map(|_| once(run)).fold(f64::INFINITY, f64::min)
    };
    let laws = [
        ("crystal", None),
        ("14-gon by powers", Some([1, -2, -1])),
        ("heptagon by powers", Some([-1, -2, 1])),
    ];
    for count in [16_384, 100_000, 1_048_576] {
        println!("{count} dots: gathered a cell, cells read again, dealing ms, radii ms");
        for (name, law) in laws {
            let mut shares = Vec::new();
            let dealing = least(&mut || shares = deal(law, count));
            let cover = Cover::new(&shares);
            let reach = (2.1 * cover.spacing).powi(2);
            let gathered: usize = (0..shares.len())
                .map(|at| {
                    let near =
                        |&other: &usize| squared(cover.points[at], cover.points[other]) <= reach;
                    cover.round(at).filter(near).count()
                })
                .sum();
            let mut radii = Vec::new();
            let reading = least(&mut || radii = ball_radii(&cover.points).expect("finite places"));
            let again = radii.iter().filter(|&&r| r > 1.05 * cover.spacing).count();
            println!(
                "  {name:<19}{:>7.3} {again:>7} {dealing:>9.2} {reading:>9.1}",
                gathered as f64 / shares.len() as f64,
            );
        }
    }
}
