//! One decision on interchangeable units. Entitlement and tolerance use the same grid.
#[cfg(feature = "experimental-grants")]
use morph::experimental::grants::{Error, Group, Owner, Queue, repair};

fn minimum_moves<const N: usize>(
    assigned: [i32; N],
    locked: [i32; N],
    new: i32,
    earned: [i32; N],
    tolerance: i32,
    grid: i32,
) -> Option<i32> {
    let total = assigned.iter().sum::<i32>() + new;
    let (mut lower_sum, mut upper_sum, mut excess, mut deficit) = (0, 0, 0, 0);
    for i in 0..N {
        let lower = locked[i].max(-(tolerance - earned[i]).div_euclid(grid));
        let upper = (earned[i] + tolerance).div_euclid(grid);
        if lower > upper {
            return None;
        }
        lower_sum += lower;
        upper_sum += upper;
        excess += (assigned[i] - upper).max(0);
        deficit += (lower - assigned[i]).max(0);
    }
    (lower_sum <= total && total <= upper_sum).then_some(excess.max(deficit - new))
}

#[test]
fn same_number_of_locks_different_owners() {
    let earned = [3, 7, 13, 13]; // Twelfths after equal shares on supports of sizes 4, 3, 2.
    let repair = |assigned, locked| minimum_moves(assigned, locked, 0, earned, 9, 12);
    let assigned = [1, 1, 1, 0];
    assert_eq!(repair(assigned, [0; 4]), Some(1));
    assert_eq!(repair([0, 1, 1, 1], [0; 4]), Some(0));
    assert_eq!(repair(assigned, [1, 0, 1, 0]), Some(1));
    assert_eq!(repair([1, 0, 1, 1], [1, 0, 1, 0]), Some(0));
    assert_eq!(repair(assigned, [1, 1, 0, 0]), None);
    assert_eq!(repair(assigned, assigned), None);
    // The fourth unit goes straight to D. Even with every old unit locked, none must move.
    assert_eq!(
        minimum_moves(assigned, assigned, 1, [12; 4], 0, 12),
        Some(0)
    );
}

// Assign three distinct units to three owners. For old units, a bit names a locked unit;
// new units have no former owner. Count label changes, not rounded interval distances.
#[test]
fn enumerate_legal_transfers() {
    let placements: [[usize; 3]; 27] = std::array::from_fn(|i| [i % 3, i / 3 % 3, i / 9]);
    for old in 0..=3 {
        for before in &placements[..3usize.pow(old as u32)] {
            for mask in 0..1 << old {
                let mut assigned = [0; 3];
                let mut locked = [0; 3];
                for (i, &owner) in before[..old].iter().enumerate() {
                    assigned[owner] += 1;
                    locked[owner] += (mask >> i) & 1;
                }
                let options: Vec<_> = placements
                    .iter()
                    .filter_map(|after| {
                        let mut count = [0; 3];
                        let mut moves = 0;
                        for (i, &owner) in after.iter().enumerate() {
                            count[owner] += 1;
                            if i < old && owner != before[i] {
                                if mask & (1 << i) != 0 {
                                    return None;
                                }
                                moves += 1;
                            }
                        }
                        Some((count, moves))
                    })
                    .collect();
                for a in 0..=12 {
                    for b in 0..=12 - a {
                        let earned = [a, b, 12 - a - b];
                        for tolerance in 0..=4 {
                            let best = options
                                .iter()
                                .filter_map(|(count, moves)| {
                                    (0..3)
                                        .all(|i| i32::abs(4 * count[i] - earned[i]) <= tolerance)
                                        .then_some(*moves)
                                })
                                .min();
                            assert_eq!(
                                minimum_moves(
                                    assigned,
                                    locked,
                                    3 - old as i32,
                                    earned,
                                    tolerance,
                                    4
                                ),
                                best,
                                "assigned={assigned:?}, locked={locked:?}, earned={earned:?}, e={tolerance}/4"
                            );
                            #[cfg(feature = "experimental-grants")]
                            {
                                let owners = std::array::from_fn::<_, 3, _>(|i| Owner {
                                    assigned: assigned[i] as u64,
                                    locked: locked[i] as u64,
                                    min: (earned[i] - tolerance + 3).div_euclid(4).max(0) as u64,
                                    max: ((earned[i] + tolerance) / 4) as u64,
                                });
                                let mut out = [u64::MAX; 3];
                                let best = best.map(|moves| moves as u64);
                                match best {
                                    Some(moves) => {
                                        assert_eq!(
                                            repair(&owners, 3, moves, Some(&mut out)),
                                            Ok(moves)
                                        );
                                        assert!(options.iter().any(|&(count, m)| {
                                            count.map(|n| n as u64) == out && m as u64 == moves
                                        }));
                                        assert!(out.iter().enumerate().all(|(i, &count)| {
                                            (4 * count as i32 - earned[i]).abs() <= tolerance
                                        }));
                                    }
                                    None => {
                                        assert_eq!(
                                            repair(&owners, 3, 3, Some(&mut out)),
                                            Err(Error::Infeasible)
                                        );
                                        assert_eq!(out, [u64::MAX; 3]);
                                    }
                                }
                                check_queues(owners, earned, tolerance, best, out);
                            }
                        }
                    }
                }
            }
        }
    }
}

#[cfg(feature = "experimental-grants")]
fn check_queues(
    owners: [Owner; 3],
    earned: [i32; 3],
    tolerance: i32,
    best: Option<u64>,
    out: [u64; 3],
) {
    let queues = [0, 1, 2].map(|i| Queue {
        movable: owners[i].assigned - owners[i].locked,
        owed: i64::from(earned[i]) - 4 * owners[i].assigned as i64,
    });
    let bounds = queues.map(|q| q.within(4, tolerance as u64));
    let [Some(a), Some(b), Some(c)] = bounds else {
        assert_eq!(best, None);
        return;
    };
    let supply = 3 - owners.iter().map(|o| o.locked).sum::<u64>();
    let mut plan = [0; 3];
    assert_eq!(
        repair(&[a, b, c], supply, 3, Some(&mut plan)),
        best.ok_or(Error::Infeasible)
    );
    if best.is_some() {
        for i in 0..3 {
            assert_eq!(plan[i] + owners[i].locked, out[i]);
            let next = queues[i].reassigned(4, plan[i]).unwrap();
            assert_eq!(next.owed, earned[i] as i64 - 4 * out[i] as i64);
        }
    }
}

#[cfg(feature = "experimental-grants")]
#[test]
fn queue_bounds_use_signed_ticks_even_at_the_word_limits() {
    let top = i64::MAX as u64;
    let full = Queue {
        movable: u64::MAX,
        owed: i64::MAX,
    };
    let bounds = full.within(top, top).unwrap();
    assert_eq!((bounds.min, bounds.max), (u64::MAX, u64::MAX));
    assert_eq!(full.within(top, top - 1), None);
    assert_eq!(full.reassigned(top, 0), None);
    assert_eq!(full.reassigned(top, u64::MAX), Some(full));

    let ahead = Queue {
        movable: 1,
        owed: i64::MIN,
    };
    assert_eq!(ahead.within(top, 0), None); // Still one tick ahead at zero.
    let empty = ahead.within(top, 1).unwrap();
    assert_eq!((empty.min, empty.max), (0, 0));
    assert_eq!(ahead.reassigned(top, 0).unwrap().owed, -1);
    assert_eq!(ahead.reassigned(1, 2), None);
    assert_eq!(ahead.within(1, top + 1), None);
    for unit in [0, top + 1] {
        assert_eq!(ahead.within(unit, 1), None);
        assert_eq!(ahead.reassigned(unit, 0), None);
    }
}

#[cfg(feature = "experimental-grants")]
#[test]
fn retiring_supply_matches_named_unit_enumeration() {
    let before = [0, 0, 1];
    for mask in 0..8 {
        let options: Vec<_> = (0..64)
            .filter_map(|word| {
                let mut placed = [0; 3];
                let mut moves = 0;
                for (i, &original) in before.iter().enumerate() {
                    let destination = (word >> (2 * i)) & 3;
                    if mask & (1 << i) != 0 && destination != original {
                        return None;
                    }
                    if destination < placed.len() {
                        placed[destination] += 1;
                        moves += u64::from(destination != original);
                    }
                }
                Some((placed, moves))
            })
            .collect();
        for total in 0..3 {
            for a in 0..=total {
                for b in 0..=total - a {
                    let final_counts = [a, b, total - a - b];
                    let owners = std::array::from_fn::<_, 3, _>(|i| Owner {
                        assigned: before.iter().filter(|&&owner| owner == i).count() as u64,
                        locked: before
                            .iter()
                            .enumerate()
                            .filter(|&(j, &owner)| owner == i && mask & (1 << j) != 0)
                            .count() as u64,
                        min: final_counts[i],
                        max: final_counts[i],
                    });
                    let best = options
                        .iter()
                        .filter(|(p, _)| *p == final_counts)
                        .map(|&(_, m)| m)
                        .min();
                    let mut output = [u64::MAX; 3];
                    assert_eq!(
                        repair(&owners, total, u64::MAX, Some(&mut output)),
                        best.ok_or(Error::Infeasible),
                    );
                    assert_eq!(
                        output,
                        if best.is_some() {
                            final_counts
                        } else {
                            [u64::MAX; 3]
                        }
                    );
                }
            }
        }
    }
}

#[cfg(feature = "experimental-grants")]
#[test]
fn repair_bounds_and_budget_fail_without_touching_the_output() {
    let m = u64::MAX;
    let source = Owner {
        assigned: m,
        locked: 0,
        min: 0,
        max: m,
    };
    let sink = Owner {
        assigned: 0,
        locked: 0,
        min: 0,
        max: m,
    };
    let full = Owner { min: m, ..sink };
    let old = Group::of(&[source]).unwrap();
    let new = Group::of(&[full]).unwrap();
    assert_eq!(old.join(new).unwrap().minimum(m), Ok(m));
    assert!(matches!(old.join(old), Err(Error::TotalOverflow)));
    assert!(matches!(new.join(new), Err(Error::Infeasible)));
    assert_eq!(old.split(old, m), Err(Error::TotalOverflow));
    assert_eq!(new.split(new, m), Err(Error::Infeasible));
    let wide = old.join(new).unwrap();
    let empty = Group::of(&[sink]).unwrap();
    assert_eq!(empty.split(wide, m), Ok((0, m)));
    assert_eq!(wide.split(empty, m - 1), Err(Error::Infeasible));
    assert_eq!(empty.split(empty, m), Ok((m, 0)));
    let path = wide.path();
    let (a, b) = path.split(old, new).unwrap();
    assert_eq!((a.target(m), b.target(m)), (Some(0), Some(m)));
    assert_eq!(b.target(m - 1), None);
    assert_eq!(b.rank(m), None);
    assert_eq!(old.path().rank(m - 1), Some(m - 1));
    assert_eq!(old.path().rank(m), None);
    assert!(old.path().split(empty, empty).is_none());
    let mut out = [77, 88];
    assert_eq!(
        repair(&[source, full], m, m - 1, Some(&mut out)),
        Err(Error::BudgetExceeded { minimum: m })
    );
    assert_eq!(
        repair(&[source, full], m, m, Some(&mut out[..1])),
        Err(Error::OutputLength)
    );
    assert_eq!(
        repair(&[source, Owner { locked: 1, ..sink }], m, m, Some(&mut out)),
        Err(Error::InvalidLock { owner: 1 })
    );
    assert_eq!(
        repair(
            &[
                source,
                Owner {
                    assigned: 1,
                    ..sink
                }
            ],
            m,
            m,
            Some(&mut out)
        ),
        Err(Error::TotalOverflow)
    );
    assert_eq!(
        repair(&[Owner { min: m, ..source }, full], m, m, Some(&mut out)),
        Err(Error::Infeasible)
    );
    assert_eq!(
        repair(
            &[
                Owner {
                    locked: m,
                    ..source
                },
                full
            ],
            m,
            m,
            Some(&mut out)
        ),
        Err(Error::Infeasible)
    );
    assert_eq!(
        repair(
            &[Owner { max: 0, ..source }, Owner { max: 0, ..sink }],
            1,
            m,
            Some(&mut out)
        ),
        Err(Error::Infeasible)
    );
    assert_eq!(out, [77, 88]);
    assert_eq!(repair(&[source, full], m, m, None), Ok(m));
    assert_eq!(repair(&[source, full], m, m, Some(&mut out)), Ok(m));
    assert_eq!(out, [0, m]);
    assert_eq!(repair(&[], 0, 0, Some(&mut [])), Ok(0));
    assert_eq!(repair(&[], 1, 0, None), Err(Error::Infeasible));
}

#[cfg(feature = "experimental-grants")]
#[test]
fn the_same_total_can_hide_a_transfer_between_groups() {
    let owner = |assigned| Owner {
        assigned,
        locked: 0,
        min: 0,
        max: 1,
    };
    let a = Group::of(&[owner(1)]).unwrap();
    let b = Group::of(&[owner(0)]).unwrap();
    let stay = a.join(b).unwrap().restrict(1, 1).unwrap();
    assert_eq!(stay.minimum(1), Ok(0));
    let give = a.restrict(0, 0).unwrap();
    let take = b.restrict(1, 1).unwrap();
    assert_eq!(give.minimum(0), Ok(0));
    assert_eq!(take.minimum(1), Ok(0));
    assert_eq!(give.join(take).unwrap().minimum(1), Ok(1));
    // Swap the initial owners: no whole-group quote changes, but requiring
    // the second owner to have the unit is now free.
    let swapped = b.restrict(0, 0).unwrap().join(a.restrict(1, 1).unwrap());
    assert_eq!(swapped.unwrap().minimum(1), Ok(0));
    assert!(matches!(stay.restrict(2, 3), Err(Error::Infeasible)));
}

#[cfg(feature = "experimental-grants")]
#[test]
fn splitting_contiguous_teams_preserves_the_flat_tie_break() {
    let owner = |assigned| Owner {
        assigned,
        locked: 0,
        min: 0,
        max: 2,
    };
    for counts in [[0, 0, 0], [1, 2, 1], [2, 2, 2]] {
        let owners = counts.map(owner);
        let [a, b, c] = owners.map(|o| Group::of(&[o]).unwrap());
        let ab = a.join(b).unwrap();
        let bc = b.join(c).unwrap();
        for total in 0..=6 {
            let mut flat = [0; 3];
            repair(&owners, total, u64::MAX, Some(&mut flat)).unwrap();
            let (pair, z) = ab.split(c, total).unwrap();
            let (x, y) = a.split(b, pair).unwrap();
            assert_eq!([x, y, z], flat);
            let (x, pair) = a.split(bc, total).unwrap();
            let (y, z) = b.split(c, pair).unwrap();
            assert_eq!([x, y, z], flat);
        }
    }
    // Same leaves and price, but A,C before B sends the third unit to C.
    let owners = [owner(0); 3];
    let [a, b, c] = owners.map(|o| Group::of(&[o]).unwrap());
    let mut flat = [0; 3];
    assert_eq!(repair(&owners, 3, 0, Some(&mut flat)), Ok(0));
    assert_eq!(flat, [2, 1, 0]);
    let (ac, y) = a.join(c).unwrap().split(b, 3).unwrap();
    let (x, z) = a.split(c, ac).unwrap();
    assert_eq!([x, y, z], [2, 0, 1]);
}

#[cfg(feature = "experimental-grants")]
#[test]
fn nested_limits_match_every_leaf_allocation() {
    // Each of A, B and C can end with 0..=2 units. Lock one of A's if present.
    let triples = || (0..27_u64).map(|i| [i % 3, i / 3 % 3, i / 9]);
    for old in triples() {
        let lock = old[0].min(1);
        let owners = [0, 1, 2].map(|i| Owner {
            assigned: old[i],
            locked: if i == 0 { lock } else { 0 },
            min: 0,
            max: 2,
        });
        let pair = Group::of(&owners[..2]).unwrap();
        let c = Group::of(&owners[2..]).unwrap();
        for lo in 0..=4 {
            for hi in lo..=4 {
                let team = pair.restrict(lo, hi);
                let group = team
                    .and_then(|ab| ab.join(c))
                    .and_then(|abc| abc.restrict(1, 5));
                let mut costs = [[None; 5]; 7];
                for next in triples() {
                    let ab = next[0] + next[1];
                    let total = ab + next[2];
                    if next[0] < lock || !(lo..=hi).contains(&ab) {
                        continue;
                    }
                    let departures = (0..3).map(|i| old[i].saturating_sub(next[i])).sum::<u64>();
                    let arrivals = (0..3).map(|i| next[i].saturating_sub(old[i])).sum::<u64>();
                    let cost = departures.min(arrivals);
                    let slot = &mut costs[total as usize][ab as usize];
                    *slot = Some(cost.min(slot.unwrap_or(cost)));
                }
                for (total, row) in costs.into_iter().enumerate() {
                    let total = total as u64;
                    let best = row.into_iter().flatten().min();
                    let first = team.and_then(|ab| ab.split(c, total));
                    let last = team.and_then(|ab| c.split(ab, total));
                    if let Some(price) = best {
                        let (x, y) = first.unwrap();
                        let (v, u) = last.unwrap();
                        assert_eq!((x + y, u + v), (total, total));
                        let optimal = x.min(u)..=x.max(u);
                        for (ab, cost) in row.into_iter().enumerate() {
                            assert_eq!(optimal.contains(&(ab as u64)), cost == Some(price));
                        }
                    } else {
                        assert_eq!(first, Err(Error::Infeasible));
                        assert_eq!(last, Err(Error::Infeasible));
                    }
                    let allowed = best.filter(|_| (1..=5).contains(&total));
                    assert_eq!(
                        group.and_then(|g| g.minimum(total)),
                        allowed.ok_or(Error::Infeasible),
                        "{old:?} A+B in {lo}..={hi}, total {total}"
                    );
                }
            }
        }
    }
}

#[cfg(feature = "experimental-grants")]
#[test]
fn a_leaf_keeps_both_addresses_until_the_root_runs_out_of_words() {
    // A full binary tree: one old unit and room for one more per owner.
    let leaf = Group::of(&[Owner {
        assigned: 1,
        locked: 0,
        min: 0,
        max: 2,
    }])
    .unwrap();
    let mut levels = [leaf; 64];
    for depth in 1..64 {
        let child = levels[depth - 1];
        levels[depth] = child.join(child).unwrap();
    }
    let mut path = levels[63].path();
    for &child in levels[1..63].iter().rev() {
        path = path.split(child, child).unwrap().1;
    }
    let (a, b) = path.split(leaf, leaf).unwrap();
    // Reverse order to keep; forward order to add. The final step
    // would require a supply of 2^64, so the last leaf never gets two.
    let m = u64::MAX;
    assert_eq!((b.rank(0), a.rank(0)), (Some(0), Some(1)));
    assert_eq!((a.rank(1), b.rank(1)), (Some(m - 1), None));
    assert_eq!((a.target(m), b.target(m)), (Some(2), Some(1)));
}

#[cfg(feature = "experimental-grants")]
#[test]
fn one_changed_quota_trades_at_most_one_unit_across_the_tree() {
    // Compare two runs per leaf against replanning every supply from scratch.
    for code in 0..81 {
        let [a, b, c, d] = [1, 3, 9, 27].map(|place| {
            Group::of(&[Owner {
                assigned: code / place % 3,
                locked: 0,
                min: 0,
                max: 2,
            }])
            .unwrap()
        });
        let plans = |lo, hi| {
            let ab = a.join(b).unwrap().restrict(lo, hi).unwrap();
            let abc = ab.join(c).unwrap().restrict(2, 4).unwrap();
            let root = d.join(abc).unwrap().restrict(2, 6).unwrap();
            let (pd, parent) = root.path().split(d, abc).unwrap();
            let (pair, pc) = parent.split(ab, c).unwrap();
            let (pa, pb) = pair.split(a, b).unwrap();
            let paths = [pa, pb, pc, pd];
            let rows = std::array::from_fn::<_, 9, _>(|n| {
                let n = n as u64;
                let plan = root.minimum(n).ok().map(|_| {
                    let (w, xyz) = d.split(abc, n).unwrap();
                    let (xy, z) = ab.split(c, xyz).unwrap();
                    let (x, y) = a.split(b, xy).unwrap();
                    [x, y, z, w]
                });
                for (i, path) in paths.iter().enumerate() {
                    assert_eq!(path.target(n), plan.map(|p| p[i]));
                }
                plan
            });
            for (i, path) in paths.iter().enumerate() {
                for x in 0..=2 {
                    let step = rows.windows(2).position(
                        |pair| matches!(pair, [Some(p), Some(q)] if p[i] == x && q[i] == x + 1),
                    );
                    assert_eq!(path.rank(x), step.map(|n| n as u64));
                }
            }
            rows
        };
        for (before, after) in [(plans(1, 3), plans(2, 3)), (plans(1, 2), plans(1, 3))] {
            for (p, q) in before.into_iter().zip(after) {
                if let (Some(p), Some(q)) = (p, q) {
                    let distance = (0..4).map(|i| q[i].abs_diff(p[i])).sum::<u64>();
                    assert!(distance == 0 || distance == 2);
                    assert!(q[0] >= p[0] && q[1] >= p[1] && q[2] <= p[2] && q[3] <= p[3]);
                }
            }
        }
        if code == 0 {
            assert_eq!(plans(0, 4)[4], Some([2, 0, 0, 2]));
            assert_eq!(plans(2, 4)[4], Some([2, 0, 0, 2]));
            assert_eq!(plans(3, 4)[4], Some([2, 1, 0, 1]));
            assert_eq!(plans(4, 4)[4], Some([2, 2, 0, 0]));
        }
    }
}

#[test]
fn six_transfers_cannot_pay_eight_empty_owners() {
    // After 56 uniform turns no one may own two. Direct all new shares to
    // the eight empty owners: all eight hit a whole earned grant at once.
    let assigned = std::array::from_fn::<_, 64, _>(|i| i32::from(i < 56));
    let earned = assigned.map(|n| 64 - 8 * n);
    assert_eq!(minimum_moves(assigned, [0; 64], 1, earned, 63, 64), Some(7));
    #[cfg(feature = "experimental-grants")]
    {
        let owners = assigned.map(|n| Owner {
            assigned: n as u64,
            locked: 0,
            min: (1 - n) as u64,
            max: 1,
        });
        assert_eq!(
            repair(&owners, 57, 6, None),
            Err(Error::BudgetExceeded { minimum: 7 })
        );
        let mut plan = [0; 64];
        assert_eq!(repair(&owners, 57, 7, Some(&mut plan)), Ok(7));
        assert_eq!(plan[56..], [1; 8]);
        assert_eq!(plan.iter().sum::<u64>(), 57);
    }
}

// Integer entitlement numerators on a common grid. Rank ties by owner index.
fn rounded<const N: usize>(earned: [usize; N], grid: usize) -> [usize; N] {
    let rem = earned.map(|a| a % grid);
    let bonuses = rem.iter().sum::<usize>() / grid;
    std::array::from_fn(|i| {
        let rank = (0..N)
            .filter(|&j| rem[j] > rem[i] || (rem[j] == rem[i] && j < i))
            .count();
        earned[i] / grid + usize::from(rank < bonuses)
    })
}

fn taken_back<const N: usize>(before: [usize; N], after: [usize; N]) -> usize {
    before
        .iter()
        .zip(after)
        .map(|(a, b)| a.saturating_sub(b))
        .sum()
}

#[test]
fn one_turn_reclaims_on_small_grids() {
    fn digits<const N: usize>(mut x: usize, base: usize) -> [usize; N] {
        std::array::from_fn(|_| {
            let digit = x % base;
            x /= base;
            digit
        })
    }
    fn check<const N: usize>(grid: usize) {
        // Adding whole units to the starting entitlements translates both allocations
        // equally. Every relevant starting state is represented by its remainders.
        for x in 0..grid.pow(N as u32) {
            let start = digits::<N>(x, grid);
            if start.iter().sum::<usize>() % grid != 0 {
                continue;
            }
            let before = rounded(start, grid);
            for y in 0..(grid + 1).pow(N as u32) {
                let share = digits::<N>(y, grid + 1);
                if share.iter().sum::<usize>() != grid {
                    continue;
                }
                let after = rounded(std::array::from_fn(|i| start[i] + share[i]), grid);
                assert!(
                    taken_back(before, after) <= (N - 1) / 2,
                    "{start:?} + {share:?}"
                );
            }
        }
    }
    check::<1>(4);
    check::<2>(4);
    check::<3>(4);
    check::<4>(4);
    check::<5>(3);
}

#[test]
fn one_turn_reclaim_bound_is_attained() {
    fn attain<const N: usize>() {
        let m = (N - 1) / 2;
        let grid = N * (m + 1);
        let start = [m * (grid / N); N];
        let end = std::array::from_fn(|i| start[i] + if (m..=2 * m).contains(&i) { N } else { 0 });
        assert_eq!(taken_back(rounded(start, grid), rounded::<N>(end, grid)), m);
    }
    attain::<1>();
    attain::<2>();
    attain::<3>();
    attain::<4>();
    attain::<5>();
    attain::<6>();
    attain::<64>();
    // First unit split in thirds; however long B alone earns, A can still lose its bonus.
    for wait in [0, 1, 1000] {
        assert_eq!(rounded([2, 6 * wait + 2, 2], 6), [1, wait, 0]);
        assert_eq!(rounded([2, 6 * wait + 5, 5], 6), [0, wait + 1, 1]);
    }
}
