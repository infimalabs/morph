//! One live trial. Only the referee sees the load and unfinished calls.
use super::{Arm, Load, Pool, Port, Reply, Stamp, WINDOW, Worker, read};
use crate::control::{MAX, Signal, add_one};

#[path = "tune_cli.rs"]
pub(crate) mod cli;
#[path = "tune_score.rs"]
mod score;
#[cfg(test)]
#[path = "tune_tests.rs"]
mod tests;

const RESERVE: u64 = 4;
const LIMIT: usize = 4;
const WARM: usize = 3;
const BUNDLE: u8 = Port::Queue as u8 | Port::Funds as u8 | Port::Ready as u8;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Rule {
    Hold,
    Prefix,
    AddOne,
    Fresh,
    Gated,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct Trial {
    command: usize,
    slot: usize,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct Policy {
    rule: Rule,
    target: usize,
    pending: Option<Trial>,
    reviews: usize,
    reads: usize,
}

impl Policy {
    fn new(rule: Rule) -> Self {
        Self {
            rule,
            target: 1,
            pending: None,
            reviews: 0,
            reads: 0,
        }
    }

    // A tagged finish is evidence of service, not of counterfactual savings.
    fn finish(&mut self, id: Trial, timely: bool) {
        if self.pending == Some(id) {
            self.pending = None;
            self.target -= usize::from(!timely);
        }
    }

    fn review(&mut self, now: usize, signal: Signal, sample: impl FnOnce() -> Option<u8>) {
        self.reviews += 1;
        if let Some(trial) = self.pending {
            if now >= trial.command + 2 * WINDOW {
                self.finish(trial, false);
            }
            return;
        }
        let next = add_one(self.target, signal).min(LIMIT);
        if next == self.target {
            return;
        }
        if self.rule != Rule::AddOne {
            self.reads += BUNDLE.count_ones() as usize;
            let Some(bits) = sample() else { return };
            let ready = bits & Port::Ready as u8 != 0;
            let funded = bits & Port::Funds as u8 != 0;
            let queued = bits & Port::Queue as u8 != 0;
            let allow = if next > self.target {
                queued && funded && !ready
            } else {
                ready && !funded
            };
            if !allow {
                return;
            }
        }
        self.target = next;
    }
}

fn status(pool: &Pool, load: &Load) -> Option<u8> {
    let stamp = Stamp {
        epoch: 1,
        observed: pool.now - 1,
        command: pool.now,
    };
    let replies: [Reply; 3] = [Port::Queue, Port::Funds, Port::Ready]
        .map(|port| pool.sample(load, stamp, port, pool.now));
    read(stamp, pool.now, BUNDLE, &replies)
}

#[derive(Clone)]
struct Run {
    pool: Pool,
    policy: Policy,
    // Worker generation and FIFO job identity survive every review.
    slots: [score::Slot; MAX],
    bill: score::Bill,
}

impl Run {
    fn new(rule: Rule) -> Self {
        Self {
            pool: Pool::new(Arm::Fixed, 1),
            policy: Policy::new(rule),
            slots: [score::Slot::default(); MAX],
            bill: score::Bill::default(),
        }
    }

    fn step(&mut self, load: &Load) {
        let t = self.pool.now;
        let target = self.policy.target;
        let old = self.pool.workers;
        let first = self.pool.issued;
        let (delivered, _) = self.pool.tick(load, Some(target));
        self.record(load, old, first);
        // Only the evaluator knows the terminal horizon. No new trials in drain.
        if self.pool.now >= load.rates.len() || self.policy.target != target {
            return;
        }
        if let Some(signal) = delivered {
            match self.policy.rule {
                Rule::Hold => (),
                Rule::Prefix if self.policy.reviews == 0 => {
                    self.policy.reviews += 1;
                    self.policy.target = self.bill.fitted_size();
                }
                Rule::Prefix => (),
                _ => self
                    .policy
                    .review(t + 1, signal, || status(&self.pool, load)),
            }
            if self.policy.target != 1 {
                self.bill.first.get_or_insert((t + 1, self.policy.target));
            }
        }
    }
}
