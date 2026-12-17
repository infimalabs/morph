//! Measured replay: the finder's lifted side test read as a split.
//!
//! For the rises `u`, `v`, `w` of three dots above a fourth, the test is the
//! sign of `|u|² (v × w) + |v|² (w × u) + |w|² (u × v)`: three squared
//! lengths, which only grow, each times a turn of two products. Counting
//! each product for or against gives two sums that only grow, and the sign
//! is which of them is larger. `docs/research/orientation.md` says what
//! the printed figures show.

use super::super::ball::{cross, dot};
use super::{FAINT, Hull, Neighbours, Number, ROUND, Spot, Wide};
use core::cmp::Ordering;
use core::f64::consts::TAU;
use core::hint::black_box;
use std::vec::Vec;

/// The golden dots of the unit disk and, if `twins`, beside every tenth a
/// twin one float's step along the first axis.
fn dots(count: usize, twins: bool) -> Vec<[f64; 2]> {
    let mut dots: Vec<[f64; 2]> = (0..count)
        .map(|i| {
            let [turn, area] = crate::cover::golden(i as u64, count as u64);
            let (s, c) = (TAU * turn).sin_cos();
            let r = area.sqrt();
            [r * c, r * s]
        })
        .collect();
    if twins {
        for i in (0..count).step_by(10) {
            let [x, y] = dots[i];
            dots.push([f64::from_bits(x.to_bits() + 1), y]);
        }
    }
    dots
}

/// Each dot with three of its neighbours in turn about it: whether the
/// third lies outside the circle of the dot and the first two.
fn tests(points: &[[f64; 2]]) -> Vec<[usize; 4]> {
    let near = Neighbours::flat(points);
    let mut tests = Vec::new();
    for i in 0..points.len() {
        let ring = near.get(i);
        if ring.len() >= 3 {
            for j in 0..ring.len() {
                let next = |by: usize| ring[(j + by) % ring.len()];
                tests.push([i, next(0), next(1), next(2)]);
            }
        }
    }
    tests
}

/// The three squared lengths with the two dots each one's turn is taken of.
fn parts<T: Copy>(u: [T; 2], v: [T; 2], w: [T; 2]) -> [([T; 2], [[T; 2]; 2]); 3] {
    [(u, [v, w]), (v, [w, u]), (w, [u, v])]
}

/// The two sums in floats, from the rounded differences of the addresses:
/// the products counted for, then those counted against.
fn split(p: &[[f64; 2]], [a, b, c, d]: [usize; 4]) -> [f64; 2] {
    let rise = |q: usize| [p[q][0] - p[a][0], p[q][1] - p[a][1]];
    let mut sums = [0.0_f64; 2];
    for (h, [s, t]) in parts(rise(b), rise(c), rise(d)) {
        let high = h[0] * h[0] + h[1] * h[1];
        for product in [s[0] * t[1], -(s[1] * t[0])] {
            sums[usize::from(product < 0.0)] += high * product.abs();
        }
    }
    sums
}

/// The sign where the two sums stand further apart than they round.
fn settled([for_, against]: [f64; 2]) -> Option<f64> {
    let apart = for_ - against;
    (apart.abs() > 16.0 * ROUND * (for_ + against) + FAINT).then(|| apart.signum())
}

/// The finder's fastest test, as a face keeps it: the difference of the
/// two sums against sixteen roundings of their total.
fn fast(hull: &Hull, [a, b, c, d]: [usize; 4]) -> Option<f64> {
    let ((u, most), (v, more), (w, size)) = (hull.rise(b, a), hull.rise(c, a), hull.rise(d, a));
    let bound = [
        most[1] * more[2] + most[2] * more[1],
        most[2] * more[0] + most[0] * more[2],
        most[0] * more[1] + most[1] * more[0],
    ];
    let sum = dot(w, cross(u, v));
    (sum.abs() > 16.0 * ROUND * dot(size, bound) + FAINT).then(|| sum.signum())
}

/// Each coordinate as a whole number of steps of `2^-bits`.
fn placed(points: &[[f64; 2]], bits: i32) -> Vec<[i64; 2]> {
    let steps = 2.0_f64.powi(bits);
    (points.iter())
        .map(|p| p.map(|x| (x * steps).round() as i64))
        .collect()
}

/// The two sums in whole numbers, each in 128 bits. A difference is at
/// most `2^31`, so a squared length and a turn's two products are each at
/// most `2^63`, one term at most `2^126`, and three terms below `2^128`.
fn whole(p: &[[i64; 2]], [a, b, c, d]: [usize; 4]) -> Ordering {
    let rise = |q: usize| [p[q][0] - p[a][0], p[q][1] - p[a][1]];
    let mut sums = [0_u128; 2];
    for (h, [s, t]) in parts(rise(b), rise(c), rise(d)) {
        let high = u128::from(h[0].unsigned_abs().pow(2) + h[1].unsigned_abs().pow(2));
        for product in [s[0] * t[1], -(s[1] * t[0])] {
            sums[usize::from(product < 0)] += high * u128::from(product.unsigned_abs());
        }
    }
    sums[0].cmp(&sums[1])
}

/// The same sign another way: heights from the origin, signed, in 128 bits.
fn whole_signed(p: &[[i64; 2]], [a, b, c, d]: [usize; 4]) -> Ordering {
    let high = |q: usize| i128::from(p[q][0]).pow(2) + i128::from(p[q][1]).pow(2);
    let row = |q: usize| {
        [
            i128::from(p[q][0] - p[a][0]),
            i128::from(p[q][1] - p[a][1]),
            high(q) - high(a),
        ]
    };
    let (u, v, w) = (row(b), row(c), row(d));
    let det = w[0] * (u[1] * v[2] - u[2] * v[1])
        + w[1] * (u[2] * v[0] - u[0] * v[2])
        + w[2] * (u[0] * v[1] - u[1] * v[0]);
    det.cmp(&0)
}

/// The product of two 128-bit whole numbers, high half first.
fn wide(a: u128, b: u128) -> [u128; 2] {
    const LOW: u128 = u64::MAX as u128;
    let (a1, a0, b1, b0) = (a >> 64, a & LOW, b >> 64, b & LOW);
    let (ll, lh, hl, hh) = (a0 * b0, a0 * b1, a1 * b0, a1 * b1);
    let mid = (ll >> 64) + (lh & LOW) + (hl & LOW);
    [
        hh + (lh >> 64) + (hl >> 64) + (mid >> 64),
        (mid << 64) | (ll & LOW),
    ]
}

/// The two sums in whole numbers, each in two halves of 128 bits. A
/// difference is at most `2^63`, so a squared length and a turn's two
/// products are each at most `2^127`, one term at most `2^253`, and three
/// terms below `2^256`.
fn whole_twice(p: &[[i64; 2]], [a, b, c, d]: [usize; 4]) -> Ordering {
    let rise = |q: usize| [0, 1].map(|x| i128::from(p[q][x]) - i128::from(p[a][x]));
    let mut sums = [[0_u128; 2]; 2];
    for (h, [s, t]) in parts(rise(b), rise(c), rise(d)) {
        let high = h[0].unsigned_abs().pow(2) + h[1].unsigned_abs().pow(2);
        for (x, y, turned) in [(s[0], t[1], false), (s[1], t[0], true)] {
            let against = ((x < 0) != (y < 0)) != turned;
            let [more, less] = wide(high, x.unsigned_abs() * y.unsigned_abs());
            let sum = &mut sums[usize::from(against)];
            let (low, carry) = sum[1].overflowing_add(less);
            *sum = [sum[0] + more + u128::from(carry), low];
        }
    }
    sums[0].cmp(&sums[1])
}

fn sign(order: Ordering) -> f64 {
    match order {
        Ordering::Greater => 1.0,
        Ordering::Equal => 0.0,
        Ordering::Less => -1.0,
    }
}

/// Prints, for 100,000 dealt dots and for the same dots with twins, how
/// many side tests the two sums settle in floats beside the finder's own
/// tiers, and how the same sums read in whole numbers on two grids.
#[test]
#[ignore = "measured: side tests as two sums that only grow, in floats and in whole numbers"]
fn side_tests_read_as_splits() {
    for twins in [false, true] {
        let points = dots(100_000, twins);
        let (coarse, fine) = (placed(&points, 30), placed(&points, 62));
        let mut spots: Vec<Spot> = (points.iter())
            .map(|p| Spot::new([p[0], 0.0], [p[1], 0.0]))
            .collect();
        // placed() rounded a binary64 value to an integer. These particular
        // integers (not arbitrary 63-bit addresses) convert back exactly.
        // Only moved sites need a second address for the independent referee.
        let grid: Vec<_> = fine
            .iter()
            .enumerate()
            .map(|(i, p)| {
                let [x, y] = p.map(|n| n as f64 * 2.0_f64.powi(-62));
                if [x, y] == points[i] {
                    i
                } else {
                    spots.push(Spot::new([x, 0.0], [y, 0.0]));
                    spots.len() - 1
                }
            })
            .collect();
        let hull = Hull::new(&spots, false);
        let tests = tests(&points);
        let (mut pair, mut face, mut both, mut wider, mut least) = (0, 0, 0, 0, f64::INFINITY);
        let (mut moved, mut as_given, mut strayed, mut zeros, mut unopposed) = (0, 0, 0, 0, 0);
        for &test in &tests {
            let [a, b, c, d] = test;
            let exact = hull.side([a, b, c], d);
            zeros += usize::from(exact == 0.0);
            let sums = split(&points, test);
            let (by_pair, by_face) = (settled(sums), fast(&hull, test));
            for by in [by_pair, by_face].into_iter().flatten() {
                assert_eq!(by, exact, "{test:?}");
            }
            pair += usize::from(by_pair.is_some());
            face += usize::from(by_face.is_some());
            both += usize::from(by_pair.is_some() && by_face.is_some());
            if by_pair.is_some() {
                match crate::split::from_weights(sums[0], sums[1]) {
                    Some(odds) => least = least.min(odds.ln().abs()),
                    None => unopposed += 1,
                }
            } else {
                let wide = hull.lifted::<Wide>([a, b, c], d, [1.0; 4], ()).sign();
                assert!(wide.is_none_or(|sign| sign == exact), "{test:?}");
                wider += usize::from(wide.is_some());
            }
            let on_coarse = whole(&coarse, test);
            assert_eq!(on_coarse, whole_signed(&coarse, test), "{test:?}");
            moved += usize::from(sign(on_coarse) != exact);
            let on_grid = sign(whole_twice(&fine, test));
            let rounded = test.map(|i| grid[i]);
            if test == rounded {
                assert_eq!(on_grid, exact, "{test:?}");
                as_given += 1;
            } else {
                let [a, b, c, d] = rounded;
                assert_eq!(on_grid, hull.side([a, b, c], d), "{test:?} on grid");
                strayed += usize::from(on_grid != exact);
            }
        }
        std::println!(
            "{} dots{}: {} side tests, {zeros} exactly zero",
            points.len(),
            if twins { " with twins" } else { "" },
            tests.len()
        );
        std::println!(
            "  floats: the two sums settle {pair}, the face's kept parts {face}, both {both}; \
             {unopposed} have one sum empty, least log odds of the rest {least:.3e}; twice the \
             width settles {wider} of the {} left",
            tests.len() - pair
        );
        std::println!(
            "  whole numbers: at 2^31 steps a side every sign agrees with the signed sum and \
             {moved} differ from the dots as given; at 2^63 steps every sign agrees with the \
             exact test on the grid, {as_given} tests are unchanged by placement, and of the \
             other {} tests {strayed} signs differ from the dots as given",
            tests.len() - as_given
        );
    }
}

/// One pass of a way of reading the side tests over the dots with twins,
/// for counting what it costs beside the pass that reads nothing.
fn cost(read: impl Fn(&Hull, &[[i64; 2]], &[[i64; 2]], [usize; 4]) -> f64) {
    let points = dots(100_000, true);
    let spots: Vec<Spot> = (points.iter())
        .map(|p| Spot::new([p[0], 0.0], [p[1], 0.0]))
        .collect();
    let hull = Hull::new(&spots, false);
    let tests = tests(&points);
    let (coarse, fine) = (placed(&points, 30), placed(&points, 62));
    let mut sum = 0.0;
    for _ in 0..16 {
        for &test in &tests {
            sum += read(&hull, &coarse, &fine, black_box(test));
        }
    }
    std::println!(
        "{} side tests sixteen times, signs summing to {sum}",
        tests.len()
    );
}

#[test]
#[ignore = "measured: the cost of reading no side test"]
fn side_tests_cost_none() {
    cost(|_, _, _, test| test[0] as f64 * 0.0);
}

#[test]
#[ignore = "measured: the cost of the finder's exact side test"]
fn side_tests_cost_finder() {
    cost(|hull, _, _, [a, b, c, d]| hull.side([a, b, c], d));
}

#[test]
#[ignore = "measured: the cost of the two sums in 128 bits"]
fn side_tests_cost_whole() {
    cost(|_, coarse, _, test| sign(whole(coarse, test)));
}

#[test]
#[ignore = "measured: the cost of the two sums in twice 128 bits"]
fn side_tests_cost_whole_twice() {
    cost(|_, _, fine, test| sign(whole_twice(fine, test)));
}
