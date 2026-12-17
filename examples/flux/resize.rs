//! Replay an outside command in each shadow as an ordinary, paid size request.
use super::kept::{Outside, THREE, Tally, daily_open, judged, late_openings, updates};
use super::live::{LATE, queued_cost};
use super::live_facts::{checked, opened, opening, with_cases};
use super::live_rule::{BANDS, Changes, Rule};
use super::thread_host::{Arm, CROWDED, Decide, Host, INSTANT, SESSION};
use crate::{DAY, Pool};
use std::cmp::Ordering;

const NAMES: [&str; 3] = ["no reset", "full reset", "size request"];

fn state(pool: &Pool) -> (u64, u64, u64) {
    (pool.held, pool.ready(), pool.waiting)
}

fn decision<const SIZE: bool, const TRACE: bool>(warm: u64, reset: bool) -> Decide {
    let mut rule = Rule::<BANDS, SIZE>::new(warm, Changes { reset, ..THREE });
    Box::new(move |t, held, reading, starts| {
        let before = TRACE.then(|| {
            let (pending, pool) = rule.move_sample();
            (pending, state(pool))
        });
        let next = rule.tick(held, reading, starts, None);
        if let Some((pending, prior)) = before {
            let (detected, pool) = rule.move_sample();
            let name = if SIZE { NAMES[2] } else { NAMES[1] };
            if let Some((size, backlog)) = detected {
                println!(
                    "  {name}: detected at tick {t}, real headcount {size}, delivered backlog {backlog}"
                );
            }
            if let (Some(_), Some(arrived)) = (pending, reading.and_then(|r| r.previous)) {
                println!(
                    "  {name}: applied at tick {t}, first band's (held, ready, waiting) {prior:?} -> {:?}, arrivals {arrived}",
                    state(pool)
                );
            }
        }
        next
    })
}

fn arm<const TRACE: bool>(i: usize, warm: u64) -> Decide {
    match i {
        0 => decision::<false, false>(warm, false),
        1 => decision::<false, TRACE>(warm, true),
        2 => decision::<true, TRACE>(warm, true),
        _ => unreachable!(),
    }
}

struct Group {
    tally: Tally,
    work: [usize; 3],
    // Size request compared directly with full reset, not just with no reset.
    paired: [usize; 3],
    delta: i64,
}

impl Group {
    fn new(title: &str) -> Self {
        println!(
            "\n{title}\ncase | best fixed band | best pool sized once (workers) | no reset | full reset | size request | size minus full"
        );
        Self {
            tally: Tally::new(3),
            work: [0; 3],
            paired: [0; 3],
            delta: 0,
        }
    }

    fn case(
        &mut self,
        name: &str,
        days: &[u64],
        delay: usize,
        host: Host,
        outside: Outside,
        untouched: bool,
    ) {
        let (band, (once, size)) = judged(days, delay, host, outside);
        // Store the reference commands only for the path-identity control.
        let mut reference = Vec::with_capacity(if untouched { days.len() } else { 0 });
        let scores: [u64; 3] = std::array::from_fn(|i| {
            let mut tick = 0;
            let cost = queued_cost(
                days,
                delay,
                host,
                outside(arm::<false>(i, host.ticks as u64)),
                |held| {
                    if untouched {
                        if i == 0 {
                            reference.push(held);
                        } else {
                            assert_eq!(held, reference[tick], "{name} at {tick}");
                        }
                    }
                    tick += 1;
                },
            );
            if untouched {
                assert_eq!(tick, reference.len());
            }
            self.work[i] += updates(tick, delay, days.len(), Some(THREE));
            cost.into_iter().sum()
        });
        let [none, full, request] = scores;
        self.tally.case(name, band.min(once), &scores);
        let diff = request as i64 - full as i64;
        self.delta += diff;
        self.paired[match request.cmp(&full) {
            Ordering::Less => 0,
            Ordering::Equal => 1,
            Ordering::Greater => 2,
        }] += 1;
        println!("{name} | {band} | {once} ({size}) | {none} | {full} | {request} | {diff:+}");
    }

    fn report(self) {
        println!(
            "treatment | bills added | gap to cheaper alternatives added | worst gap and case | cheaper/tied/dearer than no reset"
        );
        self.tally.rows(NAMES.into_iter());
        println!(
            "  size request minus full: {:+}; cheaper/tied/dearer {:?}. Shadow pool-ticks (not priced): {:?}",
            self.delta, self.paired, self.work
        );
    }
}

fn threads(days: &[u64], size: u64) {
    let warm = SESSION.ticks as u64;
    let outside = Some(size);
    let arms: Vec<Arm> = NAMES
        .into_iter()
        .enumerate()
        .map(|(i, name)| {
            (
                name.into(),
                opening(outside, Box::new(move || arm::<false>(i, warm))),
            )
        })
        .collect();
    println!("\nReal threads, cold still case opened at {size}, readings on time. Replay trace:");
    let runs = checked(days, 0, SESSION, &arms, |i, _| {
        opened(outside, arm::<true>(i, warm))
    });
    println!(
        "Each arm matched its replay at every tick, with {} completed jobs and checksum {:016x}.",
        runs[0].served, runs[0].digest
    );
    for (name, run) in NAMES.iter().zip(&runs) {
        println!(
            "  {name}: bill {} = {} ready + {} warming + {} waiting",
            run.bill(),
            run.holding,
            run.growing,
            run.waiting
        );
    }
    for (a, b) in [(1, 0), (2, 0), (2, 1)] {
        let x = &runs[a].sizes;
        let y = &runs[b].sizes;
        if let Some(t) = (0..x.len().max(y.len())).find(|&t| x.get(t) != y.get(t)) {
            println!(
                "  first different applied command, {} vs {}: tick {t}, {:?} vs {:?} (None means drained)",
                NAMES[a],
                NAMES[b],
                x.get(t),
                y.get(t)
            );
        } else {
            println!(
                "  first different applied command, {} vs {}: none",
                NAMES[a], NAMES[b]
            );
        }
    }
}

pub(crate) fn print(jobs: &[u64]) {
    println!(
        "Numbers a caller set: 0. Same five bands, measured starts, aged shadows. A mismatch with the last requested size detects an outside move. On the next shadow update: do nothing, copy size and delivered backlog with all workers ready, or request that size for one tick and keep each shadow's queue and startup delays. All arms receive the same outside command. Bands and fixed sizes are picked afterwards."
    );
    let mut cold = Group::new("Cold two-day openings, day two and drain billed.");
    let mut openings = [0; 3];
    with_cases(jobs, |cases, level, sizes| {
        openings = sizes;
        for (name, days, delay, host, _, first) in cases.iter().filter(|case| case.5.is_some()) {
            cold.case(
                name.trim(),
                days,
                *delay,
                *host,
                &|a| opened(*first, a),
                false,
            );
        }
        let still = cases.iter().find(|c| c.5 == Some(level)).unwrap().1;
        for case in late_openings(&jobs[..2 * DAY], still.into(), level) {
            cold.case(
                &case.place,
                &case.days,
                case.delay,
                case.host,
                &|a| opened(case.first, a),
                false,
            );
        }
        cold.report();
        threads(still, level);
    });
    for first in [
        None,
        Some(openings[0]),
        Some(openings[1]),
        Some(openings[2]),
    ] {
        let title = first.map_or_else(
            || "Week untouched: every applied command checked equal.".to_owned(),
            |size| format!("Week opened at {size} every billed day."),
        );
        let mut group = Group::new(&title);
        for (host_name, host) in [
            ("parallel", SESSION),
            ("queued", CROWDED),
            ("instant", INSTANT),
        ] {
            for delay in [0, 1, 4, LATE] {
                let label = format!("{host_name} {}, age {delay}", host.ticks);
                let outside = |arm| match first {
                    None => arm,
                    Some(n) => daily_open(jobs.len(), n, arm),
                };
                group.case(&label, jobs, delay, host, &outside, first.is_none());
            }
        }
        group.report();
    }
}

#[cfg(test)]
mod tests {
    use super::super::{thread_host::Starts, throttle::Reading};
    use super::*;

    #[test]
    fn a_move_preserves_shadow_jobs_and_does_not_make_starts_ready() {
        let mut rule = Rule::<BANDS, true>::new(3, THREE);
        let mut step = |held, waiting, previous| {
            rule.tick(
                held,
                Some(Reading { waiting, previous }),
                Starts::default(),
                None,
            );
            let (pending, pool) = rule.move_sample();
            (pending, state(pool))
        };
        step(0, 0, None);
        // The real pool was moved to 8. The first shadow has just seen 4 jobs;
        // its two new workers are still warming. The stale real backlog is 17.
        assert_eq!(step(8, 17, Some(4)), (Some((8, 17)), (2, 0, 4)));
        // Resize to eight without inventing service: 4 + 5, not 17, 14 or 1.
        let (_, after) = step(9, 18, Some(5));
        assert_eq!(after, (8, 0, 9));
    }
}
