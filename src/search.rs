//! Plan a priced binary cut with [`joint_cut`] or resume a scan with [`Cursor`].
//!
//! Use indexing for an all-eligible domain and `find` for a cheap, complete
//! scan. A cursor is for inspections that can stop or leave questions
//! open. It allocates nothing, does not order the domain, and grants no right
//! to act. Slots are ordinals in the caller's indexable view, not global IDs.
//! Transfer a paused scan only when the host can attest an unchanged prefix.
//! A different scope is still stale for ordinary inspection and recheck.
//!
//! ```
//! use morph::search::{Cursor, Order, Pause, Probe, Scope, Step};
//!
//! let scope = Scope { view: 1, rule: 2, len: 2 };
//! let step = Cursor::<1>::new(scope, Order::Any)
//!     .inspect::<&str>(scope, 1, |_| Probe::Unknown);
//! let Step::Paused(cursor, Pause::Budget) = step else { panic!("expected to pause") };
//! let Step::Found(witness) = cursor.inspect(scope, 1, |slot| {
//!     assert_eq!(slot, 1);
//!     Probe::Match("valid reply")
//! }) else { panic!("expected a witness") };
//! assert_eq!(witness.evidence, "valid reply");
//! ```

mod cap;
pub use cap::{CapFit, CapSummary, InvertedBand};

/// Identity of the ordered domain and the evidence that makes coverage valid.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Scope {
    /// Change when slot identity, traversal order, or membership changes.
    pub view: u64,
    /// Change whenever a definitive observation could change its answer.
    /// A previously unresolved observation becoming definitive need not change it.
    pub rule: u64,
    /// Number of slots in this view.
    pub len: usize,
}

/// What success promises about earlier slots.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Order {
    /// Every earlier slot must have been ruled out.
    First,
    /// A proven witness suffices even if earlier slots are unresolved.
    Any,
}

/// Host attestation for carrying coverage across two ordered views.
///
/// Each slot below `len` must retain its identity and traversal position,
/// and prior definitive rejections there must still hold. Unknowns may
/// resolve. The caller must check this against the same snapshots and
/// authorities it will use for inspection. Matching scope fields or
/// lengths alone do not establish it.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct UnchangedPrefix {
    /// The scope whose coverage is being transferred.
    pub from: Scope,
    /// The scope in which the retained prefix remains valid.
    pub to: Scope,
    /// The search order in which the coverage was established.
    pub order: Order,
    /// Exclusive end of the attested prefix, bounded by both view lengths.
    pub len: usize,
}

/// Why an unchanged-prefix transfer was refused.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum TransferError {
    /// The attestation names a different source scope or search order.
    Stale,
    /// The prefix is longer than one of the named views.
    OutOfBounds,
}

/// One requested observation. Only a definitive miss rules out a slot.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Probe<E> {
    /// The slot meets the rule; return evidence useful to the caller.
    Match(E),
    /// The slot does not meet the rule in this scope.
    NoMatch,
    /// Not enough evidence to decide.
    Unknown,
}

/// A witness in one scope. Revalidate before using it in a changed scope.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Witness<E> {
    /// Where the observation was made.
    pub scope: Scope,
    /// The slot inspected.
    pub slot: usize,
    /// Evidence supplied by that inspection.
    pub evidence: E,
}

/// Why no terminal result was available at the end of this call.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Pause {
    /// There are more slots to inspect, but this call spent its allowance.
    Budget,
    /// `First` stopped on an unknown slot, or `Any` reached the end with gaps.
    Unknown,
    /// `Any` cannot defer the unknown slot at the cursor. Recheck saved gaps
    /// to make room, or restore into a larger cursor. No slot was excluded.
    Full,
}

/// A terminal answer or the exact coverage to keep for another call.
#[derive(Clone, Debug, Eq, PartialEq)]
#[must_use]
pub enum Step<E, const GAPS: usize> {
    /// No more inspection is needed for this scope.
    Found(Witness<E>),
    /// All slots were definitively excluded in this scope.
    Absent(Scope),
    /// Keep the cursor; unresolved slots were not excluded.
    Paused(Cursor<GAPS>, Pause),
    /// The supplied scope did not match the cursor. No probe ran.
    Stale(Cursor<GAPS>),
}

/// The rejected prefix, except for at most `GAPS` deferred slots. `First`
/// needs no gap storage. The cursor owns no evidence for unvisited slots.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Cursor<const GAPS: usize> {
    scope: Scope,
    order: Order,
    next: usize,
    gaps: [usize; GAPS],
    front: usize,
    count: usize,
}

impl<const GAPS: usize> Cursor<GAPS> {
    /// Start with no coverage.
    #[must_use]
    pub const fn new(scope: Scope, order: Order) -> Self {
        Self {
            scope,
            order,
            next: 0,
            gaps: [0; GAPS],
            front: 0,
            count: 0,
        }
    }

    /// Restore trusted coverage from `position` and `deferred` saved in the
    /// same scope and order. This checks the shape, not the caller's evidence.
    /// Use `new` instead if the saved rejection evidence is no longer valid.
    #[must_use]
    pub fn restore(scope: Scope, order: Order, next: usize, deferred: &[usize]) -> Option<Self> {
        if next > scope.len
            || deferred.len() > GAPS
            || (order == Order::First && !deferred.is_empty())
        {
            return None;
        }
        let mut saved = Self::new(scope, order);
        saved.next = next;
        for (i, &slot) in deferred.iter().enumerate() {
            if slot >= next || deferred[..i].contains(&slot) {
                return None;
            }
            saved.push(slot);
        }
        Some(saved)
    }

    /// Keep coverage below `min(self.position(), prefix.len)` in `prefix.to`.
    /// Discard gaps at or above that boundary; keep earlier gaps in their
    /// existing recheck order. The cursor's search order does not change.
    ///
    /// Checks the source and bounds, not the host's equivalence proof.
    /// Refusal leaves this cursor unchanged. This never probes or acts:
    /// pass the current scope to the next inspection and revalidate a
    /// returned witness before committing. Without a trusted prefix,
    /// start again with [`Self::new`].
    ///
    /// Takes constant scratch and at most one pass over the saved gaps;
    /// it does not visit the domain or scan empty gap storage.
    pub fn transfer(&mut self, prefix: UnchangedPrefix) -> Result<(), TransferError> {
        if self.scope != prefix.from || self.order != prefix.order {
            return Err(TransferError::Stale);
        }
        if prefix.len > prefix.from.len.min(prefix.to.len) {
            return Err(TransferError::OutOfBounds);
        }
        if prefix.len < self.next {
            // Compact in logical ring order. Each write is at or behind
            // its read, even when the physical queue wraps.
            let mut kept = 0;
            for i in 0..self.count {
                let slot = self.gaps[self.ring_index(i)];
                if slot < prefix.len {
                    let dst = self.ring_index(kept);
                    self.gaps[dst] = slot;
                    kept += 1;
                }
            }
            self.next = prefix.len;
            self.count = kept;
        }
        self.scope = prefix.to;
        Ok(())
    }

    /// The next slot outside the prefix. Slots in `deferred` are exceptions
    /// to rejection inside the prefix; this position alone is not coverage.
    #[must_use]
    pub const fn position(&self) -> usize {
        self.next
    }

    /// The unresolved slots in the prefix, in their next recheck order.
    pub fn deferred(&self) -> impl ExactSizeIterator<Item = usize> + '_ {
        (0..self.count).map(|i| self.gaps[self.ring_index(i)])
    }

    /// Spend at most `budget` probes in the supplied order. Never re-probe
    /// a deferred slot, and do not probe at all after a witness. For `First`,
    /// an unknown remains at the cursor and must be inspected again to pass it.
    pub fn inspect<E>(
        mut self,
        scope: Scope,
        budget: usize,
        mut probe: impl FnMut(usize) -> Probe<E>,
    ) -> Step<E, GAPS> {
        if self.scope != scope {
            return Step::Stale(self);
        }
        for _ in 0..budget.min(scope.len - self.next) {
            match probe(self.next) {
                Probe::Match(evidence) => {
                    return Step::Found(Witness {
                        scope,
                        slot: self.next,
                        evidence,
                    });
                }
                Probe::NoMatch => {}
                Probe::Unknown if self.order == Order::First => {
                    return Step::Paused(self, Pause::Unknown);
                }
                Probe::Unknown if self.count == GAPS => return Step::Paused(self, Pause::Full),
                Probe::Unknown => self.push(self.next),
            }
            self.next += 1;
        }
        self.finish()
    }

    /// Prioritize saved unknowns after new evidence arrives, then probe new
    /// slots with the remaining allowance. Never recheck a definitive miss.
    /// Each saved gap is tried at most once in this call. Unresolved gaps go
    /// to the back, so subsequent bounded calls start at the next saved gap.
    pub fn recheck<E>(
        mut self,
        scope: Scope,
        budget: usize,
        mut probe: impl FnMut(usize) -> Probe<E>,
    ) -> Step<E, GAPS> {
        if self.scope != scope {
            return Step::Stale(self);
        }
        let tries = budget.min(self.count);
        for _ in 0..tries {
            let slot = self.gaps[self.front];
            self.front = self.ring_index(1);
            self.count -= 1;
            match probe(slot) {
                Probe::Match(evidence) => {
                    return Step::Found(Witness {
                        scope,
                        slot,
                        evidence,
                    });
                }
                Probe::NoMatch => {}
                Probe::Unknown => self.push(slot),
            }
        }
        self.inspect(scope, budget - tries, probe)
    }

    fn finish<E>(self) -> Step<E, GAPS> {
        if self.next < self.scope.len {
            Step::Paused(self, Pause::Budget)
        } else if self.count != 0 {
            Step::Paused(self, Pause::Unknown)
        } else {
            Step::Absent(self.scope)
        }
    }

    // Only called with storage present and offset <= GAPS. Avoid wrap in
    // the ordinal arithmetic independently of the domain's length.
    fn ring_index(&self, offset: usize) -> usize {
        let tail = GAPS - self.front;
        if offset < tail {
            self.front + offset
        } else {
            offset - tail
        }
    }

    fn push(&mut self, slot: usize) {
        self.gaps[self.ring_index(self.count)] = slot;
        self.count += 1;
    }
}

mod cut;
mod prefix;
pub use cut::{JointCut, joint_cut};

#[cfg(test)]
mod tests;
