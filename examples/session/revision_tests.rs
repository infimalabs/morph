use super::*;

#[test]
fn crossings_revisions_preserve_both_edges_and_every_public_version() {
    let initial = std::array::from_fn(|i| Some(i as i64));
    let mut source = Publisher {
        hours: initial,
        journal: Journal::default(),
    };
    let [prefixes, _] = publish(BASE, &initial).unwrap();
    let mut base = Reader::new(BASE, Format::Prefix, &prefixes);
    let mut received = Journal::default();
    let updates = [
        (0, None),
        (4, Some(1)),
        (0, Some(0)),
        (2, Some(0)),
        (5, None),
    ];
    let mut truth = initial;
    let mut frames = Vec::new();
    for (i, (hour, new)) in updates.into_iter().enumerate() {
        let change = Change {
            hour: hour as u16,
            from: i as u16,
            event: (i + 1) as u32,
            old: truth[hour].map(|v| v as u32),
            new,
        };
        let bad = Change {
            old: Some(1000),
            ..change
        };
        assert_eq!(source.issue(bad), Err("wrong previous count"));
        let bytes = source.issue(change).unwrap();
        frames.push(bytes);
        truth[hour] = new.map(i64::from);
        assert_eq!(source.hours, truth);
    }
    assert_eq!(received.receive(&frames[1]), Err("missing predecessor"));
    assert_eq!(received.answer(&mut base, 0..4, 1), None);
    let first = Change::decode(BASE, &frames[0]).unwrap();
    let foreign = Window {
        epoch: BASE.epoch + 1,
        ..BASE
    };
    assert!(received.receive(&first.encode(foreign).unwrap()).is_err());
    assert!(received.receive(&frames[0][..SIZE - 1]).is_err());
    for frame in &frames {
        assert_eq!(received.receive(frame), Ok(true));
        assert_eq!(received.receive(&frames[0]), Ok(false));
    }
    assert_eq!(source.issue(first), Ok(frames[0]));
    assert_eq!(source.hours, truth);
    let conflict = Change {
        new: Some(2),
        ..first
    };
    assert_eq!(
        received.receive(&conflict.encode(BASE).unwrap()),
        Err("forked revision")
    );
    let reused = Change {
        from: updates.len() as u16,
        ..first
    };
    assert_eq!(source.issue(reused), Err("reused event"));
    assert_eq!(
        received.receive(&reused.encode(BASE).unwrap()),
        Err("reused event")
    );
    assert_eq!(received.answer(&mut base, 0..4, updates.len() + 1), None);
    let mut rebuilt = initial;
    for rev in 0..=updates.len() {
        if rev > 0 {
            let (hour, new) = updates[rev - 1];
            rebuilt[hour] = new.map(i64::from);
        }
        for span in [0..4, 2..4, 4..6, 0..6] {
            let samples = rebuilt[span.start as usize..span.end as usize]
                .iter()
                .flatten();
            let expected = Counts {
                covered: samples.clone().count() as u16,
                crossings: samples.sum::<i64>() as u64,
            };
            assert_eq!(received.answer(&mut base, span, rev), Some(expected));
        }
    }
}

#[test]
fn crossings_dense_changes_cost_more_than_a_snapshot() {
    let (one, raw, prefix) = replay(1);
    assert!(one < raw.min(prefix));
    let (all, raw, prefix) = replay(DAY);
    assert!(all > raw.max(prefix));
}
