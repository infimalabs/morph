//! Small ordered failure certificates; the unpruned oracle lives in the parent.

use super::{Row, Site, catalogue, issue, optimum};
use crate::ordered_trip::Trip;
use std::collections::BTreeSet;

#[path = "probe_slack.rs"]
mod probe_slack;

fn verify(
    rows: &[Row],
    sites: &[Site],
    head: Option<i32>,
    budget: u32,
    reads: usize,
    bound: usize,
) {
    let wins =
        |rows: &[Row]| optimum(rows, sites, head, reads).is_some_and(|price| price <= budget);
    let trip = Trip {
        sites,
        head,
        budget,
        reads,
        terminal_motion: false,
    };
    match trip.solve(rows) {
        Ok(policy) => {
            assert!(wins(rows), "{trip:?} {rows:?}");
            for row in rows {
                trip.replay(&policy, row);
            }
        }
        Err(bits) => {
            assert!(!wins(rows), "{trip:?} {rows:?}");
            assert!((bits.count_ones() as usize) <= bound);
            let subset: Vec<_> = rows
                .iter()
                .enumerate()
                .filter(|(i, _)| bits & (1 << i) != 0)
                .map(|(_, row)| row.clone())
                .collect();
            assert!(!wins(&subset), "reduced support {subset:?}");
        }
    }
}

#[test]
fn probe_price_levels_witnesses_survive_unpruned_policy_search() {
    let actions = [-1..=-1, -1..=0, 0..=1, 1..=1];
    let heads = [None, Some(-1), Some(4)];
    let menus: &[&[Site]] = &[
        &[],
        &[(-1, 1), (1, 1), (2, 2), (3, 1), (6, 2)],
        &[(0, 0), (2, 3)],
    ];
    const RANKS: usize = 4;
    for serial in 0..actions.len().pow(RANKS as u32) {
        let mut digits = serial;
        let rows: [Row; RANKS] = std::array::from_fn(|rank| {
            let range = actions[digits % actions.len()].clone();
            digits /= actions.len();
            (rank as i32, range)
        });
        for &sites in menus {
            let levels = sites
                .iter()
                .map(|&(_, fee)| fee)
                .collect::<BTreeSet<_>>()
                .len()
                .max(1);
            for head in heads {
                for budget in 0..=9 {
                    for reads in 1..=3 {
                        verify(
                            &rows,
                            sites,
                            head,
                            budget,
                            reads,
                            4 * (2 * levels).pow(reads as u32 - 1),
                        );
                    }
                }
            }
        }
    }
}

#[test]
fn probe_price_levels_keeps_the_later_fee_tiers_available() {
    let rows = [(0, 0..=0), (1, 1..=1), (2, 2..=2)];
    let sites = [(0, 1), (1, 1), (2, 2), (3, 1)];
    let head = Some(-1);
    let price = 6;
    assert_eq!(issue(&rows, &sites, head, 2, sites[1]), Some(price));
    assert_eq!(issue(&rows, &sites, head, 2, sites[2]), Some(price + 1));
    verify(&rows, &sites, head, price, 2, 16);
    verify(&rows, &sites, head, price - 1, 2, 16);
    assert_eq!(optimum(&rows, &[(0, 1), (1, 1), (3, 1)], head, 2), None);
}

#[test]
fn probe_price_levels_effective_chain_is_smaller_than_fee_tiers() {
    let rows: Vec<Row> = (0..=9).map(|g| (g, g..=g)).collect();
    let sites: Vec<Site> = (1..=9).map(|g| (g, (10 - g) as u32)).collect();
    // Every first cut costs 10. The last read only needs an affordable split.
    assert_eq!(optimum(&rows, &sites, Some(0), 2), None);
    verify(&rows, &sites, Some(0), 30, 2, 8);
    verify(&rows[..4], &sites, Some(0), 30, 2, 8);

    // Cost minus position rises from 0 to 1. Identical right replies
    // cannot carry the cheaper continuation from site 1 to site 2.
    let rows = [(0, 0..=0), (3, 1..=1), (4, 2..=2)];
    let sites = [(1, 0), (2, 1), (4, 1)];
    assert_eq!(issue(&rows, &sites, Some(0), 2, sites[0]), Some(5));
    assert_eq!(issue(&rows, &sites, Some(0), 2, sites[1]), Some(6));
    verify(&rows, &sites, Some(0), 4, 2, 8);
    verify(&rows, &sites, Some(0), 5, 2, 8);
}

#[test]
fn probe_price_levels_linear_lower_bound_needs_distinct_fees() {
    for n in 2..=8 {
        let (mut rows, sites) = catalogue(n);
        let budget = n as u32;
        let trip = Trip {
            sites: &sites,
            head: None,
            budget,
            reads: 2,
            terminal_motion: false,
        };
        assert_eq!(trip.solve(&rows).unwrap_err(), (1 << rows.len()) - 1);
        assert_eq!(optimum(&rows, &sites, None, 2), Some(budget + 1));
        let flat: Vec<_> = sites.iter().map(|&(cut, _)| (cut, 1)).collect();
        assert_eq!(optimum(&rows, &flat, None, 2), Some(2));
        verify(&rows, &flat, None, budget, 2, 8);
        rows.remove(1);
        // Treating all tolls as one tier would transfer the right win at g1
        // to g2 even though only g1 leaves enough credit for the SAME reply.
        let first = sites[0];
        let second = sites[1];
        let right = &rows[1..];
        assert_eq!(optimum(right, &sites, None, 1), Some(budget - 1));
        assert_eq!(issue(&rows, &sites, None, 2, first), Some(budget));
        assert_eq!(issue(&rows, &sites, None, 2, second), Some(budget + 1));
        assert!(trip.solve(&rows).is_ok());
    }
}
