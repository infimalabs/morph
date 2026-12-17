//! Checked integer-image membership and prefix saturation in the caller's coordinates.

use crate::polynomial::gcd_counted;
use std::vec::Vec;

/// Failure to prepare the matrix or lift a particular tuple.
#[derive(Debug, PartialEq, Eq)]
pub enum LiftError {
    /// No integer vector has these reads under the supplied rows.
    NotInImage,
    /// An intermediate or witness exceeded `i128`; membership is undecided.
    Overflow,
}

// Column operations are kept in order so a solution in the reduced basis
// can be sent back without constructing the full change-of-basis matrix.
enum Column {
    Swap(usize, usize),
    Subtract { dst: usize, src: usize, by: i128 },
}

/// A fixed map from `N` integer source coordinates to `M` ordered reads.
/// Prepare again when the rows change (for example at a different sampling
/// stride). Units, row labels and calibration belong to the caller.
pub struct IntegerImage<const M: usize, const N: usize> {
    rows: [[i128; N]; M],
    pivot_rows: [usize; N],
    columns: Vec<Column>,
}

fn subtract(a: i128, b: i128, by: i128) -> Result<i128, LiftError> {
    a.checked_sub(b.checked_mul(by).ok_or(LiftError::Overflow)?)
        .ok_or(LiftError::Overflow)
}

impl<const M: usize, const N: usize> IntegerImage<M, N> {
    /// Reduce the columns by Euclidean operations, without permuting the reads.
    /// Retains `M*N` coefficients, `N` pivot slots and the column-operation log.
    /// Each logged operation touches at most `M` entries during preparation.
    /// Intermediate coefficients can grow even when the input and answer fit.
    pub fn new(mut rows: [[i128; N]; M]) -> Result<Self, LiftError> {
        let mut columns = Vec::new();
        let mut pivot_rows = [M; N];
        let mut k = 0;
        for i in 0..M {
            let Some(j) = (k..N).find(|&j| rows[i][j] != 0) else {
                continue;
            };
            if k != j {
                for row in &mut rows[i..] {
                    row.swap(k, j);
                }
                columns.push(Column::Swap(k, j));
            }
            // Euclid on the remaining columns of row i. Earlier rows are
            // already zero there, so these operations leave them unchanged.
            for j in k + 1..N {
                while rows[i][j] != 0 {
                    let by = rows[i][j]
                        .checked_div(rows[i][k])
                        .ok_or(LiftError::Overflow)?;
                    if by != 0 {
                        for row in &mut rows[i..] {
                            row[j] = subtract(row[j], row[k], by)?;
                        }
                        columns.push(Column::Subtract { dst: j, src: k, by });
                    }
                    if rows[i][j] != 0 {
                        for row in &mut rows[i..] {
                            row.swap(k, j);
                        }
                        columns.push(Column::Swap(k, j));
                    }
                }
            }
            pivot_rows[k] = i;
            k += 1;
        }
        Ok(Self {
            rows,
            pivot_rows,
            columns,
        })
    }

    /// Return one vector in the original basis whose row products equal `reads`.
    /// Free coordinates are zero in the *reduced* basis; the lift need not be
    /// unique. Each call solves the reduced rows, then replays the log once in
    /// reverse, using the `N` output coordinates and no heap allocation.
    pub fn lift(&self, reads: [i128; M]) -> Result<[i128; N], LiftError> {
        let mut x = [0; N];
        let mut k = 0;
        for (i, (row, mut rhs)) in self.rows.iter().zip(reads).enumerate() {
            for (&a, &value) in row[..k].iter().zip(&x[..k]) {
                rhs = subtract(rhs, a, value)?;
            }
            if self.pivot_rows.get(k) == Some(&i) {
                let value = rhs.checked_div(row[k]).ok_or(LiftError::Overflow)?;
                // The truncated quotient times its divisor has magnitude at
                // most that of rhs, with the same sign whenever nonzero.
                if value * row[k] != rhs {
                    return Err(LiftError::NotInImage);
                }
                x[k] = value;
                k += 1;
            } else if rhs != 0 {
                return Err(LiftError::NotInImage);
            }
        }
        // If A' = A E₁⋯Eₜ, apply Eₜ first to x. A subtraction from
        // the destination column updates the *source* coordinate of x.
        for op in self.columns.iter().rev() {
            match *op {
                Column::Swap(a, b) => x.swap(a, b),
                Column::Subtract { dst, src, by } => x[src] = subtract(x[src], x[dst], by)?,
            }
        }
        Ok(x)
    }
}

/// The rows actually read by [`saturate`] and what replaced the others.
#[derive(Debug, PartialEq, Eq)]
pub struct Saturated<const N: usize> {
    /// In reading order; each prefix is a basis of its saturation.
    pub rows: Vec<[i128; N]>,
    /// `(index, d)` for every proposed row with `d != 1`; `d = 0` drops it.
    pub replaced: Vec<(usize, i128)>,
}

/// Read `rows` in order, keeping every prefix's integer rows exactly.
///
/// Before row `i` the rows kept so far are a basis of all integer rows in the
/// rational span of the original prefix. Let `d` be the gcd of row `i`'s image
/// in the free quotient by that span. With `d = 1` the row is kept. Otherwise
/// the kept row is `(row + Σ c_j b_j) / d` over earlier kept rows `b_j`, with
/// the unique residues `c_j` modulo `d` in `[-d/2, d/2)` that make it integral.
/// A row with no new rational direction (`d = 0`) is dropped.
///
/// Each nonzero `d` is the ratio of consecutive gcds of maximal minors of the
/// original prefixes, so a stream of full rank `N` ends with determinant ±1.
/// Returns [`LiftError::Overflow`] if a positive divisor or an intermediate
/// coefficient of the reduction cannot be represented in `i128`.
pub fn saturate<const N: usize>(rows: &[[i128; N]]) -> Result<Saturated<N>, LiftError> {
    // The columns of `basis` form a unimodular U with kept[j]·U = e_j.
    let mut basis: [[i128; N]; N] =
        core::array::from_fn(|i| core::array::from_fn(|j| i128::from(i == j)));
    let mut kept: Vec<[i128; N]> = Vec::new();
    let mut log = Vec::new();
    for (index, row) in rows.iter().enumerate() {
        let k = kept.len();
        if k == N {
            log.push((index, 0));
            continue;
        }
        let mut image = [0; N];
        for (x, u) in row.iter().zip(&basis) {
            for (y, &v) in image.iter_mut().zip(u) {
                *y = add_multiple(*y, v, *x)?;
            }
        }
        // A magnitude of 2^127 may still shrink as we take the gcd.
        let divisor = image[k..].iter().fold(0, gcd);
        let d = i128::try_from(divisor).map_err(|_| LiftError::Overflow)?;
        if d != 1 {
            log.push((index, d));
        }
        if d == 0 {
            continue;
        }
        let mut next = *row;
        for (j, b) in kept.iter().enumerate() {
            // Reduce before centering so neither -MIN nor d/2 - MIN is needed.
            let r = image[j].rem_euclid(d);
            let c = if r <= d / 2 { -r } else { d - r };
            image[j] = image[j].checked_add(c).ok_or(LiftError::Overflow)?;
            for (x, &y) in next.iter_mut().zip(b) {
                *x = add_multiple(*x, y, c)?;
            }
        }
        // Every coordinate of next·U is now divisible by d, hence so is next.
        for x in next.iter_mut().chain(&mut image) {
            *x /= d;
        }
        kept.push(next);
        // Only a later independent row can need the new basis.
        if index + 1 == rows.len() || k + 1 == N {
            continue;
        }
        // Euclid on the free columns leaves one entry ±1, as their gcd is one.
        let pivot = loop {
            let p = (k..N)
                .filter(|&j| image[j] != 0)
                .min_by_key(|&j| image[j].unsigned_abs())
                .expect("a nonzero gcd has a nonzero entry");
            let mut reduced = true;
            for q in k..N {
                if q != p && image[q] != 0 {
                    let by = image[q].checked_div(image[p]).ok_or(LiftError::Overflow)?;
                    column(&mut basis, &mut image, q, p, by)?;
                    reduced &= image[q] == 0;
                }
            }
            if reduced {
                break p;
            }
        };
        if image[pivot] < 0 {
            image[pivot] = 1;
            for u in &mut basis {
                u[pivot] = u[pivot].checked_neg().ok_or(LiftError::Overflow)?;
            }
        }
        image.swap(k, pivot);
        for u in &mut basis {
            u.swap(k, pivot);
        }
        // Earlier kept rows vanish on column k, so they keep their unit images.
        for j in 0..k {
            let by = image[j];
            column(&mut basis, &mut image, j, k, by)?;
        }
    }
    Ok(Saturated {
        rows: kept,
        replaced: log,
    })
}

// Subtract `by` times column `src` from column `dst` of U and of next·U.
fn column<const N: usize>(
    basis: &mut [[i128; N]; N],
    image: &mut [i128; N],
    dst: usize,
    src: usize,
    by: i128,
) -> Result<(), LiftError> {
    for u in basis.iter_mut().chain(core::iter::once(image)) {
        u[dst] = subtract(u[dst], u[src], by)?;
    }
    Ok(())
}

fn add_multiple(a: i128, b: i128, by: i128) -> Result<i128, LiftError> {
    a.checked_add(b.checked_mul(by).ok_or(LiftError::Overflow)?)
        .ok_or(LiftError::Overflow)
}

fn gcd(a: u128, b: &i128) -> u128 {
    gcd_counted(a, b.unsigned_abs(), &mut 0)
}

#[cfg(test)]
mod tests {
    use super::{LiftError, Saturated, saturate};

    // Rank and gcd of maximal minors, by direct expansion in three columns.
    fn minors(rows: &[[i128; 3]]) -> (usize, i128) {
        let cross = |a: &[i128; 3], b: &[i128; 3]| {
            [
                a[1] * b[2] - a[2] * b[1],
                a[2] * b[0] - a[0] * b[2],
                a[0] * b[1] - a[1] * b[0],
            ]
        };
        let dot = |a: &[i128; 3], b: &[i128; 3]| a.iter().zip(b).map(|(x, y)| x * y).sum::<i128>();
        let mut by_size = [0; 4];
        for (i, a) in rows.iter().enumerate() {
            by_size[1] = a.iter().fold(by_size[1], super::gcd);
            for (j, b) in rows.iter().enumerate().skip(i + 1) {
                let c = cross(a, b);
                by_size[2] = c.iter().fold(by_size[2], super::gcd);
                for e in &rows[j + 1..] {
                    by_size[3] = super::gcd(by_size[3], &dot(&c, e));
                }
            }
        }
        let rank = (1..4).rev().find(|&r| by_size[r] != 0).unwrap_or(0);
        by_size[0] = 1;
        (rank, i128::try_from(by_size[rank]).unwrap())
    }

    #[test]
    fn full_width_rows_keep_their_sign_and_can_be_read_again() {
        assert_eq!(saturate(&[[i128::MIN]]), Err(LiftError::Overflow));
        let primitive = [[i128::MIN, 1]];
        let basis = saturate(&primitive).unwrap();
        assert_eq!(basis.rows, primitive);
        assert!(basis.replaced.is_empty());

        for x in [i128::MIN, -i128::MAX, i128::MAX] {
            let basis = saturate(&[[1, 0], [x, 2], [0, 1]]).unwrap();
            assert_eq!(basis.rows, [[1, 0], [x.div_euclid(2), 1]]);
            assert_eq!(basis.replaced, [(1, 2), (2, 0)]);
            let again = saturate(&basis.rows).unwrap();
            assert_eq!(again.rows, basis.rows);
            assert!(again.replaced.is_empty());
        }
    }

    #[test]
    fn each_replaced_reading_divides_out_the_index_its_prefix_gained() {
        let mut replaced = 0;
        for code in 0..4_usize.pow(9) {
            let rows: [[i128; 3]; 3] = core::array::from_fn(|i| {
                core::array::from_fn(|j| {
                    (code / 4_usize.pow(3 * i as u32 + j as u32) % 4) as i128 - 1
                })
            });
            let Saturated {
                rows: kept,
                replaced: log,
            } = saturate(&rows).unwrap();
            let mut divisors = log.iter().copied();
            let mut pending = divisors.next();
            let (mut rank, mut index) = (0, 1);
            let mut taken = 0;
            for i in 0..3 {
                let (r, g) = minors(&rows[..=i]);
                let expected = if r > rank { g / index } else { 0 };
                let d = match pending {
                    Some((at, d)) if at == i => {
                        pending = divisors.next();
                        d
                    }
                    _ => 1,
                };
                assert_eq!(d, expected, "{rows:?} row {i}");
                if d == 1 {
                    assert_eq!(kept[taken], rows[i]);
                }
                if d > 1 {
                    replaced += 1;
                }
                if d != 0 {
                    taken += 1;
                    // The kept rows span the saturation of this prefix.
                    let mut both = rows[..=i].to_vec();
                    both.extend_from_slice(&kept[..taken]);
                    assert_eq!(minors(&both).0, r);
                    assert_eq!(minors(&kept[..taken]), (r, 1));
                }
                (rank, index) = (r, g);
            }
            assert_eq!(taken, kept.len());
        }
        assert_eq!(replaced, 238_107);
    }
}
