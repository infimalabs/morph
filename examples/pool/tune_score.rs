use super::{LIMIT, Load, MAX, RESERVE, Rule, Run, Trial, WINDOW, Worker};
use crate::plant::ResultRow;

const START: usize = 3;
const LATE: usize = 32;

#[derive(Clone, Copy, Default)]
pub(super) struct Slot {
    start: Option<usize>,
    useful: bool,
    job: Option<(usize, usize)>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct Finish {
    id: usize,
    released: usize,
    began: usize,
    done: usize,
}

#[derive(Clone, Default, Debug, Eq, PartialEq)]
pub(super) struct Bill {
    pub first: Option<(usize, usize)>,
    finishes: Vec<Finish>,
    pub starts: usize,
    pub releases: usize,
    pub needless: usize,
    pub warm: usize,
    pub busy: usize,
    pub idle: usize,
    pub timely: usize,
    pub loss: usize,
    direct: usize,
}

impl Bill {
    // Fit the peak overlap if each *settled* prefix call started at release.
    pub(super) fn fitted_size(&self) -> usize {
        self.finishes
            .iter()
            .map(|f| {
                self.finishes
                    .iter()
                    .filter(|g| {
                        g.released <= f.released && f.released < g.released + g.done - g.began
                    })
                    .count()
            })
            .max()
            .unwrap_or(1)
            .min(LIMIT)
    }

    // First whole nonempty cohort to meet its deadlines; wait for its last receipt.
    pub fn recovery(&self, load: &Load, from: usize, end: usize) -> Option<usize> {
        (from..end).step_by(WINDOW).find_map(|start| {
            let stop = start + WINDOW;
            if stop > end {
                return None;
            }
            let in_window = |t| (start..stop).contains(&t);
            let n = load.calls.iter().filter(|c| in_window(c.released)).count();
            let mut count = 0;
            let mut observed = stop;
            for f in &self.finishes {
                if in_window(f.released) && f.done <= f.released + WINDOW {
                    count += 1;
                    observed = observed.max(f.done + 1);
                }
            }
            (n > 0 && count == n && observed <= end).then_some(observed - from)
        })
    }

    fn retire(&mut self, slot: &mut Slot) {
        assert!(slot.job.is_none());
        self.releases += 1;
        self.needless += usize::from(slot.start.is_some() && !slot.useful);
        self.direct += 1;
        *slot = Slot::default();
    }
}

impl Run {
    pub(super) fn record(&mut self, load: &Load, old: [Worker; MAX], mut issued: usize) {
        let t = self.pool.now - 1;
        let bill = &mut self.bill;
        for (i, (before, after)) in old.into_iter().zip(self.pool.workers).enumerate() {
            let slot = &mut self.slots[i];
            if let Worker::Busy { end, cost } = before
                && end == t
            {
                let (id, began) = slot.job.take().unwrap();
                let call = load.calls[id];
                assert_eq!((t - began, cost), (call.duration, call.cost));
                let timely = t <= call.released + WINDOW;
                bill.timely += usize::from(timely);
                bill.direct += cost as usize + LATE * usize::from(!timely);
                bill.finishes.push(Finish {
                    id,
                    released: call.released,
                    began,
                    done: t,
                });
                slot.useful |= timely;
                if t + 1 < load.rates.len()
                    && let Some(command) = slot.start
                {
                    self.policy.finish(Trial { command, slot: i }, timely);
                }
            }
            if matches!(before, Worker::Off) && !matches!(after, Worker::Off) {
                slot.start = Some(t);
                bill.starts += 1;
                bill.direct += START;
                if self.policy.rule == Rule::Gated {
                    assert!(self.policy.pending.is_none());
                    self.policy.pending = Some(Trial {
                        command: t,
                        slot: i,
                    });
                }
            }
            match after {
                Worker::Off if !matches!(before, Worker::Off) => bill.retire(slot),
                Worker::Off => (),
                Worker::Warming(_) => {
                    bill.warm += 1;
                    bill.direct += 1;
                }
                Worker::Busy { .. } => {
                    if slot.job.is_none() {
                        slot.job = Some((issued, t));
                        issued += 1;
                    }
                    bill.busy += 1;
                    bill.direct += 2;
                }
                Worker::Ready => {
                    bill.idle += 1;
                    bill.direct += 1;
                    // If FIFO demand remains, every idle ready worker was denied.
                    if load
                        .calls
                        .get(self.pool.issued)
                        .is_some_and(|c| c.released <= t)
                    {
                        assert!(self.pool.row.bank - self.pool.reserved < RESERVE);
                        bill.direct += 1;
                    }
                }
            }
        }
        assert_eq!(issued, self.pool.issued);
        assert_eq!(bill.finishes.len(), self.pool.row.completed);
    }

    // No refills after the common cutoff. A running call can still free credit.
    pub fn drain(mut self, load: &Load) -> Outcome {
        let horizon = self.pool.row.clone();
        let trial = self.policy.pending;
        while self.pool.row.busy > 0
            || (self.pool.issued < load.calls.len() && self.pool.row.bank >= RESERVE)
        {
            self.step(load);
        }
        let blocked = load.calls.len() - self.pool.issued;
        let bill = &mut self.bill;
        for (i, w) in self.pool.workers.iter().enumerate() {
            if !matches!(w, Worker::Off) {
                bill.retire(&mut self.slots[i]);
            }
        }
        let row = self.pool.row;
        assert_eq!(self.pool.reserved, 0);
        assert_eq!(bill.releases, 1 + bill.starts);
        assert_eq!(bill.warm + bill.busy + bill.idle, row.worker_ticks);
        let decisions = self.policy.reads + self.policy.reviews;
        bill.loss = decisions
            + START * bill.starts
            + bill.releases
            + row.worker_ticks
            + bill.busy
            + row.waits
            + row.spent as usize
            + LATE * (load.calls.len() - bill.timely);
        assert_eq!(bill.loss, decisions + bill.direct + LATE * blocked);
        Outcome {
            horizon,
            trial,
            row,
            bill: self.bill,
            reads: self.policy.reads,
            reviews: self.policy.reviews,
            blocked,
            ticks: self.pool.now,
        }
    }
}

#[derive(Debug, Eq, PartialEq)]
pub(super) struct Outcome {
    pub horizon: ResultRow,
    pub trial: Option<Trial>,
    pub row: ResultRow,
    pub bill: Bill,
    pub reads: usize,
    pub reviews: usize,
    pub blocked: usize,
    pub ticks: usize,
}
