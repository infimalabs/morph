//! Tests of the closed loop.

use super::rules::{Absorb, Rule};
use super::shop::{Crew, Divide, Outcome, Shop};

const KEPT: [Divide; 5] = [
    Divide::Kept(Rule::Cut),
    Divide::Kept(Rule::Remainders),
    Divide::Kept(Rule::Hold(Absorb::First)),
    Divide::Kept(Rule::Hold(Absorb::Owed)),
    Divide::Kept(Rule::Hold(Absorb::Soonest)),
];
const HOLDS: [Divide; 3] = [KEPT[2], KEPT[3], KEPT[4]];
const EVERY: [Divide; 7] = [
    Divide::Raw,
    Divide::Once,
    KEPT[0],
    KEPT[1],
    KEPT[2],
    KEPT[3],
    KEPT[4],
];
const WORK: [&[u64]; 5] = [
    &[9_048, 2_490, 98_036, 17_630],
    &[5, 5, 5],
    &[1, 1_000, 30],
    &[7, 0, 13],
    &[400],
];

/// Every shop tried on `WORK`.
fn shops() -> impl Iterator<Item = Shop> {
    let pools = [1, 2, 5, 16].into_iter();
    pools.flat_map(|pool| {
        [1, 7].into_iter().flat_map(move |rate| {
            [0, 1, 2]
                .into_iter()
                .map(move |warm| Shop { pool, rate, warm })
        })
    })
}

/// Two branches with `work` each under a pool of `2 * half + 1`.
fn pairs() -> impl Iterator<Item = (u64, Shop, [u64; 2])> {
    (1..=4u64).flat_map(|half| {
        [1, 3].into_iter().flat_map(move |rate| {
            (0..=3).flat_map(move |warm| {
                let shop = Shop {
                    pool: 2 * half + 1,
                    rate,
                    warm,
                };
                [600, 601, 1_000]
                    .into_iter()
                    .map(move |work| (half, shop, [work, work]))
            })
        })
    })
}

fn run(shop: Shop, divide: Divide, work: &[u64]) -> Outcome {
    shop.run(divide, work).unwrap()
}

#[test]
fn remainders_swaps_the_odd_worker_every_warm_up_plus_one_ticks() {
    for (half, shop, work) in pairs() {
        let out = run(shop, Divide::Kept(Rule::Remainders), &work);
        let period = shop.warm + 1;
        let far = |tick: usize| {
            out.left
                .get(tick)
                .is_some_and(|&l| l > 4 * shop.pool * shop.rate)
        };
        let mut checked = 0;
        for (tick, counts) in out.divisions.iter().enumerate().filter(|&(t, _)| far(t)) {
            let first_has_more = (tick as u64 / period).is_multiple_of(2);
            let expected = if first_has_more {
                [half + 1, half]
            } else {
                [half, half + 1]
            };
            assert_eq!(counts[..], expected, "{shop:?} {work:?} tick {tick}");
            checked += 1;
        }
        assert!(checked > 20, "{shop:?} {work:?}");
        // After the first, each period of warm-up plus one ticks removes the
        // work of the even workers on every tick and of the odd one once.
        let removed = (period * 2 * half + 1) * shop.rate;
        for start in (period as usize..).step_by(period as usize) {
            let end = start + period as usize;
            if !far(end) {
                break;
            }
            assert_eq!(
                out.left[start] - out.left[end],
                removed,
                "{shop:?} {work:?}"
            );
        }
    }
}

#[test]
fn holding_moves_nobody_until_half_the_work_is_done() {
    for (_, shop, work) in pairs() {
        for divide in HOLDS {
            let out = run(shop, divide, &work);
            let half_left = |tick: usize| u128::from(out.left[tick]) * 2 <= u128::from(out.left[0]);
            let turn = (0..out.divisions.len()).find(|&t| half_left(t)).unwrap();
            assert!(turn > 1, "{shop:?} {work:?}");
            for tick in 1..turn {
                assert_eq!(out.divisions[tick], out.divisions[0], "{divide:?} {shop:?}");
            }
            assert_ne!(out.divisions[turn], out.divisions[0], "{divide:?} {shop:?}");
            assert_eq!(out.divisions[0].iter().sum::<u64>(), shop.pool);
        }
    }
}

#[test]
fn kept_rules_stay_strictly_within_one_worker_in_the_loop() {
    for work in WORK {
        for shop in shops() {
            for divide in KEPT {
                let out = run(shop, divide, work);
                assert_eq!((out.outside, out.furthest), (0, 0), "{divide:?} {shop:?}");
            }
        }
    }
}

#[test]
fn every_run_does_all_the_work_and_none_ends_before_the_fewest_ticks() {
    for work in WORK {
        for shop in shops() {
            for divide in EVERY {
                let out = run(shop, divide, work);
                let note = format!("{divide:?} {shop:?} {work:?}");
                assert!(out.ticks() >= shop.capacity_bound(work).unwrap(), "{note}");
                assert_eq!(out.left[0], work.iter().sum::<u64>(), "{note}");
                assert!(out.left.windows(2).all(|pair| pair[1] <= pair[0]), "{note}");
                assert!(
                    out.divisions
                        .iter()
                        .all(|counts| counts.iter().sum::<u64>() == shop.pool)
                );
                assert_eq!(out.finished.iter().max(), Some(&out.ticks()), "{note}");
                for (&done, &units) in out.finished.iter().zip(work.iter()) {
                    assert_eq!(done > 0, units > 0, "{note}");
                }
            }
        }
    }
}

#[test]
fn one_branch_warms_up_once_and_finishes_at_the_fewest_ticks() {
    for shop in shops() {
        for divide in EVERY {
            let out = run(shop, divide, &[400]);
            assert_eq!(
                out.ticks(),
                shop.capacity_bound(&[400]).unwrap(),
                "{divide:?} {shop:?}"
            );
            assert_eq!(out.moved, shop.pool, "{divide:?} {shop:?}");
            assert_eq!(out.warming, shop.pool * shop.warm, "{divide:?} {shop:?}");
        }
    }
}

#[test]
fn the_newest_workers_stop_first_and_a_stopped_one_never_arrives() {
    let mut crew = Crew::default();
    // (workers held, tick, tick a new one is ready) and how many are ready.
    let steps = [
        ((2, 0, 3), 0),
        ((5, 1, 4), 0),
        ((4, 2, 5), 0),
        ((4, 3, 6), 2),
        ((6, 4, 7), 4),
        ((5, 5, 8), 4),
        ((3, 6, 9), 3),
        ((3, 7, 10), 3),
        ((4, 8, 8), 4),
    ];
    for ((count, now, due), ready) in steps {
        assert_eq!(crew.hold(count, now, due), ready, "tick {now}");
    }
}

#[test]
fn a_worker_that_changes_branch_warms_up_again() {
    // One worker, two equal branches: it works one tick in three, and each
    // change of branch costs the warm-up again.
    let shop = Shop {
        pool: 1,
        rate: 1,
        warm: 2,
    };
    let out = run(shop, Divide::Kept(Rule::Remainders), &[4, 4]);
    let firsts: Vec<u64> = out.divisions.iter().map(|counts| counts[0]).collect();
    assert_eq!(firsts[..12], [1, 1, 1, 0, 0, 0, 1, 1, 1, 0, 0, 0]);
    assert_eq!(out.left[..7], [8, 8, 8, 7, 7, 7, 6]);
    // Every start costs the warm-up; every later move is half of a swap.
    assert_eq!(out.warming, 2 * out.moved.div_ceil(2));
}

#[test]
fn once_changes_only_at_the_first_tick_and_when_a_branch_runs_out() {
    for work in WORK {
        for shop in shops() {
            let out = run(shop, Divide::Once, work);
            for tick in 1..out.divisions.len() {
                let ran_out = out.finished.contains(&(tick as u64));
                let changed = out.divisions[tick] != out.divisions[tick - 1];
                assert!(!changed || ran_out, "{shop:?} {work:?} tick {tick}");
            }
        }
    }
}

#[test]
fn no_pool_or_rate_is_refused_and_the_largest_pool_stays_exact() {
    let shop = |pool, rate, warm| Shop { pool, rate, warm };
    for divide in EVERY {
        assert_eq!(shop(0, 1, 2).run(divide, &[5, 5]), None);
        assert_eq!(shop(1, 0, 2).run(divide, &[5, 5]), None);
        assert_eq!(shop(u64::MAX / 2 + 1, 1, 2).run(divide, &[5, 5]), None);
    }
    // No work is done in no ticks, with nobody started.
    for work in [&[][..], &[0, 0]] {
        assert_eq!(shop(4, 1, 2).capacity_bound(work), Some(0));
        for divide in EVERY {
            let out = run(shop(4, 1, 2), divide, work);
            assert_eq!((out.ticks(), out.moved, out.warming), (0, 0, 0));
            assert_eq!(out.finished, vec![0; work.len()]);
        }
    }
    assert_eq!(
        shop(u64::MAX, u64::MAX, 2).capacity_bound(&[u64::MAX; 3]),
        Some(3)
    );
    assert_eq!(shop(1, 1, u64::MAX).capacity_bound(&[1]), None);
    // The largest pool: all but three workers clear the first branch in
    // one tick while three clear the second, then three more start in the
    // first and its last three units go.
    let pool = u64::MAX / 2;
    let work = [pool, 3];
    for divide in [Divide::Kept(Rule::Remainders), Divide::Once] {
        let out = run(shop(pool, 1, 1), divide, &work);
        assert_eq!(out.divisions, [[pool - 3, 3], [pool - 3, 3], [pool, 0]]);
        assert_eq!(out.left, [pool + 3, pool + 3, 3]);
        assert_eq!((out.moved, out.warming), (pool + 6, pool + 3));
        assert_eq!((out.outside, out.furthest), (0, 0));
        assert_eq!(Some(out.ticks()), shop(pool, 1, 1).capacity_bound(&work));
        // Two ticks of warm-up for that pool is a count that does not fit.
        assert_eq!(shop(pool, 1, 2).run(divide, &work), None);
    }
}

#[test]
fn an_odd_worker_can_be_assigned_correctly_but_run_out_of_work() {
    let shop = Shop {
        pool: 3,
        rate: 2,
        warm: 0,
    };
    let rule = Divide::Kept(Rule::Remainders);
    let out = run(shop, rule, &[9, 9]);
    // At tick 2 both branches have three units left. The pair on the first
    // cannot spend its fourth unit of capacity on the second branch.
    assert_eq!(out.divisions[2], [2, 1]);
    assert_eq!(&out.left[2..], &[6, 1]);
    assert_eq!(shop.capacity_bound(&[3, 3]), Some(1));
    assert_eq!(run(shop, rule, &[3, 3]).ticks(), 2);
}
