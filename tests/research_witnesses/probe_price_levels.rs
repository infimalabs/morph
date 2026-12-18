//! Small ordered failure certificates; the unpruned oracle lives in the parent.

use super::{Row, Site, catalogue, issue, optimum};
use std::collections::{BTreeMap, BTreeSet};

#[path = "probe_slack.rs"]
mod probe_slack;

type Witness = BTreeSet<i32>;

fn incompatible(rows: &[Row]) -> Option<[i32; 2]> {
    let high_floor = rows.iter().max_by_key(|row| row.1.start())?;
    let low_ceiling = rows.iter().min_by_key(|row| row.1.end())?;
    (high_floor.1.start() > low_ceiling.1.end()).then_some([high_floor.0, low_ceiling.0])
}

fn remainder(head: Option<i32>, budget: u32, (cut, fee): Site) -> Option<u32> {
    budget.checked_sub(fee + head.map_or(0, |at| at.abs_diff(cut)))
}

fn one_read(rows: &[Row], sites: &[Site], head: Option<i32>, budget: u32) -> Option<Witness> {
    let pairs = rows.iter().enumerate().flat_map(|(i, left)| {
        rows[i + 1..].iter().filter_map(move |right| {
            (left.1.end() < right.1.start() || right.1.end() < left.1.start())
                .then_some((left.0, right.0))
        })
    });
    let (lo, lo_other) = pairs.clone().max_by_key(|pair| pair.0)?;
    let (hi_other, hi) = pairs.min_by_key(|pair| pair.1).unwrap();
    (!sites
        .iter()
        .any(|&site| lo < site.0 && site.0 <= hi && remainder(head, budget, site).is_some()))
    .then(|| [lo, lo_other, hi_other, hi].into())
}

// Rows and sites stay in physical order. In one fee tier, losing left
// branches cover a suffix and losing right branches cover a prefix.
fn tier(
    rows: &[Row],
    sites: &[Site],
    head: Option<i32>,
    reads: usize,
    starts: &[(i32, u32)],
) -> Option<Witness> {
    let split = |cut| rows.partition_point(|(rank, _)| *rank < cut);
    let mut previous = None;
    let mut blockers = Witness::new();
    for &(cut, left_budget) in starts {
        let next = head.map(|_| cut);
        if let Some(left) = certificate(&rows[..split(cut)], sites, next, left_budget, reads - 1) {
            blockers = left;
            break;
        }
        previous = Some((cut, left_budget));
    }
    if let Some((cut, right_budget)) = previous {
        let right = certificate(
            &rows[split(cut)..],
            sites,
            head.map(|_| cut),
            right_budget,
            reads - 1,
        )?;
        blockers.extend(right);
    }
    Some(blockers)
}

// None means a winning policy exists. Descendants still see ALL posted sites,
// with original positions and prices, not only the current first-price tier.
fn certificate(
    rows: &[Row],
    sites: &[Site],
    head: Option<i32>,
    budget: u32,
    reads: usize,
) -> Option<Witness> {
    let pair = incompatible(rows)?;
    if reads == 0 {
        return Some(pair.into());
    }
    if reads == 1 {
        return one_read(rows, sites, head, budget);
    }
    let mut levels = BTreeMap::<_, Vec<_>>::new();
    for &site in sites {
        if let Some(left) = remainder(head, budget, site) {
            levels.entry(site.1).or_default().push((site.0, left));
        }
    }
    if levels.is_empty() {
        return Some(pair.into());
    }
    let mut witness = Witness::new();
    for starts in levels.values() {
        witness.extend(tier(rows, sites, head, reads, starts)?);
    }
    Some(witness)
}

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
    let reduced = certificate(rows, sites, head, budget, reads);
    assert_eq!(
        reduced.is_none(),
        wins(rows),
        "{rows:?}, {sites:?}, {head:?}, {budget}, {reads}"
    );
    if let Some(witness) = reduced {
        assert!(witness.len() <= bound);
        let subset: Vec<_> = rows
            .iter()
            .filter(|row| witness.contains(&row.0))
            .cloned()
            .collect();
        assert!(!wins(&subset), "reduced support {subset:?}");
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
fn probe_price_levels_linear_lower_bound_needs_distinct_fees() {
    for n in 2..=8 {
        let (mut rows, sites) = catalogue(n);
        let budget = n as u32;
        let witness = certificate(&rows, &sites, None, budget, 2).unwrap();
        assert_eq!(witness, rows.iter().map(|row| row.0).collect());
        assert_eq!(optimum(&rows, &sites, None, 2), Some(budget + 1));
        let flat: Vec<_> = sites.iter().map(|&(cut, _)| (cut, 1)).collect();
        assert_eq!(optimum(&rows, &flat, None, 2), Some(2));
        assert!(certificate(&rows, &flat, None, budget, 2).is_none());
        rows.remove(1);
        // Treating all tolls as one tier would transfer the right win at g1
        // to g2 even though only g1 leaves enough credit for the SAME reply.
        let first = sites[0];
        let second = sites[1];
        let right = &rows[1..];
        assert_eq!(optimum(right, &sites, None, 1), Some(budget - 1));
        assert_eq!(issue(&rows, &sites, None, 2, first), Some(budget));
        assert_eq!(issue(&rows, &sites, None, 2, second), Some(budget + 1));
        assert!(certificate(&rows, &sites, None, budget, 2).is_none());
    }
}
