//! A rounded policy is not a receipt. Walk its actual routes at posted prices.
use super::{Row, Site, Trip, catalogue, optimum};

// Exact integer grid: epsilon = 2 * step / budget. Return a feasible true
// bill, or check the reduced witness against the original, unrounded menu.
fn audit(rows: &[Row], posted: &[Site], budget: u32, step: u32) -> Option<u32> {
    let slack = 2 * step;
    assert!(0 < slack && slack < budget);
    let rounded: Vec<_> = posted
        .iter()
        .filter(|&&(_, fee)| fee <= budget + slack)
        .map(|&(cut, fee)| (cut, fee / step * step))
        .collect();
    let trip = Trip {
        sites: &rounded,
        head: Some(0),
        budget,
        reads: 2,
        terminal_motion: false,
    };
    let cheap = optimum(rows, &rounded, Some(0), 2);
    match trip.solve(rows) {
        Err(bits) => {
            assert!(cheap.is_none_or(|b| b > budget));
            assert!(bits.count_ones() <= 8 * (1 + budget / step));
            let subset: Vec<_> = rows
                .iter()
                .enumerate()
                .filter(|(i, _)| bits & (1 << i) != 0)
                .map(|(_, row)| row.clone())
                .collect();
            assert!(optimum(&subset, posted, Some(0), 2).is_none_or(|b| b > budget));
            None
        }
        Ok(policy) => {
            assert!(cheap.is_some_and(|b| b <= budget));
            let true_trip = Trip {
                sites: posted,
                budget: budget + slack,
                ..trip
            };
            let cost = rows
                .iter()
                .map(|row| {
                    trip.replay(&policy, row);
                    true_trip.replay(&policy, row)
                })
                .max()
                .unwrap_or(0);
            assert!(optimum(rows, posted, Some(0), 2).is_some_and(|b| b <= cost));
            Some(cost)
        }
    }
}

#[test]
fn probe_slack_can_hide_a_loss_but_cannot_certify_exact_affordability() {
    let rows = [(0, 0..=0), (2, 1..=1), (4, 2..=2)];
    // At B=20 and epsilon=2/5 the first two prices round down to 8.
    // Reaching the second site costs 4. At the inflated boundary the
    // rounded policy can already lose: that is still a true loss at B.
    for (fee, decision) in [(5, Some(20)), (11, Some(26)), (13, None), (14, None)] {
        let sites = [(1, 29), (2, 11), (4, fee)];
        assert_eq!(optimum(&rows, &sites, Some(0), 2), Some(15 + fee));
        assert_eq!(audit(&rows, &sites, 20, 4), decision);
    }
    let free = [(2, 0), (4, 0)];
    assert_eq!(audit(&rows, &free, 20, 4), Some(4));
    assert_eq!(audit(&rows, &free[..1], 20, 4), None);
    assert_eq!(audit(&rows[..1], &[], 20, 4), Some(0));
}

#[test]
fn probe_slack_physical_obstruction_survives_until_its_true_cutoff() {
    for n in 2..=9 {
        let (mut rows, mut sites) = catalogue(n);
        let scale = (2 * n + 2) as u32;
        for (_, price) in &mut sites {
            *price *= scale;
        }
        let budget = (n as u32 + 1) * scale - 1;
        let gap = n as u32 + 3;
        let step = (gap - 1) / 2;
        assert_eq!(optimum(&rows, &sites, Some(0), 2), Some(budget + gap));
        assert_eq!(audit(&rows, &sites, budget, step), None);
        for index in 0..rows.len() {
            let row = rows.remove(index);
            assert!(optimum(&rows, &sites, Some(0), 2).unwrap() <= budget);
            assert!(audit(&rows, &sites, budget, step).is_some());
            rows.insert(index, row);
        }
    }
}

#[test]
fn probe_slack_small_relative_price_spread_is_not_budget_slack() {
    let (mut rows, mut sites) = catalogue(5);
    let base = 100_000;
    for (_, fee) in &mut sites {
        *fee += base;
    }
    let budget = 2 * base + 5;
    assert_eq!(optimum(&rows, &sites, None, 2), Some(budget + 1));
    for i in 0..rows.len() {
        let row = rows.remove(i);
        assert!(optimum(&rows, &sites, None, 2).unwrap() <= budget);
        rows.insert(i, row);
    }
}
