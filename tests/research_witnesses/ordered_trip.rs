//! Ordered tails with either free actions or terminal motion on a line.

use std::collections::BTreeMap;
use std::ops::RangeInclusive;

pub(super) type Row = (i32, RangeInclusive<i32>);
pub(super) type Site = (i32, u32);

// Literal oracle: the menu stays fixed even when a response removes rows.
// The two adapters know only how to split a support and price a direct act.
pub(super) struct Literal<'a> {
    pub(super) sites: &'a [Site],
    pub(super) left: &'a dyn Fn(i32) -> u64,
    pub(super) act: &'a dyn Fn(u64, Option<i32>) -> Option<u32>,
}

impl Literal<'_> {
    pub(super) fn price(&self, live: u64, head: Option<i32>, reads: usize) -> Option<u32> {
        if live == 0 {
            return Some(0);
        }
        let stop = (self.act)(live, head);
        if stop == Some(0) || reads == 0 {
            return stop;
        }
        self.sites
            .iter()
            .filter_map(|&site| self.first(live, head, reads, site))
            .chain(stop)
            .min()
    }

    pub(super) fn first(
        &self,
        live: u64,
        head: Option<i32>,
        reads: usize,
        (cut, fee): Site,
    ) -> Option<u32> {
        let reads = reads.checked_sub(1)?;
        let left = live & (self.left)(cut);
        let next = head.map(|_| cut);
        let lo = self.price(left, next, reads)?;
        let hi = self.price(live ^ left, next, reads)?;
        Some(fee + head.map_or(0, |at| at.abs_diff(cut)) + lo.max(hi))
    }
}

pub(super) fn line_price(
    rows: &[Row],
    sites: &[Site],
    head: Option<i32>,
    reads: usize,
    terminal_motion: bool,
    live: u64,
    first: Option<Site>,
) -> Option<u32> {
    let oracle = Literal {
        sites,
        left: &|cut| {
            rows.iter()
                .enumerate()
                .fold(0, |bits, (i, row)| bits | (u64::from(row.0 < cut) << i))
        },
        act: &|live, at| {
            let mut ranges = rows
                .iter()
                .enumerate()
                .filter(|(i, _)| live & (1 << i) != 0)
                .map(|(_, row)| &row.1);
            let mut legal = ranges
                .next()?
                .clone()
                .filter(|x| ranges.clone().all(|r| r.contains(x)));
            if terminal_motion {
                legal.map(|x| at.unwrap().abs_diff(x)).min()
            } else {
                legal.next().map(|_| 0)
            }
        },
    };
    match first {
        Some(site) => oracle.first(live, head, reads, site),
        None => oracle.price(live, head, reads),
    }
}

pub(super) fn all_rows(rows: &[Row]) -> u64 {
    (1_u64 << rows.len()) - 1
}

#[derive(Debug)]
pub(super) enum Policy {
    Act(i32),
    Ask(i32, Box<[Policy; 2]>), // key < site, key >= site
}

#[derive(Clone, Copy, Debug)]
pub(super) struct Trip<'a> {
    pub(super) sites: &'a [Site],
    pub(super) head: Option<i32>, // None disables probe travel as well.
    pub(super) budget: u32,
    pub(super) reads: usize,
    pub(super) terminal_motion: bool,
}

impl Trip<'_> {
    // Witness bits index rows, not keys: ties may have different actions.
    pub(super) fn solve(self, rows: &[Row]) -> Result<Policy, u64> {
        if rows.is_empty() {
            return Ok(Policy::Act(self.head.unwrap_or(0)));
        }
        let i = (0..rows.len()).max_by_key(|&i| rows[i].1.start()).unwrap();
        let j = (0..rows.len()).min_by_key(|&j| rows[j].1.end()).unwrap();
        let (lo, hi) = (*rows[i].1.start(), *rows[j].1.end());
        let (lo64, hi64) = (i64::from(lo), i64::from(hi));
        let reach = |g: i32, budget: u32| {
            let (g, budget) = (i64::from(g), i64::from(budget));
            (g - budget, g + budget)
        };
        let head = self.head.unwrap_or(0);
        if self.terminal_motion {
            let (min, max) = reach(head, self.budget);
            if lo64 > max {
                return Err(1 << i);
            }
            if hi64 < min {
                return Err(1 << j);
            }
        }
        if lo <= hi {
            return Ok(Policy::Act(head.clamp(lo, hi)));
        }
        let pair = (1 << i) | (1 << j);
        if self.reads == 0 {
            return Err(pair);
        }
        let mut starts = self
            .sites
            .iter()
            .filter_map(|&(g, fee)| {
                let travel = self.head.map_or(0, |a| a.abs_diff(g));
                let left = self.budget.checked_sub(fee)?.checked_sub(travel)?;
                Some((g, fee, left))
            })
            .peekable();
        if starts.peek().is_none() {
            return Err(pair);
        }
        let fallback = if self.terminal_motion { pair } else { 0 };
        let tails = |sites: &mut dyn Iterator<Item = (i32, u32, u32)>| {
            let mut lower = fallback;
            for (g, _, budget) in sites {
                let (min, max) = reach(g, budget);
                if self.terminal_motion && (lo64 > max || hi64 < min) {
                    continue;
                }
                let child = Self {
                    head: self.head.map(|_| g),
                    budget,
                    reads: self.reads - 1,
                    ..self
                };
                let n = rows.partition_point(|r| r.0 < g);
                let left = child.solve(&rows[..n]).map_err(|upper| lower | upper)?;
                match child.solve(&rows[n..]) {
                    Ok(right) => return Ok(Policy::Ask(g, Box::new([left, right]))),
                    Err(bits) => lower = bits << n,
                }
            }
            Err(lower | fallback)
        };
        // Free final actions require only the split on the last read. For
        // longer paths try one effective chain, falling back to fee tiers.
        let mut prev = None;
        if (!self.terminal_motion && self.reads == 1)
            || starts.clone().all(|(h, next_fee, right)| {
                prev.replace((h, next_fee, right))
                    .is_none_or(|(g, fee, left): (i32, u32, u32)| {
                        if self.head.is_some() {
                            left.abs_diff(right) <= g.abs_diff(h)
                        } else {
                            fee == next_fee
                        }
                    })
            })
        {
            return tails(&mut starts);
        }
        let mut tiers = BTreeMap::<_, Vec<_>>::new();
        for site in starts {
            tiers.entry(site.1).or_default().push(site);
        }
        let mut witness = 0;
        for sites in tiers.into_values() {
            match tails(&mut sites.into_iter()) {
                Ok(policy) => return Ok(policy),
                Err(bits) => witness |= bits,
            }
        }
        Err(witness)
    }

    pub(super) fn replay(self, mut policy: &Policy, row: &Row) -> u32 {
        let mut head = self.head;
        let mut cost = 0;
        let mut probes = 0;
        loop {
            match policy {
                Policy::Act(x) => {
                    assert!(row.1.contains(x));
                    if self.terminal_motion {
                        cost += head.unwrap().abs_diff(*x);
                    }
                    assert!(cost <= self.budget);
                    return cost;
                }
                Policy::Ask(g, branches) => {
                    let fee = self.sites.iter().find(|site| site.0 == *g).unwrap().1;
                    probes += 1;
                    assert!(probes <= self.reads);
                    cost += fee + head.map_or(0, |at| at.abs_diff(*g));
                    head = head.map(|_| *g);
                    policy = &branches[usize::from(row.0 >= *g)];
                }
            }
        }
    }

    pub(super) fn check(self, rows: &[Row], bound: usize) -> Result<Policy, u64> {
        let all = all_rows(rows);
        let wins = |live| {
            line_price(
                rows,
                self.sites,
                self.head,
                self.reads,
                self.terminal_motion,
                live,
                None,
            )
            .is_some_and(|price| price <= self.budget)
        };
        let result = self.solve(rows);
        assert_eq!(result.is_ok(), wins(all), "{self:?} {rows:?}");
        match &result {
            Ok(policy) => {
                for row in rows {
                    self.replay(policy, row);
                }
            }
            Err(bits) => {
                let bits = *bits;
                assert_eq!(bits & all, bits);
                assert!(bits.count_ones() as usize <= bound);
                assert!(!wins(bits), "{self:?} {rows:?} {bits:b}");
            }
        }
        result
    }
}

#[test]
fn the_first_site_must_leave_time_to_act() {
    let sites = [(1, 1), (2, 1)];
    let trip = Trip {
        sites: &sites,
        head: Some(3),
        terminal_motion: true,
        budget: 3,
        reads: 1,
    };
    let rows = [(0, 3..=3), (3, 2..=2)];
    let price = |rows: &[Row], first| {
        line_price(
            rows,
            trip.sites,
            trip.head,
            trip.reads,
            true,
            all_rows(rows),
            first,
        )
    };
    assert_eq!(
        sites.map(|site| price(&rows, Some(site))),
        [Some(5), Some(3)]
    );
    assert_eq!(price(&rows[1..], None), Some(1)); // paying to stop wins
    assert_eq!(price(&rows[..1], Some(sites[1])), Some(3)); // forced reply still pays
    assert_eq!(price(&[], None), Some(0));
    let policy = trip.check(&rows, 4).unwrap();
    assert!(matches!(policy, Policy::Ask(2, _)));
    assert_eq!(rows.each_ref().map(|r| trip.replay(&policy, r)), [3, 2]);
    let mixed = Trip {
        sites: &[(1, 0), (2, 1)],
        ..trip
    };
    let policy = mixed.check(&rows, 4).unwrap();
    assert_eq!(rows.each_ref().map(|r| mixed.replay(&policy, r)), [3, 2]);
    let far = Trip {
        sites: &[(1, 1)],
        ..trip
    };
    assert_eq!(far.check(&rows, 4).unwrap_err(), 3);
    assert_eq!(Trip { budget: 2, ..trip }.check(&rows, 4).unwrap_err(), 3);
    assert!(matches!(trip.check(&rows[..1], 4), Ok(Policy::Act(3))));
}

#[test]
fn sparse_sites_and_ties_keep_the_same_rights_on_a_witness() {
    let intervals = [0..=0, 0..=2, 1..=3, 3..=3];
    for keys in [[0, 1, 2, 3], [0, 1, 1, 3]] {
        for mut code in 0..intervals.len().pow(4) {
            let rows = keys.map(|key| {
                let interval = intervals[code % intervals.len()].clone();
                code /= intervals.len();
                (key, interval)
            });
            for sites in [&[][..], &[1, 3], &[1, 2, 3]] {
                for (head, toll) in [(0, 0), (2, 1)] {
                    let sites: Vec<_> = sites.iter().map(|&g| (g, toll)).collect();
                    for budget in 0..=6 {
                        let trip = Trip {
                            sites: &sites,
                            head: Some(head),
                            terminal_motion: true,
                            budget,
                            reads: 2,
                        };
                        let _ = trip.check(&rows, 8);
                    }
                }
            }
        }
    }
}

#[test]
fn every_member_of_twice_the_leaf_count_can_be_necessary() {
    for reads in 0..=3 {
        let k = 1 << reads;
        let mut rows = Vec::new();
        for i in 1..=k {
            rows.push((2 * i - 2, i - 1..=i));
            rows.push((2 * i - 1, i + 1..=i + 2));
        }
        let sites: Vec<_> = (1..2 * k).map(|g| (g, 1)).collect();
        let trip = Trip {
            sites: &sites,
            head: Some(0),
            terminal_motion: true,
            budget: (reads as u32 + 1) * (2 * k as u32 + 3),
            reads,
        };
        assert_eq!(trip.check(&rows, 2 << reads).unwrap_err(), all_rows(&rows));
        for i in 0..rows.len() {
            let omitted = rows.remove(i);
            trip.check(&rows, 2 << reads).unwrap();
            rows.insert(i, omitted);
        }
    }
}
