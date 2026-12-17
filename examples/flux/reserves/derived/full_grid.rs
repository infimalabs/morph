//! A full reserve dictionary, then one paid change of live indices per day.
use super::*;

const NAMES: [&str; 8] = [
    "step-down",
    "never prune",
    "uniform",
    "derived",
    "five",
    "fixed July",
    "wide lookback",
    "wide daily",
];

fn grid(jobs: &[u64]) -> Vec<u64> {
    let peak = jobs[..DAY].iter().copied().max().unwrap();
    beam::PowerBeam::new().grid(peak)
}

enum Rule<'a> {
    StepDown,
    Full,
    Follow(&'a [Vec<usize>]),
}

fn keep(used: &[bool]) -> Vec<usize> {
    (0..used.len())
        .filter(|&i| used[i.saturating_sub(1)..=(i + 1).min(used.len() - 1)].contains(&true))
        .collect()
}

struct Run {
    arm: Arm,
    days: Vec<Vec<usize>>,
    restored: usize,
}

fn on_grid(jobs: &[u64], grid: &[u64], warm: u64, price: u64, rule: Rule<'_>) -> Run {
    let mut selector = Derived::new(Placement::Cubic, Moves::Hold, warm, price);
    selector.ladder = grid.iter().map(|&r| selector.rung(r)).collect();
    selector.live.clone_from(&selector.ladder);
    let mut days = vec![selector.live.clone()];
    let mut used = vec![false; grid.len()];
    let mut restored = 0;
    let service = replay(jobs, warm, |t, previous, _| {
        let Some(count) = previous else {
            return selector.spare;
        };
        selector.arrivals.push(count);
        if t < DAY {
            return FIRST;
        }
        if t == DAY {
            // The grid is not known during day one. Replay it, and charge it.
            for _ in 0..DAY {
                selector.discovery += selector.advance();
            }
        } else {
            selector.online += selector.advance_observing(|i| used[i] = true);
            if t.is_multiple_of(DAY) {
                let live = match rule {
                    Rule::StepDown => keep(&used),
                    Rule::Full => selector.live.clone(),
                    Rule::Follow(schedule) => schedule[days.len()].clone(),
                };
                for &i in &live {
                    let n = selector.rungs[i].catch_up(&selector.arrivals, warm, price);
                    selector.discovery += n;
                    restored += n;
                }
                selector.live.clone_from(&live);
                selector.ladder.clone_from(&live);
                days.push(live);
                used.fill(false);
            }
        }
        selector.spare = selector.chosen_reserve();
        selector.spare
    });
    Run {
        arm: Arm {
            score: Score::new(service, price, selector.online),
            discovery: selector.discovery,
        },
        days,
        restored,
    }
}

fn steps(arm: Arm) -> i128 {
    (arm.discovery + arm.score.shadow_steps) as i128
}

/// For common nonnegative work price p, step-down minus rival is db + p*dw.
fn crossover(ours: Arm, rival: Arm) -> String {
    let db = ours.score.bill as i128 - rival.score.bill as i128;
    let dw = steps(ours) - steps(rival);
    if dw == 0 {
        return if db == 0 {
            "tie for all prices"
        } else if db < 0 {
            "step-down cheaper for all prices"
        } else {
            "rival cheaper for all prices"
        }
        .into();
    }
    if (db > 0 && dw > 0) || (db < 0 && dw < 0) {
        return if db < 0 {
            "step-down cheaper for all prices"
        } else {
            "rival cheaper for all prices"
        }
        .into();
    }
    format!(
        "tie at {}/{}; step-down cheaper {}",
        db.unsigned_abs(),
        dw.unsigned_abs(),
        if dw > 0 { "below" } else { "above" }
    )
}

fn table(name: &str, jobs: &[u64], fixed: u64) -> [Arm; 8] {
    let rungs = grid(jobs);
    let mut uniform = rungs.clone();
    matched::evenly_space(&mut uniform);
    assert_eq!(
        (uniform.first(), uniform.last(), uniform.len()),
        (rungs.first(), rungs.last(), rungs.len())
    );
    let mut totals = [Arm::default(); 8];
    for warm in WARM {
        for price in MOVES {
            let down = on_grid(jobs, &rungs, warm, price, Rule::StepDown);
            let full = on_grid(jobs, &rungs, warm, price, Rule::Full);
            let even = on_grid(jobs, &uniform, warm, price, Rule::Follow(&down.days));
            assert_eq!(down.days, even.days);
            assert_eq!(
                (
                    down.arm.score.shadow_steps,
                    down.arm.discovery,
                    down.restored
                ),
                (
                    even.arm.score.shadow_steps,
                    even.arm.discovery,
                    even.restored
                )
            );
            for (label, values, run) in [("step-down", &rungs, &down), ("uniform", &uniform, &even)]
            {
                let live: Vec<_> = run.days.iter().map(Vec::len).collect();
                let ends: Vec<_> = run
                    .days
                    .iter()
                    .map(|day| (values[day[0]], values[*day.last().unwrap()]))
                    .collect();
                println!(
                    "{name} {warm}/{price} {label}: reach=0..{} live/day={live:?} endpoints/day={ends:?} online={} discovery={} re-entry={}",
                    values.last().unwrap(),
                    run.arm.score.shadow_steps,
                    run.arm.discovery,
                    run.restored
                );
            }
            let (score, build) = run(jobs, warm, price, Placement::Cubic, Moves::Edge);
            let arms = [
                down.arm,
                full.arm,
                even.arm,
                Arm {
                    score,
                    discovery: build.discovery,
                },
                lookback(jobs, warm, price, &study::FIVE).into(),
                Score::new(fixed_run(jobs, warm, fixed), price, 0).into(),
                lookback(jobs, warm, price, &study::WIDE).into(),
                daily(jobs, warm, price, &study::WIDE).into(),
            ];
            for (i, (&arm, total)) in arms.iter().zip(&mut totals).enumerate() {
                total.add(arm);
                println!(
                    "{name} {warm}/{price} {}: bill={} waiting={} online={} discovery={} charged={}",
                    NAMES[i],
                    arm.score.bill,
                    arm.score.service.waited,
                    arm.score.shadow_steps,
                    arm.discovery,
                    hundredths(arm.charged())
                );
            }
        }
    }
    for (i, arm) in totals.iter().copied().enumerate() {
        println!(
            "{name} total {}: bill={} waiting={} online={} discovery={} charged={}",
            NAMES[i],
            arm.score.bill,
            arm.score.service.waited,
            arm.score.shadow_steps,
            arm.discovery,
            hundredths(arm.charged())
        );
        if i != 0 {
            println!(
                "  step-down vs {}: service regret={} work saved={}; {}",
                NAMES[i],
                totals[0].score.bill as i128 - arm.score.bill as i128,
                steps(arm) - steps(totals[0]),
                crossover(totals[0], arm)
            );
        }
    }
    totals
}

pub(crate) fn print() -> Result<(), String> {
    let training = recording::counts(study::TRAIN)?;
    let google_jobs = crate::google_minutes()?;
    let helios_jobs = super::super::helios()?;
    let august = recording::counts(recording::AUGUST[1])?;
    let (fixed, _) = nasa::select(&training);
    let google = table("Google", &google_jobs, fixed);
    let helios = table("Helios", &helios_jobs, fixed);
    let later = table("NASA Aug 12–18", &august, fixed);
    let passes = [2, 3, 4, 5]
        .into_iter()
        .all(|i| later[0].charged() < later[i].charged());
    let google_ok = google[0].charged() <= google[4].charged();
    let helios_ok = helios[0].charged() <= helios[4].charged();
    println!(
        "Promotion bar: August={passes} Google={google_ok} Helios={helios_ok}; {}",
        if passes && google_ok && helios_ok {
            "promote step-down"
        } else {
            "keep stock"
        }
    );
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn scored_spikes_cannot_resize_the_warmup_grid() {
        let mut jobs = vec![0; 2 * DAY];
        jobs[DAY] = 1_000_000;
        assert_eq!(grid(&jobs), [0]);
        jobs[DAY - 1] = 8;
        assert_eq!(grid(&jobs), [0, 1, 2, 3, 4, 5, 7, 9]);
        jobs[DAY..].fill(0);
        assert_eq!(grid(&jobs), [0, 1, 2, 3, 4, 5, 7, 9]);
    }
    #[test]
    fn a_neighbour_can_return_and_pays_for_missed_minutes() {
        let jobs = vec![10; 4 * DAY];
        let menus = [vec![0, 1, 2], vec![0, 1], vec![1, 2]];
        assert_eq!(keep(&[true, false, false]), menus[1]);
        assert_eq!(keep(&[false, false, true]), menus[2]);
        let restored = on_grid(&jobs, &[0, 5, 10], 0, 1, Rule::Follow(&menus));
        assert_eq!(restored.days, menus);
        assert_eq!(restored.restored, DAY);
        assert_eq!(restored.arm.discovery, DAY * (3 + LOOKS) + DAY);
    }
}
