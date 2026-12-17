//! Does every possible world call for the same action?
//!
//! In [`decide`], bit `i` names the same world in every mask. A negative
//! reply rules out worlds that would have answered yes. No reply leaves
//! the mask unchanged unless the caller can rule out worlds on timeout.
//!
//! [`Verdict::Buy`] means a reply could settle the action. To ask whether
//! the expected saving exceeds the fee, use [`crate::paid_read::price_read`].
//! A fee tie means stop. Neither calculation grants permission to read.
//!
//! See `docs/proofs/acquisition.md` in the unpacked crate. In a full checkout,
//! replay the queue with `cargo run --locked --offline --features experimental --example paid_read`.

use std::collections::{BTreeMap, btree_map::Entry};

/// Build a decoder from `(current label, required answer)` rows in caller order.
/// Each key maps to `(first row index, answer)`. Missing keys have no witness.
/// On disagreement return the first row for the offending key and the first
/// later row that contradicts it. Refusal may itself be an answer (`Option`).
///
/// For one-step prediction the answer is the label *after the same operation*.
/// Success on a sample says nothing about omitted starts. To iterate a label
/// as state, cover an invariant domain and check each allowed operation.
/// For `n` rows and `k` distinct keys this takes `O(n log(k+1))` key comparisons
/// and stores one entry per key. Keys need not be dense; no cloning is required.
///
/// ```
/// use morph::experimental::evidence::witnessed_decoder;
///
/// let rows = [("shut", None), ("open", Some(7)), ("shut", None)];
/// let decoder = witnessed_decoder(rows).unwrap();
/// assert_eq!(decoder.get("shut"), Some(&(0, None))); // known refusal
/// assert_eq!(decoder.get("ajar"), None);             // never observed
/// assert_eq!(witnessed_decoder(rows.into_iter().chain([("shut", Some(7))])), Err((0, 3)));
/// ```
pub fn witnessed_decoder<L: Ord, V: Eq>(
    rows: impl IntoIterator<Item = (L, V)>,
) -> Result<BTreeMap<L, (usize, V)>, (usize, usize)> {
    let mut decoder = BTreeMap::new();
    for (row, (label, answer)) in rows.into_iter().enumerate() {
        match decoder.entry(label) {
            Entry::Vacant(entry) => {
                entry.insert((row, answer));
            }
            Entry::Occupied(entry) => {
                let (first, expected) = entry.get();
                if *expected != answer {
                    return Err((*first, row));
                }
            }
        }
    }
    Ok(decoder)
}

/// Which slots to divide, and by how much the answer changes between two frames.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RatioProbe {
    /// Slot to read above the fraction bar.
    pub numerator: usize,
    /// Slot to read below the fraction bar.
    pub denominator: usize,
    /// First frame's reading divided by the second's, as an unreduced fraction ≥ 1.
    pub contrast: (u128, u128),
}

/// Choose the most separating ratio of two slots when each frame has its own unit.
///
/// For positive frames `x` and `y`, the first maximum and first minimum of
/// `x[i]/y[i]` give the numerator and denominator. This also beats or ties
/// every ratio of two nonzero, nonnegative weighted sums: each sum's change
/// factor is a weighted mean of those same slot factors. Proportional frames
/// return the same slot twice and contrast one.
///
/// If a reading `s` can be reported anywhere in `[s/g, s*g]` for `g >= 1`,
/// guaranteed separation requires contrast strictly above `g*g`. This assumes
/// every slot is accessible at that precision. Returns `None` for empty,
/// unequal-length or zero-containing frames. One pass and constant space;
/// all comparisons and output products of two `u64` values fit `u128`.
///
/// ```
/// use morph::experimental::evidence::ratio_probe;
///
/// let probe = ratio_probe(&[9, 12, 16], &[12, 16, 21]).unwrap();
/// assert_eq!((probe.numerator, probe.denominator), (2, 0));
/// let (n, d) = probe.contrast;
/// assert_eq!(63 * n, 64 * d); // 16/9 versus 21/12
/// ```
pub fn ratio_probe(x: &[u64], y: &[u64]) -> Option<RatioProbe> {
    if x.is_empty() || x.len() != y.len() {
        return None;
    }
    let cross = |i: usize, j: usize| u128::from(x[i]) * u128::from(y[j]);
    let (mut high, mut low) = (0, 0);
    for i in 0..x.len() {
        if x[i] == 0 || y[i] == 0 {
            return None;
        }
        if cross(i, high) > cross(high, i) {
            high = i;
        } else if cross(i, low) < cross(low, i) {
            low = i;
        }
    }
    Some(RatioProbe {
        numerator: high,
        denominator: low,
        contrast: (cross(high, low), cross(low, high)),
    })
}

/// What the retained bin totals say about the number of flags in a new selection.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FlagCount {
    /// Least possible count. Every count through `high` is possible.
    pub low: usize,
    /// Greatest possible count.
    pub high: usize,
    /// Minimum worst-case individual flag reads for the exact count or **any**
    /// threshold still open. A settled threshold needs no reads.
    pub probes: usize,
}

impl FlagCount {
    /// Can we answer without going back to the source? `None` leaves both answers possible.
    pub fn at_least(self, threshold: usize) -> Option<bool> {
        if threshold <= self.low {
            Some(true)
        } else if threshold > self.high {
            Some(false)
        } else {
            None
        }
    }
}

/// Count flags in a later selection from `(sites, flags, selected_sites)` per bin.
///
/// Each site holds one bit. Bins are disjoint, and **every** placement matching
/// the totals is possible, independently in each bin. The selection is fixed
/// before probing. Combine all its pieces in a bin before passing that bin once.
/// A probe reads any one site on the same snapshot, not a range or a machine word.
/// In each uncertain bin count the shorter side, subtracting from the old total
/// if that side was outside. The bounds do not recover identities.
///
/// One pass, constant space. Returns `None` if a count exceeds its bin size or
/// the upper bound or probe bill overflows `usize`. An empty input gives zero.
/// See the decision-tree check in `cargo test --locked --offline --features
/// experimental --example intersect_views`.
///
/// ```
/// use morph::experimental::evidence::flag_count;
///
/// // Two keys among ranks 14, 15, 16 are present. The new filter keeps 14 and 16.
/// let q = flag_count([(3, 2, 2)]).unwrap();
/// assert_eq!(q.at_least(1), Some(true));
/// assert_eq!(q.at_least(2), None);
/// assert_eq!(q.probes, 1); // ask only about 15
/// assert_eq!(q.at_least(3), Some(false));
/// ```
pub fn flag_count(bins: impl IntoIterator<Item = (usize, usize, usize)>) -> Option<FlagCount> {
    let mut count = FlagCount {
        low: 0,
        high: 0,
        probes: 0,
    };
    for (sites, flags, selected) in bins {
        if flags > sites {
            return None;
        }
        let outside = sites.checked_sub(selected)?;
        let low = flags.saturating_sub(outside);
        let high = flags.min(selected);
        count.high = count.high.checked_add(high)?;
        count.low += low; // bounded by the checked upper sum
        if low != high {
            count.probes = count.probes.checked_add(selected.min(outside))?;
        }
    }
    Some(count)
}

/// Outcome at one epoch, including a recommendation, never authority to buy or act.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Verdict {
    /// The remaining worlds agree on the action.
    Action(bool),
    /// An available reading has a possible reply that would settle the action.
    Buy,
    /// The remaining worlds disagree and no available reading can settle it.
    Insufficient,
    /// The evidence no longer describes the current epoch.
    Stale,
    /// No world fits the evidence. Neither buying nor acting is warranted.
    Contradiction,
}

/// `possible` is the intersection of the trusted label masks, `positive` the
/// worlds requiring action. `available` is `Some(mask)` only if the caller can
/// afford and acquire a fresh binary label partitioned by that mask. The reader
/// recommends a purchase only if at least one possible answer resolves the action.
/// A stale epoch takes precedence over an empty intersection. At the current
/// epoch an empty intersection is a contradiction, not a reason to buy.
/// Matching epochs do not establish calibration.
///
/// ```
/// use morph::experimental::evidence::{decide, Verdict::*};
/// assert_eq!(decide(0b1110, 0b1000, Some(0b1000), 7, 7), Buy);
/// assert_eq!(decide(0b0110, 0b1000, None, 7, 7), Action(false));
/// assert_eq!(decide(0b1110, 0b1000, None, 7, 7), Insufficient);
/// assert_eq!(decide(0, 0b1000, Some(0b1000), 7, 7), Contradiction);
/// assert_eq!(decide(0, 0b1000, Some(0b1000), 7, 8), Stale);
/// ```
pub fn decide(
    possible: u64,
    positive: u64,
    available: Option<u64>,
    observed_epoch: u64,
    current_epoch: u64,
) -> Verdict {
    if observed_epoch != current_epoch {
        return Verdict::Stale;
    }
    if possible == 0 {
        return Verdict::Contradiction;
    }
    let action = |set: u64| {
        if set == 0 {
            None
        } else if set & positive == 0 {
            Some(false)
        } else if set & !positive == 0 {
            Some(true)
        } else {
            None
        }
    };
    if let Some(value) = action(possible) {
        return Verdict::Action(value);
    }
    if let Some(mask) = available
        && (action(possible & mask).is_some() || action(possible & !mask).is_some())
    {
        return Verdict::Buy;
    }
    Verdict::Insufficient
}
