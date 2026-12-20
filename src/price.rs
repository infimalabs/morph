//! How far can a unit price move before the choice changes?
//!
//! Maximize `benefit − price × units`. To minimize `loss + price × units`,
//! use `common_ceiling − loss` as benefit. The caller fixes eligibility,
//! comparable units and menu order. Include waiting explicitly if legal.
//! Even a loss can win. A price does not enforce a shared budget.
//!
//! ```
//! use morph::price::{Alternative::Ready, Price, select};
//! let menu = [Ready { benefit: 5, units: 4 }, Ready { benefit: 2, units: 0 }];
//! let quote = |points| Price { points, units: 4.try_into().unwrap() };
//! let held = select(&menu, quote(2)).unwrap();
//! assert_eq!(held.index, 0);
//! assert!(held.wins(quote(3))); // first on a tie
//! assert!(!held.strict(quote(3)));
//! assert!(!held.wins(quote(4)));
//! assert_eq!(select(&menu, quote(4)).unwrap().index, 1);
//! ```
//!
//! Keep the result with the identity of the ordered menu. A changed price
//! inside its winning range needs no new ranking. Outside, or if any fact
//! (even a rival's eligibility) changes, use the complete menu again.

use core::{cmp::Ordering, num::NonZeroU64};

/// Nonnegative benefit points per unit. Fractions need not be reduced.
#[derive(Clone, Copy, Debug)]
pub struct Price {
    /// Numerator in benefit points.
    pub points: u64,
    /// Denominator in priced units.
    pub units: NonZeroU64,
}

impl Ord for Price {
    fn cmp(&self, rhs: &Self) -> Ordering {
        let left = u128::from(self.points) * u128::from(rhs.units.get());
        let right = u128::from(rhs.points) * u128::from(self.units.get());
        left.cmp(&right)
    }
}

impl PartialOrd for Price {
    fn partial_cmp(&self, rhs: &Self) -> Option<Ordering> {
        Some(self.cmp(rhs))
    }
}

impl PartialEq for Price {
    fn eq(&self, rhs: &Self) -> bool {
        self.cmp(rhs).is_eq()
    }
}

impl Eq for Price {}

/// Stable identity is the slice index, including disabled positions.
#[derive(Clone, Copy, Debug)]
pub enum Alternative {
    /// Ineligible for this entire comparison.
    Disabled,
    /// Eligible but missing a measurement. No partial ranking is returned.
    Unpriced,
    /// Comparable at every quote.
    Ready {
        /// Whole points before charging for the units.
        benefit: u64,
        /// How many units to charge for.
        units: u64,
    },
}

/// One end of a range of optimality, including ties.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Edge {
    /// Exact crossing, not necessarily reduced.
    pub price: Price,
    /// Earliest optimal index at equality.
    pub owner: usize,
    /// Winner immediately outside this edge, not at an arbitrary distance.
    /// `None` below zero: there is no such price.
    pub beyond: Option<usize>,
}

/// All prices supporting one alternative. Its closed interval may be a point.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Support {
    /// Index of the alternative examined.
    pub index: usize,
    /// Lower crossing, or `None` if unconstrained down to and including zero.
    pub lower: Option<Edge>,
    /// Upper crossing, or `None` for an unbounded interval.
    pub upper: Option<Edge>,
    /// Earliest *other* index with identical benefit and units, if any.
    pub identical: Option<usize>,
}

impl Support {
    /// Is this alternative optimal, allowing any resolution of ties?
    pub fn contains(&self, p: Price) -> bool {
        self.lower.is_none_or(|e| p >= e.price) && self.upper.is_none_or(|e| p <= e.price)
    }

    /// Does it beat every rival strictly?
    pub fn strict(&self, p: Price) -> bool {
        self.identical.is_none()
            && self.lower.is_none_or(|e| p > e.price)
            && self.upper.is_none_or(|e| p < e.price)
    }

    /// Is it the first optimum in the unchanged menu?
    pub fn wins(&self, p: Price) -> bool {
        self.identical.is_none_or(|i| self.index < i)
            && self
                .lower
                .is_none_or(|e| p > e.price || p == e.price && e.owner == self.index)
            && self
                .upper
                .is_none_or(|e| p < e.price || p == e.price && e.owner == self.index)
    }
}

/// Why an answer cannot be supplied.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Refusal {
    /// No eligible alternatives.
    Empty,
    /// Requested index does not occur in this slice.
    OutOfRange,
    /// Missing quote at this index.
    Unpriced(usize),
    /// Scaled term at this index exceeds `i128::MAX`.
    Overflow(usize),
}

/// Select the first optimum and compute its support in two linear scans,
/// with constant workspace. Use [`Support::wins`] to reuse the answer.
///
/// # Errors
/// Refuses an empty or incomplete menu or overflow of either scaled term
/// in `benefit × denominator − units × numerator`. Reducing the input
/// fraction can avoid overflow. Crossing comparisons use full `u128` products.
pub fn select(menu: &[Alternative], price: Price) -> Result<Support, Refusal> {
    let mut best = None;
    for (i, &entry) in menu.iter().enumerate() {
        let (benefit, units) = match entry {
            Alternative::Disabled => continue,
            Alternative::Unpriced => return Err(Refusal::Unpriced(i)),
            Alternative::Ready { benefit, units } => (benefit, units),
        };
        let scale = |a: u64, b: u64| {
            i128::from(a)
                .checked_mul(b.into())
                .ok_or(Refusal::Overflow(i))
        };
        let score = scale(benefit, price.units.get())? - scale(units, price.points)?;
        if best.is_none_or(|(value, _)| score > value) {
            best = Some((score, i));
        }
    }
    let (_, index) = best.ok_or(Refusal::Empty)?;
    Ok(support(menu, index)?.expect("the maximum is supported at the input price"))
}

/// At which prices can `index` be optimal, even on a tie? `Ok(None)`
/// means disabled or never optimal. One linear scan, constant workspace.
///
/// # Errors
/// Refuses an out-of-range index or a missing quote anywhere in the menu.
pub fn support(menu: &[Alternative], index: usize) -> Result<Option<Support>, Refusal> {
    let mut range = Support {
        index,
        lower: None,
        upper: None,
        identical: None,
    };
    let selected = *menu.get(index).ok_or(Refusal::OutOfRange)?;
    let mut possible = matches!(selected, Alternative::Ready { .. });
    for (i, &other) in menu.iter().enumerate() {
        if matches!(other, Alternative::Unpriced) {
            return Err(Refusal::Unpriced(i));
        }
        if i == index || !possible {
            continue;
        }
        let Alternative::Ready { benefit, units } = selected else {
            unreachable!()
        };
        let Alternative::Ready {
            benefit: value,
            units: size,
        } = other
        else {
            continue;
        };
        // Intersect p (units - size) <= benefit - value with p >= 0.
        let Some(delta) = NonZeroU64::new(units.abs_diff(size)) else {
            possible = benefit >= value;
            if benefit == value {
                range.identical.get_or_insert(i);
            }
            continue;
        };
        let lower = size > units;
        if lower && value < benefit {
            continue;
        }
        if !lower && value > benefit {
            possible = false;
            continue;
        }
        let price = Price {
            points: benefit.abs_diff(value),
            units: delta,
        };
        let edge = if lower {
            &mut range.lower
        } else {
            &mut range.upper
        };
        let next = Edge {
            price,
            owner: index.min(i),
            beyond: Some(i),
        };
        let Some(bound) = edge else {
            *edge = Some(next);
            continue;
        };
        if price == bound.price {
            bound.owner = bound.owner.min(i);
            // The unreduced denominator is the absolute slope difference.
            // Furthest slope wins immediately beyond a simultaneous crossing.
            if delta > bound.price.units {
                bound.price = price;
                bound.beyond = Some(i);
            }
        } else if (price > bound.price) == lower {
            *bound = next;
        }
    }
    if !possible {
        return Ok(None);
    }
    let mut owner = range.identical.map_or(index, |i| index.min(i));
    if let (Some(lo), Some(hi)) = (range.lower, range.upper) {
        match lo.price.cmp(&hi.price) {
            Ordering::Greater => return Ok(None),
            Ordering::Equal => owner = owner.min(lo.owner).min(hi.owner),
            Ordering::Less => (),
        }
    }
    if let Some(lo) = &mut range.lower {
        lo.owner = lo.owner.min(owner);
        if lo.price.points == 0 {
            lo.beyond = None;
        }
    }
    if let Some(hi) = &mut range.upper {
        hi.owner = hi.owner.min(owner);
    }
    Ok(Some(range))
}

#[cfg(test)]
mod tests;
