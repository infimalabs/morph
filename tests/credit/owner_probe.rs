//! Common grants after truthful comparisons, not a query of the hidden demand.
use super::{Owner, install, repair};

#[derive(Clone, Copy)]
struct Demand<const D: usize> {
    rank: usize,
    bounds: [(u64, u64); D],
}

fn demand<const D: usize>(rank: usize, owner: usize, min: u64, max: u64) -> Demand<D> {
    let mut bounds = [(0, u64::MAX); D];
    bounds[owner] = (min, max);
    Demand { rank, bounds }
}

struct Leaf<const D: usize> {
    first: usize,
    common: [Owner; D],
}

// The host supplies one public opening. Only the bounds vary with the rank.
fn blocks<const D: usize>(
    opening: [Owner; D],
    cap: u64,
    rows: &[Demand<D>],
) -> Option<Vec<Leaf<D>>> {
    let total = opening.iter().map(|o| o.assigned).sum();
    let mut leaves = Vec::new();
    let mut rest = rows;
    while let Some(first) = rest.first() {
        let mut common = opening;
        let mut taken = 0;
        for row in rest {
            let mut trial = common;
            for (owner, (lo, hi)) in trial.iter_mut().zip(row.bounds) {
                owner.min = owner.min.max(lo);
                owner.max = owner.max.min(hi);
            }
            if repair(&trial, total, cap, None).is_err() {
                break;
            }
            common = trial;
            taken += 1;
        }
        if taken == 0 {
            return None;
        }
        leaves.push(Leaf {
            first: first.rank,
            common,
        });
        rest = &rest[taken..];
    }
    Some(leaves)
}

fn dispatch<const D: usize>(
    mut leaves: &[Leaf<D>],
    mut below: impl FnMut(usize) -> bool,
) -> [Owner; D] {
    while leaves.len() > 1 {
        let (left, right) = leaves.split_at(leaves.len() / 2);
        leaves = if below(right[0].first) { left } else { right };
    }
    leaves[0].common
}

// Issue actual transfers from unlocked stock. One unit both leaves a donor and
// fills a deficit; it is billed once. Install again with no transfer authority.
fn commit<const D: usize>(mut owners: [Owner; D], total: u64, cap: u64) -> [u64; D] {
    let mut target = [0; D];
    let bill = repair(&owners, total, cap, Some(&mut target)).unwrap();
    assert!(bill <= cap);
    for _ in 0..bill {
        let donor = (0..D).find(|&i| owners[i].assigned > target[i]).unwrap();
        let taker = (0..D).find(|&i| owners[i].assigned < target[i]).unwrap();
        assert!(owners[donor].assigned > owners[donor].locked);
        owners[donor].assigned -= 1;
        owners[taker].assigned += 1;
    }
    assert_eq!(owners.map(|o| o.assigned), target);
    assert_eq!(install(&mut owners, total), target);
    target
}

// Independent referee: enumerate vectors by distributing the remaining units,
// then try every distinct split of a contiguous set of possible ranks.
fn vectors<const D: usize>(x: &mut [u64; D], i: usize, left: u64, out: &mut Vec<[u64; D]>) {
    if i + 1 == D {
        x[i] = left;
        out.push(*x);
        return;
    }
    for n in 0..=left {
        x[i] = n;
        vectors(x, i + 1, left - n, out);
    }
}

fn possible<const D: usize>(grants: &[[u64; D]], rows: &[Demand<D>], q: u32) -> bool {
    if grants.iter().any(|x| rows.iter().all(|r| accepts(r, x))) {
        return true;
    }
    q > 0
        && (1..rows.len())
            .any(|i| possible(grants, &rows[..i], q - 1) && possible(grants, &rows[i..], q - 1))
}

fn accepts<const D: usize>(row: &Demand<D>, x: &[u64; D]) -> bool {
    row.bounds
        .iter()
        .zip(x)
        .all(|(&(l, h), &v)| l <= v && v <= h)
}

fn check<const D: usize>(rows: &[Demand<D>], total: u64, locked: u64, cap: u64, q: u32) -> bool {
    let mut opening = [Owner {
        assigned: 0,
        locked: 0,
        min: 0,
        max: u64::MAX,
    }; D];
    opening[0].assigned = total;
    opening[0].locked = locked;
    let mut grants = Vec::new();
    vectors(&mut [0; D], 0, total, &mut grants);
    grants.retain(|x| x[0] >= locked && total - x[0] <= cap);
    let expected = possible(&grants, rows, q);
    let policy = blocks(opening, cap, rows).filter(|leaves| leaves.len() <= 1 << q);
    assert_eq!(policy.is_some(), expected);
    if let Some(leaves) = policy {
        for row in rows {
            let mut probes = 0;
            let leaf = dispatch(&leaves, |cut| {
                probes += 1;
                assert!(rows.iter().any(|r| r.rank == cut));
                row.rank < cut
            });
            assert!(probes <= q);
            let x = commit(leaf, total, cap);
            assert!(grants.contains(&x) && accepts(row, &x));
        }
    }
    expected
}

fn sharp<const D: usize>(q: u32) {
    let k = 1 << q;
    let total = (k + D - 2) as u64;
    let mut rows = Vec::new();
    for i in 1..=k {
        for j in 0..D {
            let need = if j == 0 {
                k + 1 - i
            } else if j == D - 1 {
                i
            } else {
                1
            };
            rows.push(demand::<D>(rows.len(), j, need as u64, total));
        }
    }
    assert!(!check(&rows, total, 0, total, q));
    assert!(check(&rows, total, 0, total, q + 1));
    for i in 0..rows.len() {
        let removed = rows.remove(i);
        assert!(check(&rows, total, 0, total, q));
        if q > 0 {
            assert!(!check(&rows, total, 0, total, q - 1));
            assert!(!check(&rows, total, 0, total, 0));
        }
        rows.insert(i, removed);
    }
}

#[test]
fn every_owner_of_every_block_can_force_a_cut() {
    for q in 0..=2 {
        sharp::<2>(q);
        sharp::<3>(q);
        sharp::<4>(q);
    }
}

#[test]
fn locks_and_transfer_caps_change_the_needed_notice() {
    // A holds both units. B or C needs one. Without notice, pay both.
    let rows = [demand::<3>(0, 1, 1, 2), demand(1, 2, 1, 2)];
    assert!(check(&rows, 2, 0, 2, 0));
    for (lock, cap) in [(1, 2), (0, 1)] {
        assert!(!check(&rows, 2, lock, cap, 0));
        assert!(check(&rows, 2, lock, cap, 1));
    }
    assert!(!check(&rows, 2, 2, 2, 1));
    // A's ceiling and B's floor bind on the same transfer.
    let both = [demand::<3>(0, 0, 0, 1), demand(1, 1, 1, 2)];
    assert!(check(&both, 2, 0, 1, 0));
    assert!(!check(&both, 2, 0, 0, 0));
}

#[test]
fn crossing_ends_and_too_little_room_are_different_failures() {
    let crossing = [demand::<3>(0, 0, 3, 4), demand(1, 0, 0, 2)];
    assert!(!check(&crossing, 4, 0, 4, 0));
    assert!(check(&crossing, 4, 0, 4, 1));
    let ceilings = [0, 1, 2].map(|i| demand::<3>(i, i, 0, 1));
    assert!(!check(&ceilings, 4, 0, 4, 0));
    for i in 0..3 {
        let mut pair = ceilings.to_vec();
        pair.remove(i);
        assert!(check(&pair, 4, 0, 4, 0));
    }
}
