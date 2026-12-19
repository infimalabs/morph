use super::*;

#[test]
fn alarm_deadline_counts_stuffing_and_the_last_reservation() {
    let (rows, bulk) = generated();
    let [left, right] = [&rows[..BLOCK], &rows[BLOCK..]];
    assert_eq!((referee(left), referee(right), referee(&rows)), (0, 0, 6));
    for kind in [Format::Summary, Format::Raw] {
        let (window, wire) = produce(&rows, kind).unwrap();
        let run = |rate, file: &[u8]| deliver(window, &wire, file, rate, DEADLINE).unwrap();
        let slow = run(64, &bulk);
        let fast = run(512, &bulk);
        assert_eq!(slow.score, referee(&rows));
        assert_eq!(fast.spent, slow.spent);
        assert_eq!((fast.tick, fast.current(DEADLINE)), (1, Some(true)));
        match kind {
            Format::Summary => {
                assert_eq!(slow.current(DEADLINE), Some(true));
                assert_eq!((slow.backlog, slow.after_deadline), ([0, 0], 0));
            }
            Format::Raw => {
                assert_eq!(slow.current(DEADLINE), None);
                assert!(slow.backlog[0] > 0 && slow.after_deadline > 0 && slow.drain > DEADLINE);
            }
        }
        let plain = run(64, &[0; 64]);
        let stuffed = run(64, &[super::super::ESC; 64]);
        assert_eq!(stuffed.spent[1], plain.spent[1] + 64);
        assert_eq!(stuffed.score, plain.score);
    }
}

#[test]
fn alarm_resume_keeps_the_acknowledged_prefix_and_the_unspent_budget() {
    let (rows, bulk) = generated();
    for kind in [Format::Summary, Format::Raw] {
        let (window, bytes) = produce(&rows, kind).unwrap();
        let mut tx = Sender::new([&bytes, &bulk], CHUNK, 0, true).unwrap();
        let mut rx = Receiver::default();
        let mut wire = Vec::new();
        tx.remaining = tx.bound - 1;
        assert!(tx.send(&mut wire).is_err());
        assert!(wire.is_empty());
        tx.remaining += 1;
        assert_eq!(tx.send(&mut wire).unwrap(), Some(0));
        let first = rx.receive(&mut wire.as_slice()).unwrap();
        assert!(tx.confirm(first));
        assert!(rx.receive(&mut wire.as_slice()).is_err());
        assert!(window.score(&rx.0[0]).is_err());
        // Restart at this acknowledged boundary, without reissuing offset 0.
        let (mut resumed, mut restored) = (tx, rx);
        let mut spent = wire.len();
        let mut tick = 1;
        while resumed.confirmed != [bytes.len(), bulk.len()] {
            if resumed.remaining < resumed.bound {
                resumed.remaining += resumed.bound;
                tick += 1;
            }
            wire.clear();
            resumed.send(&mut wire).unwrap();
            spent += wire.len();
            let mut cut = &wire[..wire.len() - 1];
            assert!(restored.receive(&mut cut).is_err());
            if resumed.confirmed[0] < bytes.len() {
                assert!(window.score(&restored.0[0]).is_err());
            }
            assert!(!resumed.confirm(first));
            let ack = restored.receive(&mut wire.as_slice()).unwrap();
            assert!(resumed.confirm(ack));
            if ack.id == 0 && ack.through == bytes.len() {
                assert_eq!(window.score(&restored.0[0]).unwrap(), referee(&rows));
                let exact = deliver(window, &bytes, &bulk, resumed.bound, tick).unwrap();
                assert_eq!(
                    (exact.tick, exact.current(tick), exact.current(tick - 1)),
                    (tick, Some(true), None)
                );
                assert!(
                    window
                        .score(&[bytes.as_slice(), bytes.as_slice()].concat())
                        .is_err()
                );
            }
        }
        assert_eq!(spent + resumed.remaining, tick * resumed.bound);
        assert_eq!(restored.0[1], bulk);
    }
}
