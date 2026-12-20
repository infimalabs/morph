use super::{ReservationError as Error, Reservations};
use crate::{
    credit::{reserve, settle},
    partition::Partition,
};
use core::num::NonZeroU64;

type Book = Reservations<[u64; 2], 2>;
const ACCOUNT: u64 = 1;
const TOTAL: u64 = 10;

fn book(account: u64, total: u64) -> Book {
    Reservations::new(account, NonZeroU64::new(total).unwrap(), 2, [[0; 2]; 2]).unwrap()
}

fn shares(ends: &[u64]) -> Partition<'_> {
    Partition::from_ends(ends).unwrap()
}

// Rebuild from effective costs (provisional while open), not corrections.
fn ledger(events: &[(u64, usize, u64)]) -> [i64; 2] {
    let mut out = [0; 2];
    for &(width, winner, units) in events {
        out[0] += (width * units) as i64;
        out[1] += ((TOTAL - width) * units) as i64;
        out[winner] -= (TOTAL * units) as i64;
    }
    out
}

fn choose(before: [i64; 2], width: u64, look: u64, mask: [bool; 2]) -> usize {
    let widths = [width, TOTAL - width];
    (0..2)
        .filter(|&i| mask[i])
        .min_by_key(|&i| (-(before[i] + (look * widths[i]) as i64), i))
        .unwrap()
}

#[test]
fn immediate_matches_single_turn_and_delayed_matches_actual_issue_order() {
    let cases = [
        (0, [false, true]),
        (0, [true, true]),
        (3, [true, true]),
        (9, [true, true]),
        (TOTAL, [true, false]),
    ];
    for (a, ma) in cases {
        for (b, mb) in cases {
            for look in [1, 2] {
                for ca in [0, 1, 3] {
                    for cb in [0, 1, 3] {
                        let (mut initial, mut owed) = (book(ACCOUNT, TOTAL), [0; 2]);
                        let ea = [a, TOTAL];
                        let eb = [b, TOTAL];
                        let ta = initial
                            .issue(&mut owed, shares(&ea), Some(&ma), look)
                            .unwrap();
                        assert_eq!(ta.recipient(), choose([0; 2], a, look, ma));
                        assert_eq!(owed, ledger(&[(a, ta.recipient(), look)]));
                        let mut immediate = initial.clone();
                        let mut serial = owed;
                        immediate.correct(&mut serial, ta, ca).unwrap();
                        // A zero-width account excluded from picking can be omitted in the old API.
                        let mut ordinary = [0; 2];
                        if ma == [true, true] {
                            let old = reserve(&mut ordinary, shares(&ea), look).unwrap();
                            assert_eq!(ta.recipient(), old);
                            settle(&mut ordinary, shares(&ea), old, look, ca).unwrap();
                        } else {
                            let mut alone = [0];
                            let only = [TOTAL];
                            let old = reserve(&mut alone, shares(&only), look).unwrap();
                            assert_eq!(
                                Some(ta.recipient()),
                                ma.into_iter().position(|ready| ready)
                            );
                            settle(&mut alone, shares(&only), old, look, ca).unwrap();
                            ordinary[ta.recipient()] = alone[0];
                        }
                        assert_eq!(serial, ordinary);
                        assert_eq!(serial, ledger(&[(a, ta.recipient(), ca)]));
                        let tb = initial
                            .issue(&mut owed, shares(&eb), Some(&mb), look)
                            .unwrap();
                        let mut events = [(a, ta.recipient(), look), (b, tb.recipient(), look)];
                        assert_eq!(tb.recipient(), choose(ledger(&events[..1]), b, look, mb));
                        assert_eq!(owed, ledger(&events));
                        for order in [[0, 1], [1, 0]] {
                            let mut resumed = initial.clone();
                            let mut balances = owed;
                            for i in order {
                                let cost = [ca, cb][i];
                                resumed.correct(&mut balances, [ta, tb][i], cost).unwrap();
                                events[i].2 = cost;
                                assert_eq!(balances, ledger(&events));
                            }
                            events[0].2 = look;
                            events[1].2 = look;
                        }
                    }
                }
            }
        }
    }
}

#[test]
fn same_balances_and_recipients_do_not_identify_past_terms() {
    for (widths, corrected, next) in [([9, 7], [-3, 3], 1), ([7, 9], [-1, 1], 0)] {
        let (mut held, mut owed) = (book(ACCOUNT, TOTAL), [0; 2]);
        let [first, second] =
            widths.map(|w| held.issue(&mut owed, shares(&[w, TOTAL]), None, 1).unwrap());
        assert_eq!([first.recipient(), second.recipient()], [0, 0]);
        assert_eq!(owed, [-4, 4]);
        let image = {
            let mut slots = held.open();
            core::array::from_fn(|_| slots.next().unwrap())
        };
        let mut resumed = Book::restore(held.header(), image, [[0; 2]; 2]).unwrap();
        let mut continued = owed;
        let returned = resumed.ticket(first.parts()).unwrap();
        resumed.correct(&mut continued, returned, 0).unwrap();
        assert_eq!(continued, corrected);
        let next_ticket = resumed
            .issue(&mut continued, shares(&[7, TOTAL]), None, 1)
            .unwrap();
        assert_eq!(next_ticket.recipient(), next);
        held.correct(&mut owed, first, 0).unwrap();
        assert_eq!(owed, corrected);
        assert_eq!(
            held.issue(&mut owed, shares(&[7, TOTAL]), None, 1),
            Ok(next_ticket)
        );
        assert_eq!(owed, continued);
    }
}

#[test]
fn refusals_preserve_book_and_next_answer() {
    let (mut held, mut owed) = (book(ACCOUNT, TOTAL), [0; 2]);
    let partition = shares(&[9, TOTAL]);
    for (grid, mask, units, error) in [
        (shares(&[9, 11]), None, 1, Error::Terms),
        (partition, Some(&[false, true][..]), 1, Error::Terms),
        (partition, Some(&[true][..]), 1, Error::Terms),
        (partition, None, 0, Error::Terms),
        (partition, None, u64::MAX, Error::Overflow),
    ] {
        let before = (held.clone(), owed);
        assert_eq!(held.issue(&mut owed, grid, mask, units), Err(error));
        assert_eq!((held.clone(), owed), before);
    }
    let mut near_limit = [i64::MAX, 0];
    let before = held.clone();
    assert_eq!(
        held.issue(&mut near_limit, partition, None, 1),
        Err(Error::Overflow)
    );
    assert_eq!((held.clone(), near_limit), (before, [i64::MAX, 0]));
    let first = held.issue(&mut owed, partition, None, 1).unwrap();
    let after_first = (held.clone(), owed);
    let bad_cost = i64::MAX as u64 + 1;
    assert_eq!(
        held.correct(&mut owed, first, bad_cost),
        Err(Error::Overflow)
    );
    assert_eq!((held.clone(), owed), after_first);
    let second = held.issue(&mut owed, partition, None, 1).unwrap();
    let full = (held.clone(), owed);
    assert_eq!(held.issue(&mut owed, partition, None, 1), Err(Error::Full));
    assert_eq!((held.clone(), owed), full);
    for (account, total) in [(2, TOTAL), (ACCOUNT, 9)] {
        let mut other = book(account, total);
        let before = (other.clone(), owed);
        assert_eq!(other.correct(&mut owed, first, 0), Err(Error::Ticket));
        assert_eq!((other, owed), before);
    }
    held.correct(&mut owed, first, 1).unwrap();
    let replacement = held.issue(&mut owed, partition, None, 1).unwrap();
    assert_eq!(first.parts().slot, replacement.parts().slot);
    let before = (held.clone(), owed);
    assert_eq!(held.correct(&mut owed, first, 0), Err(Error::Ticket));
    assert_eq!((held.clone(), owed), before);
    held.correct(&mut owed, second, 0).unwrap();
    let mut uninterrupted = held.clone();
    let mut expected = owed;
    uninterrupted
        .correct(&mut expected, replacement, 1)
        .unwrap();
    let next = uninterrupted
        .issue(&mut expected, partition, None, 1)
        .unwrap();
    held.correct(&mut owed, replacement, 1).unwrap();
    assert_eq!(held.issue(&mut owed, partition, None, 1), Ok(next));
    assert_eq!((held.clone(), owed), (uninterrupted, expected));
    held.next = u64::MAX;
    let before = (held.clone(), owed);
    assert_eq!(
        held.issue(&mut owed, partition, None, 1),
        Err(Error::Sequence)
    );
    assert_eq!((held.clone(), owed), before);
    held.correct(&mut owed, next, 0).unwrap();
}
