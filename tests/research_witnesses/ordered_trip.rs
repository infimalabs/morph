//! Ordered tails with either free actions or terminal motion on a line.

use std::collections::BTreeMap;
use std::ops::RangeInclusive;

pub(super) type Row = (i32, RangeInclusive<i32>);
pub(super) type Site = (i32, u32);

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

    // Referee: try terminal positions literally, then every affordable site,
    // including uninformative cuts. Never shrink the menu with the support.
    fn possible(self, rows: &[Row], mask: u64) -> bool {
        let active = || {
            rows.iter()
                .enumerate()
                .filter(|(i, _)| mask & (1 << i) != 0)
        };
        let head = self.head.unwrap();
        let budget = self.budget as i32;
        if (head - budget..=head + budget).any(|x| active().all(|(_, row)| row.1.contains(&x))) {
            return true;
        }
        if self.reads == 0 {
            return false;
        }
        self.sites.iter().any(|&(site, fee)| {
            let mut next = self;
            let cost = fee + head.abs_diff(site);
            if cost > self.budget {
                return false;
            }
            next.budget -= cost;
            next.reads -= 1;
            next.head = Some(site);
            let mut replies = [0; 2];
            for (i, row) in active() {
                replies[usize::from(row.0 >= site)] |= 1 << i;
            }
            replies.into_iter().all(|bits| next.possible(rows, bits))
        })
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

    fn check(self, rows: &[Row]) -> Result<Policy, u64> {
        let all = (1_u64 << rows.len()) - 1;
        let result = self.solve(rows);
        assert_eq!(
            result.is_ok(),
            self.possible(rows, all),
            "{self:?} {rows:?}"
        );
        match &result {
            Ok(policy) => {
                for row in rows {
                    self.replay(policy, row);
                }
            }
            Err(bits) => {
                let bits = *bits;
                assert_eq!(bits & all, bits);
                assert!(bits.count_ones() <= 2 << self.reads);
                assert!(!self.possible(rows, bits), "{self:?} {rows:?} {bits:b}");
            }
        }
        result
    }
}

#[test]
fn the_first_site_must_leave_time_to_act() {
    let trip = Trip {
        sites: &[(1, 1), (2, 1)],
        head: Some(3),
        terminal_motion: true,
        budget: 3,
        reads: 1,
    };
    let rows = [(0, 3..=3), (3, 2..=2)];
    let policy = trip.check(&rows).unwrap();
    assert!(matches!(policy, Policy::Ask(2, _)));
    assert_eq!(rows.each_ref().map(|r| trip.replay(&policy, r)), [3, 2]);
    let mixed = Trip {
        sites: &[(1, 0), (2, 1)],
        ..trip
    };
    let policy = mixed.check(&rows).unwrap();
    assert_eq!(rows.each_ref().map(|r| mixed.replay(&policy, r)), [3, 2]);
    let far = Trip {
        sites: &[(1, 1)],
        ..trip
    };
    assert_eq!(far.check(&rows).unwrap_err(), 3);
    assert_eq!(Trip { budget: 2, ..trip }.check(&rows).unwrap_err(), 3);
    assert!(matches!(trip.check(&rows[..1]), Ok(Policy::Act(3))));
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
                        let _ = trip.check(&rows);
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
        assert_eq!(trip.check(&rows).unwrap_err(), (1 << rows.len()) - 1);
        for i in 0..rows.len() {
            let omitted = rows.remove(i);
            trip.check(&rows).unwrap();
            rows.insert(i, omitted);
        }
    }
}
