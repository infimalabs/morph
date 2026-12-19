//! A finite paired replay prices a dispatch trial on its own queue.
use super::{A, ACK, Credit, Desk, FEE, Job, MISS, Rule, burst};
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

    fn settle(&mut self, now: usize, tape: Tape, delivered: Job) {
        let late = now > delivered.due;
        self.bill.misses += usize::from(late);
        let id = delivered.id;
        let lag = if id == 0 { tape.first_ack_lag } else { Some(0) };
        if let Some(lag) = lag {
            let ack = Receipt::Ack {
                id,
                delivered: now,
                late,
            };
            self.pending.push((now + lag, ack));
            if id == 0 && tape.repeat_ack {
                self.pending.push((now + lag + 1, ack));
            }
        }
    }

    fn collect(&mut self, now: usize, order: usize) -> Vec<Receipt> {
        let mut receipts = Vec::new();
        self.pending.retain(|&(at, receipt)| {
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
        for &job in arrivals {
            self.desk.lanes[job.lane].push_back(job);
        }
        let delivered = self.desk.receive(now);
        if let Some(job) = delivered {
            self.settle(now, tape, job);
        }
        let buy = now == 0 && trial != Trial::Never;
        if buy {
            self.bill.attempts += 1;
            if let Some(at) = tape.probe_at {
                self.pending
                    .push((at, Receipt::Probe((!tape.single).then_some(tape.urgent_b))));
            }
        }
        let receipts = self.collect(now, tape.order[now % 2]);
        let priority = receipts.iter().find_map(|receipt| match *receipt {
            Receipt::Probe(order) if now == REPLY_TICK => order,
            _ => None,
        });
        let sent = if buy && trial == Trial::Shared {
            self.bill.slots_taken += 1;
            None
        } else {
            self.desk.send(now, decide(priority))
        };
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

#[cfg(test)]
struct Pair {
    observed: [Observation; END],
    excess: [i64; END],
}

#[cfg(test)]
impl Pair {
    fn run(tape: Tape, trial: Trial) -> Self {
        let (mut treatment, mut comparator) = (Run::new(), Run::new());
        let mut excess = [0; END];
        let observed = std::array::from_fn(|now| {
            let t = treatment.step(tape, trial, now);
            let b = comparator.step(tape, Trial::Never, now);
            excess[now] = t.bill.cost() - b.bill.cost();
            t.observed
        });
        assert!(treatment.drained() && comparator.drained());
        Self { observed, excess }
    }
}

#[cfg(test)]
#[derive(Clone)]
struct Evidence {
    compatible: Vec<usize>,
    next: usize,
}

#[cfg(test)]
impl Evidence {
    fn new(worlds: &[Pair]) -> Self {
        Self {
            compatible: (0..worlds.len()).collect(),
            next: 0,
        }
    }

    fn observe(&mut self, worlds: &[Pair], delivered: &Observation) {
        self.compatible
            .retain(|&i| worlds[i].observed[self.next] == *delivered);
        self.next += 1;
    }

    fn reserve(&self, worlds: &[Pair]) -> Option<i64> {
        self.compatible
            .iter()
            .map(|&i| {
                // Include the current balance even if all future steps save money.
                let now = self.next.saturating_sub(1);
                let peak = *worlds[i].excess[now..].iter().max().unwrap();
                if self.next == 0 { peak.max(0) } else { peak }
            })
            .max()
    }

    fn admits(&self, worlds: &[Pair], cap: i64) -> bool {
        self.reserve(worlds).is_some_and(|reserve| reserve <= cap)
    }
}
