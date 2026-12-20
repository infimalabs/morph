//! Retain independently accounted entries under a byte limit. Decisions use
//! one immutable inventory in stable identity order; they are not release
//! receipts. The host owns the inventory, locks, expiry and actual removal.

/// The disposition of one entry before a preference is considered.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Release {
    /// Keep it: current, busy, protected, or lacking a loss estimate.
    Hold,
    /// Dropping this independently accounted item incurs both charges.
    Priced {
        /// Value of unavailable evidence or the cost of known reconstruction.
        loss: u64,
        /// Cost of changing the retained set.
        movement: u64,
    },
    /// The release or its charge overlaps other work. Group it first or refuse.
    Coupled,
}

/// An entry's accounted occupancy, not a prediction of freed physical bytes.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Entry {
    /// `None` means the size is unresolved, even if this entry must stay.
    pub bytes: Option<usize>,
    /// Host-provided eligibility and loss evidence.
    pub release: Release,
}

/// Why this inventory did not yield a complete retained set.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Refusal {
    /// Accounted mandatory bytes exceed the limit by this many bytes.
    MandatoryExcess(u128),
    /// Size is unknown at this stable index.
    UnknownSize(usize),
    /// Release is not independent at this stable index.
    Coupled(usize),
    /// Required search slots and output booleans, respectively.
    Storage(usize, usize),
    /// Search stopped after this many charged operations; no result was written.
    Work(usize),
}

/// Caller storage for one entry that could fit but need not be retained.
#[derive(Clone, Copy, Debug, Default)]
pub struct Slot {
    index: usize,
    state: Branch,
    best: bool,
}

#[derive(Clone, Copy, Debug, Default)]
enum Branch {
    #[default]
    New,
    Kept,
    Omitted,
}

/// The bounded problem after scanning the inventory, without a search.
#[derive(Debug)]
pub struct Prepared<'a> {
    entries: &'a [Entry],
    room: Option<usize>,
    options: usize,
}

/// A complete optimum. `All` needs no output or search storage.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Selection<'a> {
    /// Every entry stays.
    All,
    /// Retained entries by stable input index; no partial result is returned.
    Chosen {
        /// A flag for each input entry, in input order.
        keep: &'a [bool],
        /// Charged search operations, not elapsed time.
        work: usize,
    },
}

fn optional(entry: Entry, room: usize) -> bool {
    matches!(entry.release, Release::Priced { .. })
        && entry.bytes.is_some_and(|bytes| bytes > 0 && bytes <= room)
}

/// Check the full mandatory floor, independence and all-fit condition first.
/// `base` is occupancy outside these entries. Input order breaks exact ties:
/// at the first differing entry, keeping it wins.
///
/// # Errors
/// Refuses unknown or coupled accounting before making a capacity decision,
/// then reports mandatory excess if holding the protected entries cannot fit.
///
/// One scan if all fit, otherwise a second counts the searchable entries.
/// The totals fit `u128`: on supported targets `usize` is at most 64 bits,
/// and a slice of entries has fewer than `usize::MAX` elements.
pub fn prepare(entries: &[Entry], limit: usize, base: usize) -> Result<Prepared<'_>, Refusal> {
    let mut floor = base as u128;
    let mut total = floor;
    for (index, entry) in entries.iter().enumerate() {
        let bytes = entry.bytes.ok_or(Refusal::UnknownSize(index))? as u128;
        match entry.release {
            Release::Hold => floor += bytes,
            Release::Priced { .. } => {}
            Release::Coupled => return Err(Refusal::Coupled(index)),
        }
        total += bytes;
    }
    let cap = limit as u128;
    if floor > cap {
        return Err(Refusal::MandatoryExcess(floor - cap));
    }
    let room = (total > cap).then(|| (cap - floor) as usize);
    let options = room.map_or(0, |room| {
        entries.iter().filter(|&&e| optional(e, room)).count()
    });
    Ok(Prepared {
        entries,
        room,
        options,
    })
}

impl Prepared<'_> {
    /// Search slots and output booleans needed. Both are zero when all fit.
    #[must_use]
    pub fn storage(&self) -> (usize, usize) {
        (self.options, self.room.map_or(0, |_| self.entries.len()))
    }

    /// Search feasible subsets, charging one operation for each traversal
    /// step and one per slot copied when the best choice improves. Keep-first
    /// traversal preserves the identity tie without comparing whole vectors.
    /// The linear inventory and output passes are separate from this budget.
    ///
    /// # Errors
    /// Reports required storage or exhausted work without changing `output`.
    /// Search scratch may change. Restart with a fresh inventory if it changed.
    pub fn solve<'a>(
        &self,
        scratch: &mut [Slot],
        output: &'a mut [bool],
        budget: usize,
    ) -> Result<Selection<'a>, Refusal> {
        let Some(room) = self.room else {
            return Ok(Selection::All);
        };
        let (slots, flags) = self.storage();
        let (Some(scratch), Some(output)) = (scratch.get_mut(..slots), output.get_mut(..flags))
        else {
            return Err(Refusal::Storage(slots, flags));
        };
        let mut work = 0;
        if !scratch.is_empty() {
            for (slot, (index, _)) in scratch.iter_mut().zip(
                self.entries
                    .iter()
                    .enumerate()
                    .filter(|(_, e)| optional(**e, room)),
            ) {
                *slot = Slot {
                    index,
                    ..Slot::default()
                };
            }
            work = search(self.entries, scratch, room, budget)?;
        }
        for (keep, entry) in output.iter_mut().zip(self.entries) {
            *keep = entry.release == Release::Hold || entry.bytes == Some(0);
        }
        for slot in scratch {
            output[slot.index] = slot.best;
        }
        Ok(Selection::Chosen { keep: output, work })
    }
}

fn charge(remaining: &mut usize, amount: usize, budget: usize) -> Result<(), Refusal> {
    *remaining = remaining
        .checked_sub(amount)
        .ok_or(Refusal::Work(budget - *remaining))?;
    Ok(())
}

fn search(
    entries: &[Entry],
    slots: &mut [Slot],
    room: usize,
    budget: usize,
) -> Result<usize, Refusal> {
    let mut remaining = budget;
    let mut depth = 0;
    let mut free = room;
    let mut score = 0_u128;
    let mut best = None;
    loop {
        charge(&mut remaining, 1, budget)?;
        let len = slots.len();
        let Some(slot) = slots.get_mut(depth) else {
            if best.is_none_or(|value| score > value) {
                charge(&mut remaining, len, budget)?;
                best = Some(score);
                for slot in &mut *slots {
                    slot.best = matches!(slot.state, Branch::Kept);
                }
            }
            depth -= 1;
            continue;
        };
        let entry = entries[slot.index];
        let bytes = entry.bytes.unwrap();
        let Release::Priced { loss, movement } = entry.release else {
            unreachable!()
        };
        // At most two u64 amounts for each element of an addressable slice.
        let value = u128::from(loss) + u128::from(movement);
        match slot.state {
            Branch::New if bytes <= free => {
                slot.state = Branch::Kept;
                free -= bytes;
                score += value;
                depth += 1;
            }
            Branch::New => {
                slot.state = Branch::Omitted;
                depth += 1;
            }
            Branch::Kept => {
                slot.state = Branch::Omitted;
                free += bytes;
                score -= value;
                depth += 1;
            }
            Branch::Omitted if depth == 0 => return Ok(budget - remaining),
            Branch::Omitted => {
                slot.state = Branch::New;
                depth -= 1;
            }
        }
    }
}
