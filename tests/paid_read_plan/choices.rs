use super::*;
use morph::paid_read::{MenuError, ReadError};

// Enumerate every policy on the original positions, without the loss tables.
fn optimum(split: u64, source: Option<usize>) -> (u64, [usize; 4]) {
    let rows = match source {
        None => 1,
        Some(CUT) => 3,
        Some(EXACT) => 4,
        _ => unreachable!(),
    };
    (0..3_usize.pow(rows))
        .map(|mut code| {
            let policy = core::array::from_fn(|_| {
                let action = code % 3;
                code /= 3;
                action
            });
            let mut loss = 0;
            for rank in 2..6 {
                for late in [false, true] {
                    let row = match source {
                        None => 0,
                        Some(EXACT) => rank - 2,
                        _ if late => 2,
                        _ => rank / 4,
                    };
                    loss += match policy[row] {
                        DEFER => 8,
                        LEFT if rank as u64 <= split => 0,
                        RIGHT if rank as u64 > split => 0,
                        _ => 40,
                    };
                }
            }
            (loss, policy)
        })
        .min()
        .unwrap()
}

#[test]
fn changing_prices_and_boundaries_match_every_small_policy() {
    for split in 1..=5 {
        let v = View {
            ends: [split, split, 6],
            ..view(Unit::Byte)
        };
        let model = Model::generate(v);
        let menu = model.prepare();
        let stop = optimum(split, None);
        let reads = [optimum(split, Some(CUT)), optimum(split, Some(EXACT))];
        for fees in [
            LOW,
            HIGH,
            TIE,
            [None, Some(1)],
            [Some(1), None],
            [None; 2],
            [Some(1), Some(5)],
        ] {
            for budget in 0..=8 {
                let mut best = (stop.0, None);
                for (i, fee) in fees.into_iter().enumerate() {
                    if let Some(fee) = fee.filter(|&f| f <= budget) {
                        best = best.min((reads[i].0 + MASS * fee, Some(i)));
                    }
                }
                assert_eq!(model.direct(fees, budget), best.1);
                let choice = menu.select(fees, budget).unwrap();
                match choice {
                    ReadChoice::Stop(action) => assert_eq!((best.1, action), (None, stop.1[0])),
                    ReadChoice::Buy { channel, fee, read } => {
                        assert_eq!(best.1, Some(channel));
                        assert_eq!(Some(fee), fees[channel]);
                        let (risk, actions) = reads[channel];
                        assert_eq!((read.quote().stop, read.quote().informed), (stop.0, risk));
                        let rows = if channel == CUT { 3 } else { 4 };
                        for (row, &expected) in actions[..rows].iter().enumerate() {
                            assert_eq!(read.act(|| Some(row)), Some(expected));
                        }
                    }
                }
            }
        }
    }
}

#[test]
fn one_preparation_switches_channels_then_declines_the_tie() {
    let v = view(Unit::Byte);
    let menu = Model::generate(v).prepare();
    let picks = [LOW, HIGH, TIE, LOW].map(|fees| channel(menu.select(fees, 8).unwrap()));
    assert_eq!(picks, [Some(CUT), Some(EXACT), None, Some(CUT)]);
    let cells = (3 + 4) * 3;
    std::println!(
        "{picks:?}: prepare {cells} cells once vs {} directly; retained menu {} bytes vs {} loss bytes",
        cells * picks.len(),
        core::mem::size_of::<Menu>(),
        core::mem::size_of::<Model>()
    );
    let known = View {
        ends: [5, 5, 6],
        ..v
    };
    let reader = Reader::new(known.domain, known).unwrap();
    let result = reader.decide(
        known,
        [Some(0); 2],
        0,
        &mut Bill::default(),
        |_| unreachable!(),
    );
    assert_eq!(result, Some((LEFT, reader.possible)));
}

#[test]
fn verified_positions_survive_both_partitions() {
    for split in 1..=5 {
        let v = View {
            ends: [split, split, 6],
            ..view(Unit::Byte)
        };
        for start in 2..6 {
            for end in start + 1..=6 {
                let possible = RankSpan::new(8, start..end).unwrap();
                let located = locate(v, possible);
                let mixed = (start..end).any(|rank| (rank <= split) != (start <= split));
                if mixed {
                    assert_eq!(located, Err(SpanError::Split { cut: split }));
                } else {
                    let (action, offsets) = located.unwrap();
                    let expected = if start <= split { LEFT } else { RIGHT };
                    assert_eq!(action, expected);
                    let base = if expected == LEFT { 1 } else { 1 + split };
                    assert!(offsets.ranks().eq((start..end).map(|r| r - base)));
                }
            }
        }
    }
}

#[test]
fn refusal_does_not_try_a_second_channel() {
    let v = view(Unit::Byte);
    for domain in [
        Domain {
            revision: 2,
            ..v.domain
        },
        Domain {
            order: 2,
            ..v.domain
        },
        Domain {
            unit: Unit::Target,
            ..v.domain
        },
    ] {
        assert!(Reader::new(domain, v).is_none());
    }
    let reader = Reader::new(v.domain, v).unwrap();
    let mut bill = Bill::default();
    for (fees, cap) in [(LOW, 0), ([None; 2], 8), (TIE, 8)] {
        assert_eq!(
            reader.decide(v, fees, cap, &mut bill, |_| unreachable!()),
            Some((DEFER, reader.possible))
        );
    }
    assert_eq!(bill, Bill::default());
    let late = reader.decide(v, LOW, 8, &mut bill, |request| Some((request, LATE)));
    assert_eq!(late, Some((DEFER, reader.possible)));
    assert_eq!(
        bill,
        Bill {
            attempts: 1,
            fees: 1
        }
    );
    let stale = View {
        ends: [2, 2, 6],
        ..v
    };
    for delivery in [
        None,
        Some((v, CUT, 3)),
        Some((stale, CUT, 0)),
        Some((v, EXACT, 0)),
    ] {
        let result = reader.decide(v, LOW, 8, &mut bill, |mut request| {
            let (view, channel, row) = delivery?;
            request.view = view;
            request.channel = channel;
            Some((request, row))
        });
        assert_eq!(result, None);
    }
    assert_eq!(
        bill,
        Bill {
            attempts: 5,
            fees: 5
        }
    );
    let below = narrow(reader.possible, 0..4).unwrap();
    assert_eq!(narrow(below, 4..8), None);
    assert_eq!(narrow(below, 3..4).unwrap().exact(), Some(3));
}

#[test]
fn an_old_answer_in_the_same_cell_cannot_authorize_the_next_request() {
    for unit in [Unit::Byte, Unit::Target] {
        let v = view(unit);
        let reader = Reader::new(v.domain, v).unwrap();
        let mut bill = Bill::default();
        for (fees, channel) in [(HIGH, EXACT), (LOW, CUT)] {
            let mut previous = None;
            let (first, _) = reader
                .decide(v, fees, 8, &mut bill, |request| {
                    assert_eq!(request.channel, channel);
                    previous = Some((request, reply(channel, 2, false)));
                    previous
                })
                .unwrap();
            assert_eq!(first, LEFT);

            // Rank five, but the source delivers the earlier answer for rank two.
            let before = (bill.attempts, bill.fees);
            let stale = reader.decide(v, fees, 8, &mut bill, |request| {
                assert_eq!(request.channel, channel);
                previous
            });
            assert_eq!(stale, None);
            assert_eq!(bill.attempts, before.0 + 1);
            assert_eq!(bill.fees, before.1 + fees[channel].unwrap());

            let (action, residual) = reader
                .decide(v, fees, 8, &mut bill, |request| {
                    Some((request, reply(request.channel, 5, false)))
                })
                .unwrap();
            assert_eq!(action, RIGHT);
            assert_eq!(residual.exact(), (channel == EXACT).then_some(5));
            assert!(residual.ranks().contains(&5));
        }
    }
}

#[test]
fn equal_risks_need_the_chosen_channels_own_reply_map() {
    let a = [[0, 8], [8, 0]];
    let b = [a[1], a[0]];
    let menu = ReadMenu::<2, 2>::prepare([&a, &b], 2).unwrap();
    for (fees, expected) in [([1, 1], 0), ([2, 1], 1)] {
        let ReadChoice::Buy { channel, read, .. } = menu.select(fees.map(Some), 2).unwrap() else {
            panic!("a timely reply saves four per attempt");
        };
        assert_eq!((channel, read.act(|| Some(0))), (expected, Some(expected)));
        assert_eq!(read.act(|| Some(2)), None);
    }
    // Same stop action and risk, but evaluating action 1 without a read changed.
    assert_eq!(
        ReadMenu::<2, 2>::prepare([&a, &[[0, 9], [8, 0]]], 2).unwrap_err(),
        MenuError::DifferentLosses(1)
    );
    assert_eq!(
        ReadMenu::<1, 1>::prepare([&a], 2).unwrap_err(),
        MenuError::Read(ReadError::Storage(2))
    );
    assert_eq!(
        ReadMenu::<0, 1>::prepare::<2>([], 1).unwrap_err(),
        MenuError::Read(ReadError::EmptyModel)
    );
    assert_eq!(
        ReadMenu::<1, 2>::prepare([&a], 0).unwrap_err(),
        MenuError::Read(ReadError::EmptyModel)
    );
    assert_eq!(
        ReadMenu::<1, 2>::prepare([&[[u64::MAX], [1]]], 1).unwrap_err(),
        MenuError::Read(ReadError::Overflow)
    );
    let fees = [Some(1), Some(u64::MAX)];
    assert_eq!(menu.select(fees, u64::MAX), Err(ReadError::Overflow));
    assert_eq!(channel(menu.select(fees, 1).unwrap()), Some(0));
}
