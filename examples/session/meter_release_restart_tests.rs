//! A live support revision does not reset the observer's possible totals.
use super::{
    BASE, BELOW, OPENING, SPARSE, Service, ServiceFlight, Stamp, Tape, Tick, Visible, Z, present,
    sums,
};

const OPEN: u8 = SPARSE | (1 << 5);
const ACK: Tick = 4;
const REMOVE: Tick = 5;
const RESTORE: Tick = 6;
const RESTART: Tick = 7;
const DEADLINE: Tick = 10;
const SLOT: Tick = 2;
const FLOOR: u32 = 2;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Event {
    Tape(Visible),
    Withdrawn(u8),
    Restored(u8),
    Restart,
    ProposalTraffic,
}

type Log = Vec<(Tick, Event)>;

#[derive(Clone, Copy)]
enum Memory {
    Retained,
    Replay,
    Current,
    Hold,
}

#[derive(Clone, Copy)]
enum Delivery {
    Exact,
    Stale,
    Late,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Opening {
    live: u8,
    stamp: Stamp,
}

fn observe(possible: u8, event: Event) -> u8 {
    match event {
        Event::Tape(Visible::Acknowledged(true)) => possible & !BELOW,
        Event::Withdrawn(batch) => possible & !batch,
        _ => possible,
    }
}

fn prefix(open: u8, batch: u8) -> (Opening, u8, Log) {
    let mut opening = Opening {
        live: open,
        stamp: OPENING,
    };
    let mut log = vec![
        (0, Event::Tape(Visible::First)),
        (ACK, Event::Tape(Visible::Acknowledged(true))),
    ];
    let mut possible = observe(open, log[1].1);
    opening.live &= !batch;
    opening.stamp.revision += 1;
    possible = observe(possible, Event::Withdrawn(batch));
    log.push((REMOVE, Event::Withdrawn(batch)));
    opening.live |= batch;
    opening.stamp.revision += 1;
    log.push((RESTORE, Event::Restored(batch)));
    (opening, possible, log)
}

// None means every remaining offer fits, not that the history is unknown.
fn save(possible: u8, floor: u32, left: usize) -> Option<u8> {
    (possible.count_ones() < floor + left as u32).then_some(possible)
}

fn admit(state: &mut Option<u8>, value: u8, floor: u32, left_after: usize) -> bool {
    let Some(h) = *state else { return true };
    let next = h & !(1 << value);
    let publish = next.count_ones() >= floor;
    *state = save(if publish { next } else { h }, floor, left_after);
    publish
}

fn run(open: u8, removed: u8, offers: &[u8], memory: Memory, delivery: Delivery) -> Log {
    let (opening, saved, mut log) = prefix(open, 1 << removed);
    let possible = match memory {
        Memory::Retained => saved,
        Memory::Replay => log.iter().fold(open, |h, &(_, event)| observe(h, event)),
        Memory::Current => opening.live & !BELOW,
        Memory::Hold => 0,
    };
    let mut state = save(possible, FLOOR, offers.len());
    log.push((RESTART, Event::Restart));
    let arrival = DEADLINE + u8::from(matches!(delivery, Delivery::Late));
    let tape = Tape {
        request: RESTART,
        arrival,
        ..BASE
    };
    let mut offered = opening.stamp;
    if matches!(delivery, Delivery::Stale) {
        offered.revision -= 1;
    }
    let mut service = ServiceFlight::default();
    let mut pending = offers.iter();
    let mut due = DEADLINE;
    let mut ready = false;
    for tick in RESTART..=arrival.max(DEADLINE + SLOT * (offers.len() as Tick - 1)) {
        if let Some(event) = service.advance(tick, Service::Membership, tape, opening.live, offered)
        {
            log.push((tick, Event::Tape(event)));
        }
        if tick == DEADLINE {
            ready = service
                .received
                .as_ref()
                .is_some_and(|r| r.stamp == opening.stamp && !r.value);
        }
        if tick + 1 == due && !pending.as_slice().is_empty() {
            log.push((tick, Event::ProposalTraffic));
        } else if tick == due {
            let &value = pending.next().unwrap();
            if ready && admit(&mut state, value, FLOOR, pending.len()) {
                log.push((tick, Event::Tape(Visible::CertifiedRemoval(value))));
            }
            due += SLOT;
        }
    }
    log
}

fn publishes(log: &Log, tick: Tick) -> bool {
    log.iter()
        .any(|&(t, e)| t == tick && matches!(e, Event::Tape(Visible::CertifiedRemoval(_))))
}

// Enumerate private offers including retries; every prefix admits another offer.
fn histories(open: u8, removed: u8, memory: Memory, delivery: Delivery) -> Vec<(u8, Log)> {
    let mut worlds = Vec::new();
    for a in sums(open) {
        for b in sums(open) {
            let log = run(open, removed, &[a, b], memory, delivery);
            if a == b && publishes(&log, DEADLINE) {
                continue;
            }
            let totals = sums(open)
                .filter(|&s| s >= Z && ![removed, a, b].contains(&s))
                .fold(0, |set, s| set | (1 << s));
            if totals != 0 {
                worlds.push((totals, log));
            }
        }
    }
    worlds
}

fn literal_totals(worlds: &[(u8, Log)], seen: &Log, through: Tick) -> u8 {
    let prefix = |log: &Log| log.partition_point(|&(t, _)| t <= through);
    let seen = &seen[..prefix(seen)];
    worlds
        .iter()
        .filter(|(_, log)| &log[..prefix(log)] == seen)
        .fold(0, |h, (totals, _)| h | totals)
}

fn check_prefixes(worlds: &[(u8, Log)]) {
    for (actuals, log) in worlds {
        for tick in 0..=DEADLINE + SLOT {
            let totals = literal_totals(worlds, log, tick);
            assert!(totals & actuals == *actuals && totals.count_ones() >= FLOOR);
        }
    }
}

#[test]
fn meter_release_certificate_restart_cannot_readmit_a_publicly_excluded_total() {
    use Delivery::Exact;
    use Memory::*;
    let (a, known_a, _) = prefix(OPEN, 1 << 5);
    let (b, known_b, _) = prefix(OPEN, 1);
    assert_eq!(a, b);
    assert_eq!(a.live, OPEN);
    assert!(!present(a.live, Z));
    assert_eq!(known_a, (1 << 3) | (1 << 4));
    assert_eq!(known_b, known_a | (1 << 5));
    for (removed, before, after) in [(5, known_a, known_a), (0, known_b, known_b & !(1 << 4))] {
        for memory in [Retained, Replay, Current] {
            let worlds = histories(OPEN, removed, memory, Exact);
            let log = run(OPEN, removed, &[4], memory, Exact);
            let leak = removed == 5 && matches!(memory, Current);
            assert_eq!(publishes(&log, DEADLINE), removed == 0 || leak);
            assert_eq!(literal_totals(&worlds, &log, RESTART), before);
            assert_eq!(
                literal_totals(&worlds, &log, DEADLINE),
                if leak { 1 << 3 } else { after }
            );
        }
        for value in [3, 4] {
            let offer = &[value];
            assert_eq!(
                run(OPEN, removed, offer, Retained, Exact),
                run(OPEN, removed, offer, Replay, Exact)
            );
        }
    }
    assert!(!publishes(&run(OPEN, 0, &[4], Hold, Exact), DEADLINE));
}

#[test]
fn meter_release_certificate_restart_charges_current_stale_and_late_receipts() {
    let trace = |removed, value, delivery| run(OPEN, removed, &[value], Memory::Retained, delivery);
    let timely = trace(0, 4, Delivery::Exact);
    for delivery in [Delivery::Exact, Delivery::Stale, Delivery::Late] {
        for removed in [0, 5] {
            check_prefixes(&histories(OPEN, removed, Memory::Retained, delivery));
        }
        assert_eq!(trace(5, 4, delivery), trace(5, 3, delivery));
        let log = trace(0, 4, delivery);
        let issued = publishes(&log, DEADLINE);
        assert_eq!(issued, matches!(delivery, Delivery::Exact));
        let arrival = DEADLINE + u8::from(matches!(delivery, Delivery::Late));
        assert!(log.contains(&(arrival, Event::Tape(Visible::ServiceTraffic))));
        assert_eq!(log.len() + usize::from(!issued), timely.len());
    }
}

#[test]
fn meter_release_certificate_restart_one_extra_offer_breaks_the_short_checkpoint() {
    let open = OPEN | (1 << 6);
    assert_eq!(prefix(open, 1 << 5).0, prefix(open, 1 << 6).0);
    for removed in [6, 5] {
        let worlds = histories(open, removed, Memory::Retained, Delivery::Exact);
        check_prefixes(&worlds);
        let trace = |offers, memory| run(open, removed, offers, memory, Delivery::Exact);
        let log = trace(&[3, 5], Memory::Retained);
        assert_eq!(log, trace(&[3, 5], Memory::Replay));
        assert!(
            worlds
                .iter()
                .any(|(set, seen)| present(*set, 4) && *seen == log)
        );
        assert!(publishes(&log, DEADLINE));
        assert_eq!(publishes(&log, DEADLINE + SLOT), removed == 5);
        if removed == 6 {
            assert_eq!(log, trace(&[3, 4], Memory::Retained));
        }
        let mut short = save(prefix(open, 1 << removed).1, FLOOR, 1);
        assert_eq!(short, None);
        assert!(admit(&mut short, 3, FLOOR, 0));
        assert!(admit(&mut short, 5, FLOOR, 0)); // Out of contract: unsafe after 6.
    }
}

#[test]
fn meter_release_certificate_restart_shortest_distinguishing_offer_sequence() {
    for n in 2..=5 {
        let open = u8::MAX << (8 - n);
        for k in FLOOR..=n {
            let masks = (1..=open).filter(|&h| h & !open == 0);
            let sets = masks.clone().filter(|h| h.count_ones() >= k);
            for a in sets.clone() {
                let (opening, known, _) = prefix(open, open ^ a);
                assert_eq!(opening, prefix(open, 0).0);
                assert_eq!(known, a);
                for s in sums(open) {
                    let next = a & !(1 << s);
                    let pass = sums(next).count() >= k as usize;
                    for left in 0..n as usize {
                        let mut state = save(a, k, left + 1);
                        assert_eq!(admit(&mut state, s, k, left), pass);
                        assert_eq!(state, save(if pass { next } else { a }, k, left));
                    }
                }
                for b in sets
                    .clone()
                    .filter(|&b| a != b && a.count_ones() <= b.count_ones())
                {
                    // Every shortest separating prefix publishes all but its
                    // last deletion. Try all batches, including disjoint H.
                    let shortest = masks
                        .clone()
                        .filter(|&d| {
                            let left = |h| sums(h).filter(|&s| !present(d, s)).count() as u32;
                            let (x, y) = (left(a), left(b));
                            x != 0 && y != 0 && (x >= k) != (y >= k)
                        })
                        .map(u8::count_ones)
                        .min()
                        .unwrap();
                    assert_eq!(shortest, a.count_ones() - k + 1);
                    for left in 0..=n as usize {
                        assert_eq!(
                            save(a, k, left) == save(b, k, left),
                            left < shortest as usize
                        );
                    }
                }
            }
        }
    }
}
