//! A live support revision does not reset the observer's possible totals.
use super::{
    BASE, BELOW, OPENING, Receipt, SPARSE, Service, ServiceFlight, Stamp, Tape, Tick, Visible, Z,
    present, sums,
};

const OPEN: u8 = SPARSE | (1 << 5);
const ACK: Tick = 4;
const REMOVE: Tick = 5;
const RESTORE: Tick = 6;
const RESTART: Tick = 7;
const PROPOSE: Tick = 9;
const DEADLINE: Tick = 10;
const FLOOR: u32 = 2;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Event {
    Tape(Visible),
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
        Event::Tape(Visible::CertifiedRemoval(value)) => possible & !(1 << value),
        _ => possible,
    }
}

fn prefix(removed: u8) -> (Opening, u8, Log) {
    let mut opening = Opening {
        live: OPEN,
        stamp: OPENING,
    };
    let mut log = vec![
        (0, Event::Tape(Visible::First)),
        (ACK, Event::Tape(Visible::Acknowledged(true))),
    ];
    let removal = Event::Tape(Visible::CertifiedRemoval(removed));
    let mut possible = observe(OPEN, log[1].1);
    opening.live &= !(1 << removed);
    opening.stamp.revision += 1;
    possible = observe(possible, removal);
    log.push((REMOVE, removal));
    opening.live |= 1 << removed;
    opening.stamp.revision += 1;
    log.push((RESTORE, Event::Restored(removed)));
    (opening, possible, log)
}

fn run(removed: u8, proposed: u8, memory: Memory, delivery: Delivery) -> Log {
    let (opening, saved, mut log) = prefix(removed);
    let possible = match memory {
        Memory::Retained => saved,
        Memory::Replay => log
            .iter()
            .fold(OPEN, |set, &(_, event)| observe(set, event)),
        // A full current-support reply gives exactly this mask, not the
        // historical one. Both this arm and Replay receive the same bit below.
        Memory::Current => observe(opening.live, Event::Tape(Visible::Acknowledged(true))),
        Memory::Hold => 0,
    };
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
    for tick in RESTART..=arrival {
        if tick == PROPOSE {
            log.push((tick, Event::ProposalTraffic));
        }
        if let Some(event) = service.advance(tick, Service::Membership, tape, opening.live, offered)
        {
            log.push((tick, Event::Tape(event)));
        }
        if tick == DEADLINE
            && service.received.as_ref().is_some_and(|receipt| {
                let Receipt { stamp, value } = receipt;
                *stamp == opening.stamp && !value
            })
            && (possible & !(1 << proposed)).count_ones() >= FLOOR
        {
            log.push((tick, Event::Tape(Visible::CertifiedRemoval(proposed))));
        }
    }
    log
}

fn publishes(log: &Log) -> bool {
    log.iter().any(|&(tick, event)| {
        tick == DEADLINE && matches!(event, Event::Tape(Visible::CertifiedRemoval(_)))
    })
}

// Literal observer: enumerate legal physical histories and match the ordered
// visible records, neither interpreting them as masks nor using the gate.
// The next edit is only proposed; if refused, it never changes the live support.
fn histories(memory: Memory, delivery: Delivery) -> Vec<(u8, Log)> {
    let mut histories = Vec::new();
    for removed in [5, 0] {
        for proposed in [3, 4] {
            for actual in sums(OPEN).filter(|&s| s >= Z && s != removed && s != proposed) {
                histories.push((actual, run(removed, proposed, memory, delivery)));
            }
        }
    }
    histories
}

fn literal_totals(histories: &[(u8, Log)], seen: &[(Tick, Event)], through: Tick) -> u8 {
    histories.iter().fold(0, |totals, (sum, trace)| {
        if trace
            .iter()
            .take_while(|(tick, _)| *tick <= through)
            .eq(seen)
        {
            totals | (1 << sum)
        } else {
            totals
        }
    })
}

#[test]
fn meter_release_certificate_restart_cannot_readmit_a_publicly_excluded_total() {
    let (a, known_a, _) = prefix(5);
    let (b, known_b, _) = prefix(0);
    assert_eq!(a, b);
    assert_eq!(a.live, OPEN);
    assert!(!present(a.live, Z));
    assert_eq!(known_a, (1 << 3) | (1 << 4));
    assert_eq!(known_b, known_a | (1 << 5));
    for removed in [5, 0] {
        for proposed in [3, 4] {
            let expected = run(removed, proposed, Memory::Retained, Delivery::Exact);
            assert_eq!(
                expected,
                run(removed, proposed, Memory::Replay, Delivery::Exact)
            );
            assert_eq!(publishes(&expected), removed == 0);
        }
    }
    let a = run(5, 4, Memory::Retained, Delivery::Exact);
    assert_eq!(a, run(5, 3, Memory::Retained, Delivery::Exact));
    let b = run(0, 4, Memory::Retained, Delivery::Exact);
    assert_eq!(b, run(0, 4, Memory::Current, Delivery::Exact));
    assert!(!publishes(&run(0, 4, Memory::Hold, Delivery::Exact)));
    for memory in [Memory::Retained, Memory::Replay, Memory::Current] {
        let worlds = histories(memory, Delivery::Exact);
        for (removed, expected_before, expected_after) in
            [(5, known_a, known_a), (0, known_b, (1 << 3) | (1 << 5))]
        {
            let log = run(removed, 4, memory, Delivery::Exact);
            let before = log.partition_point(|&(tick, _)| tick <= RESTART);
            assert_eq!(
                literal_totals(&worlds, &log[..before], RESTART),
                expected_before
            );
            let after = if removed == 5 && matches!(memory, Memory::Current) {
                assert!(publishes(&log));
                1 << 3
            } else {
                expected_after
            };
            assert_eq!(literal_totals(&worlds, &log, DEADLINE), after);
        }
    }
}

#[test]
fn meter_release_certificate_restart_charges_current_stale_and_late_receipts() {
    let timely = run(0, 4, Memory::Retained, Delivery::Exact);
    assert!(publishes(&timely));
    for delivery in [Delivery::Exact, Delivery::Stale, Delivery::Late] {
        let worlds = histories(Memory::Retained, delivery);
        assert_eq!(
            run(5, 4, Memory::Retained, delivery),
            run(5, 3, Memory::Retained, delivery)
        );
        for (actual, log) in &worlds {
            for tick in 0..=DEADLINE + 1 {
                let through = log.partition_point(|&(at, _)| at <= tick);
                let totals = literal_totals(&worlds, &log[..through], tick);
                assert!(present(totals, *actual) && totals.count_ones() >= FLOOR);
            }
        }
        let carried = run(0, 4, Memory::Retained, delivery);
        assert_eq!(publishes(&carried), matches!(delivery, Delivery::Exact));
        let public_receipt = |log: &Log| {
            log.iter()
                .find(|(_, event)| *event == Event::Tape(Visible::ServiceTraffic))
                .unwrap()
                .0
        };
        assert_eq!(
            public_receipt(&carried),
            DEADLINE + u8::from(matches!(delivery, Delivery::Late))
        );
        assert_eq!(
            carried.len() + usize::from(!publishes(&carried)),
            timely.len()
        );
    }
}

#[test]
fn meter_release_certificate_restart_every_historical_batch_set_has_its_own_decision() {
    const UNIVERSE: u8 = (1 << 5) - 1;
    for k in FLOOR..=UNIVERSE.count_ones() {
        let reachable = (1..=UNIVERSE).filter(|h| h.count_ones() >= k);
        for a in reachable.clone() {
            for b in reachable.clone().filter(|&b| a < b) {
                // Try literal published complements. A private proposal is
                // feasible in each history iff at least one actual survives.
                let has_witness = (1..=UNIVERSE).any(|kept| {
                    let survivors = |history| {
                        sums(UNIVERSE)
                            .filter(|&s| present(history, s) && present(kept, s))
                            .count() as u32
                    };
                    let (a, b) = (survivors(a), survivors(b));
                    a != 0 && b != 0 && (a >= k) != (b >= k)
                });
                assert!(has_witness, "floor {k}, {a:#b} vs {b:#b}");
            }
            if a.count_ones() > k {
                assert!(sums(UNIVERSE).all(|s| (a & !(1 << s)).count_ones() >= k));
            }
        }
    }
}
