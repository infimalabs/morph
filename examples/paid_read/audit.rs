//! Two agreeing bench reads are not two independent measurements.

use morph::{
    credit::{Credit, Share},
    paid_read::price_read,
};

#[path = "audit_replay.rs"]
mod replay;
#[cfg(test)]
#[path = "audit_tests.rs"]
mod tests;

const PHASE: usize = 16;
const FRAMES: usize = 3 * PHASE;
const AUDIT_CAP: usize = 18;
const AUDIT_FEE: usize = 1;
const SWITCH_FEE: usize = 1;
const WRONG: usize = 8;
const HOLD: usize = 2;
const TIMELY: u64 = 5;
const LATE: u64 = 2;
const MAX_DELAY: usize = 5;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Domain {
    Bench,
    Direct,
    Witness,
}

#[derive(Clone, Copy)]
struct Receipt {
    id: usize,
    arrival: usize,
    domain: Domain,
    value: bool,
}

impl Receipt {
    fn read(self, id: usize, now: usize, domain: Domain) -> Option<bool> {
        (self.id == id && self.domain == domain && self.arrival <= now).then_some(self.value)
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Arm {
    Hold,
    Fixed(bool),
    Agreement,
    Audited,
    Direct,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct Issue {
    primary: bool,
    decision: Option<bool>,
    audit: bool,
    read: bool,
    switch: bool,
    label: Option<bool>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct Host {
    arm: Arm,
    fee: usize,
    credit: Credit,
    remaining: usize,
    latest: Option<(usize, bool)>, // Newest audited action ID and bench mismatch.
    enabled: bool,
    issues: Vec<Issue>, // Indexed by immutable action ID.
}

impl Host {
    fn new(arm: Arm, fee: usize) -> Self {
        Self {
            arm,
            fee,
            credit: Credit::from_bits(0),
            remaining: AUDIT_CAP,
            latest: None,
            enabled: false,
            issues: Vec::new(),
        }
    }

    fn settle(&mut self, label: Receipt, now: usize) {
        let Some(issue) = self.issues.get_mut(label.id) else {
            return;
        };
        if !issue.audit || issue.label.is_some() {
            return;
        }
        let Some(truth) = label.read(label.id, now, Domain::Witness) else {
            return;
        };
        issue.label = Some(truth);
        if self.latest.is_none_or(|(id, _)| id < label.id) {
            self.latest = Some((label.id, truth != issue.primary));
        }
    }

    fn issue(&mut self, bench: [Receipt; 2], available: bool, acquire: impl FnOnce() -> Receipt) {
        let id = self.issues.len();
        let primary = bench[0].read(id, id, Domain::Bench).unwrap();
        let uncertain = match self.arm {
            Arm::Audited => self.latest.is_some_and(|(_, mismatch)| mismatch),
            // This intentionally treats agreement within one domain as validation.
            Arm::Agreement => bench[1].read(id, id, Domain::Bench) != Some(primary),
            Arm::Hold | Arm::Fixed(false) => false,
            Arm::Fixed(true) | Arm::Direct => true,
        };
        let enabled = match self.arm {
            Arm::Audited | Arm::Agreement => uncertain && worthwhile(self.fee),
            Arm::Fixed(use_direct) => use_direct,
            Arm::Direct => true,
            Arm::Hold => false,
        };
        let switch = self.enabled != enabled;
        self.enabled = enabled;
        let read = enabled && available;
        let decision = if read {
            acquire().read(id, id, Domain::Direct)
        } else {
            (!uncertain).then_some(primary)
        };
        let grant;
        (grant, self.credit) = self.credit.grant(1, Share::of(3, 5).unwrap());
        let audit = grant == 1 && self.remaining > 0;
        self.remaining -= usize::from(audit);
        self.issues.push(Issue {
            primary,
            decision,
            audit,
            read,
            switch,
            label: None,
        });
    }
}

fn worthwhile(fee: usize) -> bool {
    // Equal prior odds on whether the bench is wrong; columns trust, reverse,
    // hold. Among permitted reads, each world has five timely and two late.
    let (wrong, hold) = (WRONG as u64, HOLD as u64);
    let rows = [
        [0, TIMELY * wrong, TIMELY * hold],
        [TIMELY * wrong, 0, TIMELY * hold],
        [LATE * wrong, LATE * wrong, 2 * LATE * hold],
    ];
    price_read(&rows, 2 * (TIMELY + LATE), fee as u64)
        .unwrap()
        .buy
}

pub(super) fn demo() {
    replay::demo();
}
