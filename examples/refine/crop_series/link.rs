use super::Fallible;

#[path = "../../support/stuffed_frame.rs"]
mod stuffed_frame;

pub(super) const BYTES_PER_TURN: usize = 64;

#[derive(Clone, Copy)]
pub(super) enum Kind {
    Summary,
    Request,
    Reply,
}

#[derive(Default, Debug, PartialEq, Eq)]
pub(super) struct Bill {
    pub(super) bytes: [usize; 3],
    pub(super) frames: [usize; 3],
    pub(super) escapes: usize,
    pub(super) turns: u64,
}

#[derive(Default)]
pub(super) struct Link {
    pub(super) free: u64,
    pub(super) bill: Bill,
}

pub(super) struct Frame {
    pub(super) arrival: u64,
    wire: Vec<u8>,
}

impl Link {
    // One FIFO half-duplex link. Every frame starts on a fresh turn;
    // otherwise-unused space on its last turn is not reallocated.
    pub(super) fn send(&mut self, at: u64, kind: Kind, body: &[u8]) -> Frame {
        let mut wire = Vec::with_capacity(body.len() + 1);
        stuffed_frame::encode(&mut wire, body.iter().copied());
        self.bill.bytes[kind as usize] += wire.len();
        self.bill.frames[kind as usize] += 1;
        self.bill.escapes += wire.len() - body.len() - 1;
        let turns = wire.len().div_ceil(BYTES_PER_TURN) as u64;
        self.bill.turns += turns;
        self.free = self.free.max(at) + turns;
        Frame {
            arrival: self.free,
            wire,
        }
    }
}

impl Frame {
    pub(super) fn read(self) -> Fallible<Vec<u8>> {
        let mut body = self
            .wire
            .strip_suffix(&[stuffed_frame::END])
            .ok_or("unfinished frame")?;
        let mut decoded = Vec::with_capacity(body.len());
        while !body.is_empty() {
            decoded.push(stuffed_frame::octet(&mut body)?);
        }
        Ok(decoded)
    }
}
