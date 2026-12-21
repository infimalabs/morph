//! Fold verified worker-slot observations; never acquire or release a lock.
//!
//! One host serializes and persists transitions for one non-reused pool ID.
//! Distinct pools may be added only with host evidence that their rights are
//! disjoint. The host fences former owners, verifies confirmations and makes
//! starts idempotent across lost acknowledgements. A snapshot is not authority.

use crate::admission::{Room, Window};
use core::num::NonZeroU64;

/// A proposed request in one pool incarnation.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Request {
    /// Never reused for a new pool incarnation.
    pub pool: NonZeroU64,
    /// Contiguous admission number, also the fencing generation.
    pub generation: NonZeroU64,
    /// Stable intent tag; contenders for one generation must have different tags.
    pub id: u64,
}

/// The exact slot and identity accepted by the accounting fold.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Receipt {
    /// Accepted request.
    pub request: Request,
    /// Slot array index, not a processor number.
    pub slot: usize,
}

/// How a new request commits a slot.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Admit {
    /// Hold it for a later start.
    Reserve,
    /// Commit a start not yet observed running.
    Start,
}

/// All four states still spend a slot.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Stage {
    /// Held for later execution.
    Reserved,
    /// Start committed, execution not yet observed.
    Pending,
    /// Execution observed.
    Active,
    /// Failure observed, return not yet confirmed.
    Failed,
}

/// An observation of one accepted receipt.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Event {
    /// Convert a reservation into a pending start.
    Begin,
    /// Confirm execution started.
    Running,
    /// Observe failure without assuming a return.
    Failed,
    /// Host verified the slot is safe to spend again, including fencing.
    ConfirmReturn,
}

/// Admission result. A replay never grants a second start.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Accepted {
    /// Exact accepted slot identity.
    pub receipt: Receipt,
    /// Current observed stage, not the originally requested one.
    pub stage: Stage,
    /// The request was already accepted.
    pub replay: bool,
}

/// The data carried for one occupied slot.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Entry {
    /// The grant's sequence number within the enclosing pool.
    pub generation: NonZeroU64,
    /// The accepted intent tag.
    pub id: u64,
    /// Latest observed stage.
    pub stage: Stage,
}

/// Host-owned restart fields, not a wire format. `watermark` covers every
/// admitted generation: an absent entry at or below it is retired forever.
/// Retries carry their original request unchanged; the host must not submit an
/// already accepted logical intent under a new generation after retirement.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Snapshot<const N: usize> {
    /// Pool incarnation.
    pub pool: NonZeroU64,
    /// Current service limit. May be less than committed work.
    pub capacity: usize,
    /// Highest ever accepted generation, or zero before the first acceptance.
    pub watermark: u64,
    /// Exact outstanding entries, including pending starts and failed returns.
    pub slots: [Option<Entry>; N],
}

/// Admission or restore refused; no state changed.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Error {
    /// The request or receipt names another pool.
    WrongPool,
    /// A preceding generation has not yet been accepted.
    OutOfOrder,
    /// The generation is already returned.
    Retired,
    /// One generation names two intents, or one live intent names two generations.
    Conflict,
    /// All capacity is committed, possibly above the current limit.
    Full,
    /// No next generation is representable. Existing returns can still drain.
    Exhausted,
    /// This exact receipt no longer names an occupied slot.
    StaleReceipt,
    /// This observation cannot follow the current stage.
    InvalidTransition,
    /// A restored generation or identity is inconsistent with the watermark.
    InvalidSnapshot,
    /// The declared service limit exceeds the snapshot's slot storage.
    Capacity,
}

/// What the pool knows now, independent of CPU load or another observer.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct Usage {
    /// Current service limit.
    pub capacity: usize,
    /// Starts not yet observed.
    pub pending: usize,
    /// Observed running starts.
    pub active: usize,
    /// Held for later starts.
    pub reserved: usize,
    /// Failures awaiting confirmed return.
    pub failed: usize,
    /// Capacity available for another commitment.
    pub free: usize,
    /// Commitments above capacity that must drain.
    pub excess: usize,
}

impl Usage {
    /// Pending, active, reserved and failed slots all spend capacity.
    pub const fn committed(self) -> usize {
        self.pending + self.active + self.reserved + self.failed
    }

    /// One unit of room per available slot. No heuristic overrides the pool.
    pub const fn window(self) -> Window {
        Window {
            ceiling: self.capacity,
            active: self.committed(),
            room: Room::Fresh(self.free),
            progress: false,
        }
    }
}

/// Allocation-free accounting for `N` slots. A clone of the persisted fields
/// can be checked on restart but must not have independent spending authority.
#[derive(Debug, Eq, PartialEq)]
pub struct Pool<const N: usize>(Snapshot<N>);

impl<const N: usize> Pool<N> {
    /// Open an empty pool. The caller supplies a fresh identity.
    ///
    /// # Errors
    /// Returns [`Error::Capacity`] when `capacity > N`.
    pub fn new(pool: NonZeroU64, capacity: usize) -> Result<Self, Error> {
        Self::restore(Snapshot {
            pool,
            capacity,
            watermark: 0,
            slots: [None; N],
        })
    }

    /// Recover caller-carried state. The host verifies its freshness and provenance.
    ///
    /// # Errors
    /// Rejects a limit beyond storage or duplicate or out-of-range live identities.
    pub fn restore(snapshot: Snapshot<N>) -> Result<Self, Error> {
        if snapshot.capacity > N {
            return Err(Error::Capacity);
        }
        for (i, entry) in snapshot.slots.iter().enumerate() {
            if let Some(entry) = entry
                && (entry.generation.get() > snapshot.watermark
                    || snapshot.slots[..i].iter().flatten().any(|earlier| {
                        earlier.generation == entry.generation || earlier.id == entry.id
                    }))
            {
                return Err(Error::InvalidSnapshot);
            }
        }
        Ok(Self(snapshot))
    }

    /// Borrow the exact state the host must atomically persist.
    pub const fn snapshot(&self) -> &Snapshot<N> {
        &self.0
    }

    /// Adjust capacity without cancelling any commitment.
    ///
    /// # Errors
    /// Returns [`Error::Capacity`] when `capacity > N`.
    pub fn resize(&mut self, capacity: usize) -> Result<(), Error> {
        if capacity > N {
            return Err(Error::Capacity);
        }
        self.0.capacity = capacity;
        Ok(())
    }

    /// Count occupancy once for both direct permits and the chooser.
    pub fn usage(&self) -> Usage {
        let mut usage = Usage {
            capacity: self.0.capacity,
            ..Usage::default()
        };
        for entry in self.0.slots.iter().flatten() {
            match entry.stage {
                Stage::Reserved => usage.reserved += 1,
                Stage::Pending => usage.pending += 1,
                Stage::Active => usage.active += 1,
                Stage::Failed => usage.failed += 1,
            }
        }
        usage.free = usage.capacity.saturating_sub(usage.committed());
        usage.excess = usage.committed().saturating_sub(usage.capacity);
        usage
    }

    /// Name a fresh proposal from this snapshot. This grants nothing.
    ///
    /// # Errors
    /// Returns [`Error::Exhausted`] when there is no next generation.
    pub fn next_request(&self, id: u64) -> Result<Request, Error> {
        let generation = self
            .0
            .watermark
            .checked_add(1)
            .and_then(NonZeroU64::new)
            .ok_or(Error::Exhausted)?;
        Ok(Request {
            pool: self.0.pool,
            generation,
            id,
        })
    }

    /// Accept one request against the serialized current state. Replays report
    /// present state regardless of the original admission mode, without mutation.
    ///
    /// # Errors
    /// Rejects wrong-pool, retired, conflicting, out-of-order and unfillable requests.
    pub fn accept(&mut self, request: Request, admit: Admit) -> Result<Accepted, Error> {
        if request.pool != self.0.pool {
            return Err(Error::WrongPool);
        }
        let generation = request.generation.get();
        if generation - 1 > self.0.watermark {
            return Err(Error::OutOfOrder);
        }
        let mut vacant = None;
        let mut used = 0;
        let mut live_id = false;
        for (slot, entry) in self.0.slots.iter().enumerate() {
            if let Some(entry) = entry {
                if entry.generation == request.generation {
                    if entry.id != request.id {
                        return Err(Error::Conflict);
                    }
                    return Ok(Accepted {
                        receipt: Receipt { request, slot },
                        stage: entry.stage,
                        replay: true,
                    });
                }
                used += 1;
                live_id |= entry.id == request.id;
            } else if vacant.is_none() {
                vacant = Some(slot);
            }
        }
        if generation <= self.0.watermark {
            return Err(Error::Retired);
        }
        if live_id {
            return Err(Error::Conflict);
        }
        let slot = vacant
            .filter(|_| used < self.0.capacity)
            .ok_or(Error::Full)?;
        let stage = match admit {
            Admit::Reserve => Stage::Reserved,
            Admit::Start => Stage::Pending,
        };
        self.0.slots[slot] = Some(Entry {
            generation: request.generation,
            id: request.id,
            stage,
        });
        self.0.watermark = generation;
        Ok(Accepted {
            receipt: Receipt { request, slot },
            stage,
            replay: false,
        })
    }

    /// Apply one confirmed observation. Only a confirmed return frees a slot.
    /// A repeated stage observation is harmless; a return replay is stale.
    ///
    /// # Errors
    /// Rejects wrong-pool and stale receipts or an invalid stage change.
    pub fn observe(&mut self, receipt: Receipt, event: Event) -> Result<(), Error> {
        if receipt.request.pool != self.0.pool {
            return Err(Error::WrongPool);
        }
        let slot = self
            .0
            .slots
            .get_mut(receipt.slot)
            .ok_or(Error::StaleReceipt)?;
        let entry = slot
            .as_mut()
            .filter(|entry| {
                entry.generation == receipt.request.generation && entry.id == receipt.request.id
            })
            .ok_or(Error::StaleReceipt)?;
        entry.stage = match (event, entry.stage) {
            (Event::Begin, Stage::Reserved | Stage::Pending) => Stage::Pending,
            (Event::Running, Stage::Pending | Stage::Active) => Stage::Active,
            (Event::Failed, Stage::Pending | Stage::Active | Stage::Failed) => Stage::Failed,
            (Event::ConfirmReturn, _) => {
                *slot = None;
                return Ok(());
            }
            _ => return Err(Error::InvalidTransition),
        };
        Ok(())
    }
}
