//! What, if anything, can distinguish the profitable one-worker trials?
use super::{Arm, Call, Load, Pool, WINDOW, Worker};

#[path = "tune.rs"]
pub(crate) mod tune;

const ISSUE: usize = 3 * WINDOW;
const DEADLINE: usize = ISSUE + 2;
const END: usize = DEADLINE + 2;

#[derive(Clone, Copy, PartialEq, Eq)]
struct Stamp {
    epoch: usize,
    observed: usize,
    command: usize,
}

#[derive(Clone, Copy)]
enum Port {
    Queue = 1,
    Funds = 2,
    Ready = 4,
    Warming = 8,
}
const ALL: u8 = 15;

#[derive(Clone, Copy)]
struct Reply {
    stamp: Stamp,
    arrival: usize,
    origin: Port,
    yes: bool,
}

impl Pool {
    // After admissions. No inspection of the price or end of any busy call.
    fn sample(&self, load: &Load, stamp: Stamp, origin: Port, arrival: usize) -> Reply {
        assert_eq!(stamp.observed + 1, self.now);
        let yes = match origin {
            Port::Queue => load
                .calls
                .get(self.issued)
                .is_some_and(|c| c.released < self.now),
            Port::Funds => self.row.bank - self.reserved >= load.largest,
            Port::Ready => self.workers.iter().any(|w| matches!(w, Worker::Ready)),
            Port::Warming => self.workers.iter().any(|w| matches!(w, Worker::Warming(_))),
        };
        Reply {
            stamp,
            arrival,
            origin,
            yes,
        }
    }
}

// Missing is not false. Copies of the same port cannot fill another port.
fn read(stamp: Stamp, issue: usize, requested: u8, replies: &[Reply]) -> Option<u8> {
    let (mut yes, mut no) = (0, 0);
    for r in replies {
        if r.stamp != stamp || !(stamp.observed..=issue).contains(&r.arrival) {
            continue;
        }
        let bit = requested & r.origin as u8;
        if r.yes {
            yes |= bit;
        } else {
            no |= bit;
        }
    }
    (yes | no == requested && yes & no == 0).then_some(yes)
}

struct Trace {
    calls: [Call; 3],
    count: usize,
    rates: [u64; END],
}

impl Trace {
    fn new(funded: bool, count: usize, duration: usize) -> Self {
        let mut rates = [0; END];
        rates[WINDOW] = 6; // spill two, then pay two for the setup call
        rates[WINDOW + 1] = if funded { 2 } else { 0 };
        rates[DEADLINE] = 2;
        let setup = Call {
            released: WINDOW,
            cost: 2,
            duration: 1,
        };
        let lead = Call {
            released: ISSUE - 1,
            cost: 1,
            duration,
        };
        Self {
            calls: [
                setup,
                lead,
                Call {
                    duration: 1,
                    ..lead
                },
            ],
            count,
            rates,
        }
    }

    fn load(&self, warm: usize) -> Load<'_> {
        Load {
            calls: &self.calls[..self.count],
            rates: &self.rates,
            largest: 2,
            burst: 4,
            warm,
            delay_windows: 1,
        }
    }
}

fn prefix(load: &Load) -> Pool {
    let mut pool = Pool::new(Arm::AddOne, 1);
    for _ in 0..ISSUE {
        pool.tick(load, None);
    }
    pool
}

// Only the offline referee can branch at the same physical state.
fn bill(mut pool: Pool, load: &Load, target: usize) -> usize {
    let before = pool.row.worker_ticks;
    while pool.now <= DEADLINE {
        pool.tick(load, Some(target));
    }
    let late = load.calls.len() - pool.row.completed;
    pool.tick(load, Some(1));
    assert_eq!((pool.row.completed, pool.reserved), (load.calls.len(), 0));
    pool.row.worker_ticks - before + 8 * late
}

struct Trial {
    flags: u8,
    hold: usize,
    add: usize,
}

fn trial(funded: bool, count: usize, duration: usize) -> Trial {
    let trace = Trace::new(funded, count, duration);
    let load = trace.load(1);
    let pool = prefix(&load);
    // One command per tick, identified by sequence rather than target size.
    let stamp = Stamp {
        epoch: 1,
        observed: pool.now - 1,
        command: pool.now - 1,
    };
    let replies = [Port::Queue, Port::Funds, Port::Ready, Port::Warming]
        .map(|port| pool.sample(&load, stamp, port, ISSUE));
    Trial {
        flags: read(stamp, ISSUE, ALL, &replies).unwrap(),
        hold: bill(pool.clone(), &load, 1),
        add: bill(pool, &load, 2),
    }
}

// A mask suffices iff no pair requiring opposite decisions looks alike.
fn sufficient(cases: &[Trial], mask: u8) -> bool {
    cases.iter().enumerate().all(|(i, a)| {
        cases[..i]
            .iter()
            .all(|b| (a.add < a.hold) == (b.add < b.hold) || (a.flags ^ b.flags) & mask != 0)
    })
}

fn cheapest(cases: &[Trial]) -> Option<u8> {
    (0..=ALL)
        .filter(|&mask| sufficient(cases, mask))
        .min_by_key(|m| m.count_ones())
}

fn family() -> [Trial; 7] {
    // Setup alone, with the leading call, or with another released job behind it.
    std::array::from_fn(|i| {
        if i == 6 {
            trial(true, 3, 1)
        } else {
            trial(i >= 3, i % 3 + 1, 3)
        }
    })
}

pub(crate) fn report() {
    let cases = family();
    let pair = Port::Queue as u8 | Port::Funds as u8;
    assert_eq!(cheapest(&cases[..6]), Some(pair));
    assert_eq!(cheapest(&cases), None);
    println!(
        "\nTrial at tick {ISSUE}: delayed spill 2, waits 0. Bills through tick {}:",
        END - 1
    );
    for (label, case) in [
        ("reserved", &cases[2]),
        ("funded", &cases[5]),
        ("early finish", &cases[6]),
    ] {
        println!("  {label}: hold {}, add {}", case.hold, case.add);
    }
    println!(
        "Minimum: queued + free reservation. Allow early finish: undecided even with all four flags."
    );
}

#[cfg(test)]
#[path = "sensor_tests.rs"]
mod tests;
