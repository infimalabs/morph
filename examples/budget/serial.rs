//! One local byte stream, two sources. The return path carries trusted receipts.
use super::{Rule, Sharing, Zero};

#[path = "alarm.rs"]
pub(super) mod alarm;

const END: u8 = 0x7e;
const ESC: u8 = 0x7d;
const MASK: u8 = 0x20;
const HEADER: usize = 3; // stream ID, then a little-endian byte offset

fn encode(wire: &mut Vec<u8>, id: usize, offset: u16, payload: &[u8]) {
    for byte in [id as u8]
        .into_iter()
        .chain(offset.to_le_bytes())
        .chain(payload.iter().copied())
    {
        match byte {
            END | ESC => wire.extend([ESC, byte ^ MASK]),
            _ => wire.push(byte),
        }
    }
    wire.push(END);
}

fn octet(body: &mut &[u8]) -> Result<u8, &'static str> {
    let (&byte, rest) = body.split_first().ok_or("short frame")?;
    *body = rest;
    if byte != ESC {
        return Ok(byte);
    }
    let (&escaped, rest) = body.split_first().ok_or("dangling escape")?;
    *body = rest;
    match escaped ^ MASK {
        byte @ (END | ESC) => Ok(byte),
        _ => Err("bad escape"),
    }
}

// Only a complete, in-order frame advances the input or either output.
#[derive(Default)]
struct Receiver([Vec<u8>; 2]);

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct Receipt {
    id: usize,
    through: usize,
}

impl Receiver {
    fn receive(&mut self, stream: &mut &[u8]) -> Result<Receipt, &'static str> {
        let end = stream.iter().position(|&x| x == END).ok_or("incomplete")?;
        let mut body = &stream[..end];
        let id = usize::from(octet(&mut body)?);
        let offset = usize::from(u16::from_le_bytes([octet(&mut body)?, octet(&mut body)?]));
        let out = self.0.get_mut(id).ok_or("unknown stream")?;
        if offset != out.len() || body.is_empty() {
            return Err("unexpected offset or empty payload");
        }
        while !body.is_empty() {
            match octet(&mut body) {
                Ok(byte) => out.push(byte),
                Err(error) => {
                    out.truncate(offset);
                    return Err(error);
                }
            }
        }
        *stream = &stream[end + 1..];
        Ok(Receipt {
            id,
            through: out.len(),
        })
    }
}

struct Sender<'a> {
    input: [&'a [u8]; 2],
    confirmed: [usize; 2],
    pending: Option<Receipt>,
    sharing: Sharing,
    chunk: usize,
    bound: usize,
    remaining: usize,
}

impl<'a> Sender<'a> {
    fn new(
        input: [&'a [u8]; 2],
        chunk: usize,
        remaining: usize,
        bytes: bool,
    ) -> Result<Self, &'static str> {
        let max = usize::from(u16::MAX);
        if !(1..=max).contains(&chunk) || input.iter().any(|s| s.len() > max) {
            return Err("need a positive 16-bit chunk and 16-bit stream lengths");
        }
        // Stream IDs 0 and 1 and the terminator each take one byte. The
        // offset and payload may double. Check the common cap before picking.
        let bound = (chunk + HEADER - 1)
            .checked_mul(2)
            .and_then(|n| n.checked_add(2))
            .ok_or("frame bound overflow")?;
        let rule = if bytes {
            Rule::Owed(bound as u64)
        } else {
            Rule::Turns
        };
        Ok(Self {
            input,
            confirmed: [0; 2],
            pending: None,
            sharing: Sharing::with(rule, 2, 0, Zero::Kept),
            chunk,
            bound,
            remaining,
        })
    }

    // Appending is transmission here. Settle on bytes written, not on receipt.
    fn send(&mut self, wire: &mut Vec<u8>) -> Result<Option<usize>, &'static str> {
        if self.pending.is_some() {
            return Err("awaiting receipt");
        }
        let [a, b] = std::array::from_fn(|i| self.confirmed[i] < self.input[i].len());
        let ends = match (a, b) {
            (false, false) => return Ok(None),
            (true, true) => [1, 2],
            (true, false) => [2, 2],
            (false, true) => [0, 2],
        };
        if self.remaining < self.bound {
            return Err("cannot reserve a frame");
        }
        let id = self.sharing.pick(&ends).ok_or("reservation refused")?;
        let start = self.confirmed[id];
        let through = self.input[id].len().min(start + self.chunk);
        let before = wire.len();
        encode(wire, id, start as u16, &self.input[id][start..through]);
        let cost = wire.len() - before;
        self.remaining -= cost;
        self.pending = Some(Receipt { id, through });
        self.sharing
            .charge(&ends, id, cost as u64)
            .expect("two bounded streams");
        Ok(Some(id))
    }

    fn confirm(&mut self, receipt: Receipt) -> bool {
        if self.pending != Some(receipt) {
            return false;
        }
        self.confirmed[receipt.id] = receipt.through;
        self.pending = None;
        true
    }
}

const CHUNK: usize = 4;
const INPUT: [&[u8]; 2] = [
    &[END, ESC, END, ESC, END, ESC, END, ESC, END, ESC, END, ESC],
    b"\x00\xffplain data here",
];
const ALLOWANCE: usize = 82;

pub(super) fn run() -> Result<(), &'static str> {
    for bytes in [true, false] {
        let mut sender = Sender::new(INPUT, CHUNK, ALLOWANCE, bytes)?;
        let mut receiver = Receiver::default();
        let mut wire = Vec::with_capacity(sender.bound);
        let mut spent = [0; 2];
        let name = if bytes { "bytes" } else { "turns" };
        println!("{name}: stream  reserved  sent  cumulative octets");
        while let Some(id) = sender.send(&mut wire)? {
            spent[id] += wire.len();
            println!(
                "{id:>13}  {:>8}  {:>4}  {spent:?}",
                sender.bound,
                wire.len()
            );
            let receipt = receiver.receive(&mut wire.as_slice())?;
            assert!(sender.confirm(receipt));
            wire.clear();
        }
        assert_eq!(receiver.0, INPUT);
        println!("verified both streams; {} octets left", sender.remaining);
    }
    Ok(())
}

#[cfg(test)]
#[path = "serial_tests.rs"]
mod tests;
