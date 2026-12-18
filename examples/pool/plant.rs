use super::control::{Arm, Control, MAX, Signal, WINDOW};
use std::collections::VecDeque;

#[path = "coupled.rs"]
pub(super) mod coupled;
#[path = "sensor.rs"]
pub(super) mod sensor;

#[derive(Clone, Copy)]
pub struct Call {
    pub released: usize,
    pub cost: u64,
    pub duration: usize,
}

#[derive(Clone, Copy)]
enum Worker {
    Off,
    Warming(usize),
    Ready,
    Busy { end: usize, cost: u64 },
}

pub struct Load<'a> {
    pub calls: &'a [Call],
    pub rates: &'a [u64],
    pub largest: u64,
    pub burst: u64,
    pub warm: usize,
    pub delay_windows: usize,
}

#[derive(Clone, Default, Debug, PartialEq, Eq)]
pub struct ResultRow {
    pub waste: u64,
    pub waits: usize,
    pub low: usize,
    pub high: usize,
    pub changes: usize,
    pub tail_reversals: usize,
    pub completed: usize,
    pub spent: u64,
    pub busy: usize,
    pub bank: u64,
    pub worker_ticks: usize,
    pub early_low: usize,
}

pub fn replay(load: &Load, arm: Arm, start: usize) -> ResultRow {
    let mut pool = Pool::new(arm, start);
    for _ in load.rates {
        pool.tick(load, None);
    }
    pool.row
}

// At the boundary before `now`, including the observations still in transit.
#[derive(Clone)]
struct Pool {
    now: usize,
    workers: [Worker; MAX],
    control: Control,
    past: VecDeque<Signal>,
    window: Signal,
    reserved: u64,
    issued: usize,
    arrived: u64,
    live: usize,
    direction: i8,
    row: ResultRow,
}

impl Pool {
    fn new(arm: Arm, start: usize) -> Self {
        let mut workers = [Worker::Off; MAX];
        workers[..start].fill(Worker::Ready);
        Self {
            now: 0,
            workers,
            control: Control::new(arm, start),
            past: VecDeque::new(),
            window: Signal::default(),
            reserved: 0,
            issued: 0,
            arrived: 0,
            live: start,
            direction: 0,
            row: ResultRow {
                low: start,
                high: start,
                early_low: start,
                ..ResultRow::default()
            },
        }
    }

    // The scorer can substitute a target without changing the control's clock.
    fn tick(&mut self, load: &Load, trial: Option<usize>) -> (Option<Signal>, usize) {
        let result = self.prepare(load, trial);
        self.dispatch(load, load.calls[self.issued..].iter().copied());
        result
    }

    // Settle before clipping the live set. Dispatch sees exactly the
    // remaining ready workers and the post-refill bank.
    fn prepare(&mut self, load: &Load, trial: Option<usize>) -> (Option<Signal>, usize) {
        let t = self.now;
        // A drain past the common horizon gets no more allowance.
        let rate = load.rates.get(t).copied().unwrap_or(0);
        let row = &mut self.row;
        let mut delivered = None;
        if t != 0 && t.is_multiple_of(WINDOW) {
            self.past.push_back(std::mem::take(&mut self.window));
            if self.past.len() > load.delay_windows {
                let signal = self.past.pop_front().unwrap();
                self.control.observe(signal);
                delivered = Some(signal);
            }
        }
        for worker in &mut self.workers {
            match *worker {
                Worker::Busy { end, cost } if end == t => {
                    self.reserved -= load.largest;
                    row.bank -= cost;
                    row.spent += cost;
                    row.completed += 1;
                    *worker = Worker::Ready;
                }
                Worker::Warming(end) if end == t => *worker = Worker::Ready,
                _ => {}
            }
        }
        let target = trial.unwrap_or(self.control.target());
        let mut live = self.live;
        for worker in &mut self.workers {
            if live > target && matches!(worker, Worker::Ready | Worker::Warming(_)) {
                *worker = Worker::Off;
                live -= 1;
            } else if live < target && matches!(worker, Worker::Off) {
                *worker = if load.warm == 0 {
                    Worker::Ready
                } else {
                    Worker::Warming(t + load.warm)
                };
                live += 1;
            }
        }
        if live != self.live {
            let sign = if live > self.live { 1 } else { -1 };
            if t >= load.rates.len() / 2 {
                row.tail_reversals += usize::from(self.direction == -sign);
                self.direction = sign;
            }
            row.changes += 1;
            row.high = row.high.max(live);
            row.low = row.low.min(live);
            self.live = live;
        }
        row.worker_ticks += live;
        if t < 32 {
            row.early_low = row.early_low.min(live);
        }
        self.arrived += rate;
        let added = rate.min(load.burst - row.bank);
        row.bank += added;
        let waste = rate - added;
        self.window.waste += waste;
        row.waste += waste;
        (delivered, target)
    }

    fn dispatch(&mut self, load: &Load, calls: impl Iterator<Item = Call>) {
        let mut calls = calls.peekable();
        let row = &mut self.row;
        let t = self.now;
        for worker in &mut self.workers {
            let Some(call) = calls.peek() else {
                break;
            };
            if call.released > t {
                break;
            }
            if !matches!(worker, Worker::Ready) {
                continue;
            }
            if row.bank - self.reserved < load.largest {
                self.window.waits += 1;
                row.waits += 1;
                continue;
            }
            // Admission sees only the declared maximum. The actual cost is
            // carried by the simulator until the call completes.
            assert!(call.cost <= load.largest && call.duration > 0);
            self.reserved += load.largest;
            self.issued += 1;
            *worker = Worker::Busy {
                end: t + call.duration,
                cost: call.cost,
            };
            calls.next();
        }
        row.busy = self.issued - row.completed;
        assert!(self.reserved <= row.bank && row.bank <= load.burst);
        assert_eq!(self.arrived, row.spent + row.bank + row.waste);
        assert_eq!(row.busy, (self.reserved / load.largest) as usize);
        #[cfg(test)]
        {
            let busy = self
                .workers
                .iter()
                .filter(|w| matches!(w, Worker::Busy { .. }));
            assert_eq!(busy.count(), row.busy, "busy worker lost");
            assert_eq!(
                self.live,
                self.workers
                    .iter()
                    .filter(|w| !matches!(w, Worker::Off))
                    .count()
            );
            assert!((1..=MAX).contains(&self.live));
        }
        self.now += 1;
    }
}
