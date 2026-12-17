//! Which deals can grow by similar cells? See `docs/research/phase/nested-centres.md`.

use super::{Cover, ball_radii, closest_pair, cover, dot};
use crate::experimental::fill::{cut, flat_neighbours};
use crate::ring::Golden;
use std::{println, vec::Vec};

// Keep endpoints and twice each midpoint exact until the whole split is done.
// L -> LSLSL, S -> LSL. Both words keep the parent's midpoint.
fn split(left: Golden, length: Golden, long: bool, levels: usize, dots: &mut Vec<Golden>) {
    let twice = left.checked_add(left).unwrap();
    let centre = twice.checked_add(length).unwrap();
    if levels == 0 {
        dots.push(centre);
        return;
    }
    let shrink = if long {
        Golden([-3, 2])
    } else {
        Golden([2, -1])
    };
    let unit = length.checked_mul(shrink).unwrap();
    let short = unit.checked_mul(Golden([-1, 1])).unwrap();
    let mut edge = left;
    let middle = if long { 2 } else { 1 };
    for i in 0..=2 * middle {
        let width = if i % 2 == 0 { unit } else { short };
        if i == middle {
            let child = edge.checked_add(edge).unwrap().checked_add(width);
            assert_eq!(child, Some(centre));
        }
        split(edge, width, i % 2 == 0, levels - 1, dots);
        edge = edge.checked_add(width).unwrap();
    }
    assert_eq!(edge, left.checked_add(length).unwrap());
}

/// Clip to the actual square rather than the disk or a sampled grid.
pub(super) fn square(dots: &[[f64; 2]]) -> [f64; 2] {
    let near = flat_neighbours(dots).unwrap();
    let (mut cell, mut spare) = (Vec::new(), Vec::new());
    let mut hole = 0.0_f64;
    for (i, &p) in dots.iter().enumerate() {
        cell.clear();
        cell.extend([[0., 0.], [1., 0.], [1., 1.], [0., 1.]]);
        for &j in near.fan(i).0 {
            cut(&mut cell, &mut spare, p, dots[j]);
        }
        for &[x, y] in &cell {
            hole = hole.max((x - p[0]).hypot(y - p[1]));
        }
    }
    [closest_pair(dots), hole].map(|d| d * (dots.len() as f64).sqrt())
}

#[test]
#[ignore = "measures marked cells in the ball and a centre-preserving substitution on the square"]
fn crystal_cells_and_a_golden_split() {
    for n in [512, 4096] {
        let shares: Vec<_> = cover::crystal(n).collect();
        let ball = Cover::new(&shares);
        let mut shapes = Vec::with_capacity(shares.len());
        let mut steps = Vec::new();
        for (i, outer) in ball_radii(&ball.points).unwrap().into_iter().enumerate() {
            // A face with its perpendicular foot on it is intrinsic to the
            // marked cell. Its midpoint v/2 must pass every other cut w.
            assert!(2. * outer < 3. * ball.spacing);
            steps.clear();
            steps.extend(ball.steps(i));
            steps.sort_unstable_by(|&a, &b| dot(a, a).total_cmp(&dot(b, b)));
            let mut feet = steps.iter().enumerate().filter_map(|(j, &v)| {
                let inside = steps[..j].iter().all(|&w| dot(v, w) < dot(w, w));
                inside.then(|| dot(v, v).sqrt() * ball.spacing / (2. * outer))
            });
            shapes.push([feet.next().unwrap(), feet.next().unwrap()]);
        }
        shapes.sort_unstable_by(|a, b| a[0].total_cmp(&b[0]));
        let mut gap = 1.0_f64;
        for (i, &[x, y]) in shapes.iter().enumerate() {
            for &[u, v] in &shapes[i + 1..] {
                if u - x >= gap {
                    break;
                }
                gap = gap.min((u - x).max((v - y).abs()));
            }
        }
        assert!(gap > 1e-10);
        println!("crystal {n}: all shapes distinct at 1e-10; least gap {gap:e}");
    }
    for levels in [2, 3] {
        let mut marks = Vec::new();
        split(Golden::default(), Golden([1, 0]), true, levels, &mut marks);
        let mut dots: Vec<_> = marks
            .iter()
            .flat_map(|x| marks.iter().map(move |y| [x.value() / 2., y.value() / 2.]))
            .collect();
        let n = dots.len();
        let [pair, hole] = square(&dots);
        // No two short intervals meet; the outermost intervals are long.
        let long = Golden::PHI.powi(-3 * levels as i32) * marks.len() as f64;
        assert!((pair - long * Golden::PHI / 2.).abs() < 1e-9);
        assert!((hole - long / core::f64::consts::SQRT_2).abs() < 1e-9);
        println!("split {n}: pair {pair:.6}, hole {hole:.6}");
        for (i, p) in dots.iter_mut().enumerate() {
            *p = cover::golden(i as u64, n as u64);
        }
        let [pair, hole] = square(&dots);
        println!("golden {n}: pair {pair:.6}, hole {hole:.6}");
    }
}
