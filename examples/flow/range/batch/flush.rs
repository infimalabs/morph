//! A bounded logical clock. Decisions see admitted jobs and settled bills only.
use super::{Span, Tariff, invalid, plan, union};
use morph::partition::Partition;
use std::{
    collections::{BTreeMap, VecDeque},
    io,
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

struct Source {
    ends: [u64; 1],
    permits: Vec<Span>,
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

type Payloads = Option<Vec<Vec<u8>>>; // None only in the prefix cost scorer.

type Reader<'a> = dyn FnMut(u64, Partition<'_>, &[Span], &[Span]) -> io::Result<Payloads> + 'a;

#[derive(Clone)]
struct Flight {
    settles: u64,
    jobs: Vec<Request>,
    bodies: Payloads,
    saved: i128,
}

#[derive(Clone, Copy)]
enum Policy {
    Now,
    Fixed(u64),
    BreakEven,
    Learn,
}

impl Policy {
    fn name(self) -> &'static str {
        match self {
            Self::Now => "immediate",
            Self::Fixed(_) => "trained",
            Self::BreakEven => "break-even",
            Self::Learn => "learned",
        }
    }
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
            let mut bodies = f.bodies.unwrap_or_default().into_iter();
            for job in f.jobs {
                let bytes = bodies.next().unwrap_or_default();
                let late = now > job.due;
                trace.push((
                    now,
                    Bill {
                        wait: now - job.at,
                        misses: u64::from(late),
                        ..Bill::default()
                    },
                    Mark::Receipt {
                        id: job.id,
                        bytes,
                        late,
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
                let switches = u64::from(wait != self.wait);
                self.wait = wait;
                trace.push((
                    now,
                    Bill {
                        comparisons: 1,
                        switches,
                        ..Bill::default()
                    },
                    Mark::Tune(wait),
                ));
            }
        }
    }

    fn chargeable_delay(&self) -> u64 {
        self.pending.iter().map(|j| self.next - j.at).sum::<u64>() * WAIT_PRICE
    }

    fn decision(&self, trace: &mut Trace) -> Option<Reason> {
        let first = self.pending.first()?;
        if self.pending.iter().any(|j| j.due <= self.next + LATENCY) {
            return Some(Reason::Deadline);
        }
        if self.next < self.active_at || matches!(self.policy, Policy::Now) {
            return Some(Reason::Immediate);
        }
        trace.push((
            self.next,
            Bill {
                comparisons: 1,
                ..Bill::default()
            },
            Mark::Account,
        ));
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
        read: &mut Reader<'_>,
        trace: &mut Trace,
    ) -> io::Result<()> {
        let version = self.pending[0].version;
        let source = &sources[&version];
        let view = Partition::from_ends(&source.ends).unwrap();
        let requests: Vec<_> = self.pending.iter().map(|job| job.span.clone()).collect();
        let batch = plan(view, &requests, source.permits.clone(), TARIFF)?;
        let bodies = read(version, view, &batch.reads, &requests)?;
        let bytes = batch.reads.iter().map(|s| s.end - s.start).sum::<u64>();
        let required = union(requests).iter().map(|s| s.end - s.start).sum::<u64>();
        let ops = batch.reads.len() as u64;
        let saved = TARIFF.charge(batch.direct.reads, batch.direct.bytes) as i128
            - TARIFF.charge(ops, bytes) as i128
            - i128::from(self.chargeable_delay());
        let jobs = std::mem::take(&mut self.pending);
        let ids = jobs.iter().map(|j| j.id.clone()).collect();
        self.flight.push_back(Flight {
            settles: self.next + LATENCY,
            jobs,
            bodies,
            saved,
        });
        trace.push((
            self.next,
            Bill {
                ops,
                read: bytes,
                extra: bytes - required,
                ..Bill::default()
            },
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
        read: &mut Reader<'_>,
        trace: &mut Trace,
    ) -> io::Result<()> {
        self.settle(trace);
        for request in arrivals {
            if self
                .pending
                .first()
                .is_some_and(|p| p.version != request.version)
            {
                self.issue(Reason::Version, sources, read, trace)?;
            }
            self.pending.push(request.clone());
        }
        if let Some(reason) = self.decision(trace) {
            self.issue(reason, sources, read, trace)?;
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
