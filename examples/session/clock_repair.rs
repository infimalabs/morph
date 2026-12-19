//! Restart from framed evidence, then execute the declared command tape.
#[path = "clock_repair_tape.rs"]
mod tape;
#[path = "clock_repair_timed.rs"]
mod timed;
#[path = "clock_repair_wire.rs"]
mod wire;

use std::error::Error;
use tape::{Case, Delivery};
use timed::replay;
use wire::{Format, Reply, Source, Stamp, Ticket, Y, Z};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Phase {
    P,
    Q,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Command {
    A,
    B,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Clock {
    phase: Phase,
    x: u8,
    parities: u8,
}

impl Clock {
    fn tick(&mut self, command: Command, expanded: bool) -> bool {
        match command {
            Command::A if self.phase == Phase::P || expanded => {
                self.x = (self.x + 2 * (self.parities & Y)) & 3;
                self.phase = Phase::P;
            }
            Command::A => return false,
            Command::B => {
                self.parities ^= (self.parities & Z) >> 1;
                self.phase = Phase::Q;
            }
        }
        true
    }

    fn label(self, expanded: bool) -> Self {
        if expanded {
            self
        } else {
            Self {
                parities: self.parities & !wire::missing(self.phase),
                ..self
            }
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Receipt {
    Accepted,
    Stale,
    WrongCheckpoint,
    WrongRequest,
    WrongField,
    Empty,
    Refused,
    Duplicate,
    Late,
}

#[derive(Debug, PartialEq, Eq)]
struct Pending {
    ticket: Ticket,
    cutoff: u8,
    admitted: Option<u8>,
}

impl Pending {
    fn receive(&mut self, arrived: u8, [epoch, id, nonce, fields, value]: Reply) -> Receipt {
        let [expected_epoch, expected_id, expected_nonce, expected_fields] = self.ticket;
        if arrived > self.cutoff {
            return Receipt::Late;
        }
        if epoch != expected_epoch {
            return Receipt::Stale;
        }
        if id != expected_id {
            return Receipt::WrongCheckpoint;
        }
        if nonce != expected_nonce {
            return Receipt::WrongRequest;
        }
        if fields != expected_fields {
            return Receipt::WrongField;
        }
        match value {
            wire::DENIED => Receipt::Refused,
            wire::EMPTY => Receipt::Empty,
            _ if value & !fields != 0 => Receipt::WrongField,
            _ if self.admitted.is_some() => Receipt::Duplicate,
            _ => {
                self.admitted = Some(value);
                Receipt::Accepted
            }
        }
    }
}

#[derive(Debug, Default, PartialEq, Eq)]
struct Trace {
    reads: Vec<(Phase, u8)>,
    held: Option<Command>,
    end: Option<Clock>,
}

// Independent three-coordinate referee. The consumer above never gets this
// state. Only the reader's observations and promised end label are compared.
fn literal(case: &Case) -> Trace {
    let [mut x, mut y, z] = case.word;
    let mut p = case.phase;
    let expanded = case.handover.is_some();
    let mut trace = Trace::default();
    for &command in &case.commands {
        match command {
            Command::A if p == Phase::Q && !expanded => {
                trace.held = Some(command);
                break;
            }
            Command::A => {
                x = (x + 2 * y) % 4;
                p = Phase::P;
            }
            Command::B => {
                y = (y + z) % 4;
                p = Phase::Q;
            }
        }
        trace.reads.push((p, x));
    }
    let parities = match (expanded, p) {
        (true, _) => y % 2 + 2 * (z % 2),
        (false, Phase::P) => y % 2,
        (false, Phase::Q) => 0,
    };
    trace.end = Some(Clock {
        phase: p,
        x,
        parities,
    });
    trace
}

#[derive(Clone, Copy)]
enum Policy {
    Repair,
    Ready,
    Raw,
    Hold,
}

const POLICIES: [Policy; 4] = [Policy::Repair, Policy::Ready, Policy::Raw, Policy::Hold];
const NAMES: [&str; POLICIES.len()] = ["repair", "upfront", "raw", "hold"];

impl Policy {
    fn format(self) -> Format {
        match self {
            Self::Repair | Self::Hold => Format::Old,
            Self::Ready => Format::Ready,
            Self::Raw => Format::Raw,
        }
    }
}

#[derive(Debug, Default, PartialEq, Eq)]
struct Bill {
    checkpoint: usize,
    request: usize,
    replies: usize,
    retained: usize,
    trace: Trace,
    arrivals: Vec<(u8, Receipt)>,
}

impl Bill {
    fn wire_bytes(&self) -> usize {
        self.checkpoint + self.request + self.replies
    }
}

fn deliver(deliveries: &[Delivery], source: &Source, pending: &mut Pending, bill: &mut Bill) {
    for d in deliveries {
        let bytes = d.reply(source, pending.ticket);
        bill.replies += bytes.len();
        bill.arrivals
            .push((d.arrival, pending.receive(d.arrival, bytes)));
    }
}

fn report(cases: &[Case]) -> Result<(), Box<dyn Error>> {
    let mut totals = [(0, 0, 0); POLICIES.len()];
    let mut untimed = false;
    for case in cases {
        if !case.schedule.is_empty() {
            timed::report(case)?;
            continue;
        }
        untimed = true;
        let direct = literal(case);
        println!(
            "checkpoint {:?}, phase {:?}, menu at {:?}, issue {}",
            case.stamp, case.phase, case.handover, case.issue
        );
        for (i, policy) in POLICIES.into_iter().enumerate() {
            let bill = replay(case, policy);
            if bill.trace.end.is_some() && bill.trace != direct {
                return Err(format!(
                    "{} disagrees with literal replay at {:?}",
                    NAMES[i], case.stamp
                )
                .into());
            }
            totals[i].0 += bill.wire_bytes();
            totals[i].1 += bill.retained;
            totals[i].2 += bill.trace.reads.len();
            println!(
                "  {}: wire={} (checkpoint={} request={} reply={}), retained={} B; reads={:?} hold={:?}; receipts={:?}",
                NAMES[i],
                bill.wire_bytes(),
                bill.checkpoint,
                bill.request,
                bill.replies,
                bill.retained,
                bill.trace.reads,
                bill.trace.held,
                bill.arrivals
            );
        }
    }
    if !untimed {
        return Ok(());
    }
    for (name, (wire, kept, ticks)) in NAMES.into_iter().zip(totals) {
        println!(
            "{name}: {wire} B on wire, {kept} B sealed at source across checkpoints, {ticks} live ticks"
        );
    }
    Ok(())
}

pub(super) fn run(args: &[String]) -> Result<(), Box<dyn Error>> {
    let text = match args {
        [] => [tape::GENERATED, timed::GENERATED].concat(),
        [file] => std::fs::read_to_string(file)?,
        _ => return Err("usage: session --clock-repair [FILE]".into()),
    };
    report(&tape::parse(&text)?)
}

#[cfg(test)]
#[path = "clock_repair_tests.rs"]
mod tests;
