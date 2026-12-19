//! A host may change future archive rows, never earlier captures or decisions.
use super::{BANDS, Chart, Ends, N, Request};

#[path = "archive_replay.rs"]
mod replay;
#[cfg(test)]
#[path = "archive_tests.rs"]
mod tests;

const STEP: usize = 24;
const RUN: usize = 3 * STEP;
const LOOKBACK: usize = 2;
const LIVE_WAIT: usize = 1;
const DRAIN: usize = 3;
const MISS: u64 = 18;
const WRONG: u64 = 48;
const PROBE: u64 = 2;
const REVIEW: u64 = 2;
const SWITCH: u64 = 4;
const ALIGNED: Request = Request::Alarm(1792, 1920);
const SPLIT: Request = Request::Alarm(1856, 1920);

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Depth {
    Band,
    Fine,
}

impl Depth {
    fn exact(self) -> bool {
        self == Self::Fine
    }
}

#[derive(Clone, Copy)]
struct Row {
    // Source slot, format epoch, depth, then 5 or 13 packed address bits.
    wire: [u8; 6],
}

impl Row {
    fn capture(slot: usize, epoch: u8, depth: Depth, [half, band, offset]: [u8; 3]) -> Self {
        let [lo, hi] = (slot as u16).to_le_bytes();
        let base = half | (band << 1);
        let exact = u8::from(depth.exact());
        let wire = if exact == 0 {
            [lo, hi, epoch, exact, base, 0]
        } else {
            let [low, high] = (u16::from(base) | (u16::from(offset) << 5)).to_le_bytes();
            [lo, hi, epoch, exact, low, high]
        };
        Self { wire }
    }

    fn depth(self) -> Depth {
        if self.wire[3] == 0 {
            Depth::Band
        } else {
            Depth::Fine
        }
    }

    fn stamp(self) -> [u8; 3] {
        self.wire[..3].try_into().unwrap()
    }

    fn bytes(self) -> u64 {
        5 + u64::from(self.depth().exact())
    }

    fn answer(
        self,
        view: &Chart<'_>,
        goal: Request,
        cap: Depth,
        suffix: Option<Suffix>,
    ) -> Option<u64> {
        let address = u16::from_le_bytes([self.wire[4], self.wire[5]]);
        let mut path = [(address & 1) as u8, ((address >> 1) & 15) as u8, 0];
        let extra = if cap == Depth::Band {
            None
        } else if self.depth().exact() {
            Some((address >> 5) as u8)
        } else {
            suffix.filter(|s| s.stamp() == self.stamp()).map(|s| s.0[3])
        };
        let len = if let Some(d) = extra {
            path[2] = d;
            3
        } else {
            2
        };
        goal.answer(view.support(&path[..len])?)
    }
}

#[derive(Clone, Copy)]
struct Suffix([u8; 4]);

impl Suffix {
    fn stamp(self) -> [u8; 3] {
        self.0[..3].try_into().unwrap()
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Reply {
    Timely,
    Late,
    Stale,
    Silent,
}

impl Reply {
    fn schedule(self, offset: u8, stamp: [u8; 3]) -> Option<(usize, Suffix)> {
        if self == Self::Silent {
            return None;
        }
        let [lo, hi, epoch] = stamp;
        let epoch = if self == Self::Stale {
            epoch.wrapping_add(1)
        } else {
            epoch
        };
        let delay = if self == Self::Late { DRAIN } else { LIVE_WAIT };
        Some((delay, Suffix([lo, hi, epoch, offset])))
    }
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
struct Bill {
    rows: u64,
    request: u64,
    suffix: u64,
    probes: u64,
    reviews: u64,
    switches: u64,
    live: u64,
    archive: u64,
    refused: u64,
    late: u64,
    silent: u64,
}

impl Bill {
    fn total(self) -> u64 {
        self.rows
            + self.request
            + self.suffix
            + PROBE * self.probes
            + REVIEW * self.reviews
            + SWITCH * self.switches
            + self.live
            + self.archive
    }
}

pub(super) fn run() {
    let ends = Ends::new(N / 2, [[0.5; BANDS / 2]; 2]);
    replay::demo(&ends.view());
}
