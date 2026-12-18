//! Ordered probes and terminal motion on a small integer line.

#[derive(Clone, Copy, Debug)]
struct Row {
    key: i32,
    lo: i32,
    hi: i32,
}

#[derive(Debug)]
enum Policy {
    Act(i32),
    Ask(i32, Box<[Policy; 2]>), // key < site, key >= site
}

#[derive(Clone, Copy, Debug)]
struct Trip<'a> {
    sites: &'a [i32],
    toll: i32,
    head: i32,
    budget: i32,
    reads: u32,
}

impl Trip<'_> {
    // Both rows and sites are ordered. Witness bits index this slice, not keys:
    // duplicate keys may require different terminal positions.
    fn solve(self, rows: &[Row]) -> Result<Policy, u64> {
        if rows.is_empty() {
            return Ok(Policy::Act(self.head));
        }
        let i = (0..rows.len()).max_by_key(|&i| rows[i].lo).unwrap();
        let j = (0..rows.len()).min_by_key(|&j| rows[j].hi).unwrap();
        let (lo, hi) = (rows[i].lo, rows[j].hi);
        if lo > self.head + self.budget {
            return Err(1 << i);
        }
        if hi < self.head - self.budget {
            return Err(1 << j);
        }
        if lo <= hi {
            return Ok(Policy::Act(self.head.clamp(lo, hi)));
        }
        let pair = (1 << i) | (1 << j);
        if self.reads == 0 {
            return Err(pair);
        }

        // The extreme pair also excludes every individually unaffordable
        // site. Within the affordable interval replace it by the last failed
        // right branch: that witness excludes all smaller sites, even outside.
        let mut lower = pair;
        for &g in self.sites {
            let budget = self.budget - (self.head - g).abs() - self.toll;
            if budget < 0 || g + budget < lo || g - budget > hi {
                continue;
            }
            let child = Self {
                head: g,
                budget,
                reads: self.reads - 1,
                ..self
            };
            let n = rows.partition_point(|r| r.key < g);
            let left = match child.solve(&rows[..n]) {
                Ok(policy) => policy,
                // This one rules out g and every larger first site.
                Err(upper) => return Err(lower | upper),
            };
            match child.solve(&rows[n..]) {
                Ok(right) => return Ok(Policy::Ask(g, Box::new([left, right]))),
                Err(bits) => lower = bits << n,
            }
        }
        Err(lower | pair)
    }

    // Referee: try terminal positions literally, then every affordable site,
    // including uninformative cuts. Never shrink the menu with the support.
    fn possible(self, rows: &[Row], mask: u64) -> bool {
        let active = || {
            rows.iter()
                .enumerate()
                .filter(|(i, _)| mask & (1 << i) != 0)
        };
        if (self.head - self.budget..=self.head + self.budget)
            .any(|x| active().all(|(_, row)| (row.lo..=row.hi).contains(&x)))
        {
            return true;
        }
        if self.reads == 0 {
            return false;
        }
        self.sites.iter().any(|&site| {
            let mut next = self;
            next.budget -= self.toll + self.head.abs_diff(site) as i32;
            if next.budget < 0 {
                return false;
            }
            next.reads -= 1;
            next.head = site;
            let mut replies = [0; 2];
            for (i, row) in active() {
                replies[usize::from(row.key >= site)] |= 1 << i;
            }
            replies.into_iter().all(|bits| next.possible(rows, bits))
        })
    }

    fn replay(self, mut policy: &Policy, row: Row) -> i32 {
        let mut head = self.head;
        let mut cost = 0;
        let mut probes = 0;
        loop {
            match policy {
                Policy::Act(x) => {
                    assert!((row.lo..=row.hi).contains(x));
                    cost += (head - x).abs();
                    assert!(cost <= self.budget);
                    return cost;
                }
                Policy::Ask(g, branches) => {
                    assert!(self.sites.contains(g));
                    probes += 1;
                    assert!(probes <= self.reads);
                    cost += (head - g).abs() + self.toll;
                    head = *g;
                    policy = &branches[usize::from(row.key >= head)];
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
                for &row in rows {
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
        sites: &[1, 2],
        toll: 1,
        head: 3,
        budget: 3,
        reads: 1,
    };
    let rows = [
        Row {
            key: 0,
            lo: 3,
            hi: 3,
        },
        Row {
            key: 3,
            lo: 2,
            hi: 2,
        },
    ];
    let policy = trip.check(&rows).unwrap();
    assert!(matches!(policy, Policy::Ask(2, _)));
    assert_eq!(rows.map(|r| trip.replay(&policy, r)), [3, 2]);
    let far = Trip {
        sites: &[1],
        ..trip
    };
    assert_eq!(far.check(&rows).unwrap_err(), 3);
    assert_eq!(Trip { budget: 2, ..trip }.check(&rows).unwrap_err(), 3);
    assert!(matches!(trip.check(&rows[..1]), Ok(Policy::Act(3))));
}

#[test]
fn sparse_sites_and_ties_keep_the_same_rights_on_a_witness() {
    let intervals = [(0, 0), (0, 2), (1, 3), (3, 3)];
    for keys in [[0, 1, 2, 3], [0, 1, 1, 3]] {
        for mut code in 0..intervals.len().pow(4) {
            let rows = keys.map(|key| {
                let (lo, hi) = intervals[code % intervals.len()];
                code /= intervals.len();
                Row { key, lo, hi }
            });
            for sites in [&[][..], &[1, 3], &[1, 2, 3]] {
                for (head, toll) in [(0, 0), (2, 1)] {
                    for budget in 0..=6 {
                        let trip = Trip {
                            sites,
                            toll,
                            head,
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
            rows.push(Row {
                key: 2 * i - 2,
                lo: i - 1,
                hi: i,
            });
            rows.push(Row {
                key: 2 * i - 1,
                lo: i + 1,
                hi: i + 2,
            });
        }
        let sites: Vec<_> = (1..2 * k).collect();
        let trip = Trip {
            sites: &sites,
            toll: 1,
            head: 0,
            budget: (reads as i32 + 1) * (2 * k + 3),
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
