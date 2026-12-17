//! Price a completed day from two openings, then fork only after the decision.
use super::super::helios;
use super::{Cursor, DAY, LOOKS, Pool, WIDE, look, train};
use crate::{google_minutes, step};

struct Review {
    live: Pool,
    cursor: Cursor,
    keep: usize,
    take: usize,
    bills: [u128; LOOKS],
    fixed: (u64, u128),
}

fn review(opening: &Pool, mut cursor: Cursor, day: &[u64], warm: u64, price: u64) -> Review {
    let keep = cursor.lookback_index();
    let mut live = opening.clone();
    let mut fixed = [0; WIDE.len()];
    let mut bills = [0; LOOKS];
    // Offline: score the five alternatives alongside the incumbent. Station
    // histories continue unchanged. Only the incumbent's pool may cross dawn.
    for (t, &jobs) in day.iter().enumerate() {
        let now = cursor.now;
        cursor.settle(|i, pool, station| {
            let spare = WIDE[station];
            if i < WIDE.len() {
                let cost = step(pool, spare, warm, now, jobs).cost(price);
                fixed[i] += cost;
                return cost;
            }
            let rule = i - WIDE.len();
            let pool = if rule == keep {
                &mut live
            } else {
                if t == 0 {
                    pool.clone_from(opening);
                }
                pool
            };
            let cost = step(pool, spare, warm, now, jobs).cost(price);
            bills[rule] += cost;
            cost
        });
    }
    // Compare just this day, not the selector's cumulative shadow scores.
    let take = (0..LOOKS).min_by_key(|&i| (bills[i], i != keep)).unwrap();
    let best = (0..WIDE.len()).min_by_key(|&i| fixed[i]).unwrap();
    Review {
        live,
        cursor,
        keep,
        take,
        bills,
        fixed: (WIDE[best], fixed[best]),
    }
}

#[test]
#[ignore = "requires the prepared Google and Helios recordings"]
fn changing_the_opening_and_then_the_allowed_action_erases_the_warning() {
    let day = &google_minutes().unwrap()[..DAY];
    let (mut opening, rule) = train(&helios().unwrap(), 10, 16);
    let start = rule.shadow.now;
    let r = review(&opening, rule.shadow, day, 10, 16);
    assert_eq!((look(r.keep), r.bills[r.keep]), (60, 48_663));
    assert_eq!(r.fixed, (22, 39_188));
    let from_live: u128 = day
        .iter()
        .enumerate()
        .map(|(t, &jobs)| step(&mut opening, r.fixed.0, 10, start + t, jobs).cost(16))
        .sum();
    assert_eq!(from_live, 41_906);
    assert_eq!(r.take, r.keep);
}

#[test]
#[ignore = "requires the prepared Google and Helios recordings"]
fn the_same_paid_recommendation_wins_or_loses_after_drain() {
    let (google, earth) = (google_minutes().unwrap(), helios().unwrap());
    let (opening, rule) = train(&google, 3, 4);
    let r = review(&opening, rule.shadow, &earth[..DAY], 3, 4);
    assert_eq!(r.bills[r.keep] - r.fixed.1, 1_271);
    assert_eq!([r.keep, r.take].map(look), [240, 60]);
    assert_eq!(r.bills[r.keep] - r.bills[r.take], 528);

    // Hundredths of a worker-minute. Both arms already pay for the fixed pools.
    let monitor = 100 + DAY as i64;
    let compare = 500 + ((LOOKS - 1) * DAY) as i64;
    let futures = [
        (
            r.cursor.clone(),
            r.live.clone(),
            earth,
            [15_161, 14_696],
            37_260,
        ),
        (r.cursor, r.live, google, [41_063, 41_372], -40_140),
    ];
    for (mut cursor, live, trace, expected, net) in futures {
        let mut pools = [live.clone(), live];
        let mut cost = [0; 2];
        let mut spare = [0; 2];
        for &jobs in &trace[DAY..2 * DAY] {
            spare = [r.keep, r.take].map(|i| WIDE[cursor.favoured_for_rule(i)]);
            for i in 0..2 {
                cost[i] += step(&mut pools[i], spare[i], 3, cursor.now, jobs).cost(4);
            }
            cursor.observe_stations(&WIDE, jobs, 3, 4);
        }
        for i in 0..2 {
            let mut now = cursor.now;
            while pools[i].waiting > 0 {
                cost[i] += step(&mut pools[i], spare[i], 3, now, 0).cost(4);
                now += 1;
            }
        }
        assert_eq!(cost, expected);
        assert_eq!(
            100 * (cost[0] as i64 - cost[1] as i64) - monitor - compare,
            net
        );
    }
}

#[test]
#[ignore = "requires the prepared Google and Helios recordings"]
fn the_first_cheaper_minute_does_not_pick_the_cheaper_continuation() {
    let google = google_minutes().unwrap();
    let (opening, rule) = train(&helios().unwrap(), 10, 16);
    let r = review(&opening, rule.shadow, &google[..DAY], 10, 16);
    assert_eq!(
        (look(r.keep), r.fixed.0, r.bills[r.keep] - r.fixed.1),
        (60, 22, 9_475)
    );
    let four = super::four_hours();
    let mut cursor = r.cursor;
    let mut live = r.live;
    let mut window = live.clone();
    let mut constant = live.clone();
    let future = &google[DAY..];
    let mut bills = [0; 3];
    let mut elapsed = 0;
    // The live pool keeps serving. Neither trial can transfer its workers.
    while bills[1] == bills[2] {
        assert_eq!(window, constant);
        let jobs = future[elapsed];
        let now = cursor.now;
        let keep = WIDE[cursor.favoured_for_rule(r.keep)];
        let spare = WIDE[cursor.favoured_for_rule(four)];
        if elapsed == 0 {
            assert_eq!(spare, 20);
        }
        let before = (window.held, window.waiting, jobs);
        bills[0] += step(&mut live, keep, 10, now, jobs).cost(16);
        let a = step(&mut window, spare, 10, now, jobs).cost(16);
        let b = step(&mut constant, r.fixed.0, 10, now, jobs).cost(16);
        if a != b {
            assert_eq!(before, (57, 54, 12));
            assert_eq!((window.held, constant.held), (53, 55));
            assert_eq!(
                [&window, &constant].map(|p| (p.ready(), p.waiting)),
                [(24, 42); 2]
            );
            assert_eq!((a, b), (159, 129));
        }
        bills[1] += a;
        bills[2] += b;
        cursor.observe_stations(&WIDE, jobs, 10, 16);
        elapsed += 1;
        if elapsed == 60 {
            assert_eq!(bills, [1_196, 1_194, 1_194]);
        }
    }
    assert_eq!((elapsed, bills), (103, [3_882, 3_776, 3_746]));

    // Hundredths: warning, decision, one check and two simulated steps per minute.
    let fee = 100 + 500 + 102 * elapsed as i64;
    let expected = [
        [511_794, 473_894],
        [640_994, 542_494],
        [695_994, 631_894],
        [-2_506, -125_006],
        [46_794, 86_194],
        [521_694, 677_594],
    ];
    for (rotation, net) in expected.into_iter().enumerate() {
        // Rotate whole days, replacing only the unread suffix. At midnight
        // return to the original rule, not to the original pool.
        let mut history = cursor.clone();
        let mut pools = [live.clone(), live.clone(), live.clone()];
        let mut costs = [0; 3];
        let mut keep = 0;
        for t in elapsed..future.len() {
            let jobs = future[(t + rotation * DAY) % future.len()];
            keep = WIDE[history.favoured_for_rule(r.keep)];
            let allowances = if t < DAY {
                [keep, WIDE[history.favoured_for_rule(four)], r.fixed.0]
            } else {
                [keep; 3]
            };
            for i in 0..3 {
                costs[i] += step(&mut pools[i], allowances[i], 10, history.now, jobs).cost(16);
            }
            history.observe_stations(&WIDE, jobs, 10, 16);
        }
        for (mut pool, cost) in pools.into_iter().zip(&mut costs) {
            let mut now = history.now;
            while pool.waiting != 0 {
                *cost += step(&mut pool, keep, 10, now, 0).cost(16);
                now += 1;
            }
        }
        let savings = [1, 2].map(|i| costs[0] as i64 - costs[i] as i64);
        assert_eq!(savings.map(|s| 100 * s - fee), net);
        if rotation == 3 {
            assert_eq!(savings[0], 86);
        }
    }
}
