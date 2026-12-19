use super::{A, CAP, Record, blocks, buffers, byte};

fn has(set: u32, tick: usize) -> bool {
    set & (1 << tick) != 0
}

fn pairs(m: usize, a: u32, b: u32) -> impl Iterator<Item = (usize, usize)> {
    (0..m)
        .filter(move |&i| has(a, i))
        .flat_map(move |i| (0..m).filter(move |&j| has(b, j)).map(move |j| (i, j)))
}

#[test]
fn dated_headroom_checks_all_notice_orders_and_nonempty_transfer_paths() {
    for m in 2..=4 {
        let all = (1 << m) - 1;
        let legal: Vec<_> = (1..=all)
            .flat_map(|a| (1..=all).map(move |b| (a, b)))
            .filter(|&(a, b)| !pairs(m, a, b).any(|(i, j)| i == j))
            .collect();
        for &(a, b) in &legal {
            for &(c, d) in &legal {
                let safe = [[(a, b), (c, b), (c, d)], [(a, b), (a, d), (c, d)]]
                    .iter()
                    .flatten()
                    .all(|&(left, right)| !pairs(m, left, right).any(|(i, j)| i == j));
                assert_eq!(safe, a & d == 0 && c & b == 0);
            }
        }
        // Visit the nonempty proper subsets using single-slot transfers.
        // The donor still has a slot even while the moved slot is fenced.
        for start in 1..all {
            let mut seen = vec![false; (all + 1) as usize];
            let mut queue = vec![start];
            seen[start as usize] = true;
            while let Some(state) = queue.pop() {
                for tick in 0..m {
                    let next = state ^ (1 << tick);
                    if next != 0 && next != all && !seen[next as usize] {
                        seen[next as usize] = true;
                        queue.push(next);
                    }
                }
            }
            let connected = seen.into_iter().filter(|&yes| yes).count();
            assert_eq!(connected, if m == 2 { 1 } else { (all - 1) as usize });
        }
    }
}

fn cover(missing: u64, remaining: usize, rectangles: &[u64]) -> bool {
    if missing == 0 {
        return true;
    }
    let pair = 1 << missing.trailing_zeros();
    remaining > 0
        && rectangles
            .iter()
            .filter(|&&r| r & pair != 0)
            .any(|r| cover(missing & !r, remaining - 1, rectangles))
}

#[test]
fn dated_headroom_cover_counts_instructions_not_messages() {
    for (m, want) in (2..=6).zip([2, 3, 4, 4, 4]) {
        let all = (1 << m) - 1;
        // Index ordered pairs by row and column. No subset-code criterion in this search.
        let row_mask = |i, j| 1_u64 << (i * m + j);
        let goal = pairs(m, all, all)
            .filter(|(i, j)| i != j)
            .fold(0, |word, (i, j)| word | row_mask(i, j));
        let rectangles: Vec<_> = (1..all)
            .map(|a| pairs(m, a, all ^ a).fold(0, |word, (i, j)| word | row_mask(i, j)))
            .collect();
        assert!(!cover(goal, want - 1, &rectangles));
        assert!(cover(goal, want, &rectangles));
    }
}

#[derive(Clone, Copy)]
enum Policy {
    Fixed,
    Dated,
    Permit,
}

fn admits(policy: Policy, owner: usize, tick: usize) -> bool {
    // One-based time; no dynamic rights in the fixed stagger and dated baselines.
    match (policy, owner) {
        (Policy::Fixed, A) => tick == 1,
        (Policy::Dated, A) => tick <= 2,
        (Policy::Permit, _) => true,
        _ => tick == 3,
    }
}

#[derive(Debug, PartialEq, Eq)]
struct Bill {
    handoffs: usize,
    refused: usize,
    peak_blocks: usize,
    final_blocks: usize,
}

fn replay(policy: Policy, requested: [usize; 2]) -> Bill {
    let mut payload = buffers();
    let mut handoffs = 0;
    let mut refused = 0;
    let mut peak_blocks = blocks(&payload);
    let mut permit = A;
    for tick in 1..=3 {
        for (owner, when) in requested.into_iter().enumerate() {
            if tick != when {
                continue;
            }
            if !admits(policy, owner, tick) || payload.iter().any(Record::busy) {
                refused += 1;
                continue;
            }
            if matches!(policy, Policy::Permit) && permit != owner {
                // Synchronous delivery of the sole permit after the owner's copy drained.
                handoffs += 1;
                permit = owner;
            }
            assert!(payload[owner].begin());
            peak_blocks = peak_blocks.max(blocks(&payload));
        }
        for (owner, record) in payload.iter_mut().enumerate() {
            if record.busy() {
                assert!(record.matches(|i| byte(owner, i)));
                assert!(record.finish());
            }
            assert!(record.matches(|i| byte(owner, i)));
        }
    }
    Bill {
        handoffs,
        refused,
        peak_blocks,
        final_blocks: blocks(&payload),
    }
}

#[test]
fn dated_headroom_compares_the_same_requests_under_three_policies() {
    // A asks for tick 1 or 2; B for tick 1 or 3. Send each pair to all three.
    let mut completed = [0; 3];
    let mut blocked = [0; 3];
    let mut handoffs = [0; 3];
    for (i, policy) in [Policy::Fixed, Policy::Dated, Policy::Permit]
        .into_iter()
        .enumerate()
    {
        for a in [1, 2] {
            for b in [1, 3] {
                let bill = replay(policy, [a, b]);
                assert!(bill.peak_blocks <= CAP);
                assert_eq!(bill.final_blocks, 4 + 2 * bill.refused);
                completed[i] += usize::from(bill.refused == 0);
                blocked[i] += bill.refused;
                handoffs[i] += bill.handoffs;
            }
        }
        let fixed_request = replay(policy, [1, 3]);
        assert_eq!(fixed_request.refused, 0);
        assert_eq!(fixed_request.final_blocks, 4);
    }
    assert_eq!(completed, [1, 2, 3]);
    assert_eq!(blocked, [4, 2, 1]);
    assert_eq!(handoffs, [0, 0, 4]);
}
