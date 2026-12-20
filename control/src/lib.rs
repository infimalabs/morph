#![no_std]
#![forbid(unsafe_code)]
#![warn(missing_docs)]

//! Choose the next starts, not the work that is eligible to run.
//!
//! A host offers legal batches relative to the same snapshot. It owns the
//! permits, rechecks the snapshot before dispatch and accounts for releases.
//! A stale observation is not a release. No clock or execution authority lives here.

pub mod evidence;
pub mod interference;
pub mod nested;
pub mod partition;
pub mod permits;
pub mod retention;
pub mod retry;
pub mod wake;

/// Estimated room for **additional** demand, after accounting for running work.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Room {
    /// The host considers this many units available now.
    Fresh(usize),
    /// No measurement was available.
    Missing,
    /// The measurement is no longer usable.
    Stale,
}

/// Outstanding commitments and the rule for starting from idle.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Window {
    /// Hard upper bound on simultaneous commitments, possibly zero.
    pub ceiling: usize,
    /// Already committed, including pending starts not yet observed running.
    pub active: usize,
    /// Soft estimate, in the same units as [`Offer::demand`].
    pub room: Room,
    /// Allow a single profitable start from idle despite the soft estimate.
    pub progress: bool,
}

/// One indivisible alternative. Prices must use a common unit across offers.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Offer {
    /// Additional commitments, not the new total.
    pub starts: usize,
    /// Additional load, which need not equal the number of commitments.
    pub demand: usize,
    /// Expected saving relative to waiting.
    pub saving: u64,
    /// Cost of taking this alternative from the current state.
    pub transition: u64,
}

/// What constrained a proposal, in priority order.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Constraint {
    /// Existing grants must drain before even the ceiling can be met.
    Overcommitted,
    /// The active count plus the proposal cannot be represented.
    Overflow,
    /// The proposed total exceeds the hard limit.
    Ceiling,
    /// No additional work, or no positive net saving.
    NoGain,
    /// Positive demand cannot be priced without a reading.
    Missing,
    /// Positive demand needs a newer reading.
    Stale,
    /// The measured room is too small.
    Pressure,
}

/// A proposal, not a receipt. The host can decline it without rolling back state.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Decision {
    /// Index in the supplied menu; `None` means wait.
    pub selected: Option<usize>,
    /// Total if accepted. Subtract the input active count to get new starts.
    pub committed: usize,
    /// First constraint encountered in menu order, including soft pressure
    /// overridden by idle progress. An empty menu normally has no constraint.
    pub first: Option<Constraint>,
}

/// Maximize positive saving net of transition cost among feasible offers.
/// Waiting wins a tie at zero; otherwise the first equally good offer wins.
/// An unrepresentable offer is refused independently of the others. Linear
/// time, constant space. No offer cancels outstanding work.
///
/// ```
/// use morph_control::{choose, Offer, Room, Window};
/// let now = Window { ceiling: 3, active: 1, room: Room::Fresh(2), progress: false };
/// let small = Offer { starts: 1, demand: 2, saving: 5, transition: 1 };
/// let large = Offer { starts: 2, demand: 3, saving: 9, transition: 1 };
/// let plan = choose(now, &[large, small]);
/// assert_eq!((plan.selected, plan.committed), (Some(1), 2));
/// ```
#[must_use]
pub fn choose(window: Window, offers: &[Offer]) -> Decision {
    let mut decision = Decision {
        selected: None,
        committed: window.active,
        first: None,
    };
    if window.active > window.ceiling {
        decision.first = Some(Constraint::Overcommitted);
        return decision;
    }
    let eligible = offers.iter().map(|offer| {
        let Some(total) = window.active.checked_add(offer.starts) else {
            decision.first.get_or_insert(Constraint::Overflow);
            return None;
        };
        if total > window.ceiling {
            decision.first.get_or_insert(Constraint::Ceiling);
            return None;
        }
        if offer.starts == 0 || offer.saving <= offer.transition {
            decision.first.get_or_insert(Constraint::NoGain);
            return None;
        }
        if let Some(reason) = window.room.constraint(offer.demand) {
            decision.first.get_or_insert(reason);
            if !(window.progress && window.active == 0 && offer.starts == 1) {
                return None;
            }
        }
        Some(morph::menu::Offer {
            spend: offer.starts,
            demand: offer.demand,
            saving: offer.saving,
            transition: offer.transition,
        })
    });
    if let Some((index, winner)) = morph::menu::single(eligible) {
        decision.selected = Some(index);
        decision.committed += winner.spend;
    }
    decision
}

impl Room {
    fn constraint(self, demand: usize) -> Option<Constraint> {
        if demand == 0 {
            return None;
        }
        match self {
            Self::Missing => Some(Constraint::Missing),
            Self::Stale => Some(Constraint::Stale),
            Self::Fresh(free) if demand > free => Some(Constraint::Pressure),
            Self::Fresh(_) => None,
        }
    }
}
