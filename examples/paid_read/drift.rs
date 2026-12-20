use super::{Action, Receipt, Stamp, cases, issue, loss, plan};
use morph::credit::{Credit, Share};
use morph::paid_read::{PricedRead, ReadPlan};

#[cfg(test)]
#[path = "drift_tests.rs"]
mod tests;

const PHASE: usize = 16;
const CAP: usize = 9;
const PERIODS: [u64; 3] = [2, 4, 8];
const FEE: u64 = 1;
const SWITCH: u64 = 1;
const CONFIRMATIONS: u8 = 2;
const WITNESS: u64 = 2;
const LONG_DELAY: usize = 3;

fn quote() -> ReadPlan<3> {
    let [a, late_a, b, late_b] = cases();
    plan(&[a, a, a, late_a, b, b, b, late_b])
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Schedule {
    Keep,
    Fixed(u64),
    Respond(u64),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Issue {
    exposure: u64,
    turn: Action,
    attempted: bool,
    switched: bool,
    settled: Option<u64>,
}

#[derive(Clone, Copy)]
struct Audit {
    id: usize,
    stamp: Stamp,
    truth: Action,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct Host {
    schedule: Schedule,
    period: u64,
    due: u8,
    guess: Action,
    remaining: usize,
    credit: Credit,
    // The index is the immutable action ID. Charge the originating frame.
    issues: Vec<Issue>,
}

impl Host {
    fn new(schedule: Schedule) -> Self {
        Self {
            schedule,
            period: 0,
            due: 0,
            guess: Action::Counterclockwise,
            remaining: CAP,
            credit: Credit::from_bits(0),
            issues: Vec::new(),
        }
    }

    fn issue(
        &mut self,
        price: &PricedRead<'_>,
        scene: Receipt<2>,
        available: bool,
        acquire: impl FnOnce() -> Option<Receipt<3>>,
    ) {
        let period = match self.schedule {
            Schedule::Keep => 0,
            Schedule::Respond(_) if self.due != 0 => 1,
            Schedule::Fixed(p) | Schedule::Respond(p) => p,
        };
        let switched = period != self.period;
        self.period = period;
        let share = if period == 0 {
            Share::NOTHING
        } else {
            Share::of(1, period - 1).unwrap()
        };
        let grant;
        (grant, self.credit) = self.credit.grant(1, share);
        let attempted = grant == 1 && available && self.remaining > 0 && price.quote().buy;
        let turn = if attempted {
            self.remaining -= 1;
            let action = issue(*price, scene, None, acquire);
            if action != Action::Hold {
                self.guess = action;
            }
            action
        } else {
            self.guess
        };
        self.issues.push(Issue {
            exposure: scene.stamp.exposure,
            turn,
            attempted,
            switched,
            settled: None,
        });
    }

    fn settle(&mut self, now: usize, audit: Audit) {
        let Some(issue) = self.issues.get_mut(audit.id) else {
            return;
        };
        if issue.settled.is_some()
            || audit.stamp.domain != WITNESS
            || audit.stamp.exposure != issue.exposure
            || audit.stamp.arrival > now as u64
        {
            return;
        }
        let cost = loss(issue.turn, audit.truth);
        issue.settled = Some(cost);
        if cost == super::WRONG_COST {
            self.due = CONFIRMATIONS;
        } else if issue.attempted && cost == 0 {
            self.due = self.due.saturating_sub(1);
        }
    }
}

// Only the fixture sees the hidden chart. Pilot times are local ticks within
// an exposure; the independent witness arrives on the slower frame clock.
fn reflected(id: usize, drift: bool) -> bool {
    drift && (PHASE..2 * PHASE).contains(&id)
}

fn frame(host: &mut Host, price: &PricedRead<'_>, drift: bool) {
    let id = host.issues.len();
    let late = id % 4 == 2;
    let mut case = cases()[2 * usize::from(reflected(id, drift)) + usize::from(late)];
    case.scene.stamp.exposure = id as u64 + 1;
    case.pilots.stamp.exposure = case.scene.stamp.exposure;
    host.issue(price, case.scene, id % 8 != 4, || Some(case.pilots));
}

fn witness(id: usize, drift: bool) -> Audit {
    let delay = if id.is_multiple_of(2) { LONG_DELAY } else { 1 };
    Audit {
        id,
        stamp: Stamp {
            exposure: id as u64 + 1,
            arrival: (id + delay) as u64,
            domain: WITNESS,
        },
        truth: if reflected(id, drift) {
            Action::Clockwise
        } else {
            Action::Counterclockwise
        },
    }
}

fn deliver(host: &mut Host, now: usize, drift: bool) {
    for id in now.saturating_sub(LONG_DELAY)..host.issues.len() {
        let audit = witness(id, drift);
        if audit.stamp.arrival == now as u64 {
            host.settle(now, audit);
        }
    }
}

fn finish(host: &mut Host, price: &PricedRead<'_>, frames: usize, drift: bool) {
    for now in host.issues.len()..frames {
        deliver(host, now, drift);
        frame(host, price, drift);
    }
    for now in frames..frames + LONG_DELAY {
        deliver(host, now, drift);
    }
}

#[derive(Default, Debug, PartialEq, Eq)]
struct Bill {
    attempts: usize,
    wrong: usize,
    holds: usize,
    switches: usize,
    loss: u64,
}

fn bill(issues: &[Issue]) -> Bill {
    let mut b = Bill::default();
    for issue in issues {
        let cost = issue.settled.expect("drain the independent witness first");
        b.attempts += usize::from(issue.attempted);
        b.wrong += usize::from(cost == super::WRONG_COST);
        b.holds += usize::from(issue.turn == Action::Hold);
        b.switches += usize::from(issue.switched);
        b.loss += cost + FEE * u64::from(issue.attempted) + SWITCH * u64::from(issue.switched);
    }
    b
}

fn train(price: &PricedRead<'_>) -> u64 {
    PERIODS
        .into_iter()
        .min_by_key(|&period| {
            let mut host = Host::new(Schedule::Fixed(period));
            finish(&mut host, price, PHASE, false);
            bill(&host.issues).loss
        })
        .unwrap()
}

pub(crate) fn demo() {
    let plan = quote();
    let price = plan.at_fee(FEE).unwrap();
    let p = train(&price);
    println!("{PHASE} training frames, periods {PERIODS:?} -> {p}; test cap {CAP} attempts");
    println!("Attempt {FEE}, period change {SWITCH}, hold 2, wrong 8; late attempts hold.");
    for drift in [false, true] {
        let middle = if drift { "reflection" } else { "steady" };
        for schedule in [Schedule::Keep, Schedule::Fixed(p), Schedule::Respond(p)] {
            let mut host = Host::new(schedule);
            finish(&mut host, &price, 3 * PHASE, drift);
            println!("{middle} {schedule:?} total {}", bill(&host.issues).loss);
            for (i, phase) in host.issues.chunks_exact(PHASE).enumerate() {
                println!("  from frame {}: {:?}", i * PHASE, bill(phase));
            }
        }
    }
}
