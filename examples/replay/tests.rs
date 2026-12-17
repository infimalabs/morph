use super::*;

fn jobs(minutes: &[Vec<u64>]) -> u64 {
    minutes.iter().flatten().sum()
}

fn totals(paid: u128, waited: u128) -> Totals {
    Totals {
        ticks: 1,
        paid,
        waited,
        moved: 0,
        peak: 1,
    }
}

#[test]
fn equal_two_minute_totals_need_not_buy_the_same_capacity() {
    let window = |[a, b, next]: [u64; 3]| (a + b, a.max(b), next);
    let left = window([10, 10, 4]);
    let right = window([7, 13, 13]);
    assert_eq!((left.0, right.0), (20, 20));
    assert_eq!((left.1, right.1), (10, 13));
    let bill = |slots, next: u64| slots + 2 * next.saturating_sub(slots);
    assert_eq!(bill(right.1, left.2) - bill(left.1, left.2), 3);
    assert_eq!(bill(left.1, right.2) - bill(right.1, right.2), 3);
}

#[test]
fn with_no_warm_up_a_horizon_of_one_pays_a_worker_minute_a_job_and_keeps_none_waiting() {
    let rows = week::generated();
    let plant = Plant {
        rate: RATE,
        warm: 0,
    };
    for day in rows.chunks(DAY) {
        let pair = Pair::of(plant, (1, 0), day, &[]);
        assert_eq!(pair.totals.paid, u128::from(jobs(day).div_ceil(RATE)));
        assert_eq!(pair.totals.waited, 0);
    }
}

#[test]
fn every_swept_run_finishes_and_pays_at_least_a_worker_minute_a_job() {
    let rows = week::generated();
    let day = &rows[6 * DAY..];
    let floor = u128::from(jobs(day).div_ceil(RATE));
    for warm in WARM {
        let plant = Plant { rate: RATE, warm };
        for pair in swept(plant, day, &[]) {
            assert!(pair.totals.paid >= floor, "{warm} {:?}", pair.setting);
            assert!(pair.totals.ticks >= DAY as u64);
        }
    }
}

#[test]
fn the_cheapest_fixed_pool_pays_least_among_those_that_wait_no_more() {
    let rows = week::generated();
    let plant = Plant {
        rate: RATE,
        warm: 3,
    };
    let fixed = every_fixed(plant, &rows[360..600]);
    // Jobs arrive while the first workers warm.
    let least = fixed.iter().map(|one| one.totals.waited).min().unwrap();
    assert!(least > 0);
    assert_eq!(cheapest(&fixed, least - 1), None);
    let mut found = 0;
    for one in &fixed {
        let waited = one.totals.waited;
        let pick = cheapest(&fixed, waited).expect("the pool itself waits no more");
        assert!(pick.totals.waited <= waited);
        let within = fixed.iter().filter(|other| other.totals.waited <= waited);
        assert_eq!(
            Some(pick.totals.paid),
            within.map(|other| other.totals.paid).min()
        );
        found += usize::from(pick.size != one.size);
    }
    // Some pools are passed over for a cheaper one that waits no more.
    assert!(found > 0);
}

#[test]
fn the_best_pair_pays_the_smallest_share_and_the_earliest_wins_a_tie() {
    let fixed = |paid| {
        Some(Fixed {
            size: 1,
            divide: HELD,
            totals: totals(paid, 0),
        })
    };
    let pair = |horizon, paid, fixed| Pair {
        setting: (horizon, 0),
        totals: totals(paid, 0),
        fixed,
    };
    // Shares three quarters, none, two thirds, two thirds and five sixths.
    let pairs = [
        pair(1, 3, fixed(4)),
        pair(2, 1, None),
        pair(3, 2, fixed(3)),
        pair(4, 4, fixed(6)),
        pair(5, 5, fixed(6)),
    ];
    assert_eq!(best(&pairs).setting, (3, 0));
    assert!(!pairs[3].beats(&pairs[2]) && !pairs[2].beats(&pairs[3]));
    // A pair no fixed pool matches is passed over, wherever it stands.
    assert_eq!(best(&[pairs[1], pairs[4]]).setting, (5, 0));
    assert_eq!(best(&[pairs[1], pairs[1]]).fixed, None);
}
