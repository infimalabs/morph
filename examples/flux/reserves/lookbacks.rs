//! Isolate the decision to pick a window again from the reserve menu it ranks.
use super::{
    Cursor, DAY, Did, FIRST, LOOKS, Lookback, MOVES, Pool, STATIONS, Score, WARM, WIDE, band,
    replay,
};
use crate::trials::throttle::look;

#[derive(Clone, Copy)]
enum Policy {
    Reselect,
    Freeze,
    Fixed,
}

const POLICIES: [Policy; 3] = [Policy::Reselect, Policy::Freeze, Policy::Fixed];
const NAMES: [&str; 3] = ["reselect", "freeze", "240"];

#[derive(Default)]
struct Run {
    score: Score,
    first: Option<usize>,
    changes: usize,
    through_choice: usize,
}

fn four_hours() -> usize {
    (0..LOOKS).find(|&rule| look(rule) == 240).unwrap()
}

fn run<const N: usize>(
    jobs: &[u64],
    warm: u64,
    price: u64,
    menu: &[u64; N],
    policy: Policy,
) -> Run {
    let start = menu.iter().position(|&spare| spare == FIRST).unwrap();
    let mut cursor = Cursor::with_stations(warm, N);
    let mut reserve = FIRST;
    let mut rule = match policy {
        Policy::Fixed => four_hours(),
        _ => 0,
    };
    let mut window_steps = 0;
    let mut result = Run::default();
    let service = replay(jobs, warm, |_, previous, _| {
        let Some(count) = previous else {
            return reserve;
        };
        let rank = match policy {
            Policy::Reselect => true,
            Policy::Freeze => cursor.now < DAY,
            Policy::Fixed => false,
        };
        if rank {
            cursor.observe_on(menu, start, count, warm, price);
            window_steps += LOOKS;
            if cursor.now.is_multiple_of(DAY) {
                let picked = cursor.lookback_index();
                result.changes += usize::from(result.first.is_some() && picked != rule);
                rule = picked;
                result.through_choice = window_steps;
            }
        } else {
            cursor.observe_stations(menu, count, warm, price);
        }
        if cursor.now == DAY {
            result.first = Some(look(rule));
        }
        if cursor.now >= DAY {
            reserve = menu[cursor.favoured_for_rule(rule)];
        }
        reserve
    });
    result.score = Score::new(service, price, cursor.now * N + window_steps);
    result
}

fn matched<const N: usize>(jobs: &[u64], warm: u64, price: u64, menu: &[u64; N]) -> [Run; 3] {
    POLICIES.map(|policy| run(jobs, warm, price, menu, policy))
}

fn table<const N: usize>(trace: &str, jobs: &[u64], menu_name: &str, menu: &[u64; N]) {
    let mut totals: [Run; 3] = std::array::from_fn(|_| Run::default());
    let mut outcomes = [[0; 3]; 2];
    for warm in WARM {
        for price in MOVES {
            let runs = matched(jobs, warm, price, menu);
            for (i, other) in runs[1..].iter().enumerate() {
                let outcome = runs[0].score.bill.cmp(&other.score.bill) as i8 + 1;
                outcomes[i][outcome as usize] += 1;
            }
            for ((name, total), run) in NAMES.into_iter().zip(&mut totals).zip(runs) {
                print!("{trace} | {menu_name} | {warm} | {price} | {name} | ");
                if let Some(first) = run.first {
                    print!("{first}");
                } else {
                    print!("-");
                }
                println!(
                    " | {} | {} | {}",
                    run.changes, run.score, run.through_choice
                );
                total.score.add(run.score);
                total.through_choice += run.through_choice;
                total.changes += run.changes;
            }
        }
    }
    for (name, total) in NAMES.into_iter().zip(&totals) {
        println!(
            "{trace} | {menu_name} | total | - | {name} | - | {} | {} | {}",
            total.changes, total.score, total.through_choice
        );
    }
    let ours = &totals[0];
    for ((name, other), [less, same, more]) in NAMES[1..].iter().zip(&totals[1..]).zip(outcomes) {
        let extra = ours.score.shadow_steps - other.score.shadow_steps;
        let cheaper = ours.score.bill < other.score.bill;
        let saving = ours.score.bill.abs_diff(other.score.bill);
        let sign = if cheaper || saving == 0 { '+' } else { '-' };
        print!(
            "{trace} {menu_name}, reselect vs {name}: {less}/{same}/{more} cheaper/tied/dearer; service saving {sign}{saving}; extra shadow steps {extra}; "
        );
        if !cheaper {
            println!("no positive decision fee is paid back by service");
        } else if extra == 0 {
            println!("no extra shadow steps to price");
        } else {
            println!("ties at {saving}/{extra} worker-minutes per extra shadow step");
        }
    }
}

pub(super) fn report(traces: &[(&str, &[u64])]) {
    println!(
        "Day one at 15 spare; each window still ranks reserves every minute. Drain, no forced retirement."
    );
    println!(
        "Trace | menu | warm-up | move price | window policy | first window | changed window | rent | waiting | starts | stops | bill | shadow steps | window steps through last choice"
    );
    for &(trace, jobs) in traces {
        table(trace, jobs, "five", &STATIONS);
        table(trace, jobs, "0-24", &WIDE);
    }
}

// Finish the last minute of training without draining the queue. Only the
// completed week is visible when the first scored window is selected.
fn train(jobs: &[u64], warm: u64, price: u64) -> (Pool, Lookback) {
    let mut pool = Pool::with_warmup(warm as usize);
    let mut rule = Lookback::new(&WIDE, warm);
    for (t, &count) in jobs.iter().enumerate() {
        crate::step(&mut pool, rule.spare, warm, t, count);
        rule.choose(&WIDE, Some(count), warm, price);
    }
    (pool, rule)
}

fn continued(train_jobs: &[u64], jobs: &[u64], warm: u64, price: u64) -> [Score; 3] {
    let (pool, rule) = train(train_jobs, warm, price);
    let mut pools = [pool.clone(), pool.clone(), pool];
    let mut service = [Did::default(); 3];
    let mut cursor = rule.shadow;
    let keep = cursor.lookback_index();
    let fixed = four_hours();
    let mut spare = [FIRST; 3];
    let mut steps = 0;
    // The three live pools cannot influence the shared station rankings.
    // Stop the six window shadows once there is no morning left to choose.
    for (t, &count) in jobs.iter().enumerate() {
        let rules = [cursor.lookback_index(), keep, fixed];
        spare = rules.map(|r| WIDE[cursor.favoured_for_rule(r)]);
        for i in 0..3 {
            pools[i].minute(
                band(spare[i]),
                warm,
                cursor.now as u64,
                count,
                &mut service[i],
            );
        }
        if t < jobs.len() - DAY {
            cursor.observe_on(&WIDE, rule.start, count, warm, price);
            steps += LOOKS;
        } else if t + 1 < jobs.len() {
            cursor.observe_stations(&WIDE, count, warm, price);
        }
    }
    let common = (cursor.now - train_jobs.len()) * WIDE.len();
    std::array::from_fn(|i| {
        let mut now = cursor.now as u64 + 1;
        while pools[i].waiting > 0 {
            pools[i].minute(band(spare[i]), warm, now, 0, &mut service[i]);
            now += 1;
        }
        Score::new(service[i], price, common + if i == 0 { steps } else { 0 })
    })
}

pub(super) fn week_pairs(traces: &[(&str, &[u64])]) {
    println!("Week two only, 0-24 spare; carry the pool and rankings, end date known.");
    println!(
        "Train | serve | warm-up | move price | window policy | rent | waiting | starts | stops | bill | shadow steps"
    );
    for &(first, history) in traces {
        for &(second, jobs) in traces {
            let mut totals = [Score::default(); 3];
            for warm in WARM {
                for price in MOVES {
                    let runs = continued(history, jobs, warm, price);
                    for ((name, total), score) in NAMES.into_iter().zip(&mut totals).zip(runs) {
                        println!("{first} | {second} | {warm} | {price} | {name} | {score}");
                        total.add(score);
                    }
                }
            }
            for (name, total) in NAMES.into_iter().zip(totals) {
                println!("{first} | {second} | total | - | {name} | {total}");
            }
        }
    }
}

#[cfg(test)]
#[path = "afternoon.rs"]
mod afternoon;

#[cfg(test)]
#[path = "first_hour.rs"]
mod first_hour;

#[cfg(test)]
#[path = "warning.rs"]
mod warning;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn final_training_arrivals_remain_in_service_on_the_first_scored_day() {
        let mut history = vec![0; 7 * DAY];
        *history.last_mut().unwrap() = 2;
        let (pool, rule) = train(&history, 3, 4);
        assert_eq!((pool.held, pool.ready(), pool.waiting), (1, 0, 2));
        assert_eq!(rule.shadow.now, history.len());
        let mut arrivals = vec![0; 2 * DAY];
        arrivals[DAY] = 80;
        let [daily, keep, fixed] = continued(&history, &arrivals[..DAY], 3, 4);
        // Waiting 2, 2, 1 before the last job clears. No fresh start.
        assert_eq!((daily.service.waited, daily.service.started), (5, 0));
        assert_eq!(daily.service, keep.service);
        assert_eq!(daily.shadow_steps, fixed.shadow_steps);
        let [daily, keep, _] = continued(&history, &arrivals, 3, 4);
        assert_eq!(daily.shadow_steps - keep.shadow_steps, DAY * LOOKS);
    }

    #[test]
    #[ignore = "requires the prepared Google recording"]
    fn lookback_comparison_recovers_the_google_reference() {
        let jobs = crate::google_minutes().unwrap();
        let mut total = [0; POLICIES.len()];
        for warm in WARM {
            for price in MOVES {
                let [daily, frozen, fixed] = matched(&jobs, warm, price, &STATIONS);
                assert_eq!(daily.first, frozen.first);
                for (sum, arm) in total.iter_mut().zip([daily, frozen, fixed]) {
                    *sum += arm.score.bill;
                }
            }
        }
        assert_eq!(total, [3_806_943, 3_808_500, 3_798_491]);
    }

    #[test]
    fn frozen_lookback_cannot_depend_on_the_arrivals_after_day_one() {
        let mut jobs: Vec<_> = (0..2 * DAY + 1).map(|tick| 3 + (tick % 7) as u64).collect();
        jobs[DAY - 1] = 500;
        let original = run(&jobs, 3, 16, &WIDE, Policy::Freeze);
        jobs[DAY..].fill(0);
        jobs[2 * DAY] = 800;
        let changed = run(&jobs, 3, 16, &WIDE, Policy::Freeze);
        assert_eq!(original.first.unwrap(), changed.first.unwrap());
    }

    #[test]
    fn no_second_lookback_choice_before_drain_means_no_service_difference() {
        let mut jobs = vec![3; 2 * DAY];
        jobs[2 * DAY - 1] = 300;
        let [daily, frozen, _] = matched(&jobs, 3, 16, &WIDE);
        assert_eq!(daily.first, frozen.first);
        assert_eq!(daily.score.service, frozen.score.service);
        assert_eq!(daily.through_choice, frozen.through_choice);
        assert_eq!(daily.through_choice, DAY * LOOKS);
    }
}
