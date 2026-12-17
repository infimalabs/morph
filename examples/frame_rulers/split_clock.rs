//! Does the golden receiver's sign mode make a useful review clock?
//!
//! A long plastic route delivers a second child five ticks after launch, and
//! that late completion needs a reviewer armed on its arrival tick. Every
//! policy decides at the end of tick `n` whether to arm `n + 1`, from reads
//! through `n` only; the emitter log and the obligations are scorer-only.

use crate::golden_receiver::advance;

const HORIZON: usize = 32;
/// Declared bill: an armed tick, a missed review, a launch made only to
/// excite a receiver, and a receiver reset.
const CHECK: i64 = 1;
const MISS: i64 = 8;
const LAUNCH: i64 = 2;
const RESET: i64 = 1;
const READ: i64 = 1;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Route {
    Short,
    Long,
}
use Route::{Long, Short};

impl Route {
    /// Child arrival offsets: `z^2 + z^3` and `z + z^5`.
    fn children(self) -> [usize; 2] {
        match self {
            Short => [2, 3],
            Long => [1, 5],
        }
    }
}

#[derive(Clone, Copy)]
struct Launch {
    tick: usize,
    route: Route,
    /// Extra transit on both children.
    transit: usize,
    /// The late child never arrives.
    cut: bool,
}

const fn launch(tick: usize, route: Route) -> Launch {
    Launch {
        tick,
        route,
        transit: 0,
        cut: false,
    }
}

struct Train {
    name: &'static str,
    launches: Vec<Launch>,
    /// Scorer-only tick of a planted disturbance.
    disturbance: Option<usize>,
}

fn trains() -> Vec<Train> {
    let isolated = vec![launch(0, Long), launch(10, Short), launch(20, Long)];
    let shifted = isolated
        .iter()
        .map(|&l| Launch { transit: 1, ..l })
        .collect();
    vec![
        Train {
            name: "isolated",
            launches: isolated,
            disturbance: None,
        },
        Train {
            name: "odd extra transit",
            launches: shifted,
            disturbance: None,
        },
        Train {
            name: "overlapping",
            launches: vec![
                launch(0, Long),
                launch(1, Short),
                launch(10, Long),
                launch(12, Long),
            ],
            disturbance: None,
        },
        Train {
            name: "cancelling",
            launches: vec![launch(5, Long), launch(6, Long)],
            disturbance: Some(7),
        },
        Train {
            name: "interrupted",
            launches: vec![
                Launch {
                    cut: true,
                    ..launch(0, Long)
                },
                launch(11, Long),
            ],
            disturbance: Some(5),
        },
    ]
}

/// Merged arrivals on the one port, and the scorer's review ticks.
fn tape(launches: &[Launch]) -> ([i64; HORIZON], [bool; HORIZON]) {
    let mut arrivals = [0; HORIZON];
    let mut due = [false; HORIZON];
    for l in launches {
        let [first, late] = l.route.children().map(|d| l.tick + l.transit + d);
        for (tick, arrives) in [(first, true), (late, !l.cut)] {
            if arrives && tick < HORIZON {
                arrivals[tick] += 1;
            }
        }
        if l.route == Long && !l.cut && late < HORIZON {
            due[late] = true;
        }
    }
    (arrivals, due)
}

/// Every uncut launch history, by effective launch tick, that reproduces the
/// tape; returns the distinct review schedules. Transit is indistinguishable
/// from launch time on this port, so it is folded into the launch tick.
fn histories(arrivals: &[i64; HORIZON]) -> Vec<Vec<usize>> {
    fn search(rest: &mut [i64; HORIZON], due: &mut Vec<usize>, out: &mut Vec<Vec<usize>>) {
        let Some(a) = rest.iter().position(|&c| c > 0) else {
            let mut schedule = due.clone();
            schedule.sort_unstable();
            if !out.contains(&schedule) {
                out.push(schedule);
            }
            return;
        };
        for route in [Short, Long] {
            let [first, late] = route.children();
            let Some(start) = a.checked_sub(first) else {
                continue;
            };
            let late = start + late;
            if late < HORIZON && rest[late] == 0 {
                continue;
            }
            rest[a] -= 1;
            if late < HORIZON {
                rest[late] -= 1;
            }
            if route == Long {
                due.push(late);
            }
            search(rest, due, out);
            if route == Long {
                due.pop();
            }
            rest[a] += 1;
            if late < HORIZON {
                rest[late] += 1;
            }
        }
    }
    let mut out = Vec::new();
    search(&mut arrivals.clone(), &mut Vec::new(), &mut out);
    out
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Policy {
    Never,
    Every,
    /// Arm every tick of one parity, calibrated on a separate train.
    Parity(usize),
    /// A private receiver excited by one extra long launch at tick 0.
    Excited,
    /// Arm `n + 1` when the tap read at `n` is negative: its next value is
    /// then positive whatever arrives.
    Tap,
    /// As `Tap`, but zero the receiver after an arrival on an armed tick.
    TapReset,
    /// Decode arrivals directly: a first child with no second child on the
    /// next tick is a long launch, so arm three ticks later.
    Contact,
}

impl Policy {
    fn name(self) -> String {
        match self {
            Policy::Never => "never".into(),
            Policy::Every => "every tick".into(),
            Policy::Parity(p) => format!("period two, phase {p}"),
            Policy::Excited => "tap with private launch".into(),
            Policy::Tap => "tap-gated".into(),
            Policy::TapReset => "tap, reset on contact".into(),
            Policy::Contact => "contact countdown".into(),
        }
    }
}

#[derive(Debug, PartialEq, Eq)]
struct Run {
    armed: [bool; HORIZON],
    launches: i64,
    resets: i64,
    reads: usize,
    /// Peak integers the policy itself keeps between ticks.
    words: usize,
}

fn simulate(policy: Policy, arrivals: &[i64; HORIZON]) -> Run {
    let mut armed = [false; HORIZON];
    let (mut launches, mut resets, mut words) = (0, 0, 0);
    let mut reads = 0;
    let mut receiver = [0; 3];
    let mut previous = 0;
    let mut extra = [0; HORIZON];
    let mut pending = [0i64; HORIZON + 4];
    let mut candidates = 0;
    if policy == Policy::Excited {
        launches = 1;
        for d in Long.children() {
            extra[d] += 1;
        }
    }
    for n in 0..HORIZON - 1 {
        let u = arrivals[n];
        let arm = match policy {
            Policy::Never => false,
            Policy::Every => true,
            Policy::Parity(p) => {
                words = 1;
                (n + 1) % 2 == p
            }
            Policy::Excited | Policy::Tap | Policy::TapReset => {
                reads += 1;
                let (_, mut read) = advance(&mut receiver, u + extra[n]);
                assert_eq!(read, u + extra[n] - previous, "the tap is U/(1+z)");
                // The acquired tap and its prior effective read recover the
                // current arrival count. Reset needs no second observation.
                if policy == Policy::TapReset && armed[n] && read + previous > 0 {
                    receiver = [0; 3];
                    read = 0;
                    resets += 1;
                }
                previous = read;
                words = if policy == Policy::Excited { 4 } else { 1 };
                read < 0
            }
            Policy::Contact => {
                reads += 1;
                let unexplained = (u - pending[n]).max(0);
                let shorts = candidates.min(unexplained);
                for _ in shorts..candidates {
                    pending[n + 3] += 1;
                }
                candidates = unexplained - shorts;
                let held = pending[n + 1..].iter().filter(|&&c| c > 0).count();
                words = words.max(held + 1);
                pending[n + 1] > 0
            }
        };
        armed[n + 1] = arm;
    }
    Run {
        armed,
        launches,
        resets,
        reads,
        words,
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
struct Score {
    served: usize,
    missed: usize,
    idle: usize,
    reads: usize,
    bill: i64,
}

impl Score {
    fn priced(&self, read_price: i64) -> i64 {
        self.bill + read_price * self.reads as i64
    }
}

fn score(run: &Run, due: &[bool; HORIZON]) -> Score {
    let mut s = Score {
        reads: run.reads,
        ..Score::default()
    };
    for (&armed, &due) in run.armed.iter().zip(due) {
        match (armed, due) {
            (true, true) => s.served += 1,
            (false, true) => s.missed += 1,
            (true, false) => s.idle += 1,
            (false, false) => {}
        }
    }
    s.bill = CHECK * (s.served + s.idle) as i64
        + MISS * s.missed as i64
        + LAUNCH * run.launches
        + RESET * run.resets;
    s
}

/// The first tick from which decisions match the review schedule to the end,
/// unless they still differ in the last two ticks (a latched alternator
/// differs on every other tick).
fn recovered(run: &Run, due: &[bool; HORIZON], from: usize) -> Option<usize> {
    match (from..HORIZON).rev().find(|&t| run.armed[t] != due[t]) {
        None => Some(from),
        Some(t) if t + 2 < HORIZON => Some(t + 1),
        Some(_) => None,
    }
}

/// The parity with most served reviews on longs launched at 0, 4 and 8.
fn calibrate() -> usize {
    let (arrivals, due) = tape(&[launch(0, Long), launch(4, Long), launch(8, Long)]);
    (0..2)
        .max_by_key(|&p| {
            (
                score(&simulate(Policy::Parity(p), &arrivals), &due).served,
                1 - p,
            )
        })
        .unwrap()
}

fn policies() -> [Policy; 7] {
    [
        Policy::Never,
        Policy::Every,
        Policy::Parity(calibrate()),
        Policy::Excited,
        Policy::Tap,
        Policy::TapReset,
        Policy::Contact,
    ]
}

pub(super) fn run() {
    println!(
        "One port merges the arrivals of short (z^2 + z^3) and long (z + z^5) launches into the forward golden cubic; its tap is U/(1+z). Each long launch's late child needs a reviewer armed on its arrival tick. Bill: {CHECK} per armed tick, {MISS} per missed review, {LAUNCH} per launch made only to excite a receiver, {RESET} per receiver reset. Compare free acquisition against {READ} per poll. {HORIZON} ticks; decisions use reads through the previous tick."
    );
    let policies = policies();
    let mut totals = vec![Score::default(); policies.len()];
    for train in trains() {
        let (arrivals, due) = tape(&train.launches);
        let reviews: Vec<usize> = (0..HORIZON).filter(|&t| due[t]).collect();
        let (mut receiver, mut tap) = ([0; 3], Vec::new());
        for &u in &arrivals[..24] {
            tap.push(advance(&mut receiver, u).1);
        }
        let fits = histories(&arrivals);
        let fit = match fits.len() {
            0 => "no uncut launch history fits the tape".into(),
            1 => "one review schedule fits the tape".into(),
            n => format!("{n} review schedules fit the tape: {fits:?}"),
        };
        println!("{}: reviews due at {reviews:?}; {fit}", train.name);
        println!("  tap reads through tick 23: {tap:?}");
        for (policy, total) in policies.iter().zip(&mut totals) {
            let r = simulate(*policy, &arrivals);
            let s = score(&r, &due);
            let recovery = train.disturbance.map(|d| match recovered(&r, &due, d) {
                Some(t) => format!("; matches the schedule from tick {t}"),
                None => "; still off schedule in the last two ticks".into(),
            });
            println!(
                "  {:<24} served {}, missed {}, idle checks {:>2}, extra launches {}, resets {}, kept words {}, polls {}; bill free reads {:>2}, priced reads {:>2}{}",
                policy.name(),
                s.served,
                s.missed,
                s.idle,
                r.launches,
                r.resets,
                r.words,
                s.reads,
                s.bill,
                s.priced(READ),
                recovery.unwrap_or_default()
            );
            total.served += s.served;
            total.missed += s.missed;
            total.idle += s.idle;
            total.reads += s.reads;
            total.bill += s.bill;
        }
    }
    println!("all five trains:");
    for (policy, s) in policies.iter().zip(&totals) {
        println!(
            "  {:<24} served {:>2}, missed {}, idle checks {:>3}, polls {:>3}; bill free reads {:>3}, priced reads {:>3}",
            policy.name(),
            s.served,
            s.missed,
            s.idle,
            s.reads,
            s.bill,
            s.priced(READ),
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn outcome(name: &str, policy: Policy) -> (Score, Option<usize>) {
        let train = trains().into_iter().find(|t| t.name == name).unwrap();
        let (arrivals, due) = tape(&train.launches);
        let r = simulate(policy, &arrivals);
        let recovery = train.disturbance.and_then(|d| recovered(&r, &due, d));
        (score(&r, &due), recovery)
    }

    #[test]
    fn acquiring_phase_breaks_the_free_read_tie_without_new_obligations() {
        let totals = |policy| {
            trains()
                .into_iter()
                .fold(Score::default(), |mut total, train| {
                    let (arrivals, due) = tape(&train.launches);
                    let s = score(&simulate(policy, &arrivals), &due);
                    total.served += s.served;
                    total.missed += s.missed;
                    total.reads += s.reads;
                    total.bill += s.bill;
                    total
                })
        };
        let tap = totals(Policy::Tap);
        let never = totals(Policy::Never);
        let contact = totals(Policy::Contact);
        assert_eq!((tap.served, tap.missed, tap.reads), (7, 3, 155));
        assert_eq!((contact.served, contact.missed, contact.reads), (8, 2, 155));
        assert_eq!(
            never.reads + totals(Policy::Every).reads + totals(Policy::Parity(1)).reads,
            0
        );
        assert_eq!(tap.priced(0), never.priced(0));
        assert_eq!((tap.priced(READ), never.priced(READ)), (235, 80));
        assert_eq!(contact.priced(READ), 180);
    }

    #[test]
    fn the_tap_carries_the_late_phase_but_latches_like_a_parity_counter() {
        assert_eq!(calibrate(), 1);
        for name in ["isolated", "odd extra transit", "overlapping"] {
            let (tap, _) = outcome(name, Policy::Tap);
            let (contact, _) = outcome(name, Policy::Contact);
            assert_eq!((tap.missed, contact.missed, contact.idle), (0, 0, 0));
            assert!(tap.idle >= 12, "{name}: the alternator keeps arming");
        }
        let (parity, _) = outcome("odd extra transit", Policy::Parity(1));
        assert_eq!((parity.served, parity.missed), (0, 2));
        // Without a launch the private receiver would never alternate; with one
        // it is the calibrated timer plus a bill, and real traffic moves it.
        let (excited, _) = outcome("odd extra transit", Policy::Excited);
        assert_eq!(excited.missed, 1);
    }

    #[test]
    fn a_cancelling_tape_cannot_name_its_reviews_and_a_cut_child_unlatches_late() {
        let (arrivals, _) = tape(&trains()[3].launches);
        assert_eq!(histories(&arrivals), [vec![], vec![10, 11]]);
        for policy in [Policy::Tap, Policy::Contact] {
            assert_eq!(outcome("cancelling", policy).0.missed, 2);
        }
        assert_eq!(outcome("cancelling", Policy::Every).0.missed, 0);
        let (arrivals, _) = tape(&trains()[4].launches);
        assert!(histories(&arrivals).is_empty());
        let (tap, recovery) = outcome("interrupted", Policy::Tap);
        assert_eq!((tap.missed, recovery), (1, None));
        let (contact, recovery) = outcome("interrupted", Policy::Contact);
        assert_eq!((contact.missed, contact.idle, recovery), (0, 1, Some(6)));
    }

    #[test]
    fn a_reset_on_contact_mistakes_an_overlapping_child_for_completion() {
        let (reset, _) = outcome("overlapping", Policy::TapReset);
        assert_eq!(reset.missed, 2);
        let (isolated, _) = outcome("isolated", Policy::TapReset);
        assert_eq!((isolated.missed, isolated.idle), (0, 2));
    }

    #[test]
    fn identical_prefixes_give_identical_decisions() {
        for train in trains() {
            let (arrivals, _) = tape(&train.launches);
            for policy in policies() {
                let full = simulate(policy, &arrivals);
                for k in 0..HORIZON {
                    let mut prefix = arrivals;
                    prefix[k..].fill(0);
                    assert_eq!(simulate(policy, &prefix).armed[..=k], full.armed[..=k]);
                }
            }
        }
    }

    #[test]
    fn the_late_tap_is_the_alternating_value_of_the_arrivals() {
        for train in trains() {
            let (arrivals, _) = tape(&train.launches);
            let parity: i64 = arrivals
                .iter()
                .enumerate()
                .map(|(t, &u)| if t % 2 == 0 { u } else { -u })
                .sum();
            let (mut receiver, mut read) = ([0; 3], 0);
            for &u in &arrivals {
                read = advance(&mut receiver, u).1;
            }
            let sign = if (HORIZON - 1).is_multiple_of(2) {
                1
            } else {
                -1
            };
            assert_eq!(read, sign * parity, "{}", train.name);
        }
    }
}
