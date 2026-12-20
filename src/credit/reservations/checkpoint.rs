use super::{Charge, ReservationError, Reservations, Ticket, scaled_total};
use core::num::NonZeroU64;

/// Logical account terms, independent of the book's memory layout.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ReservationHeader {
    /// Host-bound lineage, ordered roster identities and cost units.
    pub account: u64,
    /// Fixed grid denominator.
    pub denominator: NonZeroU64,
    /// Number of positions in the ordered roster.
    pub recipients: usize,
    /// Number of slots, including vacant ones.
    pub slots: usize,
    /// First sequence not issued. `u64::MAX` means issue is exhausted.
    pub next: u64,
}

/// One occupied slot's original issue terms. The row's position is its identity.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct OpenReservation<'a> {
    /// Sequence assigned at issue.
    pub sequence: u64,
    /// Position chosen in the ordered roster.
    pub recipient: usize,
    /// Positive provisionally booked cost.
    pub reserved: u64,
    /// Original widths in order, including zeros; their sum is the denominator.
    pub widths: &'a [u64],
}

/// Logical identity carried by an independently returned receipt.
/// Matching this identity is not authentication of a receipt or its cost.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TicketParts {
    /// Original account lineage.
    pub account: u64,
    /// Original grid denominator.
    pub denominator: NonZeroU64,
    /// Original issue sequence, not a count of currently occupied slots.
    pub sequence: u64,
    /// Original outstanding slot index.
    pub slot: usize,
    /// Original recipient index in the ordered roster.
    pub recipient: usize,
}

impl<W: AsRef<[u64]>, const N: usize> Reservations<W, N> {
    /// Export account terms even when no ticket is open.
    pub fn header(&self) -> ReservationHeader {
        ReservationHeader {
            account: self.account,
            denominator: self.total,
            recipients: self.recipients,
            slots: N,
            next: self.next,
        }
    }

    /// Visit logical rows in slot order; vacant slots expose no backing scratch.
    pub fn open(&self) -> impl ExactSizeIterator<Item = Option<OpenReservation<'_>>> {
        self.slots.iter().map(|slot| {
            slot.charge.map(|charge| OpenReservation {
                sequence: charge.sequence,
                recipient: charge.recipient,
                reserved: charge.reserved,
                widths: slot.widths.as_ref(),
            })
        })
    }

    /// Recover a live ticket from independently retained receipt parts.
    /// The host authenticates the receipt, cost and current checkpoint.
    pub fn ticket(&self, parts: TicketParts) -> Result<Ticket, ReservationError> {
        if !self.owns(parts) {
            return Err(ReservationError::Ticket);
        }
        self.charge(parts)?;
        Ok(Ticket(parts))
    }

    pub(super) fn owns(&self, parts: TicketParts) -> bool {
        parts.account == self.account && parts.denominator == self.total
    }

    pub(super) fn charge(&self, parts: TicketParts) -> Result<Charge, ReservationError> {
        self.slots
            .get(parts.slot)
            .and_then(|slot| slot.charge)
            .filter(|charge| {
                charge.sequence == parts.sequence && charge.recipient == parts.recipient
            })
            .ok_or(ReservationError::Ticket)
    }
}

impl<W: AsRef<[u64]> + AsMut<[u64]>, const N: usize> Reservations<W, N> {
    /// Restore logical rows into separate caller-provided backing storage.
    /// Refusal (`Terms`) leaves the provided rows untouched. Restore checks
    /// lengths, width sums, representable charges and unique live sequences
    /// below `next`. Duplicate detection compares live rows pairwise without
    /// allocating or requiring another scratch area.
    ///
    /// This checks shape only, not balances, whether the choices could have
    /// arisen from past offers, who the roster names, or checkpoint freshness.
    /// Use one trusted generation that binds header, rows and balances. Do
    /// not replace a working account until all of the host checks also pass.
    pub fn restore(
        header: ReservationHeader,
        open: [Option<OpenReservation<'_>>; N],
        storage: [W; N],
    ) -> Result<Self, ReservationError> {
        if header.slots != N {
            return Err(ReservationError::Terms);
        }
        let total = header.denominator.get();
        let mut book = Self::new(
            header.account,
            header.denominator,
            header.recipients,
            storage,
        )
        .ok_or(ReservationError::Terms)?;
        for (i, row) in open
            .iter()
            .enumerate()
            .filter_map(|(i, row)| row.map(|r| (i, r)))
        {
            if row.sequence >= header.next
                || row.recipient >= header.recipients
                || row.reserved == 0
                || scaled_total(total, row.reserved).is_none()
                || row.widths.len() != header.recipients
                || row.widths.iter().copied().try_fold(0u64, u64::checked_add) != Some(total)
                || open[..i]
                    .iter()
                    .flatten()
                    .any(|prior| prior.sequence == row.sequence)
            {
                return Err(ReservationError::Terms);
            }
        }
        book.next = header.next;
        for (slot, row) in book.slots.iter_mut().zip(open) {
            if let Some(row) = row {
                slot.widths.as_mut().copy_from_slice(row.widths);
                slot.charge = Some(Charge {
                    sequence: row.sequence,
                    recipient: row.recipient,
                    reserved: row.reserved,
                });
            }
        }
        Ok(book)
    }
}
