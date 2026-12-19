//! A live support revision does not reset the observer's possible totals.
use super::*;

const OPEN: u8 = SPARSE | (1 << 5);
const REMOVE: Tick = 5;
const RESTORE: Tick = 6;
const RESTART: Tick = 7;
const DEADLINE: Tick = 10;
const SLOT: Tick = 2;
const FLOOR: u32 = 2;

fn edits(mask: u8) -> [Edit; 2] {
    [
        Edit {
            at: REMOVE,
            mask,
            publication: Publication::Unchecked,
        },
        Edit {
            at: RESTORE,
            mask,
            publication: Publication::Restore,
        },
    ]
}

fn history(initial: u8, trace: &Log) -> u8 {
    public_prefix(trace, RESTART, 0)
        .iter()
        .fold(initial, |h, &(_, event)| event.possible(h))
}

fn prefix(open: u8, batch: u8) -> (Opening, u8) {
    let run = run_tape(batch, Restart::idle(open, &[], Memory::Hold), TIMELY);
    (run.opening, history(open, &run.trace))
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct Admission {
    targets: u8,
    slack: u32,
}

impl Admission {
    fn bounded(targets: u8, slack: u32, left: usize) -> Self {
        if slack as usize >= left.min(targets.count_ones() as usize) {
            Self::default()
        } else {
            Self { targets, slack }
        }
    }

    fn admit(&mut self, value: u8, left: usize) -> bool {
        let target = 1 << value;
        let cost = u32::from(self.targets & target != 0);
        let pass = cost <= self.slack;
        if pass {
            self.targets &= !target;
            self.slack -= cost;
        }
        *self = Self::bounded(self.targets, self.slack, left);
        pass
    }
}

fn save(possible: u8, menu: u8, floor: u32, left: usize) -> Admission {
    Admission::bounded(possible & menu, possible.count_ones() - floor, left)
}

#[derive(Clone, Copy)]
enum Memory {
    LowMenu,
    Retained,
    Replay,
    Lookup,
    Preannounced(u8),
    Current,
    Hold,
}

type Delivery = (Tick, Flight);
const TIMELY: Delivery = (DEADLINE, Flight::Complete);

#[derive(Clone, Copy)]
pub(super) struct Restart<'a> {
    open: u8,
    menu: u8,
    offers: &'a [u8],
    memory: Memory,
    pending_at: Option<Tick>,
}

impl Restart<'_> {
    fn idle(open: u8, offers: &[u8], memory: Memory) -> Restart<'_> {
        Restart {
            open,
            menu: open,
            offers,
            memory,
            pending_at: None,
        }
    }

    fn cold(self) -> bool {
        !self.offers.is_empty() && matches!(self.memory, Memory::Replay | Memory::Lookup)
    }

    fn arrival(self) -> Tick {
        DEADLINE + Tick::from(self.pending_at == Some(DEADLINE))
    }

    pub(super) fn drain(self) -> Tick {
        (DEADLINE + SLOT * self.offers.len().saturating_sub(1) as Tick)
            .max(self.pending_at.unwrap_or(0))
            .max(if self.cold() { self.arrival() } else { 0 })
    }
}

// The restart action uses the certificate tape's clock and membership
// flight. Neither a private offer nor the local restart exposes its payload.
#[derive(Default)]
pub(super) struct Gate {
    proof: Option<Admission>,
    ready: bool,
}

impl Gate {
    pub(super) fn advance(
        &mut self,
        restart: Restart<'_>,
        tick: Tick,
        opening: Opening,
        observable: u8,
        authorized: bool,
        trace: &mut Log,
    ) {
        use Memory::*;
        let offers = restart.offers;
        let cold = restart.cold();
        let arrival = restart.arrival();
        if tick == RESTORE && restart.pending_at.is_some() {
            trace.push((tick, Visible::PendingOrder));
        }
        if restart.pending_at == Some(tick) {
            trace.push((tick, Visible::PendingDelivery));
        }
        if cold && tick == arrival {
            trace.push((tick, Visible::ArchiveDelivery));
        }
        let known = match (tick, restart.memory) {
            (RESTART, Retained | Preannounced(_)) => Some(observable),
            (RESTART, Current) => Some(opening.live & !BELOW),
            (DEADLINE, Replay | Lookup) if cold && tick == arrival => {
                Some(history(restart.open, trace))
            }
            _ => None,
        };
        if let Some(h) = known {
            let (menu, left) = match restart.memory {
                Lookup => (1 << offers[0], 1),
                Preannounced(target) => (1 << target, 1),
                _ => (restart.menu, offers.len()),
            };
            self.proof = Some(save(h, menu, FLOOR, left));
        }
        if tick == DEADLINE {
            self.ready = authorized;
        }
        let Some(offset) = (tick + 1).checked_sub(DEADLINE) else {
            return;
        };
        let i = usize::from(offset / SLOT);
        let Some(&value) = offers.get(i) else { return };
        if offset % SLOT == 0 {
            trace.push((tick, Visible::OfferTraffic));
            if i == 0 && cold {
                trace.push((tick, Visible::ArchiveOrder));
            }
            return;
        }
        if !self.ready {
            return;
        }
        let publish = match restart.memory {
            LowMenu => restart.menu & !BELOW == 0, // Public high excludes every target.
            Lookup if i != 0 => false,
            Preannounced(target) if i != 0 || target != value => false,
            _ => self
                .proof
                .as_mut()
                .is_some_and(|p| p.admit(value, offers.len() - i - 1)),
        };
        if publish {
            trace.push((tick, Visible::CertifiedRemoval(1 << value)));
        }
    }
}

fn run(open: u8, removed: u8, offers: &[u8], memory: Memory, delivery: Delivery) -> Log {
    run_tape(1 << removed, Restart::idle(open, offers, memory), delivery).trace
}

fn run_tape(mask: u8, restart: Restart<'_>, (arrival, flight): Delivery) -> Run {
    let tape = Tape {
        request: RESTART,
        arrival,
        flight,
        last: DEADLINE,
        edits: &edits(mask),
        restart: Some(restart),
        ..BASE
    };
    let actuals = without_offers(restart.open & !BELOW & !mask, restart.offers);
    let actual = sums(actuals).next().expect("lawful offer tape");
    super::run(restart.open, actual, STAGED, tape)
}

fn publishes(log: &Log, tick: Tick) -> bool {
    log.iter()
        .any(|&(t, e)| t == tick && matches!(e, Visible::CertifiedRemoval(_)))
}

fn without_offers(actuals: u8, offers: &[u8]) -> u8 {
    offers.iter().fold(actuals, |h, &offer| h & !(1 << offer))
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
            let totals = without_offers(actuals, offers);
            if totals == 0 {
                continue;
            }
            let log = play(offers);
            if slots == 1 || a != b || !publishes(&log, DEADLINE) {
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
        worlds.iter().map(|(h, log)| (*h, log)),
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
    use Memory::*;
    let (a, known_a) = prefix(OPEN, 1 << 5);
    let (b, known_b) = prefix(OPEN, 1);
    assert_eq!(a, b);
    assert_eq!(a.live, OPEN);
    assert!(!present(a.live, Z));
    assert_eq!(known_a, (1 << 3) | (1 << 4));
    assert_eq!(known_b, known_a | (1 << 5));
    for (removed, before, after) in [(5, known_a, known_a), (0, known_b, known_b & !(1 << 4))] {
        for memory in [Retained, Replay, Current] {
            let worlds = histories(OPEN, removed, OPEN, 1, |offers| {
                run(OPEN, removed, offers, memory, TIMELY)
            });
            let log = run(OPEN, removed, &[4], memory, TIMELY);
            let leak = removed == 5 && matches!(memory, Current);
            assert_eq!(publishes(&log, DEADLINE), removed == 0 || leak);
            assert_eq!(literal_totals(&worlds, &log, RESTART), before);
            assert_eq!(
                literal_totals(&worlds, &log, DEADLINE),
                if leak { 1 << 3 } else { after }
            );
        }
    }
    assert!(!publishes(&run(OPEN, 0, &[4], Hold, TIMELY), DEADLINE));
}

#[test]
fn meter_release_certificate_restart_charges_current_stale_and_late_receipts() {
    let trace = |removed, value, delivery| run(OPEN, removed, &[value], Memory::Retained, delivery);
    let timely = trace(0, 4, TIMELY);
    for (arrival, flight) in [
        TIMELY,
        (DEADLINE, Flight::OtherQuery),
        (DEADLINE, Flight::Stale),
        (DEADLINE, Flight::Partial),
        (DEADLINE + 1, Flight::Complete),
    ] {
        for removed in [0, 5] {
            check_prefixes(&histories(OPEN, removed, OPEN, 2, |offers| {
                run(OPEN, removed, offers, Memory::Retained, (arrival, flight))
            }));
        }
        let log = trace(0, 4, (arrival, flight));
        assert_eq!(
            trace(5, 4, (arrival, flight)),
            trace(5, 3, (arrival, flight))
        );
        let issued = publishes(&log, DEADLINE);
        assert_eq!(
            issued,
            arrival == DEADLINE && matches!(flight, Flight::Complete)
        );
        assert!(log.contains(&(arrival, Visible::ServiceTraffic)));
        assert_eq!(log.len() + usize::from(!issued), timely.len());
    }
}

#[test]
fn meter_release_certificate_restart_one_extra_offer_breaks_the_short_checkpoint() {
    let open = OPEN | (1 << 6);
    assert_eq!(prefix(open, 1 << 5).0, prefix(open, 1 << 6).0);
    for removed in [6, 5] {
        let trace = |offers: &[u8], memory| run(open, removed, offers, memory, TIMELY);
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
        let mut short = save(prefix(open, 1 << removed).1, open, FLOOR, 1);
        assert_eq!(short, Admission::default());
        assert!(short.admit(3, 0));
        assert!(short.admit(5, 0)); // Out of contract: unsafe after 6.
    }
}

// Trace entries are charged frames, including drain. Restart is local.
fn bill(log: &Log, kept_bytes: usize) -> usize {
    log.len() + 3 * kept_bytes
}

#[test]
fn meter_release_certificate_restart_pending_delivery_displaces_archive_proof() {
    use Memory::*;
    let cases = [(5, ABOVE), (0, OPEN & !BELOW)];
    for busy in [false, true] {
        let pending_at = DEADLINE + u8::from(!busy);
        for (removed, possible) in cases {
            let play = |memory, offers: &[u8], at| {
                let restart = Restart {
                    pending_at: Some(at),
                    ..Restart::idle(OPEN, offers, memory)
                };
                run_tape(1 << removed, restart, TIMELY).trace
            };
            for memory in [Retained, Replay, Lookup] {
                let worlds = histories(OPEN, removed, OPEN, 1, |offers| {
                    play(memory, offers, pending_at)
                });
                check_prefixes(&worlds);
                let retained = matches!(memory, Retained);
                for target in sums(OPEN) {
                    let offers = [target];
                    let carry = play(Preannounced(target), &offers, pending_at);
                    let log = play(memory, &offers, pending_at);
                    let safe = (possible & !(1 << target)).count_ones() >= FLOOR;
                    let published = safe && (retained || !busy);
                    let after = if published {
                        possible & !(1 << target)
                    } else {
                        possible
                    };
                    assert_eq!(literal_totals(&worlds, &log, DEADLINE + SLOT), after);
                    assert!(log.contains(&(pending_at, Visible::PendingDelivery)));
                    if !retained {
                        let idle = play(memory, &offers, DEADLINE + 1);
                        assert_eq!(
                            public_prefix(&log, DEADLINE, 0),
                            public_prefix(&idle, DEADLINE, 0)
                        );
                        assert!(log.contains(&(DEADLINE - 1, Visible::ArchiveOrder)));
                        let (first, second) = if busy {
                            (Visible::PendingDelivery, Visible::ArchiveDelivery)
                        } else {
                            (Visible::ArchiveDelivery, Visible::PendingDelivery)
                        };
                        let mut settled =
                            vec![(DEADLINE, Visible::ServiceTraffic), (DEADLINE, first)];
                        if published {
                            settled.push((DEADLINE, Visible::CertifiedRemoval(1 << target)));
                        }
                        settled.push((DEADLINE + 1, second));
                        assert_eq!(&log[public_prefix(&log, DEADLINE, 0).len()..], settled);
                        assert_eq!(bill(&log, 0), bill(&idle, 0) - usize::from(busy && safe));
                        assert_eq!(bill(&carry, 1) - bill(&idle, 0), 1);
                    } else {
                        assert_eq!(carry, log);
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
        let replay = |menu, memory, offers: &[u8], delivery| {
            let restart = Restart {
                menu,
                pending_at: Some(DEADLINE),
                ..Restart::idle(OPEN, offers, memory)
            };
            run_tape(1 << removed, restart, delivery).trace
        };
        let play = |menu, memory, offers: &[u8]| replay(menu, memory, offers, TIMELY);
        let stale = (DEADLINE, Flight::Stale);
        for target in sums(BELOW) {
            let offers = [target];
            let direct = play(BELOW, LowMenu, &offers);
            assert!(publishes(&direct, DEADLINE));
            assert_eq!(direct, play(BELOW, Retained, &offers));
            let denied = replay(BELOW, LowMenu, &offers, stale);
            assert!(!publishes(&denied, DEADLINE));
            assert!(denied.contains(&(DEADLINE, Visible::ServiceTraffic)));
            for cold in [Replay, Lookup] {
                let log = play(BELOW, cold, &offers);
                assert!(!publishes(&log, DEADLINE));
                assert_eq!(log.last(), Some(&(DEADLINE + 1, Visible::ArchiveDelivery)));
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
            let memory = if menu == BELOW { LowMenu } else { Retained };
            let worlds = histories(OPEN, removed, menu, 1, |offers| play(menu, memory, offers));
            let log = play(menu, memory, &[target]);
            assert!(log.contains(&(DEADLINE, Visible::PendingDelivery)));
            assert_eq!(publishes(&log, DEADLINE), target == 0 || removed == 0);
            assert_eq!(literal_totals(&worlds, &log, DEADLINE - 2), possible);
            let on_offer = if menu == 1 << 4 {
                without_target
            } else {
                possible
            };
            assert_eq!(literal_totals(&worlds, &log, DEADLINE - 1), on_offer);
            assert_eq!(literal_totals(&worlds, &log, DEADLINE + 1), after);
            if menu == BELOW | (1 << 4) {
                let denied = replay(menu, Retained, &[target], stale);
                let stale_worlds = histories(OPEN, removed, menu, 1, |offers| {
                    replay(menu, Retained, offers, stale)
                });
                assert!(!publishes(&denied, DEADLINE));
                assert_eq!(literal_totals(&stale_worlds, &denied, DEADLINE), possible);
                if removed == 5 {
                    assert_eq!(denied, log); // The observer cannot see the stale stamp.
                }
            }
            if menu == BELOW | A && removed == 5 {
                let other = play(menu, Retained, &[3]);
                assert_eq!(other, log);
                assert!(worlds.contains(&(1 << 4, other)));
            }
            if menu == 1 << 4 {
                let silence = play(menu, Retained, &[]);
                assert!(!publishes(&silence, DEADLINE));
                for tick in [DEADLINE - 1, DEADLINE + 1] {
                    assert_eq!(literal_totals(&worlds, &silence, tick), menu);
                }
            }
        }
    }
}

#[test]
fn meter_release_certificate_restart_external_removal_invalidates_menu_slack() {
    let possible = ABOVE | (1 << 5);
    let menu = 1 << 4;
    let mut saved = save(possible, menu, FLOOR, 1);
    assert_eq!(saved, Admission::default());
    let revised = possible & !(1 << 5); // A certified deletion outside the menu.
    assert_eq!(possible & menu, revised & menu);
    assert!(saved.admit(4, 0));
    assert!(!save(revised, menu, FLOOR, 1).admit(4, 0));
    assert_eq!(sums(revised).filter(|&actual| actual != 4).count(), 1);
}

#[test]
fn meter_release_certificate_restart_unknown_target_needs_more_than_one_bit() {
    // Each pair shares a legal actual. Offer one of their excluded
    // values to separate them; no binary checkpoint can separate all three.
    for (i, a) in [3, 4, 5].into_iter().enumerate() {
        for b in [3, 4, 5].into_iter().skip(i + 1) {
            let (opening, h) = prefix(OPEN, 1 << a);
            let (other, g) = prefix(OPEN, 1 << b);
            assert_eq!(opening, other);
            assert_ne!(h & g & !(1 << a), 0);
            let play = |removed| run(OPEN, removed, &[a], Memory::Retained, TIMELY);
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
                let (opening, known) = prefix(open, open ^ a);
                assert_eq!(opening, prefix(open, 0).0);
                assert_eq!(known, a);
                for menu in masks.clone() {
                    for s in sums(menu) {
                        let next = a & !(1 << s);
                        let pass = sums(next).count() >= k as usize;
                        for left in 0..n as usize {
                            let mut state = save(a, menu, k, left + 1);
                            assert_eq!(state.admit(s, left), pass);
                            let retained = if pass { next } else { a };
                            assert_eq!(state, save(retained, menu, k, left));
                        }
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
                            save(a, open, k, left) == save(b, open, k, left),
                            left < shortest as usize
                        );
                    }
                }
            }
        }
    }
}
