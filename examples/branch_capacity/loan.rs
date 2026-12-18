//! Return a two-seat loan on current-epoch acknowledgments, not estimated finishes.
use super::*;

#[path = "loan_tape.rs"]
mod tape;
#[cfg(test)]
#[path = "loan_tests.rs"]
mod tests;

const PEAK: usize = 2;
const RESTART: usize = PEAK + 1;
const LIMIT: u64 = CEILING * 2;
const MISS: u64 = 8;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Rule {
    AdmitAll,
    Drain,
    BlockA,
    Dated,
    Transfer,
}

#[derive(Debug, PartialEq, Eq)]
enum Return {
    Requested,
    Borrowed,
    Refused(u64),
    Installed(usize),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Bounds {
    busy: Option<usize>,
    lag: Option<usize>,
}

impl Bounds {
    fn fits(self, start: usize, deadline: usize) -> bool {
        matches!((self.busy, self.lag), (Some(b), Some(l)) if start + b + l <= deadline)
    }
}

#[derive(Default, Debug, PartialEq, Eq)]
struct Service {
    start: Option<usize>,
    ack: Option<usize>,
}

#[derive(Debug, PartialEq, Eq)]
struct Outcome {
    returned: Return,
    checks: u64,
    committed: u64,
    loan_ticks: usize,
    wait: usize,
    changes: [u64; 3],
    drain: usize,
    jobs: Vec<Service>,
}

impl Outcome {
    fn cost(&self, tape: &tape::Tape) -> u64 {
        let units: u64 = tape.jobs.iter().map(|j| u64::from(j.units)).sum();
        let missed = !matches!(self.returned, Return::Installed(at) if at <= tape.deadline);
        self.changes.iter().sum::<u64>()
            + self.checks
            + self.wait as u64
            + 2 * self.loan_ticks as u64
            + MISS * (units - self.committed + u64::from(missed))
    }
}

fn open(desk: &mut Desk, rule: Rule, cap: u64) -> Return {
    if rule == Rule::Transfer {
        install_transfer(desk, OPENING, &mut |_| {});
        return Return::Installed(PEAK);
    }
    if cap < LIMIT {
        return Return::Refused(LIMIT);
    }
    replay::apply(desk, Decision::Supply(LIMIT), OPENING, |_| {});
    Return::Borrowed
}

// B retains both slots after return. A may not bypass a refused head.
fn allow(
    rule: Rule,
    job: &Job,
    bounds: Bounds,
    now: usize,
    deadline: usize,
    checks: &mut u64,
) -> bool {
    match (rule, job.crew) {
        (Rule::Drain, _) | (Rule::BlockA, Crew::A) => false,
        (Rule::Dated, Crew::A) => {
            *checks += 1;
            bounds.fits(now, deadline)
        }
        _ => true,
    }
}

type Pending = [Option<(usize, usize)>; LIMIT as usize]; // acknowledgment tick and tape index

fn deliver(desk: &mut Desk, pending: &mut Pending, now: usize, out: &mut Outcome, deadline: usize) {
    for slot in pending {
        if let Some((at, i)) = *slot
            && at == now
        {
            let id = desk.saved.jobs[i].id;
            let Note::Completed(_, _, units) = replay::receipt(desk, desk.saved.epoch, id) else {
                unreachable!("only a grant schedules a current-epoch receipt")
            };
            out.jobs[i].ack = Some(now);
            if now <= deadline {
                out.committed += u64::from(units);
            }
            *slot = None;
        }
    }
}

fn admit(
    desk: &mut Desk,
    tape: &tape::Tape,
    rule: Rule,
    now: usize,
    pending: &mut Pending,
    out: &mut Outcome,
) {
    let index = |id| tape.jobs.binary_search_by_key(&id, |j| j.id).unwrap();
    desk.admit_if(
        now,
        |job| {
            out.returned != Return::Borrowed
                || allow(
                    rule,
                    job,
                    tape.jobs[index(job.id)].bounds,
                    now,
                    tape.deadline,
                    &mut out.checks,
                )
        },
        &mut |note| {
            if let Note::Granted(id, _) = note {
                // Only the plant sees service durations. The controller gets the receipt later.
                let i = index(id);
                let job = &tape.jobs[i];
                out.jobs[i].start = Some(now);
                *pending.iter_mut().find(|p| p.is_none()).unwrap() =
                    Some((now + job.busy + job.lag, i));
            }
        },
    );
}

fn play(tape: &tape::Tape, rule: Rule, restart: bool) -> Outcome {
    let mut desk = Desk::new(Policy::Install);
    for total in [1, 2] {
        replay::apply(&mut desk, Decision::Supply(total), OPENING, |_| {});
    }
    let setup = replay::paid(&desk.saved.totals);
    let mut pending = [None; LIMIT as usize];
    let mut out = Outcome {
        returned: Return::Requested,
        checks: 0,
        committed: 0,
        loan_ticks: 0,
        wait: 0,
        changes: [0; 3],
        drain: 0,
        jobs: tape.jobs.iter().map(|_| Service::default()).collect(),
    };
    let mut releases = tape.jobs.iter().peekable();
    for now in 1.. {
        if restart && now == RESTART {
            desk = desk.step(now, Event::Restart(FIRST_EPOCH + 1), |_| {});
        }
        deliver(&mut desk, &mut pending, now, &mut out, tape.deadline);
        if now == PEAK {
            out.returned = open(&mut desk, rule, tape.cap);
        } else if now > PEAK
            && out.returned == Return::Borrowed
            && (rule != Rule::Drain || desk.busy == [0, 0])
        {
            let leg = supply_leg(desk.saved.installed, OPENING, desk.busy, 0..=tape.cap);
            replay::apply(&mut desk, leg, OPENING, |_| {});
            if desk.saved.installed == OPENING {
                out.returned = Return::Installed(now);
            }
        }
        while let Some(job) = releases.next_if(|job| job.release == now) {
            assert!(desk.queue(now, job.id, job.crew, job.units, &mut |_| {}));
        }
        admit(&mut desk, tape, rule, now, &mut pending, &mut out);
        out.loan_ticks += usize::from(out.returned == Return::Borrowed);
        if matches!(out.returned, Return::Installed(_) | Return::Refused(_))
            && releases.peek().is_none()
            && desk.busy == [0, 0]
        {
            out.drain = now;
            break;
        }
    }
    let paid = replay::paid(&desk.saved.totals);
    out.changes = std::array::from_fn(|i| paid[i] - setup[i]);
    out.wait = desk.saved.totals.job_wait;
    for job in desk.saved.jobs.iter().filter(|j| j.work == Work::Waiting) {
        // A has no further capacity. Hand back the unstarted job at return or release.
        let Return::Installed(at) = out.returned else {
            unreachable!()
        };
        out.wait += at.saturating_sub(job.release);
    }
    out
}

pub(in super::super) fn run(path: Option<&str>) -> io::Result<()> {
    let text = match path {
        None => return tape::run(tape::DEMO),
        Some("-") => io::read_to_string(io::stdin())?,
        Some(path) => std::fs::read_to_string(path)?,
    };
    tape::run(&text)
}
