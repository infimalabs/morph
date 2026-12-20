use morph::credit::{ReservationError as Error, ReservationHeader, Reservations, TicketParts};
use morph::partition::Partition;
use std::num::NonZeroU64;

pub(super) const SLOTS: usize = 3;
pub(super) const GRID: NonZeroU64 = NonZeroU64::new(10).unwrap();
pub(super) type Book<const M: usize> = Reservations<[u64; M], SLOTS>;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Terms<const M: usize> {
    pub widths: [u64; M],
    pub ready: [bool; M],
    pub reserve: u64,
}

#[derive(Clone, Copy, Debug)]
pub(super) enum Event<const M: usize> {
    Start(Terms<M>),
    Bill(TicketParts, u64),
}

pub(super) type Answer = Result<Option<TicketParts>, Error>;

pub(super) struct Live<const M: usize> {
    pub book: Book<M>,
    pub owed: [i64; M],
}

impl<const M: usize> Live<M> {
    pub fn new(account: u64) -> Self {
        Self {
            book: Book::new(account, GRID, M, [[0; M]; SLOTS]).unwrap(),
            owed: [0; M],
        }
    }

    pub fn apply(&mut self, event: Event<M>) -> Answer {
        match event {
            Event::Start(t) => {
                let mut end = 0;
                let ends = t.widths.map(|w| {
                    end += w;
                    end
                });
                let shares = Partition::from_ends(&ends).unwrap();
                self.book
                    .issue(&mut self.owed, shares, Some(&t.ready), t.reserve)
                    .map(|ticket| Some(ticket.parts()))
            }
            Event::Bill(parts, cost) => {
                let ticket = self.book.ticket(parts)?;
                self.book.correct(&mut self.owed, ticket, cost)?;
                Ok(None)
            }
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Row<const M: usize> {
    pub sequence: u64,
    pub recipient: usize,
    pub reserved: u64,
    pub widths: [u64; M],
}

impl<const M: usize> Row<M> {
    fn parts(self, account: u64, slot: usize) -> TicketParts {
        TicketParts {
            account,
            denominator: GRID,
            sequence: self.sequence,
            slot,
            recipient: self.recipient,
        }
    }

    fn contribution(self, i: usize, units: i128) -> i128 {
        let debit = if i == self.recipient {
            i128::from(GRID.get())
        } else {
            0
        };
        (i128::from(self.widths[i]) - debit) * units
    }
}

/// Direct bounded ledger; no partition, credit or ticket-validation call.
#[derive(Clone)]
pub(super) struct Direct<const M: usize> {
    pub header: ReservationHeader,
    pub owed: [i64; M],
    pub slots: [Option<Row<M>>; SLOTS],
}

impl<const M: usize> Direct<M> {
    pub fn new(account: u64) -> Self {
        Self {
            header: ReservationHeader {
                account,
                denominator: GRID,
                recipients: M,
                slots: SLOTS,
                next: 0,
            },
            owed: [0; M],
            slots: [None; SLOTS],
        }
    }

    fn begin(&self, terms: Terms<M>) -> Result<(usize, Row<M>), Error> {
        let reserve = terms.reserve;
        if reserve == 0
            || terms.widths.iter().sum::<u64>() != GRID.get()
            || terms
                .widths
                .into_iter()
                .zip(terms.ready)
                .any(|(w, r)| w > 0 && !r)
        {
            return Err(Error::Terms);
        }
        if i128::from(reserve) * i128::from(GRID.get()) > i128::from(i64::MAX) {
            return Err(Error::Overflow);
        }
        let next = self.header.next.checked_add(1).ok_or(Error::Sequence)?;
        let slot = self
            .slots
            .iter()
            .position(Option::is_none)
            .ok_or(Error::Full)?;
        let mut best = None;
        for i in 0..M {
            if terms.ready[i] {
                let score =
                    i128::from(self.owed[i]) + i128::from(reserve) * i128::from(terms.widths[i]);
                let score = i64::try_from(score).map_err(|_| Error::Overflow)?;
                if best.is_none_or(|(_, high)| score > high) {
                    best = Some((i, score));
                }
            }
        }
        let recipient = best.ok_or(Error::Overflow)?.0;
        Ok((
            slot,
            Row {
                sequence: next - 1,
                recipient,
                reserved: reserve,
                widths: terms.widths,
            },
        ))
    }

    pub fn apply(&mut self, event: Event<M>) -> Answer {
        let (slot, row, cost, receipt) = match event {
            Event::Start(terms) => {
                let (slot, row) = self.begin(terms)?;
                (
                    slot,
                    row,
                    i128::from(row.reserved),
                    Some(row.parts(self.header.account, slot)),
                )
            }
            Event::Bill(parts, actual) => {
                let row = self
                    .slots
                    .get(parts.slot)
                    .copied()
                    .flatten()
                    .filter(|row| row.parts(self.header.account, parts.slot) == parts)
                    .ok_or(Error::Ticket)?;
                let delta = i128::from(actual) - i128::from(row.reserved);
                (parts.slot, row, delta, None)
            }
        };
        if cost == 0 {
            self.slots[slot] = None;
            return Ok(None);
        }
        let mut after = self.owed;
        for (i, balance) in after.iter_mut().enumerate() {
            let placed = i128::from(*balance) + row.contribution(i, cost);
            *balance = i64::try_from(placed).map_err(|_| Error::Overflow)?;
        }
        self.owed = after;
        self.slots[slot] = receipt.map(|_| row);
        self.header.next += u64::from(receipt.is_some());
        Ok(receipt)
    }
}

/// Independent issue-order accounting: replace each effective cost in the
/// historical ledger, then sum from the beginning, never apply a correction.
pub(super) struct History<const M: usize>(Vec<(Row<M>, u64)>);

impl<const M: usize> History<M> {
    pub fn new() -> Self {
        Self(Vec::new())
    }

    pub fn check(&mut self, event: Event<M>, answer: Answer, direct: &Direct<M>, before: [i64; M]) {
        match (event, answer) {
            (Event::Start(t), Ok(Some(ticket))) => {
                let key = |i: usize| {
                    (
                        i128::from(before[i]) + i128::from(t.reserve) * i128::from(t.widths[i]),
                        std::cmp::Reverse(i),
                    )
                };
                assert_eq!(
                    (0..M).filter(|&i| t.ready[i]).max_by_key(|&i| key(i)),
                    Some(ticket.recipient)
                );
                assert_eq!(usize::try_from(ticket.sequence).unwrap(), self.0.len());
                self.0.push((direct.slots[ticket.slot].unwrap(), t.reserve));
            }
            (Event::Bill(ticket, actual), Ok(None)) => self.0[ticket.sequence as usize].1 = actual,
            (_, Err(_)) => assert_eq!(before, direct.owed),
            _ => unreachable!(),
        }
        let sum: [i128; M] = std::array::from_fn(|i| {
            self.0
                .iter()
                .map(|&(row, cost)| row.contribution(i, i128::from(cost)))
                .sum()
        });
        assert_eq!(sum, direct.owed.map(i128::from));
    }
}
