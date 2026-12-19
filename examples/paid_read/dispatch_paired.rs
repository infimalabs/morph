//! A finite paired replay prices a dispatch trial on its own queue.
use super::{A, ACK, Credit, Desk, FEE, Job, MISS, Rule, SendSlot, burst};
use std::collections::VecDeque;

#[path = "dispatch_guarded.rs"]
mod guarded_dispatch;
pub(super) use guarded_dispatch::demo as guarded;
#[path = "dispatch_rejoin.rs"]
mod rejoin;
pub(super) use rejoin::demo as rejoin_demo;

#[cfg(test)]
#[path = "dispatch_paired_tests.rs"]
mod tests;

const END: usize = 10;
const REPLY_TICK: usize = 1;
const TAIL_TICK: usize = 2;
const TAIL: Job = Job {
    id: 3,
    lane: A,
    express: false,
    submitted: TAIL_TICK,
    due: 7,
    payload: *b"D!",
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Trial {
    Never,
    Side,
    Shared,
}

#[derive(Clone, Copy, Debug)]
struct Tape {
    single: bool,
    urgent_b: bool,
    tail: bool,
    probe_at: Option<usize>,
    first_ack_lag: Option<usize>,
    repeat_ack: bool,
    order: [usize; 2], // even ticks: <=2 receipts; odd ticks: <=3
}

const EARLY_A: Tape = Tape {
    single: false,
    urgent_b: false,
    tail: false,
    probe_at: Some(REPLY_TICK),
    first_ack_lag: Some(0),
    repeat_ack: false,
    order: [0; 2],
};
const EARLY_B: Tape = Tape {
    urgent_b: true,
    ..EARLY_A
};

impl Tape {
    fn releases(self, now: usize, opening: &[Job; 3]) -> &[Job] {
        match now {
            0 if self.single => &opening[..1],
            0 => opening,
            TAIL_TICK if self.tail => std::slice::from_ref(&TAIL),
            _ => &[],
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Packet {
    id: usize,
    bytes: [u8; 2],
}

impl From<Job> for Packet {
    fn from(job: Job) -> Self {
        Self {
            id: job.id,
            bytes: job.payload,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Receipt {
    Probe(Option<bool>),
    Ack {
        id: usize,
        delivered: usize,
        late: bool,
    },
}

impl Receipt {
    fn key(self) -> usize {
        match self {
            Self::Probe(_) => 0,
            Self::Ack { id, .. } => id + 1,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct Observation {
    released: usize,
    receipts: Vec<Receipt>,
    sent: Option<Packet>,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct Bill {
    attempts: usize,
    slots_taken: usize,
    sends: usize,
    bytes: usize,
    wait: usize,
    misses: usize,
}

impl Bill {
    fn cost(self) -> i64 {
        (self.attempts * FEE + self.wait + self.misses * MISS) as i64
    }
}

// Relative bill segment, including the empty prefix. Not a continuation state.
#[derive(Clone, Copy, Default, Debug, PartialEq, Eq)]
struct Exposure {
    excess: i64,
    peak: i64,
}

impl Exposure {
    fn fee(excess: i64) -> Self {
        Self {
            excess,
            peak: excess.max(0),
        }
    }

    fn then(self, next: Self) -> Self {
        Self {
            excess: self.excess + next.excess,
            peak: self.peak.max(self.excess + next.peak),
        }
    }

    fn record(&mut self, balance: i64) {
        self.excess = balance;
        self.peak = self.peak.max(balance);
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct Tick {
    observed: Observation,
    delivered: Option<Job>,
    bill: Bill,
    credit: Credit,
}

fn show_tick(phase: usize, now: usize, a: &Tick, b: &Tick) {
    if [a, b].iter().any(|t| {
        t.observed.sent.is_some() || t.delivered.is_some() || !t.observed.receipts.is_empty()
    }) {
        println!(
            "  {phase}:{now} issue {:?}/{:?} delivered {:?}/{:?} receipts {:?}/{:?}",
            a.observed.sent,
            b.observed.sent,
            a.delivered.map(Packet::from),
            b.delivered.map(Packet::from),
            a.observed.receipts,
            b.observed.receipts
        );
    }
}

#[derive(Clone)]
struct Run {
    desk: Desk,
    pending: Vec<(usize, Receipt)>,
    bill: Bill,
}

struct Saved {
    credit: u64,
    queues: [VecDeque<Job>; 2],
    flights: [Option<(usize, Job)>; ACK],
    receipts: Vec<(usize, Receipt)>,
    bill: Bill,
}

impl Run {
    fn new() -> Self {
        Self {
            desk: Desk::new(Rule::Half),
            pending: Vec::new(),
            bill: Bill::default(),
        }
    }

    fn checkpoint(self) -> Saved {
        Saved {
            credit: self.desk.credit.bits(),
            queues: self.desk.lanes,
            flights: self.desk.receiver,
            receipts: self.pending,
            bill: self.bill,
        }
    }

    fn restore(saved: Saved) -> Self {
        let mut desk = Desk::new(Rule::Half);
        desk.credit = Credit::from_bits(saved.credit);
        desk.lanes = saved.queues;
        desk.receiver = saved.flights;
        Self {
            desk,
            pending: saved.receipts,
            bill: saved.bill,
        }
    }

    fn restart(&mut self) {
        let saved = std::mem::replace(self, Self::new()).checkpoint();
        *self = Self::restore(saved);
    }

    fn settle(
        pending: &mut Vec<(usize, Receipt)>,
        bill: &mut Bill,
        now: usize,
        tape: Tape,
        delivered: Job,
    ) {
        let late = now > delivered.due;
        bill.misses += usize::from(late);
        let id = delivered.id;
        let lag = if id == 0 { tape.first_ack_lag } else { Some(0) };
        if let Some(lag) = lag {
            let ack = Receipt::Ack {
                id,
                delivered: now,
                late,
            };
            pending.push((now + lag, ack));
            if id == 0 && tape.repeat_ack {
                pending.push((now + lag + 1, ack));
            }
        }
    }

    fn collect(pending: &mut Vec<(usize, Receipt)>, now: usize, order: usize) -> Vec<Receipt> {
        let mut receipts = Vec::new();
        pending.retain(|&(at, receipt)| {
            if at == now {
                receipts.push(receipt);
            }
            at != now
        });
        if !receipts.is_empty() {
            receipts.sort_unstable_by_key(|r| r.key());
            let n = receipts.len();
            receipts.rotate_left(order % n);
            if order / n % 2 == 1 {
                receipts.reverse();
            }
        }
        receipts
    }

    fn step(&mut self, tape: Tape, trial: Trial, now: usize) -> Tick {
        let opening = burst(0, tape.urgent_b);
        let arrivals = tape.releases(now, &opening);
        self.step_with(tape, trial, now, arrivals, std::convert::identity)
    }

    fn step_with(
        &mut self,
        tape: Tape,
        trial: Trial,
        now: usize,
        arrivals: &[Job],
        decide: impl FnOnce(Option<bool>) -> Option<bool>,
    ) -> Tick {
        let Self {
            desk,
            bill,
            pending,
        } = self;
        let (delivered, sent, receipts) = desk.turn(now, arrivals, |_, delivered| {
            if let Some(job) = delivered {
                Self::settle(pending, bill, now, tape, job);
            }
            let buy = now == 0 && trial != Trial::Never;
            if buy {
                bill.attempts += 1;
                if let Some(at) = tape.probe_at {
                    pending.push((at, Receipt::Probe((!tape.single).then_some(tape.urgent_b))));
                }
            }
            let receipts = Self::collect(pending, now, tape.order[now % 2]);
            let slot = if buy && trial == Trial::Shared {
                bill.slots_taken += 1;
                SendSlot::SpentOnRead
            } else {
                let priority = receipts.iter().find_map(|receipt| match *receipt {
                    Receipt::Probe(order) if now == REPLY_TICK => order,
                    _ => None,
                });
                SendSlot::Grant(decide(priority))
            };
            (slot, receipts)
        });
        if let Some(job) = sent {
            self.bill.sends += 1;
            self.bill.bytes += job.payload.len();
            self.bill.wait += now - job.submitted;
        }
        Tick {
            observed: Observation {
                released: arrivals.len(),
                receipts,
                sent: sent.map(Packet::from),
            },
            delivered,
            bill: self.bill,
            credit: self.desk.credit,
        }
    }

    fn drained(&self) -> bool {
        self.desk.lanes.iter().all(|lane| lane.is_empty())
            && self.desk.receiver.iter().all(Option::is_none)
            && self.pending.is_empty()
    }
}
