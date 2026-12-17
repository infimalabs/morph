use super::Reading;
use crate::polynomial::{Error, add, sub, trim};
use std::{vec, vec::Vec};

/// Number of ordinary edges between two marked vertices.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Length {
    /// Zero identifies the endpoints.
    Finite(usize),
    /// Limit at fixed `0 < x < 1`, where `x` is the Coxeter variable.
    Infinite,
}

/// Failure to build the tree or represent its coefficients.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum LengthError {
    /// The endpoints do not form a tree on `0..=edges.len()`.
    NotTree,
    /// A coefficient, intermediate, or output size cannot be represented.
    ArithmeticLimit,
}

impl From<Error> for LengthError {
    fn from(_: Error) -> Self {
        Self::ArithmeticLimit
    }
}

/// A finite tree law, or its normalized limit when edges grow without bound.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct LengthLaw {
    /// Ascending powers of `x`. The finite law is reciprocal; a ceiling here
    /// is in the inside-unit-circle orientation (e.g. `1 - x² - x³`).
    pub coefficients: Vec<i128>,
    /// Divide the coefficients' value by `(1-x)` this many times to recover
    /// the pointwise limit. One factor per infinite edge, hence one per
    /// dropped leaf when only pendant arms recede. Factors are not cancelled.
    pub infinite_factors: usize,
}

impl LengthLaw {
    /// Build directly from marked edges without expanding their intervening
    /// degree-two vertices. The empty edge list is one isolated vertex.
    pub fn from_edges(edges: &[(usize, usize, Length)]) -> Result<Self, LengthError> {
        let n = edges.len() + 1;
        let mut adjacent = vec![Vec::new(); n];
        for &(a, b, length) in edges {
            if a >= n || b >= n || a == b {
                return Err(LengthError::NotTree);
            }
            adjacent[a].push((b, length));
            adjacent[b].push((a, length));
        }
        let mut group = vec![usize::MAX; n];
        group[0] = 0;
        let mut order = vec![0];
        let mut paths = Vec::new();
        for i in 0..n {
            // Connected with n-1 edges is exactly a tree, including for a multigraph.
            let &v = order.get(i).ok_or(LengthError::NotTree)?;
            for &(u, length) in &adjacent[v] {
                if group[u] != usize::MAX {
                    continue;
                }
                group[u] = if length == Length::Finite(0) {
                    group[v]
                } else {
                    paths.push((group[v], length));
                    paths.len()
                };
                order.push(u);
            }
        }
        if paths.iter().any(|p| p.1 == Length::Infinite) {
            shorten_ray_prefixes(&mut paths);
        }

        // A subtree's numerator is its determinant; its denominator deletes
        // its root. A child loads its parent by x times their reciprocal.
        let mut children = vec![Vec::new(); paths.len() + 1];
        let mut infinite_factors = 0;
        for v in (0..children.len()).rev() {
            let mut r = Reading::pivot(false, &children[v], None)?;
            add_shift(&mut r.numerator, &r.denominator, 1)?; // diagonal 1+x, not 1
            if v == 0 {
                return Ok(Self {
                    coefficients: r.numerator,
                    infinite_factors,
                });
            }
            let (p, length) = paths[v - 1];
            match length {
                Length::Finite(m) => extend(&mut r, m - 1)?,
                Length::Infinite => {
                    // (1-x) times the path transfer tends to (N-xD, N-xD).
                    let mut tail = r.denominator;
                    for c in &mut tail {
                        *c = c.checked_neg().ok_or(Error::ArithmeticLimit)?;
                    }
                    add_shift(&mut r.numerator, &tail, 1)?;
                    r.denominator = r.numerator.clone();
                    infinite_factors += 1;
                }
            }
            r.denominator.insert(0, 0); // edge product x
            children[p].push((1, r));
            children[v] = Vec::new();
        }
        unreachable!("the tree has a root")
    }
}

// A finite run of degree-two marks followed by an infinite edge still
// has infinite length. Replace its finite spans by single edges before
// choosing a direction of elimination: expanding them first can overflow
// even though they vanish in the limit. Keep every original infinite factor.
fn shorten_ray_prefixes(paths: &mut [(usize, Length)]) {
    // Edges have IDs 1..=n, equal to their child vertex. At a two-valent
    // mark the xor of the incident IDs recovers the other one.
    let mut incident = vec![(0usize, 0usize); paths.len() + 1];
    for (index, &(parent, _)) in paths.iter().enumerate() {
        let edge = index + 1;
        for v in [parent, edge] {
            incident[v].0 += 1;
            incident[v].1 ^= edge;
        }
    }
    for i in 0..paths.len() {
        if paths[i].1 != Length::Infinite {
            continue;
        }
        for mut v in [paths[i].0, i + 1] {
            let mut edge = i + 1;
            while incident[v].0 == 2 {
                edge ^= incident[v].1;
                let (parent, length) = &mut paths[edge - 1];
                if *length == Length::Infinite {
                    break;
                }
                *length = Length::Finite(1);
                v = if v == edge { *parent } else { edge };
            }
        }
    }
}

fn zeros(n: usize) -> Result<Vec<i128>, Error> {
    let mut v = Vec::new();
    v.try_reserve_exact(n).map_err(|_| Error::ArithmeticLimit)?;
    v.resize(n, 0);
    Ok(v)
}

fn add_shift(out: &mut Vec<i128>, a: &[i128], k: usize) -> Result<(), Error> {
    let n = k.checked_add(a.len()).ok_or(Error::ArithmeticLimit)?;
    if n > out.len() {
        out.try_reserve(n - out.len())
            .map_err(|_| Error::ArithmeticLimit)?;
        out.resize(n, 0);
    }
    for (s, &c) in out[k..].iter_mut().zip(a) {
        *s = add(*s, c)?;
    }
    trim(out);
    Ok(())
}

// Insert k degree-two nodes. N_j = N + (x+...+x^j)(N-D), D_j=N_{j-1}.
fn extend(r: &mut Reading, k: usize) -> Result<(), Error> {
    if k == 0 {
        return Ok(());
    }
    let mut delta = r.numerator.clone();
    delta.resize(delta.len().max(r.denominator.len()), 0);
    for (a, &b) in delta.iter_mut().zip(&r.denominator) {
        *a = sub(*a, b)?;
    }
    trim(&mut delta);
    if delta.is_empty() {
        return Ok(());
    }
    let n = delta.len().checked_add(k).ok_or(Error::ArithmeticLimit)?;
    let mut prev = zeros(r.numerator.len().max(n))?;
    let mut window = 0;
    for (i, c) in prev.iter_mut().enumerate() {
        if let Some(&a) = i.checked_sub(1).and_then(|j| delta.get(j)) {
            window = add(window, a)?;
        }
        if let Some(&a) = i.checked_sub(k).and_then(|j| delta.get(j)) {
            window = sub(window, a)?;
        }
        *c = add(window, r.numerator.get(i).copied().unwrap_or(0))?;
    }
    trim(&mut prev);
    r.numerator.clone_from(&prev);
    add_shift(&mut r.numerator, &delta, k)?;
    r.denominator = prev;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_finite_prefix_of_an_infinite_ray_has_no_length_cost() {
        use Length::{Finite as F, Infinite as I};
        for (first, last) in [(F(usize::MAX), I), (I, F(usize::MAX))] {
            for k in [0, 1, usize::MAX] {
                let law =
                    LengthLaw::from_edges(&[(0, 1, first), (1, 2, F(k)), (2, 3, last)]).unwrap();
                assert_eq!(law.coefficients, [1]);
                assert_eq!(law.infinite_factors, 1);
            }
        }
        let both = LengthLaw::from_edges(&[(0, 1, I), (1, 2, F(usize::MAX)), (2, 3, I)]).unwrap();
        assert_eq!(both.coefficients, [1, -1]);
        assert_eq!(both.infinite_factors, 2);
    }
}
