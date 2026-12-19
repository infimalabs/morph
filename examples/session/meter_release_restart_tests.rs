//! A live support revision does not reset the observer's possible totals.
use super::{
    BASE, BELOW, OPENING, SPARSE, Service, ServiceFlight, Stamp, Tape, Tick, Visible, Z,
    matching_totals, present, public_prefix, sums,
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
    PendingOrder,
    PendingDelivery,
    ArchiveOrder,
    ArchiveDelivery,
}

type Log = Vec<(Tick, Event)>;

#[derive(Clone, Copy)]
enum Memory {
    Retained,
    Replay,
    Lookup,
    Preannounced(u8),
    Current,
    Hold,
    SafeMenu,
}

#[derive(Clone, Copy)]
enum Delivery {
    Exact,
    Stale,
    WrongQuery,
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
    schedule(open, removed, offers, memory, delivery, None)
}

fn schedule(
    open: u8,
    removed: u8,
    offers: &[u8],
    memory: Memory,
    delivery: Delivery,
    pending_at: Option<Tick>,
) -> Log {
    let (opening, saved, mut log) = prefix(open, 1 << removed);
    let prefix_len = log.len();
    let mut state = match memory {
        Memory::Retained => save(saved, FLOOR, offers.len()),
        Memory::Current => save(opening.live & !BELOW, FLOOR, offers.len()),
        Memory::SafeMenu => None,
        _ => Some(0),
    };
    let mut bit = match memory {
        Memory::Preannounced(target) => Some((saved & !(1 << target)).count_ones() >= FLOOR),
        _ => None,
    };
    if pending_at.is_some() {
        log.push((RESTORE, Event::PendingOrder));
    }
    log.push((RESTART, Event::Restart));
    let arrival = DEADLINE + u8::from(matches!(delivery, Delivery::Late));
    let tape = Tape {
        request: RESTART,
        arrival,
        ..BASE
    };
    let mut offered = opening.stamp;
    match delivery {
        Delivery::Stale => offered.revision -= 1,
        Delivery::WrongQuery => offered.query += 1,
        _ => (),
    }
    let mut service = ServiceFlight::default();
    let pull = !offers.is_empty() && matches!(memory, Memory::Replay | Memory::Lookup);
    // The request binds before either delivery time is distinguishable.
    let archive_at = DEADLINE + u8::from(pending_at == Some(DEADLINE));
    let end = arrival
        .max(DEADLINE + SLOT * offers.len().saturating_sub(1) as Tick)
        .max(pending_at.unwrap_or(0))
        .max(if pull { archive_at } else { 0 });
    let mut pending = offers.iter();
    let mut due = DEADLINE;
    let mut ready = false;
    for tick in RESTART..=end {
        if let Some(event) = service.advance(tick, Service::Membership, tape, opening.live, offered)
        {
            log.push((tick, Event::Tape(event)));
        }
        if Some(tick) == pending_at {
            log.push((tick, Event::PendingDelivery));
        }
        if pull && tick == archive_at {
            log.push((tick, Event::ArchiveDelivery));
            if tick == DEADLINE {
                let verified = log[..prefix_len]
                    .iter()
                    .fold(open, |h, &(_, event)| observe(h, event));
                if matches!(memory, Memory::Lookup) {
                    bit = Some((verified & !(1 << offers[0])).count_ones() >= FLOOR);
                } else {
                    state = save(verified, FLOOR, offers.len());
                }
            }
        }
        if tick == DEADLINE {
            ready = service
                .received
                .as_ref()
                .is_some_and(|r| r.stamp == opening.stamp && !r.value);
        }
        if pending.as_slice().is_empty() {
            continue;
        }
        if tick + 1 == due {
            log.push((tick, Event::ProposalTraffic));
            if pull && due == DEADLINE {
                log.push((tick, Event::ArchiveOrder));
            }
        } else if tick == due {
            let &value = pending.next().unwrap();
            let allowed = ready
                && if matches!(memory, Memory::Lookup | Memory::Preannounced(_)) {
                    bit.take().unwrap_or(false)
                } else {
                    admit(&mut state, value, FLOOR, pending.len())
                };
            if allowed {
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

// Enumerate all private offers, including a retry after a hold.
fn histories(
    open: u8,
    removed: u8,
    menu: u8,
    slots: usize,
    play: impl Fn(&[u8]) -> Log,
) -> Vec<(u8, Log)> {
    let actuals = open & !BELOW & !(1 << removed);
    let mut worlds = Vec::new();
    for a in sums(menu) {
        for b in sums(menu).take(if slots == 1 { 1 } else { usize::MAX }) {
            let offers = &[a, b][..slots];
            let log = play(offers);
            if slots == 2 && a == b && publishes(&log, DEADLINE) {
                continue;
            }
            let totals = offers.iter().fold(actuals, |h, &offer| h & !(1 << offer));
            if totals != 0 {
                worlds.push((totals, log));
            }
        }
    }
    // When this is the only offer slot, a world with no lawful offer is silent.
    if slots == 1 && menu.count_ones() == 1 && actuals & menu != 0 {
        worlds.push((actuals & menu, play(&[])));
    }
    worlds
}

fn literal_totals(worlds: &[(u8, Log)], seen: &Log, through: Tick) -> u8 {
    matching_totals(
        worlds.iter().map(|(actuals, log)| (*actuals, log)),
        seen,
        through,
        usize::MAX,
    )
}

fn check_prefixes(worlds: &[(u8, Log)]) {
    for (actuals, totals) in super::prefix_totals(worlds) {
        assert!(totals & actuals == actuals && totals.count_ones() >= FLOOR);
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
            let worlds = histories(OPEN, removed, OPEN, 1, |offers| {
                run(OPEN, removed, offers, memory, Exact)
            });
            let log = run(OPEN, removed, &[4], memory, Exact);
            let leak = removed == 5 && matches!(memory, Current);
            assert_eq!(publishes(&log, DEADLINE), removed == 0 || leak);
            assert_eq!(literal_totals(&worlds, &log, RESTART), before);
            assert_eq!(
                literal_totals(&worlds, &log, DEADLINE),
                if leak { 1 << 3 } else { after }
            );
        }
    }
    assert!(!publishes(&run(OPEN, 0, &[4], Hold, Exact), DEADLINE));
}

#[test]
fn meter_release_certificate_restart_charges_current_stale_and_late_receipts() {
    let trace = |removed, value, delivery| run(OPEN, removed, &[value], Memory::Retained, delivery);
    let timely = trace(0, 4, Delivery::Exact);
    for delivery in [
        Delivery::Exact,
        Delivery::WrongQuery,
        Delivery::Stale,
        Delivery::Late,
    ] {
        for removed in [0, 5] {
            check_prefixes(&histories(OPEN, removed, OPEN, 2, |offers| {
                run(OPEN, removed, offers, Memory::Retained, delivery)
            }));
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
        let trace = |offers: &[u8], memory| run(open, removed, offers, memory, Delivery::Exact);
        let worlds = histories(open, removed, open, 2, |offers| {
            trace(offers, Memory::Retained)
        });
        check_prefixes(&worlds);
        let log = trace(&[3, 5], Memory::Retained);
        let replay = trace(&[3, 5], Memory::Replay);
        for at in [DEADLINE, DEADLINE + SLOT] {
            assert_eq!(publishes(&log, at), publishes(&replay, at));
        }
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

// Restart is local; all other events are charged frames, including drain.
fn bill(log: &Log, kept_bytes: usize) -> usize {
    log.len() - 1 + 3 * kept_bytes
}

#[test]
fn meter_release_certificate_restart_pending_delivery_displaces_archive_proof() {
    use Delivery::Exact;
    use Memory::*;
    let (_, a, _) = prefix(OPEN, 1 << 5);
    let (_, b, _) = prefix(OPEN, 1);
    for busy in [false, true] {
        let pending_at = DEADLINE + u8::from(!busy);
        for (removed, possible) in [(5, a), (0, b)] {
            let play = |memory, offers: &[u8], at| {
                schedule(OPEN, removed, offers, memory, Exact, Some(at))
            };
            for memory in [Retained, Replay, Lookup] {
                let worlds = histories(OPEN, removed, OPEN, 1, |offers| {
                    play(memory, offers, pending_at)
                });
                check_prefixes(&worlds);
                let retained = matches!(memory, Retained);
                for target in sums(OPEN) {
                    let offers = [target];
                    let carry = play(Retained, &offers, pending_at);
                    let log = play(memory, &offers, pending_at);
                    let safe = (possible & !(1 << target)).count_ones() >= FLOOR;
                    let published = safe && (retained || !busy);
                    assert_eq!(publishes(&log, DEADLINE), published);
                    let after = if published {
                        possible & !(1 << target)
                    } else {
                        possible
                    };
                    assert_eq!(literal_totals(&worlds, &log, DEADLINE + SLOT), after);
                    assert!(log.contains(&(pending_at, Event::PendingDelivery)));
                    if !retained {
                        let idle = play(memory, &offers, DEADLINE + 1);
                        assert_eq!(
                            public_prefix(&log, DEADLINE, 0),
                            public_prefix(&idle, DEADLINE, 0)
                        );
                        assert!(log.contains(&(DEADLINE - 1, Event::ArchiveOrder)));
                        let arrived = DEADLINE + Tick::from(busy);
                        assert!(log.contains(&(arrived, Event::ArchiveDelivery)));
                        assert_eq!(bill(&log, 0), bill(&idle, 0) - usize::from(busy && safe));
                        assert_eq!(bill(&carry, 1) - bill(&idle, 0), 1);
                    } else {
                        assert_eq!(carry, play(Preannounced(target), &offers, pending_at));
                    }
                }
            }
        }
    }
}

#[test]
fn meter_release_certificate_restart_offer_rights_can_replace_history() {
    use Memory::*;
    const A: u8 = (1 << 3) | (1 << 4);
    const B: u8 = A | (1 << 5);
    for (removed, possible) in [(5, A), (0, B)] {
        let play = |memory, offers: &[u8]| {
            let exact = Delivery::Exact;
            schedule(OPEN, removed, offers, memory, exact, Some(DEADLINE))
        };
        for target in sums(BELOW) {
            let offers = [target];
            let direct = play(SafeMenu, &offers);
            assert!(publishes(&direct, DEADLINE));
            assert_eq!(direct, play(Retained, &offers));
            for cold in [Replay, Lookup] {
                let log = play(cold, &offers);
                assert!(!publishes(&log, DEADLINE));
                assert_eq!(log.last(), Some(&(DEADLINE + 1, Event::ArchiveDelivery)));
                assert!(bill(&direct, 0) < bill(&log, 0));
            }
        }
        let without_target = possible & !(1 << 4);
        for (menu, target, after) in [
            (BELOW, 0, possible),
            (BELOW | A, 4, if removed == 5 { A } else { without_target }),
            (BELOW | (1 << 4), 4, without_target),
            (1 << 4, 4, without_target),
        ] {
            let worlds = histories(OPEN, removed, menu, 1, |offers| play(Retained, offers));
            let log = play(Retained, &[target]);
            assert!(log.contains(&(DEADLINE, Event::PendingDelivery)));
            assert_eq!(publishes(&log, DEADLINE), target == 0 || removed == 0);
            assert_eq!(literal_totals(&worlds, &log, DEADLINE - 2), possible);
            let on_offer = if menu == 1 << 4 {
                without_target
            } else {
                possible
            };
            assert_eq!(literal_totals(&worlds, &log, DEADLINE - 1), on_offer);
            assert_eq!(literal_totals(&worlds, &log, DEADLINE + 1), after);
            if menu == BELOW | A && removed == 5 {
                let other = play(Retained, &[3]);
                assert_eq!(other, log);
                assert!(worlds.contains(&(1 << 4, other)));
            }
        }
    }
}

#[test]
fn meter_release_certificate_restart_unknown_target_needs_more_than_one_bit() {
    // Each pair shares a legal actual. Offer one of their excluded
    // values to separate them; no binary checkpoint can separate all three.
    for (i, a) in [3, 4, 5].into_iter().enumerate() {
        for b in [3, 4, 5].into_iter().skip(i + 1) {
            let (opening, h, _) = prefix(OPEN, 1 << a);
            let (other, g, _) = prefix(OPEN, 1 << b);
            assert_eq!(opening, other);
            assert_ne!(h & g & !(1 << a), 0);
            let play = |removed| run(OPEN, removed, &[a], Memory::Retained, Delivery::Exact);
            assert!(publishes(&play(a), DEADLINE));
            assert!(!publishes(&play(b), DEADLINE));
        }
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
