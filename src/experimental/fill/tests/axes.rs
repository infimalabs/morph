//! The flat disk reader when the axes are negated or exchanged: one cell of
//! a dealt disk read in the eight frames that move no coordinate off its
//! float, beside the same cell worked from every site in twice the digits.

use crate::cover;
use crate::experimental::fill::hull::{
    Neighbours, less2, product2, quotient2, sum2, two_difference,
};
use crate::experimental::fill::radii;
use core::f64::consts::TAU;
use std::println;
use std::vec::Vec;

/// A number as a float and what the float leaves of it.
type Two = [f64; 2];

fn dot(a: [Two; 2], b: [Two; 2]) -> Two {
    sum2(product2(a[0], b[0]), product2(a[1], b[1]))
}

/// The cell of `points[owner]` worked from every other point: the two
/// points whose lines meet at its farthest corner, and that corner's
/// distance. A corner is the centre of the circle through the owner and
/// two others that no point lies inside; the cell must close without
/// reaching the circle.
fn farthest_corner(points: &[[f64; 2]], owner: usize) -> ([usize; 2], Two) {
    let p = points[owner];
    let offsets: Vec<[Two; 2]> = (points.iter())
        .map(|q| [0, 1].map(|k| two_difference(q[k], p[k])))
        .collect();
    let squares: Vec<Two> = offsets.iter().map(|&d| dot(d, d)).collect();
    let mut nearest: Vec<usize> = (0..points.len()).filter(|&i| i != owner).collect();
    nearest.sort_by(|&a, &b| squares[a][0].total_cmp(&squares[b][0]));
    nearest.truncate(32);
    let mut corners: Vec<([usize; 2], Two)> = Vec::new();
    for (place, &a) in nearest.iter().enumerate() {
        for &b in &nearest[..place] {
            let (d, e) = (offsets[a], offsets[b]);
            let twice = less2(product2(d[0], e[1]), product2(d[1], e[0]));
            let twice = sum2(twice, twice);
            if twice[0] == 0. {
                continue;
            }
            // The centre, from the owner, of the circle through all three.
            let centre = [
                less2(product2(e[1], squares[a]), product2(d[1], squares[b])),
                less2(product2(d[0], squares[b]), product2(e[0], squares[a])),
            ]
            .map(|v| quotient2(v, twice));
            let empty = (0..points.len()).all(|i| {
                let reach = dot(centre, offsets[i]);
                let past = less2(sum2(reach, reach), squares[i]);
                i == a || i == b || past[0] < 0. || (past[0] == 0. && past[1] <= 0.)
            });
            if empty {
                let from_middle = [0, 1].map(|k| p[k] + centre[k][0]);
                assert!(from_middle[0].hypot(from_middle[1]) < 1.);
                corners.push(([a.min(b), a.max(b)], dot(centre, centre)));
            }
        }
    }
    // A closed cell has as many corners as edges, each point on two.
    let mut ends: Vec<usize> = corners.iter().flat_map(|&(pair, _)| pair).collect();
    ends.sort_unstable();
    assert!(corners.len() >= 3 && ends.chunks_exact(2).all(|two| two[0] == two[1]));
    ends.dedup();
    assert_eq!(ends.len(), corners.len());
    let (pair, square) = (corners.into_iter())
        .max_by(|a, b| a.1[0].total_cmp(&b.1[0]))
        .unwrap();
    let root = square[0].sqrt();
    let rest = less2(square, product2([root, 0.], [root, 0.]));
    (pair, sum2([root, 0.], [rest[0] / (2. * root), 0.]))
}

/// Prints dot 2,960 of the 4,096-dot plastic disk as the reader has it in
/// each of the eight frames, in units of the last digit from the farthest
/// corner worked in twice the digits. The neighbours the reader cuts by,
/// the corner that decides and the reading itself, to the last digit,
/// are the same in every frame.
#[test]
#[ignore = "measured: cargo test --release --features experimental --lib one_cell_in_the_eight_axis_frames -- --ignored --nocapture"]
fn one_cell_in_the_eight_axis_frames() {
    let (count, owner) = (4096, 2960);
    let dealt: Vec<[f64; 2]> = (0..count)
        .map(|i| {
            let [turn, area, _] = cover::plastic(i, count);
            let (sin, cos) = (turn * TAU).sin_cos();
            [cos, sin].map(|x| x * area.sqrt())
        })
        .collect();
    let mut seen: Option<(Vec<usize>, [usize; 2], u64)> = None;
    for exchange in [false, true] {
        for signs in [[1., 1.], [-1., 1.], [1., -1.], [-1., -1.]] {
            let points: Vec<[f64; 2]> = (dealt.iter())
                .map(|&[x, y]| {
                    let [x, y] = [signs[0] * x, signs[1] * y];
                    if exchange { [y, x] } else { [x, y] }
                })
                .collect();
            let got = radii(&points).unwrap()[owner];
            let mut cut_by = Neighbours::flat(&points).get(owner).to_vec();
            cut_by.sort_unstable();
            let (pair, want) = farthest_corner(&points, owner);
            let step = got.next_up() - got;
            let units = less2([got, 0.], want)[0] / step;
            println!(
                "axes {}{signs:?}: {:016x}, {units:+.2} units from {:016x}; cut by {cut_by:?}, farthest between {pair:?}",
                if exchange { "exchanged " } else { "" },
                got.to_bits(),
                want[0].to_bits(),
            );
            let here = (cut_by, pair, got.to_bits());
            assert_eq!(seen.get_or_insert_with(|| here.clone()), &here);
        }
    }
}
