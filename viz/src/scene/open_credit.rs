//! Two generated histories with the same displayed balances.

use morph::credit::{OpenReservation, ReservationError, Reservations, TicketParts};
use morph::partition::Partition;
use std::num::NonZeroU64;

const GRID: NonZeroU64 = NonZeroU64::new(10).unwrap();
const ONE_UNIT: u64 = 1;
pub(crate) const NEXT_WIDTHS: [u64; 2] = [7, 3];
type Book = Reservations<[u64; 2], 2>;
type Balance = [i64; 2];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Turn {
    pub widths: [u64; 2],
    pub recipient: usize,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct History {
    pub issued: [Turn; 2],
    pub balances: [Balance; 3],
    pub next: usize,
}

pub(crate) fn comparison() -> [History; 2] {
    let other = [9, 1];
    [[other, NEXT_WIDTHS], [NEXT_WIDTHS, other]].map(|widths| {
        let (book, cut, first) = issue_prefix(widths);
        let mut rows = book.open().map(|row| {
            let row = row.unwrap();
            let turn = Turn {
                widths: row.widths.try_into().unwrap(),
                recipient: row.recipient,
            };
            (row.sequence, row.reserved, turn)
        });
        let packed: [_; 2] = std::array::from_fn(|_| rows.next().unwrap());
        let issued = packed.map(|(_, _, turn)| turn);
        // Save logical rows and independent receipt parts, not the book.
        let header = book.header();
        let open = std::array::from_fn(|i| {
            let (sequence, reserved, turn) = packed[i];
            Some(OpenReservation {
                sequence,
                recipient: turn.recipient,
                reserved,
                widths: &issued[i].widths,
            })
        });
        let restored = Book::restore(header, open, Default::default()).unwrap();
        let (cancelled, next, after) = finish(restored, cut, first);
        History {
            issued,
            balances: [cut, cancelled, after],
            next,
        }
    })
}

fn shares(widths: [u64; 2]) -> [u64; 2] {
    [widths[0], widths[0] + widths[1]]
}

fn issue_prefix(widths: [[u64; 2]; 2]) -> (Book, Balance, TicketParts) {
    let mut book = Book::new(0, GRID, 2, Default::default()).unwrap();
    let mut balances = [0; 2];
    let mut issue = |widths| {
        book.issue(
            &mut balances,
            Partition::from_ends(&shares(widths)).unwrap(),
            None,
            ONE_UNIT,
        )
        .unwrap()
    };
    let first = issue(widths[0]).parts();
    issue(widths[1]);
    (book, balances, first)
}

fn finish(mut book: Book, cut: Balance, first: TicketParts) -> (Balance, usize, Balance) {
    let mut balances = cut;
    let ticket = book.ticket(first).unwrap();
    book.correct(&mut balances, ticket, 0).unwrap();
    let cancelled = balances;
    let next = book
        .issue(
            &mut balances,
            Partition::from_ends(&shares(NEXT_WIDTHS)).unwrap(),
            None,
            ONE_UNIT,
        )
        .unwrap();
    // The new offer reuses the slot, not the identity. A second cancellation
    // of the old turn must not change the newly issued turn or its balances.
    let mut repeated = balances;
    assert_eq!(
        book.correct(&mut repeated, ticket, 0),
        Err(ReservationError::Ticket)
    );
    assert_eq!(repeated, balances);
    assert_eq!(book.ticket(next.parts()), Ok(next));
    (cancelled, next.recipient(), balances)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn credit_open_turns_keep_the_original_terms_across_restart() {
        let [a, b] = comparison();
        assert_eq!(a.balances[0], [-4, 4]);
        assert_eq!(b.balances[0], a.balances[0]);
        assert_eq!(a.issued.map(|t| t.recipient), [0, 0]);
        assert_eq!(b.issued.map(|t| t.recipient), [0, 0]);

        for (history, widths) in [a, b].into_iter().zip([[[9, 1], [7, 3]], [[7, 3], [9, 1]]]) {
            let (book, cut, first) = issue_prefix(widths);
            let (cancelled, next, after) = finish(book, cut, first);
            assert_eq!(
                (history.balances, history.next),
                ([cut, cancelled, after], next)
            );
            let mut ledger = [0, 0];
            let mut add_offer = |width: [u64; 2]| {
                ledger[0] += width[0] as i64;
                ledger[1] += width[1] as i64;
                let pick = usize::from(ledger[1] > ledger[0]);
                ledger[pick] -= 10;
                (pick, ledger)
            };
            let (first, _) = add_offer(widths[0]);
            let (second, cut) = add_offer(widths[1]);
            assert_eq!(
                history.issued,
                [
                    Turn {
                        widths: widths[0],
                        recipient: first,
                    },
                    Turn {
                        widths: widths[1],
                        recipient: second,
                    },
                ]
            );
            // Direct accounting deletes the zero-cost entry from the sum:
            // only turn two's original share and fixed pick contribute now.
            let mut cancelled = widths[1].map(|width| width as i64);
            cancelled[second] -= 10;
            let [x, y] = cancelled;
            let mut after = [x + 7, y + 3];
            let next = usize::from(after[1] > after[0]);
            after[next] -= 10;
            assert_eq!(
                (history.balances, history.next),
                ([cut, cancelled, after], next)
            );
        }
    }
}
