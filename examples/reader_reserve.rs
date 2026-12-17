//! One signed reading per tick. A look at the other port displaces a useful sample.
use morph::cubic::{CubicStep, Orientation};
use morph::split::shares;

const CAP: u8 = 64;
const NEVER: u8 = u8::MAX;

#[derive(Clone, Copy, Debug)]
enum Clock {
    FixedPort,
    NoReserve,
    Period(u8),
    Doubling,
    Named,
}

struct Reader {
    primary: usize,
    last: [u8; 2], // magnitude in detector counts, not the sign or the source vector
    due: u8,       // 0: inspect the other port next; NEVER: no scheduled inspection
    span: f64,     // scale before rounding onto the tick grid
}

impl Reader {
    fn new(primary: usize) -> Self {
        Self {
            primary,
            last: [0; 2],
            due: 1,
            span: 1.0,
        }
    }

    fn port(&self, clock: Clock) -> usize {
        self.primary ^ usize::from(self.due == 0 && !matches!(clock, Clock::FixedPort))
    }

    fn accept(&mut self, port: usize, signed: i8, clock: Clock, factors: [f64; 2]) {
        if matches!(clock, Clock::FixedPort) {
            return;
        }
        let magnitude = signed.unsigned_abs();
        let old = std::mem::replace(&mut self.last[port], magnitude);
        if port == self.primary {
            if old != magnitude {
                self.span = 1.0;
                self.due = 0;
            } else if self.due != NEVER {
                self.due -= 1;
            }
        } else if magnitude > self.last[self.primary] {
            self.primary = port;
            self.span = 1.0;
            self.due = 1; // take the new primary sample, then recheck the displaced port
        } else {
            self.due = match clock {
                Clock::NoReserve => NEVER,
                Clock::Period(n) => n - 1,
                Clock::Named | Clock::Doubling => {
                    let factor = if matches!(clock, Clock::Named) {
                        factors[usize::from(self.last.iter().all(|&v| v != 0))]
                    } else {
                        2.0
                    };
                    self.span = (self.span * factor).min(f64::from(CAP));
                    self.span.ceil() as u8 - 1
                }
                Clock::FixedPort => unreachable!(),
            };
        }
    }
}

// The fixture specifies desired signed responses, then synthesizes the input
// with the dual basis. Only the selected physical projection reaches the reader.
fn source([g, p]: [f64; 2], [u, v]: [i8; 2]) -> [f64; 2] {
    let delta = f64::from(u - v) / (g - p);
    [f64::from(u) + (1.0 - g) * delta, f64::from(u) - g * delta]
}

fn measure(share: f64, [l, r]: [f64; 2]) -> i8 {
    (share * l + (1.0 - share) * r).round() as i8
}

#[derive(Default)]
struct Bill {
    ticks: u64,
    probes: u64,
    switches: u64,
    loss: [u64; 3], // before, during and after visit
    late: [usize; 2],
    missed: [usize; 2],
}

impl Bill {
    fn total(&self) -> u64 {
        self.loss.iter().sum()
    }
}

#[derive(Clone, Copy, Debug)]
enum Tape {
    Steady,
    Common,
    Visit(usize),
}

fn score(tape: Tape, clock: Clock, cuts: [f64; 2], factors: [f64; 2]) -> Bill {
    let mut bill = Bill::default();
    let duration = match tape {
        Tape::Visit(n) => n,
        _ => 192,
    };
    for mirror in 0..2 {
        for start in 0..2 {
            for offset in 0..usize::from(CAP) {
                let onset = 256 + offset;
                let end = onset + duration;
                let mut reader = Reader::new(start);
                let mut previous = None;
                let mut first = [None; 2];
                for tick in 0..end + 128 {
                    let epoch = usize::from(tick >= onset) + usize::from(tick >= end);
                    let other = match tape {
                        Tape::Common => 1,
                        Tape::Visit(_) if epoch == 1 => 2,
                        _ => 0,
                    };
                    let mut amps: [i8; 2] = [1, other];
                    if mirror == 1 {
                        amps.swap(0, 1);
                    }
                    let best = amps[0].max(amps[1]);
                    if epoch > 0 && amps[reader.primary] == best {
                        first[epoch - 1].get_or_insert(tick);
                    }
                    let port = reader.port(clock); // chosen before acquisition
                    let sign = if tick & 1 == 0 { 1 } else { -1 };
                    let second = match tape {
                        Tape::Common => sign,
                        _ if tick & 2 == 0 => 1,
                        _ => -1,
                    };
                    let signs = [sign, second];
                    let x = source(cuts, [amps[0] * signs[0], amps[1] * signs[1]]);
                    let read = measure(cuts[port], x);
                    assert_eq!(read, amps[port] * signs[port]);
                    bill.loss[epoch] += u64::from((best - read.abs()) as u8);
                    bill.probes += u64::from(port != reader.primary);
                    bill.switches += u64::from(previous.is_some_and(|old| old != port));
                    bill.ticks += 1;
                    previous = Some(port);
                    reader.accept(port, read, clock, factors);
                }
                for (i, (seen, from)) in first.into_iter().zip([onset, end]).enumerate() {
                    if let Some(tick) = seen {
                        bill.late[i] = bill.late[i].max(tick - from);
                    } else {
                        bill.missed[i] += 1;
                    }
                }
            }
        }
    }
    bill
}

fn main() {
    let steps = [2.0, 1.0].map(|q| CubicStep::new(q, Orientation::Forward).unwrap().scale());
    let cuts = steps.map(|s| shares(s)[1]);
    let factors = steps.map(|s| s.factor().unwrap());
    // Exact detector counts on the bounded fixture. Same incumbent history,
    // three different next readings at the other port, no common sign forecast.
    for next in [0, 2, -2] {
        let x = source(cuts, [1, next]);
        assert_eq!([measure(cuts[0], x), measure(cuts[1], x)], [1, next]);
    }
    for tape in [
        Tape::Steady,
        Tape::Common,
        Tape::Visit(1),
        Tape::Visit(16),
        Tape::Visit(192),
    ] {
        println!(
            "{tape:?}: 256 cases; reads probes port-changes | lost amplitude before/away/back | worst alignment lag among hits, misses (away/back)"
        );
        let base = score(tape, Clock::NoReserve, cuts, factors);
        for clock in [
            Clock::FixedPort,
            Clock::NoReserve,
            Clock::Period(2),
            Clock::Period(8),
            Clock::Period(CAP),
            Clock::Doubling,
            Clock::Named,
        ] {
            let b = if matches!(clock, Clock::NoReserve) {
                &base
            } else {
                &score(tape, clock, cuts, factors)
            };
            println!(
                "  {clock:?} {} {} {} | {:?} | {:?} {:?}",
                b.ticks, b.probes, b.switches, b.loss, b.late, b.missed
            );
            if matches!(clock, Clock::Named) {
                let saved = i128::from(base.total()) - i128::from(b.total());
                let extra = i128::from(b.switches) - i128::from(base.switches);
                println!(
                    "  net saving vs no reserve = {saved} amplitude counts - {extra} * price per port change"
                );
                match tape {
                    Tape::Steady => assert_eq!(b.loss[2], 256 * 128 / u64::from(CAP)),
                    Tape::Common => assert_eq!(b.total(), 0),
                    Tape::Visit(1) => assert_eq!(b.missed[0], 256),
                    Tape::Visit(192) => {
                        assert_eq!(base.missed[0], 256);
                        assert_eq!(b.missed, [0, 0]);
                        assert!(b.late[0] <= usize::from(CAP));
                    }
                    _ => (),
                }
            }
        }
    }
}
