//! First, second and third differences of the commanded worker count.

use super::ranking::{at, pick, shadows};
use super::throttle::{START, STATIONS, band};
use crate::pool;
use crate::{DAY, HORIZON, Week};

const WINDOW: usize = 8;
const PRICE: u64 = 1;
const CAP: u64 = 128;
const NAMES: [&str; 4] = ["hold", "follow", "smooth 1/2", "unattended"];

pub(super) fn halfway_size(held: u64, available: u64) -> u64 {
    (held + available.min(CAP)).div_ceil(2)
}

#[derive(Clone, Copy, Default)]
struct Score {
    bill: u64,
    movement: u64,
    ramp: u64,
    jerk: u64,
    missed: u64,
}

#[derive(Clone, Copy)]
struct State {
    size: u64,
    velocity: i64,
    acceleration: i64,
    queue: u64,
    score: Score,
}

impl State {
    fn advance(self, available: u64, size: u64) -> Self {
        let velocity = size as i64 - self.size as i64;
        let acceleration = velocity - self.velocity;
        let queue = available.saturating_sub(size);
        let mut score = self.score;
        score.bill += size + queue + PRICE * velocity.unsigned_abs();
        score.movement += velocity.unsigned_abs();
        score.ramp += acceleration.unsigned_abs();
        score.jerk += acceleration.abs_diff(self.acceleration);
        score.missed += available.div_ceil(HORIZON).saturating_sub(size);
        Self {
            size,
            velocity,
            acceleration,
            queue,
            score,
        }
    }

    fn row(self, name: &str) {
        let s = self.score;
        println!(
            "  {name:<16} {:>8} {:>7} {:>7} {:>7} {:>8} {:>7}",
            s.bill, s.movement, s.ramp, s.jerk, s.missed, self.queue
        );
    }
}

// All three optima are feasible schedules, not independently minimized columns in one row.
// Only prune if no completion can strictly improve any primary objective. Per future tick,
// rent plus waiting is at least the jobs present (and thus at least its arrivals).
fn search(jobs: &[u64], remaining: u64, state: State, best: &mut [State; 3]) {
    let s = state.score;
    let Some((&arrivals, later)) = jobs.split_first() else {
        for (i, improved) in [
            s.bill < best[0].score.bill,
            s.movement < best[1].score.movement,
            s.jerk < best[2].score.jerk,
        ]
        .into_iter()
        .enumerate()
        {
            if improved {
                best[i] = state;
            }
        }
        return;
    };
    if s.bill + remaining + state.queue >= best[0].score.bill
        && s.movement >= best[1].score.movement
        && s.jerk >= best[2].score.jerk
    {
        return;
    }
    let available = state.queue + arrivals;
    for size in available.div_ceil(HORIZON)..=CAP {
        search(
            later,
            remaining - arrivals,
            state.advance(available, size),
            best,
        );
    }
}

fn report(name: &str, jobs: &[u64], exact: bool) {
    let week = Week::new(0, jobs, &[]);
    let start = week.line(STATIONS[START]);
    let [a, b, c] = [DAY - 3, DAY - 2, DAY - 1].map(|t| start[t].size as i64);
    let initial = State {
        size: c as u64,
        velocity: c - b,
        acceleration: c - 2 * b + a,
        queue: start[DAY - 1].waiting,
        score: Score::default(),
    };
    let mut arms = [initial; 4];
    let shadows = shadows(&week, PRICE, &mut 0);
    let mut rule = 0;
    for (t, &jobs) in jobs.iter().enumerate().skip(DAY) {
        if t.is_multiple_of(DAY) {
            rule = pick(&shadows, t / DAY, false);
        }
        let spare = at(&shadows[rule].0, t);
        for (i, arm) in arms.iter_mut().enumerate() {
            let available = arm.queue + jobs;
            let size = match i {
                0 => initial.size,
                1 => available.min(CAP),
                2 => halfway_size(arm.size, available),
                _ => pool::sized(band(spare), arm.size, available.into()).unwrap(),
            };
            assert!(size <= CAP, "experiment cap would clip the unattended rule");
            *arm = arm.advance(available, size);
        }
    }
    println!(
        "{name} ({} ticks)      bill    move    ramp    jerk   missed   queue",
        jobs.len() - DAY
    );
    for (name, arm) in NAMES.into_iter().zip(arms) {
        arm.row(name);
    }
    if !exact {
        let eligible = || {
            NAMES
                .into_iter()
                .zip(&arms)
                .filter(|(_, a)| a.score.missed == 0)
        };
        let bill = eligible().map(|(_, a)| a.score.bill).min().unwrap();
        let jerk = eligible().map(|(_, a)| a.score.jerk).min().unwrap();
        for (name, arm) in eligible().filter(|(_, a)| a.score.bill == bill) {
            println!(
                "  lowest bill among feasible tested controls: {name}; jerk {} vs least observed {jerk} (not an exact bound)",
                arm.score.jerk
            );
        }
        return;
    }
    let demand = &jobs[DAY..];
    let throttle = arms[3];
    assert_eq!(throttle.score.missed, 0);
    let mut best = [throttle; 3];
    search(demand, demand.iter().sum(), initial, &mut best);
    let names = ["least bill", "least movement", "least jerk"];
    for (name, arm) in names.into_iter().zip(best) {
        arm.row(name);
    }
    let gap = |v: u64| if v == 0 { "optimal" } else { "not optimal" };
    let dm = throttle.score.movement - best[1].score.movement;
    let dj = throttle.score.jerk - best[2].score.jerk;
    println!(
        "  throttle movement +{dm} ({}), jerk +{dj} ({})",
        gap(dm),
        gap(dj)
    );
    print!("  least feasible bill but not least jerk:");
    let mut found = false;
    for (name, arm) in NAMES
        .into_iter()
        .zip(arms)
        .chain(names.into_iter().zip(best))
    {
        if arm.score.missed == 0
            && arm.score.bill == best[0].score.bill
            && arm.score.jerk > best[2].score.jerk
        {
            print!(" [{name}]");
            found = true;
        }
    }
    if !found {
        print!(" none among printed schedules");
    }
    println!();
}

// Same four mechanisms and finite-difference bill, but a range on service
// rather than a quota to clear current work. Every arm starts the scored
// window with eight ready workers and an inherited 300-job queue.
fn open_tick(s: State, offered: u64, next: u64, range: (u64, u64)) -> State {
    let shed = (s.queue + offered).saturating_sub(300);
    let mut out = s.advance(s.queue + offered - shed, next);
    out.score.missed = s.score.missed + range.0.saturating_sub(next) + next.saturating_sub(range.1);
    out.score.bill += 60 * shed;
    assert!(out.queue > 0);
    out
}

fn open_best(jobs: &[u64], ranges: &[(u64, u64)], t: usize, current: State, best: &mut [State; 3]) {
    if t == jobs.len() {
        for (winner, score) in best.iter_mut().zip([
            (|s: Score| s.bill) as fn(Score) -> u64,
            |s| s.movement,
            |s| s.jerk,
        ]) {
            if score(current.score) < score(winner.score) {
                *winner = current;
            }
        }
    } else {
        let r = ranges[t / 60];
        for next in r.0..=r.1 {
            open_best(
                jobs,
                ranges,
                t + 1,
                open_tick(current, jobs[t], next, r),
                best,
            );
        }
    }
}

fn open_report(jobs: &[u64], exact: bool) {
    let ranges: Vec<_> = jobs[DAY - 60..]
        .chunks_exact(60)
        .map(|hour| super::saturated::bounds(hour.iter().sum()))
        .collect();
    let jobs = &jobs[DAY..];
    let initial = State {
        size: 8,
        velocity: 0,
        acceleration: 0,
        queue: 300,
        score: Score::default(),
    };
    let mut arms = [initial; 4];
    for (t, &offered) in jobs.iter().enumerate() {
        let r = ranges[t / 60];
        for (i, arm) in arms.iter_mut().enumerate() {
            let request = match i {
                0 => initial.size,
                1 => r.0,
                2 => (arm.size + r.0).div_ceil(2),
                _ => arm.size, // every station spans the entire range
            };
            *arm = open_tick(*arm, offered, request.clamp(r.0, r.1), r);
        }
    }
    println!("  external range: bill    move    ramp    jerk   missed   queue");
    for (name, arm) in NAMES.into_iter().zip(arms) {
        arm.row(name);
    }
    if exact {
        let mut best = [arms[3]; 3];
        open_best(jobs, &ranges, 0, initial, &mut best);
        for (name, arm) in ["least bill", "least movement", "least jerk"]
            .into_iter()
            .zip(best)
        {
            arm.row(name);
        }
    }
}

pub(crate) fn print(recorded: &[u64]) {
    print_hosts(recorded, false);
}

pub(crate) fn print_hosts(recorded: &[u64], compare: bool) {
    println!(
        "Caller numbers: 0. One-minute ticks; ready immediately; cap {CAP}; rent, waiting and each worker move priced at 1. Serve at least ceil(available/{HORIZON}) each tick. Missed sums shortfalls; queue is unfinished jobs at cutoff. No drain or retirement."
    );
    println!(
        "Jitter = sum |change in headcount|, ramp = sum |second difference|, jerk = sum |third difference|. Same day-one queue and last three commands for every arm. Offline search over every feasible integer count, not a runnable controller."
    );
    let mut jobs = vec![6; DAY + WINDOW];
    for (name, half_ticks) in [
        ("never", 0),
        ("every 4 ticks", 8),
        ("every 2 ticks", 4),
        ("every tick", 2),
        ("every half tick", 1),
    ] {
        for (t, n) in jobs[DAY..].iter_mut().enumerate() {
            *n = if half_ticks == 0 {
                6
            } else {
                (2 * t..2 * t + 2)
                    .map(|h| 6 * ((h / half_ticks) % 2) as u64)
                    .sum()
            };
        }
        report(name, &jobs, true);
        if compare {
            open_report(&jobs, true);
        }
    }
    report("recorded, day two opening", &recorded[..DAY + WINDOW], true);
    if compare {
        open_report(&recorded[..DAY + WINDOW], true);
    }
    report("recorded, days 2–7 (no exact search)", recorded, false);
    if compare {
        open_report(recorded, false);
    }
}
