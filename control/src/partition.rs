//! Choose receipt boundaries within **one** compatible, canonically ordered run.
//! Selection, fences, proof identity, actual deadlines and admission of one plan
//! for all workers remain the caller's responsibility.

use core::ops::Range;

/// One required item. Missing duration is not a zero-cost observation.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Estimate {
    /// Expected serial execution time in the caller's ticks.
    pub ticks: Option<u32>,
    /// Prior stops here followed by a retry with unchanged inputs.
    pub retries: u32,
}

/// One slot of reusable planner storage per item.
#[derive(Clone, Copy, Debug, Default)]
pub struct Cut {
    cost: u128,
    end: usize,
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
    let cuts = scratch.get_mut(..items.len()).ok_or(Refusal::Storage)?;
    for start in (0..items.len()).rev() {
        let mut elapsed = 0_u32;
        let mut cost = u128::from(price);
        let mut best = None;
        for (index, item) in items.iter().enumerate().skip(start) {
            let ticks = item.ticks.ok_or(Refusal::Unknown(index))?;
            if elapsed == limit || ticks > limit - elapsed {
                break;
            }
            // Per item: at most a u64 dispatch and a u32 × u32 retry bill.
            // Even a full addressable slice of Estimates fits in u128.
            cost += u128::from(elapsed) * u128::from(item.retries);
            elapsed += ticks;
            let end = index + 1;
            let total = cost + cuts.get(end).map_or(0, |suffix| suffix.cost);
            if best.is_none_or(|cut: Cut| total <= cut.cost) {
                best = Some(Cut { cost: total, end });
            }
        }
        cuts[start] = best.ok_or(Refusal::Oversize(start))?;
    }
    let mut start = 0;
    Ok(core::iter::from_fn(move || {
        let end = cuts.get(start)?.end;
        Some(core::mem::replace(&mut start, end)..end)
    }))
}
