//! A sealed opening repair can arrive after some legal issues have run.
use super::{Bill, Case, Clock, Command, Pending, Phase, Policy, Source, deliver, literal, wire};
use std::error::Error;

pub(super) const GENERATED: &str = "\
8 1 Q 0 1 1 3 4 ok@6 B@4,B@5,A@6\n\
8 2 P 0 0 1 3 4 other@5,ok@6,ok@6 B@4,A@5+6,A@7\n\
8 3 Q 0 1 1 3 4 ok@7 B@4,B@5,A@6\n\
8 4 Q 0 1 1 3 4 - B@4,B@5,A@6\n\
8 5 Q 0 1 1 3 4 ok@5 A@4+5,B@6\n";

#[derive(Clone, Copy)]
enum Arm {
    Moving,
    Wait,
    Ready,
    Raw,
    Hold,
}

impl Arm {
    fn checkpoint(self) -> Policy {
        match self {
            Self::Moving | Self::Wait => Policy::Repair,
            Self::Ready => Policy::Ready,
            Self::Raw => Policy::Raw,
            Self::Hold => Policy::Hold,
        }
    }
}

#[derive(Debug, PartialEq, Eq)]
enum Outcome {
    Issued(Phase, u8),
    Refused,
    Blocked,
    UnusedRetry,
}

#[derive(Default, Debug, PartialEq, Eq)]
struct Report {
    bill: Bill,
    slots: Vec<(u8, usize, Outcome)>,
}

impl Report {
    fn cost(&self, case: &Case) -> (usize, usize, usize) {
        const MISS: usize = 5;
        let issued = self.bill.trace.reads.len();
        (
            self.bill.wire_bytes(),
            issued,
            MISS * (case.commands.len() - issued),
        )
    }
}

// Local restart state, not a new wire frame. It carries the original
// ticket and both progress cursors; the independent ledgers stay at the host.
#[derive(Debug, PartialEq, Eq)]
struct Saved {
    clock: Clock,
    opening_y_known: bool,
    complete: bool,
    odd_b: bool,
    pending: Option<Pending>,
    next: usize,
    slot: usize,
    delivery: usize,
}

impl Saved {
    fn start(case: &Case, arm: Arm, source: &Source, report: &mut Report) -> Self {
        let frame = wire::checkpoint(case.stamp, case.phase, case.word, arm.checkpoint().format());
        let (stamp, clock, complete) = wire::open(frame).unwrap();
        report.bill.checkpoint = frame.len();
        if matches!(arm, Arm::Moving | Arm::Wait)
            && (case.handover.is_some() || case.schedule.is_empty())
        {
            report.bill.retained = source.retained();
        }
        let pending = if matches!(arm, Arm::Moving | Arm::Wait) {
            case.handover.map(|request| {
                let ticket = wire::ticket(stamp, request, clock.phase);
                report.bill.request = ticket.len();
                Pending {
                    ticket,
                    cutoff: case.schedule.last().map_or(case.issue, |slot| slot.at),
                    admitted: None,
                }
            })
        } else {
            None
        };
        Self {
            clock,
            opening_y_known: clock.phase == Phase::P,
            complete,
            odd_b: false,
            pending,
            next: 0,
            slot: 0,
            delivery: 0,
        }
    }

    fn receive(&mut self, through: u8, case: &Case, source: &Source, report: &mut Report) {
        let Some(pending) = &mut self.pending else {
            return;
        };
        let unseen = &case.delivery[self.delivery..];
        let count = unseen.partition_point(|d| d.arrival <= through);
        let had_repair = pending.admitted.is_some();
        deliver(&unseen[..count], source, pending, &mut report.bill);
        self.delivery += count;
        if let Some(bits) = pending.admitted.filter(|_| !had_repair) {
            // Before repair, unknown z was represented by zero in the
            // projected clock. Transport the opening bits through committed Bs.
            self.clock.parities |= bits;
            if self.odd_b {
                self.clock.parities ^= (self.clock.parities & wire::Z) >> 1;
            }
            self.complete = true;
            self.odd_b = false;
        }
    }

    fn issue(&mut self, index: usize, case: &Case, arm: Arm) -> Outcome {
        if index < self.next {
            return Outcome::UnusedRetry;
        }
        if index > self.next {
            return Outcome::Blocked;
        }
        let command = case.commands[index];
        let expanded = case.handover.is_some();
        let known_y = self.complete || (self.opening_y_known && !self.odd_b);
        if (matches!(arm, Arm::Hold) && (expanded || !case.schedule.is_empty()))
            || (matches!(arm, Arm::Wait) && expanded && !self.complete)
            || (command == Command::A && !known_y)
            || !self.clock.tick(command, expanded)
        {
            return Outcome::Refused;
        }
        if command == Command::B && !self.complete {
            self.odd_b = !self.odd_b;
        }
        self.next += 1;
        Outcome::Issued(self.clock.phase, self.clock.x)
    }

    fn advance(
        &mut self,
        through: u8,
        case: &Case,
        source: &Source,
        arm: Arm,
        report: &mut Report,
    ) {
        while let Some((at, index)) = case.slot(self.slot).filter(|&(at, _)| at <= through) {
            self.receive(at, case, source, report);
            let outcome = self.issue(index, case, arm);
            if let Outcome::Issued(phase, x) = outcome {
                report.bill.trace.reads.push((phase, x));
            }
            if !case.schedule.is_empty() {
                report.slots.push((at, index, outcome));
            }
            self.slot += 1;
        }
        self.receive(through, case, source, report);
    }
}

fn play(case: &Case, arm: Arm) -> Report {
    let source = Source::seal(case.stamp, case.phase, case.word);
    let mut report = Report::default();
    let mut state = Saved::start(case, arm, &source, &mut report);
    state.advance(u8::MAX, case, &source, arm, &mut report);
    if case.schedule.is_empty() {
        let trace = &mut report.bill.trace;
        trace.held = case.commands.get(state.next).copied();
        if state.complete || case.handover.is_none() {
            trace.end = Some(state.clock.label(case.handover.is_some()));
        }
    }
    report
}

pub(super) fn replay(case: &Case, policy: Policy) -> Bill {
    let arm = match policy {
        Policy::Repair => Arm::Wait,
        Policy::Ready => Arm::Ready,
        Policy::Raw => Arm::Raw,
        Policy::Hold => Arm::Hold,
    };
    play(case, arm).bill
}

pub(super) fn report(case: &Case) -> Result<(), Box<dyn Error>> {
    let direct = literal(case);
    println!(
        "timed checkpoint {:?}, phase {:?}, menu at {:?}",
        case.stamp, case.phase, case.handover
    );
    for (name, arm) in [
        ("issue-while-waiting", Arm::Moving),
        ("wait-then-repair", Arm::Wait),
        ("upfront", Arm::Ready),
        ("raw", Arm::Raw),
        ("hold", Arm::Hold),
    ] {
        let result = play(case, arm);
        let (wire, issue_fee, missed_fee) = result.cost(case);
        let Report { bill, slots } = result;
        if !direct.reads.starts_with(&bill.trace.reads) {
            return Err(format!(
                "{name} disagrees with the literal prefix at {:?}",
                case.stamp
            )
            .into());
        }
        println!(
            "  {name}: wire={wire} (checkpoint={} request={} reply={}), retained={} B; issued={} missed={}; bill={} (wire={wire} issue={issue_fee} missed={missed_fee}); slots={slots:?}; receipts={:?}",
            bill.checkpoint,
            bill.request,
            bill.replies,
            bill.retained,
            bill.trace.reads.len(),
            case.commands.len() - bill.trace.reads.len(),
            wire + issue_fee + missed_fee,
            bill.arrivals
        );
    }
    Ok(())
}

#[cfg(test)]
#[path = "clock_repair_timed_tests.rs"]
mod tests;
