//! Generated revisions of one sealed day, not a feed of municipal corrections.
use super::{Counts, DAY, Format, HEADER, Reader, Window, publish};
use std::ops::Range;

const CHANGE: u8 = b'C';
const SIZE: usize = HEADER + 2 + 2 + 4 + 8 + 8;
const BASE: Window = Window {
    epoch: 1,
    hours: DAY as u16,
};

type Reading = Option<u32>;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Change {
    hour: u16,
    from: u16,
    event: u32,
    old: Reading,
    new: Reading,
}

impl Change {
    fn encode(self, source: Window) -> Option<[u8; SIZE]> {
        let mut bytes = [0; SIZE];
        bytes[..HEADER].copy_from_slice(&source.header(CHANGE, self.hour));
        let body = &mut bytes[HEADER..];
        body[..2].copy_from_slice(&self.from.to_le_bytes());
        body[2..4].copy_from_slice(&self.from.checked_add(1)?.to_le_bytes());
        body[4..8].copy_from_slice(&self.event.to_le_bytes());
        for (slot, reading) in body[8..].chunks_exact_mut(8).zip([self.old, self.new]) {
            slot.copy_from_slice(&reading.map_or(-1, i64::from).to_le_bytes());
        }
        Some(bytes)
    }

    fn decode(source: Window, bytes: &[u8]) -> Option<Self> {
        let frame: &[u8; SIZE] = bytes.try_into().ok()?;
        let hour = u16::from_le_bytes(frame[HEADER - 2..HEADER].try_into().ok()?);
        if hour >= source.hours || frame[..HEADER] != source.header(CHANGE, hour) {
            return None;
        }
        let body = &frame[HEADER..];
        let from = u16::from_le_bytes(body[..2].try_into().ok()?);
        if body[2..4] != from.checked_add(1)?.to_le_bytes() {
            return None;
        }
        let reading = |b: &[u8]| match i64::from_le_bytes(b.try_into().ok()?) {
            -1 => Some(None),
            v => Some(Some(u32::try_from(v).ok()?)),
        };
        Some(Self {
            hour,
            from,
            event: u32::from_le_bytes(body[4..8].try_into().ok()?),
            old: reading(&body[8..16])?,
            new: reading(&body[16..])?,
        })
    }
}

#[derive(Default)]
struct Journal(Vec<Change>);

impl Journal {
    // Immutable revision slots double as the duplicate ledger.
    fn receive(&mut self, frame: &[u8]) -> Result<bool, &'static str> {
        let change = Change::decode(BASE, frame).ok_or("wrong source or malformed change")?;
        if let Some(previous) = self.0.get(usize::from(change.from)) {
            return if previous == &change {
                Ok(false)
            } else {
                Err("forked revision")
            };
        }
        if self.0.len() != usize::from(change.from) {
            return Err("missing predecessor");
        }
        if self.0.iter().any(|c| c.event == change.event) {
            return Err("reused event");
        }
        self.0.push(change);
        Ok(true)
    }

    fn answer(&self, base: &mut Reader<'_>, span: Range<u16>, revision: usize) -> Option<Counts> {
        if base.window.epoch != BASE.epoch || base.window.hours != BASE.hours {
            return None;
        }
        let changes = self.0.get(..revision)?;
        let start = base.answer(span.clone())?;
        let mut sum = start.crossings as i64;
        let mut coverage = i32::from(start.covered);
        for c in changes.iter().filter(|c| span.contains(&c.hour)) {
            sum += i64::from(c.new.unwrap_or(0)) - i64::from(c.old.unwrap_or(0));
            coverage += i32::from(c.new.is_some()) - i32::from(c.old.is_some());
        }
        let covered = u16::try_from(coverage).ok()?;
        let crossings = u64::try_from(sum).ok()?;
        (covered <= span.end - span.start && crossings <= u64::from(covered) * u64::from(u32::MAX))
            .then_some(Counts { crossings, covered })
    }
}

// Only the publisher can attest to an individual old reading. Check it before
// admitting a fresh event, not on retransmission of a historical publication.
struct Publisher {
    hours: [Option<i64>; DAY],
    journal: Journal,
}

impl Publisher {
    fn issue(&mut self, change: Change) -> Result<[u8; SIZE], &'static str> {
        let frame = change.encode(BASE).ok_or("revision limit")?;
        let old = self
            .hours
            .get_mut(usize::from(change.hour))
            .ok_or("invalid hour")?;
        if usize::from(change.from) == self.journal.0.len() && *old != change.old.map(i64::from) {
            return Err("wrong previous count");
        }
        if self.journal.receive(&frame)? {
            *old = change.new.map(i64::from);
        }
        Ok(frame)
    }
}

fn replay(edits: usize) -> (usize, usize, usize) {
    let mut source = Publisher {
        hours: std::array::from_fn(|i| Some(i as i64)),
        journal: Journal::default(),
    };
    let [prefixes, _] = publish(BASE, &source.hours).unwrap();
    let mut base = Reader::new(BASE, Format::Prefix, &prefixes);
    let mut journal = Journal::default();
    let mut bytes = 0;
    for i in 0..edits {
        let hour = (i + DAY / 4) % DAY;
        let frame = source
            .issue(Change {
                hour: hour as u16,
                from: i as u16,
                event: hour as u32,
                old: Some(hour as u32),
                new: None,
            })
            .unwrap();
        bytes += frame.len();
        assert_eq!(journal.receive(&frame), Ok(true));
    }
    // Both snapshot alternatives send only the final revision, not its history.
    let final_window = Window {
        epoch: BASE.epoch + edits as u32,
        ..BASE
    };
    let [rebuilt, raw] = publish(final_window, &source.hours).unwrap();
    let mut direct = Reader::new(final_window, Format::Hour, &raw);
    let mut refreshed = Reader::new(final_window, Format::Prefix, &rebuilt);
    let span = 6..14;
    let before = journal.answer(&mut base, span.clone(), 0).unwrap();
    let now = journal.answer(&mut base, span.clone(), edits).unwrap();
    assert_eq!(Some(now), direct.answer(span.clone()));
    assert_eq!(Some(now), refreshed.answer(span.clone()));
    println!(
        "[6,14) crossings/covered hours published={}/{} rev{edits}={}/{} base={}B changes={bytes}B raw={}B rebuilt={}B query scans={edits} changes vs rebuild={DAY} hours",
        before.crossings,
        before.covered,
        now.crossings,
        now.covered,
        prefixes.bytes.len(),
        raw.bytes.len(),
        rebuilt.bytes.len()
    );
    (bytes, raw.bytes.len(), rebuilt.bytes.len())
}

pub(super) fn run() {
    replay(1);
    replay(DAY);
}

#[cfg(test)]
#[path = "revision_tests.rs"]
mod tests;
