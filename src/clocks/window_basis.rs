//! Enumerate a finite box on the binary reading grids. Floating point chooses
//! unimodular column operations, never whether a lattice point is admitted.
use super::{MOST, MOST_CELLS, dot};
use std::vec::Vec;
pub(super) type Candidate<const D: usize> = ([i128; D], [i64; D]);

type Matrix<const D: usize> = [[f64; D]; D];

fn inner<const D: usize>(a: [f64; D], b: [f64; D]) -> f64 {
    a.into_iter().zip(b).map(|(x, y)| x * y).sum()
}

// Modified Gram-Schmidt on the scaled columns. Update integer addresses
// before recomputing their readings: subtracting nearly parallel floating
// columns instead loses the climb of the small steps.
fn reduce<const D: usize>(
    cols: &mut [[i64; D]; D],
    forms: &[[i64; D]; D],
    sides: [f64; D],
) -> Option<()> {
    let mut k = 2;
    let mut rounds = 0;
    while k < D {
        rounds += 1;
        if rounds > 4096 * D {
            return None;
        }
        let mut ortho: Matrix<D> = [[0.0; D]; D];
        let mut norm = [0.0; D];
        let mut mu = [0.0; D];
        for i in 1..=k {
            let mut v = core::array::from_fn(|r| dot(forms[r], cols[i]) as f64 / sides[r]);
            for j in 1..i {
                mu[j] = inner(v, ortho[j]) / norm[j];
                for (x, y) in v.iter_mut().zip(ortho[j]) {
                    *x -= mu[j] * y;
                }
            }
            norm[i] = inner(v, v);
            ortho[i] = v;
            if !(norm[i] > 0.0 && norm[i].is_finite()) {
                return None;
            }
        }
        if let Some(j) = (1..k).rev().find(|&j| mu[j].abs() > 0.501) {
            let q = mu[j].round();
            if q.abs() >= MOST {
                return None;
            }
            let (earlier, here) = cols.split_at_mut(k);
            for (x, &y) in here[0][1..].iter_mut().zip(&earlier[j][1..]) {
                let next = i128::from(*x) - q as i128 * i128::from(y);
                if next.unsigned_abs() >= MOST as u128 {
                    return None;
                }
                *x = next as i64;
            }
        } else if norm[k] < (0.75 - mu[k - 1].powi(2)) * norm[k - 1] {
            cols.swap(k, k - 1);
            k = (k - 1).max(2);
        } else {
            k += 1;
        }
    }
    Some(())
}

/// Closed intervals used only to enclose the inverse image of the box.
/// Every rounded arithmetic result is expanded outwards by one float.
#[derive(Clone, Copy)]
struct Interval(f64, f64);

impl Interval {
    fn integer(x: i128) -> Self {
        let f = x as f64;
        Self(f.next_down(), f.next_up())
    }

    fn times(self, b: Self) -> Self {
        let p = [self.0 * b.0, self.0 * b.1, self.1 * b.0, self.1 * b.1];
        if p.iter().any(|x| !x.is_finite()) {
            return Self(f64::NEG_INFINITY, f64::INFINITY);
        }
        Self(
            p.into_iter().fold(f64::INFINITY, f64::min).next_down(),
            p.into_iter().fold(f64::NEG_INFINITY, f64::max).next_up(),
        )
    }

    fn minus(self, b: Self) -> Self {
        Self((self.0 - b.1).next_down(), (self.1 - b.0).next_up())
    }
}

// Triangularize [image(columns) | box], with slot zero as the RHS. Scale
// rows to comparable widths for pivot selection. Dividing by a positive
// row scale changes neither the feasible points nor their coordinates.
fn triangular<const D: usize>(
    forms: &[[i64; D]; D],
    cols: &[[i64; D]; D],
    bound: [i128; D],
    deep: i128,
    sides: [f64; D],
) -> Option<[[Interval; D]; D]> {
    let mut a: [[Interval; D]; D] = core::array::from_fn(|r| {
        let factor = sides[r].recip();
        core::array::from_fn(|i| {
            (match i {
                0 if r == D - 1 => Interval(0.0, Interval::integer(deep).1),
                0 => Interval(
                    Interval::integer(1 - bound[r]).0,
                    Interval::integer(bound[r] - 1).1,
                ),
                _ => Interval::integer(dot(forms[r], cols[i])),
            })
            .times(Interval(factor, factor))
        })
    });
    for k in 1..D {
        let p = (k..D).max_by(|&i, &j| a[i][k].0.abs().total_cmp(&a[j][k].0.abs()))?;
        a.swap(k, p);
        let Interval(lo, hi) = a[k][k];
        if !(lo > 0.0 || hi < 0.0) {
            return None;
        }
        let inv = Interval((1.0 / hi).next_down(), (1.0 / lo).next_up());
        for col in core::iter::once(0).chain(k + 1..D) {
            a[k][col] = a[k][col].times(inv);
        }
        let pivot = a[k];
        for row in &mut a[k + 1..] {
            for col in core::iter::once(0).chain(k + 1..D) {
                row[col] = row[col].minus(row[k].times(pivot[col]));
            }
        }
    }
    Some(a)
}

// Back-substitute the already fixed integer coordinates before bounding
// the next one. Projecting an interval for every unfixed coordinate all
// the way back to the first one can inflate the candidate count.
fn visit<const D: usize>(
    rows: &[[Interval; D]; D],
    k: usize,
    z: &mut [i64; D],
    work: &mut usize,
    accept: &mut impl FnMut(&[i64; D]) -> Option<()>,
) -> Option<()> {
    let mut extent = rows[k][0];
    for (&a, &x) in rows[k][k + 1..].iter().zip(&z[k + 1..]) {
        extent = extent.minus(a.times(Interval(x as f64, x as f64)));
    }
    if !(extent.0.abs() < MOST && extent.1.abs() < MOST) {
        return None;
    }
    for x in extent.0.ceil() as i64..=extent.1.floor() as i64 {
        *work += 1;
        if *work > MOST_CELLS as usize {
            return None;
        }
        z[k] = x;
        if k == 1 {
            accept(z)?;
        } else {
            visit(rows, k - 1, z, work, accept)?;
        }
    }
    Some(())
}

pub(super) fn candidates<const D: usize>(
    forms: &[[i64; D]; D],
    bound: [i128; D],
    deep: i128,
    initial_depth: f64,
) -> Option<(Vec<Candidate<D>>, usize)> {
    let mut cols = core::array::from_fn(|i| core::array::from_fn(|j| i64::from(i == j && i != 0)));
    let mut sides = bound.map(|b| (b as f64).max(1.0));
    // Temper the aspect ratio in stages. Starting Gram-Schmidt with a
    // climb 2^63 times thinner than a reach would erase independent axes.
    let target = (deep as f64).max(1.0);
    let mut height = initial_depth.max(target);
    loop {
        height = (height / 256.0).max(target);
        sides[D - 1] = height;
        reduce(&mut cols, forms, sides)?;
        if height == target {
            break;
        }
    }
    let rows = triangular(forms, &cols, bound, deep, sides)?;
    let mut found = Vec::new();
    let mut cells = 0;
    visit(&rows, D - 1, &mut [0; D], &mut cells, &mut |z| {
        let mut whole = [0_i64; D];
        for k in 1..D {
            let x: i128 = (1..D)
                .map(|j| i128::from(z[j]) * i128::from(cols[j][k]))
                .sum();
            if x.unsigned_abs() >= MOST as u128 {
                return None;
            }
            whole[k] = x as i64;
        }
        let mut key = [0; D];
        key[0] = dot(forms[D - 1], whole);
        if (0..=deep).contains(&key[0])
            && (1..D - 1).all(|r| {
                key[r] = dot(forms[r], whole);
                key[r].abs() < bound[r]
            })
            && key > [0; D]
        {
            found.push((key, whole));
        }
        Some(())
    })?;
    Some((found, cells))
}
