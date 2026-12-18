//! Ordered cuts with site-specific fees. Removing a row never moves a site.

use std::ops::RangeInclusive;

#[path = "probe_price_levels.rs"]
mod probe_price_levels;

type Row = (i32, RangeInclusive<i32>);
type Site = (i32, u32);

fn catalogue(n: i32) -> (Vec<Row>, Vec<Site>) {
    let mut rows = vec![(0, -1..=-1)];
    let mut sites = Vec::new();
    for i in 1..=n {
        rows.push((i, -1..=i - 1));
        sites.push((i, i as u32));
    }
    rows.push((n + 1, 0..=n));
    for j in 1..=n {
        rows.push((n + 1 + j, j..=n));
        sites.push((n + 1 + j, (n + 1 - j) as u32));
    }
    (rows, sites)
}

// Each reply can choose its own continuation, including immediate action.
// None as a starting head means that only the posted fees count.
fn optimum(rows: &[Row], sites: &[Site], head: Option<i32>, reads: usize) -> Option<u32> {
    let mut actions = rows.iter().map(|(_, range)| range);
    let Some(first) = actions.next() else {
        return Some(0);
    };
    if first
        .clone()
        .any(|a| actions.clone().all(|r| r.contains(&a)))
    {
        return Some(0);
    }
    if reads == 0 {
        return None;
    }
    sites
        .iter()
        .filter_map(|&site| issue(rows, sites, head, reads, site))
        .min()
}

fn issue(
    rows: &[Row],
    sites: &[Site],
    head: Option<i32>,
    reads: usize,
    (cut, fee): Site,
) -> Option<u32> {
    let (left, right) = rows.split_at(rows.partition_point(|(rank, _)| *rank < cut));
    let next = head.map(|_| cut);
    let low = optimum(left, sites, next, reads - 1)?;
    let high = optimum(right, sites, next, reads - 1)?;
    Some(fee + head.map_or(0, |at| at.abs_diff(cut)) + low.max(high))
}

#[test]
fn probe_tariff_every_single_deletion_saves_exactly_one() {
    for n in 1..=8 {
        let (mut rows, sites) = catalogue(n);
        let budget = n as u32;
        assert_eq!(optimum(&rows, &sites, None, 1), None);
        // Every first cut has a matching second cut at the optimum.
        for &first in &sites {
            assert_eq!(issue(&rows, &sites, None, 2, first), Some(budget + 1));
        }
        assert_eq!(optimum(&rows, &sites, None, 2), Some(budget + 1));
        for rank in 0..rows.len() {
            let removed = rows.remove(rank);
            assert_eq!(optimum(&rows, &sites, None, 2), Some(budget));
            rows.insert(rank, removed);
        }
    }
}

#[test]
fn probe_tariff_identical_right_branch_can_cost_more() {
    let (mut rows, mut sites) = catalogue(3);
    rows.remove(1); // no L1, so g1 and g2 even have identical replies
    let prices = |menu: &[Site]| [0, 1].map(|i| issue(&rows, menu, None, 2, menu[i]));
    assert_eq!(prices(&sites), [Some(3), Some(4)]);
    for (_, fee) in &mut sites {
        *fee = 1;
    }
    assert_eq!(prices(&sites), [Some(2), Some(2)]);
}

#[test]
fn probe_tariff_travel_bills_the_return_leg() {
    let n = 4;
    let (mut rows, mut sites) = catalogue(n);
    let scale = (2 * n + 2) as u32;
    for (_, fee) in &mut sites {
        *fee *= scale;
    }
    let budget = n as u32 * scale + scale - 1;
    let base = (n as u32 + 1) * scale;
    let first_right = (n + 2) as u32;
    let start = Some(0);
    for i in 0..n as usize {
        let left = sites[i];
        let right = sites[n as usize + i];
        let outward = first_right + i as u32;
        assert_eq!(issue(&rows, &sites, start, 2, left), Some(base + outward));
        let back = right.0.abs_diff(left.0);
        assert_eq!(
            issue(&rows, &sites, start, 2, right),
            Some(base + outward + back)
        );
    }
    let full = optimum(&rows, &sites, start, 2).unwrap();
    assert_eq!(full, base + first_right);
    assert!(full > budget);
    for rank in 0..rows.len() {
        let removed = rows.remove(rank);
        assert!(optimum(&rows, &sites, start, 2).unwrap() <= budget);
        rows.insert(rank, removed);
    }
}
