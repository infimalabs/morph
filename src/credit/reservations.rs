//! Keep several provisionally charged turns open on one ordered account.

use super::{correct_widths, reserve_widths, scaled_total};
use crate::partition::Partition;
use core::num::NonZeroU64;

/// An issued turn. Copying a ticket does not create another charge.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Ticket {
    account: u64,
    total: NonZeroU64,
    sequence: u64,
    slot: usize,
    recipient: usize,
}

impl Ticket {
    /// Position in the fixed account roster.
    pub fn recipient(self) -> usize {
        self.recipient
    }
}

/// No balances or outstanding charges change on refusal.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ReservationError {
    /// Wrong roster length, incompatible widths, or a zero provisional cost.
    Terms,
    /// All slots are occupied.
    Full,
    /// The next sequence cannot advance; do not wrap or reset it in place.
    Sequence,
    /// Foreign, already charged, or superseded ticket.
    Ticket,
    /// The provisional charge or a balance would exceed its arithmetic range.
    Overflow,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Charge {
    sequence: u64,
    recipient: usize,
    reserved: u64,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct Slot<W> {
    widths: W,
    charge: Option<Charge>,
}

/// The outstanding side of one credit account. Holds at most `N` open turns.
///
/// The host binds `account` to one ledger lineage, its ordered roster and its
/// cost units. Never reuse that identity for a fresh or forked ledger. Save the
/// balances and this value together; resume one authoritative copy. The host
/// owns durable commits, capacity and the evidence that a cost was incurred.
/// A ticket is neither a physical permit nor proof of delivery.
///
/// One width per recipient per slot, plus fixed metadata. Issue scans the
/// slots and the recipient roster; correction addresses its slot directly and
/// scans the roster only for a changed cost. Neither operation allocates or
/// replays past offers. Balance conservation is not a delay or fairness bound.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Reservations<W, const N: usize> {
    account: u64,
    total: NonZeroU64,
    recipients: usize,
    next: u64,
    slots: [Slot<W>; N],
}

impl<W: AsRef<[u64]> + AsMut<[u64]>, const N: usize> Reservations<W, N> {
    /// Supply backing storage with one cell per recipient in each slot.
    /// Returns `None` for a mismatched row or an empty roster.
    pub fn new(account: u64, total: NonZeroU64, recipients: usize, widths: [W; N]) -> Option<Self> {
        if recipients == 0 || widths.iter().any(|row| row.as_ref().len() != recipients) {
            return None;
        }
        Some(Self {
            account,
            total,
            recipients,
            next: 0,
            slots: widths.map(|widths| Slot {
                widths,
                charge: None,
            }),
        })
    }

    /// Pick by the provisionally charged balance, keeping roster order on a tie.
    /// `None` ranks every recipient; a mask excludes its false entries, whose
    /// widths must be zero. True entries with zero width still rank. Always
    /// pass the full roster and the same denominator, even during suspension.
    pub fn issue(
        &mut self,
        owed: &mut [i64],
        shares: Partition<'_>,
        eligible: Option<&[bool]>,
        reserved: u64,
    ) -> Result<Ticket, ReservationError> {
        use ReservationError as Error;
        let total = self.total.get();
        if shares.total() != total
            || owed.len() != self.recipients
            || shares.range(self.recipients).is_some()
            || shares.range(self.recipients - 1).is_none()
            || eligible.is_some_and(|mask| mask.len() != self.recipients)
            || reserved == 0
        {
            return Err(Error::Terms);
        }
        let widths = (0..self.recipients).map(|i| {
            let range = shares.range(i).unwrap();
            range.end - range.start
        });
        let ready = |i| eligible.is_none_or(|mask| mask[i]);
        if widths.clone().enumerate().any(|(i, w)| w != 0 && !ready(i)) {
            return Err(Error::Terms);
        }
        let scaled = scaled_total(total, reserved).ok_or(Error::Overflow)?;
        let next = self.next.checked_add(1).ok_or(Error::Sequence)?;
        let slot = self
            .slots
            .iter()
            .position(|slot| slot.charge.is_none())
            .ok_or(Error::Full)?;
        let scores = widths
            .clone()
            .enumerate()
            .map(|(i, w)| ready(i).then_some((w * reserved) as i64));
        let recipient = reserve_widths(owed, scaled, scores).ok_or(Error::Overflow)?;
        let sequence = self.next;
        let entry = &mut self.slots[slot];
        for (dst, width) in entry.widths.as_mut().iter_mut().zip(widths) {
            *dst = width;
        }
        entry.charge = Some(Charge {
            sequence,
            recipient,
            reserved,
        });
        self.next = next;
        Ok(Ticket {
            account: self.account,
            total: self.total,
            sequence,
            slot,
            recipient,
        })
    }

    /// Charge the reported cost once, against the original issue terms and
    /// the **current** balance vector. Zero cost cancels. Refusal leaves the
    /// ticket open when it was open before the call.
    pub fn correct(
        &mut self,
        owed: &mut [i64],
        ticket: Ticket,
        cost: u64,
    ) -> Result<(), ReservationError> {
        use ReservationError as Error;
        if ticket.account != self.account || ticket.total != self.total {
            return Err(Error::Ticket);
        }
        if owed.len() != self.recipients {
            return Err(Error::Terms);
        }
        let slot = self.slots.get_mut(ticket.slot).ok_or(Error::Ticket)?;
        let charge = slot
            .charge
            .filter(|charge| {
                charge.sequence == ticket.sequence && charge.recipient == ticket.recipient
            })
            .ok_or(Error::Ticket)?;
        correct_widths(
            owed,
            self.total.get(),
            charge.recipient,
            charge.reserved,
            cost,
            |i| slot.widths.as_ref()[i],
        )
        .ok_or(Error::Overflow)?;
        slot.charge = None;
        Ok(())
    }
}

#[cfg(test)]
mod tests;
