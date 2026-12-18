use super::*;

// Literal receiver expectations; not derived from the encoder's frame size.
const BUNDLE_END: usize = 24;
const STAGED_PAIR_END: usize = 20;
const STAGED_END: usize = 30;
const HOLD_PRICE: u32 = 25;

fn literal(tape: &Tape, shared: bool, count: usize) -> Decision {
    let mut matches = [false; 2];
    for pulse in [0, 2] {
        let mut counter = [0; NODES + 1];
        for (i, increment) in [0, 7, pulse, 0, 0].into_iter().enumerate() {
            counter[i + 1] = counter[i] + increment;
        }
        let wrong = tape.reports[..count]
            .iter()
            .zip([0, usize::from(!shared), 2])
            .fold(0_u8, |mask, (frame, source)| {
                if frame[6] != counter[3] - counter[2] {
                    mask | (1 << source)
                } else {
                    mask
                }
            });
        if wrong.count_ones() <= 1 {
            matches[usize::from(counter[5] - counter[1] >= 9)] = true;
        }
    }
    match matches {
        [true, false] => Decision::Waive,
        [false, true] => Decision::Charge,
        [true, true] => Decision::Hold,
        [false, false] => Decision::Inconsistent,
    }
}

fn expected(
    tape: &Tape,
    shared: bool,
    cutoff: usize,
    outage: Option<usize>,
    schedule: Schedule,
) -> (Decision, usize, usize, usize) {
    let wire_cap = outage.unwrap_or(usize::MAX);
    if matches!(schedule, Schedule::Bundle) {
        // 2 header + payloads at offsets 2..23 + seal at offset 23.
        let published = if cutoff.min(wire_cap) >= BUNDLE_END {
            3
        } else {
            0
        };
        return (
            literal(tape, shared, published),
            published,
            3,
            BUNDLE_END.min(wire_cap),
        );
    }
    let publications: &[(usize, usize)] = if matches!(schedule, Schedule::Staged) {
        &[(10, 1), (STAGED_PAIR_END, 1), (STAGED_END, 1)]
    } else {
        &[(17, 2), (27, 1)]
    };
    let (mut count, mut bytes) = (0, 0);
    for &(end, batch) in publications {
        if end > cutoff {
            break;
        }
        if end > wire_cap {
            return (Decision::Hold, count, count + batch, wire_cap);
        }
        count += batch;
        bytes = end;
        let action = literal(tape, shared, count);
        if action != Decision::Hold {
            return (action, count, count, end);
        }
    }
    (Decision::Hold, count, count, bytes)
}

#[test]
fn checks_every_byte_cutoff_against_literal_source_worlds() {
    for shared in [false, true] {
        let meter = fixture(shared);
        for pulse in [0, 2] {
            let mut tape = tape(&meter, pulse);
            let clean = tape.reports;
            for bad in 0..=2 {
                for first in [0, 2, u8::MAX] {
                    for second in [0, 2, u8::MAX] {
                        tape.reports = clean;
                        for (i, frame) in tape.reports.iter_mut().enumerate() {
                            if frame[3] == bad {
                                frame[6] = if i == 1 { second } else { first };
                            }
                        }
                        for cutoff in 0..=STAGED_END {
                            for outage in [None, Some(cutoff), Some(cutoff.saturating_sub(1))] {
                                for schedule in
                                    [Schedule::Staged, Schedule::PairThenOne, Schedule::Bundle]
                                {
                                    let got = run(&meter, &tape, schedule, cutoff, outage);
                                    let wants = expected(&tape, shared, cutoff, outage, schedule);
                                    assert_eq!(
                                        (
                                            got.action,
                                            got.admitted,
                                            got.stream.attempts,
                                            got.stream.wire.len()
                                        ),
                                        wants
                                    );
                                    assert_eq!(got.stream.fee, 2 * got.stream.attempts as u32);
                                    if got.action != Decision::Hold {
                                        assert_eq!(
                                            got.action,
                                            if pulse == 0 {
                                                Decision::Waive
                                            } else {
                                                Decision::Charge
                                            }
                                        );
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

#[test]
fn frame_boundaries_change_the_cheapest_admitted_action() {
    let meter = fixture(false);
    let mut tape = tape(&meter, 2);
    let early = run(&meter, &tape, Schedule::Staged, STAGED_PAIR_END, None);
    let bundle = run(&meter, &tape, Schedule::Bundle, STAGED_PAIR_END, None);
    assert_eq!(
        (
            early.action,
            early.settled,
            early.admitted,
            early.total(HOLD_PRICE)
        ),
        (Decision::Charge, STAGED_PAIR_END, 2, 24)
    );
    assert_eq!(
        (bundle.action, bundle.admitted, bundle.stream.wire.len()),
        (Decision::Hold, 0, BUNDLE_END)
    );
    let pair = run(&meter, &tape, Schedule::PairThenOne, 17, None);
    assert_eq!(
        (pair.action, pair.settled, pair.total(HOLD_PRICE)),
        (Decision::Charge, 17, 21)
    );
    let trusted = run(&meter, &tape, Schedule::Trusted, STAGED_PAIR_END, None);
    assert_eq!(
        (trusted.action, trusted.settled, trusted.total(HOLD_PRICE)),
        (Decision::Charge, 10, 18)
    );
    tape.trusted = None;
    assert_eq!(
        run(&meter, &tape, Schedule::Trusted, STAGED_PAIR_END, None).action,
        Decision::Hold
    );
    let hold = run(&meter, &tape, Schedule::Hold, STAGED_PAIR_END, None);
    assert_eq!((hold.total(1), hold.stream.wire.len()), (1, 0));

    tape.reports[0][6] = 0;
    let late = run(&meter, &tape, Schedule::Staged, BUNDLE_END, None);
    let bundle = run(&meter, &tape, Schedule::Bundle, BUNDLE_END, None);
    assert_eq!((late.action, late.stream.attempts), (Decision::Hold, 2));
    assert_eq!(
        (bundle.action, bundle.settled, bundle.total(HOLD_PRICE)),
        (Decision::Charge, BUNDLE_END, 30)
    );
    let all = run(&meter, &tape, Schedule::Staged, STAGED_END, None);
    assert_eq!(
        (all.action, all.settled, all.total(HOLD_PRICE)),
        (Decision::Charge, STAGED_END, 36)
    );
    let pair = run(&meter, &tape, Schedule::PairThenOne, STAGED_END, None);
    assert_eq!(
        (pair.action, pair.settled, pair.total(HOLD_PRICE)),
        (Decision::Charge, 27, 33)
    );
    let pair_late = run(&meter, &tape, Schedule::PairThenOne, BUNDLE_END, None);
    assert_eq!(
        (pair_late.action, pair_late.stream.attempts),
        (Decision::Hold, 2)
    );
    let lost = run(&meter, &tape, Schedule::Staged, STAGED_END, Some(23));
    assert_eq!(
        (
            lost.action,
            lost.admitted,
            lost.stream.attempts,
            lost.stream.wire.len(),
            lost.settled,
            lost.total(HOLD_PRICE)
        ),
        (Decision::Hold, 2, 3, 23, STAGED_END, 54)
    );
    for (format, attempts) in [
        (Schedule::Staged, 1),
        (Schedule::PairThenOne, 2),
        (Schedule::Bundle, 3),
    ] {
        let lost = run(&meter, &tape, format, STAGED_END, Some(9));
        assert_eq!(
            (
                lost.action,
                lost.admitted,
                lost.stream.attempts,
                lost.stream.wire.len()
            ),
            (Decision::Hold, 0, attempts, 9)
        );
    }
}

#[test]
fn copied_receipts_and_unsealed_payloads_do_not_certify() {
    let meter = fixture(true);
    let mut tape = tape(&meter, 2);
    tape.reports[0][6] = 0;
    tape.reports[1][6] = 0;
    let copied = run(&meter, &tape, Schedule::Staged, STAGED_PAIR_END, None);
    assert_eq!((copied.action, copied.admitted), (Decision::Hold, 2));
    let all = run(&meter, &tape, Schedule::Bundle, BUNDLE_END, None);
    assert_eq!((all.action, all.admitted), (Decision::Hold, 3));

    let mut stream = Stream::new(BUNDLE_END, None);
    let mut seen = Vec::new();
    let frame = stream.fetch(&meter, 0, &tape.reports);
    for without_seal in 0..BUNDLE_END {
        assert_eq!(
            receive(&meter, &frame[..without_seal], 0, 3, 0, BUNDLE_END, |p| {
                seen.push(p)
            }),
            0
        );
    }
    assert_eq!(
        receive(&meter, frame, 0, 3, 0, BUNDLE_END, |p| seen.push(p)),
        3
    );
    assert_eq!(
        seen.iter().map(|p| p.arrival).collect::<Vec<_>>(),
        [ISSUE + BUNDLE_END as u8; 3]
    );
}
