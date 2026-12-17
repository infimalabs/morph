use super::control::{Arm, Control, MAX, Signal, WINDOW};
use std::collections::VecDeque;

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

#[derive(Default, Debug)]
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
    let mut workers = [Worker::Off; MAX];
    workers[..start].fill(Worker::Ready);
    let mut control = Control::new(arm, start);
    let mut past = VecDeque::with_capacity(load.delay_windows + 1);
    let mut window = Signal::default();
    let (mut bank, mut reserved, mut issued, mut arrived) = (0_u64, 0_u64, 0, 0_u64);
    let (mut last, mut direction) = (start, 0_i8);
    let mut row = ResultRow {
        low: start,
        high: start,
        early_low: start,
        ..ResultRow::default()
    };
    for (t, &rate) in load.rates.iter().enumerate() {
        if t % WINDOW == 0 && t != 0 {
            past.push_back(std::mem::take(&mut window));
            if past.len() > load.delay_windows {
                control.observe(past.pop_front().unwrap());
            }
        }
        for worker in &mut workers {
            match *worker {
                Worker::Busy { end, cost } if end == t => {
                    reserved -= load.largest;
                    bank -= cost;
                    row.spent += cost;
                    row.completed += 1;
                    *worker = Worker::Ready;
                }
                Worker::Warming(end) if end == t => *worker = Worker::Ready,
                _ => {}
            }
        }
        let target = control.target();
        let mut live = last;
        for worker in &mut workers {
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
        if live != last {
            let sign = if live > last { 1 } else { -1 };
            if t >= load.rates.len() / 2 {
                row.tail_reversals += usize::from(direction == -sign);
                direction = sign;
            }
            row.changes += 1;
            row.high = row.high.max(live);
            row.low = row.low.min(live);
            last = live;
        }
        row.worker_ticks += live;
        if t < 32 {
            row.early_low = row.early_low.min(live);
        }
        arrived += rate;
        let added = rate.min(load.burst - bank);
        bank += added;
        let waste = rate - added;
        window.waste += waste;
        row.waste += waste;
        for worker in &mut workers {
            let Some(call) = load.calls.get(issued) else {
                break;
            };
            if call.released > t {
                break;
            }
            if !matches!(worker, Worker::Ready) {
                continue;
            }
            if bank - reserved < load.largest {
                window.waits += 1;
                row.waits += 1;
                continue;
            }
            // Admission sees only the declared maximum. The actual cost is
            // carried by the simulator until the call completes.
            assert!(call.cost <= load.largest && call.duration > 0);
            reserved += load.largest;
            issued += 1;
            *worker = Worker::Busy {
                end: t + call.duration,
                cost: call.cost,
            };
        }
        assert!(reserved <= bank && bank <= load.burst);
        assert_eq!(arrived, row.spent + bank + row.waste);
        assert_eq!(issued - row.completed, (reserved / load.largest) as usize);
        #[cfg(test)]
        {
            let busy = workers.iter().filter(|w| matches!(w, Worker::Busy { .. }));
            assert_eq!(busy.count(), issued - row.completed, "busy worker lost");
            assert_eq!(
                live,
                workers.iter().filter(|w| !matches!(w, Worker::Off)).count()
            );
            assert!((1..=MAX).contains(&live));
        }
    }
    row.busy = issued - row.completed;
    row.bank = bank;
    row
}
