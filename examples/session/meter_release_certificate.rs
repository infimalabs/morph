//! A fixed two-cut tape. Private service messages are charged but only their metadata is public.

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
    revision: u8,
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
    Hold,
}

#[derive(Clone, Copy)]
enum Flight {
    Complete,
    Partial,
    Absent,
    OtherCut,
    OtherQuery,
}

#[derive(Clone, Copy)]
struct Tape {
    ack: Option<Tick>,
    request: Tick,
    arrival: Tick,
    flight: Flight,
    remove: Option<(Tick, u8)>,
}

const BASE: Tape = Tape {
    ack: Some(4),
    request: 1,
    arrival: LAST,
    flight: Flight::Complete,
    remove: None,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Visible {
    First,
    ServiceRequest(Service),
    ServiceTraffic,
    CertifiedRemoval(u8),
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

#[derive(Debug)]
struct Run {
    trace: Vec<(Tick, Visible)>,
    decision: Decision,
    messages: usize,
    private_messages: usize,
}

fn present(support: u8, sum: u8) -> bool {
    support & (1 << sum) != 0
}

fn run(initial: u8, actual: u8, arm: Arm, tape: Tape) -> Run {
    let mut trace = vec![(0, Visible::First)];
    let mut support = initial;
    let mut stamp = Stamp {
        cut: Z,
        query: QUERY,
        revision: 0,
    };
    let mut member = matches!(arm, Arm::Retain).then(|| present(initial, Z));
    let mut frozen = None;
    let mut received = None;
    let mut public = None;
    let private_high = actual >= Z;
    let mut decision = Decision::Hold;
    let mut private_messages = 0;
    let mut answer = None;
    let drain = (LAST + 1).max(tape.ack.unwrap_or(0)).max(tape.arrival);
    for tick in 1..=drain {
        if let Some((at, removed)) = tape.remove.filter(|&(at, _)| at == tick) {
            support &= !(1 << removed);
            stamp.revision += 1;
            if removed == Z {
                member = member.map(|_| false);
            }
            trace.push((at, Visible::CertifiedRemoval(removed)));
        }
        if let Arm::Read(service) = arm {
            if tick == tape.request {
                // Prebook regardless of the unreleased first result.
                trace.push((tick, Visible::ServiceRequest(service)));
                private_messages += 1;
            }
            if tick == tape.request + 1 {
                let expected = match tape.flight {
                    Flight::OtherCut => Stamp {
                        cut: Z + 1,
                        ..stamp
                    },
                    Flight::OtherQuery => Stamp {
                        query: QUERY + 1,
                        ..stamp
                    },
                    _ => stamp,
                };
                let value = match service {
                    Service::Membership => present(support, Z),
                    Service::HighAdmission => super::safe(super::splits(support, Z)[1], [], Z + 1),
                };
                frozen = Some(Receipt {
                    stamp: expected,
                    value,
                });
            }
            if tick == tape.arrival && !matches!(tape.flight, Flight::Absent) {
                trace.push((tick, Visible::ServiceTraffic));
                private_messages += 1;
                if !matches!(tape.flight, Flight::Partial) {
                    received = frozen.take();
                }
            }
        }
        if tape.ack == Some(tick) {
            public = Some(private_high);
            trace.push((tick, Visible::Acknowledged(private_high)));
        }
        if tick == LAST {
            let allowed = match arm {
                Arm::Retain => member == Some(false),
                Arm::Read(service) => received.as_ref().is_some_and(|r| {
                    r.stamp == stamp && r.value == (service == Service::HighAdmission)
                }),
                Arm::Hold => false,
            };
            decision = match public {
                Some(false) => Decision::PublicNo,
                Some(true) if allowed => Decision::Issue,
                _ => Decision::Hold,
            };
            if decision == Decision::Issue {
                trace.push((tick, Visible::Second));
                answer = Some(actual > Z);
            }
        }
        if tick == LAST + 1
            && let Some(value) = answer
        {
            trace.push((tick, Visible::Answer(value)));
        }
    }
    Run {
        messages: trace.len(),
        private_messages,
        trace,
        decision,
    }
}

fn sums(set: u8) -> impl DoubleEndedIterator<Item = u8> {
    (0..u8::BITS as u8).filter(move |&sum| present(set, sum))
}

// Referee: compare actual two-answer words for each sum in the acknowledged
// branch, without using a membership predicate or the replay's partitioner.
fn literal_allows(set: u8, first: bool) -> bool {
    let branch = || sums(set).filter(|&s| (s >= Z) == first);
    branch().next().is_some()
        && branch().all(|s| branch().any(|other| s != other && (s > Z) == (other > Z)))
}

fn privacy(initial: u8, arm: Arm, tape: Tape) {
    let survivors = tape
        .remove
        .map_or(initial, |(_, removed)| initial & !(1 << removed));
    let logs: Vec<_> = sums(survivors)
        .map(|actual| run(initial, actual, arm, tape))
        .collect();
    // Compare every public prefix, including the absence of scheduled traffic.
    // The same certified removal and private service schedule apply to all runs.
    let drain = logs
        .iter()
        .filter_map(|log| log.trace.last())
        .map(|&(tick, _)| tick)
        .max()
        .unwrap();
    for log in &logs {
        for tick in 0..=drain {
            let before = |r: &Run| r.trace.partition_point(|&(at, _)| at < tick);
            let through = |r: &Run| r.trace.partition_point(|&(at, _)| at <= tick);
            for count in 0..=through(log) - before(log) {
                let prefix = |r: &Run| (before(r) + count).min(through(r));
                let seen = &log.trace[..prefix(log)];
                assert!(
                    logs.iter()
                        .filter(|r| r.trace[..prefix(r)] == *seen)
                        .count()
                        >= 2
                );
            }
        }
        let before_ack = |&(tick, _): &(Tick, Visible)| tape.ack.is_none_or(|ack| tick < ack);
        assert!(
            logs[0]
                .trace
                .iter()
                .take_while(|e| before_ack(e))
                .eq(log.trace.iter().take_while(|e| before_ack(e)))
        );
    }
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
    let revised = Tape {
        remove: Some((3, 5)),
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
        assert_eq!(run(SPARSE, 3, arm, now).messages, 6);
        assert_eq!(run(SPARSE, 3, arm, now).decision, Decision::Issue);
        let declined = run(SPARSE, 3, arm, late);
        assert_eq!(
            (
                declined.decision,
                declined.messages,
                declined.private_messages
            ),
            (Decision::Hold, 4, 2)
        );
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
