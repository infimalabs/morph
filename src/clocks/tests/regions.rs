//! Each dealt cover puts every region of a chart its share of dots.
//!
//! A cover deals each dot shares in `[0, 1)`; a chart lays shares out
//! keeping measure. So a box of shares holds as many dots as the region of
//! the chart it is laid onto, and that region's measure is the box's.
//! Nothing here restates either: dots are dealt by the crate's covers,
//! placed by the crate's chart, and sorted into regions found from the
//! placed coordinates alone. A region's walls are where the chart places
//! the box's edges, and a dot is sorted by its own angle, height and
//! distance from the chart's centre.
//!
//! The disk is cut into sectors and rings, the sphere into lunes and zones,
//! the ball into lunes, cones and shells, eight to a share. Golden deals
//! two shares, for the disk and the sphere. Plastic and crystal deal three,
//! for the ball, and their first two are placed on the disk and the sphere
//! as well.
//!
//! A dot dealt onto a box's edge is placed on a wall, where rounding picks
//! its side. It is named and not sorted: at 4,096 and 65,536 dots, each
//! cover's first dot, which begins the turn, and no other.
//!
//! Measured, not proved: each region's
//! measure, found from its walls alone, is its box's to within 2.7e-15 of
//! a box on the disk and sphere and 4.0e-15 in the ball. At 4,096, 65,536
//! and 1,048,576 dots the count in a region strays from the dots times its
//! measure by at most 2 dots for golden and 4 for crystal. Plastic's two
//! turns stray by 3, 8 and 31, and its three shares in the ball by 2, 4
//! and 11. A box's count is the same on every chart that reads its shares,
//! so these are figures of the covers alone. No bound on them is asserted;
//! none is proved here. Replay:
//! `cargo test --release --features experimental --lib region_counts_against_measure -- --ignored --nocapture`.
//!
//! Three counts do not show how plastic's figures go on. Measured by the
//! same replay, from the shares alone with no dot
//! placed: at 4,096, 16,384, 65,536, 262,144, 1,048,576, 4,194,304 and
//! 16,777,216 dots the count in a box is from its even share by at most
//! 2, 2, 2, 2, 2, 3 and 2 dots for golden; 3, 5, 8, 16, 31, 19 and 18 for
//! plastic's two turns; and 2, 3, 4, 7, 11, 23 and 24 for its three
//! shares. Over these seven counts golden's figure is 2 or 3. Plastic's
//! two-turn figure is larger at each count up to 1,048,576 and smaller at
//! the two counts after it. Its three-share figure is larger at each
//! count than at the one before. The figures say nothing of counts
//! between or beyond these.

use crate::cover;
use crate::experimental::bend::{Chart, Form, Prepared};
use core::f64::consts::TAU;
use std::{format, println, vec, vec::Vec};

type Point = [f64; 3];

/// Boxes along each share. A power of two, so a share times it is exact
/// and is whole only on a box's edge.
const GRID: usize = 8;

fn less(a: Point, b: Point) -> Point {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

fn dot(a: Point, b: Point) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

fn scaled(a: Point, s: f64) -> Point {
    a.map(|x| x * s)
}

fn unit(a: Point) -> Point {
    scaled(a, 1.0 / dot(a, a).sqrt())
}

/// The coordinates a dot is sorted by, from where the chart placed it.
struct Frame {
    chart: Chart,
    laid: Prepared,
    centre: Point,
    axis: Point,
    across: [Point; 2],
    /// Each coordinate's walls, `GRID + 1` of them, increasing.
    walls: Vec<Vec<f64>>,
    /// The chart's whole radius.
    radius: f64,
}

impl Frame {
    fn new(chart: Chart) -> Self {
        let laid = Form::of(chart).prepare().unwrap();
        let reads = laid.reads();
        let at = |shares: [f64; 3]| laid.lay(&shares[..reads]).unwrap().0;
        // The disk's centre is where its area begins; the sphere's lies
        // midway between its poles; the ball's is where its volume begins.
        let (centre, axis) = match chart {
            Chart::Disk => (at([0.0, 0.0, 0.0]), [0.0; 3]),
            Chart::Sphere => {
                let [pole, far] = [0.0, 1.0].map(|b| at([0.0, b, 0.0]));
                (
                    scaled([0, 1, 2].map(|k| pole[k] + far[k]), 0.5),
                    unit(less(far, pole)),
                )
            }
            _ => {
                let centre = at([0.0, 0.0, 0.0]);
                (centre, unit(less(at([0.0, 1.0, 1.0]), at([0.0, 0.0, 1.0]))))
            }
        };
        // Directions round the axis: where the first share starts and a
        // quarter of the way on, each with its part along the axis removed.
        let flat = |share: f64| {
            let v = less(at([share, 0.5, 1.0]), centre);
            less(v, scaled(axis, dot(v, axis)))
        };
        let first = unit(flat(0.0));
        let quarter = flat(0.25);
        let second = unit(less(quarter, scaled(first, dot(quarter, first))));
        let mut frame = Self {
            chart,
            laid,
            centre,
            axis,
            across: [first, second],
            walls: Vec::new(),
            radius: 0.0,
        };
        frame.radius = frame.coordinates(at([0.0, 1.0, 1.0]))[reads - 1];
        frame.walls = (0..reads)
            .map(|k| {
                (0..=GRID)
                    .map(|j| {
                        if k == 0 {
                            // The turn's first wall is its start and its
                            // last the same wall a turn later.
                            return match j {
                                0 => 0.0,
                                GRID => TAU,
                                _ => frame.coordinates(at([j as f64 / GRID as f64, 0.5, 1.0]))[0],
                            };
                        }
                        let mut shares = [0.5, 0.5, 1.0];
                        shares[k] = j as f64 / GRID as f64;
                        frame.coordinates(at(shares))[k]
                    })
                    .collect()
            })
            .collect();
        for walls in &frame.walls {
            assert!(walls.is_sorted(), "{chart:?} {walls:?}");
        }
        frame
    }

    /// Angle round the axis on `[0, τ)`, then height (the sphere), or the
    /// cosine from the axis and distance (the ball), or distance (the disk).
    fn coordinates(&self, p: Point) -> Vec<f64> {
        let v = less(p, self.centre);
        let angle = dot(v, self.across[1])
            .atan2(dot(v, self.across[0]))
            .rem_euclid(TAU);
        let far = dot(v, v).sqrt();
        match self.chart {
            Chart::Disk => vec![angle, far],
            Chart::Sphere => vec![angle, dot(v, self.axis)],
            _ => vec![angle, dot(v, self.axis) / far, far],
        }
    }

    /// The region holding `p`: along each coordinate, how many of the walls
    /// between regions `p` has passed.
    fn region(&self, p: Point) -> usize {
        (self.coordinates(p).into_iter().zip(&self.walls)).fold(0, |index, (x, walls)| {
            index * GRID + walls[1..GRID].partition_point(|&wall| wall <= x)
        })
    }

    /// Each region's measure over the whole chart's, from its walls alone:
    /// a sector of a ring, a lune of a zone, or a lune of a cone's shell.
    fn shares(&self) -> Vec<f64> {
        let spans = |k: usize| -> Vec<f64> {
            let walls = &self.walls[k];
            let whole = |x: f64| match (self.chart, k) {
                (_, 0) => x / TAU,
                (Chart::Disk, _) => (x / self.radius).powi(2),
                (Chart::Sphere, _) => x / (2.0 * self.radius),
                (_, 1) => x / 2.0,
                _ => (x / self.radius).powi(3),
            };
            walls
                .windows(2)
                .map(|w| whole(w[1]) - whole(w[0]))
                .collect()
        };
        let parts: Vec<_> = (0..self.walls.len()).map(spans).collect();
        let mut shares = vec![1.0];
        for part in &parts {
            shares = shares
                .iter()
                .flat_map(|&s| part.iter().map(move |&p| s * p))
                .collect();
        }
        shares
    }
}

/// The box a dot's shares fall in.
fn slot(shares: &[f64]) -> usize {
    shares
        .iter()
        .fold(0, |index, &s| index * GRID + (s * GRID as f64) as usize)
}

/// The most any box's count of the `count` dots `dealt` is from its even
/// share of them, in dots, from the shares alone: no dot is placed. Each
/// count read here is a whole number of dots to a box.
fn most_off<const N: usize>(count: u64, dealt: impl Fn(u64) -> [f64; N]) -> u64 {
    let mut counts = vec![0_u64; GRID.pow(N as u32)];
    for i in 0..count {
        counts[slot(&dealt(i))] += 1;
    }
    let even = count / counts.len() as u64;
    counts.iter().map(|n| n.abs_diff(even)).max().unwrap()
}

/// Each cover that deals as many shares as a chart reads, by name with its
/// dots' shares: golden where two are read, and plastic and crystal, whose
/// first two shares are plastic's two turns and crystal's turn and height.
fn dealt(count: u64, reads: usize) -> Vec<(&'static str, Vec<Vec<f64>>)> {
    let golden = (0..count).map(|i| cover::golden(i, count).to_vec());
    let plastic = (0..count).map(|i| cover::plastic(i, count)[..reads].to_vec());
    let crystal = cover::crystal(count).map(|s| s[..reads].to_vec());
    let mut covers = vec![
        ("plastic", plastic.collect()),
        ("crystal", crystal.collect()),
    ];
    if reads == 2 {
        covers.push(("golden", golden.collect()));
    }
    covers
}

struct Reading {
    /// Dots sorted into each region.
    counts: Vec<u64>,
    /// Dots dealt onto a box's edge.
    walled: Vec<usize>,
}

/// Deal, place and sort. Every dot not dealt onto a box's edge must fall in
/// the region of its own box, so each region's count is its box's.
fn read(frame: &Frame, cover: &str, dots: &[Vec<f64>]) -> Reading {
    let mut counts = vec![0; GRID.pow(frame.walls.len() as u32)];
    let mut walled = Vec::new();
    for (i, shares) in dots.iter().enumerate() {
        if shares.iter().any(|s| (s * GRID as f64).fract() == 0.0) {
            walled.push(i);
            continue;
        }
        let (p, _) = frame.laid.lay(shares).unwrap();
        let region = frame.region(p);
        assert_eq!(
            region,
            slot(shares),
            "{:?} {cover}: dot {i} {shares:?} at {p:?}",
            frame.chart
        );
        counts[region] += 1;
    }
    Reading { counts, walled }
}

#[test]
fn every_region_of_a_chart_holds_the_dots_of_its_box() {
    for chart in [Chart::Disk, Chart::Sphere, Chart::Ball] {
        let frame = Frame::new(chart);
        for count in [4096, 65_536] {
            for (cover, dots) in dealt(count, frame.laid.reads()) {
                assert_eq!(dots.len() as u64, count, "{chart:?} {cover}");
                let reading = read(&frame, cover, &dots);
                assert_eq!(reading.walled, [0], "{chart:?} {cover} {count}");
            }
        }
    }
}

/// Measured: how far each region's measure, found from its walls, is from
/// its box's, and how far its count is from the dots times its measure. A
/// dot dealt onto a box's edge is counted in that box. Then, at more
/// counts and with no dot placed, how far a box's count is from its even
/// share: a region holds the dots of its box.
#[test]
#[ignore = "measured: cargo test --release --features experimental --lib region_counts_against_measure -- --ignored --nocapture"]
fn region_counts_against_measure() {
    println!("chart   cover    count     measure off   most off  most off/count");
    for chart in [Chart::Disk, Chart::Sphere, Chart::Ball] {
        let frame = Frame::new(chart);
        let shares = frame.shares();
        let boxes = shares.len() as f64;
        let measure = shares
            .iter()
            .map(|s| (s * boxes - 1.0).abs())
            .fold(0.0, f64::max);
        for count in [4096_u64, 65_536, 1 << 20] {
            for (cover, dots) in dealt(count, frame.laid.reads()) {
                let mut reading = read(&frame, cover, &dots);
                for &i in &reading.walled {
                    reading.counts[slot(&dots[i])] += 1;
                }
                let off = (reading.counts.iter().zip(&shares))
                    .map(|(&n, s)| (n as f64 - count as f64 * s).abs())
                    .fold(0.0, f64::max);
                println!(
                    "{:7} {cover:8} {count:8} {measure:12.2e} {off:10.2} {:14.3e}",
                    format!("{chart:?}"),
                    off / count as f64
                );
            }
        }
    }
    println!("cover              count  most off");
    for power in 6..=12 {
        let count = 4_u64.pow(power);
        let turns = |i| {
            let [turn, second, _] = cover::plastic(i, count);
            [turn, second]
        };
        for (cover, off) in [
            ("golden", most_off(count, |i| cover::golden(i, count))),
            ("plastic two", most_off(count, turns)),
            (
                "plastic three",
                most_off(count, |i| cover::plastic(i, count)),
            ),
        ] {
            println!("{cover:13} {count:10} {off:9}");
        }
    }
}
