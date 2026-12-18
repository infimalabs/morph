//! Settle one diversion, not just a prediction of the unsteered endpoint.
use super::{Chart, HOLD, LAST, Model, OPENING, Reading, WRONG, equal_bands, track};

const ISSUE: usize = LAST - 1;
const STROKE: i64 = 4;
const STEP: i64 = 2;
const HALF_FEE: u64 = 1;
const DIRECT_FEE: u64 = 2;
const COMMAND_FEE: u64 = 1;
const SWITCH_FEE: u64 = 1;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Arm {
    Hold,
    Prepaid,
    Late,
    Lost,
    Stale,
    Shared,
    Separate,
    Direct,
}

const ARMS: [Arm; 8] = [
    Arm::Hold,
    Arm::Prepaid,
    Arm::Late,
    Arm::Lost,
    Arm::Stale,
    Arm::Shared,
    Arm::Separate,
    Arm::Direct,
];

#[derive(Clone, Copy)]
struct Motion {
    velocity: i64,
    reverses: bool,
}

impl Motion {
    fn advance(self, x: u64, tick: usize) -> u64 {
        let reverse = tick == LAST && self.reverses;
        x.checked_add_signed(if reverse {
            -self.velocity
        } else {
            self.velocity
        })
        .unwrap()
    }
}

// The decision sees only an on-time reply. A freshly issued shared read
// occupies the slot even when it answers immediately.
fn choose(chart: &Chart<'_>, model: &Model<'_>, reply: Option<Reading>, free: bool) -> Option<i64> {
    let paths = track(chart, model, reply.as_slice(), ISSUE);
    if paths.is_empty() {
        return None;
    }
    [0, -STROKE, STROKE].into_iter().find(|&dx| {
        (dx == 0 || free)
            && paths.iter().all(|p| {
                p.x[LAST]
                    .checked_add_signed(dx)
                    .is_some_and(|x| model.window.contains(&x))
            })
    })
}

#[derive(Debug)]
struct Outcome {
    read_issue: Option<usize>,
    delivery: Option<Reading>,
    stroke: Option<i64>,
    settled: u64,
    complete: Option<usize>,
    read_fee: u64,
    penalty: u64,
}

impl Outcome {
    fn issued(&self) -> bool {
        self.stroke.is_some_and(|dx| dx != 0)
    }

    fn total(&self) -> u64 {
        self.read_fee + u64::from(self.issued()) * (COMMAND_FEE + SWITCH_FEE) + self.penalty
    }
}

fn run(chart: &Chart<'_>, model: &Model<'_>, motion: Motion, arm: Arm, transit: usize) -> Outcome {
    let opening = model.start.start;
    let current = motion.advance(opening, ISSUE);
    let read_issue = match arm {
        Arm::Hold => None,
        Arm::Shared | Arm::Separate | Arm::Direct => Some(ISSUE),
        _ => Some(0),
    };
    let delivery = read_issue.filter(|_| arm != Arm::Lost).map(|_| {
        let (sampled, x) = if arm == Arm::Stale {
            (0, opening)
        } else {
            (ISSUE, current)
        };
        let mut code = chart.encode(x).unwrap();
        let depth = if arm == Arm::Direct { 3 } else { 1 };
        code[depth..].fill(0);
        Reading {
            sampled,
            arrival: ISSUE + usize::from(arm == Arm::Late),
            code,
            depth,
        }
    });
    let heard = delivery.filter(|r| r.sampled == ISSUE && r.arrival <= ISSUE);
    // Only the direct instrument also discloses current velocity. Its
    // reading does not revoke the right to reverse on the following step.
    let visible = Model {
        velocities: if arm == Arm::Direct && heard.is_some() {
            std::slice::from_ref(&motion.velocity)
        } else {
            model.velocities
        },
        start: model.start.clone(),
        window: model.window.clone(),
        reverse_after: model.reverse_after,
    };
    let completion = ISSUE + transit;
    let slot = arm != Arm::Shared && completion <= LAST;
    let stroke = choose(chart, &visible, heard, slot);
    let complete = stroke.filter(|&dx| dx != 0).map(|_| completion);
    let settled = motion
        .advance(current, LAST)
        .checked_add_signed(stroke.unwrap_or(0))
        .unwrap();
    let penalty = match stroke {
        None => HOLD,
        Some(_) if model.window.contains(&settled) => 0,
        Some(_) => WRONG,
    };
    let read_fee = match arm {
        Arm::Hold => 0,
        Arm::Direct => DIRECT_FEE,
        _ => HALF_FEE,
    };
    Outcome {
        read_issue,
        delivery,
        stroke,
        complete,
        settled,
        read_fee,
        penalty,
    }
}

fn fixture(velocities: &[i64], reversal: bool) -> Model<'_> {
    Model {
        start: OPENING..OPENING + 1,
        velocities,
        reverse_after: reversal.then_some(ISSUE),
        window: OPENING..OPENING + 1,
    }
}

pub(crate) fn demo() {
    let ends = equal_bands();
    let chart = ends.view();
    println!(
        "target=[{OPENING},{}) read={HALF_FEE} direct={DIRECT_FEE} command={COMMAND_FEE} switch={SWITCH_FEE} hold={HOLD} wrong={WRONG}",
        OPENING + 1
    );
    for model in [
        fixture(&[-STEP, STEP], false),
        fixture(&[-STEP, STEP], true),
        fixture(&[0], false),
    ] {
        for &velocity in model.velocities {
            let reverses = model.reverse_after.is_some();
            println!("plant v={velocity} reversal allowed and taken={reverses}");
            for arm in ARMS {
                let r = run(&chart, &model, Motion { velocity, reverses }, arm, 1);
                let commands = usize::from(r.issued());
                println!(
                    "{arm:?} read@{:?} sample={:?} delivery={:?} reads={} fee={} issue={:?} dx={:?} complete={:?} commands={commands} switches={commands} x[{LAST}]={} loss={} total={}",
                    r.read_issue,
                    r.delivery.map(|d| d.sampled),
                    r.delivery.map(|d| d.arrival),
                    usize::from(r.read_issue.is_some()),
                    r.read_fee,
                    r.issued().then_some(ISSUE),
                    r.stroke,
                    r.complete,
                    r.settled,
                    r.penalty,
                    r.total()
                );
            }
        }
    }
}

#[cfg(test)]
#[path = "route_tests.rs"]
mod tests;
