use super::*;

const IDS: [usize; 3] = [OPENING, FOLLOW[0], FOLLOW[1]];

// A literal counter tape, not the receiver's support equations. Each
// source contributes at most one disagreement no matter how many routes.
fn oracle(meter: &Meter, packets: &[Packet], limit: u8) -> (u16, Decision) {
    let mut totals = 0;
    let (mut high, mut low) = (false, false);
    for outside in 0..=1 {
        for pulse in [0, 2] {
            for tail in 0..=1 {
                let mut counter = [0; NODES + 1];
                for (i, change) in [outside, 7, pulse, 0, tail].into_iter().enumerate() {
                    counter[i + 1] = counter[i] + change;
                }
                let mut wrong = 0u16;
                for packet in packets {
                    let (a, b) = meter.offers[packet.id].span;
                    if counter[b] - counter[a] != packet.total {
                        wrong |= 1 << meter.source[packet.id];
                    }
                }
                if wrong.count_ones() <= 1 {
                    let sum = counter[5] - counter[1];
                    totals |= 1 << sum;
                    high |= sum >= i64::from(limit);
                    low |= sum < i64::from(limit);
                }
            }
        }
    }
    let action = match (high, low) {
        (false, false) => Decision::Inconsistent,
        (true, true) => Decision::Hold,
        (true, false) => Decision::Charge,
        (false, true) => Decision::Waive,
    };
    (totals, action)
}

fn check(meter: &Meter, packets: &[Packet], cells: Cells) {
    let totals = meter.totals(packets);
    assert_ne!(totals & (1 << (7 + cells[2] + cells[4])), 0);
    for limit in [LIMIT, LIMIT + 1] {
        let action = decide(totals, limit);
        assert_eq!((totals, action), oracle(meter, packets, limit));
        if limit == LIMIT && meter.source[OPENING] != meter.source[FOLLOW[1]] {
            assert_eq!(
                action,
                if cells[2] == 2 {
                    Decision::Charge
                } else {
                    Decision::Waive
                }
            );
            assert_eq!(totals.count_ones(), 2);
        }
    }
}

#[test]
fn report_bank_tariff_all_one_source_replacements() {
    for shared in [false, true] {
        let mut meter = Meter::independent();
        if shared {
            meter.source[FOLLOW[1]] = meter.source[OPENING];
        }
        for cells in support() {
            let clean = IDS.map(|id| meter.frame(id, &cells));
            for id in IDS {
                // Equality to a feasible symbol is all that matters. Every
                // other payload at this coordinate behaves like 255.
                let mut frames = clean;
                for first in [0, 2, 7, 8, 9, 10, u8::MAX] {
                    for last in [7, 9, u8::MAX] {
                        for (slot, frame) in frames.iter_mut().enumerate() {
                            if frame[3] == meter.source[id] {
                                frame[6] = if slot == 2 { last } else { first };
                            }
                        }
                        let packets = std::array::from_fn::<_, 3, _>(|i| {
                            meter.admit(IDS[i], DEADLINE, frames[i]).unwrap()
                        });
                        check(&meter, &packets, cells);
                    }
                }
            }
        }
    }
}

#[test]
fn report_bank_tariff_requires_independent_timely_receipts() {
    let cells = [1, 7, 2, 0, 0];
    let mut meter = Meter::independent();
    let id = FOLLOW[1];
    let original = meter.frame(id, &cells);
    for field in 0..6 {
        let mut wrong = original;
        wrong[field] ^= 1;
        assert!(meter.admit(id, DEADLINE, wrong).is_none());
    }
    let (paid, result) = settle(&meter, &cells, Plan::Threshold, Some(OPENING as u8), LIMIT);
    assert_eq!(result, Decision::Charge); // Equality at nine.
    assert_eq!((paid.bytes, paid.fee, paid.drained), (21, 4, DEADLINE));
    let [a, b, c] = paid.packets[..] else {
        panic!("expected three receipts")
    };
    assert_eq!(decide(meter.totals(&[a, b, b]), LIMIT), Decision::Hold);
    assert_eq!(decide(meter.totals(&[a, b, c]), LIMIT + 1), Decision::Hold);
    meter.source[id] = meter.source[OPENING];
    assert_eq!(
        settle(&meter, &cells, Plan::Threshold, Some(OPENING as u8), LIMIT).1,
        Decision::Hold
    );
    meter.source[id] = id as u8;
    meter.offers[id].epoch -= 1;
    assert_eq!(
        settle(&meter, &cells, Plan::Threshold, Some(OPENING as u8), LIMIT).1,
        Decision::Hold
    );
    meter.offers[id].epoch = EPOCH;
    meter.offers[id].arrival += 1;
    let (late, result) = settle(&meter, &cells, Plan::Threshold, Some(OPENING as u8), LIMIT);
    assert_eq!(result, Decision::Hold);
    assert_eq!((late.bytes, late.fee, late.drained), (21, 4, DEADLINE + 1));
}

#[test]
fn report_bank_tariff_prices_the_changed_question() {
    let meter = Meter::independent();
    for cells in support() {
        for bad in meter.source.into_iter().map(Some).chain([None]) {
            for limit in [LIMIT, LIMIT + 1] {
                let (bill, charged) = settle(&meter, &cells, Plan::Exact, bad, limit);
                let (trusted, direct) = settle(&meter, &cells, Plan::Prepay, bad, limit);
                let (keep, stop) = settle(&meter, &cells, Plan::Keep, bad, limit);
                let (partial, action) = settle(&meter, &cells, Plan::Threshold, bad, limit);
                let expected = if 7 + cells[2] + cells[4] >= i64::from(limit) {
                    Decision::Charge
                } else {
                    Decision::Waive
                };
                assert_eq!(
                    (charged, direct, stop),
                    (expected, expected, Decision::Hold)
                );
                assert!(trusted.fee < bill.fee && trusted.bytes < bill.bytes);
                assert!(partial.fee < trusted.fee && partial.bytes < bill.bytes);
                if limit == LIMIT {
                    assert_eq!(action, expected);
                } else if cells[2] == 2 {
                    assert_eq!(action, Decision::Hold);
                    assert!(trusted.fee < partial.fee + HOLD);
                }
                assert!(keep.fee + 1 < trusted.fee);
            }
        }
    }
}
