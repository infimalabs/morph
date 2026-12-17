//! Tests of the following pool.

use super::band;
use super::plant::{Follow, Outcome, Plant, Size};
use super::rules::Rule;
use super::{AFRESH, HELD, RATE, SLACK, arrivals, files, ratio};

#[path = "../support/checkout.rs"]
mod checkout;

const DIVISIONS: [Rule; 2] = [AFRESH, HELD];

fn on_files() -> Vec<Vec<u64>> {
    let folder = checkout::root().join("examples/support/snapshot");
    arrivals(&files(folder.to_str().unwrap()).expect("generated text files"))
}

const fn follow(horizon: u64, slack: u64) -> Follow {
    Follow {
        slack,
        ..Follow::at(horizon)
    }
}

fn run(plant: Plant, size: Size, divide: Rule, arrivals: &[Vec<u64>]) -> Outcome {
    plant.run(size, divide, arrivals).expect("a run")
}

#[test]
fn tied_fixed_prices_choose_the_eligible_division_with_less_waiting() {
    let pool = |size, divide, paid, waited| super::Fixed {
        size,
        divide,
        metrics: super::Metrics {
            ticks: 106,
            paid,
            warming: 0,
            waited,
            moved: 0,
            peak: size,
        },
    };
    // The cheapest pool waits past the limit; the tied pair differs only in waiting.
    let mut fixed = vec![
        pool(12, AFRESH, 4_000, 301),
        pool(39, AFRESH, 4_134, 280),
        pool(39, HELD, 4_134, 250),
    ];
    for _ in 0..2 {
        let winner = super::cheapest(&fixed, 300).expect("eligible fixed pool");
        assert_eq!((winner.size, winner.divide), (39, HELD));
        fixed.reverse();
    }
}

#[test]
fn matching_arrival_rate_cannot_clear_a_fixed_pools_startup_backlog() {
    let arrivals = vec![vec![8]; 12];
    for warm in [0, 1, 3] {
        let plant = Plant { rate: 4, warm };
        let out = run(plant, Size::Fixed(2), AFRESH, &arrivals);
        for (t, &left) in out.left[..arrivals.len()].iter().enumerate() {
            assert_eq!(left, 8 * (t as u128 + 1).min(u128::from(warm)));
        }
        assert_eq!(out.ticks(), arrivals.len() as u64 + warm);
    }
}

/// `total` reaching the branches in the given parts, every tick.
fn steady(total: u64, parts: &[u64], ticks: usize) -> Vec<Vec<u64>> {
    let whole: u64 = parts.iter().sum();
    let mut row: Vec<u64> = parts.iter().map(|part| total * part / whole).collect();
    row[0] += total - row.iter().sum::<u64>();
    vec![row; ticks]
}

#[test]
fn the_size_stays_inside_the_slack_and_else_moves_to_the_nearer_end() {
    let rule = follow(1, 3);
    for (held, demand, size) in [
        (5, 5, 5),
        (8, 5, 8),
        (9, 5, 8),
        (4, 5, 5),
        (0, 0, 0),
        (7, 0, 3),
    ] {
        assert_eq!(rule.size(held, demand), Some(size), "{held} at {demand}");
    }
    let capped = Follow {
        cap: Some(6),
        ..rule
    };
    assert_eq!(capped.size(0, 10), Some(6));
    assert_eq!(capped.size(6, 4), Some(6));
    assert_eq!(capped.size(6, 2), Some(5));
    // The slack added to the largest demand does not wrap.
    assert_eq!(rule.size(5, u64::MAX), Some(u64::MAX));
    assert_eq!(follow(1, u64::MAX).size(u64::MAX, 0), Some(u64::MAX));
    assert_eq!(follow(1, 0).size(u64::MAX, 0), Some(0));
}

#[test]
fn a_rate_limit_bounds_each_step_at_any_size() {
    let grow = |up, per| Follow {
        grow: Some(ratio(up, per)),
        ..Follow::at(1)
    };
    for (rule, held, size) in [
        (grow(2, 1), 0, 1),
        (grow(2, 1), 1, 2),
        (grow(2, 1), 3, 6),
        (grow(2, 1), 60, 100),
        (grow(5, 4), 1, 2),
        (grow(5, 4), 4, 5),
        (grow(5, 4), 10, 13),
        (grow(1, 1), 7, 8),
    ] {
        assert_eq!(rule.size(held, 100), Some(size), "{rule:?} from {held}");
    }
    let top = Some(u64::MAX);
    assert_eq!(grow(2, 1).size(u64::MAX - 1, u64::MAX), top);
    assert_eq!(grow(u64::MAX, 1).size(u64::MAX, u64::MAX), top);

    let shrink = |up, per| Follow {
        shrink: Some(ratio(up, per)),
        ..Follow::at(1)
    };
    for (rule, held, size) in [
        (shrink(2, 1), 100, 50),
        (shrink(2, 1), 1, 0),
        (shrink(11, 10), 100, 90),
        (shrink(11, 10), 10, 9),
        (shrink(1, 1), 7, 7),
        (shrink(3, 2), u64::MAX, u64::MAX / 3 * 2),
        (shrink(u64::MAX, u64::MAX), u64::MAX, u64::MAX),
    ] {
        assert_eq!(rule.size(held, 0), Some(size), "{rule:?} from {held}");
    }
}

#[test]
fn a_run_refuses_what_it_cannot_do() {
    let plant = Plant { rate: 1, warm: 0 };
    let work = [vec![5, 5]];
    let exact = Size::Follow(Follow::at(1));
    assert!(plant.run(exact, AFRESH, &work).is_some());
    assert_eq!(Plant { rate: 0, warm: 0 }.run(exact, AFRESH, &work), None);
    assert_eq!(Plant { rate: 0, warm: 0 }.floor(5), None);
    assert_eq!(plant.run(exact, AFRESH, &[vec![5, 5], vec![5]]), None);
    let bad = [
        Follow::at(0),
        Follow {
            cap: Some(0),
            ..Follow::at(1)
        },
        Follow {
            grow: Some(ratio(1, 2)),
            ..Follow::at(1)
        },
        Follow {
            shrink: Some(ratio(1, 0)),
            ..Follow::at(1)
        },
    ];
    for follow in bad {
        assert_eq!(follow.size(1, 1), None);
        assert_eq!(plant.run(Size::Follow(follow), AFRESH, &work), None);
        assert_eq!(plant.run(Size::Follow(follow), AFRESH, &[]), None);
    }
    assert_eq!(plant.run(Size::Fixed(0), AFRESH, &work), None);
    // Work that passes the largest count, and a warm-up that passes the
    // last tick.
    let over = [vec![u64::MAX], vec![2]];
    assert_eq!(plant.run(Size::Fixed(1), AFRESH, &over), None);
    let slow = Plant {
        rate: 1,
        warm: u64::MAX,
    };
    assert_eq!(slow.run(Size::Fixed(1), AFRESH, &[vec![5]]), None);
}

#[test]
fn with_no_work_nobody_is_placed() {
    let plant = Plant { rate: 3, warm: 1 };
    for divide in DIVISIONS {
        let exact = Size::Follow(follow(2, 4));
        assert_eq!(run(plant, exact, divide, &[]), Outcome::default());
        let idle = [vec![0, 0], vec![0, 0]];
        let out = run(plant, exact, divide, &idle);
        assert_eq!((out.sizes, out.paid, out.moved), (vec![0, 0], 0, 0));
        // A fixed pool is paid while it waits, and starts when work comes.
        let out = run(plant, Size::Fixed(3), divide, &idle);
        assert_eq!((out.ticks(), out.paid, out.moved), (2, 6, 0));
        let late = [vec![0, 0], vec![0, 5]];
        let out = run(plant, Size::Fixed(3), divide, &late);
        assert_eq!((out.moved, out.warming, out.left[1]), (3, 3, 5));
        assert_eq!(out.left.last(), Some(&0));
    }
}

#[test]
fn the_largest_work_and_rate_take_one_tick() {
    let plant = Plant {
        rate: u64::MAX,
        warm: 0,
    };
    for horizon in [1, u64::MAX] {
        let out = run(
            plant,
            Size::Follow(Follow::at(horizon)),
            AFRESH,
            &[vec![u64::MAX]],
        );
        assert_eq!((out.sizes, out.paid, out.left), (vec![1], 1, vec![0]));
    }
}

/// Every way of sizing the tests run on `plant`.
fn sizes(warm: u64) -> Vec<Size> {
    let mut sizes = vec![Size::Fixed(5), Size::Fixed(40)];
    for horizon in [1, 2, warm + 1, 5] {
        for slack in [0, 3, SLACK] {
            let plain = follow(horizon, slack);
            sizes.push(Size::Follow(plain));
            sizes.push(Size::Follow(Follow {
                cap: Some(9),
                ..plain
            }));
            sizes.push(Size::Follow(Follow {
                grow: Some(ratio(5, 4)),
                ..plain
            }));
            sizes.push(Size::Follow(Follow {
                shrink: Some(ratio(11, 10)),
                ..plain
            }));
        }
    }
    sizes
}

#[test]
fn every_run_pays_at_least_the_floor_and_its_warming() {
    let made = vec![
        vec![900, 0, 40],
        vec![0, 0, 0],
        vec![3, 700, 0],
        vec![0, 1, 0],
    ];
    for arrivals in [on_files(), made] {
        let work: u128 = arrivals.iter().flatten().map(|&w| u128::from(w)).sum();
        for (rate, warm) in [(7, 0), (7, 2), (RATE, 0), (RATE, 1), (RATE, 3)] {
            let plant = Plant { rate, warm };
            let floor = plant.floor(work).expect("a rate");
            for size in sizes(warm) {
                for divide in DIVISIONS {
                    let out = run(plant, size, divide, &arrivals);
                    assert!(out.paid >= floor + out.warming, "{plant:?} {size:?}");
                    assert_eq!(out.paid, out.sizes.iter().map(|&n| u128::from(n)).sum());
                    assert_eq!(Some(&out.peak), out.sizes.iter().max());
                    assert_eq!(out.left.last(), Some(&0));
                    assert!(out.sizes.len() >= arrivals.len());
                }
            }
        }
    }
}

#[test]
fn without_a_rate_limit_the_size_is_from_demand_to_the_slack_above_it() {
    let arrivals = on_files();
    for warm in [0, 1, 3] {
        let plant = Plant { rate: RATE, warm };
        for size in sizes(warm) {
            let Size::Follow(rule) = size else { continue };
            if rule.grow.is_some() || rule.shrink.is_some() {
                continue;
            }
            let cap = rule.cap.unwrap_or(u64::MAX);
            let out = run(plant, size, HELD, &arrivals);
            for (&demand, &size) in out.demands.iter().zip(&out.sizes) {
                assert!(size >= demand.min(cap) && size <= (demand + rule.slack).min(cap));
            }
        }
    }
}

#[test]
fn the_sizes_are_those_of_the_band_rule_with_nothing_below_demand() {
    let arrivals = on_files();
    for warm in [0, 1, 3] {
        let plant = Plant { rate: RATE, warm };
        for (horizon, slack) in [(1, 0), (1, SLACK), (warm + 1, 0), (warm + 1, SLACK)] {
            for divide in DIVISIONS {
                let out = run(
                    plant,
                    Size::Follow(follow(horizon, slack)),
                    divide,
                    &arrivals,
                );
                let within = band::Band {
                    under: 0,
                    over: slack,
                };
                let mut holder = band::Holder::new(band::Rule::Nearest, within, 0);
                let held: Vec<u64> = out.demands.iter().map(|&d| holder.step(d)).collect();
                assert_eq!(out.sizes, held);
                // Among size schedules inside the same ranges of these
                // demands, none starts and stops fewer workers.
                let changed = |sizes: &[u64]| {
                    let from = [0].iter().chain(sizes);
                    from.zip(sizes).map(|(a, b)| a.abs_diff(*b)).sum::<u64>()
                };
                let least = band::least(within, 0, &out.demands, |from, to| from.abs_diff(to));
                assert_eq!(changed(&out.sizes), least);
            }
        }
    }
}

#[test]
fn steady_arrivals_reach_the_size_the_first_warm_up_predicts() {
    for total in [1u64, 64, 100, 640, 1_000] {
        for rate in [1u64, 64] {
            for horizon in [1u64, 2, 4, 7] {
                for warm in [0u64, 1, 3, 6] {
                    for parts in [&[1u64][..], &[1, 2], &[5, 0, 3]] {
                        let plant = Plant { rate, warm };
                        let arrivals = steady(total, parts, warm as usize + 4);
                        for (slack, divide) in [(0, AFRESH), (0, HELD), (5, HELD)] {
                            let size = Size::Follow(follow(horizon, slack));
                            let out = run(plant, size, divide, &arrivals);
                            for tick in 0..=warm {
                                let due = ((tick + 1) * total).div_ceil(rate * horizon);
                                assert_eq!(out.sizes[tick as usize], due);
                            }
                        }
                    }
                }
            }
        }
    }
}

#[test]
fn a_steady_state_with_just_enough_workers_repeats() {
    const TICKS: usize = 400;
    for enough in [1u64, 2, 5, 12] {
        for rate in [1u64, 64] {
            for horizon in [1u64, 2, 4, 9] {
                for warm in [0u64, 1, 3, 8] {
                    let plant = Plant { rate, warm };
                    let each = enough * rate;
                    let arrivals = steady(each, &[1], TICKS);
                    let out = run(plant, Size::Follow(Follow::at(horizon)), HELD, &arrivals);
                    // The first tick whose demand is `enough` after that
                    // many workers were held for a whole warm-up.
                    let span = warm as usize;
                    let settled = (span..TICKS).find(|&tick| {
                        out.demands[tick] == enough
                            && out.sizes[tick - span..=tick].iter().all(|&n| n == enough)
                    });
                    let from = settled.expect("a settled tick among those run");
                    let most = u128::from(horizon - 1) * u128::from(each);
                    for tick in from..TICKS {
                        assert_eq!((out.demands[tick], out.sizes[tick]), (enough, enough));
                        assert_eq!(out.left[tick], out.left[from]);
                        assert!(out.left[tick] <= most);
                    }
                }
            }
        }
    }
}

#[test]
fn under_steady_arrivals_the_horizon_sets_how_far_the_size_overshoots() {
    for enough in [1u64, 2, 5, 12, 40] {
        for rate in [1u64, 64] {
            for warm in [0u64, 1, 3, 8] {
                let plant = Plant { rate, warm };
                let arrivals = steady(enough * rate, &[1], 400);
                let peak = |horizon| {
                    let size = Size::Follow(Follow::at(horizon));
                    run(plant, size, HELD, &arrivals).peak
                };
                assert_eq!(peak(1), (warm + 1) * enough);
                assert!(peak(warm + 1) <= (3 * enough).div_ceil(2));
                assert!(peak(2 * (warm + 1)) <= enough + 1);
            }
        }
    }
}
