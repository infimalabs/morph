use super::*;

// Independent append-only wire referee. Decide each turn from literal
// outstanding byte debts, then spell the header, stuffing and delimiter.
fn literal(tape: &Tape, purchase: Purchase, bytes: &[u8]) -> (Vec<u8>, [usize; 2]) {
    let plan = &tape.public;
    let inputs = [tape.bulk.as_slice(), bytes];
    let mut sent = [0usize; 2];
    let mut cost = [0; 2];
    let mut wire = Vec::new();
    while plan.allowance - wire.len() >= 6 + 2 * plan.chunk {
        let id = match (sent[0] < inputs[0].len(), sent[1] < inputs[1].len()) {
            (false, false) => break,
            (true, true) => usize::from(cost[1] < cost[0]),
            (_, b) => usize::from(b),
        };
        let offset = sent[id];
        let mut end = inputs[id].len().min(offset + plan.chunk);
        if id == 1 && purchase == Purchase::Separate {
            end = end.min((offset / 6 + 1) * 6);
        }
        let start = wire.len();
        for &octet in [id as u8, offset as u8, (offset >> 8) as u8]
            .iter()
            .chain(&inputs[id][offset..end])
        {
            match octet {
                125 => wire.extend([125, 93]),
                126 => wire.extend([125, 94]),
                x => wire.push(x),
            }
        }
        wire.push(126);
        cost[id] += wire.len() - start;
        sent[id] = end;
    }
    (wire, cost)
}

fn replay(tape: &Tape, purchase: Purchase) -> (Link, Service, Vec<bool>) {
    let bytes = pack(&tape.public, &tape.locks, purchase);
    let mut actual = Vec::new();
    let link = deliver(&tape.public, &tape.bulk, purchase, &bytes, None, |frame| {
        actual.extend_from_slice(frame)
    })
    .unwrap();
    assert_eq!((actual, link.wire), literal(tape, purchase, &bytes));
    let mut openings = Vec::new();
    let mut paid = [0; 2];
    let mut due = [0; 2];
    let mut peak = 0;
    let service = dispatch(tape, &link, |i, _, first, s| {
        openings.push(first);
        let last = tape.public.blocks[i].distance;
        for turn in 0..=last {
            let a = if turn == 0 {
                first
            } else {
                turn != last || tape.locks[i]
            };
            paid[usize::from(!a)] += 1;
            let shares = if turn == 0 || turn == last {
                [1, 1]
            } else {
                [2, 0]
            };
            for child in 0..2 {
                due[child] += shares[child];
                peak = peak.max((2usize * paid[child]).abs_diff(due[child]));
            }
        }
        assert_eq!(s.paid, paid);
        assert_eq!(s.peak, peak);
        assert_eq!(s.balance, (2 * paid[0]) as isize - due[0] as isize);
    });
    (link, service, openings)
}

#[test]
fn reservations_exact_cutoff_and_late_first_early_second() {
    let mut tape = tape::demo(26);
    let (skip, _, _) = replay(&tape, Purchase::Skip);
    let (packed, late, first) = replay(&tape, Purchase::Compact);
    let (full, _, _) = replay(&tape, Purchase::Full);
    let (single, early, other) = replay(&tape, Purchase::Separate);
    assert_eq!(
        (packed.wire, full.wire, single.wire),
        ([32, 15], [32, 16], [32, 170])
    );
    assert_eq!(
        (skip.bulk_finish, packed.bulk_finish, single.bulk_finish),
        (32, 47, 52)
    );
    assert_eq!(
        single.inbox[0],
        Some(Notice {
            at: 26,
            lock: false
        })
    );
    assert_eq!(
        packed.inbox[0],
        Some(Notice {
            at: 31,
            lock: false
        })
    );
    assert_eq!(
        (&first[..2], &other[..2]),
        (&[false, true][..], &[true, true][..])
    );
    assert_eq!((late.peak, early.peak), (3, 1));
    assert!(bill(&single, &skip, early.peak) < bill(&packed, &skip, late.peak));
    tape.public.blocks[0].issue = 31;
    let (arrived, matched, _) = replay(&tape, Purchase::Compact);
    assert_eq!(matched, early);
    assert!(bill(&arrived, &skip, matched.peak) < bill(&single, &skip, early.peak));
    tape.public.blocks[0].issue = 30;
    assert_eq!(replay(&tape, Purchase::Compact).1, late);
    // Same bytes of advice and same deadline. One fewer escaped byte frees
    // the opening without changing the lock, preview or grant rule.
    tape.bulk[0] = 0;
    assert_eq!(replay(&tape, Purchase::Compact).1, early);
}

#[test]
fn reservations_no_partial_hint_or_stale_backdating() {
    let mut tape = tape::demo(26);
    let plan = &tape.public;
    let purchase = Purchase::Compact;
    let bytes = pack(plan, &tape.locks, purchase);
    let uninterrupted = replay(&tape, purchase).0;
    let resumed = deliver(plan, &tape.bulk, purchase, &bytes, Some(26), |_| {}).unwrap();
    assert_eq!(resumed, uninterrupted);
    let mut inbox = vec![None; tape.locks.len()];
    admit(plan, purchase, &bytes[..6], 26, &mut inbox);
    let mut stale = bytes.clone();
    stale[0] ^= 1;
    admit(plan, purchase, &stale, 26, &mut inbox);
    assert!(inbox.iter().all(Option::is_none));
    admit(plan, purchase, &bytes, 31, &mut inbox);
    admit(plan, purchase, &bytes, 40, &mut inbox);
    assert_eq!(inbox, resumed.inbox);
    let mut indexed = vec![None; tape.locks.len()];
    for last in [1, 0] {
        admit(
            plan,
            Purchase::Separate,
            &[17, 0, 0, 0, 2, last],
            10,
            &mut indexed,
        );
    }
    assert_eq!(indexed[2], Some(Notice { at: 10, lock: true }));
    assert_eq!(indexed[0], None);
    // A different first payload byte changes the length of the partial
    // transmission. It still grants no authority to the opening split.
    for mask in [0, 1, 125, 126, 255] {
        for i in 0..8 {
            tape.locks[i] = mask & (1 << i) != 0;
        }
        assert!(!replay(&tape, purchase).2[0]);
    }
}

#[test]
fn reservations_refuse_one_short_of_worst_frame_and_skip_visible_locks() {
    let mut tape = tape::parse("125 0 6 17\n7d 7e\n20 1 B\n23 2 A").unwrap();
    let refused = replay(&tape, Purchase::Compact).0;
    assert_eq!((refused.wire, refused.backlog), ([0, 0], [2, 5]));
    tape.public.allowance = 18;
    let one = replay(&tape, Purchase::Compact).0;
    assert_eq!((one.wire, one.backlog), ([8, 0], [0, 5]));
    tape.public.allowance = 26;
    let packed = replay(&tape, Purchase::Compact);
    assert_eq!(packed.0.wire, [8, 10]);
    assert_eq!(replay(&tape, Purchase::Full), packed);
    tape.public.preview = 2;
    let (skip, service, _) = replay(&tape, Purchase::Skip);
    assert_eq!(skip, replay(&tape, Purchase::Compact).0);
    let (full, paid, _) = replay(&tape, Purchase::Full);
    assert_eq!(service, paid);
    assert!(bill(&skip, &skip, 1) < bill(&full, &skip, 1));
    assert!(tape::parse("1 0 1 10\n00\n1 2 A\n3 1 B").is_err());
}
