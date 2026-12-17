#![doc = ::core::include_str!("../../docs/proofs/bridge.md")]

use std::vec::Vec;

/// One reading in signed integer ticks of a caller-defined unit. The caller
/// owns the version namespace; reusing a tag promises the same state or map.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Reading {
    pub state: u64,
    pub reader: u64,
    pub unit: u64,
    pub ticks: i64,
}

impl Reading {
    /// Admit only finite whole ticks inside the consecutively distinguishable
    /// binary64 range. This is not a claim about precision before acquisition.
    pub fn from_f64_ticks(state: u64, reader: u64, unit: u64, ticks: f64) -> Result<Self, Refusal> {
        if ticks.abs() >= (1_u64 << 53) as f64 || ticks.fract() != 0.0 {
            return Err(Refusal::Precision);
        }
        Ok(Self {
            state,
            reader,
            unit,
            ticks: ticks as i64,
        })
    }
}

/// Which coordinate changes first in the accounting path, not in the plant.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Order {
    ReaderFirst,
    StateFirst,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Refusal {
    /// Both versions changed but the requested intermediate value is unknown.
    Ambiguous,
    /// The supplied corner did not belong to the requested versions.
    WrongCorner,
    /// The scalar units differ; convert with a known calibration first.
    DifferentUnits,
    /// Two observations of the same tagged corner disagree.
    Inconsistent,
    /// A floating-point input is not a supported count of exact ticks.
    Precision,
}

/// Signed contributions in input ticks. Their sum is the endpoint change.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Change {
    pub state: i128,
    pub reader: i128,
}

/// Split a change by subtracting the requested cross-reading. A stationary
/// state or reader supplies that corner for free; otherwise `None` abstains.
/// Tags check consistency, not truth or causation. See BRIDGE.SPLIT.
pub fn separate(
    old: Reading,
    new: Reading,
    cross: Option<Reading>,
    order: Order,
) -> Result<Change, Refusal> {
    if old.unit != new.unit {
        return Err(Refusal::DifferentUnits);
    }
    let tag = |r: Reading| (r.state, r.reader);
    if tag(old) == tag(new) && old.ticks != new.ticks {
        return Err(Refusal::Inconsistent);
    }
    let wanted = match order {
        Order::ReaderFirst => (old.state, new.reader),
        Order::StateFirst => (new.state, old.reader),
    };
    let known = if wanted == tag(old) {
        Some(old)
    } else if wanted == tag(new) {
        Some(new)
    } else {
        None
    };
    let mid = match cross {
        Some(r) if r.unit != old.unit => return Err(Refusal::DifferentUnits),
        Some(r) if tag(r) != wanted => return Err(Refusal::WrongCorner),
        Some(r) if known.is_some_and(|k| k.ticks != r.ticks) => return Err(Refusal::Inconsistent),
        Some(r) => r,
        None => known.ok_or(Refusal::Ambiguous)?,
    };
    let first = i128::from(mid.ticks) - i128::from(old.ticks);
    let last = i128::from(new.ticks) - i128::from(mid.ticks);
    let (state, reader) = match order {
        Order::ReaderFirst => (last, first),
        Order::StateFirst => (first, last),
    };
    Ok(Change { state, reader })
}

/// Invariant factors of an integer map, not a decoder in its original basis.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Smith {
    source_dim: usize,
    target_dim: usize,
    factors: Vec<i128>,
}

impl Smith {
    pub fn source_dim(&self) -> usize {
        self.source_dim
    }

    pub fn target_dim(&self) -> usize {
        self.target_dim
    }

    pub fn rank(&self) -> usize {
        self.factors.len()
    }

    /// The positive invariant factors in divisibility order.
    pub fn factors(&self) -> &[i128] {
        &self.factors
    }

    /// Index in the saturated image, or `None` if the product overflows.
    pub fn image_index(&self) -> Option<i128> {
        self.factors
            .iter()
            .try_fold(1i128, |index, &d| index.checked_mul(d))
    }

    /// Least positive gain on the saturated image, including 1 for rank zero.
    pub fn image_gain(&self) -> i128 {
        self.factors.last().copied().unwrap_or(1)
    }
}

/// Smith certificate of a row-major integer matrix. The explicit number of
/// columns also describes maps with no rows. Returns `None` for a shape
/// mismatch or if an intermediate or factor does not fit in `i128`.
pub fn smith<T: Copy + Into<i128>>(source_dim: usize, rows: &[impl AsRef<[T]>]) -> Option<Smith> {
    let matrix = rows
        .iter()
        .map(|row| {
            let row = row.as_ref();
            (row.len() == source_dim).then(|| row.iter().copied().map(Into::into).collect())
        })
        .collect::<Option<Vec<_>>>()?;
    smith_reduce(source_dim, matrix, None)
}

/// Smith certificate of multiplication by `b` on `Z[x]/(a)`. Coefficients
/// are constant-first. `a` must be monic; `None` also reports overflow.
pub fn smith_polynomial(a: &[i128], b: &[i128]) -> Option<Smith> {
    let matrix = super::polynomial::multiplication_matrix(a, b).ok()?;
    smith_reduce(matrix.len(), matrix, None)
}

/// With `U M V = D`, keep the rows of U and the columns of V.
pub(crate) struct Bases {
    pub rows: Vec<Vec<i128>>,
    pub columns: Vec<Vec<i128>>,
}

pub(crate) fn smith_bases(m: Vec<Vec<i128>>, n: usize) -> Option<(Smith, Bases)> {
    fn identity(n: usize) -> Vec<Vec<i128>> {
        (0..n)
            .map(|i| (0..n).map(|j| i128::from(i == j)).collect())
            .collect()
    }
    let mut bases = Bases {
        rows: identity(m.len()),
        columns: identity(n),
    };
    let smith = smith_reduce(n, m, Some(&mut bases))?;
    Some((smith, bases))
}

fn subtract_multiple(v: &mut [Vec<i128>], to: usize, from: usize, q: i128) -> Option<()> {
    for j in 0..v[to].len() {
        v[to][j] = v[to][j].checked_sub(q.checked_mul(v[from][j])?)?;
    }
    Some(())
}

// The quotient rounded to nearest, so each remainder is at most half the pivot.
fn nearest(a: i128, b: i128) -> Option<i128> {
    let q = a.checked_div(b)?;
    let r = a - q * b;
    if 2 * r.unsigned_abs() > b.unsigned_abs() {
        q.checked_add(r.signum() * b.signum())
    } else {
        Some(q)
    }
}

fn smith_reduce(
    source_dim: usize,
    mut m: Vec<Vec<i128>>,
    mut bases: Option<&mut Bases>,
) -> Option<Smith> {
    let target_dim = m.len();
    let mut factors = Vec::new();
    for k in 0..source_dim.min(target_dim) {
        // The smallest nonzero pivot gives the tightest bound on the first remainder.
        let Some((i, j)) = (k..target_dim)
            .flat_map(|i| (k..source_dim).map(move |j| (i, j)))
            .filter(|&(i, j)| m[i][j] != 0)
            .min_by_key(|&(i, j)| m[i][j].unsigned_abs())
        else {
            break;
        };
        m.swap(k, i);
        for row in &mut m[k..] {
            row.swap(k, j);
        }
        if let Some(b) = bases.as_deref_mut() {
            b.rows.swap(k, i);
            b.columns.swap(k, j);
        }

        // A nonzero Euclidean remainder replaces the pivot with a smaller
        // one. Leave the pivot only when it also divides the trailing block.
        'pivot: loop {
            let pivot = m[k][k];
            if !clear_column(&mut m, &mut bases, k)?
                || !clear_row(&mut m, &mut bases, k, source_dim)?
            {
                continue 'pivot;
            }
            let d = pivot.checked_abs()?;
            let Some(i) = (k + 1..target_dim).find(|&i| m[i][k + 1..].iter().any(|x| x % d != 0))
            else {
                if let Some(b) = bases.as_deref_mut()
                    && pivot < 0
                {
                    for x in &mut b.rows[k] {
                        *x = x.checked_neg()?;
                    }
                }
                factors.push(d);
                break;
            };
            let (top, rest) = m.split_at_mut(i);
            for (x, &y) in top[k][k + 1..].iter_mut().zip(&rest[0][k + 1..]) {
                *x = x.checked_add(y)?;
            }
            if let Some(b) = bases.as_deref_mut() {
                subtract_multiple(&mut b.rows, k, i, -1)?;
            }
        }
    }
    Some(Smith {
        source_dim,
        target_dim,
        factors,
    })
}

fn clear_column(m: &mut [Vec<i128>], bases: &mut Option<&mut Bases>, k: usize) -> Option<bool> {
    let pivot = m[k][k];
    for i in k + 1..m.len() {
        if m[i][k] == 0 {
            continue;
        }
        let q = nearest(m[i][k], pivot)?;
        let (top, rest) = m.split_at_mut(i);
        for (x, &y) in rest[0][k..].iter_mut().zip(&top[k][k..]) {
            *x = x.checked_sub(q.checked_mul(y)?)?;
        }
        if let Some(b) = bases.as_deref_mut() {
            subtract_multiple(&mut b.rows, i, k, q)?;
        }
        if m[i][k] != 0 {
            m.swap(k, i);
            if let Some(b) = bases.as_deref_mut() {
                b.rows.swap(k, i);
            }
            return Some(false);
        }
    }
    Some(true)
}

fn clear_row(
    m: &mut [Vec<i128>],
    bases: &mut Option<&mut Bases>,
    k: usize,
    source_dim: usize,
) -> Option<bool> {
    let pivot = m[k][k];
    for j in k + 1..source_dim {
        if m[k][j] == 0 {
            continue;
        }
        let q = nearest(m[k][j], pivot)?;
        for row in &mut m[k..] {
            row[j] = row[j].checked_sub(q.checked_mul(row[k])?)?;
        }
        if let Some(b) = bases.as_deref_mut() {
            subtract_multiple(&mut b.columns, j, k, q)?;
        }
        if m[k][j] != 0 {
            for row in &mut m[k..] {
                row.swap(k, j);
            }
            if let Some(b) = bases.as_deref_mut() {
                b.columns.swap(k, j);
            }
            return Some(false);
        }
    }
    Some(true)
}

#[cfg(test)]
mod wait;

#[cfg(test)]
mod smith_tests {
    use super::*;
    use std::vec;

    #[test]
    fn distinguishes_index_gain_and_unreachable_directions() {
        let doubled = smith(2, &[[2, 0], [0, 2]]).unwrap();
        assert_eq!(doubled.factors(), &[2, 2]);
        assert_eq!(doubled.image_index(), Some(4));
        assert_eq!(doubled.image_gain(), 2);

        let read = smith(2, &[[2, 0]]).unwrap();
        let embed = smith(1, &[[2], [0]]).unwrap();
        for (certificate, kernel, deficit) in [(read, 1, 0), (embed, 0, 1)] {
            assert_eq!(certificate.factors(), &[2]);
            assert_eq!(certificate.source_dim() - certificate.rank(), kernel);
            assert_eq!(certificate.target_dim() - certificate.rank(), deficit);
        }
        let singular = smith(2, &[[2, 0], [0, 0]]).unwrap();
        assert_eq!(singular.factors(), &[2]);
        assert_eq!((singular.source_dim(), singular.target_dim()), (2, 2));
        let empty = smith(3, &[] as &[[i128; 3]]).unwrap();
        assert_eq!(
            (empty.source_dim(), empty.target_dim(), empty.rank()),
            (3, 0, 0)
        );
        assert_eq!((empty.image_index(), empty.image_gain()), (Some(1), 1));
    }

    #[test]
    fn reduces_nondividing_pivots_and_refuses_overflow() {
        assert_eq!(smith(2, &[[2, 0], [0, -3]]).unwrap().factors(), &[1, 6]);
        assert_eq!(smith(2, &[[0, 6], [4, 2]]).unwrap().factors(), &[2, 12]);
        assert!(smith(2, &[vec![1, 0], vec![0]]).is_none());
        assert!(smith(1, &[[i128::MIN]]).is_none());
        let limit = i128::MAX;
        let wide = smith(2, &[[limit, 0], [0, limit]]).unwrap();
        assert_eq!(wide.image_index(), None);
        assert_eq!(wide.image_gain(), limit);
        assert!(smith_polynomial(&[0, 2], &[1]).is_none());
        assert!(smith_polynomial(&[limit, 1], &[0, 0, 1]).is_none());
    }

    #[test]
    fn polynomial_resultant_can_exceed_the_least_gain() {
        let golden = [-1, -1, 1];
        let plastic = [-1, -1, 0, 1];
        let mirror = [1, -1, 0, 1];
        let bridge = smith_polynomial(&plastic, &mirror).unwrap();
        assert_eq!(bridge.factors(), &[2, 2, 2]);
        assert_eq!(bridge.image_index(), Some(8));
        assert_eq!(bridge.image_gain(), 2);
        assert_eq!(
            smith_polynomial(&golden, &plastic).unwrap().factors(),
            &[1, 1]
        );
        assert_eq!(
            smith_polynomial(&golden, &mirror).unwrap().factors(),
            &[1, 5]
        );
        assert_eq!(smith_polynomial(&golden, &golden).unwrap().rank(), 0);
    }

    #[test]
    fn multiplication_columns_retain_the_basis_that_both_summaries_forget() {
        use crate::experimental::{polynomial::multiplication_matrix, star::Reading};
        use crate::polynomial::Error;

        let law = [-3, 0, 1];
        for b in [&[1, 1][..], &[-2, 1, 1]] {
            // 1+x, with or without a copy of the law
            let m = multiplication_matrix(&law, b).unwrap();
            // (1+x)*1 = 1+x; (1+x)*x = 3+x.
            assert_eq!(m, [[1, 3], [1, 1]]);
            assert_eq!(Reading::resultant(&law, b), Ok(-2));
            assert_eq!(smith_polynomial(&law, b).unwrap().factors(), &[1, 2]);
        }
        for (b, rank) in [(&[-1, 1][..], 1), (&[][..], 0)] {
            let law = [-1, 0, 1];
            assert_eq!(Reading::resultant(&law, b), Ok(0));
            assert_eq!(smith_polynomial(&law, b).unwrap().rank(), rank);
        }
        let zero_dim = smith_polynomial(&[1], &[1]).unwrap();
        assert_eq!((zero_dim.source_dim(), zero_dim.target_dim()), (0, 0));
        assert_eq!(Reading::resultant(&[1], &[1]), Err(Error::InvalidFactor));
        assert_eq!(Reading::resultant(&[0, 2], &[1]), Err(Error::InvalidFactor));
        assert_eq!(
            Reading::resultant(&[i128::MAX, 1], &[0, 0, 1]),
            Err(Error::ArithmeticLimit)
        );
        // A separate Horner shift would negate MIN before the cancellation.
        let large = [i128::MIN, 1];
        assert_eq!(smith_polynomial(&large, &large).unwrap().rank(), 0);
        assert_eq!(Reading::resultant(&large, &large), Ok(0));
    }

    #[test]
    fn star_discriminant_and_fixed_torus_are_lattice_certificates() {
        use crate::experimental::cartan::Cartan;

        let star = Cartan::star([5; 3]).unwrap();
        assert_eq!(star.determinant(), Some(-108));
        let discriminant = smith(star.rank(), star.rows()).unwrap();
        assert_eq!(discriminant.factors()[..14], [1; 14]);
        assert_eq!(discriminant.factors()[14..], [6, 18]);
        assert_eq!(discriminant.image_index(), Some(108));

        for n in [9, 11, 12, 14] {
            let cartan = Cartan::star([1, 2, n - 4]).unwrap();
            let mut fixed = cartan.coxeter_element().unwrap();
            for (i, row) in fixed.iter_mut().enumerate() {
                for (j, c) in row.iter_mut().enumerate() {
                    *c = i64::from(i == j) - *c;
                }
            }
            let certificate = smith(n, &fixed).unwrap();
            assert_eq!(certificate, smith(n, cartan.rows()).unwrap());
            if n == 9 {
                assert_eq!(certificate.factors(), &[1; 8]);
            } else {
                assert_eq!(certificate.factors()[..n - 1], vec![1; n - 1]);
                assert_eq!(certificate.factors()[n - 1], (n - 9) as i128);
            }
        }
    }
}
