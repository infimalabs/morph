use super::{Change, Order, Reading, Refusal, corner, separate};

#[derive(Clone, Copy)]
struct Window<'a> {
    // The fixture uses one stream and one window policy.
    bounds: (u64, u64),
    snapshot: u64,
    events: &'a [u8], // 1 success, 2 retry, 3 terminal failure
}

impl Window<'_> {
    fn read(self, reader: u64) -> Reading {
        let first_counted = match reader {
            10 => 3,
            20 => 2,
            _ => unreachable!(),
        };
        let count = self.events.iter().filter(|&&e| e >= first_counted).count();
        corner(self.snapshot, reader, count as i64)
    }
}

#[derive(Clone, Copy)]
struct Receipt {
    window: (u64, u64),
    reading: Reading,
    expires: u64,
}

fn attribute(
    old: Reading,
    new: Reading,
    old_window: (u64, u64),
    cross: Option<Receipt>,
    now: u64,
) -> Result<Change, Refusal> {
    let cross = cross.filter(|r| now < r.expires);
    if cross.is_some_and(|r| r.window != old_window) {
        return Err(Refusal::WrongCorner);
    }
    separate(old, new, cross.map(|r| r.reading), Order::ReaderFirst)
}

#[test]
fn metric_cutover_matches_direct_recomputation_before_raw_expiry() {
    for (events, expected) in [
        (&[2, 2][..], -1),
        (&[2, 2, 3][..], 0),
        (&[2, 3, 2, 2][..], 1),
    ] {
        let old_raw = Window {
            bounds: (0, 5),
            snapshot: 1,
            events: &[2, 2, 2, 1],
        };
        let new_raw = Window {
            bounds: (5, 10),
            snapshot: 2,
            events,
        };
        let old = old_raw.read(10);
        let new = new_raw.read(20);
        // Independent comparator: classify from both raw windows without bridge tags.
        let count = |events: &[u8]| events.iter().map(|e| i128::from(*e != 1)).sum::<i128>();
        let direct = count(new_raw.events) - count(old_raw.events);
        assert_eq!(direct, expected);
        let cross = Receipt {
            window: old_raw.bounds,
            reading: old_raw.read(20),
            expires: 12,
        };
        let replay = attribute(old, new, old_raw.bounds, Some(cross), 11).unwrap();
        let recomputed = separate(old_raw.read(20), new, None, Order::ReaderFirst).unwrap();
        assert_eq!((replay.state, recomputed.state), (direct, direct));
        assert_eq!(
            replay.state + replay.reader,
            i128::from(new.ticks - old.ticks)
        );
        assert!(new.ticks - old.ticks > 0);
    }
}

#[test]
fn metric_cutover_refuses_missing_expired_or_wrong_evidence() {
    let old = corner(1, 10, 0);
    let new = corner(2, 20, 2);
    let old_window = (0, 5);
    let cross = Receipt {
        window: old_window,
        reading: corner(1, 20, 3),
        expires: 12,
    };
    let at = |receipt, now| attribute(old, new, old_window, receipt, now);
    assert_eq!(at(Some(cross), 11).unwrap().state, -1);
    assert_eq!(at(Some(cross), 12), Err(Refusal::Ambiguous));
    assert_eq!(at(None, 11), Err(Refusal::Ambiguous));
    let wrong_window = Receipt {
        window: (1, 6),
        ..cross
    };
    assert_eq!(at(Some(wrong_window), 11), Err(Refusal::WrongCorner));
    for reading in [corner(2, 20, 3), corner(1, 10, 3)] {
        assert_eq!(
            at(Some(Receipt { reading, ..cross }), 11),
            Err(Refusal::WrongCorner)
        );
    }
    let reading = Reading {
        unit: 2,
        ..cross.reading
    };
    assert_eq!(
        at(Some(Receipt { reading, ..cross }), 11),
        Err(Refusal::DifferentUnits)
    );
}
