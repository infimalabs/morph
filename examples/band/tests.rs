use super::rules::{
    Band, Costs, Rule, conceded, forced, halfway, least, least_forced, misplaced, replay,
    share_cut, stretches, worst_for,
};

const CHANGE: fn(u64, u64) -> u64 = |from, to| u64::from(from != to);
const START: fn(u64, u64) -> u64 = |from, to| to.saturating_sub(from);
const STOP: fn(u64, u64) -> u64 = |from, to| from.saturating_sub(to);

/// Every sequence of `ticks` demands below `top`.
fn sequences(ticks: u32, top: u64) -> impl Iterator<Item = Vec<u64>> {
    (0..top.pow(ticks)).map(move |mut code| {
        let demand = |_| {
            let demand = code % top;
            code /= top;
            demand
        };
        (0..ticks).map(demand).collect()
    })
}

/// Every band with at most two sizes allowed on either side of demand.
fn bands() -> impl Iterator<Item = Band> {
    (0..3).flat_map(|under| (0..3).map(move |over| Band { under, over }))
}

/// Demands that wander without pattern, the same on every run.
fn wander(ticks: usize, top: u64) -> Vec<u64> {
    let mut state = 0x9E37_79B9_7F4A_7C15u64;
    let mut demand = top / 2;
    let step = |_| {
        state = state
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1);
        demand = (demand + (state >> 33) % 7).saturating_sub(3).min(top);
        demand
    };
    (0..ticks).map(step).collect()
}

/// The least cost over every schedule inside the band, one schedule at a time.
fn searched(band: Band, from: u64, demands: &[u64], cost: fn(u64, u64) -> u64) -> u64 {
    let Some((&demand, rest)) = demands.split_first() else {
        return 0;
    };
    let (low, high) = band.allowed(demand);
    let each = (low..=high).map(|to| cost(from, to) + searched(band, to, rest, cost));
    each.min().unwrap()
}

#[test]
fn trying_every_size_each_tick_finds_the_least_over_every_schedule() {
    for demands in sequences(4, 4) {
        for band in bands() {
            for start in 0..5 {
                for cost in [CHANGE, START, STOP, u64::abs_diff] {
                    let found = least(band, start, &demands, cost);
                    assert_eq!(found, searched(band, start, &demands, cost));
                }
            }
        }
    }
}

#[test]
fn nearest_starts_and_stops_no_more_than_any_schedule() {
    let check = |band, start, demands: &[u64]| {
        let run = replay(Rule::Nearest, band, start, demands);
        assert_eq!(run.started, least(band, start, demands, START));
        assert_eq!(run.stopped, least(band, start, demands, STOP));
    };
    for demands in sequences(6, 5) {
        for band in bands() {
            (0..7).for_each(|start| check(band, start, &demands));
        }
    }
    let demands = wander(2_000, 64);
    for tolerance in 0..=8 {
        check(Band::even(tolerance), demands[0], &demands);
    }
}

#[test]
fn the_oracle_holds_the_start_while_it_is_allowed_then_changes_once_per_stretch() {
    let check = |band: Band, start: u64, demands: &[u64]| {
        let allows = |&&demand: &&u64| {
            let (low, high) = band.allowed(demand);
            (low..=high).contains(&start)
        };
        let held = demands.iter().take_while(allows).count();
        let found = least(band, start, demands, CHANGE);
        assert_eq!(found, stretches(band, &demands[held..]).0);
        let count = stretches(band, demands).0;
        assert!((count - 1..=count).contains(&found));
    };
    for demands in sequences(6, 5) {
        for band in bands() {
            (0..7).for_each(|start| check(band, start, &demands));
        }
    }
    let demands = wander(2_000, 64);
    (0..=8).for_each(|tolerance| check(Band::even(tolerance), demands[0], &demands));
}

#[test]
fn middle_changes_no_more_than_the_conceded_number_in_each_stretch() {
    let check = |band: Band, start, demands: &[u64]| {
        let run = replay(Rule::Middle, band, start, demands);
        let limit = stretches(band, demands).0 * conceded(band.sizes());
        assert!(run.changes <= limit, "{band:?} {start} {demands:?}");
    };
    for demands in sequences(6, 5) {
        for band in bands() {
            (0..7).for_each(|start| check(band, start, &demands));
        }
    }
    let demands = wander(2_000, 64);
    (0..=8).for_each(|tolerance| check(Band::even(tolerance), demands[0], &demands));
}

#[test]
fn nearest_changes_no_more_than_once_per_allowed_size_in_each_stretch() {
    let check = |band: Band, start, demands: &[u64]| {
        let run = replay(Rule::Nearest, band, start, demands);
        assert!(run.changes <= stretches(band, demands).0 * band.sizes());
    };
    for demands in sequences(6, 5) {
        for band in bands() {
            (0..7).for_each(|start| check(band, start, &demands));
        }
    }
    let demands = wander(2_000, 64);
    (0..=8).for_each(|tolerance| check(Band::even(tolerance), demands[0], &demands));
}

#[test]
fn a_flutter_wider_than_the_tolerance_moves_centre_every_tick_and_the_others_once() {
    for tolerance in 1..=8 {
        let band = Band::even(tolerance);
        let demands: Vec<u64> = (0..240)
            .map(|tick| 100 + (tick % 2) * (tolerance + 1))
            .collect();
        let centre = replay(Rule::Centre, band, 100, &demands);
        assert_eq!(
            (centre.changes, centre.started + centre.stopped),
            (239, 239 * (tolerance + 1))
        );
        assert_eq!(least(band, 100, &demands, u64::abs_diff), 1);
        for rule in [Rule::Nearest, Rule::Middle] {
            assert_eq!(replay(rule, band, 100, &demands).changes, 1);
        }
    }
}

#[test]
fn a_budget_settles_one_size_more_than_its_two_smaller_budgets_together() {
    for (up, down) in [(1, 1), (1, 2), (2, 1), (2, 3), (3, 2), (1, 3), (3, 1)] {
        let costs = Costs { up, down };
        let best = least_forced(costs, 4_096);
        let thirds = matches!((up, down), (1, 3) | (3, 1))
            .then(|| forced(costs, 4_096, share_cut(costs).unwrap()));
        let ties = [
            2, 4, 6, 7, 13, 19, 20, 41, 60, 61, 129, 189, 190, 406, 595, 596, 1278, 1873, 1874,
            4023,
        ];
        let mut settles: Vec<usize> = Vec::new();
        for count in 1..=4_096 {
            while settles.last().copied().unwrap_or(0) < count {
                let spent = |cost: u32| settles.len().checked_sub(cost as usize);
                let part = |cost| spent(cost).map_or(0, |rest| settles[rest]);
                let next = 1 + part(up) + part(down);
                settles.push(next);
            }
            let budget = (settles.len() - 1) as u32;
            assert_eq!(best[count], budget);
            if let Some(followed) = &thirds {
                let excess = u32::from(count >= 2 && !ties.contains(&count));
                assert_eq!(followed[count], budget + excess, "{up}:{down} at {count}");
            }
        }
    }
}

#[test]
fn no_place_to_sit_is_forced_to_fewer_changes_than_the_middle() {
    let equal = Costs { up: 1, down: 1 };
    let best = least_forced(equal, 4_096);
    assert_eq!(best, forced(equal, 4_096, halfway));
    for (count, &cost) in best[..=4_096].iter().enumerate().skip(1) {
        assert_eq!(u64::from(cost) + 1, conceded(count as u64));
    }
}

#[test]
fn the_built_demand_forces_the_conceded_number_on_middle_in_every_whole_stretch() {
    let wide = (0..=8).map(Band::even);
    for band in wide.chain([Band { under: 0, over: 5 }, Band { under: 3, over: 0 }]) {
        let demands = worst_for(Rule::Middle, band, 1_000, 1_000);
        let (count, each) = (stretches(band, &demands).0, conceded(band.sizes()));
        let changes = replay(Rule::Middle, band, 1_000, &demands).changes;
        assert!(least(band, 1_000, &demands, CHANGE) <= count);
        assert!((each * (count - 1)..=each * count).contains(&changes));
    }
}

#[test]
fn the_built_demands_move_centre_and_nearest_on_every_tick() {
    for tolerance in 1..=8 {
        let band = Band::even(tolerance);
        let demands = worst_for(Rule::Centre, band, 1_000, 1_000);
        assert_eq!(replay(Rule::Centre, band, 1_000, &demands).changes, 999);
        assert_eq!(least(band, 1_000, &demands, CHANGE), 1);
        let demands = worst_for(Rule::Nearest, band, 1_000, 1_000);
        assert_eq!(replay(Rule::Nearest, band, 1_000, &demands).changes, 999);
        let unavoidable = least(band, 1_000, &demands, CHANGE);
        assert_eq!(unavoidable, 999u64.div_ceil(band.sizes()));
    }
}

#[test]
fn the_share_cut_followed_every_time_is_best_at_four_cost_pairs_and_one_dearer_at_the_widest() {
    let compare = |up, down| {
        let costs = Costs { up, down };
        let cut = share_cut(costs).unwrap();
        let (best, followed) = (least_forced(costs, 4_096), forced(costs, 4_096, &cut));
        let over = (2..=4_096).map(|count| followed[count] - best[count]);
        (over.max().unwrap(), misplaced(costs, &best, &cut))
    };
    for (up, down) in [(1, 1), (1, 2), (2, 1), (2, 3), (3, 2)] {
        assert_eq!(compare(up, down), (0, vec![]), "{up} : {down}");
    }
    assert_eq!(compare(1, 3), (1, vec![3]));
    assert_eq!(compare(3, 1), (1, vec![3]));
    // With three sizes held at the end the dear direction cannot shut out, it is best everywhere.
    for (costs, end) in [(Costs { up: 1, down: 3 }, 0), (Costs { up: 3, down: 1 }, 2)] {
        let cut = share_cut(costs).unwrap();
        let mended = |count| if count == 3 { end } else { cut(count) };
        assert_eq!(forced(costs, 4_096, mended), least_forced(costs, 4_096));
    }
}
