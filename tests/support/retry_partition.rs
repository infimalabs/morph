//! Choose receipt boundaries within **one** compatible, canonically ordered run.
//! Selection, fences, proof identity, actual deadlines and admission of one plan
//! for all workers remain the caller's responsibility.

use core::ops::Range;
use morph::partition::ordered::{Cut, Error, Span, minimize};

/// One required item. Missing duration is not a zero-cost observation.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Estimate {
    /// Expected serial execution time in the caller's ticks.
    pub ticks: Option<u32>,
    /// Prior stops here followed by a retry with unchanged inputs.
    pub retries: u32,
}

/// No partial plan can be used on refusal.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Refusal {
    /// Need one slot per item.
    Storage,
    /// An item has no estimate.
    Unknown(usize),
    /// Even alone, this item could not start and finish within the deadline.
    Oversize(usize),
}

/// Minimize total dispatch price plus successful prefix work repeated on retry.
///
/// `price` is ticks per group **summed over the observation window**. A failed
/// item's own cost and its extra dispatch are independent of the boundaries.
/// Each group's predicted execution must fit `limit`, excluding dispatch.
/// A final item can spend the last tick, but even a zero-tick item needs
/// positive time remaining when it starts.
/// The model assumes a restart can reuse every earlier completed group. It
/// does not price a source edit as a retry with unchanged inputs.
///
/// Returns nonempty contiguous ranges, preferring the longest first group on
/// ties. Worst case quadratic time, linear caller storage, no allocation.
pub fn partition<'a>(
    items: &[Estimate],
    price: u64,
    limit: u32,
    scratch: &'a mut [Cut],
) -> Result<impl Iterator<Item = Range<usize>> + use<'a>, Refusal> {
    let plan = minimize(items.len(), scratch, |_| extend(items, price, limit)).map_err(
        |error| match error {
            Error::Storage => Refusal::Storage,
            _ => invalid_item(items, limit),
        },
    )?;
    Ok(plan.ranges())
}

pub fn extend(items: &[Estimate], price: u64, limit: u32) -> impl FnMut(usize) -> Span + '_ {
    let mut elapsed = 0_u32;
    let mut charge = u128::from(price);
    move |end| {
        let item = items[end - 1];
        let Some(ticks) = item.ticks else {
            return Span::Unknown;
        };
        if elapsed == limit || ticks > limit - elapsed {
            return Span::End;
        }
        // The prefix fits in u32. Even across an addressable slice of
        // Estimates, the u64 dispatch and u32 × u32 retry bills fit in u128.
        charge += u128::from(elapsed) * u128::from(item.retries);
        elapsed += ticks;
        Span::Cost(charge)
    }
}

fn invalid_item(items: &[Estimate], limit: u32) -> Refusal {
    // A legal singleton at every position always gives a complete cover.
    // On refusal report the first issue the original suffix walk would see.
    items
        .iter()
        .enumerate()
        .rev()
        .find_map(|(index, item)| match item.ticks {
            None => Some(Refusal::Unknown(index)),
            Some(ticks) if limit == 0 || ticks > limit => Some(Refusal::Oversize(index)),
            _ => None,
        })
        .expect("the singleton cover fits whenever every estimate is legal")
}
