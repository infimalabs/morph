//! Compiled as a journal test in each disposable build, against its wire dependency.

use serde::{Serialize, Serializer};
use std::cell::RefCell;
use wire::output::{
    Admission, Budget, CEILING, Exhausted, INTERACTIVE, Limits, Request, Resume, Surface,
};

struct Record<'a> {
    id: usize,
    text: Option<&'a str>,
    calls: &'a RefCell<Vec<usize>>,
}

impl Serialize for Record<'_> {
    fn serialize<S: Serializer>(&self, out: S) -> Result<S::Ok, S::Error> {
        self.calls.borrow_mut().push(self.id);
        let text = self
            .text
            .ok_or_else(|| serde::ser::Error::custom("cannot encode row"))?;
        out.serialize_str(text)
    }
}

fn budget(surface: Surface, rows: usize, bytes: usize) -> Budget {
    surface
        .budget(Request {
            rows: Some(rows),
            bytes: Some(bytes),
            text: None,
        })
        .unwrap()
}

// The host binds the first withheld identity to an ordered source. Wire
// determines the kind of continuation, not whether those identities still hold.
type Cursor = (u64, u64, usize, Limits, bool);

fn reopen(cursor: &Cursor, version: u64, order: u64) -> Option<(usize, Budget)> {
    let (source, view, id, limits, export) = *cursor;
    if (source, view) != (version, order) {
        return None;
    }
    let surface = if export {
        Surface::new(CEILING, CEILING)
    } else {
        INTERACTIVE
    };
    Some((id, budget(surface, limits.rows, limits.bytes)))
}

fn page(texts: &[&str], start: usize, budget: Budget, bill: &mut usize) -> Option<Cursor> {
    let limits = budget.limits();
    let surface_max = INTERACTIVE.maximum().bytes;
    // Independent oracle: materialize ordinary JSON, never the counting writer.
    let sizes: Vec<_> = texts[start..]
        .iter()
        .map(|t| wire::encode(t).unwrap().len())
        .collect();
    let shown = (0..=sizes.len().min(limits.rows))
        .rev()
        .find(|&k| sizes[..k].iter().sum::<usize>() <= limits.bytes)
        .unwrap();
    let calls = RefCell::new(Vec::new());
    let mut admission = Admission::new(budget);
    let end = start + shown;
    for (id, &text) in texts.iter().enumerate().skip(start) {
        let record = Record {
            id,
            text: (id <= end).then_some(text),
            calls: &calls,
        };
        assert_eq!(admission.offer(record).unwrap(), id < end);
        assert_eq!(admission.is_closed(), id >= end);
        // Offer one poisonous later row, then account for the tail in bulk.
        if id > end {
            admission.withhold(texts.len() - id - 1);
            break;
        }
    }
    assert_eq!(
        admission.meter(),
        (sizes.len(), sizes[..shown].iter().sum())
    );
    let answer = admission.finish(|resume| {
        let mut next = budget.resume();
        let (id, export) = match resume {
            Resume::At(row) => (row.id, false),
            Resume::Widened { record, bytes } => {
                next.bytes = bytes;
                (record.id, false)
            }
            Resume::Export(row) => {
                next.bytes = CEILING.bytes;
                (row.id, true)
            }
        };
        (17u64, 3u64, id, next, export)
    });
    assert!(answer.rows.iter().map(|row| row.id).eq(start..end));
    assert!(
        calls
            .borrow()
            .iter()
            .copied()
            .eq(start..(end + 1).min(texts.len()))
    );
    *bill += calls.borrow().len();
    assert_eq!(answer.omission.is_some(), end < texts.len());
    let stop = answer.omission?;
    let width = sizes[shown];
    let rows_first = shown == limits.rows;
    assert_eq!(
        stop.exhausted,
        if rows_first {
            Exhausted::Rows
        } else {
            Exhausted::Bytes
        }
    );
    assert_eq!(
        (stop.population, stop.shown, stop.withheld),
        (sizes.len(), shown, sizes.len() - shown)
    );
    assert_eq!(
        (stop.next_bytes, stop.shown_bytes, stop.limits),
        (width, sizes[..shown].iter().sum(), limits)
    );
    let mut next = limits;
    if next.rows == 0 {
        next.rows = INTERACTIVE.default_limits().rows;
    }
    let export = !rows_first && width > surface_max;
    if !rows_first && width > next.bytes {
        next.bytes = if export { CEILING.bytes } else { width };
    }
    assert_eq!(stop.continuation, (17, 3, end, next, export));
    let restored: Cursor = wire::decode(&wire::encode(&stop.continuation).unwrap()).unwrap();
    assert!(reopen(&restored, 18, 3).is_none());
    assert!(reopen(&restored, 17, 4).is_none());
    Some(restored)
}

fn resized_wire_cutoff() {
    let texts = ["", "b\n", ""];
    let mut measurements = 0;
    let first = page(&texts, 0, budget(INTERACTIVE, 2, 2), &mut measurements).unwrap();
    assert_eq!((first.2, first.3.bytes), (1, 5));
    let (start, wider) = reopen(&first, 17, 3).unwrap();
    let second = page(&texts, start, wider, &mut measurements).unwrap();
    assert_eq!((second.2, second.3.bytes), (2, 5));

    // Keep the restored identity and row limit; only the next call's byte budget changes.
    let (start, saved) = reopen(&second, 17, 3).unwrap();
    let narrowed = budget(INTERACTIVE, saved.limits().rows, 1);
    let refused = page(&texts, start, narrowed, &mut measurements).unwrap();
    assert_eq!((refused.2, refused.3.bytes, refused.4), (2, 2, false));
    let (start, retry) = reopen(&refused, 17, 3).unwrap();
    assert!(page(&texts, start, retry, &mut measurements).is_none());
    assert_eq!(measurements, 6);
}

#[test]
fn wire_cutoff() {
    let mut count = 0;
    let texts = ["", "b\n", "", "x", "\"β"];
    for rows in 0..=texts.len() + 1 {
        for bytes in [2, 1, 6, 3, 8, 17, 256, 2] {
            let mut next = page(&texts, 0, budget(INTERACTIVE, rows, bytes), &mut count);
            while let Some(cursor) = next {
                let (start, limit) = reopen(&cursor, 17, 3).unwrap();
                next = page(&texts, start, limit, &mut count);
                // A row stop may first have to widen at the same record.
                if let Some(after) = next {
                    assert!(after.2 > start || after.3.bytes > limit.limits().bytes);
                }
            }
        }
    }
    // Same first record and byte bill, different recovery for the same next row.
    let at = page(&texts, 0, budget(INTERACTIVE, 1, 2), &mut count).unwrap();
    let wider = page(&texts, 0, budget(INTERACTIVE, 2, 2), &mut count).unwrap();
    assert_eq!((at.2, wider.2, at.3.bytes, wider.3.bytes), (1, 1, 2, 5));
    for maximum in [INTERACTIVE.maximum().bytes, CEILING.bytes] {
        let large = "x".repeat(maximum);
        let items = [large.as_str()];
        let cursor = page(&items, 0, budget(INTERACTIVE, 1, 1), &mut count).unwrap();
        let (start, export) = reopen(&cursor, 17, 3).unwrap();
        assert_eq!(
            page(&items, start, export, &mut count).is_some(),
            maximum == CEILING.bytes
        );
    }
    // Failure on the first withheld row is still observable, even at zero rows.
    for rows in [0, 1] {
        let mut open = Admission::new(budget(INTERACTIVE, rows, 1));
        let calls = RefCell::new(Vec::new());
        assert!(
            open.offer(Record {
                id: 0,
                text: None,
                calls: &calls
            })
            .is_err()
        );
        assert!(!open.is_closed());
        assert_eq!(open.meter(), (1, 0));
        assert_eq!(*calls.borrow(), [0]);
        count += 1;
    }
    println!(
        "bill: wire {count} measurements; admission {} bytes",
        size_of::<Admission<usize>>()
    );
    resized_wire_cutoff();
}
