//! Compare three real payloads for the same requested suffix.
use super::{Meter, Sample, Session, project, read_counts};
use std::error::Error;

const HALF: i128 = 125;
const LITERAL: u8 = 251;
const GAP: u8 = 252;
const RESTART: u8 = 253;
const GENERATION: u32 = 7;

type Wire<T> = Result<T, &'static str>;

fn take<const N: usize>(bytes: &mut &[u8]) -> Wire<[u8; N]> {
    let (field, rest) = bytes.split_at_checked(N).ok_or("truncated count packet")?;
    *bytes = rest;
    Ok(field.try_into().unwrap())
}

#[derive(Clone, Copy, Default)]
struct History {
    mode: Option<usize>,
    words: [i64; 2],
    len: usize,
}

impl History {
    fn prediction(self) -> Option<i64> {
        project(self.mode?, &self.words[2 - self.len..])
    }

    fn push(&mut self, value: i64) {
        self.words = [self.words[1], value];
        self.len = (self.len + 1).min(if self.mode == Some(0) { 1 } else { 2 });
    }

    fn start(&mut self, mode: usize) {
        self.mode = Some(mode);
        self.len = 0;
    }

    fn write(self, bytes: &mut Vec<u8>) {
        bytes.push(self.mode.map_or(0, |id| id as u8 + 1));
        bytes.push(self.len as u8);
        for word in &self.words[2 - self.len..] {
            bytes.extend(word.to_le_bytes());
        }
    }

    fn read(bytes: &mut &[u8]) -> Wire<Self> {
        let [mode, len] = take(bytes)?;
        let max = match mode {
            0 => 0,
            1 => 1,
            2 | 3 => 2,
            _ => return Err("unknown checkpoint predictor"),
        };
        if len > max {
            return Err("wrong checkpoint history length");
        }
        let mut h = Self {
            mode: usize::from(mode).checked_sub(1),
            ..Self::default()
        };
        for _ in 0..len {
            h.push(i64::from_le_bytes(take(bytes)?));
        }
        Ok(h)
    }

    fn encode(&mut self, mode: usize, value: Option<i64>, bytes: &mut Vec<u8>) {
        let Some(value) = value else {
            self.len = 0;
            bytes.push(GAP);
            return;
        };
        let literal = if self.mode != Some(mode) {
            self.start(mode);
            Some(RESTART + mode as u8)
        } else {
            let residual = self.prediction().map(|p| i128::from(value) - i128::from(p));
            if let Some(d) = residual.filter(|d| (-HALF..=HALF).contains(d)) {
                bytes.push((d + HALF) as u8);
                None
            } else {
                Some(LITERAL)
            }
        };
        if let Some(tag) = literal {
            bytes.push(tag);
            bytes.extend(value.to_le_bytes());
        }
        self.push(value);
    }

    fn decode(&mut self, bytes: &mut &[u8]) -> Wire<Option<i64>> {
        let [tag] = take(bytes)?;
        let word = match tag {
            GAP => {
                self.len = 0;
                return Ok(None);
            }
            RESTART.. => {
                let word = i64::from_le_bytes(take(bytes)?);
                self.start(usize::from(tag - RESTART));
                word
            }
            LITERAL if self.mode.is_some() => i64::from_le_bytes(take(bytes)?),
            LITERAL => return Err("literal before predictor start"),
            delta => {
                let p = self.prediction().ok_or("residual without native history")?;
                (i128::from(p) + i128::from(delta) - HALF)
                    .try_into()
                    .map_err(|_| "count outside signed word")?
            }
        };
        self.push(word);
        Ok(Some(word))
    }
}

const STREAM: u8 = 0;
const CHECKPOINT: u8 = 1;
const RAW: u8 = 2;

#[derive(Clone, Copy, PartialEq, Eq)]
struct Stamp {
    generation: u32,
    slot: u16,
}

fn envelope(kind: u8, stamp: Stamp, count: usize) -> Vec<u8> {
    let mut bytes = vec![kind];
    bytes.extend(stamp.generation.to_le_bytes());
    bytes.extend(stamp.slot.to_le_bytes());
    bytes.extend(u16::try_from(count).unwrap().to_le_bytes());
    bytes
}

fn receive(mut bytes: &[u8], expected: Stamp) -> Wire<Vec<Option<i64>>> {
    let [kind] = take(&mut bytes)?;
    let stamp = Stamp {
        generation: u32::from_le_bytes(take(&mut bytes)?),
        slot: u16::from_le_bytes(take(&mut bytes)?),
    };
    let count = usize::from(u16::from_le_bytes(take(&mut bytes)?));
    if stamp != expected {
        return Err("wrong meter generation or slot");
    }
    if count > super::LIMIT {
        return Err("too many count records");
    }
    let mut history = match kind {
        STREAM | RAW => History::default(),
        CHECKPOINT => History::read(&mut bytes)?,
        _ => return Err("unknown count frame"),
    };
    let mut values = Vec::with_capacity(count);
    for _ in 0..count {
        values.push(if kind == RAW {
            match take(&mut bytes)? {
                [0] => None,
                [1] => Some(i64::from_le_bytes(take(&mut bytes)?)),
                _ => return Err("wrong raw presence tag"),
            }
        } else {
            history.decode(&mut bytes)?
        });
    }
    if !bytes.is_empty() {
        return Err("trailing count bytes");
    }
    Ok(values)
}

struct Stream {
    bytes: Vec<u8>,
    checkpoint: History,
    boundary: usize,
}

fn send(data: &[Option<i64>], cut: usize, start: Stamp) -> Stream {
    let meter = Meter {
        source: "reconnect",
        unit: "count",
        cadence: "slot",
        span: 1,
    };
    let mut session = Session::new(meter);
    let mut history = History::default();
    let mut result = Stream {
        bytes: envelope(STREAM, start, data.len()),
        checkpoint: history,
        boundary: 0,
    };
    for (tick, &value) in data.iter().enumerate() {
        if tick == cut {
            result.checkpoint = history;
            result.boundary = result.bytes.len();
        }
        history.encode(
            session.forecast().model.unwrap_or(0),
            value,
            &mut result.bytes,
        );
        session.push(Sample { meter, tick, value }).unwrap();
    }
    result
}

fn raw(stamp: Stamp, data: &[Option<i64>]) -> Vec<u8> {
    let mut bytes = envelope(RAW, stamp, data.len());
    for value in data {
        bytes.push(u8::from(value.is_some()));
        if let Some(word) = value {
            bytes.extend(word.to_le_bytes());
        }
    }
    bytes
}

#[derive(Debug, PartialEq, Eq)]
struct Bill {
    bytes: usize,
    updates: usize,
}

fn measure(data: &[Option<i64>], cut: usize) -> Wire<[Bill; 3]> {
    let Some(expected) = data.get(cut..).filter(|rows| !rows.is_empty()) else {
        return Err("reconnect slot must address an input row");
    };
    let start = Stamp {
        generation: GENERATION,
        slot: 0,
    };
    let stamp = Stamp {
        slot: u16::try_from(cut).unwrap(),
        ..start
    };
    let stream = send(data, cut, start);
    let mut resume = envelope(CHECKPOINT, stamp, expected.len());
    stream.checkpoint.write(&mut resume);
    resume.extend(&stream.bytes[stream.boundary..]);
    let raw = raw(stamp, expected);
    let replayed = receive(&stream.bytes, start)?;
    let resumed = receive(&resume, stamp)?;
    let literal = receive(&raw, stamp)?;
    assert_eq!(replayed, data);
    assert_eq!(resumed, expected);
    assert_eq!(literal, expected);
    Ok([
        Bill {
            bytes: stream.bytes.len(),
            updates: replayed.len(),
        },
        Bill {
            bytes: resume.len(),
            updates: resumed.len(),
        },
        Bill {
            bytes: raw.len(),
            updates: literal.len(),
        },
    ])
}

fn fixture() -> Vec<Option<i64>> {
    [Some(600); 32]
        .into_iter()
        .chain((0..64).map(|i| Some([6, -5][i % 2])))
        .chain((0..48).map(|i| Some(1000 + 3 * i)))
        .chain([None, Some(0), Some(i64::MIN), Some(i64::MAX)])
        .collect()
}

pub(super) fn run(args: &[String]) -> Result<(), Box<dyn Error>> {
    let (data, cuts) = match args {
        [] => {
            let data = fixture();
            let last = data.len() - 1;
            (data, [56, last])
        }
        [file] => {
            let data = read_counts(file)?;
            let last = data.len().saturating_sub(1);
            let middle = data.len() / 2;
            (data, [middle, last])
        }
        [file, cut] => {
            let data = read_counts(file)?;
            let cut = cut.parse()?;
            let [prefix, checkpoint, raw] = measure(&data, cut)?;
            announce(cut, data.len(), [prefix, checkpoint, raw]);
            return Ok(());
        }
        _ => return Err("usage: session --reconnect [FILE [SLOT]]".into()),
    };
    for cut in cuts {
        announce(cut, data.len(), measure(&data, cut)?);
    }
    Ok(())
}

fn announce(cut: usize, slots: usize, [prefix, checkpoint, raw]: [Bill; 3]) {
    println!(
        "generation={GENERATION} next_slot={cut} slots={slots} verified_suffix={} prefix={prefix:?} checkpoint={checkpoint:?} raw={raw:?}",
        slots - cut
    );
}

#[cfg(test)]
#[path = "reconnect_tests.rs"]
mod tests;
