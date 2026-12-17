use super::pool::{Divide, End};
use super::rules::Rule;
use super::*;

fn at(horizon: u64, hold: Hold) -> usize {
    place(Setting { horizon, hold }).expect("a setting that is run")
}

fn sized(horizon: u64, hold: Hold) -> Size {
    size(Setting { horizon, hold })
}

#[test]
fn every_place_names_one_setting_and_no_other_setting_has_a_place() {
    for at in 0..SETTINGS {
        assert_eq!(place(setting(at)), Some(at));
    }
    let kinds = |keep: Keep| (0..SETTINGS).filter(move |&at| keep(setting(at).hold));
    assert_eq!(kinds(spare).count(), 5 * 49);
    assert_eq!(kinds(release).count(), 5 * 7);
    assert_eq!(kinds(both).count(), 5 * 7);
    let outside = [
        (3, Hold::Spare(0)),
        (1, Hold::Spare(SPARES as u64 + 1)),
        (1, Hold::Release(CHARGES.len())),
        (1, Hold::Both(CHARGES.len())),
    ];
    for (horizon, hold) in outside {
        assert_eq!(place(Setting { horizon, hold }), None);
    }
}

#[test]
fn movement_and_its_cost_are_as_worked_by_hand() {
    // Three jobs, an empty minute, one job, with no warm-up: three workers
    // start, all three stop, one starts.
    let did = replay(|_| sized(1, Hold::Spare(0)), 0, &[3, 0, 1]);
    let by_hand = Did {
        paid: 4,
        waited: 0,
        started: 4,
        stopped: 3,
        jump: 3,
        entry: 3,
    };
    assert_eq!(did, [by_hand]);
    assert_eq!(cost(by_hand, 0), 4);
    assert_eq!(cost(by_hand, 4), 32);
    // One spare worker is kept through the empty minute: two stop there
    // and none starts for the last job.
    let did = replay(|_| sized(1, Hold::Spare(1)), 0, &[3, 0, 1]);
    assert_eq!((did[0].paid, did[0].started, did[0].stopped), (5, 3, 2));
    // With a minute of warm-up the three jobs wait a minute.
    let did = replay(|_| sized(1, Hold::Spare(0)), 1, &[3, 0, 1]);
    assert_eq!((did[0].paid, did[0].waited), (7, 3));
    assert_eq!(replay(|_| sized(1, Hold::Spare(0)), 0, &[]), []);
}

#[test]
fn a_pool_is_carried_into_a_day_that_changes_its_setting() {
    // Ten jobs a minute and then none: with five spare the pool ends the
    // first day at five workers. The second day keeps no spare, so its
    // first minute stops those five, and then four jobs start four.
    let mut jobs = vec![10; DAY - 1];
    jobs.extend([0, 0, 4]);
    let spares = [5, 0];
    let did = replay(|day| sized(1, Hold::Spare(spares[day])), 0, &jobs);
    let first = Did {
        paid: 14_395,
        waited: 0,
        started: 10,
        stopped: 5,
        jump: 10,
        entry: 10,
    };
    let second = Did {
        paid: 4,
        waited: 0,
        started: 4,
        stopped: 5,
        jump: 5,
        entry: 5,
    };
    assert_eq!(did, [first, second]);
    // Held all week the second setting ends the first day with no worker,
    // so its second day has nothing to stop.
    let held = replay(|_| sized(1, Hold::Spare(0)), 0, &jobs);
    let second = held[1];
    assert_eq!((second.started, second.stopped, second.entry), (4, 0, 0));
}

#[test]
fn a_variable_stream_runs_as_the_divided_pool_does_with_one_class() {
    let whole = &[0, 12, 3, 16, 8, 0, 0, 14];
    let rows: Vec<Vec<u64>> = whole.iter().map(|&jobs| vec![jobs]).collect();
    let holds = [
        Hold::Spare(0),
        Hold::Spare(8),
        Hold::Release(5),
        Hold::Both(6),
    ];
    for (hold, warm) in holds.into_iter().zip([0, 1, 3, 10]) {
        let size = sized(2, hold);
        let mut single = Pool::default();
        let mut did = Did::default();
        let mut now = 0;
        let divide = Divide::Strict(Rule::Remainders);
        let end = pool::run_observed(size, warm, divide, &rows, |out| {
            assert!(
                now < whole.len() || single.waiting > 0,
                "extra minute {now}"
            );
            let jobs = whole.get(now).copied().unwrap_or(0);
            single.minute(size, warm, now as u64, jobs, &mut did);
            // Equal sums at *every* prefix imply equal increments on this minute.
            assert_eq!(
                (now as u64 + 1, did.paid, did.waited, did.moved()),
                (out.ticks, out.paid, out.waited, out.moved),
                "{hold:?}, warm-up {warm}, minute {now}"
            );
            now += 1;
        });
        let Some(End::Done(_)) = end else {
            panic!("one class under a valid rule always ends");
        };
        assert!(now >= whole.len(), "unprocessed arrivals at minute {now}");
        assert_eq!(single.waiting, 0, "unfinished drain at minute {now}");
    }
}

#[test]
fn a_limit_both_ways_is_never_passed_by_more_than_one_worker() {
    for (at, charge) in CHARGES.into_iter().enumerate() {
        let (factor, size) = (factor(charge), sized(1, Hold::Both(at)));
        for held in 0..200u64 {
            for waiting in [0, 1, held / 2, held, 2 * held, 10 * held + 7] {
                let next = pool::sized(size, held, u128::from(waiting));
                let next = next.expect("a valid rule") as f64;
                assert!(next <= (held as f64 * factor).max(held as f64) + 1.0);
                assert!(next >= held as f64 / factor - 1.0);
            }
        }
    }
    // One worker may fall to none, and an empty pool may always take one.
    let golden = sized(1, Hold::Both(6));
    assert_eq!(pool::sized(golden, 1, 0), Some(0));
    assert_eq!(pool::sized(golden, 0, 50), Some(1));
    assert_eq!(pool::sized(golden, 1_000, 0), Some(618));
    assert_eq!(pool::sized(golden, 1_000, 5_000), Some(1_619));
    assert_eq!(
        pool::sized(sized(1, Hold::Release(6)), 1_000, 5_000),
        Some(5_000)
    );
}

#[test]
fn a_pool_changes_setting_only_past_its_margin() {
    // Two settings matter: the first costs 80 then 100, the second 90
    // then 80. On the second day the first cost exactly 25 percent above
    // the second, which is past a margin of 10 percent and not past one
    // of 25.
    let day = |paid: u128| Did {
        paid,
        ..Did::default()
    };
    let mut held: Held = vec![vec![day(1_000), day(1_000), day(1_000)]; SETTINGS];
    let (first, second) = (at(1, Hold::Spare(3)), at(2, Hold::Spare(1)));
    held[first] = vec![day(80), day(100), day(100)];
    held[second] = vec![day(90), day(80), day(80)];
    assert_eq!(held_by(&held, 0, Some(0)), [first, first, second]);
    assert_eq!(held_by(&held, 0, Some(10)), [first, first, second]);
    assert_eq!(held_by(&held, 0, Some(25)), [first, first, first]);
    assert_eq!(held_by(&held, 0, None), [first, first, first]);
    assert_eq!(held_by(&Held::new(), 0, Some(0)), []);
}

#[test]
fn a_cost_is_placed_above_or_below_the_least() {
    assert_eq!(apart(105, 100), 50);
    assert_eq!(apart(100, 100), 0);
    assert_eq!(apart(95, 100), -50);
    assert_eq!(apart(0, 0), 0);
}

#[test]
fn a_band_limited_both_ways_is_as_worked_by_hand() {
    // Two spare workers and the golden limit, five jobs at once, no
    // warm-up. The pool may only go 0, 1, 2, so the jobs wait 4 and then
    // 2 minutes, and the band then holds the two workers.
    let golden = Some(6);
    let did = replay(|_| steps::sized(1, 2, golden), 0, &[5, 0, 0, 0]);
    let limited = Did {
        paid: 7,
        waited: 6,
        started: 2,
        stopped: 0,
        jump: 1,
        entry: 1,
    };
    assert_eq!(did, [limited]);
    // With no limit the same band starts five at once and stops three.
    let did = replay(|_| steps::sized(1, 2, None), 0, &[5, 0, 0, 0]);
    let open = Did {
        paid: 11,
        waited: 0,
        started: 5,
        stopped: 3,
        jump: 5,
        entry: 5,
    };
    assert_eq!(did, [open]);
    // The limit costs more while moving is free and less at 4 a worker.
    assert_eq!((cost(limited, 0), cost(open, 0)), (13, 11));
    assert_eq!((cost(limited, 4), cost(open, 4)), (21, 43));
    // No spare: the pool goes 1, 2, 4 as the jobs double and is released
    // 2, 1, 0, a minute paid at each size.
    let did = replay(|_| steps::sized(1, 0, golden), 0, &[1, 2, 4, 0, 0, 0]);
    let released = Did {
        paid: 10,
        waited: 0,
        started: 4,
        stopped: 4,
        jump: 2,
        entry: 1,
    };
    assert_eq!(did, [released]);
}

#[test]
fn a_limited_band_never_passes_its_limit_by_more_than_one_worker() {
    for (at, charge) in CHARGES.into_iter().enumerate() {
        let factor = factor(charge);
        for (horizon, spare) in [(1, 0), (1, 3), (4, 20), (16, 48)] {
            let size = steps::sized(horizon, spare, Some(at));
            for held in 0..200u64 {
                for waiting in [0, 1, held / 2, held, 2 * held, 100 * held + 7] {
                    let next = pool::sized(size, held, u128::from(waiting));
                    let next = next.expect("a valid rule") as f64;
                    assert!(next <= (held as f64 * factor).max(held as f64) + 1.0);
                    assert!(next >= held as f64 / factor - 1.0);
                }
            }
        }
    }
    // The band alone is not bounded: an empty pool takes fifty at once.
    assert_eq!(pool::sized(steps::sized(1, 3, None), 0, 50), Some(50));
    assert_eq!(pool::sized(steps::sized(1, 3, Some(0)), 0, 50), Some(1));
}

#[test]
fn station_ranking_distinguishes_ratios_that_display_alike() {
    // More additional worker-minutes, but a smaller share of the held cost.
    let day = |paid| Did {
        paid,
        ..Did::default()
    };
    let a = (day(302_701), day(300_000), 0);
    let b = (day(100_910), day(100_000), 0);
    assert_eq!(apart(a.0.paid, a.1.paid), apart(b.0.paid, b.1.paid));
    assert!(compare_costs(a, b, 0).is_lt());
}
