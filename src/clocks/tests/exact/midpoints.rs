//! Midpoints in the full ring, then in the centred representatives of the deal.

use super::super::ball;
use super::{Exact, ONE, Ring, SEVEN, at, less, norm, scaled, sum, times};
use crate::cover;
use core::{array::from_fn, f64::consts::TAU};
use std::{
    collections::{BTreeSet, HashMap},
    println,
    vec::Vec,
};

const ID: Ring = [1, 0, 0];

// One representative of each ± pair of differences, and its two conjugates.
fn differences() -> [Ring; 9] {
    let seeds = [[0, 1, 0], [-1, 0, 1], [0, 3, 2]];
    from_fn(|k| at(seeds[k / 3], SEVEN[k % 3]))
}

fn powers(x: Ring, inverse: Ring) -> [Ring; 29] {
    assert_eq!(times(x, inverse), ID);
    let mut row = [ID; 29];
    for i in 1..=14 {
        row[14 + i] = times(x, row[13 + i]);
        row[14 - i] = times(inverse, row[15 - i]);
    }
    row
}

#[test]
fn both_units_give_nine_midpoints() {
    let first = powers(SEVEN[0], [-2, 1, 1]);
    let second = powers([1, 1, 0], [2, 0, -1]);
    let mut units = BTreeSet::new();
    for a in first {
        for b in second {
            let x = times(a, b);
            // Even the cubic norm and its intermediate products fit i128.
            assert!(x.iter().all(|c| c.abs() < 1 << 29));
            assert_eq!(norm(x.map(|c| c as i64)).abs(), 1);
            assert!(units.insert(x) && units.insert(scaled(x, -1)));
        }
    }
    assert_eq!(
        units
            .iter()
            .filter(|&&x| units.contains(&less(ID, x)))
            .count(),
        42
    );
    let mut halves = BTreeSet::new();
    for (q, counts) in [
        (2, &[9][..]),
        (3, &[6, 6]),
        (4, &[0, 9, 0]),
        (5, &[3, 0, 0, 3]),
    ] {
        for (p, &expected) in (1..q).zip(counts) {
            let mut hits = 0;
            for &x in &units {
                let rhs = less(scaled(ID, q), scaled(x, q - p));
                let y = rhs.map(|v| v / p);
                if scaled(y, p) != rhs || x == y || !units.contains(&y) || (2 * p == q && x > y) {
                    continue;
                }
                if q == 2 {
                    halves.insert([x, y]);
                }
                hits += 1;
                println!("{p}/{q}: {x:?} to {y:?}");
            }
            assert_eq!(hits, expected, "{p}/{q}");
        }
    }
    for z in differences() {
        let mut pair = [less(ID, z), sum(ID, z)];
        pair.sort_unstable();
        assert!(halves.remove(&pair));
    }
    assert!(halves.is_empty());
}

// x = 1 − pz, y = 1 + rz with norms s and u. For the reduced fractions
// through fifths, rounding.md excludes |norm(z)| > 30 in every case.
fn split_cubics(p: i128, r: i128) -> Vec<(i128, i128, i128)> {
    let mut possible = Vec::new();
    for (s, u) in [(-1, -1), (-1, 1), (1, -1), (1, 1)] {
        if (s - 1) % p != 0 || (u - 1) % r != 0 {
            continue;
        }
        let sum = (s - 1) / p + (u - 1) / r;
        if sum % (p + r) != 0 {
            continue;
        }
        let k = sum / (p + r);
        for c in -30..=30 {
            // Only halves identify z with −z, which swaps the norms.
            if c == 0 || (p == r && (s > u || (s == u && c < 0))) {
                continue;
            }
            let b = (p - r) * c + k;
            let a = -p * r * c + p * k - (s - 1) / p;
            let d = crate::cubic::discriminant([-c, b, -a]).unwrap();
            if d > 0 && d.isqrt().pow(2) == d && d.isqrt() % 7 == 0 {
                possible.push((a, b, c));
            }
        }
    }
    possible
}

#[test]
fn the_discriminant_limits_the_splits_through_fifths() {
    assert_eq!(split_cubics(1, 1), [(-1, -2, 1), (2, -1, -1), (-7, 0, 7)]);
    assert_eq!(split_cubics(1, 2), [(-1, -2, 1), (-2, -1, 1)]);
    assert!(split_cubics(1, 3).is_empty());
    assert_eq!(split_cubics(1, 4), [(4, 3, -1)]);
    assert!(split_cubics(2, 3).is_empty());
}

fn lift(exact: &Exact, [i, j]: [i64; 2]) -> Ring {
    let mut x = [0, i128::from(i), i128::from(j)];
    let [lo, hi] = exact.bounds(x).map(|n| (n + ONE / 2).div_euclid(ONE));
    assert_eq!(lo, hi);
    x[0] = -lo;
    x
}

fn distance(a: [f64; 3], b: [f64; 3]) -> f64 {
    (0..3).map(|k| (a[k] - b[k]).powi(2)).sum::<f64>().sqrt()
}

#[test]
fn a_unit_midpoint_of_crystal_addresses_is_not_a_ball_midpoint() {
    let exact = Exact::new(100_000);
    let mut walk = cover::crystal(100_000);
    let mut take = |skip| {
        for _ in 0..skip {
            walk.advance();
        }
        (lift(&exact, walk.pair), ball(walk.next().unwrap()))
    };
    // Ranks 2, 10, 18: even the volume shares still average.
    let [(x, a), (m, b), (y, c)] = [2, 7, 7].map(&mut take);
    assert_eq!(m, [101, -25, -45]);
    assert_eq!(x, times(m, [0, 0, 1]));
    assert_eq!(y, times(m, [2, 0, -1]));
    let half = from_fn(|k| (a[k] + c[k]) / 2.);
    for (p, expected) in [(a, 0.024783), (c, 0.025768), (half, 0.012811)] {
        assert!((distance(b, p) - expected).abs() < 5e-7);
    }
}

#[test]
#[ignore = "counts unit midpoints among a million centred addresses"]
fn unit_midpoints_in_the_crystal() {
    let steps = differences();
    for (n, expected, links) in [
        (100_000, [11_012, 11_089, 10_975, 2_070], &[2, 10, 18][..]),
        (1_048_576, [115_335, 115_572, 115_208, 10_530], &[35, 61]),
    ] {
        let exact = Exact::new(n);
        let mut walk = cover::crystal(n);
        // For eight differences, at one of the other rests an endpoint
        // multiplier is below -1/12. Both endpoint readings must be >= -1,
        // so the middle is <= 12 there. Only ±(1+t) can occur deeper in.
        let key = |x: Ring| x.map(|c| i32::try_from(c).unwrap());
        let other = [SEVEN[1], SEVEN[2]];
        let bulk = [1, 1, 0];
        for z in steps {
            let restricted = other.into_iter().any(|r| {
                let [lo, hi] = exact.bounds(at(z.map(|c| c as i64), r));
                12 * lo > 13 * ONE || 12 * hi < -13 * ONE
            });
            assert_eq!(!restricted, z == bulk || z == scaled(bulk, -1));
        }
        let mut ranks = HashMap::with_capacity(n as usize);
        let mut shares = Vec::with_capacity(n as usize);
        for i in 0..n as usize {
            let x = lift(&exact, walk.pair);
            assert!(ranks.insert(key(x), i).is_none());
            shares.push(walk.next().unwrap());
        }
        let mut centres = 0;
        let mut triples = 0;
        let mut even = 0;
        let mut crowded = BTreeSet::new();
        let spacing = (2. * TAU / (3. * n as f64)).cbrt();
        let mut shortest = f64::INFINITY;
        let mut miss = f64::INFINITY;
        let mut interior_pair = 0;
        for (&address, &i) in &ranks {
            if address == [0; 3] {
                continue;
            }
            let x = address.map(i128::from);
            let [y, z] = other.map(|r| exact.bounds(at(address.map(i64::from), r))[0]);
            let low = y.min(z);
            assert!(low >= -ONE);
            let mut hit = false;
            let candidates = if low <= 12 * ONE { &steps[..] } else { &[bulk] };
            for &z in candidates {
                let delta = times(x, z);
                let Some(&j) = ranks.get(&key(less(x, delta))) else {
                    continue;
                };
                let Some(&k) = ranks.get(&key(sum(x, delta))) else {
                    continue;
                };
                hit = true;
                triples += 1;
                even += usize::from(j + k == 2 * i);
                interior_pair += usize::from(z == bulk || z == scaled(bulk, -1));
                let [a, b, c] = [j, i, k].map(|r| ball(shares[r]));
                miss = miss.min(distance(b, from_fn(|r| (a[r] + c[r]) / 2.)));
                for (u, v, d) in [
                    (j, i, distance(a, b)),
                    (i, k, distance(b, c)),
                    (j, k, distance(a, c)),
                ] {
                    shortest = shortest.min(d / spacing);
                    if d < 0.75 * spacing {
                        crowded.extend([u, v]);
                    }
                }
            }
            centres += usize::from(hit);
        }
        println!(
            "{n}: {centres} centres, {triples} triples, {interior_pair} by -t, {even} even in rank, least miss {miss:.7}, shortest {shortest:.7}, crowded {crowded:?}"
        );
        assert_eq!([centres, triples, interior_pair, even], expected);
        assert!(crowded.iter().copied().eq(links.iter().copied()));
        assert!(miss > 0.003 && shortest > 0.71);
    }
}
