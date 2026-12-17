use super::{
    Basis, Error, PRIME, Term, echelon, next_subset, primitive, record, residue, undecided,
};
use std::{ops::Range, vec, vec::Vec};

/// `Σ coefficient · port[t] + levels[r] = 0` at every tick `t` of the
/// `r`-th range: one set of whole weights, a level of its own per range.
#[derive(Clone, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub struct Balance {
    /// Terms in ascending port order, every offset zero.
    pub terms: Vec<Term>,
    /// One level per range, in the caller's order: a port of their own to
    /// read across episodes.
    pub levels: Vec<i128>,
}

/// What later samples say of a [`Balance`], read in time order.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Held {
    /// At most one row: it sets a level and confirms nothing.
    Unconfirmed,
    /// Every row after the first keeps the level the first set.
    Kept { level: i128, rows: usize },
    /// The first tick whose row moved off the level the first row set.
    Broken { level: i128, at: usize },
}

impl Balance {
    /// `Σ coefficient · port[tick]`, or a refusal past `i128`.
    fn sum(&self, ports: &[&[i64]], tick: usize) -> Result<i128, Error> {
        self.terms.iter().try_fold(0_i128, |sum, term| {
            term.coefficient
                .checked_mul(i128::from(ports[term.port][tick]))
                .and_then(|value| sum.checked_add(value))
                .ok_or(Error::Refused)
        })
    }

    /// Test the weights on `range`, which may start at a new level: the first
    /// row sets it, and each later row keeps it or breaks the balance. The
    /// ranges the balance was learned from, and its levels, are untouched.
    /// A nonempty range must fit every referenced port or [`Error::Shape`]
    /// is returned. The distance between two checked sums need not fit `i128`.
    pub fn check(&self, ports: &[&[i64]], range: Range<usize>) -> Result<Held, Error> {
        let mut ticks = range.clone();
        let Some(first) = ticks.next() else {
            return Ok(Held::Unconfirmed);
        };
        for term in &self.terms {
            if ports
                .get(term.port)
                .is_none_or(|port| port.len() < range.end)
            {
                return Err(Error::Shape);
            }
        }
        let initial = self.sum(ports, first)?;
        let level = initial.checked_neg().ok_or(Error::Refused)?;
        for at in ticks {
            if self.sum(ports, at)? != initial {
                return Ok(Held::Broken { level, at });
            }
        }
        Ok(match range.len() {
            1 => Held::Unconfirmed,
            rows => Held::Kept { level, rows },
        })
    }
}

/// Balances shared by short pieces of the same ports: disjoint `ranges` on
/// the ports' clock, in time order. Each range keeps its own level, and
/// changes are taken only within a range, so a jump between pieces teaches
/// nothing. A one-row piece has a level but no change.
///
/// For each port, the balances on the fewest ports, keeping every tie, or
/// the refusal that stopped the search. An `m`-term balance needs rank
/// `m − 1` among its ports' changes and at least `m + 1` changes, one more
/// than the unknowns once each piece has paid for its level. Ranks are first
/// decided modulo the reader's prime and the rest exactly; a difference of
/// two samples is kept whole, past `i64`.
///
/// ```
/// use morph::experimental::ports::balances;
/// // 2a − 3b + level = 0 within each piece, at three unrelated levels.
/// let a = [3, 6, 0, 0, 3, 9, 15];
/// let b = [0, 2, 0, 1, 3, 1, 5];
/// let found = balances(&[&a, &b], &[0..2, 3..5, 5..7]).unwrap();
/// let balance = &found[0].as_ref().unwrap()[0];
/// assert_eq!(balance.terms.iter().map(|t| t.coefficient).collect::<Vec<_>>(), [2, -3]);
/// assert_eq!(balance.levels, [-6, 3, -15]);
/// ```
pub fn balances(
    ports: &[&[i64]],
    ranges: &[Range<usize>],
) -> Result<Vec<Result<Vec<Balance>, Error>>, Error> {
    let length = ports.first().ok_or(Error::Shape)?.len();
    let ordered = ranges.windows(2).all(|pair| pair[0].end <= pair[1].start);
    let fits = ranges.iter().all(|r| r.start < r.end && r.end <= length);
    if ports.iter().any(|p| p.len() != length) || !ordered || !fits {
        return Err(Error::Shape);
    }
    let n = ports.len();
    // The tick each change ends on.
    let at: Vec<usize> = ranges.iter().flat_map(|r| r.start + 1..r.end).collect();
    let changes = at.len();
    let mut found = vec![Ok(Vec::new()); n];
    for k in 1..=n.min(changes.saturating_sub(1)) {
        let open: Vec<_> = found.iter().map(undecided).collect();
        if !open.contains(&true) {
            break;
        }
        let mut subset: Vec<usize> = (0..k).collect();
        let mut basis = Basis::homogeneous(k);
        loop {
            if subset.iter().any(|&j| open[j]) {
                let result = balance(ports, ranges, &subset, &at, &mut basis);
                record(&mut found, &open, &subset, result);
            }
            if !next_subset(&mut subset, n) {
                break;
            }
        }
    }
    for list in found.iter_mut().flatten() {
        list.sort();
    }
    Ok(found)
}

/// The one balance among these ports, when their changes have rank one less
/// than the ports and every port takes part.
fn balance(
    ports: &[&[i64]],
    ranges: &[Range<usize>],
    subset: &[usize],
    at: &[usize],
    basis: &mut Basis,
) -> Result<Option<Balance>, Error> {
    let (k, changes) = (subset.len(), at.len());
    let change = |i: usize, t: usize| (ports[subset[i]][at[t] - 1], ports[subset[i]][at[t]]);
    let full = basis.residues(changes, |i, t| {
        let (old, new) = change(i, t);
        (residue(new) + PRIME - residue(old)) % PRIME
    });
    if full {
        return Ok(None);
    }
    let mut rows: Vec<Vec<i128>> = (0..k)
        .map(|i| {
            let mut row = vec![0_i128; changes + k];
            for (t, x) in row[..changes].iter_mut().enumerate() {
                let (old, new) = change(i, t);
                *x = i128::from(new) - i128::from(old);
            }
            row[changes + i] = 1;
            row
        })
        .collect();
    let rank = echelon(&mut rows, changes)?;
    // A second balance would leave some port out, and that one belongs to a
    // smaller choice.
    if rank + 1 != k {
        return Ok(None);
    }
    let weights = &mut rows[rank][changes..];
    if weights.contains(&0) {
        return Ok(None);
    }
    primitive(weights)?;
    if weights.contains(&i128::MIN) {
        return Err(Error::Refused);
    }
    let mut found = Balance {
        terms: subset
            .iter()
            .zip(weights.iter())
            .map(|(&port, &coefficient)| Term {
                port,
                offset: 0,
                coefficient,
            })
            .collect(),
        levels: Vec::with_capacity(ranges.len()),
    };
    for range in ranges {
        let level = found.sum(ports, range.start)?;
        found
            .levels
            .push(level.checked_neg().ok_or(Error::Refused)?);
    }
    Ok(Some(found))
}
