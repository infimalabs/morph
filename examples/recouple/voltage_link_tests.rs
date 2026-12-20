use super::*;

fn truth(rows: &Rows, absolute: bool) -> [bool; 3] {
    std::array::from_fn(|c| {
        let mut sum = 0i64;
        for row in &rows[28..48] {
            sum += i64::from(row[c]);
        }
        if absolute {
            sum >= ABSOLUTE
        } else {
            for row in &rows[48..58] {
                sum -= 2 * i64::from(row[c]);
            }
            sum >= CONTRAST
        }
    })
}

#[test]
fn voltage_link_prices_the_actual_stuffed_frames() -> Result<()> {
    let rows = generated();
    for offer in [Offer::Relative, Offer::Upgrade, Offer::Moments, Offer::Raw] {
        let capture = Capture::seal(&rows, ADDRESS, offer)?;
        let ask = matches!(offer, Offer::Upgrade);
        let request = header(ADDRESS, REQUEST);
        let trial = play(&capture, ADDRESS, Some(RELAXED), ask, true)?;
        let b = &trial.bill;
        let mut tick = 0;
        let mut bytes = 0;
        let mut after = 0;
        let mut late = 0;
        for (i, packet) in [
            Some(BULK),
            Some(capture.packet.as_slice()),
            ask.then_some(request.as_slice()),
            capture.retained.as_deref(),
        ]
        .into_iter()
        .enumerate()
        {
            let Some(data) = packet else { continue };
            assert_eq!(b.packets[i], data.len());
            // Small fixture: neither stream offsets nor IDs require escaping.
            let cost = 4 + data.len() + data.iter().filter(|&&x| matches!(x, 0x7d | 0x7e)).count();
            if i == 2 {
                tick = tick.max(CHANGE);
            }
            for _ in 0..cost {
                tick += 1;
                after += usize::from(tick > RETURN);
                late += usize::from(tick > if i < 2 { CHANGE } else { RELAXED });
            }
            bytes += cost;
        }
        assert_eq!(
            (b.wire, b.drained, b.late, b.after_return),
            (bytes, tick, late, after)
        );
        assert_eq!(
            b.wire,
            b.packets.iter().sum::<usize>() + b.framing + b.stuffing
        );
        if matches!(offer, Offer::Raw) {
            assert_eq!(trial.answers, [None; 3]);
            assert!(b.after_return > 0);
        } else {
            assert_eq!(trial.answers[0], Some(truth(&rows, false)));
            assert_eq!(trial.answers[2], trial.answers[0]);
            assert_eq!(
                trial.answers[1],
                (!matches!(offer, Offer::Relative)).then(|| truth(&rows, true))
            );
        }
    }
    Ok(())
}

#[test]
fn voltage_link_reopens_only_the_addressed_absolute_query() -> Result<()> {
    let rows = generated();
    let lower = rows.map(|r| r.map(|x| x - 1));
    let kept = Capture::seal(&rows, ADDRESS, Offer::Upgrade)?;
    let other = Capture::seal(&lower, ADDRESS, Offer::Upgrade)?;
    assert_eq!(kept.packet, other.packet);
    let timely = play(&kept, ADDRESS, Some(RELAXED), true, true)?;
    let tick = timely.arrived[1].unwrap();
    let opposite = play(&other, ADDRESS, Some(RELAXED), true, true)?;
    assert_eq!(timely.answers[1], Some(truth(&rows, true)));
    assert_eq!(opposite.answers[1], Some(truth(&lower, true)));
    assert!(timely.answers[1].unwrap()[0] && !opposite.answers[1].unwrap()[0]);
    assert!(timely.answers[0].unwrap()[0]);
    let unkept = Capture::seal(&rows, ADDRESS, Offer::Relative)?;
    for unavailable in [
        play(&kept, ADDRESS, Some(tick - 1), true, true)?,
        play(&kept, ADDRESS, Some(RELAXED), true, false)?,
        play(&unkept, ADDRESS, Some(RELAXED), true, true)?,
    ] {
        assert_eq!(
            unavailable.answers,
            [timely.answers[0], None, timely.answers[2]]
        );
        assert!(unavailable.bill.packets[2] > 0);
    }
    let exact = play(&kept, ADDRESS, Some(tick), true, true)?;
    assert_eq!(exact.answers, timely.answers);
    let mut stored = None;
    let reply = kept.retained.as_deref().unwrap();
    for wrong in [
        Address { tick: 0, ..ADDRESS },
        Address {
            epoch: 0,
            ..ADDRESS
        },
    ] {
        assert!(
            kept.release(&header(wrong, REQUEST), ADDRESS, true)
                .is_none()
        );
        assert!(accept(&mut stored, reply, wrong).is_err());
        assert!(stored.is_none());
    }
    assert!(accept(&mut stored, reply, ADDRESS)?);
    assert!(!accept(&mut stored, reply, ADDRESS)?);
    let upfront = Capture::seal(&rows, ADDRESS, Offer::Moments)?;
    let early = play(&upfront, ADDRESS, Some(TIGHT), false, true)?;
    assert_eq!(early.answers, timely.answers);
    assert!(early.bill.wire < timely.bill.wire);
    assert!(play(&kept, ADDRESS, None, true, true)?.bill.wire < early.bill.wire);
    assert_eq!(
        play(&kept, ADDRESS, Some(TIGHT), true, true)?.answers[1],
        None
    );
    Ok(())
}

#[test]
fn voltage_link_retries_at_the_committed_offset_and_prices_the_next_frame() -> Result<()> {
    let mut link = Link::default();
    assert_eq!(link.transfer(0, b"A", 0, 5)?, b"A");
    // Inject at the receiver: this malformed input is not a timed transmission.
    let bad = &[0, 1, 0, 0x7d, 0x5e, 0x7d, 0, 0x7e][..];
    let mut cursor = bad;
    assert_eq!(link.rx.receive(&mut cursor), Err("bad escape"));
    assert_eq!(cursor, bad);
    assert_eq!(link.rx.0[0], b"A");

    assert_eq!(link.transfer(1, &[0x7e], 6, 11)?, [0x7e]);
    assert_eq!(link.wire, [0, 1, 0, 0x7d, 0x5e, 0x7e]);
    assert_eq!(link.rx.0[0], [b'A', 0x7e]);
    let bill = &link.bill;
    assert_eq!(bill.packets, [1, 1, 0, 0]);
    assert_eq!((bill.framing, bill.stuffing), (8, 1));
    assert_eq!((bill.wire, bill.drained, bill.late), (11, 12, 1));
    Ok(())
}
