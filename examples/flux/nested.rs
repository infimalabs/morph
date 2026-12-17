//! Apply a reserve and/or a rate limit to the requested spare setting, not the pool size.
use super::plans::{best_held, requests};
use super::throttle::{START, STATIONS, band};
use crate::carried::cost;
use crate::{Did, MOST, MOVES, Pool, Week};

// Prespecified controls. One tick is one selector evaluation, not one plant minute.
const ARMS: [(&str, u64, bool); 4] = [
    ("raw", 0, false),
    ("reserve", 2, false),
    ("step", 0, true),
    ("both", 2, true),
];

fn advance(current: u64, target: u64, reserve: u64, limited: bool) -> u64 {
    let projected = current.clamp(target, (target + reserve).min(MOST));
    if limited {
        projected.clamp(current - 1, current + 1)
    } else {
        projected
    }
}

#[derive(Default)]
struct Arm {
    pool: Pool,
    did: Did,
    spare: u64,
    switches: usize,
}

pub(super) fn print(weeks: &[Week]) {
    println!(
        "\nA second controller on the spare setting: total cost through drain, not a stitched difference."
    );
    println!("gap warm move arm evals switches paid waited moved total total-raw total-best-held");
    for gap in [1, 240] {
        for week in weeks {
            for moving in MOVES {
                let mut arms = ARMS.map(|_| Arm {
                    spare: STATIONS[START],
                    ..Arm::default()
                });
                let mut begin = 0;
                let mut evals = 0;
                let schedule = requests(week, gap, gap, moving);
                for (end, target) in schedule.chain([(week.jobs.len(), 0)]) {
                    for (arm, (_, reserve, limited)) in arms.iter_mut().zip(ARMS) {
                        let size = band(arm.spare);
                        for now in begin..end {
                            arm.pool.minute(
                                size,
                                week.warm,
                                now as u64,
                                week.jobs[now],
                                &mut arm.did,
                            );
                        }
                        if end == week.jobs.len() {
                            let mut now = end as u64;
                            while arm.pool.waiting > 0 {
                                arm.pool.minute(size, week.warm, now, 0, &mut arm.did);
                                now += 1;
                            }
                        } else {
                            let next = advance(arm.spare, target, reserve, limited);
                            arm.switches += usize::from(arm.spare != next);
                            arm.spare = next;
                        }
                    }
                    evals += usize::from(end < week.jobs.len());
                    begin = end;
                }
                let raw = cost(arms[0].did, moving.into()) as i128;
                let held = best_held(week, moving) as i128;
                for (arm, (name, _, _)) in arms.iter().zip(ARMS) {
                    let bill = cost(arm.did, moving.into()) as i128;
                    println!(
                        "{gap:3} {:4} {moving:4} {name:7} {evals:5} {:6} {} {} {} {bill} {} {}",
                        week.warm,
                        arm.switches,
                        arm.did.paid,
                        arm.did.waited,
                        arm.did.moved(),
                        bill - raw,
                        bill - held
                    );
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_setting_can_settle_above_the_request_and_reverse_before_it_arrives() {
        let expected = [
            [10, 10, 10, 10, 10, 15, 13, 13, 7],
            [12, 12, 12, 12, 12, 15, 15, 15, 9],
            [14, 13, 12, 11, 10, 11, 12, 13, 12],
            [14, 13, 12, 12, 12, 13, 13, 13, 12],
        ];
        for ((_, reserve, limited), want) in ARMS.into_iter().zip(expected) {
            let mut current = 15;
            let path = [10, 10, 10, 10, 10, 15, 13, 13, 7].map(|target| {
                current = advance(current, target, reserve, limited);
                current
            });
            assert_eq!(path, want);
        }
    }
}
