//! Estimate the next width of a homogeneous wave, not its CPU entitlement.
//! The host owns the clock, selects a comparable completed attempt and expires
//! it. Keep separate histories for unlike phases, including a shared prebuild.

use crate::admission::{Decision, Offer, Room, Window, choose};

/// One finished child in a single clock domain. Identity survives redelivery.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Child<K> {
    /// Host identity including root, attempt and phase.
    pub key: K,
    /// Unique within this attempt, not a reusable process slot.
    pub id: u64,
    /// Inclusive start tick.
    pub start: u64,
    /// Exclusive end tick.
    pub end: u64,
}

/// Count simultaneous children, not accumulated work or CPU time.
///
/// Supply the number of distinct starts at successful closure, or `None`
/// for an open, cancelled or incompletely monitored attempt. Until every
/// completion arrives the peak is unknown. Indistinguishable endpoints
/// (including a job shorter than clock resolution) cannot prove idleness.
/// An empty, closed attempt *can* report zero. The caller must attest the
/// membership of the batch, not infer closure from received completions.
///
/// Reorders caller storage by ID. Exact for small batches without allocating
/// a second event list: a maximum occurs at some start. At most quadratic
/// work in the supplied records; duplicates count once.
pub fn peak<K: Eq>(key: &K, starts: Option<usize>, records: &mut [Child<K>]) -> Room {
    let Some(count) = starts else {
        return Room::Missing;
    };
    if records.iter().any(|r| r.key != *key) {
        return Room::Stale;
    }
    records.sort_unstable_by_key(|r| r.id);
    let unique = || records.chunk_by(|a, b| a.id == b.id);
    for group in unique() {
        let first = &group[0];
        if first.end <= first.start || group[1..].iter().any(|r| r != first) {
            return Room::Missing;
        }
    }
    if unique().count() != count {
        return Room::Missing;
    }
    let mut high = 0;
    for group in unique() {
        let tick = group[0].start;
        let live = unique()
            .filter(|g| g[0].start <= tick && tick < g[0].end)
            .count();
        high = high.max(live);
    }
    Room::Fresh(high)
}

/// Soft occupancy model. One root and each of its simultaneous children
/// cost one unit apiece. Do not substitute accumulated CPU time or peak RSS.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Load {
    /// Estimated total usable units, not a permit count.
    pub capacity: usize,
    /// Total occupancy including running work (not just background load).
    pub occupied: Room,
    /// Last comparable per-root child peak, or missing/stale evidence.
    pub children: Room,
}

impl Load {
    /// Propose a total width for required work of equal positive value.
    /// Reserve the larger of inclusive load and estimated live demand once.
    /// Even with no usable estimate, allow one start from idle within the
    /// hard ceiling. The host must recheck rights before accepting any start.
    ///
    /// `selected` refers to the single proposed batch, not a worker ID.
    /// No history or allocation; retain the latest completed observation
    /// and its identity/freshness separately from the live permit ledger.
    #[must_use]
    pub fn width(self, ceiling: usize, active: usize, pending: usize) -> Decision {
        let room = match (self.occupied, self.children) {
            (Room::Stale, _) | (_, Room::Stale) => Room::Stale,
            (Room::Missing, _) | (_, Room::Missing) => Room::Missing,
            (Room::Fresh(used), Room::Fresh(children)) => {
                // A root too large to represent cannot fit any soft capacity.
                let slots = children.checked_add(1).map_or(0, |cost| {
                    let reserved = used.max(active.saturating_mul(cost));
                    self.capacity.saturating_sub(reserved) / cost
                });
                Room::Fresh(slots)
            }
        };
        let window = Window {
            ceiling,
            active,
            room,
            progress: true,
        };
        let available = match room {
            Room::Fresh(n) => n,
            _ => 0,
        };
        // With identical gains only the widest fitting batch can win.
        // Offer at least one if pending so choose reports the actual refusal.
        let starts = pending.min(available.min(ceiling.saturating_sub(active)).max(1));
        choose(
            window,
            &[Offer {
                starts,
                demand: starts,
                saving: starts as u64,
                transition: 0,
            }],
        )
    }
}
