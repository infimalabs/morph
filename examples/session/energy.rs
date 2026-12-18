//! A total, a tariff split and a trusted absolute counter are different records.
use std::ops::RangeInclusive;

#[path = "energy_replay.rs"]
mod replay;
#[cfg(test)]
#[path = "energy_tests.rs"]
mod tests;

const MODULUS: u64 = 8;
const MAX_PER_TICK: u64 = 3;
const RATE: [u64; 2] = [2, 5]; // mock money subunits per Wh
const HEADER: usize = 1 + 1 + 2 + 2;
const LOW: usize = HEADER + 1;
const WIDE: usize = HEADER + 4;
const REQUEST: usize = HEADER + 2; // include the delivery deadline

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct Stamp {
    meter: u8,
    epoch: u16,
    tick: u16,
}

impl Stamp {
    fn header(self, kind: u8) -> [u8; HEADER] {
        let [e0, e1] = self.epoch.to_le_bytes();
        let [t0, t1] = self.tick.to_le_bytes();
        [kind, self.meter, e0, e1, t0, t1]
    }

    fn request(self, deadline: u16) -> [u8; REQUEST] {
        let mut frame = [0; REQUEST];
        frame[..HEADER].copy_from_slice(&self.header(b'Q'));
        frame[HEADER..].copy_from_slice(&deadline.to_le_bytes());
        frame
    }

    fn with_tick(self, tick: u16) -> Self {
        Self { tick, ..self }
    }
}

#[derive(Clone, Copy)]
enum Frame {
    Low([u8; LOW]),
    Full([u8; WIDE]),
}

impl Frame {
    fn encode(stamp: Stamp, counter: u32, full: bool) -> Self {
        if full {
            let mut frame = [0; WIDE];
            frame[..HEADER].copy_from_slice(&stamp.header(b'W'));
            frame[HEADER..].copy_from_slice(&counter.to_le_bytes());
            Self::Full(frame)
        } else {
            let mut frame = [0; LOW];
            frame[..HEADER].copy_from_slice(&stamp.header(b'L'));
            frame[HEADER] = (u64::from(counter) % MODULUS) as u8;
            Self::Low(frame)
        }
    }

    fn bytes(&self) -> &[u8] {
        match self {
            Self::Low(bytes) => bytes,
            Self::Full(bytes) => bytes,
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Word {
    Low(u64),
    Full(u64),
}

impl Word {
    fn parse(expected: Stamp, bytes: &[u8]) -> Option<Self> {
        let (header, data) = bytes.split_at_checked(HEADER)?;
        match data {
            [low] if header == expected.header(b'L') && u64::from(*low) < MODULUS => {
                Some(Self::Low((*low).into()))
            }
            [a, b, c, d] if header == expected.header(b'W') => {
                Some(Self::Full(u32::from_le_bytes([*a, *b, *c, *d]).into()))
            }
            _ => None,
        }
    }

    fn low(self) -> u64 {
        match self {
            Self::Low(v) => v,
            Self::Full(v) => v % MODULUS,
        }
    }
}

#[derive(Clone, Copy)]
struct Window {
    start: Stamp,
    cut: u16,
    end: u16,
    max_per_tick: u64,
}

#[derive(Debug, Default, Eq, PartialEq)]
struct Answers {
    usage: Option<RangeInclusive<u64>>,
    invoice: Option<RangeInclusive<u64>>,
}

fn include(bounds: &mut Option<RangeInclusive<u64>>, next: u64) {
    *bounds = Some(
        bounds
            .as_ref()
            .map_or(next..=next, |b| next.min(*b.start())..=next.max(*b.end())),
    );
}

fn exact(bounds: &Option<RangeInclusive<u64>>) -> Option<u64> {
    let b = bounds.as_ref()?;
    (b.start() == b.end()).then_some(*b.start())
}

fn compatible(words: [Option<Word>; 3], offsets: [u64; 3]) -> bool {
    // A full word at any checkpoint is a candidate absolute origin,
    // not a replacement for the residue or full constraints at other times.
    let mut start = None;
    for (word, offset) in words.into_iter().zip(offsets) {
        if let Some(Word::Full(value)) = word {
            let Some(origin) = value.checked_sub(offset) else {
                return false;
            };
            if start.replace(origin).is_some_and(|old| old != origin) {
                return false;
            }
        }
    }
    let start = start.unwrap_or_else(|| words[0].unwrap().low());
    words
        .into_iter()
        .zip(offsets)
        .all(|(word, offset)| word.is_none_or(|word| (start + offset) % MODULUS == word.low()))
}

impl Window {
    fn solve(self, start: &[u8], boundary: Option<&[u8]>, end: &[u8]) -> Option<Answers> {
        if self.cut <= self.start.tick || self.cut >= self.end {
            return None;
        }
        let left = Word::parse(self.start, start)?;
        let right = Word::parse(self.start.with_tick(self.end), end)?;
        let cut = match boundary {
            Some(bytes) => Some(Word::parse(self.start.with_tick(self.cut), bytes)?),
            None => None,
        };
        let max_left = u64::from(self.cut - self.start.tick) * self.max_per_tick;
        let max_right = u64::from(self.end - self.cut) * self.max_per_tick;
        let delta = (MODULUS + right.low() - left.low()) % MODULUS;
        let mut answers = Answers::default();
        for total in (delta..=max_left + max_right).step_by(MODULUS as usize) {
            // Each segment can realize every whole Wh from zero to its cap.
            for early in total.saturating_sub(max_right)..=max_left.min(total) {
                if compatible([Some(left), cut, Some(right)], [0, early, total]) {
                    include(&mut answers.usage, total);
                    include(
                        &mut answers.invoice,
                        RATE[0] * early + RATE[1] * (total - early),
                    );
                }
            }
        }
        Some(answers)
    }
}

pub(super) fn run() {
    replay::run();
}
