//! A fixed two-cut tape. Private service messages are charged but only their metadata is public.

#[path = "meter_release_bridge_tests.rs"]
mod bridge_tests;

#[path = "meter_release_restart_tests.rs"]
mod restart_tests;

const Z: u8 = 2;
const QUERY: u8 = 7;
const LAST: u8 = 5;
const BELOW: u8 = 0b000011;
const ABOVE: u8 = 0b011000;
const SPARSE: u8 = BELOW | ABOVE;
const DENSE: u8 = SPARSE | (1 << Z);

type Tick = u8;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Stamp {
    cut: u8,
    query: u8,
    epoch: u8,
    revision: u8,
}

const OPENING: Stamp = Stamp {
    cut: Z,
    query: QUERY,
    revision: 0,
    epoch: 0,
};

#[derive(Clone, Copy)]
enum Publication {
    Guarded,
    Unchecked,
    Restore,
}

#[derive(Clone, Copy)]
struct Edit {
    at: Tick,
    mask: u8,
    publication: Publication,
}

#[derive(Clone, Copy)]
struct Link {
    from: Stamp,
    to: Stamp,
    removed: u8,
}

fn carries_absence(
    mut at: Stamp,
    booked: Option<&Receipt>,
    links: &[(Tick, Link)],
    deadline: Tick,
) -> bool {
    loop {
        if booked.is_some_and(|r| r.stamp == at && !r.value) {
            return true;
        }
        let Some(link) = links.iter().find_map(|(arrival, link)| {
            (*arrival <= deadline
                && link.to == at
                && link.from.revision.checked_add(1) == Some(at.revision)
                && Stamp {
                    revision: at.revision,
                    ..link.from
                } == at)
                .then_some(link)
        }) else {
            return false;
        };
        if link.removed == Z {
            return true;
        }
        at = link.from;
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Service {
    Membership,
    HighAdmission, // Authorized to answer about the hypothetical high branch.
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Arm {
    Retain,
    Read(Service),
    Bridge,
    Hold,
}

impl Arm {
    fn service(self) -> Option<Service> {
        match self {
            Self::Read(service) => Some(service),
            Self::Bridge => Some(Service::Membership),
            Self::Retain | Self::Hold => None,
        }
    }
}

#[derive(Clone, Copy)]
enum Flight {
    Complete,
    Partial,
    Absent,
    OtherCut,
    OtherQuery,
    OtherEpoch,
    Stale,
}

#[derive(Clone, Copy)]
struct Tape<'a> {
    ack: Option<Tick>,
    request: Tick,
    arrival: Tick,
    flight: Flight,
    last: Tick,
    edits: &'a [Edit],
    links: &'a [(Tick, Link)],
    restart: Option<restart_tests::Restart<'a>>,
}

const BASE: Tape<'static> = Tape {
    ack: Some(4),
    request: 1,
    arrival: LAST,
    flight: Flight::Complete,
    last: LAST,
    edits: &[],
    links: &[],
    restart: None,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Visible {
    First,
    ServiceRequest(Service),
    ServiceTraffic,
    BridgeTraffic,
    CertifiedRemoval(u8),
    Restored(u8),
    OfferTraffic,
    PendingOrder,
    PendingDelivery,
    ArchiveOrder,
    ArchiveDelivery,
    Acknowledged(bool),
    Second,
    Answer(bool),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Decision {
    Issue,
    PublicNo,
    Hold,
}

#[derive(Debug)]
struct Receipt {
    stamp: Stamp,
    value: bool,
}

impl Receipt {
    fn answers(&self, opening: Opening, value: bool) -> bool {
        self.stamp == opening.stamp && self.value == value
    }
}

#[derive(Debug)]
struct Run {
    trace: Log,
    decision: Decision,
    messages: usize,
    opening: Opening,
    private_messages: usize,
}

type Log = Vec<(Tick, Visible)>;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Opening {
    live: u8,
    stamp: Stamp,
}

impl Opening {
    fn edit(&mut self, edit: Edit, known: u8, high: Option<bool>) -> Option<Visible> {
        self.stamp.revision += 1;
        let remaining = known & !edit.mask;
        match edit.publication {
            Publication::Restore => {
                self.live |= edit.mask;
                return Some(Visible::Restored(edit.mask));
            }
            _ => self.live &= !edit.mask,
        }
        (matches!(edit.publication, Publication::Unchecked) || publishable(remaining, high))
            .then_some(Visible::CertifiedRemoval(edit.mask))
    }
}

impl Visible {
    fn possible(self, known: u8) -> u8 {
        match self {
            Self::Acknowledged(true) => known & !BELOW,
            Self::Acknowledged(false) => known & BELOW,
            Self::CertifiedRemoval(mask) => known & !mask,
            _ => known,
        }
    }
}

fn present(support: u8, sum: u8) -> bool {
    support & (1 << sum) != 0
}

fn publishable(remaining: u8, announced: Option<bool>) -> bool {
    super::splits(remaining, Z)
        .into_iter()
        .enumerate()
        .filter(|&(i, _)| announced.is_none_or(|high| i == usize::from(high)))
        .all(|(_, side)| side.count_ones() != 1)
}

#[derive(Default)]
struct ServiceFlight {
    sealed: Option<Receipt>,
    received: Option<Receipt>,
}

impl ServiceFlight {
    fn advance(
        &mut self,
        tick: Tick,
        service: Service,
        tape: Tape<'_>,
        opening: Opening,
    ) -> Option<Visible> {
        if tick == tape.request {
            return Some(Visible::ServiceRequest(service));
        }
        if tick == tape.request + 1 {
            let stamp = opening.stamp;
            let stamp = match tape.flight {
                Flight::OtherCut => Stamp {
                    cut: Z + 1,
                    ..stamp
                },
                Flight::OtherQuery => Stamp {
                    query: QUERY + 1,
                    ..stamp
                },
                Flight::OtherEpoch => Stamp {
                    epoch: stamp.epoch + 1,
                    ..stamp
                },
                Flight::Stale => Stamp {
                    revision: stamp.revision - 1,
                    ..stamp
                },
                _ => stamp,
            };
            let value = match service {
                Service::Membership => present(opening.live, Z),
                Service::HighAdmission => super::safe(super::splits(opening.live, Z)[1], [], Z + 1),
            };
            self.sealed = Some(Receipt { stamp, value });
        }
        if tick == tape.arrival && !matches!(tape.flight, Flight::Absent) {
            if !matches!(tape.flight, Flight::Partial) {
                self.received = self.sealed.take();
            }
            return Some(Visible::ServiceTraffic);
        }
        None
    }
}

fn issue(
    announced: Option<bool>,
    opening: Opening,
    arm: Arm,
    retained: Option<bool>,
    received: Option<&Receipt>,
    tape: Tape<'_>,
) -> Decision {
    match announced {
        Some(false) => return Decision::PublicNo,
        None => return Decision::Hold,
        Some(true) => {}
    }
    // Absence is the admission criterion only while the upper flank
    // can still support two distinct totals.
    let upper = super::splits(opening.live, Z + 1)[1];
    if upper.count_ones() < 2 {
        return Decision::Hold;
    }
    let allowed = match arm {
        Arm::Retain => retained == Some(false),
        Arm::Read(service) => {
            received.is_some_and(|r| r.answers(opening, service == Service::HighAdmission))
        }
        Arm::Bridge => carries_absence(opening.stamp, received, tape.links, tape.last),
        Arm::Hold => false,
    };
    if allowed {
        Decision::Issue
    } else {
        Decision::Hold
    }
}

fn run(initial: u8, actual: u8, arm: Arm, tape: Tape<'_>) -> Run {
    let mut trace = vec![(0, Visible::First)];
    let mut opening = Opening {
        live: initial,
        stamp: OPENING,
    };
    let mut observable = initial;
    let mut member = matches!(arm, Arm::Retain).then(|| present(initial, Z));
    let mut service = ServiceFlight::default();
    let mut archive = restart_tests::Gate::default();
    let mut public = None;
    let mut decision = Decision::Hold;
    let drain = [tape.last + 1, tape.ack.unwrap_or(0), tape.arrival]
        .into_iter()
        .chain(tape.edits.iter().map(|e| e.at))
        .chain(tape.links.iter().map(|&(at, _)| at))
        .chain(tape.restart.map(restart_tests::Restart::drain))
        .max()
        .unwrap();
    for tick in 1..=drain {
        for &edit in tape.edits.iter().filter(|e| e.at == tick) {
            if let Some(event) = opening.edit(edit, observable, public) {
                observable = event.possible(observable);
                trace.push((tick, event));
            }
            member = member.map(|_| present(opening.live, Z));
        }
        if tape.ack == Some(tick) {
            let high = actual >= Z;
            public = Some(high);
            let event = Visible::Acknowledged(high);
            observable = event.possible(observable);
            trace.push((tick, event));
        }
        if arm == Arm::Bridge {
            for _ in tape.links.iter().filter(|&&(at, _)| at == tick) {
                trace.push((tick, Visible::BridgeTraffic));
            }
        }
        if let Some(event) = arm
            .service()
            .and_then(|kind| service.advance(tick, kind, tape, opening))
        {
            trace.push((tick, event));
        }
        if let Some(restart) = tape.restart {
            archive.advance(
                restart,
                tick,
                opening,
                observable,
                public == Some(true)
                    && service
                        .received
                        .as_ref()
                        .is_some_and(|r| r.answers(opening, false)),
                &mut trace,
            );
        } else if tick == tape.last {
            decision = issue(
                public,
                opening,
                arm,
                member,
                service.received.as_ref(),
                tape,
            );
            if decision == Decision::Issue {
                trace.push((tick, Visible::Second));
            }
        }
        if tick == tape.last + 1 && decision == Decision::Issue {
            trace.push((tick, Visible::Answer(actual > Z)));
        }
    }
    Run {
        messages: trace.len(),
        private_messages: trace
            .iter()
            .filter(|&&(_, event)| {
                matches!(
                    event,
                    Visible::ServiceRequest(_)
                        | Visible::ServiceTraffic
                        | Visible::BridgeTraffic
                        | Visible::PendingOrder
                        | Visible::PendingDelivery
                        | Visible::ArchiveOrder
                        | Visible::ArchiveDelivery
                )
            })
            .count(),
        opening,
        trace,
        decision,
    }
}

fn sums(set: u8) -> impl DoubleEndedIterator<Item = u8> {
    (0..u8::BITS as u8).filter(move |&sum| present(set, sum))
}

fn literal_allows(set: u8, first: bool) -> bool {
    let branch = set & if first { !BELOW } else { BELOW };
    super::tests::literal_words(branch.into(), std::iter::once(Z + 1), 2)
}

fn survivors(initial: u8, tape: Tape<'_>) -> u8 {
    tape.edits
        .iter()
        .filter(|edit| !matches!(edit.publication, Publication::Restore))
        .fold(initial, |set, edit| set & !edit.mask)
}

// Ordered events within a turn, then the silence through its close.
fn public_prefix(log: &[(Tick, Visible)], tick: Tick, events: usize) -> &[(Tick, Visible)] {
    let before = log.partition_point(|&(at, _)| at < tick);
    &log[..before
        .saturating_add(events)
        .min(log.partition_point(|&(at, _)| at <= tick))]
}

fn matching_totals<L: AsRef<[(Tick, Visible)]>>(
    worlds: impl IntoIterator<Item = (u8, L)>,
    seen: &[(Tick, Visible)],
    tick: Tick,
    events: usize,
) -> u8 {
    let seen = public_prefix(seen, tick, events);
    worlds
        .into_iter()
        .filter(|(_, log)| public_prefix(log.as_ref(), tick, events) == seen)
        .fold(0, |totals, (actuals, _)| totals | actuals)
}

fn prefix_totals(worlds: &[(u8, Log)]) -> impl Iterator<Item = (u8, u8)> {
    let drain = worlds
        .iter()
        .filter_map(|(_, log)| log.last())
        .map(|(t, _)| *t)
        .max()
        .unwrap();
    worlds.iter().flat_map(move |(actuals, log)| {
        (0..=drain).flat_map(move |tick| {
            let events =
                public_prefix(log, tick, usize::MAX).len() - public_prefix(log, tick, 0).len();
            (0..=events).chain([usize::MAX]).map(move |count| {
                let candidates = worlds.iter().map(|(other, trace)| (*other, trace));
                (*actuals, matching_totals(candidates, log, tick, count))
            })
        })
    })
}

fn privacy(initial: u8, arm: Arm, tape: Tape<'_>) {
    let logs: Vec<_> = sums(survivors(initial, tape))
        .map(|actual| (1 << actual, run(initial, actual, arm, tape).trace))
        .collect();
    let pre_ack_len = |trace: &[(Tick, Visible)]| {
        tape.ack
            .map_or(trace.len(), |ack| public_prefix(trace, ack, 0).len())
    };
    for (_, log) in &logs {
        let first = &logs[0].1;
        assert_eq!(first[..pre_ack_len(first)], log[..pre_ack_len(log)]);
    }
    assert!(prefix_totals(&logs).all(|(_, totals)| totals.count_ones() >= 2));
}

const STAGED: Arm = Arm::Read(Service::Membership);
const DIRECT: Arm = Arm::Read(Service::HighAdmission);

#[test]
fn meter_release_certificate_is_needed_only_on_public_high() {
    let exterior = |set| {
        [
            sums(set).min(),
            sums(set).max(),
            sums(set).nth(1),
            sums(set).nth_back(1),
        ]
    };
    assert_eq!(exterior(SPARSE), exterior(DENSE));
    assert!(literal_allows(SPARSE, true));
    assert!(!literal_allows(DENSE, true));
    for support in [SPARSE, DENSE] {
        assert!(literal_allows(support, false));
        for arm in [Arm::Retain, STAGED, DIRECT, Arm::Hold] {
            privacy(support, arm, BASE);
            assert_eq!(run(support, 1, arm, BASE).decision, Decision::PublicNo);
            let expected = if literal_allows(support, true) && arm != Arm::Hold {
                Decision::Issue
            } else {
                Decision::Hold
            };
            assert_eq!(run(support, 3, arm, BASE).decision, expected);
        }
    }
    for support in 0..=u8::MAX {
        if support & BELOW != BELOW || sums(support).filter(|&sum| sum > Z).count() < 2 {
            continue;
        }
        assert!(literal_allows(support, false));
        assert_eq!(literal_allows(support, true), !present(support, Z));
        let actual = sums(support).find(|&sum| sum > Z).unwrap();
        assert_eq!(
            run(support, actual, STAGED, BASE).decision == Decision::Issue,
            literal_allows(support, true)
        );
    }
}

#[test]
fn meter_release_certificate_cannot_read_a_pending_branch_or_stale_revision() {
    for ack in [Some(LAST + 1), None] {
        let tape = Tape { ack, ..BASE };
        for arm in [Arm::Retain, STAGED, DIRECT, Arm::Hold] {
            privacy(DENSE, arm, tape);
            assert_eq!(run(DENSE, 1, arm, tape).decision, Decision::Hold);
            assert_eq!(run(DENSE, 3, arm, tape).decision, Decision::Hold);
        }
    }
    for flight in [
        Flight::Partial,
        Flight::Absent,
        Flight::OtherCut,
        Flight::OtherQuery,
    ] {
        let tape = Tape { flight, ..BASE };
        for arm in [STAGED, DIRECT] {
            privacy(SPARSE, arm, tape);
            let log = run(SPARSE, 3, arm, tape);
            assert_eq!(log.decision, Decision::Hold);
            assert_eq!(
                log.private_messages,
                if matches!(flight, Flight::Absent) {
                    1
                } else {
                    2
                }
            );
        }
    }
    // Removing an exterior sentinel keeps two on each side, and does not
    // change the value of the bit. It does change the authenticated support.
    let with_extra = SPARSE | 1 << 5;
    let edits = [Edit {
        at: 3,
        mask: 1 << 5,
        publication: Publication::Guarded,
    }];
    let revised = Tape {
        edits: &edits,
        ..BASE
    };
    for arm in [STAGED, DIRECT] {
        privacy(with_extra, arm, revised);
        assert_eq!(run(with_extra, 3, arm, revised).decision, Decision::Hold);
        let resealed = Tape {
            request: 2,
            ..revised
        };
        assert_eq!(run(with_extra, 3, arm, resealed).decision, Decision::Issue);
    }
    assert_eq!(
        run(with_extra, 3, Arm::Retain, revised).decision,
        Decision::Issue
    );
}

#[test]
fn meter_release_certificate_prices_equal_rights_and_drains_unused_traffic() {
    let now = Tape {
        ack: Some(LAST),
        ..BASE
    };
    let late = Tape {
        arrival: LAST + 1,
        ..now
    };
    let after_ack = Tape {
        request: 4,
        arrival: 8,
        ..BASE
    };
    for arm in [STAGED, DIRECT] {
        let timely = run(SPARSE, 3, arm, now);
        assert_eq!((timely.decision, timely.messages), (Decision::Issue, 6));
        let declined = run(SPARSE, 3, arm, late);
        let counts = (declined.messages, declined.private_messages);
        assert_eq!((declined.decision, counts), (Decision::Hold, (4, 2)));
        assert_eq!(
            declined.trace.last(),
            Some(&(LAST + 1, Visible::ServiceTraffic))
        );
        assert_eq!(run(SPARSE, 1, arm, BASE).messages, 4); // Prebook unused on low.
        assert_eq!(run(SPARSE, 3, arm, after_ack).decision, Decision::Hold);
    }
    let retained = run(SPARSE, 3, Arm::Retain, now);
    assert_eq!((retained.decision, retained.messages), (Decision::Issue, 4));
    let held = run(SPARSE, 3, Arm::Hold, now);
    assert_eq!((held.decision, held.messages), (Decision::Hold, 2));
}
