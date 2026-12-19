//! One truthful comparison with Euclidean travel to the terminal action.

type Support = u64;

#[derive(Clone, Copy)]
struct Trip {
    sites: u32,
    slope: i64,
    toll: i64,
}

impl Trip {
    fn full(self) -> Support {
        (1 << (self.sites + 2)) - 1
    }

    fn sides(site: u32, live: Support) -> [Support; 2] {
        let below = (1 << site) - 1;
        [live & below, live & !below]
    }

    // Independent oracle for this family's regions. The closest point in the
    // oblique halfplane is a projection. If y >= 1 is required, the closest
    // point is on y = 1: increasing y only pushes the allowed x farther left.
    // Keep both distances squared, with cross multiplication for projection.
    fn reaches(self, live: Support, head: i64, radius: i64) -> bool {
        assert!(radius >= 0);
        let above = 1 << (self.sites + 1);
        let needs_height = live & above != 0;
        if live & 1 != 0 {
            return !needs_height && head.abs() <= radius;
        }
        let oblique = live & !above;
        let cap = (oblique != 0).then(|| 2 * i64::from(oblique.trailing_zeros()) - 1);
        if needs_height {
            let height = 1_i64;
            let dx = cap.map_or(0, |c| (head + self.slope * height - c).max(0));
            dx.pow(2) + height.pow(2) <= radius.pow(2)
        } else {
            let excess = cap.map_or(0, |c| (head - c).max(0));
            excess.pow(2) <= radius.pow(2) * (1 + self.slope.pow(2))
        }
    }

    fn after_cut(self, live: Support, site: u32, budget: i64) -> bool {
        let head = i64::from(site);
        self.reaches(live, head, budget - head - self.toll)
    }

    // Try every fixed site and both replies literally, even forced replies.
    // Turning off the terminal charge leaves every nonempty convex region
    // usable, including an unbounded one outside the travel disk.
    fn wins(self, live: Support, budget: i64, terminal_charge: bool) -> bool {
        let feasible_without_motion = |branch| branch & 1 == 0 || branch >> (self.sites + 1) == 0;
        if (terminal_charge && self.reaches(live, 0, budget))
            || (!terminal_charge && feasible_without_motion(live))
        {
            return true;
        }
        (1..=self.sites)
            .filter(|&site| i64::from(site) + self.toll <= budget)
            .any(|site| {
                Self::sides(site, live).into_iter().all(|branch| {
                    if terminal_charge {
                        self.after_cut(branch, site, budget)
                    } else {
                        feasible_without_motion(branch)
                    }
                })
            })
    }

    fn slim(mut live: Support, fails: impl Fn(Support) -> bool) -> Support {
        assert!(fails(live));
        for rank in 0..Support::BITS {
            let keep = live & !(1 << rank);
            if live != keep && fails(keep) {
                live = keep;
            }
        }
        assert!(live.count_ones() <= 3);
        live
    }

    // Integral fixture form of the proof: enlarge by twice the bucket width.
    fn witness(self, budget: i64, width: u32) -> Support {
        let live = self.full();
        let enlarged = budget + 2 * i64::from(width);
        assert!(!self.wins(live, enlarged, true));
        let mut witness = Self::slim(live, |subset| !self.reaches(subset, 0, budget));
        let affordable = (budget - self.toll).clamp(0, i64::from(self.sites));
        let last = u32::try_from(affordable).unwrap();
        for start in (1..=last).step_by(width as usize) {
            let end = (start + width - 1).min(last);
            let first_bad_low =
                (start..=end).find(|&g| !self.after_cut(Self::sides(g, live)[0], g, enlarged));
            if let Some(g) = first_bad_low {
                witness |= Self::slim(Self::sides(g, live)[0], |sub| {
                    !self.after_cut(sub, g, enlarged)
                });
            }
            let right = first_bad_low.map_or(end, |g| g - 1);
            if right >= start {
                witness |= Self::slim(Self::sides(right, live)[1], |sub| {
                    !self.after_cut(sub, right, enlarged)
                });
            }
        }
        witness
    }
}

#[test]
fn planar_trip_obstruction_is_deletion_minimal_even_with_slack() {
    for sites in 1..=24 {
        let travel = 4 * i64::from(sites) + 4;
        for toll in [0, 3] {
            let trip = Trip {
                sites,
                slope: travel,
                toll,
            };
            let live = trip.full();
            let budget = travel + toll;
            assert!(!trip.wins(live, budget, true));
            assert!(!trip.wins(live, budget + 1, true));
            assert!(trip.wins(live, budget, false));
            for rank in 0..=sites + 1 {
                assert!(
                    trip.wins(live & !(1 << rank), budget, true),
                    "rank {rank}/{sites}"
                );
            }
        }
    }
}

#[test]
fn planar_trip_terminal_distance_includes_deadline_equality() {
    let trip = Trip {
        sites: 1,
        slope: 8,
        toll: 3,
    };
    // Only rank 0 and the height constraint remain. Each final leg is one
    // unit from site 1, so moving there and acting costs exactly toll + 2.
    let live = trip.full() & !(1 << 1);
    assert!(trip.wins(live, trip.toll + 2, true));
    assert!(!trip.wins(live, trip.toll + 1, true));
}

#[test]
fn planar_trip_slack_subset_still_fails_with_the_full_menu() {
    let trip = Trip {
        sites: 24,
        slope: 100,
        toll: 0,
    };
    let budget = trip.slope / 4;
    let width = 5;
    let witness = trip.witness(budget, width);
    assert!(witness.count_ones() < trip.full().count_ones());
    assert!(!trip.wins(witness, budget, true));
    assert!(trip.wins(witness, budget, false));
}
