//! Rank the same stations with a longer memory at an unchanged decision clock.

use super::plans::{Share, best_local, requests};
use super::throttle::{DWELLS, START, STATIONS};
use crate::{Change, MOVES, Pool, Week, step};

fn bill(week: &Week, gap: usize, memory: usize, moving: u64) -> (u64, u128) {
    run(week, moving, requests(week, gap, memory, moving))
}

fn run(week: &Week, moving: u64, schedule: impl Iterator<Item = Change>) -> (u64, u128) {
    let mut pool = Pool::default();
    let (mut spare, mut changes, mut total) = (STATIONS[START], 0, 0);
    let mut schedule = schedule.peekable();
    for now in 0.. {
        if let Some((_, next)) = schedule.next_if(|&(at, _)| at == now) {
            changes += u64::from(spare != next);
            spare = next;
        }
        let arrivals = week.jobs.get(now).copied();
        if arrivals.is_none() && pool.waiting == 0 {
            break;
        }
        total += step(&mut pool, spare, week.warm, now, arrivals.unwrap_or(0)).cost(moving);
    }
    (changes, total)
}

fn skip_rank(jobs: &[u64], at: usize, memory: usize) -> bool {
    at > memory && jobs[at - 1] == jobs[at - memory - 1]
}

fn quiet(week: &Week, moving: u64, memory: usize, always: i128) {
    let mut held = STATIONS[START];
    let (mut ranks, mut missed, mut first) = (0, 0, None);
    // Audit the skipped decisions against the oracle; its rankings are not
    // work the gated host would have to do.
    let schedule = requests(week, 1, memory, moving).filter_map(|(at, best)| {
        if skip_rank(week.jobs, at, memory) {
            if best != held {
                missed += 1;
                first.get_or_insert(at);
            }
            None
        } else {
            ranks += 1;
            held = best;
            Some((at, best))
        }
    });
    let (changes, service) = run(week, moving, schedule);
    let checks = week.jobs.len() - 1;
    println!(
        "quiet {} {moving} checks {checks} ranks {ranks} missed-minutes {missed} first-miss {first:?} changes {changes} shadow-steps {} service {service} delta {}",
        week.warm,
        STATIONS.len() * checks,
        service as i128 - always,
    );
}

pub(super) fn print(weeks: &[Week], equal_windows: &[(usize, Share)]) {
    const CLOCKS: [usize; 4] = [1, 5, 15, 60];
    let cases = weeks.len() * MOVES.len();
    // (sum of bills, sum above held, cheaper than the 240/240 control, least lookback)
    let mut counts = [[(0i128, 0i128, 0usize, 0usize); DWELLS.len()]; CLOCKS.len()];
    let reference = DWELLS.iter().position(|&g| g == 240).unwrap();
    println!(
        "\nJudging on more history than one decision gap; equal windows are in the chosen-again table."
    );
    println!("gap memory warm move changes bill bill-held bill-local");
    for (w, week) in weeks.iter().enumerate() {
        for (p, moving) in MOVES.into_iter().enumerate() {
            // Reuse the diagonal already replayed, in gap / warm-up / price order.
            let case = w * MOVES.len() + p;
            let (_, (_, held, _, _)) = equal_windows[case];
            let held = held as i128;
            let diagonal: [i128; DWELLS.len()] = std::array::from_fn(|i| {
                let (g, (over, _, warm, price)) = equal_windows[i * cases + case];
                debug_assert_eq!((g, warm, price), (DWELLS[i], week.warm, moving));
                held + over
            });
            for (rows, gap) in counts.iter_mut().zip(CLOCKS) {
                let local = best_local(week, gap, moving) as i128;
                let mut least = (i128::MAX, 0);
                for (i, &memory) in DWELLS.iter().enumerate().rev().filter(|&(_, &m)| m >= gap) {
                    let total = if gap == memory {
                        diagonal[i]
                    } else {
                        let (changes, cost) = bill(week, gap, memory, moving);
                        if gap == 1 && i == reference {
                            quiet(week, moving, memory, cost as i128);
                        }
                        let total = cost as i128;
                        println!(
                            "{gap:3} {memory:6} {:4} {moving:4} {changes:7} {cost} {} {}",
                            week.warm,
                            total - held,
                            total - local,
                        );
                        total
                    };
                    let row = &mut rows[i];
                    row.0 += total;
                    row.1 += total - held;
                    row.2 += usize::from(total < diagonal[reference]);
                    if total < least.0 {
                        least = (total, i);
                    }
                }
                rows[least.1].3 += 1;
                println!(
                    "least lookback: gap {gap} warm {} move {moving}: {}",
                    week.warm, DWELLS[least.1]
                );
            }
        }
    }
    println!("memory sums: gap lookback total over-held cheaper-than-240/240 least-in-case");
    for (gap, rows) in CLOCKS.into_iter().zip(counts) {
        for (&m, (sum, over, cheaper, least)) in DWELLS.iter().zip(rows).rev() {
            if m >= gap {
                println!("memory sum {gap} {m} {sum} {over} {cheaper} {least}");
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_clock_chooses_the_cheapest_completed_window_even_at_startup() {
        let jobs = [0, 45, 32, 17, 8, 0, 45, 0, 0, 0, 0, 21, 63, 9, 1, 2];
        let week = Week::new(1, &jobs, &[]);
        for (gap, memory) in [(1, 1), (1, 5), (3, 8), (3, 60)] {
            let mut plan = vec![(0, STATIONS[START])];
            for (at, actual) in requests(&week, gap, memory, 4) {
                let len = at.min(memory);
                let cost = |&s: &u64| week.span(s, at - len, len, 4);
                let expected = STATIONS.into_iter().min_by_key(cost).unwrap();
                assert_eq!(actual, expected);
                if plan.last().unwrap().1 != expected {
                    plan.push((at, expected));
                }
            }
            let run = crate::trials::plans::weigh(&week, &plan);
            assert_eq!(
                bill(&week, gap, memory, 4),
                (run.changes, run.cost(4) as u128)
            );
        }
    }
}
