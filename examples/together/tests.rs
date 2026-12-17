use super::plant::Plant;
use super::pool::{self, Divide, End, Outcome, Pick};
use super::rules::{Absorb, Rule};
use super::{
    DAY, HORIZONS, SLACKS, STRICT, WARM, WIDTHS, carried, follow, least, run, strict, submits,
    under, undivided, widths,
};

#[test]
fn a_following_pool_does_what_the_following_study_s_plant_does_under_every_strict_rule() {
    let day = &[vec![8, 0, 3, 0], vec![0, 8, 0, 3], vec![0; 4]];
    for warm in WARM {
        for size in [carried(warm), follow(1, 0), follow(16, 16)] {
            for (name, rule) in STRICT {
                let plant = Plant { rate: 1, warm };
                let theirs = plant.run(size, rule, day).unwrap();
                let same = Outcome {
                    ticks: theirs.ticks(),
                    paid: theirs.paid,
                    peak: theirs.peak,
                    waited: theirs.waited(),
                    moved: theirs.moved,
                    warming: theirs.warming,
                };
                let ours = run(size, warm, Divide::Strict(rule), day);
                assert_eq!(ours, same, "warm-up {warm}, {size:?}, {name}");
            }
        }
    }
}

#[test]
#[ignore = "prepare and link trace (docs/README.md#replay-recordings)"]
fn the_carried_rule_held_to_the_soonest_limit_is_the_week_replay_s_carried_row() {
    // The week replay prints this run under a horizon of 4 and a slack of 8:
    // 10083 minutes, 181192 paid, 391573 waited, 22941 moved, a peak of 81.
    let held = Divide::Strict(Rule::Hold(Absorb::Soonest));
    let out = run(carried(3), 3, held, &submits());
    let printed = (out.ticks, out.paid, out.waited, out.moved, out.peak);
    assert_eq!(printed, (10_083, 181_192, 391_573, 22_941, 81));
}
#[test]
fn with_no_warm_up_a_division_within_one_worker_pays_and_waits_what_the_undivided_pool_does() {
    let arrivals = [vec![8, 0, 3, 0], vec![0, 8, 0, 3], vec![0; 4]];
    let one = undivided(&arrivals);
    let strict = STRICT.iter().map(|&(_, rule)| Divide::Strict(rule));
    let within_one: Vec<Divide> = strict.chain([Divide::Within(0, Pick::Load)]).collect();
    for horizon in HORIZONS {
        for slack in SLACKS {
            let size = follow(horizon, slack);
            let whole = run(size, 0, Divide::Strict(Rule::Remainders), &one);
            for &divide in &within_one {
                let out = run(size, 0, divide, &arrivals);
                assert_eq!(
                    (out.paid, out.waited, out.peak, out.ticks),
                    (whole.paid, whole.waited, whole.peak, whole.ticks),
                    "horizon {horizon}, slack {slack}, {divide:?}"
                );
            }
        }
    }
    // A wider dial is not promised this, and under the carried rule does
    // not keep it.
    let whole = run(carried(0), 0, Divide::Strict(Rule::Remainders), &one);
    let wider = run(carried(0), 0, Divide::Within(1, Pick::Load), &arrivals);
    assert!(wider.paid > whole.paid && wider.waited > whole.waited);
}

#[test]
fn a_following_pool_can_be_stranded_too() {
    // A horizon of one asks for a worker for each job waiting. Two workers
    // take the first two classes; the next two jobs ask for two workers
    // again, each class is within one worker of its centre, and nobody
    // moves.
    let stall = [vec![1, 1, 0, 0], vec![0, 0, 1, 1]];
    for pick in [Pick::First, Pick::Load] {
        let end = pool::run(follow(1, 0), 0, Divide::Within(1, pick), &stall);
        assert_eq!(end, Some(End::Stranded { minute: 2, jobs: 2 }));
    }
    // Width zero moves both workers across and ends.
    let afresh = run(follow(1, 0), 0, Divide::Within(0, Pick::Load), &stall);
    assert_eq!(
        (afresh.ticks, afresh.paid, afresh.waited, afresh.moved),
        (2, 4, 0, 6)
    );
}

/// Every table of two minutes for `classes` classes with at most two jobs
/// arriving in a class in a minute.
fn tables(classes: usize) -> impl Iterator<Item = Vec<Vec<u64>>> {
    let cells = u32::try_from(2 * classes).unwrap();
    (0..3u32.pow(cells)).map(move |mut code| {
        let mut cell = || {
            let jobs = u64::from(code % 3);
            code /= 3;
            jobs
        };
        let minutes = (0..2).map(|_| (0..classes).map(|_| cell()).collect());
        minutes.collect()
    })
}

#[test]
fn every_small_following_run_ends_or_stays_stranded() {
    let mut stranded = 0usize;
    for rows in [3usize, 4].into_iter().flat_map(tables) {
        let classes = rows[0].len();
        let mut idle = rows.clone();
        idle.extend(vec![vec![0; classes]; 5]);
        for (horizon, slack, warm) in [(1, 0, 0), (1, 2, 2), (2, 0, 2), (2, 2, 0)] {
            let size = follow(horizon, slack);
            for (_, rule) in STRICT {
                let end = pool::run(size, warm, Divide::Strict(rule), &rows);
                assert!(
                    matches!(end, Some(End::Done(_))),
                    "{rows:?} {size:?} {warm}"
                );
            }
            for (pick, width) in [Pick::First, Pick::Load]
                .into_iter()
                .flat_map(|pick| (0..=3).map(move |width| (pick, width)))
            {
                let dial = Divide::Within(width, pick);
                let end = pool::run(size, warm, dial, &rows).unwrap();
                let End::Stranded { minute, jobs } = end else {
                    continue;
                };
                assert!(width > 0 && jobs > 0, "{rows:?} {size:?} {warm} {width}");
                // Five minutes with no arrivals later the same jobs wait.
                let later = End::Stranded {
                    minute: minute.max(7),
                    jobs,
                };
                assert_eq!(pool::run(size, warm, dial, &idle), Some(later));
                stranded += 1;
            }
        }
    }
    assert!(stranded > 0);
}

#[test]
fn the_width_kept_is_the_narrowest_that_waited_least_among_those_that_ended() {
    let waits = |waited: u128| {
        Some(Outcome {
            waited,
            ..Outcome::default()
        })
    };
    let runs = [waits(9), waits(5), None, waits(5), waits(7), None];
    assert_eq!(least(&runs).0, 1);
    let runs = [waits(9), None, None, None, None, waits(8)];
    assert_eq!(WIDTHS[least(&runs).0], 16);
}

#[test]
fn a_width_is_under_the_strict_divisions_only_when_it_pays_less_and_waits_less_than_each() {
    let cost = |paid: u128, waited: u128| Outcome {
        paid,
        waited,
        ..Outcome::default()
    };
    let strict = [cost(10, 30), cost(12, 20), cost(11, 25), cost(13, 22)];
    assert!(under(cost(9, 19), &strict));
    // Less than the cheapest but not than the one that waited least, and
    // the other way about.
    assert!(!under(cost(9, 20), &strict));
    assert!(!under(cost(10, 19), &strict));
}

#[test]
#[ignore = "prepare and link trace (docs/README.md#replay-recordings)"]
fn on_this_week_the_kept_width_ends_on_every_judged_day() {
    let arrivals = submits();
    for warm in WARM {
        let days: Vec<&[Vec<u64>]> = arrivals.chunks(DAY).collect();
        for pair in days.windows(2) {
            let (kept, _) = least(&widths(carried(warm), warm, Pick::Load, pair[0]));
            let runs = widths(carried(warm), warm, Pick::Load, pair[1]);
            let out = runs[kept].expect("the kept width ends");
            let strict = strict(carried(warm), warm, pair[1]);
            if warm == 0 {
                assert_eq!(WIDTHS[kept], 0);
                for rule in strict {
                    assert_eq!((out.paid, out.waited), (rule.paid, rule.waited));
                }
            } else {
                assert!(under(out, &strict), "warm-up {warm}");
            }
        }
    }
}
