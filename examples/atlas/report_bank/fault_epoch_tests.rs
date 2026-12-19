use super::*;

fn history_join(old: &[Frame], calibrated: Option<u8>, maximum_faults: u32) -> u16 {
    let mut totals = 0;
    // Rebuild the cumulative meter from literal increments, then try each
    // possible world with each fixed set of faulty sources across both windows.
    for pulse in 0..=1 {
        let mut counter = [0; 4];
        for (i, increment) in [0, pulse, 0].into_iter().enumerate() {
            counter[i + 1] = counter[i] + increment;
        }
        for faults in 0_u8..8 {
            let wrong_old = old.iter().enumerate().any(|(source, frame)| {
                faults & (1 << source) == 0 && frame[6] != counter[2] - counter[0]
            });
            let wrong_check =
                faults & 1 == 0 && calibrated.is_some_and(|value| value != counter[3] - counter[2]);
            if faults.count_ones() <= maximum_faults && !wrong_old && !wrong_check {
                totals |= 1 << (counter[2] - counter[0]);
            }
        }
    }
    totals
}

#[test]
fn matches_literal_truth_and_fault_histories() {
    let meter = fixture();
    for pulse in 0..=1 {
        let cells = cells(pulse);
        let clean = std::array::from_fn::<_, 3, _>(|i| meter.frame(i, &cells));
        // Even a quiet authorized supplier can be faulty without disagreeing.
        let sealed = Evidence::seal(&meter, &clean[..EXTRA]);
        assert_eq!(sealed.0, 0b0101_0101 << pulse);
        for failed in [None, Some(0), Some(1), Some(2)] {
            for replacement in [0, 1, u8::MAX] {
                let mut frames = clean;
                if let Some(i) = failed {
                    frames[i][6] = replacement;
                }
                for length in [2, 3] {
                    let old = &frames[..length];
                    let before = Evidence::seal(&meter, old);
                    assert_eq!(before.totals(), history_join(old, None, 1));
                    assert_ne!(before.totals() & (1 << pulse), 0);
                    for value in [0, 1, u8::MAX] {
                        let mut frame = meter.frame(CHECK, &cells);
                        frame[6] = value;
                        for (arrival, verified) in [
                            (ISSUE, true),
                            (DEADLINE, true),
                            (DEADLINE + 1, true),
                            (DEADLINE, false),
                        ] {
                            let receipt = Check {
                                frame,
                                arrival,
                                verified,
                            };
                            let expected = history_join(
                                old,
                                (arrival == DEADLINE && verified).then_some(value),
                                1,
                            );
                            let after = Evidence::restore(before.pack())
                                .unwrap()
                                .check(&meter, receipt);
                            assert_eq!(after.totals(), expected);
                            assert_eq!(after.check(&meter, receipt), after);
                            for limit in [LIMIT, LIMIT + 1] {
                                let wants = match (expected, limit) {
                                    (0, _) => Decision::Inconsistent,
                                    (_, 2) | (1, 1) => Decision::Waive,
                                    (2, 1) => Decision::Charge,
                                    (3, 1) => Decision::Hold,
                                    _ => unreachable!(),
                                };
                                assert_eq!(decide(after.totals(), limit), wants);
                            }
                            if failed == Some(0) || value == 0 {
                                assert_ne!(expected & (1 << pulse), 0);
                            }
                        }
                    }
                }
            }
        }
    }
}

#[test]
fn swapped_sources_break_a_total_only_checkpoint() {
    let meter = fixture();
    let [zero, one] = [0, 1].map(|pulse| disputed(&meter, pulse));
    assert_eq!(zero.check.frame, one.check.frame);
    for (offers, wants) in [(&zero, Decision::Waive), (&one, Decision::Charge)] {
        let old = &offers.old[..EXTRA];
        let before = Evidence::seal(&meter, old);
        assert_eq!(before.totals(), 3);
        assert!(SOURCES.into_iter().enumerate().all(|(i, source)| {
            (before.0 >> (2 * i) & 3 != 0) == matches!(source, Some(0 | 1))
        }));
        assert_eq!(
            decide(before.check(&meter, offers.check).totals(), LIMIT),
            wants
        );
        assert_eq!(history_join(old, Some(1), 2), 3);
        for field in 0..6 {
            // Includes a genuine epoch change and a changed acquisition ID.
            let mut check = offers.check;
            check.frame[field] ^= 1;
            assert_eq!(before.check(&meter, check), before);
        }
        let mut old_as_new = offers.check;
        old_as_new.frame = offers.old[0];
        assert_eq!(before.check(&meter, old_as_new), before);
        let mut stale = before.pack();
        stale[1] += 1;
        assert!(Evidence::restore(stale).is_none());
    }
}

#[test]
fn pays_for_the_check_only_when_the_tariff_needs_it() {
    let meter = fixture();
    let mut offers = disputed(&meter, 1);
    for (route, fee, bytes, checked, cost) in [
        (Route::Carry, 5, 12, true, 17),
        (Route::Raw, 5, 21, true, 26),
        (Route::Extra, 15, 5, false, 20),
        (Route::Trusted, 8, 7, false, 15),
    ] {
        let settled = replay(&meter, &offers, route, LIMIT);
        assert_eq!(settled.decision, Decision::Charge);
        assert_eq!(
            (settled.fee, settled.bytes, settled.checked),
            (fee, bytes, checked)
        );
        assert_eq!(settled.bill(22), cost);
    }
    let wide = replay(&meter, &offers, Route::Carry, LIMIT + 1);
    assert_eq!(
        (wide.decision, wide.checked, wide.bill(22)),
        (Decision::Waive, false, 9)
    );
    let hold = replay(&meter, &offers, Route::Hold, LIMIT);
    assert_eq!((hold.decision, hold.bill(1)), (Decision::Hold, 1));
    offers.trusted = None;
    assert_eq!(replay(&meter, &offers, Route::Trusted, LIMIT), hold);
    offers.check.arrival = DEADLINE + 1;
    let late = replay(&meter, &offers, Route::Carry, LIMIT);
    assert_eq!(
        (late.decision, late.drain, late.bill(22)),
        (Decision::Hold, DEADLINE + 1, 39)
    );
}
