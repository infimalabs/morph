use super::infer::gcd;
use core::ops::RangeInclusive;
use std::{vec, vec::Vec};

/// What return `u[j+2]` says about `M^j b` in the positive space.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CuspPivot {
    /// Inner product of `b` and `M^j b`.
    pub correlation: i128,
    /// Squared length perpendicular to earlier vectors, as a reduced fraction.
    /// Positive means one new dimension; the first zero closes the span.
    pub square: (i128, i128),
}

/// Why the supplied returns did not give a positive-space realization.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CuspError {
    /// Supply at least `u1, u2`, beginning at the normalized `u1 = 1`.
    Window,
    /// The first impossible Gram lag, including a failed relation after closure.
    Contradiction { lag: usize },
    /// A checked `i128` intermediate overflowed. No geometric conclusion follows.
    Overflow,
}

/// Which next return keeps a positive-space realization after a prefix.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CuspNext {
    /// Before closure, as reduced fractions. A value strictly between adds a
    /// direction, either end closes the span, and anything outside contradicts.
    Between {
        low: (i128, i128),
        high: (i128, i128),
    },
    /// After closure the dependence fixes the next return, integral or not.
    Forced((i128, i128)),
}

impl CuspNext {
    /// The integer returns admitted; empty when there are none.
    pub fn integers(self) -> RangeInclusive<i128> {
        let (low, high) = match self {
            Self::Between { low, high } => (low, high),
            Self::Forced(value) => (value, value),
        };
        let floor = |(n, d): (i128, i128)| n.div_euclid(d);
        floor(low) + i128::from(low.0.rem_euclid(low.1) != 0)..=floor(high)
    }
}

use CuspError::{Contradiction, Overflow, Window};

/// Read exact consecutive returns of a marked inversion followed by an
/// orthogonal map and translation: `x -> b + 2 Mx / |x|²`. Start at the
/// null mark `e` and supply `u[n] = -(e, T^n e)` from n=1 (omit `u0=0`).
///
/// Entry `j` uses only the first `j+2` readings. Once a pivot vanishes,
/// all later lags must satisfy the resulting dependence. The positive
/// pivots count visible directions, not the ambient dimension or the
/// scalar recurrence order measured by [`super::certify`]. Quadratic time,
/// linear storage. See `docs/math/recurrences/rulers.md` for the proof.
///
/// ```
/// use morph::experimental::rank::{cusp_pivots, CuspError};
/// let row = cusp_pivots(&[1, 1, 3]).unwrap()[1];
/// assert_eq!((row.correlation, row.square), (1, (3, 2)));
/// assert_eq!(cusp_pivots(&[1, 1, 4]).unwrap()[1].square, (0, 1));
/// assert_eq!(cusp_pivots(&[1, 1, 5]), Err(CuspError::Contradiction { lag: 1 }));
/// ```
pub fn cusp_pivots(u: &[i128]) -> Result<Vec<CuspPivot>, CuspError> {
    pass(u, false).map(|pass| pass.rows)
}

/// Bound the next return after a prefix that [`cusp_pivots`] accepts,
/// from the same pass and without trying candidates.
///
/// The new reading moves the residual inner product one for one, so before
/// closure it may lie within the last perpendicular square of the value that
/// leaves the largest new square. After closure only that value remains.
///
/// ```
/// use morph::experimental::rank::{cusp_next, CuspNext};
/// let next = cusp_next(&[1, 1]).unwrap();
/// assert_eq!(next, CuspNext::Between { low: (0, 1), high: (4, 1) });
/// assert_eq!(next.integers(), 0..=4);
/// assert_eq!(cusp_next(&[1, 1, 4]).unwrap(), CuspNext::Forced((9, 1)));
/// ```
pub fn cusp_next(u: &[i128]) -> Result<CuspNext, CuspError> {
    let Pass { rows, det, filter } = pass(u, true)?;
    // cross = scale * (x - known) + rest must satisfy |cross| <= det.
    let scale = filter[0];
    let rest = cross(&filter, 0, &rows).ok_or(Overflow)?;
    let centre = known(u, &rows)
        .and_then(|k| k.checked_mul(scale)?.checked_sub(rest))
        .ok_or(Overflow)?;
    let at = |offset: i128| {
        let n = centre.checked_add(offset).ok_or(Overflow)?;
        let divisor = gcd(n.unsigned_abs(), scale as u128) as i128;
        Ok((n / divisor, scale / divisor))
    };
    Ok(if det == 0 {
        CuspNext::Forced(at(0)?)
    } else {
        CuspNext::Between {
            low: at(-det)?,
            high: at(det)?,
        }
    })
}

struct Pass {
    rows: Vec<CuspPivot>,
    /// Gram determinant of the vectors so far; zero once the span closes.
    det: i128,
    /// The last endpoint residual in newest-first order, scaled by the
    /// previous nonzero determinant, which is its leading entry.
    filter: Vec<i128>,
}

// With `ahead`, also prepare the filter for a reading beyond `u`.
fn pass(u: &[i128], ahead: bool) -> Result<Pass, CuspError> {
    let &[1, half, ..] = u else {
        return Err(Window);
    };
    if half < 0 {
        return Err(Contradiction { lag: 0 });
    }
    let mut rows = Vec::with_capacity(u.len() - 1);
    let mut det = half.checked_mul(2).ok_or(Overflow)?;
    rows.push(CuspPivot {
        correlation: det,
        square: (det, 1),
    });
    // Before lag j: det = D_j (Gram determinant of j vectors) and
    // filter[0] = D_{j-1}. Freeze the filter at dependence.
    let mut filter = vec![1i128];
    let end = u.len() + usize::from(ahead);
    for lag in 1..u.len() - 1 {
        let w = known(u, &rows)
            .and_then(|k| u[lag + 1].checked_sub(k))
            .ok_or(Overflow)?;
        let cross = cross(&filter, w, &rows).ok_or(Overflow)?;
        // cross / scale is the residual inner product before closure.
        // Afterwards cross must vanish, even for the zero translation.
        if cross.unsigned_abs() > det as u128 {
            return Err(Contradiction { lag });
        }
        let square = if det == 0 {
            (0, 1)
        } else {
            let scale = filter[0];
            let next = if cross.abs() == det {
                0
            } else {
                update(det, cross, det, cross, scale).ok_or(Overflow)?
            };
            if lag + 2 < end {
                extend(&mut filter, det, cross, scale).ok_or(Overflow)?;
            }
            let divisor = gcd(next as u128, det as u128) as i128;
            let square = (next / divisor, det / divisor);
            det = next;
            square
        };
        rows.push(CuspPivot {
            correlation: w,
            square,
        });
    }
    Ok(Pass { rows, det, filter })
}

// The part of the next return fixed by the past, from
// H * (1 - z² - z(w0/2 + w1 z + ...)) = 1: u[j+1] = known + w_j.
fn known(u: &[i128], rows: &[CuspPivot]) -> Option<i128> {
    let j = rows.len();
    let mut k = u[1].checked_mul(u[j])?.checked_add(u[j - 1])?;
    for (row, &value) in rows[1..].iter().zip(u[1..j].iter().rev()) {
        k = k.checked_add(row.correlation.checked_mul(value)?)?;
    }
    Some(k)
}

// The scaled residual inner product when the newest lag is `w`.
fn cross(filter: &[i128], w: i128, rows: &[CuspPivot]) -> Option<i128> {
    let mut cross = filter[0].checked_mul(w)?;
    for (&c, row) in filter[1..].iter().zip(rows.iter().rev()) {
        cross = cross.checked_add(c.checked_mul(row.correlation)?)?;
    }
    Some(cross)
}

// The bordered determinants and cofactor rows are integral, so each
// division by the previous nonzero determinant is exact.
fn update(a: i128, b: i128, det: i128, cross: i128, scale: i128) -> Option<i128> {
    let value = a.checked_mul(det)?.checked_sub(b.checked_mul(cross)?)?;
    debug_assert_eq!(value % scale, 0);
    Some(value / scale)
}

fn extend(filter: &mut Vec<i128>, det: i128, cross: i128, scale: i128) -> Option<()> {
    // Subtract the reversed residual in place, consuming both ends together.
    let n = filter.len();
    filter.push(-cross);
    filter[0] = det;
    for i in 1..=n / 2 {
        let (a, b) = (filter[i], filter[n - i]);
        filter[i] = update(a, b, det, cross, scale)?;
        if i != n - i {
            filter[n - i] = update(b, a, det, cross, scale)?;
        }
    }
    Some(())
}

#[cfg(test)]
mod tests;
