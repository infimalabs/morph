use super::*;

#[test]
fn meter_aliased_totals_do_not_answer_native_alarm() {
    let alternating = [Some(1), Some(5), Some(1), Some(5)];
    let steady = [Some(3); 4];
    for (epoch, counts) in [alternating, steady, alternating].iter().enumerate() {
        let source = Source {
            epoch: epoch as u16,
            counts,
        };
        for start in [0, 2] {
            let pair = source.address(start, 2);
            let mut coarse = Query::new(pair, 2);
            assert_eq!(coarse.reading, Reading::Absent);
            let packet = source.measure(pair).unwrap();
            assert_eq!(coarse.receive(packet.wire(), 1), Delivery::Accepted);
            assert_eq!(coarse.reading, Reading::Value(6));
            assert_eq!(coarse.issue(), Some(false));
            assert_eq!(fine_from_total(coarse.reading), None);
            for slot in start..start + 2 {
                let address = source.address(slot, 1);
                let mut fine = Query::new(address, 2);
                assert_eq!(fine.reading.alarm(1), None);
                let reply = source.reply(address.encode(), address).unwrap();
                assert_eq!(fine.receive(reply.wire(), 2), Delivery::Accepted);
                let input = counts[usize::from(slot)].unwrap();
                assert_eq!(fine.reading, Reading::Value(i128::from(input)));
                assert_eq!(fine.issue(), Some(input > 4));
            }
        }
    }
}

#[test]
fn meter_receipt_must_match_epoch_slot_scale_and_deadline() {
    let old = Source {
        epoch: 1,
        counts: &[Some(1), Some(5)],
    };
    let current = Source {
        epoch: 2,
        counts: &[Some(0), None],
    };
    let target = current.address(0, 1);
    let wrong_slot = current.address(1, 1);
    let mut query = Query::new(target, 3);
    for (packet, arrival, expected) in [
        (current.measure(wrong_slot).unwrap(), 2, Delivery::WrongSlot),
        (
            current.measure(current.address(0, 2)).unwrap(),
            2,
            Delivery::WrongScale,
        ),
        (old.measure(old.address(0, 1)).unwrap(), 2, Delivery::Stale),
        (current.measure(target).unwrap(), 4, Delivery::Late),
    ] {
        assert_eq!(query.receive(packet.wire(), arrival), expected);
        assert_eq!(query.reading, Reading::Absent);
    }
    assert!(current.reply(wrong_slot.encode(), target).is_none());
    let on_time = current.reply(target.encode(), target).unwrap();
    assert_eq!(query.receive(on_time.wire(), 3), Delivery::Accepted);
    assert_eq!(query.reading, Reading::Value(0));
    assert_eq!(query.issue(), Some(false));

    let mut missing = Query::new(wrong_slot, 3);
    let packet = current.reply(wrong_slot.encode(), wrong_slot).unwrap();
    assert_eq!(missing.receive(packet.wire(), 3), Delivery::Accepted);
    assert_eq!(missing.reading, Reading::Missing);
    assert_eq!(missing.issue(), None);

    let mut already_issued = Query::new(target, 3);
    assert_eq!(already_issued.issue(), None);
    assert_eq!(already_issued.receive(on_time.wire(), 3), Delivery::Late);
    assert_eq!(already_issued.issue(), None);
}

#[test]
fn meter_pair_sum_is_exact_and_does_not_read_past_odd_tail() {
    let counts = [
        Some(i64::MAX),
        Some(i64::MAX),
        Some(i64::MIN),
        Some(i64::MIN),
        Some(3),
    ];
    let source = Source {
        epoch: u16::MAX,
        counts: &counts,
    };
    for (start, truth, alarm) in [(0, i64::MAX, true), (2, i64::MIN, false)] {
        let address = source.address(start, 2);
        let packet = source.measure(address).unwrap();
        let mut query = Query::new(address, 2);
        assert_eq!(packet.wire().len(), WIDE);
        assert_eq!(query.receive(packet.wire(), 2), Delivery::Accepted);
        assert_eq!(query.reading, Reading::Value(i128::from(truth) * 2));
        assert_eq!(query.issue(), Some(alarm));
        assert_eq!(fine_from_total(query.reading), Some(alarm));
    }
    assert!(source.measure(source.address(1, 2)).is_none());
    assert!(source.measure(source.address(4, 2)).is_none());
    let bill = replay(0, &counts);
    assert_eq!((bill.native, bill.totals), (70, 44));
    assert_eq!((bill.requests, bill.replies), (5, 14));
}
