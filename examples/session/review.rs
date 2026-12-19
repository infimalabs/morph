//! Price a law review using only matched, delivered outcomes for issued targets.

#[path = "review_replay.rs"]
mod replay;
#[cfg(test)]
#[path = "review_tests.rs"]
mod tests;

use super::{Meter, cost};

const KEEP_FOR: usize = 4;
const SWITCH: u64 = 2;
const POINT: u64 = 1;
const CARRY: u64 = 1;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Mode {
    Persist,
    Law,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Policy {
    Persist,
    Fixed(Mode, usize),
    Every,
    Paid,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct Stamp {
    meter: Meter<'static>,
    epoch: u16,
    target: usize,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct Pair {
    persist: Option<i64>,
    law: Option<i64>,
}

impl Pair {
    fn select(self, mode: Mode) -> Option<i64> {
        match mode {
            Mode::Persist => self.persist,
            Mode::Law => self.law,
        }
    }
}

#[derive(Clone, Copy)]
struct Receipt {
    stamp: Stamp,
    arrival: usize,
    value: i64,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct Issued {
    stamp: Stamp,
    pair: Pair,
    mode: Mode,
    reviewed: bool,
    switched: bool,
}

#[derive(Debug, Eq, PartialEq)]
struct Desk {
    policy: Policy,
    mode: Mode,
    price: u64,
    epoch: u16,
    meter: Meter<'static>,
    pending: [Option<(Stamp, [i64; 2])>; KEEP_FOR],
    gain: i64,
    fresh: bool,
}

impl Desk {
    fn new(policy: Policy, price: u64, meter: Meter<'static>, epoch: u16) -> Self {
        let mode = match policy {
            Policy::Fixed(start, _) => start,
            _ => Mode::Persist,
        };
        Self {
            policy,
            mode,
            price,
            epoch,
            meter,
            pending: [None; KEEP_FOR],
            gain: 0,
            fresh: false,
        }
    }

    fn begin(&mut self, now: usize) {
        // A target expires before the same slot is reused four clocks later.
        self.pending[now % KEEP_FOR] = None;
    }

    fn receive(&mut self, receipt: Receipt, now: usize) -> bool {
        let pending = &mut self.pending[receipt.stamp.target % KEEP_FOR];
        let Some((stamp, [persist, law])) = *pending else {
            return false;
        };
        if stamp != receipt.stamp || receipt.arrival > now {
            return false;
        }
        *pending = None;
        self.gain +=
            cost(Some(persist), receipt.value) as i64 - cost(Some(law), receipt.value) as i64;
        self.fresh = true;
        true
    }

    fn issue(&mut self, target: usize, pair: Pair) -> Issued {
        let favored = match self.gain.cmp(&0) {
            std::cmp::Ordering::Greater => Mode::Law,
            std::cmp::Ordering::Less => Mode::Persist,
            std::cmp::Ordering::Equal => self.mode,
        };
        let reviewed = self.fresh
            && match self.policy {
                Policy::Persist | Policy::Fixed(_, 0) => false,
                Policy::Fixed(_, period) => target.is_multiple_of(period),
                Policy::Every => true,
                Policy::Paid => {
                    favored != self.mode && self.gain.unsigned_abs() > self.price + SWITCH
                }
            };
        let switched = reviewed && favored != self.mode;
        if reviewed {
            self.mode = favored;
            self.gain = 0;
            self.fresh = false;
        }
        let stamp = Stamp {
            meter: self.meter,
            epoch: self.epoch,
            target,
        };
        if !matches!(self.policy, Policy::Persist | Policy::Fixed(_, 0))
            && let (Some(p), Some(l)) = (pair.persist, pair.law)
        {
            self.pending[target % KEEP_FOR] = Some((stamp, [p, l]));
        }
        Issued {
            stamp,
            pair,
            mode: self.mode,
            reviewed,
            switched,
        }
    }

    fn carry(&self) -> usize {
        self.pending.iter().flatten().count()
    }
}

pub(super) fn demo() {
    replay::demo();
}
