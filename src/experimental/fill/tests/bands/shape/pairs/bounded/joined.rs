//! Keep the third-by-half rectangles. Change only how their edges meet.

use super::{Layout, PLASTIC, Point, SWAPPED, faces, measure, shares};
use std::println;

// Normal, increasing first share, increasing second share. Each signed
// number names one of the three world axes. Read the lower row first.
type Frame = [i8; 3];
const NET: [Frame; 6] = [
    [1, 2, 3],
    [2, -1, 3],
    [-1, -2, 3],
    [3, 2, -1],
    [-3, -2, -1],
    [-2, 3, -1],
];

fn right(i: usize) -> usize {
    if i % 3 == 2 { i - 2 } else { i + 1 }
}

fn exits(net: &[Frame; 6], i: usize) -> [(usize, Frame); 2] {
    let [n, e, u] = net[i];
    [(right(i), [e, -n, u]), ((i + 3) % 6, [u, e, -n])]
}

fn joins(net: &[Frame; 6]) -> usize {
    (0..6)
        .flat_map(|i| exits(net, i))
        .filter(|&(j, next)| net[j] == next)
        .count()
}

// A signed permutation of space fixes the first frame. Each next normal
// has four perpendicular first axes and two signs for the remaining axis.
fn search(net: &mut [Frame; 6], i: usize, histogram: &mut [usize; 13]) {
    if i == net.len() {
        histogram[joins(net)] += 1;
        return;
    }
    const AXES: [i8; 6] = [1, -1, 2, -2, 3, -3];
    for n in AXES {
        if net[..i].iter().any(|f| f[0] == n) {
            continue;
        }
        for e in AXES {
            if e.abs() != n.abs() {
                let u = 6 - n.abs() - e.abs();
                for up in [u, -u] {
                    net[i] = [n, e, up];
                    search(net, i + 1, histogram);
                }
            }
        }
    }
}

fn tile([u, v, _]: Point) -> (usize, [f64; 2]) {
    let ([col, row], at) = faces::patch_of([u, v]);
    (3 * row + col, at)
}

fn orient(i: usize, at: [f64; 2]) -> Point {
    let [x, y, z] = faces::face(at);
    let mut p = [0.; 3];
    for (axis, value) in NET[i].into_iter().zip([z, x, y]) {
        p[axis.unsigned_abs() as usize - 1] = f64::from(axis.signum()) * value;
    }
    p
}

fn place(dot: Point) -> Point {
    let (i, at) = tile(dot);
    let radius = dot[2].cbrt();
    orient(i, at).map(|x| radius * x)
}

/// Count a crowded dot by its nearest neighbour, not by which of several
/// seam bands contains it. Tile labels come from the shares even at corners.
pub(super) fn link(a: Point, b: Point) -> usize {
    let (i, j) = (tile(a).0, tile(b).0);
    let meets = |a, b| exits(&NET, a).contains(&(b, NET[b]));
    if i == j {
        0
    } else if meets(i, j) || meets(j, i) {
        1
    } else {
        2
    }
}

#[test]
fn five_edges_meet_in_order_including_the_wrap() {
    let mut count = 0;
    for i in 0..6 {
        for (j, axis) in [(right(i), 0), ((i + 3) % 6, 1)] {
            if [-0.75, 0.5].into_iter().all(|t| {
                let mut at = [t; 2];
                at[axis] = 1.;
                let a = orient(i, at);
                at[axis] = -1.;
                let b = orient(j, at);
                (0..3).all(|k| (a[k] - b[k]).abs() < 1e-14)
            }) {
                count += 1;
            }
        }
    }
    assert_eq!(count, 5);
    assert_eq!(joins(&NET), count);
}

#[test]
#[ignore = "exhaust the cube layouts and read the three whole balls"]
fn five_joins() {
    let mut histogram = [0; 13];
    let mut net = NET;
    search(&mut net, 1, &mut histogram);
    println!("layouts by joins: {histogram:?}");
    assert_eq!(histogram.iter().sum::<usize>(), 120 * 8usize.pow(5));
    assert_eq!(histogram.iter().rposition(|&n| n > 0), Some(joins(&NET)));
    for (n, separate) in [(100_000, 2772), (256_000, 5259), (1_048_576, 13324)] {
        let dots = shares(PLASTIC, SWAPPED, n);
        let prediction = f64::from(separate) * 7. / 12.;
        println!("{n} predicted crowded {prediction:.2}");
        let points = dots.iter().copied().map(place).collect();
        let share = prediction / n as f64;
        measure("exchange", Layout::Joined, &dots, points, share);
    }
}
