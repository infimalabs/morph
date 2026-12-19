//! Same packet is weaker than the same continuation.
use super::*;

#[path = "dispatch_rejoin_replay.rs"]
mod replay;
#[cfg(test)]
#[path = "dispatch_rejoin_tests.rs"]
mod tests;

const LOW: Credit = Credit::from_bits(0);
const ALTERNATES: [Tape; 3] = [
    EARLY_A,
    EARLY_B,
    Tape {
        probe_at: None,
        ..EARLY_A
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

fn same_pending(a: &Run, b: &Run, settles: Option<usize>) -> bool {
    // This turn has no acquisition. An ordinary delivery's ACK is
    // collected immediately; ID 0 can leave delayed receipts. `send`
    // stamps each flight into the receiver slot that matches its due tick.
    let stays = |&&(due, job): &&(usize, Job)| settles != Some(due) || job.id == 0;
    a.desk.lanes == b.desk.lanes
        && a.pending == b.pending
        && a.desk
            .receiver
            .iter()
            .zip(&b.desk.receiver)
            .all(|(left, right)| left.as_ref().filter(stays) == right.as_ref().filter(stays))
}

fn ticket(live: &Run, comparator: &Run, settles: Option<usize>) -> Result<Ticket, Refusal> {
    if !same_pending(live, comparator, settles) {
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

fn agree<'a>(
    right: bool,
    settles: Option<usize>,
    worlds: impl IntoIterator<Item = &'a Pair>,
) -> Result<Ticket, Refusal> {
    if !right {
        return Err(Refusal::Denied);
    }
    let mut worlds = worlds.into_iter();
    let issue = |p: &Pair| ticket(&p.live, &p.comparator, settles);
    let first = issue(worlds.next().ok_or(Refusal::Disagree)?)?;
    for world in worlds {
        if issue(world)? != first {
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

    fn step(
        &mut self,
        tape: Tape,
        trial: Trial,
        now: usize,
        arrivals: &[Job],
        decide: impl FnOnce(Option<bool>) -> Option<bool>,
    ) -> [Tick; 2] {
        let a = self.live.step_with(tape, trial, now, arrivals, decide);
        let b = self
            .comparator
            .step_with(tape, Trial::Never, now, arrivals, |_| None);
        self.sample();
        [a, b]
    }

    fn phase(&mut self, tape: Tape, trial: Trial) -> [[Tick; 2]; END] {
        self.assert_drained();
        let opening = burst(0, tape.urgent_b);
        let trace = std::array::from_fn(|now| {
            self.step(tape, trial, now, tape.releases(now, &opening), |r| r)
        });
        self.assert_drained();
        trace
    }

    fn assert_drained(&self) {
        assert!(self.live.drained() && self.comparator.drained());
    }

    fn bridge_start(&mut self, quiet: bool) {
        self.assert_drained();
        let jobs = bridge_jobs();
        self.step(
            EARLY_A,
            Trial::Never,
            0,
            &jobs[..jobs.len() - usize::from(quiet)],
            |_| None,
        );
    }

    fn take_turn(&mut self, now: usize, arrivals: &[Job], force: Option<Ticket>) -> [Tick; 2] {
        let lane = force.map(|p| p.lane_b);
        let [a, b] = self.step(EARLY_A, Trial::Never, now, arrivals, |_| lane);
        if let Some(known) = force {
            assert_eq!(a.observed.sent, Some(known.packet));
            assert_eq!(a.observed.sent, b.observed.sent);
            assert_eq!(self.live.desk.credit, known.after);
            assert_eq!(self.live.desk.credit, self.comparator.desk.credit);
            assert!(same_pending(&self.live, &self.comparator, None));
        }
        [a, b]
    }

    fn bridge_finish(
        &mut self,
        mut pending: Option<Ticket>,
        restart: bool,
    ) -> [[Tick; 2]; END - 1] {
        if restart {
            self.live.restart();
        }
        let trace = std::array::from_fn(|offset| self.take_turn(1 + offset, &[], pending.take()));
        self.assert_drained();
        trace
    }
}

fn bridge_jobs() -> [Job; 3] {
    let mut jobs = burst(0, false);
    // Either ordinary order can meet both bridge deadlines.
    for job in &mut jobs[1..] {
        job.due = END - 1;
    }
    jobs
}

pub(in super::super) fn demo() {
    replay::demo();
}
