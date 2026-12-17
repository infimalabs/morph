//! Compare yesterday's exact cutoff with literal full-day evaluation.
use super::*;
use crate::trials::cpu_us;
use std::hint::black_box;

fn walk<const CUT: bool>(
    jobs: &[u64],
    warm: u64,
    price: u64,
    menu: &[u64],
    mut observe: impl FnMut(usize, u64, &Pool),
) -> ((Did, Did), usize) {
    let mut policy = Daily::new(warm);
    let mut steps = 0;
    let bills = recorded(
        jobs,
        warm,
        |now, previous, pool| {
            let spare = policy.observe_day(
                previous,
                || pool,
                |day| {
                    if CUT {
                        let (winner, visited) = day.cutoff(menu, warm, price);
                        steps += visited;
                        winner
                    } else {
                        steps += day.arrivals.len() * menu.len();
                        day.exhaustive(menu, warm, price)
                    }
                },
            );
            observe(now, spare, pool);
            spare
        },
        |_| {},
    );
    (bills, steps)
}

fn parity(jobs: &[u64], warm: u64, price: u64, menu: &[u64]) -> (usize, usize) {
    let mut expected = Vec::new();
    let (baseline, full) = walk::<false>(jobs, warm, price, menu, |_, spare, p| {
        expected.push((spare, p.clone()));
    });
    let mut states = expected.iter();
    let (result, cut) = walk::<true>(jobs, warm, price, menu, |_, spare, p| {
        let (want, state) = states.next().unwrap();
        assert_eq!((&spare, p), (want, state));
    });
    assert!(states.next().is_none());
    assert_eq!(result, baseline); // All components, including the drain.
    assert!(cut <= full);
    (full, cut)
}

#[test]
fn a_discarded_trial_can_win_the_next_morning() {
    let mut jobs = vec![0; 2 * DAY + 1];
    for minute in jobs[DAY..2 * DAY].iter_mut().step_by(2) {
        *minute = 40;
    }
    let menu = [0, 20];
    let mut mornings = Vec::new();
    walk::<true>(&jobs, 0, 16, &menu, |t, spare, _| {
        if t != 0 && t % DAY == 0 {
            mornings.push(spare);
        }
    });
    // All first-day bills are zero; a costly start/stop cycle then favors keeping workers.
    assert_eq!(mornings, [0, 20]);
    let (full, cut) = parity(&jobs, 0, 16, &menu);
    assert!(cut < full);
    // Both warm-up and a backlog cross this review boundary. The final burst needs draining.
    jobs[DAY - 1] = 35;
    jobs[2 * DAY] = 80;
    for price in [0, 16] {
        parity(&jobs, 3, price, &STATIONS);
        let (full, cut) = parity(&jobs, 3, price, &[15]);
        assert_eq!(cut, full);
    }
}

#[test]
fn arrivals_are_a_floor_even_while_workers_warm() {
    for warm in [0, 3] {
        let mut pool = Pool::with_warmup(warm as usize);
        for (t, jobs) in [100, 0, 4, 55, 0, 1, 37].into_iter().enumerate() {
            let before = pool.waiting;
            let minute = step(&mut pool, 7, warm, t, jobs);
            let served = before + jobs - minute.waiting;
            for price in [0, 16] {
                assert_eq!(
                    minute.cost(price) - u128::from(jobs),
                    u128::from(before)
                        + u128::from(minute.size - served)
                        + u128::from(minute.moved) * u128::from(price)
                );
            }
        }
    }
}

#[test]
#[ignore = "paired process CPU, run alone in release"]
fn daily_cutoff_cpu() {
    let jobs = crate::trials::recording::counts(nasa::study::HOLDOUT).unwrap();
    let zero = vec![0; 2 * DAY + 1];
    for (name, tape, menu) in [
        ("NASA July wide", &jobs[..], &nasa::study::WIDE[..]),
        ("NASA July five", &jobs, &STATIONS[..]),
        ("dormant five", &zero, &STATIONS),
        ("singleton", &zero, &[15][..]),
    ] {
        let (warm, price) = (3, 4);
        let (full, cut) = parity(tape, warm, price, menu);
        println!("{name}: physical candidate-minutes exhaustive={full}, cutoff={cut}");
        if cpu_us().is_none() {
            println!("Process CPU unavailable; no timing claim.");
            continue;
        }
        let time = |cutoff: bool| {
            let start = cpu_us().unwrap();
            let result = if cutoff {
                walk::<true>(tape, warm, price, menu, |_, _, _| {})
            } else {
                walk::<false>(tape, warm, price, menu, |_, _, _| {})
            };
            black_box(result);
            cpu_us().unwrap() - start
        };
        let mut differences = [0i128; 8];
        for (i, diff) in differences.iter_mut().enumerate() {
            let (full, cut) = if i % 2 == 0 {
                (time(false), time(true))
            } else {
                let cut = time(true);
                (time(false), cut)
            };
            *diff = i128::from(cut) - i128::from(full);
        }
        differences.sort_unstable();
        println!(
            "cutoff minus exhaustive CPU us, paired median {:?}, range {:?}",
            (differences[3] + differences[4]) as f64 / 2.,
            differences[0]..=differences[7]
        );
    }
}
