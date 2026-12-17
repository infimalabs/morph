//! A proposed Delaunay fan from the return counts of the golden turn.
//! Inversion about site p sends its bisectors to points v=(q-p)/|q-p|²:
//! its cuts are 2(x-p)·v ≤ 1. Only vertices of the convex hull of the v's
//! and zero supply sides. Zero on that hull marks the open end at the rim.
//! This construction only proposes faces; `certify` uses the original dots.

use super::{FAINT, Neighbours, cross, dot};
use std::{vec, vec::Vec};

type Point = [f64; 2];

fn fan(points: &[Point], i: usize, gaps: &[usize]) -> Vec<isize> {
    let p = points[i];
    let mut v = vec![([0., 0.], 0)];
    for &gap in gaps {
        for d in [gap as isize, -(gap as isize)] {
            if let Some(q) = points.get(i.wrapping_add_signed(d)) {
                let (x, y) = (q[0] - p[0], q[1] - p[1]);
                let length2 = x * x + y * y;
                v.push(([x / length2, y / length2], d));
            }
        }
    }
    v.sort_unstable_by(|a, b| a.0[0].total_cmp(&b.0[0]).then(a.0[1].total_cmp(&b.0[1])));
    let mut ring: Vec<usize> = Vec::new();
    for pass in 0..2 {
        let start = ring.len();
        for k in 0..v.len() {
            let k = if pass == 0 { k } else { v.len() - 1 - k };
            while ring.len() >= start + 2 {
                let [a, b] = [ring[ring.len() - 2], ring[ring.len() - 1]].map(|j| v[j].0);
                let c = v[k].0;
                if (b[0] - a[0]) * (c[1] - a[1]) > (b[1] - a[1]) * (c[0] - a[0]) {
                    break;
                }
                ring.pop();
            }
            ring.push(k);
        }
        ring.pop();
    }
    let mut offsets: Vec<_> = ring.into_iter().map(|k| v[k].1).collect();
    if let Some((start, _)) = offsets.iter().enumerate().min_by_key(|&(_, d)| *d) {
        offsets.rotate_left(start);
    }
    offsets
}

/// Neighbour offsets are usually constant for an interval of ranks. Try
/// the same fan between matching endpoints, bisecting where they differ.
/// No claim of monotonicity: every copied fan must pass the same proof.
fn propose(
    points: &[Point],
    gaps: &[usize],
    ids: &mut [usize],
    fans: &mut Vec<Vec<isize>>,
    lo: usize,
    hi: usize,
) {
    if hi <= lo + 1 {
        return;
    }
    if ids[lo] == ids[hi] {
        let id = ids[lo];
        ids[lo + 1..hi].fill(id);
    } else {
        let mid = lo + (hi - lo) / 2;
        let f = fan(points, mid, gaps);
        ids[mid] = if fans[ids[lo]] == f {
            ids[lo]
        } else if fans[ids[hi]] == f {
            ids[hi]
        } else {
            fans.push(f);
            fans.len() - 1
        };
        propose(points, gaps, ids, fans, lo, mid);
        propose(points, gaps, ids, fans, mid, hi);
    }
}

/// Strict left turn, only when floating arithmetic proves the sign. Dots
/// are in the unit disk; FAINT also covers lost subnormal products.
fn left(a: Point, b: Point, c: Point) -> bool {
    let x = (b[0] - a[0]) * (c[1] - a[1]);
    let y = (b[1] - a[1]) * (c[0] - a[0]);
    x - y > 8. * f64::EPSILON * (x.abs() + y.abs()) + FAINT
}

/// d strictly outside the circle through anticlockwise a,b,c. Subtract
/// the tangent plane at a before lifting, with the same determinant and
/// absolute product bound as Hull::sees. An uncertain sign refuses the fan.
fn outside(a: Point, b: Point, c: Point, d: Point) -> bool {
    let [u, v, w] = [b, c, d].map(|p| {
        let x = p[0] - a[0];
        let y = p[1] - a[1];
        [x, y, x * x + y * y]
    });
    let det = dot(w, cross(u, v));
    let size = [0, 1, 2].map(|k| {
        let i = (k + 1) % 3;
        let j = (k + 2) % 3;
        (u[i] * v[j]).abs() + (u[j] * v[i]).abs()
    });
    det > 16. * f64::EPSILON * dot(w.map(f64::abs), size) + FAINT
}

/// Each positive triangle occurs with the same three vertices in all its
/// fans. Interior directed edges cancel in the sum of their boundaries.
/// Every boundary cycle turns strictly left; exactly one lexicographic
/// minimum across them means one cycle making one turn, a convex polygon.
/// Its winding number counts the positive triangles covering a generic
/// point: once inside, never outside. Thus this is a triangulation, not
/// merely a list of locally plausible neighbours. Its paraboloid lift is
/// convex across every interior edge, hence convex along every line in
/// the polygon. Its faces are supporting planes (empty circles).
fn boundary_at(
    points: &[Point],
    ids: &[usize],
    fans: &[Vec<isize>],
    i: usize,
) -> Result<usize, usize> {
    let mut minima = 0;
    let f = &fans[ids[i]];
    if f.len() < 3 {
        return Err(i);
    }
    let index = |d| i.wrapping_add_signed(d);
    for (s, &gap) in f.iter().enumerate() {
        let before = f[(s + f.len() - 1) % f.len()];
        let after = f[(s + 1) % f.len()];
        let j = index(gap);
        let (a, b) = (index(before), index(after));
        if [a, b, j].iter().any(|&k| k >= points.len()) {
            return Err(i);
        }
        if gap == 0 {
            if !left(points[a], points[i], points[b]) {
                return Err(i);
            }
            minima += usize::from(points[i] < points[a] && points[i] < points[b]);
            continue;
        }
        if gap < 0 {
            continue;
        }
        let other = &fans[ids[j]];
        let t = other.iter().position(|&d| d == -gap).ok_or(j)?;
        let relative = |d| if d == 0 { 0 } else { d - gap };
        if other[(t + other.len() - 1) % other.len()] != relative(after)
            || other[(t + 1) % other.len()] != relative(before)
        {
            return Err(j);
        }
        if after > 0 && !left(points[i], points[j], points[b]) {
            return Err(i);
        }
        if after != 0 && before != 0 && !outside(points[i], points[j], points[b], points[a]) {
            return Err(i);
        }
    }
    // A spurious edge pointing to an earlier rank must not escape the
    // check just because its other endpoint never named this site.
    for &d in f.iter().filter(|&&d| d < 0) {
        let j = index(d);
        if !fans[ids[j]].contains(&-d) {
            return Err(j);
        }
    }
    Ok(minima)
}

/// Rounding can interrupt a run of identical fans. On a failed edge,
/// propose its endpoints from their own sites rather than their ranks'
/// shared template. If that changes the mesh, certify it again in full;
/// an unchanged failed edge cannot be repaired by the return counts.
fn certify(
    points: &[Point],
    gaps: &[usize],
    ids: &mut [usize],
    fans: &mut Vec<Vec<isize>>,
) -> bool {
    let mut minima = 0;
    let mut repaired = false;
    let mut sites = 0..points.len();
    let mut revisit = Vec::new();
    while let Some(i) = revisit.pop().or_else(|| sites.next()) {
        match boundary_at(points, ids, fans, i) {
            Ok(n) => minima += n,
            Err(j) => {
                let mut changed = false;
                for k in core::iter::once(i).chain((i != j).then_some(j)) {
                    let direct = fan(points, k, gaps);
                    if direct != fans[ids[k]] {
                        ids[k] = fans.len();
                        fans.push(direct);
                        changed = true;
                        // Previously checked stars can name k only at a
                        // return gap. Later stars have yet to be checked.
                        revisit.extend(
                            core::iter::once(k)
                                .chain(
                                    gaps.iter()
                                        .flat_map(|&g| [k.wrapping_sub(g), k.wrapping_add(g)]),
                                )
                                .filter(|&site| site < sites.start),
                        );
                    }
                }
                if !changed {
                    return false;
                }
                repaired = true;
            }
        }
    }
    if repaired {
        (0..points.len()).try_fold(0, |n, i| boundary_at(points, ids, fans, i).map(|m| n + m))
            == Ok(1)
    } else {
        minima == 1
    }
}

pub(super) fn neighbours(points: &[Point]) -> Option<Neighbours> {
    let n = points.len();
    // The sign bounds below were derived for disk-sized coordinates.
    // Two copies of one site share a cell and are not neighbours.
    if points.iter().flatten().any(|x| x.abs() > 1.) || (n == 2 && points[0] == points[1]) {
        return None;
    }
    if n <= 2 {
        return Some(Neighbours::from_pairs(
            n,
            if n == 2 { &[[0, 1], [1, 0]] } else { &[] },
            if n == 2 { &[false; 2] } else { &[] },
        ));
    }
    let mut gaps = Vec::new();
    let (mut lo, mut hi) = (1usize, 2usize);
    while lo < n {
        gaps.push(lo);
        (lo, hi) = (hi, lo.saturating_add(hi));
    }
    let mut fans = vec![fan(points, 0, &gaps), fan(points, n - 1, &gaps)];
    let mut ids = vec![0; n];
    ids[n - 1] = 1;
    propose(points, &gaps, &mut ids, &mut fans, 0, n - 1);
    if !certify(points, &gaps, &mut ids, &mut fans) {
        return None;
    }
    let mut spans = Vec::with_capacity(n);
    let mut list = Vec::with_capacity(6 * n);
    let mut lower = Vec::with_capacity(6 * n);
    for (i, id) in ids.into_iter().enumerate() {
        let start = list.len();
        // A fan turns anticlockwise; the list turns back, and each of its
        // neighbours closes a lower face with the next unless the rim, the
        // fan's zero, lies between them.
        let fan = &fans[id];
        for (s, &d) in fan.iter().enumerate().rev() {
            if d != 0 {
                list.push(i.wrapping_add_signed(d));
                lower.push(fan[(s + fan.len() - 1) % fan.len()] != 0);
            }
        }
        spans.push([start, list.len()]);
    }
    Some(Neighbours {
        spans,
        list,
        lower,
        turned: false,
        deep: false,
    })
}
