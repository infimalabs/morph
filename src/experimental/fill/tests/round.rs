//! The cut of a cell once round, by half planes in the order of their
//! turns, held to the cut that meets every corner at every half plane. The
//! sets here are those on which the two could part: ties and near-ties in
//! direction, repeats, the starting square's own sides, many lines through
//! one point, and half planes that leave nothing.

use crate::experimental::fill::{Round, SQUARE, Turn, between, clip_half_plane};
use core::f64::consts::TAU;
use std::{vec, vec::Vec};

/// A half plane `[a, b, c]` keeps the points where `a x + b y + c` is not
/// positive.
type Cut = [f64; 3];

fn past(cut: Cut) -> impl Fn([f64; 2]) -> f64 {
    move |[x, y]| cut[0] * x + cut[1] * y + cut[2]
}

/// The square cut once round by `cuts`, in the order of their turns.
fn once_round(cuts: &[Cut]) -> Vec<[f64; 2]> {
    let mut order = Vec::new();
    Turn::sort(&mut order, cuts, [0, 1]);
    let mut round = Round::<[f64; 2]>::default();
    round.start(SQUARE);
    for &(turn, at) in &order {
        let past = past(cuts[at]);
        round.clip(turn, None, |_, x| past(x), between);
    }
    round.corners().collect()
}

/// The square cut by each of `cuts` as it comes, every corner met at
/// every cut.
fn corner_by_corner(cuts: impl Iterator<Item = Cut>) -> Vec<[f64; 2]> {
    let (mut polygon, mut spare) = (SQUARE.to_vec(), Vec::new());
    for cut in cuts {
        clip_half_plane(&mut polygon, &mut spare, None, past(cut));
    }
    polygon
}

fn area(polygon: &[[f64; 2]]) -> f64 {
    let twice: f64 = (polygon.iter().zip(polygon.iter().cycle().skip(1)))
        .map(|(a, b)| a[0] * b[1] - a[1] * b[0])
        .sum();
    twice / 2.0
}

/// How far the polygon's farthest corner lies from the square's centre.
fn reach(polygon: &[[f64; 2]]) -> f64 {
    polygon
        .iter()
        .fold(0.0, |most, p| p[0].hypot(p[1]).max(most))
}

/// Shares of one from a fixed xorshift stream.
fn shares(seed: u64) -> impl FnMut() -> f64 {
    let mut state = seed;
    move || {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        (state >> 11) as f64 / (1u64 << 53) as f64
    }
}

/// Asserts that the square cut once round by `cuts` is the cell they
/// leave when each is met corner by corner, listed either way: the same
/// farthest corner and area. It lies past none of them and has no more
/// corners than they and the square give it.
#[track_caller]
fn agree(cuts: &[Cut]) {
    let swept = once_round(cuts);
    let count = cuts.len();
    for met in [
        corner_by_corner(cuts.iter().copied()),
        corner_by_corner(cuts.iter().rev().copied()),
    ] {
        let (ours, theirs) = (area(&swept), area(&met));
        assert!(
            (ours - theirs).abs() <= 1e-12,
            "{count} cuts: area {ours} against {theirs}"
        );
        let (ours, theirs) = (reach(&swept), reach(&met));
        assert!(
            (ours - theirs).abs() <= 1e-12,
            "{count} cuts: farthest corner {ours} against {theirs}"
        );
    }
    assert!(swept.len() <= count + 4, "{count} cuts: {}", swept.len());
    for &corner in &swept {
        for &cut in cuts {
            let size = cut[0].abs() + cut[1].abs() + cut[2].abs();
            assert!(
                past(cut)(corner) <= 1e-12 * size,
                "{count} cuts: {corner:?} lies past {cut:?}"
            );
        }
    }
}

#[test]
fn parallel_and_repeated_cuts_leave_the_cell_cut_corner_by_corner() {
    let directions = [
        [1.0, 0.0],
        [1.0, 1.0],
        [-2.0, 1.0],
        [0.0, -1.0],
        [3.0, -4.0],
        [-1.0, -1.0],
    ];
    for count in 1..=directions.len() {
        let mut cuts = Vec::new();
        for &[a, b] in &directions[..count] {
            for c in [-1.5, -0.5, -0.5, -1.0] {
                // The same line twice over: as it is, and at another scale.
                cuts.extend([[a, b, c], [2.0 * a, 2.0 * b, 2.0 * c]]);
            }
        }
        agree(&cuts);
    }
}

#[test]
fn cuts_along_the_squares_own_sides_leave_the_cell_cut_corner_by_corner() {
    // On each side, inside it and beyond it.
    for offset in [-2.0, -1.0, -3.0] {
        let sides = [
            [1.0, 0.0, offset],
            [0.0, 1.0, offset],
            [-1.0, 0.0, offset],
            [0.0, -1.0, offset],
        ];
        for count in 1..=4 {
            agree(&sides[..count]);
            agree(&sides[4 - count..]);
        }
        // With slants that take one corner, touch another and take a third.
        let mut cuts = sides.to_vec();
        cuts.extend([[1.0, 1.0, -3.0], [-1.0, 1.0, -4.0], [1.0, -1.0, -2.0]]);
        agree(&cuts);
    }
}

#[test]
fn cuts_through_one_point_leave_the_cell_cut_corner_by_corner() {
    // Lines through one point in whole-number directions, keeping the
    // centre: every one more passes through the cell's corner there.
    let through = [0.5, 0.25];
    let mut cuts = Vec::new();
    for a in -3..=3 {
        for b in -3..=3 {
            let (a, b) = (f64::from(a), f64::from(b));
            let c = -(a * through[0] + b * through[1]);
            if c < 0.0 {
                cuts.push([a, b, c]);
                agree(&cuts);
            }
        }
    }
    // Four square-grid sites share a Voronoi corner, three on a triangular
    // grid. One site's cuts compare it with the other sites at that corner.
    for rings in 1..=4 {
        let about = (-rings..=rings)
            .flat_map(|i| (-rings..=rings).map(move |j| (f64::from(i), f64::from(j))))
            .filter(|&at| at != (0.0, 0.0));
        let midway = |d: [f64; 2]| [d[0], d[1], -(d[0] * d[0] + d[1] * d[1]) / 2.0];
        let square: Vec<Cut> = (about.clone())
            .map(|(i, j)| midway([0.25 * i, 0.25 * j]))
            .collect();
        agree(&square);
        let triangular: Vec<Cut> = about
            .map(|(i, j)| midway([0.25 * (i + 0.5 * j), 0.25 * 0.75_f64.sqrt() * j]))
            .collect();
        agree(&triangular);
    }
}

#[test]
fn cuts_tangent_to_one_circle_leave_the_cell_cut_corner_by_corner() {
    for count in [3, 4, 5, 8, 64, 360] {
        let cuts: Vec<Cut> = (0..count)
            .map(|i| {
                let turn = TAU * f64::from(i) / f64::from(count);
                [turn.cos(), turn.sin(), -0.2]
            })
            .collect();
        agree(&cuts);
    }
}

#[test]
fn cuts_a_rounding_apart_in_direction_leave_the_cell_cut_corner_by_corner() {
    for step in [1e-16, 1e-12, 1e-9] {
        // About each eighth of the round, where the order of turns is
        // read from another pair of coordinates.
        for eighth in 0..8 {
            let cuts: Vec<Cut> = (0..40)
                .map(|i| {
                    let turn = TAU / 8.0 * f64::from(eighth) + step * f64::from(i - 20);
                    let depth = 0.3 + 0.001 * f64::from((i * 7) % 13);
                    [turn.cos(), turn.sin(), -depth]
                })
                .collect();
            agree(&cuts);
        }
    }
}

#[test]
fn cuts_that_leave_nothing_leave_nothing() {
    // Two that face each other across a gap, one beyond the square, and
    // three that hold no point in common though each two do.
    for cuts in [
        vec![[1.0, 0.0, 1.0], [-1.0, 0.0, 1.0]],
        vec![[-1.0, 0.0, 3.0]],
        vec![[1.0, 0.0, 0.5], [0.0, 1.0, 0.5], [-1.0, -1.0, 0.0]],
    ] {
        assert!(once_round(&cuts).is_empty(), "{cuts:?}");
        agree(&cuts);
    }
    // Two that share their line leave it, and two such pairs one point.
    let mut cuts = vec![[1.0, 0.0, -1.0], [-1.0, 0.0, 1.0]];
    agree(&cuts);
    assert_eq!(reach(&once_round(&cuts)), 5.0_f64.sqrt());
    cuts.extend([[0.0, 1.0, -0.5], [0.0, -1.0, 0.5]]);
    agree(&cuts);
    assert_eq!(reach(&once_round(&cuts)), 1.25_f64.sqrt());
}

#[test]
fn cuts_from_a_fixed_stream_leave_the_cell_cut_corner_by_corner() {
    let mut share = shares(3);
    for trial in 0..300_usize {
        // Every other set may leave nothing.
        let [near, span] = [[-0.05, -2.5], [0.5, -1.5]][trial % 2];
        let cuts: Vec<Cut> = (0..1 + trial % 40)
            .map(|_| {
                let turn = TAU * share();
                [turn.cos(), turn.sin(), near + span * share()]
            })
            .collect();
        agree(&cuts);
    }
}
