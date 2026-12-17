//! Distance and sphere side on the same binary64 points in two frames.

use super::super::bands::{Cover, dot, squared};
use super::{Equal, Greater, Less, Ordering, Sum, Whole, parts, radius_figure};
use crate::cover;
use std::{println, vec::Vec};

type Site = [f64; 3];

// All coordinates and trial radii in this replay are multiples of 2^-128.
const STEP: i64 = -128;

fn whole(x: f64) -> Sum {
    let (negative, n, e) = parts(x).unwrap();
    assert!(e >= STEP);
    Sum::of(negative, Whole::of(n).raised((e - STEP) as u64))
}

#[derive(Default, Debug)]
struct Misses {
    opposite: usize,
    lost: usize,
    broken: usize,
}

impl Misses {
    fn read(&mut self, value: f64, exact: Ordering) {
        match (value.partial_cmp(&0.).unwrap(), exact) {
            (a, b) if a == b => (),
            (Equal, _) => self.lost += 1,
            (_, Equal) => self.broken += 1,
            _ => self.opposite += 1,
        }
    }
}

#[derive(Default, Debug)]
struct Reading {
    worst: f64,
    nonpositive: usize,
    side: Misses,
}

#[derive(Default, Debug)]
struct Survey {
    merged: usize,
    ties: usize,
    // Direct, lifted in the world; direct, lifted in the patch.
    readings: [Reading; 4],
}

// Polarize the form x.x - u v of the conformal chart at u = 1.
fn lifted(p: Site, q: Site) -> f64 {
    (dot(p, p) + dot(q, q)) - 2. * dot(p, q)
}

impl Survey {
    fn pair(&mut self, p: Site, q: Site, width: f64) {
        if p == q {
            self.merged += 1;
            return;
        }
        let delta: [Sum; 3] = core::array::from_fn(|j| whole(p[j]).less(&whole(q[j])));
        let square = super::dot(&delta, &delta);
        let mut shown = square.shown();
        shown.power += 2 * STEP;
        let reference = shown.float();
        let distance = radius_figure(
            (square.clone(), Sum::default()),
            (Sum::one(), Sum::default()),
            &Sum::default(),
            &Sum::one(),
            STEP,
        );
        let radii = [distance.next_down(), distance, distance.next_up()];
        let signs = radii.map(|r| {
            let radius = whole(r);
            square.against(&radius.times(&radius))
        });
        assert_eq!((signs[0], signs[2]), (Greater, Less));
        self.ties += usize::from(signs[1] == Equal);

        // Choose one grid point for the pair, not a new origin per site.
        let origin = p.map(|x| (x / width).round() * width);
        let local = |x: Site| core::array::from_fn(|j| (x[j] - origin[j]) / width);
        let (a, b) = (local(p), local(q));
        let area = width * width;
        let values = [
            squared(p, q),
            lifted(p, q),
            squared(a, b) * area,
            lifted(a, b) * area,
        ];
        for (reading, value) in self.readings.iter_mut().zip(values) {
            reading.worst = reading.worst.max((value - reference).abs() / reference);
            reading.nonpositive += usize::from(value <= 0.);
            for (radius, sign) in radii.into_iter().zip(signs) {
                reading.side.read(value - radius * radius, sign);
            }
        }
    }
}

fn patch(level: i32) -> Survey {
    let width = 2_f64.powi(-level);
    let base = [0.625, 0.375, 0.25];
    let place = |v: Site| core::array::from_fn(|j| base[j] + v[j] * width);
    let start = [1., 2., 3.];
    let mut survey = Survey::default();
    for step in [[1., 0., 0.], [1., 2., 2.], [3., 4., 0.], [-2., 3., -6.]] {
        let end = core::array::from_fn(|j| start[j] + step[j]);
        survey.pair(place(start), place(end), 8. * width);
    }
    survey
}

#[test]
fn a_lost_sphere_tie_before_the_points_merge() {
    let survey = patch(35);
    assert_eq!((survey.merged, survey.ties), (0, 4));
    let [direct, lifted, local, local_lifted] = survey.readings;
    assert_eq!(lifted.side.broken, 4);
    for read in [direct, local, local_lifted] {
        assert_eq!(read.worst, 0.);
        assert_eq!(read.side.broken + read.side.opposite + read.side.lost, 0);
    }
    assert_eq!(patch(60).merged, 4);
}

#[test]
#[ignore = "measures cancellation on lifted neighbours and a shrinking patch"]
fn two_null_directions_in_two_frames() {
    for count in [100_000, 1_048_576] {
        let shares: Vec<_> = cover::crystal(count).collect();
        let ball = Cover::new(&shares);
        let mut survey = Survey::default();
        for i in 0..4096 {
            let (p, q) = ball.nearest_pair(i * shares.len() / 4096);
            survey.pair(p, q, if count == 100_000 { 1. / 32. } else { 1. / 64. });
        }
        println!("{count} crystal {survey:?}");
    }
    for level in 5..=60 {
        let survey = patch(level);
        if survey.readings[1].worst != 0. || survey.merged > 0 {
            println!("{level} {survey:?}");
        }
    }
}
