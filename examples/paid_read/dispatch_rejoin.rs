//! Same packet is weaker than the same continuation.
use super::*;

#[path = "dispatch_rejoin_replay.rs"]
mod replay;
#[cfg(test)]
#[path = "dispatch_rejoin_tests.rs"]
mod tests;

const LOW: Credit = Credit::from_bits(0);
const BASE: Tape = Tape {
    single: false,
    urgent_b: false,
    tail: false,
    probe_at: Some(REPLY_TICK),
    first_ack_lag: Some(0),
    repeat_ack: false,
    order: [0; 2],
};
const ALTERNATES: [Tape; 3] = [
    BASE,
    Tape {
        urgent_b: true,
        ..BASE
    },
    Tape {
        probe_at: None,
        ..BASE
    },
];

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Refusal {
    NotRequested,
    Denied,
    Outstanding,
    NoTie,
    Credit,
    Disagree,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct Ticket {
    packet: Packet,
    lane_b: bool,
    after: Credit,
}

fn same_pending(a: &Run, b: &Run) -> bool {
    a.desk.lanes == b.desk.lanes && a.desk.receiver == b.desk.receiver && a.pending == b.pending
}

fn ticket(live: &Run, comparator: &Run) -> Result<Ticket, Refusal> {
    if !same_pending(live, comparator) {
        return Err(Refusal::Outstanding);
    }
    let [Some(a), Some(b)] = comparator.desk.lanes.each_ref().map(|lane| lane.front()) else {
        return Err(Refusal::NoTie);
    };
    if a.express || b.express {
        return Err(Refusal::NoTie);
    }
    let (next, job) = match comparator.desk.credit {
        Credit::EVEN => (LOW, *a),
        LOW => (Credit::EVEN, *b),
        _ => return Err(Refusal::Credit),
    };
    if live.desk.credit != next {
        return Err(Refusal::Credit);
    }
    Ok(Ticket {
        packet: job.into(),
        lane_b: job.lane != A,
        after: next,
    })
}

fn agree<'a>(right: bool, worlds: impl IntoIterator<Item = &'a Pair>) -> Result<Ticket, Refusal> {
    if !right {
        return Err(Refusal::Denied);
    }
    let mut worlds = worlds.into_iter();
    let first = worlds.next().ok_or(Refusal::Disagree)?.ticket()?;
    for world in worlds {
        if world.ticket()? != first {
            return Err(Refusal::Disagree);
        }
    }
    Ok(first)
}

#[derive(Clone)]
struct Pair {
    live: Run,
    comparator: Run,
    effort: i64,
    peak: i64,
}

impl Pair {
    fn new(credit: Credit) -> Self {
        let mut live = Run::new();
        live.desk.credit = credit;
        Self {
            comparator: live.clone(),
            live,
            effort: 0,
            peak: 0,
        }
    }

    fn ticket(&self) -> Result<Ticket, Refusal> {
        ticket(&self.live, &self.comparator)
    }

    fn excess(&self) -> i64 {
        self.live.bill.cost() - self.comparator.bill.cost() + self.effort
    }

    fn charge(&mut self, price: i64) {
        self.effort += price;
        self.sample();
    }

    fn sample(&mut self) {
        self.peak = self.peak.max(self.excess());
    }

    fn phase(&mut self, tape: Tape, trial: Trial) -> [[Tick; 2]; END] {
        self.assert_drained();
        let trace = std::array::from_fn(|now| {
            let t = self.live.step(tape, trial, now);
            let b = self.comparator.step(tape, Trial::Never, now);
            self.sample();
            [t, b]
        });
        self.assert_drained();
        trace
    }

    fn assert_drained(&self) {
        assert!(self.live.drained() && self.comparator.drained());
    }

    fn bridge_start(&mut self, quiet: bool) {
        self.assert_drained();
        let mut jobs = burst(0, false);
        // Either ordinary send order can meet both bridge deadlines.
        for job in &mut jobs[1..] {
            job.due = END - 1;
        }
        let arrivals = &jobs[..jobs.len() - usize::from(quiet)];
        for arm in [&mut self.live, &mut self.comparator] {
            arm.step_with(BASE, Trial::Never, 0, arrivals, None);
        }
        self.sample();
    }

    fn bridge_finish(&mut self, pending: Option<Ticket>, restart: bool) -> [[Tick; 2]; END - 1] {
        // The queued instruction is checkpoint state along with the live FIFO,
        // exact credit, express packet in flight and any unreported receipts.
        let pending = if restart {
            let live = std::mem::replace(&mut self.live, Run::new());
            let saved = (live.checkpoint(), pending);
            self.live = Run::restore(saved.0);
            saved.1
        } else {
            pending
        };
        let trace = std::array::from_fn(|offset| {
            let now = offset + REPLY_TICK;
            let force = pending.filter(|_| now == REPLY_TICK);
            let a = self
                .live
                .step_with(BASE, Trial::Never, now, &[], force.map(|p| p.lane_b));
            let b = self
                .comparator
                .step_with(BASE, Trial::Never, now, &[], None);
            self.sample();
            if let Some(known) = force {
                assert_eq!(a.observed.sent, Some(known.packet));
                assert_eq!(a.observed.sent, b.observed.sent);
                assert_eq!(self.live.desk.credit, known.after);
                assert_eq!(self.live.desk.credit, self.comparator.desk.credit);
                assert!(same_pending(&self.live, &self.comparator));
            }
            [a, b]
        });
        self.assert_drained();
        trace
    }
}

pub(in super::super) fn demo() {
    replay::demo();
}
