use super::*;

const EDIT_TURN: Tick = LAST;
const FRESH_ARRIVAL: Tick = 8;
const EXTRA: u8 = 5;
const OPEN: u8 = SPARSE | 1 << EXTRA;

const fn edit(at: Tick, member: u8) -> Edit {
    Edit {
        at,
        member,
        publication: Publication::Guarded,
    }
}

const fn link(at: Tick, from: u8, removed: u8) -> (Tick, Link) {
    (
        at,
        Link {
            from: Stamp {
                revision: from,
                ..OPENING
            },
            to: Stamp {
                revision: from + 1,
                ..OPENING
            },
            removed,
        },
    )
}

const DELIVERED: (Tick, Link) = link(EDIT_TURN, 0, EXTRA);
const CROSSING: Tape<'static> = Tape {
    edits: &[edit(EDIT_TURN, EXTRA)],
    links: &[DELIVERED],
    ..BASE
};

#[test]
fn meter_release_certificate_bridge_buys_the_interval_before_fresh_service() {
    let tape = CROSSING;
    let fresh = Tape {
        request: 4,
        arrival: FRESH_ARRIVAL,
        ..tape
    };
    let carried = run(OPEN, 3, Arm::Bridge, tape);
    assert_eq!(carried.decision, Decision::Issue);
    assert_eq!(
        carried.trace,
        [
            (0, Visible::First),
            (1, Visible::ServiceRequest(Service::Membership)),
            (4, Visible::Acknowledged(true)),
            (EDIT_TURN, Visible::CertifiedRemoval(EXTRA)),
            (EDIT_TURN, Visible::BridgeTraffic),
            (EDIT_TURN, Visible::ServiceTraffic),
            (LAST, Visible::Second),
            (LAST + 1, Visible::Answer(true)),
        ]
    );
    assert_eq!((carried.messages, carried.private_messages), (8, 3));
    for (arm, delivery, decision, messages, private) in [
        (STAGED, tape, Decision::Hold, 5, 2),
        (DIRECT, tape, Decision::Hold, 5, 2),
        (Arm::Retain, tape, Decision::Issue, 5, 0),
        (DIRECT, fresh, Decision::Hold, 5, 2),
        (Arm::Hold, tape, Decision::Hold, 3, 0),
    ] {
        let log = run(OPEN, 3, arm, delivery);
        assert_eq!(
            (log.decision, log.messages, log.private_messages),
            (decision, messages, private)
        );
        privacy(OPEN, arm, delivery);
    }
    for last in LAST - 1..=FRESH_ARRIVAL + 1 {
        let issued = |arm, schedule| {
            run(OPEN, 3, arm, Tape { last, ..schedule }).decision == Decision::Issue
        };
        assert_eq!(issued(Arm::Bridge, tape), last >= EDIT_TURN);
        assert!(!issued(STAGED, tape));
        for arm in [STAGED, DIRECT] {
            assert_eq!(issued(arm, fresh), last >= FRESH_ARRIVAL);
        }
    }
    let direct = run(
        OPEN,
        3,
        DIRECT,
        Tape {
            last: FRESH_ARRIVAL,
            ..fresh
        },
    );
    assert_eq!(
        (direct.decision, direct.messages, direct.private_messages),
        (Decision::Issue, 7, 2)
    );
}

#[test]
fn meter_release_certificate_bridge_drains_late_and_duplicate_links() {
    let tape = CROSSING;

    let late = [link(EDIT_TURN + 1, 0, EXTRA)];
    let declined = run(
        OPEN,
        3,
        Arm::Bridge,
        Tape {
            links: &late,
            ..tape
        },
    );
    assert_eq!(
        (
            declined.decision,
            declined.messages,
            declined.private_messages
        ),
        (Decision::Hold, 6, 3)
    );
    assert_eq!(
        declined.trace.last(),
        Some(&(EDIT_TURN + 1, Visible::BridgeTraffic))
    );
    let duplicate = [DELIVERED, DELIVERED];
    let repeated = run(
        OPEN,
        3,
        Arm::Bridge,
        Tape {
            links: &duplicate,
            ..tape
        },
    );
    assert_eq!(
        (repeated.decision, repeated.messages),
        (
            Decision::Issue,
            run(OPEN, 3, Arm::Bridge, tape).messages + 1
        )
    );
    assert_eq!(
        repeated
            .trace
            .iter()
            .filter(|(_, event)| *event == Visible::CertifiedRemoval(EXTRA))
            .count(),
        1
    );
    privacy(
        OPEN,
        Arm::Bridge,
        Tape {
            links: &duplicate,
            ..tape
        },
    );
}

#[test]
fn meter_release_certificate_bridge_rejects_gaps_and_unlinked_stamps() {
    let extra = EXTRA + 1;
    let initial = OPEN | 1 << extra;
    let edits = [edit(3, extra), edit(EDIT_TURN, EXTRA)];
    let [first, second] = [link(3, 0, extra), link(EDIT_TURN, 1, EXTRA)];
    let links = [second, first]; // Delivery order does not establish lineage.
    let tape = Tape {
        edits: &edits,
        links: &links,
        ..BASE
    };
    let decision = |tape| run(initial, 3, Arm::Bridge, tape).decision;
    assert_eq!(decision(tape), Decision::Issue);
    for incomplete in [&links[..1], &links[1..], &[]] {
        assert_eq!(
            decision(Tape {
                links: incomplete,
                ..tape
            }),
            Decision::Hold
        );
    }
    for from in [
        Stamp {
            epoch: OPENING.epoch + 1,
            ..first.1.from
        },
        Stamp {
            query: QUERY + 1,
            ..first.1.from
        },
        Stamp {
            cut: Z + 1,
            ..first.1.from
        },
    ] {
        let mismatched = [second, (first.0, Link { from, ..first.1 })];
        assert_eq!(
            run(
                initial,
                3,
                Arm::Bridge,
                Tape {
                    links: &mismatched,
                    ..tape
                }
            )
            .decision,
            Decision::Hold
        );
    }
    for flight in [
        Flight::OtherCut,
        Flight::OtherQuery,
        Flight::OtherEpoch,
        Flight::Partial,
    ] {
        assert_eq!(decision(Tape { flight, ..tape }), Decision::Hold);
    }
    assert_eq!(
        decision(Tape {
            ack: Some(LAST + 1),
            ..tape
        }),
        Decision::Hold
    );
}

#[test]
fn meter_release_certificate_bridge_recomputes_membership_on_literal_deletions() {
    for support in 0..=u8::MAX {
        let booked = Receipt {
            stamp: OPENING,
            value: present(support, Z),
        };
        for x in sums(support) {
            let after_one = support & !(1 << x);
            let first = link(3, 0, x);
            for y in sums(after_one) {
                let after_two = after_one & !(1 << y);
                let last = link(LAST, 1, y);
                for (remaining, links) in
                    [(after_one, &[first][..]), (after_two, &[first, last][..])]
                {
                    let current = links.last().unwrap().1.to;
                    assert_eq!(
                        carries_absence(current, Some(&booked), links, LAST),
                        sums(remaining).all(|sum| sum != Z)
                    );
                    assert_eq!(
                        carries_absence(current, None, links, LAST),
                        sums(support).any(|sum| sum == Z) && sums(remaining).all(|sum| sum != Z)
                    );
                }
            }
        }
    }

    let edits = [edit(EDIT_TURN, Z)];
    let links = [link(EDIT_TURN, 0, Z)];
    let tape = Tape {
        edits: &edits,
        links: &links,
        ..BASE
    };
    for flight in [Flight::Complete, Flight::Absent] {
        let delivered = Tape { flight, ..tape };
        assert_eq!(
            run(DENSE, 3, Arm::Bridge, delivered).decision,
            Decision::Issue
        );
        assert_eq!(run(DENSE, 3, STAGED, delivered).decision, Decision::Hold);
        privacy(DENSE, Arm::Bridge, delivered);
    }
    assert_eq!(
        run(DENSE, 3, Arm::Bridge, Tape { links: &[], ..tape }).decision,
        Decision::Hold
    );
}

// Enumerate hidden edit histories and actual totals; compare recorded public
// events and their silence through a given turn. Deduplicate by total, not
// by how many edit histories produced it.
fn possibilities(open: u8, histories: &[Tape<'_>], trace: &[(Tick, Visible)], by: Tick) -> u8 {
    let seen = &trace[..trace.partition_point(|&(at, _)| at <= by)];
    let mut possible = 0;
    for &history in histories {
        for actual in sums(survivors(open, history)) {
            let candidate = run(open, actual, Arm::Bridge, history);
            let through = candidate.trace.partition_point(|&(at, _)| at <= by);
            if candidate.trace[..through] == *seen {
                possible |= 1 << actual;
            }
        }
    }
    possible
}

#[test]
fn meter_release_certificate_bridge_gates_the_announcement_itself() {
    let last = LAST + 1;
    let first = edit(EDIT_TURN, EXTRA);
    let edits = [3, 4].map(|member| [first, edit(last, member)]);
    let links = [3, 4].map(|member| [link(EDIT_TURN, 0, EXTRA), link(last, 1, member)]);
    let history = |i: usize| Tape {
        last,
        edits: &edits[i],
        links: &links[i],
        ..BASE
    };
    let guarded = [history(0), history(1)];
    let [other, actual] = [
        run(OPEN, 4, Arm::Bridge, guarded[0]),
        run(OPEN, 3, Arm::Bridge, guarded[1]),
    ];
    assert_eq!(other.trace, actual.trace); // Same refusal timing, even with private link traffic.
    assert_eq!(actual.decision, Decision::Hold); // Proven absence, but only one upper total remains.
    assert!(
        !actual
            .trace
            .iter()
            .any(|(_, e)| *e == Visible::CertifiedRemoval(4))
    );
    assert_eq!(possibilities(OPEN, &guarded, &actual.trace, last), ABOVE);

    let published = edits.map(|[first, mut next]| {
        next.publication = Publication::Unchecked;
        [first, next]
    });
    let unchecked = [0, 1].map(|i| Tape {
        edits: &published[i],
        ..guarded[i]
    });
    let leaked = run(OPEN, 3, Arm::Bridge, unchecked[1]);
    assert_eq!(leaked.decision, Decision::Hold);
    assert_eq!(
        possibilities(OPEN, &unchecked, &leaked.trace, last - 1),
        ABOVE
    );
    assert_eq!(possibilities(OPEN, &unchecked, &leaked.trace, last), 1 << 3);
    assert_eq!(
        possibilities(OPEN, &unchecked, &leaked.trace, last + 1),
        1 << 3
    );
}
