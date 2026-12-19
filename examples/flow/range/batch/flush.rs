//! A bounded logical clock. Decisions see admitted jobs and settled bills only.
use super::{Span, Tariff, deliver, invalid, permit, plan, validate};
use morph::partition::Partition;
use std::{
    collections::{BTreeMap, VecDeque},
    fs::File,
    io::{self, Cursor},
    path::PathBuf,
};

const LATENCY: u64 = 2;
const TARIFF: Tariff = Tariff {
    fixed: 4,
    byte: 1,
    limit: Some(8),
};
const WAIT_PRICE: u64 = 1;
const MISS_PRICE: u64 = 8;
const COMPARE_PRICE: u64 = 1;
const SWITCH_PRICE: u64 = 2;
const MAX_WAIT: u64 = 3;
const RECENT: usize = 3;
const TRAIN_END: u64 = 5;

#[derive(Clone, Debug, PartialEq, Eq)]
struct Request {
    at: u64,
    id: String,
    version: u64,
    span: Span,
    due: u64,
}

fn job(id: &str, at: u64, version: u64, span: Span, due: u64) -> Request {
    Request {
        id: id.into(),
        at,
        version,
        span,
        due,
    }
}

enum Data {
    File(PathBuf),
    Bytes(Vec<u8>),
}

struct Source {
    ends: [u64; 1],
    permits: Vec<Span>,
    data: Data,
}

impl Source {
    fn memory(bytes: Vec<u8>, permits: Vec<Span>) -> Self {
        Self {
            ends: [bytes.len() as u64],
            permits,
            data: Data::Bytes(bytes),
        }
    }

    fn read(
        &self,
        view: Partition<'_>,
        reads: &[Span],
        spans: &[Span],
    ) -> io::Result<Vec<Vec<u8>>> {
        let mut bodies: Vec<_> = spans
            .iter()
            .map(|s| Vec::with_capacity((s.end - s.start) as usize))
            .collect();
        let emit = |i: usize, bytes: &[u8]| {
            bodies[i].extend_from_slice(bytes);
            Ok(())
        };
        match &self.data {
            Data::File(path) => deliver(view, reads, spans, |_| File::open(path), emit)?,
            Data::Bytes(data) => deliver(view, reads, spans, |_| Ok(Cursor::new(data)), emit)?,
        };
        Ok(bodies)
    }
}

type Sources = BTreeMap<u64, Source>;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct Bill {
    ops: u64,
    read: u64,
    extra: u64,
    wait: u64,
    misses: u64,
    comparisons: u64,
    switches: u64,
}

impl Bill {
    fn policy(comparisons: u64, switched: bool) -> Self {
        Self {
            comparisons,
            switches: u64::from(switched),
            ..Self::default()
        }
    }

    fn receipt(job: &Request, at: u64) -> Self {
        Self {
            wait: at - job.at,
            misses: u64::from(at > job.due),
            ..Self::default()
        }
    }

    fn bill(self) -> u128 {
        TARIFF.charge(self.ops, self.read)
            + u128::from(self.wait) * u128::from(WAIT_PRICE)
            + u128::from(self.misses) * u128::from(MISS_PRICE)
            + u128::from(self.comparisons) * u128::from(COMPARE_PRICE)
            + u128::from(self.switches) * u128::from(SWITCH_PRICE)
    }

    fn add(&mut self, other: Self) {
        self.ops += other.ops;
        self.read += other.read;
        self.extra += other.extra;
        self.wait += other.wait;
        self.misses += other.misses;
        self.comparisons += other.comparisons;
        self.switches += other.switches;
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Reason {
    Version,
    Deadline,
    Immediate,
    Timer,
    BreakEven,
}

#[derive(Debug, PartialEq, Eq)]
enum Mark {
    Flush {
        version: u64,
        reason: Reason,
        reads: Vec<Span>,
        ids: Vec<String>,
    },
    Receipt {
        id: String,
        bytes: Vec<u8>,
        late: bool,
    },
    Tune(u64),
    Account,
}

type Trace = Vec<(u64, Bill, Mark)>;

enum Output<'a> {
    Live(&'a mut Trace),
    Score(&'a mut Bill),
}

#[derive(Clone)]
struct Flight {
    settles: u64,
    jobs: Vec<Request>,
    bodies: Vec<Vec<u8>>,
    saved: i128,
}

#[derive(Clone, Copy)]
enum Policy {
    Now,
    Fixed(u64),
    BreakEven,
    Learn,
}

#[derive(Clone)]
struct Clock {
    next: u64,
    pending: Vec<Request>,
    flight: VecDeque<Flight>,
    policy: Policy,
    active_at: u64,
    wait: u64,
    recent: VecDeque<i128>,
    evidence: i128,
}

impl Clock {
    fn new(policy: Policy) -> Self {
        Self {
            next: 0,
            pending: Vec::new(),
            flight: VecDeque::new(),
            policy,
            active_at: TRAIN_END,
            wait: match policy {
                Policy::Fixed(n) => n,
                Policy::Learn => 1,
                _ => 0,
            },
            recent: VecDeque::new(),
            evidence: 0,
        }
    }

    fn outstanding(&self) -> bool {
        !self.pending.is_empty() || !self.flight.is_empty()
    }

    fn settle(&mut self, trace: &mut Trace) {
        let now = self.next;
        while self.flight.front().is_some_and(|f| f.settles == now) {
            let f = self.flight.pop_front().unwrap();
            for (job, bytes) in f.jobs.into_iter().zip(f.bodies) {
                let bill = Bill::receipt(&job, now);
                trace.push((
                    now,
                    bill,
                    Mark::Receipt {
                        id: job.id,
                        bytes,
                        late: bill.misses != 0,
                    },
                ));
            }
            if matches!(self.policy, Policy::Learn) && now >= self.active_at {
                if self.recent.len() == RECENT {
                    self.evidence -= self.recent.pop_front().unwrap();
                }
                self.evidence += f.saved;
                self.recent.push_back(f.saved);
                let wait = match self.evidence.cmp(&0) {
                    std::cmp::Ordering::Greater => (self.wait + 1).min(MAX_WAIT),
                    std::cmp::Ordering::Less => self.wait.saturating_sub(1).max(1),
                    std::cmp::Ordering::Equal => self.wait,
                };
                trace.push((now, Bill::policy(1, wait != self.wait), Mark::Tune(wait)));
                self.wait = wait;
            }
        }
    }

    fn chargeable_delay(&self) -> u64 {
        self.pending.iter().map(|j| self.next - j.at).sum::<u64>() * WAIT_PRICE
    }

    fn decision(&self, output: &mut Output<'_>) -> Option<Reason> {
        let first = self.pending.first()?;
        if self.pending.iter().any(|j| j.due <= self.next + LATENCY) {
            return Some(Reason::Deadline);
        }
        if self.next < self.active_at || matches!(self.policy, Policy::Now) {
            return Some(Reason::Immediate);
        }
        match output {
            Output::Live(trace) => trace.push((self.next, Bill::policy(1, false), Mark::Account)),
            Output::Score(total) => total.comparisons += 1,
        }
        if matches!(self.policy, Policy::BreakEven) {
            (self.chargeable_delay() >= u64::from(TARIFF.fixed)).then_some(Reason::BreakEven)
        } else {
            (self.next - first.at >= self.wait).then_some(Reason::Timer)
        }
    }

    fn issue(
        &mut self,
        reason: Reason,
        sources: &Sources,
        output: &mut Output<'_>,
    ) -> io::Result<()> {
        let version = self.pending[0].version;
        let source = &sources[&version];
        let view = Partition::from_ends(&source.ends).unwrap();
        let requests: Vec<_> = self.pending.iter().map(|job| job.span.clone()).collect();
        let batch = plan(view, &requests, &source.permits, TARIFF)?;
        let bytes = batch.reads.iter().map(|s| s.end - s.start).sum::<u64>();
        let ops = batch.reads.len() as u64;
        let bill = Bill {
            ops,
            read: bytes,
            extra: bytes - batch.required,
            ..Bill::default()
        };
        let settles = self.next + LATENCY;
        let trace = match output {
            Output::Live(trace) => trace,
            Output::Score(total) => {
                // Fixed timers never react to settlement. Price known delivery
                // dates without reading bytes or manufacturing receipt events.
                total.add(bill);
                for job in self.pending.drain(..) {
                    total.add(Bill::receipt(&job, settles));
                }
                return Ok(());
            }
        };
        let bodies = source.read(view, &batch.reads, &requests)?;
        let saved = TARIFF.charge(batch.direct.reads, batch.direct.bytes) as i128
            - TARIFF.charge(ops, bytes) as i128
            - i128::from(self.chargeable_delay());
        let jobs = std::mem::take(&mut self.pending);
        let ids = jobs.iter().map(|j| j.id.clone()).collect();
        self.flight.push_back(Flight {
            settles,
            jobs,
            bodies,
            saved,
        });
        trace.push((
            self.next,
            bill,
            Mark::Flush {
                version,
                reason,
                reads: batch.reads,
                ids,
            },
        ));
        Ok(())
    }

    fn tick(
        &mut self,
        arrivals: &[Request],
        sources: &Sources,
        output: &mut Output<'_>,
    ) -> io::Result<()> {
        if let Output::Live(trace) = output {
            self.settle(trace);
        }
        for request in arrivals {
            if self
                .pending
                .first()
                .is_some_and(|p| p.version != request.version)
            {
                self.issue(Reason::Version, sources, output)?;
            }
            self.pending.push(request.clone());
        }
        if let Some(reason) = self.decision(output) {
            self.issue(reason, sources, output)?;
        }
        self.next += 1;
        Ok(())
    }
}

#[path = "flush_score.rs"]
mod score;

#[path = "flush_demo.rs"]
mod demo;
pub(crate) use demo::run;

#[cfg(test)]
#[path = "flush_tests.rs"]
mod tests;
