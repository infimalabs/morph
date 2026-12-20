use super::*;
use crate::clock_repair::{Receipt, tape};

#[test]
fn clock_repair_in_flight_matches_all_openings() {
    for phase in [Phase::P, Phase::Q] {
        let (schedule, early) = match phase {
            Phase::P => ("A@4,B@5,A@6,B@7", 2),
            Phase::Q => ("B@4,B@5,A@6,B@7", 2),
        };
        for x in 0..4 {
            for y in 0..4 {
                for z in 0..4 {
                    let row = format!("8 1 {phase:?} {x} {y} {z} 3 4 ok@6 {schedule}");
                    let cases = tape::parse(&row).unwrap();
                    let case = &cases[0];
                    let expected = literal(case).reads;
                    for (arm, bytes) in [(Arm::Moving, 13), (Arm::Ready, 4), (Arm::Raw, 4)] {
                        let result = play(case, arm);
                        assert_eq!(result.bill.trace.reads, expected);
                        assert_eq!(result.bill.wire_bytes(), bytes);
                        assert!(
                            result.slots[..early]
                                .iter()
                                .all(|(_, _, outcome)| matches!(outcome, Outcome::Issued(..)))
                        );
                    }
                    let wait = play(case, Arm::Wait);
                    assert_eq!(wait.bill.wire_bytes(), 13);
                    assert!(wait.bill.trace.reads.is_empty());
                    assert_eq!(wait.slots[0].2, Outcome::Refused);
                    assert_eq!(wait.slots[2].2, Outcome::Blocked);
                    let hold = play(case, Arm::Hold);
                    assert_eq!(hold.bill.wire_bytes(), 4);
                    assert!(hold.bill.trace.reads.is_empty());
                }
            }
        }
    }
}

#[test]
fn clock_repair_in_flight_resumes_odd_prefix_and_keeps_closed_slots() {
    // An old P label knows y=0. B changes phase, and with z=1 it changes y.
    // An exact retry is an explicitly named second slot for that same A.
    let cases = tape::parse(
        "11 93 P 0 0 1 3 4 stale@4,other@5,nonce@5,field@5,ok@6,ok@6,ok@8 B@4,A@5+6,A@7",
    )
    .unwrap();
    let case = &cases[0];
    let source = Source::seal(case.stamp, case.phase, case.word);
    let arm = Arm::Moving;
    let mut report = Report::default();
    let saved = {
        let mut receiver = Saved::start(case, arm, &source, &mut report);
        receiver.advance(5, case, &source, arm, &mut report);
        assert_eq!(
            report.slots,
            [
                (4, 0, Outcome::Issued(Phase::Q, 0)),
                (5, 1, Outcome::Refused)
            ]
        );
        assert_eq!(
            receiver.pending.as_ref().unwrap().ticket,
            [11, 93, 3, wire::Z]
        );
        let clock = receiver.clock;
        assert_eq!(receiver.issue(1, case, arm), Outcome::Refused);
        assert_eq!(receiver.clock, clock);
        assert_eq!(receiver.next, 1);
        assert_eq!(receiver.clock.end(), None);
        receiver
    };
    let mut resumed = saved;
    resumed.advance(6, case, &source, arm, &mut report);
    assert_eq!(report.slots[2], (6, 1, Outcome::Issued(Phase::P, 2)));
    assert_eq!(report.slots.len(), 3);
    resumed.advance(u8::MAX, case, &source, arm, &mut report);
    assert_eq!(report.bill.trace.reads, literal(case).reads);
    assert_eq!(
        report.bill.arrivals,
        [
            (4, Receipt::Stale),
            (5, Receipt::WrongCheckpoint),
            (5, Receipt::WrongRequest),
            (5, Receipt::WrongField),
            (6, Receipt::Accepted),
            (6, Receipt::Duplicate),
            (8, Receipt::Late),
        ]
    );
    assert_eq!(report.bill.wire_bytes(), 43);
    assert_eq!(resumed.clock.end(), literal(case).end);
    assert_eq!(report, play(case, arm));

    // Resetting the checkpoint identity is not a retry of its old request.
    let reset = Source::seal([12, 93], Phase::P, case.word);
    let mut report = Report::default();
    let mut receiver = Saved::start(case, arm, &reset, &mut report);
    receiver.advance(u8::MAX, case, &reset, arm, &mut report);
    assert_eq!(report.bill.trace.reads, [(Phase::Q, 0)]);
    assert!(report.bill.arrivals.contains(&(6, Receipt::Refused)));
}

#[test]
fn clock_repair_in_flight_prices_and_refuses_at_the_issue_boundary() {
    let cases = tape::parse(GENERATED).unwrap();
    let q = &cases[0];
    let moving = play(q, Arm::Moving);
    let wait = play(q, Arm::Wait);
    assert_eq!(moving.cost(q), (13, 3, 0));
    assert_eq!(wait.cost(q), (13, 0, 15));
    assert_eq!(play(q, Arm::Ready).cost(q), (4, 3, 0));
    assert_eq!(play(q, Arm::Raw).cost(q), (4, 3, 0));
    assert_eq!(play(q, Arm::Hold).cost(q), (4, 0, 15));
    for (case, receipt, bytes) in [
        (&cases[2], Some((7, Receipt::Late)), 13),
        (&cases[3], None, 8),
    ] {
        let result = play(case, Arm::Moving);
        assert_eq!(result.slots[2], (6, 2, Outcome::Refused));
        assert_eq!(
            result.bill.arrivals,
            receipt.into_iter().collect::<Vec<_>>()
        );
        assert_eq!(result.bill.wire_bytes(), bytes);
        assert_eq!(result.bill.trace.reads, literal(case).reads[..2]);
    }
    let no_early = &cases[4];
    assert_eq!(play(no_early, Arm::Moving), play(no_early, Arm::Wait));
    assert_eq!(
        play(no_early, Arm::Ready).slots[1],
        (5, 0, Outcome::UnusedRetry)
    );
    for bad in ["B@5", "B@4,A@4", "B@4+3", "B@4,A", "B@4+", "B@4,A@256"] {
        assert!(
            tape::parse(&format!("8 1 Q 0 1 1 3 4 ok@6 {bad}")).is_err(),
            "accepted {bad}"
        );
    }
}
