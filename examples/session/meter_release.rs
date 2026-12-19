//! Release only threshold partitions that leave the exact sum ambiguous.
use super::{EPOCH, MENU, SOURCE, bins, readings};

#[cfg(test)]
#[path = "meter_release_certificate.rs"]
mod certificate;
#[cfg(test)]
#[path = "meter_disclosure_tests.rs"]
mod disclosure_tests;
#[cfg(test)]
#[path = "meter_release_labels.rs"]
mod labels;
#[cfg(test)]
#[path = "meter_release_late.rs"]
mod late;
#[cfg(test)]
#[path = "meter_release_removals.rs"]
mod removals;
#[path = "meter_release_replay.rs"]
mod replay;
#[path = "../support/stuffed_frame.rs"]
mod stuffed;
#[cfg(test)]
#[path = "meter_release_tests.rs"]
mod tests;

// The declared support is native pairs, not occurrences of their totals.
const PAIRS: [[i16; 2]; 8] = [
    [0, 0],
    [1, 0],
    [0, 1],
    [1, 1],
    [2, 1],
    [1, 2],
    [2, 2],
    [3, 2],
];
type Sums = u8;
const WIDTH: usize = 6;

fn support(pairs: &[[i16; 2]]) -> Sums {
    pairs
        .iter()
        .fold(0, |mask, pair| mask | (1 << readings(*pair)[0]))
}

fn yes(cut: u8) -> Sums {
    Sums::MAX.checked_shl(u32::from(cut)).unwrap_or(0)
}

fn splits(sums: Sums, cut: u8) -> [Sums; 2] {
    [sums & !yes(cut), sums & yes(cut)]
}

fn safe(sums: Sums, pending: impl IntoIterator<Item = u8>, candidate: u8) -> bool {
    let mut parts = [0; WIDTH];
    parts[0] = sums;
    let mut length = 1;
    for cut in pending.into_iter().chain([candidate]) {
        let prior = length;
        for i in 0..prior {
            let [lo, hi] = splits(parts[i], cut);
            if lo == 0 || hi == 0 {
                continue;
            }
            if lo.count_ones() < 2 || hi.count_ones() < 2 {
                return false;
            }
            parts[i] = lo;
            parts[length] = hi;
            length += 1;
        }
    }
    sums.count_ones() >= 2
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct Stamp {
    source: u8,
    menu: u8,
    epoch: u16,
}

const STAMP: Stamp = Stamp {
    source: SOURCE,
    menu: MENU,
    epoch: EPOCH,
};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct Packet {
    kind: u8,
    stamp: Stamp,
    id: u8,
    value: u8,
    deadline: u8,
}

impl Packet {
    fn wire(self) -> Vec<u8> {
        let [lo, hi] = self.stamp.epoch.to_le_bytes();
        let mut wire = Vec::with_capacity(9);
        stuffed::encode(
            &mut wire,
            [
                self.kind,
                self.stamp.source,
                self.stamp.menu,
                lo,
                hi,
                self.id,
                self.value,
                self.deadline,
            ],
        );
        wire
    }

    fn read(wire: &[u8]) -> Result<Self, &'static str> {
        let mut body = wire
            .strip_suffix(&[stuffed::END])
            .ok_or("missing terminator")?;
        let mut fields = [0; 8];
        for value in &mut fields {
            *value = stuffed::octet(&mut body)?;
        }
        if !body.is_empty() {
            return Err("extra payload");
        }
        let [kind, source, menu, lo, hi, id, value, deadline] = fields;
        Ok(Self {
            kind,
            stamp: Stamp {
                source,
                menu,
                epoch: u16::from_le_bytes([lo, hi]),
            },
            id,
            value,
            deadline,
        })
    }
}

// These literal symbols do not escape; the whole fixed fixture frame costs two turns.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
enum Reply {
    No = b'N',
    Yes = b'Y',
    Refuse = b'R',
}

impl Reply {
    fn answer(sum: i16, cut: u8) -> Self {
        if sum >= i16::from(cut) {
            Self::Yes
        } else {
            Self::No
        }
    }

    fn read(value: u8) -> Option<Self> {
        match value {
            b'N' => Some(Self::No),
            b'Y' => Some(Self::Yes),
            b'R' => Some(Self::Refuse),
            _ => None,
        }
    }
}

pub(in super::super::super) fn demo() {
    replay::demo();
}
