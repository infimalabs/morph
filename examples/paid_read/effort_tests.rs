use super::*;

fn replay(tape: &[u8; N], arm: Arm, labels: Labels) -> (Stream, u64) {
    let quote = Quote::train(PREFIX);
    let mut stream = Stream::new(arm, labels);
    let mut attempts = 0;
    for &event in tape {
        attempts += usize::from(stream.step(&quote, event, false).probe);
        assert!(attempts <= LIMIT);
    }
    assert!(!stream.pending.is_empty());
    let bill = stream.finish(false);
    assert!(stream.phases.iter().all(|s| s.settled == PHASE));
    assert_eq!(attempts, LIMIT - stream.desk.remaining);
    (stream, bill)
}

#[test]
fn effort_silence_cannot_distinguish_quiet_from_a_shift() {
    let quiet = [b'.'; N];
    let (cold, no_cost) = replay(&quiet, Arm::Off, Labels::Audits);
    let (hot, missed) = replay(RETURN, Arm::Off, Labels::Audits);
    assert_eq!(cold.desk, hot.desk);
    assert_eq!(hot.desk.latest, None);
    assert_eq!((no_cost, missed), (0, 8 * MISS));
    assert!(!Quote::train(b"....").buy);
    assert_eq!(replay(&quiet, Arm::Tune, Labels::Audits).1, 6 * FEE);
    let (tuned, bill) = replay(RETURN, Arm::Tune, Labels::Audits);
    // Probe 10 triggers full effort at 11, probe 18 restores the patrol at 19.
    // Only request 9 was missed. Two of the twelve probes fire on 17 and 18.
    assert_eq!(tuned.phases.map(|s| s.probes), [2, 7, 3]);
    assert_eq!(tuned.phases.map(|s| s.switches), [0, 1, 1]);
    assert_eq!(tuned.phases.map(|s| s.last_error), [0, 1, 0]);
    assert_eq!(bill, 12 * FEE + MISS + 2 * SWITCH);
    assert_eq!(
        replay(RETURN, Arm::Prefix, Labels::Audits).1,
        12 * FEE + 4 * MISS
    );
    assert_eq!(
        replay(RETURN, Arm::Patrol, Labels::Audits).1,
        6 * FEE + 6 * MISS
    );

    let shuffled = shuffled();
    assert_eq!(shuffled.iter().filter(|&&e| e == b'+').count(), PHASE);
    let (_, loss) = replay(&shuffled, Arm::Tune, Labels::Audits);
    assert!(loss > missed);
    assert!(loss > replay(&shuffled, Arm::Patrol, Labels::Audits).1);
}

#[test]
fn effort_only_delivered_evidence_can_retune() {
    let quote = Quote::train(PREFIX);
    let mut all = Stream::new(Arm::Tune, Labels::All);
    let mut audits = Stream::new(Arm::Tune, Labels::Audits);
    for event in b"..+." {
        assert_eq!(
            all.step(&quote, *event, false),
            audits.step(&quote, *event, false)
        );
    }
    // Request 4 settles before 3. The stale positive cannot displace 4.
    all.step(&quote, b'.', false);
    assert_eq!(all.desk.latest, Some((4, false)));
    all.step(&quote, b'.', false);
    assert_eq!(all.desk.latest, Some((4, false)));

    let mut a = Stream::new(Arm::Tune, Labels::All);
    let mut b = Stream::new(Arm::Tune, Labels::Audits);
    for event in b"...+" {
        assert_eq!(a.step(&quote, *event, false), b.step(&quote, *event, false));
    }
    // Only the all-label contract sees the positive on uninspected request 4.
    assert!(a.step(&quote, b'.', false).probe);
    assert!(!b.step(&quote, b'.', false).probe);
    assert_eq!(b.desk.latest, Some((2, false)));

    let (late, bill) = replay(&[b'x'; N], Arm::Prefix, Labels::Audits);
    assert_eq!(late.desk.remaining, 0);
    assert_eq!(bill, N as u64 * MISS + LIMIT as u64 * FEE);
    let (young, bill) = replay(&[b'?'; N], Arm::Prefix, Labels::All);
    assert_eq!(young.phases[0].extra, PHASE as u64);
    assert_eq!(bill, LIMIT as u64 * (EXTRA + FEE));
}

#[test]
fn effort_restart_preserves_next_probe_and_drained_score() {
    let quote = Quote::train(PREFIX);
    for labels in [Labels::All, Labels::Audits] {
        let mut uninterrupted = Stream::new(Arm::Tune, labels);
        for (i, &event) in RETURN.iter().enumerate() {
            let mut resumed = uninterrupted.clone();
            resumed.desk.credit = Credit::from_bits(uninterrupted.desk.credit.bits());
            assert_eq!(
                uninterrupted.step(&quote, event, false),
                resumed.step(&quote, event, false)
            );
            for &later in &RETURN[i + 1..] {
                resumed.step(&quote, later, false);
            }
            let bill = resumed.finish(false);
            assert_eq!((resumed, bill), replay(RETURN, Arm::Tune, labels));
        }
    }
}

#[test]
fn effort_duplicate_receipts_do_not_resettle_after_restart() {
    let quote = Quote::train(PREFIX);
    let id = 11; // First full-effort probe; its receipt carries both charges.
    let arrived = 14;
    for labels in [Labels::All, Labels::Audits] {
        let mut stream = Stream::new(Arm::Tune, labels);
        for (index, &event) in RETURN[..arrived].iter().enumerate() {
            let order = stream.step(&quote, event, false);
            if index + 1 == id {
                assert!(order.probe && order.switch);
            }
        }
        let mut ordinary = stream.clone();
        stream.receive(id, arrived, false);
        assert_eq!(stream, ordinary);

        let mut resumed = stream.clone();
        resumed.desk.credit = Credit::from_bits(stream.desk.credit.bits());
        resumed.receive(id, arrived + 1, false);
        assert_eq!(resumed, ordinary);
        for &event in &RETURN[arrived..] {
            assert_eq!(
                resumed.step(&quote, event, false),
                ordinary.step(&quote, event, false)
            );
        }
        assert_eq!(resumed.finish(false), ordinary.finish(false));
        assert_eq!(resumed, ordinary);
    }
}
