//! One reserve decision against a declared envelope, followed by one realized request.
use morph::experimental::grants::{Error, Owner, repair};

// Fixture domain: two owners with at most two old grants each; all counts are whole units.
type Counts = [u64; 2];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Snapshot {
    epoch: u64,
    assigned: Counts,
    locked: Counts,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Request {
    min: Counts,
    max: Counts,
    total: u64,
    cap: u64,
}

fn exact(counts: Counts, cap: u64) -> Request {
    Request {
        min: counts,
        max: counts,
        total: counts.into_iter().sum(),
        cap,
    }
}

fn plan(
    old: Snapshot,
    locked: Counts,
    request: Request,
    out: Option<&mut Counts>,
) -> Result<u64, Error> {
    let owners: [Owner; 2] = std::array::from_fn(|i| Owner {
        assigned: old.assigned[i],
        locked: locked[i],
        min: request.min[i],
        max: request.max[i],
    });
    repair(
        &owners,
        request.total,
        request.cap,
        out.map(|counts| counts.as_mut_slice()),
    )
}

fn guarded(old: Snapshot, requests: &[Request]) -> Result<Counts, (usize, Error)> {
    // If the existing promises already preclude a request, new locks cannot help.
    for (i, &request) in requests.iter().enumerate() {
        plan(old, old.locked, request, None).map_err(|error| (i, error))?;
    }
    let mut best = old.locked;
    for a in old.locked[0]..=old.assigned[0] {
        for b in old.locked[1]..=old.assigned[1] {
            if (a + b, a) > (best[0] + best[1], best[0])
                && requests.iter().all(|&r| plan(old, [a, b], r, None).is_ok())
            {
                best = [a, b];
            }
        }
    }
    Ok(best)
}

#[derive(Debug, PartialEq, Eq)]
enum Refusal {
    Stale,
    Outside,
    Repair(Error),
}

#[derive(Debug, PartialEq, Eq)]
struct Proposal {
    final_counts: Counts,
    transfers: u64,
    issue: u64,
    retire: u64,
}

fn realize(
    frozen: Snapshot,
    current: Snapshot,
    locked: Counts,
    envelope: &[Request],
    request: Request,
) -> Result<Proposal, Refusal> {
    // `current` is the host's actual snapshot after its cutoff commitments.
    if current != (Snapshot { locked, ..frozen }) {
        return Err(Refusal::Stale);
    }
    if !envelope.contains(&request) {
        return Err(Refusal::Outside);
    }
    let mut final_counts = [0; 2];
    let transfers =
        plan(current, current.locked, request, Some(&mut final_counts)).map_err(Refusal::Repair)?;
    let old_total: u64 = current.assigned.into_iter().sum();
    Ok(Proposal {
        final_counts,
        transfers,
        issue: request.total.saturating_sub(old_total),
        retire: old_total.saturating_sub(request.total),
    })
}

const OLD: Snapshot = Snapshot {
    epoch: 0,
    assigned: [1, 1],
    locked: [0, 0],
};
const STABLE: Request = Request {
    min: [1, 1],
    max: [1, 1],
    total: 2,
    cap: 1,
};

// One transfer can fix both a missing unit and an excess unit. These exact
// target fixtures charge once for that gap, not once at each owner.
fn unmet_exact(current: Counts, target: Counts) -> u64 {
    let missing: u64 = (0..2).map(|i| target[i].saturating_sub(current[i])).sum();
    let excess: u64 = (0..2).map(|i| current[i].saturating_sub(target[i])).sum();
    missing.max(excess)
}

fn report(label: &str, envelope: &[Request]) {
    let locks = guarded(OLD, envelope).unwrap(); // declared before choosing a branch
    for &request in envelope {
        println!(
            "{label}: target {:?}, final supply {}, transfer cap {}",
            request.min, request.total, request.cap
        );
        for (name, locked) in [
            ("commit all", OLD.assigned),
            ("keep movable", OLD.locked),
            ("hedge", locks),
        ] {
            let current = Snapshot { locked, ..OLD };
            let reserve: u64 = (0..2)
                .map(|i| current.assigned[i] - current.locked[i])
                .sum();
            let outcome = realize(OLD, current, locked, envelope, request);
            let (transfers, issue, retire, unmet) = match &outcome {
                Ok(p) => (p.transfers, p.issue, p.retire, 0),
                Err(_) => (0, 0, 0, unmet_exact(current.assigned, request.min)),
            };
            println!(
                "  {name:12} locks {locked:?}: reserve bill {reserve}, transfer bill {} ({transfers}), unmet bill {} ({unmet}), total {}; issue {issue}, retire {retire}; {outcome:?}",
                2 * transfers,
                8 * unmet,
                reserve + 2 * transfers + 8 * unmet
            );
        }
    }
}

fn main() {
    println!(
        "Fixture prices per unit: reserve 1, transfer 2, unmet target 8. Issuance and retirement are reported separately."
    );
    report("stable", &[STABLE]);
    report("late change", &[exact([2, 0], 1), exact([0, 2], 1)]);
    report("supply changes", &[exact([1, 2], 0), exact([0, 1], 0)]);
    let left = exact([2, 0], 1);
    let prior = Snapshot {
        locked: [0, 1],
        ..OLD
    };
    println!("existing right lock: {:?}", guarded(prior, &[left]));
    println!(
        "tight transfer cap: {:?}",
        guarded(OLD, &[exact([2, 0], 0)])
    );
    println!(
        "out-of-envelope: {:?}",
        realize(OLD, OLD, [0, 0], &[STABLE], left)
    );
    println!(
        "stale: {:?}",
        realize(OLD, Snapshot { epoch: 1, ..OLD }, [0, 0], &[STABLE], STABLE)
    );
    println!("All repairs are proposals; only a host may apply one and issue a receipt.");
}

#[cfg(test)]
mod tests {
    use super::*;

    // Enumerate identities, not the repair formula: each old unit stays, moves,
    // or retires. Exactly the supply delta is issued or retired, never both.
    fn feasible(old: Counts, locks: Counts, r: Request) -> bool {
        let units: Vec<_> = (0..2)
            .flat_map(|owner| (0..old[owner]).map(move |i| (owner, i < locks[owner])))
            .collect();
        let supply = units.len() as u64;
        let issue = r.total.saturating_sub(supply);
        let retire = supply.saturating_sub(r.total);
        for mut word in 0..3_u32.pow(units.len() as u32) {
            let (mut counts, mut moved) = ([0; 3], 0);
            let mut legal = true;
            for &(owner, locked) in &units {
                let to = (word % 3) as usize;
                word /= 3;
                legal &= !locked || to == owner;
                moved += u64::from(to != owner && to < 2);
                counts[to] += 1;
            }
            if legal && counts[2] == retire && moved <= r.cap {
                for a in 0..=issue {
                    let final_counts = [counts[0] + a, counts[1] + issue - a];
                    if (0..2).all(|i| (r.min[i]..=r.max[i]).contains(&final_counts[i])) {
                        return true;
                    }
                }
            }
        }
        false
    }

    #[test]
    fn maximal_locking_matches_literal_unit_assignment() {
        let mut requests = Vec::new();
        for a in 0..=3 {
            for b in 0..=3 - a {
                for cap in 0..=1 {
                    requests.push(exact([a, b], cap));
                }
            }
        }
        requests.push(Request {
            min: [0, 0],
            max: [1, 1],
            total: 1,
            cap: 0,
        });
        for a in 0..=2 {
            for b in 0..=2 {
                for i in 0..=a {
                    for j in 0..=b {
                        let old = Snapshot {
                            assigned: [a, b],
                            locked: [i, j],
                            ..OLD
                        };
                        for (index, &first) in requests.iter().enumerate() {
                            for &second in &requests[index..] {
                                let envelope = [first, second];
                                let expected = (i..=a)
                                    .flat_map(|x| (j..=b).map(move |y| [x, y]))
                                    .filter(|&locks| {
                                        envelope.iter().all(|&r| feasible(old.assigned, locks, r))
                                    })
                                    .max_by_key(|&[x, y]| (x + y, x));
                                assert_eq!(
                                    guarded(old, &envelope).ok(),
                                    expected,
                                    "{old:?} {envelope:?}"
                                );
                            }
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn commitments_and_refusals_follow_the_envelope() {
        let left = exact([2, 0], 1);
        let right = exact([0, 2], 1);
        assert_eq!(guarded(OLD, &[STABLE]), Ok([1, 1]));
        assert_eq!(guarded(OLD, &[left]), Ok([1, 0]));
        assert_eq!(guarded(OLD, &[left, right]), Ok([0, 0]));
        let prior = Snapshot {
            locked: [0, 1],
            ..OLD
        };
        assert_eq!(guarded(prior, &[STABLE, left]), Err((1, Error::Infeasible)));
        assert_eq!(
            guarded(OLD, &[exact([2, 0], 0)]),
            Err((0, Error::BudgetExceeded { minimum: 1 }))
        );
        let all = Snapshot {
            locked: [1, 1],
            ..OLD
        };
        assert_eq!(
            realize(OLD, all, all.locked, &[left], left),
            Err(Refusal::Repair(Error::Infeasible))
        );
        assert_eq!(
            realize(OLD, OLD, [0, 0], &[STABLE], left),
            Err(Refusal::Outside)
        );
        for changed in [
            Snapshot { epoch: 1, ..OLD },
            Snapshot {
                assigned: [2, 1],
                ..OLD
            },
            prior,
        ] {
            assert_eq!(
                realize(OLD, changed, [0, 0], &[STABLE], STABLE),
                Err(Refusal::Stale)
            );
        }
    }

    #[test]
    fn changing_supply_does_not_become_a_transfer() {
        let up = exact([1, 2], 0);
        let down = exact([0, 1], 0);
        let envelope = [up, down];
        let locked = guarded(OLD, &envelope).unwrap();
        assert_eq!(locked, [0, 1]);
        // Refusal leaves one required change unmet in either supply direction.
        assert_eq!(unmet_exact(OLD.assigned, up.min), 1);
        assert_eq!(unmet_exact(OLD.assigned, down.min), 1);
        assert_eq!(unmet_exact(OLD.assigned, [2, 0]), 1);
        for (r, issue, retire) in [(up, 1, 0), (down, 0, 1)] {
            assert_eq!(
                realize(OLD, Snapshot { locked, ..OLD }, locked, &envelope, r),
                Ok(Proposal {
                    final_counts: r.min,
                    transfers: 0,
                    issue,
                    retire
                })
            );
        }
    }
}
