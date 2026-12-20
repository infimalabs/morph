use super::*;
use Command::{A, B};
use Phase::{P, Q};
use wire::{Y, Z};

#[test]
fn clock_repair_all_openings_resume_the_literal_suffix() {
    for phase in [P, Q] {
        let prefix = if phase == P { "BAAB" } else { "ABAB" };
        for x in 0..4 {
            for y in 0..4 {
                for z in 0..4 {
                    let row = format!("3 8 {phase:?} {x} {y} {z} 4 6 ok@6 {prefix}");
                    let cases = tape::parse(&row).unwrap();
                    let case = &cases[0];
                    let expected = literal(case);
                    for policy in [Policy::Repair, Policy::Ready, Policy::Raw] {
                        assert_eq!(replay(case, policy).trace, expected);
                    }
                    let held = replay(case, Policy::Hold).trace;
                    assert_eq!(
                        held,
                        Trace {
                            held: Some(case.commands[0]),
                            ..Trace::default()
                        }
                    );
                }
            }
        }
    }
}

#[test]
fn clock_repair_old_wire_collision_splits_the_next_legal_trace() {
    for (phase, a, b, commands, changed, fields, missing) in [
        (P, [0, 0, 0], [0, 0, 1], "BA", vec![(Q, 0), (P, 2)], Z, Z),
        (Q, [0, 0, 0], [0, 1, 0], "A", vec![(P, 2)], Y | Z, Y),
    ] {
        let stamp = [7, 2];
        assert_eq!(
            wire::checkpoint(stamp, phase, a, Format::Old),
            wire::checkpoint(stamp, phase, b, Format::Old)
        );
        let t = wire::ticket(stamp, 1, phase);
        assert_eq!(
            Source::seal(stamp, phase, b).serve(t, true),
            [7, 2, 1, fields, missing]
        );
        let [x, y, z] = b;
        let row = format!("7 2 {phase:?} {x} {y} {z} 1 2 ok@2 {commands}");
        let cases = tape::parse(&row).unwrap();
        assert_eq!(replay(&cases[0], Policy::Repair).trace.reads, changed);
    }
}

#[test]
fn clock_repair_pins_delivery_failures_without_mutating_the_trace() {
    let cases = tape::parse(tape::GENERATED).unwrap();
    let bills: Vec<_> = cases
        .iter()
        .map(|case| replay(case, Policy::Repair))
        .collect();
    assert_eq!(
        bills[0].arrivals,
        [(5, Receipt::Accepted), (5, Receipt::Duplicate)]
    );
    assert_eq!(bills[0].trace.reads.len(), 4);
    assert_eq!(
        bills[2].arrivals,
        [
            (4, Receipt::Stale),
            (5, Receipt::WrongCheckpoint),
            (5, Receipt::WrongField),
            (5, Receipt::WrongRequest),
            (6, Receipt::Accepted),
            (7, Receipt::Late),
        ]
    );
    assert_eq!(bills[2].trace, literal(&cases[2]));
    for (i, receipt) in [
        (3, None),
        (4, Some((7, Receipt::Late))),
        (6, Some((5, Receipt::Refused))),
        (7, Some((5, Receipt::Empty))),
        (8, Some((5, Receipt::Stale))),
    ] {
        let bill = &bills[i];
        assert_eq!(bill.arrivals, receipt.into_iter().collect::<Vec<_>>());
        assert_eq!(bill.trace.held, Some(cases[i].commands[0]));
        assert!(bill.trace.reads.is_empty());
        assert_eq!(bill.trace.end, None);
        assert_eq!(bill.wire_bytes(), if receipt.is_none() { 8 } else { 13 });
    }
    let paid = &bills[0];
    assert_eq!((paid.wire_bytes(), paid.retained), (18, 3));
    let rich = replay(&cases[0], Policy::Ready);
    assert_eq!(rich.trace, paid.trace);
    assert_eq!((rich.wire_bytes(), rich.retained), (4, 0));
    let steady = &bills[5];
    assert_eq!(
        (steady.request, steady.replies, steady.trace.held),
        (0, 0, Some(A))
    );
    assert_eq!(steady.trace.reads, [(Q, 2)]); // B ran, A never became legal
    let held = replay(&cases[5], Policy::Hold);
    assert_eq!((held.trace, held.retained), (literal(&cases[5]), 0));
}

#[test]
fn clock_repair_rejects_an_unbound_source_and_malformed_tape() {
    let source = Source::seal([7, 4], P, [1, 0, 1]);
    for ticket in [[6, 4, 1, Z], [7, 5, 1, Z], [7, 4, 1, Y | Z]] {
        assert_eq!(source.serve(ticket, true)[4], wire::DENIED);
    }
    for row in [
        "",
        "7 3 P 4 0 0 1 2 ok@2 B",
        "7 3 P 0 0 0 - 2 ok@2 B",
        "7 3 P 0 0 0 2 2 ok@1 B",
        "7 3 P 0 0 0 3 2 - B",
        "7 3 P 0 0 0 1 2 - C",
    ] {
        assert!(tape::parse(row).is_err(), "accepted {row}");
    }
    let edited = "# distinct user workload\n11 93 P 3 2 3 2 4 ok@5,ok@4 BAA\n";
    let cases = tape::parse(edited).unwrap();
    let bill = replay(&cases[0], Policy::Repair);
    assert_eq!(bill.arrivals, [(4, Receipt::Accepted), (5, Receipt::Late)]);
    assert_eq!(bill.trace.reads, [(Q, 3), (P, 1), (P, 3)]);
    assert_eq!(cases[0].commands, [B, A, A]);
}

#[test]
fn clock_repair_restricting_then_expanding_requires_new_evidence() {
    use morph::machine::Migration;
    let old = menu::menu(false);
    let expanded = menu::menu(true);
    for (phase, fields) in [(P, Z), (Q, Y | Z)] {
        for x in 0..4 {
            for parities in 0..4 {
                let word = [x, parities & Y, parities >> 1];
                let frame = wire::checkpoint([1, 2], phase, word, Format::Ready);
                let (_, _, full) = wire::open(frame, true).unwrap();
                let (_, _, restricted) = wire::open(frame, false).unwrap();
                let saved = restricted.end().unwrap();
                assert_eq!(
                    saved,
                    Clock {
                        phase,
                        x,
                        parities: parities & !fields
                    }
                );
                assert_eq!(full.end(), Some(Clock { phase, x, parities }));
                let menu::Position::Ready(class) = restricted else {
                    unreachable!()
                };
                let Migration::Split {
                    starts,
                    word: witness,
                } = old.migrate(class, expanded, 32 * 32).unwrap()
                else {
                    panic!("restriction lost parity")
                };
                let [a, b] = starts.map(|i| {
                    assert_eq!(old.classes()[i], class);
                    let mut now = expanded.classes()[i];
                    for &command in &witness {
                        now = expanded.step(now, command).unwrap().unwrap();
                    }
                    *expanded.read(now).unwrap()
                });
                assert_ne!(a, b);
                let old_frame = wire::checkpoint([1, 2], phase, word, Format::Old);
                let (_, _, mut split) = wire::open(old_frame, true).unwrap();
                assert_eq!(split.end(), None);
                let mut pending = Pending {
                    ticket: wire::ticket([1, 2], 3, phase),
                    cutoff: 5,
                    admitted: None,
                };
                assert_eq!(
                    pending.receive(4, [1, 2, 3, fields, 4]),
                    Receipt::WrongField
                );
                assert_eq!(pending.admitted, None);
                let reply = Source::seal([1, 2], phase, word).serve(pending.ticket, true);
                assert_eq!(pending.receive(5, reply), Receipt::Accepted);
                split.accept(pending.admitted.unwrap());
                assert_eq!(split.end(), full.end());
            }
        }
    }
    for (header, value) in [(0, 8), (1, 4), (2, 16), (4, 64), (6, 0)] {
        assert!(wire::open([1, 2, header, value], true).is_none());
    }
}
