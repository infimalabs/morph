//! Exact in-process frames; timestamps and fault injection belong to the tape.
use super::{Clock, Phase, menu::Position};

pub(super) type Stamp = [u8; 2]; // generation, checkpoint

pub(super) const Y: u8 = 1;
pub(super) const Z: u8 = 2;
pub(super) const EMPTY: u8 = u8::MAX;
pub(super) const DENIED: u8 = EMPTY - 1;

const RESIDUE_BITS: u8 = 2;
const PARITY_BITS: u8 = 1;
const COMPACT_Z_SHIFT: u8 = RESIDUE_BITS + PARITY_BITS;
const RAW_Z_SHIFT: u8 = 2 * RESIDUE_BITS;
const RESIDUE_MASK: u8 = (1 << RESIDUE_BITS) - 1;
const COMPACT_LIMIT: u8 = 1 << (COMPACT_Z_SHIFT + PARITY_BITS);
const RAW_LIMIT: u8 = 1 << (RAW_Z_SHIFT + RESIDUE_BITS);

#[derive(Clone, Copy)]
pub(super) enum Format {
    Old,
    Ready,
    Raw,
}

pub(super) fn missing(phase: Phase) -> u8 {
    match phase {
        Phase::P => Z,
        Phase::Q => Y | Z,
    }
}

pub(super) fn checkpoint(
    [epoch, id]: Stamp,
    phase: Phase,
    [x, y, z]: [u8; 3],
    format: Format,
) -> [u8; 4] {
    let (tag, value) = match format {
        Format::Old => (
            0,
            x | if phase == Phase::P {
                (y & 1) << RESIDUE_BITS
            } else {
                0
            },
        ),
        Format::Ready => (
            1,
            x | ((y & 1) << RESIDUE_BITS) | ((z & 1) << COMPACT_Z_SHIFT),
        ),
        Format::Raw => (2, x | (y << RESIDUE_BITS) | (z << RAW_Z_SHIFT)),
    };
    [epoch, id, tag * 2 + u8::from(phase == Phase::Q), value]
}

pub(super) fn open(
    [epoch, id, header, value]: [u8; 4],
    expanded: bool,
) -> Option<(Stamp, Phase, Position)> {
    let phase = if header & 1 == 0 { Phase::P } else { Phase::Q };
    let old_limit = 1 << (RESIDUE_BITS + u8::from(phase == Phase::P));
    let (parities, complete) = match header / 2 {
        0 if value < old_limit => (value >> RESIDUE_BITS, false),
        1 if value < COMPACT_LIMIT => (value >> RESIDUE_BITS, true),
        2 if value < RAW_LIMIT => (
            ((value >> RESIDUE_BITS) & Y) | ((value >> (RAW_Z_SHIFT - PARITY_BITS)) & Z),
            true,
        ),
        _ => return None,
    };
    let label = Clock {
        phase,
        x: value & RESIDUE_MASK,
        parities,
    };
    Some((
        [epoch, id],
        phase,
        Position::open(label, complete, expanded)?,
    ))
}

pub(super) type Ticket = [u8; 4]; // generation, checkpoint, request ID, fields
pub(super) type Reply = [u8; 5]; // echoed ticket, outcome or parity bits

pub(super) fn ticket([epoch, id]: Stamp, request: u8, phase: Phase) -> Ticket {
    [epoch, id, request, missing(phase)]
}

pub(super) struct Source([u8; 3]); // stored generation, checkpoint, packed mask and bits

impl Source {
    pub(super) fn seal([epoch, id]: Stamp, phase: Phase, [_, y, z]: [u8; 3]) -> Self {
        let mask = missing(phase);
        let parities = (y & 1) | ((z & 1) << 1);
        Self([epoch, id, (mask << 2) | (parities & mask)])
    }

    pub(super) fn retained(&self) -> usize {
        self.0.len()
    }

    pub(super) fn serve(&self, [epoch, id, nonce, fields]: Ticket, allowed: bool) -> Reply {
        let [sealed_epoch, sealed_id, value] = self.0;
        let bits = if allowed && [epoch, id, fields] == [sealed_epoch, sealed_id, value >> 2] {
            value & (Y | Z)
        } else {
            DENIED
        };
        [epoch, id, nonce, fields, bits]
    }
}
