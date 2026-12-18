use super::*;

fn check(tape: &Tape, policy: Policy) -> Replay {
    let run = replay(tape, policy, true).unwrap();
    assert_eq!(
        run,
        replay(tape, policy, false).unwrap(),
        "restart must preserve transport and tuning decisions"
    );
    assert_eq!(
        run.received,
        tape.streams.each_ref().map(|s| s.bytes.clone())
    );
    let mut seen = [0; STREAMS];
    let mut timely = 0;
    let mut last = 0;
    let mut wire = [0; STREAMS];
    for f in &run.frames {
        assert_eq!(f.start, seen[f.id]);
        assert!(f.issued >= last);
        assert!(f.through > f.start && f.through - f.start <= f.ceiling);
        assert!(f.octets <= f.reserved && f.reserved <= tape.cap);
        // Count literal header and payload escapes separately, including
        // eligible offset bytes. Tuning never receives this future bill.
        let stream = &tape.streams[f.id];
        let cost = (f.start as u16)
            .to_le_bytes()
            .into_iter()
            .chain(stream.bytes[f.start..f.through].iter().copied())
            .map(|b| if b == ESC || b == END { 2 } else { 1 })
            .sum::<usize>()
            + 2;
        assert_eq!(cost, f.octets);
        wire[f.id] += cost;
        for stamp in &stream.stamps[f.start..f.through] {
            assert!(f.issued >= stamp.release);
            timely += usize::from(f.arrived <= stamp.due);
        }
        seen[f.id] = f.through;
        last = f.arrived;
    }
    assert_eq!(wire, run.bill.wire);
    assert_eq!(timely, run.bill.timely);
    assert_eq!(run.bill.timely + run.bill.late, seen.into_iter().sum());
    run
}

#[test]
fn frame_tune_drains_identical_inputs_and_resumes_settled_state() {
    for tape in [
        input::generated(LINK_CAP, false, false),
        input::generated(LINK_CAP, true, false),
        input::generated(TIGHT_CAP, false, true),
    ] {
        for policy in [
            Policy::Fixed(SMALL),
            Policy::Fixed(LARGE),
            Policy::Last,
            TUNED,
        ] {
            check(&tape, policy);
        }
    }
}

#[test]
fn frame_tune_checks_wait_and_expansion_as_separate_causal_inputs() {
    let tape = input::generated(LINK_CAP, false, false);
    let base = check(&tape, TUNED);
    for (off, expected) in [
        (
            Policy::Tuned {
                ratio: false,
                wait: true,
            },
            Reason::Expansion,
        ),
        (
            Policy::Tuned {
                ratio: true,
                wait: false,
            },
            Reason::Wait,
        ),
    ] {
        let other = check(&tape, off);
        let (a, b) = base
            .frames
            .iter()
            .zip(other.frames)
            .find(|(a, b)| a.ceiling != b.ceiling)
            .unwrap();
        assert_eq!(a.issued, b.issued);
        assert_eq!(a.reason, expected);
        assert!(a.ceiling < b.ceiling);
    }
    // Reordering changes no released counts or byte histogram, so it cannot
    // change the first decision. Subsequent bills may change the rule.
    let other = check(&input::generated(LINK_CAP, false, true), TUNED);
    assert_eq!(base.frames[0].ceiling, other.frames[0].ceiling);
    assert_ne!(base.frames[0].octets, other.frames[0].octets);
    let quiet = input::generated(LINK_CAP, true, false);
    assert!(check(&quiet, Policy::Fixed(LARGE)).bill.total() < check(&quiet, TUNED).bill.total());
}

#[test]
fn frame_tune_preserves_bytes_across_deadlines_and_reports_inability() {
    let tape = input::parse("10\n0 1 7 7e7d\n0 10 30 002a\n1 2 30 00\n").unwrap();
    let got = check(&tape, TUNED);
    assert_eq!((got.bill.timely, got.bill.late), (3, 2));
    let tight = input::parse("9\n0 0 10 00\n").unwrap();
    let blocked = replay(&tight, TUNED, true).unwrap();
    let empty = input::parse("9\n").unwrap();
    let empty = replay(&empty, TUNED, true).unwrap();
    assert!(blocked.frames.is_empty());
    assert_eq!((blocked.bill.unavailable, empty.bill.unavailable), (1, 0));
    assert!(input::parse("10\n1 2 5 caf\n").is_err());
    assert!(input::parse("10\n1 2 5 00\n1 1 5 01\n").is_err());
}

#[test]
fn frame_tune_freezes_the_ceiling_before_measured_payloads_arrive() {
    let plain = input::parse("18\n0 0 6 000000").unwrap();
    let escaped = input::parse("18\n0 0 6 7e0000").unwrap();
    let early = input::history(LINK_CAP);
    let late = input::parse("18\n0 0 6 7d4243").unwrap();
    for tape in [&plain, &escaped] {
        for (history, size) in [(&early, SMALL), (&late, LARGE)] {
            let run = trained(tape, history).unwrap();
            let fixed = check(tape, Policy::Fixed(size));
            assert_eq!(run.frames, fixed.frames);
            assert_eq!(run.received, fixed.received);
            let setup = check(history, Policy::Fixed(SMALL)).bill.total()
                + check(history, Policy::Fixed(LARGE)).bill.total();
            assert_eq!(run.bill.total(), fixed.bill.total() + setup);
        }
    }
    assert!(trained(&plain, &input::history(TIGHT_CAP)).is_err());
}
