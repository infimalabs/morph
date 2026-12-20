//! Reprice a complete menu without changing its admission rules.
//!
//! Use the original offers, not the winner per resource pair retained by
//! [`crate::plan::Table`]. Price shared work once as a joint alternative.
//! A local optimum says nothing about simultaneous rights at another caller.

use crate::{Offer, Room};
use core::{cmp::Ordering, num::NonZeroU64};

/// Nonnegative points per unit of disruption. Equivalent fractions compare equal.
#[derive(Clone, Copy, Debug)]
pub struct Price {
    /// Benefit units.
    pub points: u64,
    /// Disruption units.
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

/// Stable positions are identities. Do not remove disabled positions on restart.
#[derive(Clone, Copy, Debug)]
pub enum Alternative {
    /// Not an option in this snapshot.
    Disabled,
    /// Legal but the caller lacks comparable charges or a complete quote.
    Unpriced,
    /// `saving` is benefit and `transition` is disruption, before pricing.
    Ready(Offer),
}

/// A change of winner at a finite price.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Edge {
    /// Exact crossing, not necessarily reduced.
    pub price: Price,
    /// Stable winner at equality. The interval includes this edge iff it owns the tie.
    pub owner: usize,
    /// Winner immediately outside this edge (nonnegative prices only).
    pub beyond: usize,
}

/// One selection and its maximal price interval for this immutable menu.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Pick {
    /// Index of the selected offer.
    pub index: usize,
    /// `None` if the interval reaches and includes zero.
    pub lower: Option<Edge>,
    /// `None` if there is no higher price that changes this choice.
    pub upper: Option<Edge>,
}

/// No partial ranking is returned.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Refusal {
    /// No legal alternative fits both limits.
    Empty,
    /// Missing or incomparable quote at this index.
    Unpriced(usize),
    /// The scaled benefit or disruption exceeds the signed score domain.
    Overflow(usize),
}

/// Maximize `saving − price × transition`, keeping the earliest exact tie.
/// Give the remaining hard rights **after** commitments and the soft room
/// for additional demand. Eligibility is fixed throughout the interval:
/// any mandatory progress exception must already be resolved by the caller.
/// Include a zero offer first if waiting is allowed. Otherwise even a loss
/// may win. This call neither grants rights nor changes the ceiling.
///
/// Two scans, constant workspace, no scratch or allocation. Retain the source
/// menu for another quote outside the interval or after a change of eligibility.
///
/// # Errors
/// Refuses an unpriced choice, an empty feasible set or a scaled term outside
/// `i128`. Common factors in the input price can be cancelled by the caller.
pub fn select(
    menu: &[Alternative],
    price: Price,
    free: usize,
    room: Room,
) -> Result<Pick, Refusal> {
    let feasible = |offer: Offer| offer.starts <= free && room.constraint(offer.demand).is_none();
    let mut best = None;
    for (i, &entry) in menu.iter().enumerate() {
        let offer = match entry {
            Alternative::Disabled => continue,
            Alternative::Unpriced => return Err(Refusal::Unpriced(i)),
            Alternative::Ready(o) if !feasible(o) => continue,
            Alternative::Ready(o) => o,
        };
        let scale = |a: u64, b: u64| {
            i128::from(a)
                .checked_mul(b.into())
                .ok_or(Refusal::Overflow(i))
        };
        let score =
            scale(offer.saving, price.units.get())? - scale(offer.transition, price.points)?;
        if best.is_none_or(|(value, _, _)| score > value) {
            best = Some((score, i, offer));
        }
    }
    let (_, index, selected) = best.ok_or(Refusal::Empty)?;
    let mut pick = Pick {
        index,
        lower: None,
        upper: None,
    };
    for (i, &entry) in menu.iter().enumerate() {
        let Alternative::Ready(other) = entry else {
            continue;
        };
        if !feasible(other) {
            continue;
        }
        let Some(units) = NonZeroU64::new(selected.transition.abs_diff(other.transition)) else {
            continue;
        };
        let lower = other.transition > selected.transition;
        // Ignore intersections strictly left of the price domain.
        if (lower && other.saving < selected.saving) || (!lower && other.saving > selected.saving) {
            continue;
        }
        let price = Price {
            points: selected.saving.abs_diff(other.saving),
            units,
        };
        let edge = if lower {
            &mut pick.lower
        } else {
            &mut pick.upper
        };
        let next = Edge {
            price,
            owner: index.min(i),
            beyond: i,
        };
        let Some(bound) = edge else {
            *edge = Some(next);
            continue;
        };
        if price == bound.price {
            bound.owner = bound.owner.min(i);
            // At a multiway tie the extreme slope wins just past it.
            let Alternative::Ready(previous) = menu[bound.beyond] else {
                unreachable!()
            };
            if (lower && other.transition > previous.transition)
                || (!lower && other.transition < previous.transition)
            {
                bound.beyond = i;
            }
        } else if (price > bound.price) == lower {
            *bound = next;
        }
    }
    if let Some(edge) = pick.lower.as_mut().filter(|edge| edge.price.points == 0) {
        // There is no negative-price neighbor. The only possible rival is at zero.
        edge.beyond = edge.owner;
        if edge.owner == index {
            pick.lower = None;
        }
    }
    Ok(pick)
}
