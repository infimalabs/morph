//! A rounded policy is not a receipt. Walk its actual routes at posted prices.
use super::{Row, Site, catalogue, certificate, issue, optimum};

// Select a winning test by the rounded oracle, but charge the original fee
// at its site. On a branch that already admits an action, spend nothing.
fn billed(
    rows: &[Row],
    posted: &[Site],
    rounded: &[Site],
    head: i32,
    budget: u32,
    reads: usize,
) -> u32 {
    if optimum(rows, &[], None, 0).is_some() {
        return 0;
    }
    assert!(reads > 0);
    let &(cut, fee) = rounded
        .iter()
        .find(|&&site| issue(rows, rounded, Some(head), reads, site).is_some_and(|b| b <= budget))
        .unwrap();
    let travel = head.abs_diff(cut);
    let remaining = budget - travel - fee;
    let (left, right) = rows.split_at(rows.partition_point(|r| r.0 < cut));
    let next = |side| billed(side, posted, rounded, cut, remaining, reads - 1);
    let price = posted.iter().find(|site| site.0 == cut).unwrap().1;
    travel + price + next(left).max(next(right))
}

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
    let witness = certificate(rows, &rounded, Some(0), budget, 2);
    let cheap = optimum(rows, &rounded, Some(0), 2);
    assert_eq!(witness.is_none(), cheap.is_some_and(|b| b <= budget));
    if let Some(keys) = witness {
        assert!(keys.len() <= 8 * (1 + budget / step) as usize);
        let subset: Vec<_> = rows
            .iter()
            .filter(|r| keys.contains(&r.0))
            .cloned()
            .collect();
        assert!(optimum(&subset, posted, Some(0), 2).is_none_or(|b| b > budget));
        None
    } else {
        let cost = billed(rows, posted, &rounded, 0, budget, 2);
        assert!(cost <= budget + slack);
        assert!(optimum(rows, posted, Some(0), 2).is_some_and(|b| b <= cost));
        Some(cost)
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
