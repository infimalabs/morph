use super::{
    OpenReservation, ReservationError as Error, ReservationHeader, Reservations, TicketParts,
};
use crate::partition::Partition;
use core::num::NonZeroU64;

const TOTAL: NonZeroU64 = NonZeroU64::new(10).unwrap();
const HEADER: ReservationHeader = ReservationHeader {
    account: 7,
    denominator: TOTAL,
    recipients: 2,
    slots: 2,
    next: 4,
};
type Book = Reservations<[u64; 2], 2>;

#[test]
fn invalid_logical_parts_do_not_touch_the_destination_rows() {
    let row = OpenReservation {
        sequence: 1,
        recipient: 0,
        reserved: 1,
        widths: &[7, 3],
    };
    let other = OpenReservation {
        sequence: 3,
        widths: &[9, 1],
        ..row
    };
    let good = [Some(row), Some(other)];
    let bad = [
        row,
        OpenReservation {
            recipient: 2,
            ..other
        },
        OpenReservation {
            sequence: HEADER.next,
            ..other
        },
        OpenReservation {
            reserved: 0,
            ..other
        },
        OpenReservation {
            reserved: u64::MAX,
            ..other
        },
        OpenReservation {
            widths: &[10],
            ..other
        },
        OpenReservation {
            widths: &[u64::MAX, 1],
            ..other
        },
        OpenReservation {
            widths: &[9, 0],
            ..other
        },
    ];
    for (header, slots) in [
        (ReservationHeader { slots: 1, ..HEADER }, good),
        (
            ReservationHeader {
                recipients: 0,
                ..HEADER
            },
            good,
        ),
        (
            ReservationHeader {
                recipients: 3,
                ..HEADER
            },
            good,
        ),
    ]
    .into_iter()
    .chain(bad.map(|bad| (HEADER, [Some(row), Some(bad)])))
    {
        let mut rows = [[55, 56], [65, 66]];
        let storage = rows.each_mut().map(|row| row.as_mut_slice());
        assert_eq!(
            Reservations::restore(header, slots, storage),
            Err(Error::Terms)
        );
        assert_eq!(rows, [[55, 56], [65, 66]]);
    }
    let mut a = [0; 1];
    let mut b = [0; 2];
    assert_eq!(
        Reservations::restore(HEADER, good, [&mut a[..], &mut b[..]]),
        Err(Error::Terms)
    );

    let exhausted = ReservationHeader {
        next: u64::MAX,
        ..HEADER
    };
    let mut restored = Book::restore(exhausted, [None, Some(other)], [[u64::MAX; 2]; 2]).unwrap();
    assert_eq!(restored.open().next(), Some(None));
    assert_eq!(restored.header(), exhausted);
    let mut balances = [-1, 1];
    let ticket = restored
        .ticket(TicketParts {
            account: HEADER.account,
            denominator: TOTAL,
            sequence: other.sequence,
            slot: 1,
            recipient: other.recipient,
        })
        .unwrap();
    restored.correct(&mut balances, ticket, 0).unwrap();
    assert_eq!(balances, [0, 0]);
    assert_eq!(
        restored.issue(
            &mut balances,
            Partition::from_ends(&[7, TOTAL.get()]).unwrap(),
            None,
            1
        ),
        Err(Error::Sequence)
    );
}

#[test]
fn an_empty_checkpoint_preserves_slot_incarnations() {
    let mut held = Book::new(HEADER.account, TOTAL, 2, [[0; 2]; 2]).unwrap();
    let ends = [7, TOTAL.get()];
    let terms = Partition::from_ends(&ends).unwrap();
    let mut owed = [0; 2];
    let first = held.issue(&mut owed, terms, None, 1).unwrap();
    held.correct(&mut owed, first, 0).unwrap();
    assert!(held.open().all(|row| row.is_none()));
    let mut resumed = Book::restore(held.header(), [None; 2], [[88, 99]; 2]).unwrap();
    let next = resumed.issue(&mut owed, terms, None, 1).unwrap();
    let parts = next.parts();
    assert_eq!(
        (parts.slot, parts.sequence),
        (first.parts().slot, first.parts().sequence + 1)
    );
    for bad in [
        first.parts(),
        TicketParts {
            account: HEADER.account + 1,
            ..parts
        },
        TicketParts {
            denominator: NonZeroU64::new(TOTAL.get() + 1).unwrap(),
            ..parts
        },
        TicketParts {
            slot: parts.slot + 1,
            ..parts
        },
        TicketParts {
            recipient: 1 - parts.recipient,
            ..parts
        },
    ] {
        assert_eq!(resumed.ticket(bad), Err(Error::Ticket));
    }
    let receipt = resumed.ticket(parts).unwrap();
    let before = owed;
    assert_eq!(
        resumed.correct(&mut owed, receipt, u64::MAX),
        Err(Error::Overflow)
    );
    assert_eq!(owed, before);
    resumed.correct(&mut owed, receipt, 1).unwrap();
    assert_eq!(resumed.ticket(parts), Err(Error::Ticket));
}
