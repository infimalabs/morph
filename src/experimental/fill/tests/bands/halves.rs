//! Keep old centres at partial levels, before and after the ball chart.

use super::{Cover, Point, cover};
use crate::split::IntegerWeights;
use std::{println, vec, vec::Vec};

fn left(count: usize) -> usize {
    IntegerWeights::of(&[1, 1])
        .unwrap()
        .ends(count as u64)
        .next()
        .unwrap() as usize
}

/// Follow one arrival down the tree. The first two arrivals at a node
/// are special: the first owns the node, the second fills its empty half.
fn arrival(mut i: usize, reset: bool) -> Point {
    let mut lower = [0; 3];
    let mut width = [1; 3]; // reciprocal box widths
    let mut phase = [1; 3]; // thirds of the current box
    let mut axis = 0;
    while i != 0 {
        let old_side = phase[axis] - 1;
        let side = if i == 1 {
            i = 0;
            1 - old_side
        } else {
            let before = left(i);
            if left(i + 1) > before {
                i = before;
                0
            } else {
                i -= before;
                1
            }
        };
        lower[axis] = 2 * lower[axis] + side;
        width[axis] *= 2;
        phase[axis] = 3 - phase[axis];
        if reset && side != old_side {
            phase = [1; 3];
        }
        axis = (axis + 1) % 3;
    }
    core::array::from_fn(|k| (3 * lower[k] + phase[k]) as f64 / (3 * width[k]) as f64)
}

/// Recover the path from placed shares, independently of their birth order.
/// At the last complete depth each box has one centre and at most one
/// extra. Whenever it has two, they occupy opposite children.
fn check_leaves(shares: &[Point]) {
    let depth = shares.len().ilog2() as usize;
    let parents = 1 << depth;
    let mut counts = vec![0; 4 * parents];
    for &p in shares {
        let mut node = 1;
        for level in 0..=depth {
            let scaled = p[level % 3] * (1 << (level / 3 + 1)) as f64;
            assert_ne!(scaled.fract(), 0.);
            node = 2 * node + (scaled as usize & 1);
        }
        counts[node] += 1;
        assert_eq!(counts[node], 1);
    }
    for node in (1..2 * parents).rev() {
        counts[node] = counts[2 * node] + counts[2 * node + 1];
        if node >= parents {
            assert!((1..=2).contains(&counts[node]));
        } else {
            assert_eq!(counts[2 * node], left(counts[node]));
        }
    }
    assert_eq!(counts[1], shares.len());
}

#[test]
fn closest_pairs_with_and_without_an_append_constraint() {
    use crate::experimental::{quasicrystal, unified::UnifiedLaw, unified::covers};
    use core::f64::consts::{PI, TAU};

    fn inverse(mut i: usize, base: usize) -> f64 {
        let mut x = 0.;
        let mut place = 1.;
        while i > 0 {
            place /= base as f64;
            x += (i % base) as f64 * place;
            i /= base;
        }
        x
    }

    // Match by arrival, not by nearest surviving point or by sorting the sets.
    fn gap<const D: usize>(
        n: usize,
        first_moved: Option<usize>,
        deal: impl Fn(usize) -> Vec<[f64; D]>,
    ) -> f64 {
        let now = deal(n);
        let old = deal(n - 1);
        assert_eq!((old.len(), now.len()), (n - 1, n));
        let moved = old
            .iter()
            .zip(&now)
            .position(|(a, b)| a.map(f64::to_bits) != b.map(f64::to_bits));
        assert_eq!(moved, first_moved, "count {n}");
        crate::closest::closest_pair(&now)
    }

    let law = UnifiedLaw::forward(1.).unwrap();
    for n in (2..=65).chain([127, 511, 512, 513, 1023, 1024, 1025]) {
        let polar = |[turn, area]: [f64; 2]| {
            let (s, c) = (TAU * turn).sin_cos();
            [area.sqrt() * c, area.sqrt() * s]
        };
        let turns = gap(n, None, |m| {
            (0..m as u64)
                .map(|i| {
                    let [t, a, _] = cover::plastic(i, m as u64);
                    polar([t, a])
                })
                .collect()
        });
        let fixed = gap(n, None, |m| {
            quasicrystal::plastic_disk(m as u32)
                .unwrap()
                .into_iter()
                .map(|dot| dot.place)
                .collect()
        });
        let halton = gap(n, None, |m| {
            (1..=m)
                .map(|i| polar([inverse(i, 2), inverse(i, 3)]))
                .collect()
        });
        let golden = gap(n, Some(0), |m| {
            (0..m as u64)
                .map(|i| polar(cover::golden(i, m as u64)))
                .collect()
        });
        let disk = [turns, fixed, halton, golden].map(|d| d * (n as f64 / PI).sqrt());

        let [inherit, reset] =
            [false, true].map(|rule| gap(n, None, |m| (0..m).map(|i| arrival(i, rule)).collect()));
        let powers = gap(n, Some(0), |m| {
            (0..m as u64).map(|i| cover::plastic(i, m as u64)).collect()
        });
        let complex = gap(n, Some(0), |m| {
            covers::cubic(law, m as u64).unwrap().collect()
        });
        let cube = [inherit, reset, powers, complex].map(|d| d * (n as f64).cbrt());
        println!("{n} disk {disk:.6?} cube {cube:.6?}");

        let side = 1 << ((n - 1).ilog2() / 3 + 1);
        assert!((inherit * side as f64 - 1.).abs() < 1e-12);
        match n {
            2 => {
                assert!(turns < fixed && fixed < golden);
                assert!((halton - fixed).abs() < 1e-12);
                assert!(reset < inherit && inherit < powers);
            }
            3 => assert!(halton < fixed),
            64 => assert!(reset.max(inherit) < complex && complex < powers),
            1024 => assert!(reset.max(inherit) < powers && powers < complex),
            _ => {}
        }
    }
}

#[test]
#[ignore = "kept centres across partial levels of a ball split in shares"]
fn keeping_each_centre_at_a_binary_split() {
    for (name, rule) in [
        ("inherit", Some(false)),
        ("reset", Some(true)),
        ("crystal", None),
    ] {
        let mut earlier: Vec<Point> = Vec::new();
        for n in [512, 4096] {
            for count in [n - 1, n, n + 1, n + n / 2, 2 * n] {
                let shares: Vec<_> = if let Some(reset) = rule {
                    (0..count).map(|i| arrival(i, reset)).collect()
                } else {
                    cover::crystal(count as u64).collect()
                };
                let ball = Cover::new(&shares);
                let (pair, hole, crowded) = ball.extremes(|_| true);
                println!("{count} {name} {pair:.6} {crowded} {hole:.6}");
                if rule.is_some() {
                    check_leaves(&shares);
                    for (old, new) in earlier.iter().zip(&ball.points) {
                        assert_eq!(old.map(f64::to_bits), new.map(f64::to_bits));
                    }
                    earlier = ball.points;
                }
            }
        }
    }
}
