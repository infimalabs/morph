//! Two fixed issue slots per held snapshot. A pair probes both slots even on a timeout.
use super::{
    Case, Clock, Desk, Error, MISTAKE, Mark, Reply, Snapshot, Tap, Tick, Write, input, io,
};
use morph::credit::{Credit, Share};

const SECOND: Tick = 1;
const ALLOTMENT: u64 = 3;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Plan {
    Skip,
    Age,
    Ask,
    Pair,
    Early,
}

impl Plan {
    fn parse(name: &str) -> Result<Self, &'static str> {
        match name {
            "skip" => Ok(Self::Skip),
            "age" => Ok(Self::Age),
            "ask" => Ok(Self::Ask),
            "pair" => Ok(Self::Pair),
            "early" => Ok(Self::Early),
            _ => Err("expected skip, age, ask, pair or early"),
        }
    }

    fn reserve(self) -> u64 {
        match self {
            Self::Skip => 0,
            Self::Age => 1,
            Self::Ask | Self::Pair | Self::Early => 2,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ResultAtCut {
    Fresh(Mark),
    Stale,
    Late,
    Missing,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Receipt {
    id: usize,
    tap: Tap,
    issue: Tick,
    arrival: Option<Tick>,
    result: ResultAtCut,
}

impl ResultAtCut {
    fn position(self) -> Option<usize> {
        match self {
            Self::Fresh(Mark::Slot(slot)) => slot,
            _ => None,
        }
    }
}

fn assess(
    mut clock: Clock,
    tap: Tap,
    issue: Tick,
    port: super::Delivery,
    sample: impl FnOnce() -> Mark,
) -> ResultAtCut {
    if tap == Tap::Age {
        clock.deadline = clock.epoch + SECOND;
    }
    match clock.receive(issue, port, sample) {
        Reply::Fresh(_, mark) => ResultAtCut::Fresh(mark),
        Reply::Stale { .. } => ResultAtCut::Stale,
        Reply::Missing if port.is_some() => ResultAtCut::Late,
        Reply::Missing => ResultAtCut::Missing,
    }
}

// Only the plant has access to the unopened ports and job list. Replay
// drains late replies for accounting but never releases their payload.
fn read(snapshot: &Snapshot, clock: Clock, id: usize, tap: Tap, issue: Tick) -> Receipt {
    let port = snapshot.ports[tap as usize];
    Receipt {
        id,
        tap,
        issue,
        arrival: port.and_then(|(lag, _)| issue.checked_add(lag)),
        result: assess(clock, tap, issue, port, || {
            snapshot.sample(clock.epoch, tap)
        }),
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct Bounds {
    yes: usize,
    possible: usize,
}

impl Bounds {
    fn add(&mut self, outcome: Option<bool>) {
        self.yes += usize::from(outcome == Some(true));
        self.possible += usize::from(outcome != Some(false));
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Order {
    id: usize,
    plan: Plan,
    slots: [Option<Receipt>; 2],
}

impl Order {
    fn priority_at(&self, clock: Clock) -> Option<Tick> {
        match self.plan {
            Plan::Early => Some(clock.epoch),
            Plan::Pair => Some(clock.epoch + SECOND),
            Plan::Ask if matches!(self.slots[0]?.result, ResultAtCut::Fresh(_)) => {
                Some(clock.epoch + SECOND)
            }
            _ => None,
        }
    }

    fn positions(&self) -> [Option<usize>; 2] {
        self.slots.map(|slot| slot?.result.position())
    }

    fn review(&self) -> bool {
        matches!(self.positions(), [Some(a), Some(b)] if a == b)
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct Meter {
    credit: Credit,
    bank: u64,
    remaining: u64,
    requests: usize,
    pending: Option<Order>,
    fees: u128,
    counts: [Bounds; 3], // age, priority at +1, both
}

impl Meter {
    fn new(cap: u64) -> Self {
        Self {
            credit: Credit::EVEN,
            bank: 0,
            remaining: cap,
            requests: 0,
            pending: None,
            fees: 0,
            counts: [Bounds::default(); 3],
        }
    }

    fn open(&mut self, want: Plan) -> Plan {
        self.open_with(want, 0)
    }

    // A matched experiment may decline to spend returned slots. They
    // remain in the real balance; never charge an unissued attempt.
    fn open_with(&mut self, want: Plan, withheld: u64) -> Plan {
        assert!(self.pending.is_none());
        let (grant, credit) = self.credit.grant(ALLOTMENT, Share::of(1, 1).unwrap());
        self.credit = credit;
        self.bank += grant;
        let plan = if want.reserve() <= self.remaining.min(self.bank) - withheld {
            want
        } else {
            Plan::Skip
        };
        self.remaining -= plan.reserve();
        self.bank -= plan.reserve();
        self.requests += 1;
        self.pending = Some(Order {
            id: self.requests,
            plan,
            slots: [None; 2],
        });
        plan
    }

    fn issue(&mut self, desk: &Desk, jobs: &Snapshot) {
        let order = self.pending.unwrap();
        if order.plan == Plan::Skip {
            return;
        }
        let clock = desk.clock;
        let age = read(jobs, clock, order.id, Tap::Age, clock.epoch);
        self.accept(age, desk.fees[0].unwrap());
        if let Some(at) = self.pending.unwrap().priority_at(clock) {
            let priority = read(jobs, clock, order.id, Tap::Priority, at);
            self.accept(priority, desk.fees[1].unwrap());
        }
    }

    // A timeout also closes an attempted slot. No event for an unbought port.
    fn accept(&mut self, reply: Receipt, fee: u16) {
        let Some(order) = &mut self.pending else {
            return;
        };
        if order.id != reply.id || order.slots[reply.tap as usize].is_some() {
            return;
        }
        order.slots[reply.tap as usize] = Some(reply);
        self.fees += u128::from(fee);
    }

    fn close(&mut self) -> Order {
        let order = self.pending.take().unwrap();
        let used = order.slots.iter().flatten().count() as u64;
        let refund = order.plan.reserve() - used;
        self.bank += refund;
        self.remaining += refund;
        let [a, b] = order
            .slots
            .map(|r| r.map(|r| matches!(r.result, ResultAtCut::Fresh(_))));
        let b = if order.plan == Plan::Early { None } else { b };
        let joint = match (a, b) {
            (Some(false), _) | (_, Some(false)) => Some(false),
            (Some(true), Some(true)) => Some(true),
            _ => None,
        };
        for (bound, outcome) in self.counts.iter_mut().zip([a, b, joint]) {
            bound.add(outcome);
        }
        order
    }
}

#[path = "paired_replay.rs"]
mod replay;
pub(crate) use replay::cli;
#[cfg(test)]
#[path = "paired_tests.rs"]
mod tests;
#[path = "paired_tune.rs"]
mod tune;
