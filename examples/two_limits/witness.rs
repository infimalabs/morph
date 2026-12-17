use super::Pair;
use morph::{credit::serve, partition::Partition};

/// Search unordered distinct nonzero profiles by maximum coordinate, then lexicographically.
fn first_pair(low: u64) -> (Pair, Pair) {
    for m in 1..=2 {
        for a in low..=m {
            for b in low..=m {
                for c in low..=m {
                    for d in low..=m {
                        if [a, b] < [c, d] && a * d != b * c {
                            return ([a, b], [c, d]);
                        }
                    }
                }
            }
        }
    }
    unreachable!("[1,1] and [1,2] are noncollinear")
}

/// Optimal B count for the persistent [1,1], [1,2] pair in native units.
pub(super) fn count_b(n: u64) -> u64 {
    (2 * n + 2) / 5
}

pub(super) fn show() {
    println!(
        "First noncollinear profiles: zeros allowed {:?}; positive {:?}",
        first_pair(0),
        first_pair(1)
    );
    // At a fixed completed count the terminal meter depends on the count of B,
    // not on call order: this tries every attainable terminal pair of debts.
    for n in [10_u64, 100, 1000] {
        let twice_best = (0..=n)
            .map(|b| n.abs_diff(2 * b).max(n.abs_diff(3 * b)))
            .min()
            .unwrap();
        assert_eq!(5 * twice_best, n);
        println!("{n} calls: best possible terminal worst distance = {twice_best}/2 units");
    }
    println!(
        "TwoOfFive: B count floor((2N+2)/5); excess above N/10 at N mod 5 = [0, 4, 3, 2, 6]/10 units."
    );
    // A common bundle turns two resources back into one scalar grant.
    let shares = Partition::from_ends(&[1, 2]).unwrap();
    let mut owed = [0; 2];
    let mut calls = [0_u64; 2];
    let mut peak = [0; 2];
    for n in 1..=101_u64 {
        calls[serve(&mut owed, shares).unwrap()] += 1;
        for (r, cost) in [3, 1].into_iter().enumerate() {
            peak[r] = peak[r].max((2 * calls[0]).abs_diff(n) * cost);
        }
    }
    assert_eq!(peak, [3, 1]);
    println!(
        "Common [3,1] bundle: scalar serve kept both peak distances at {peak:?}/2 through 101 calls."
    );
}

#[cfg(test)]
mod tests {
    use crate::{RULES, replay};

    #[test]
    fn both_resources_must_fit_even_when_a_single_account_would_admit() {
        // The 3-byte call cannot share a frame with a 1-byte call. Even
        // when it fits the global byte cap, its private purse must cover it.
        for rule in RULES {
            let mut final_counts = None;
            replay(
                rule,
                [3, 2],
                &[3],
                |i, k| (k < 2).then_some([[3, 1], [1, 1]][i]),
                |t, total, tasks: &[_; 2], remaining| {
                    assert!(total[0] <= t * 3 && total[1] <= t * 2);
                    final_counts = Some((tasks[0].turns, tasks[1].turns, remaining == 0));
                },
            );
            if rule == crate::Rule::Private {
                assert_eq!(final_counts, Some((1, 2, false)));
            } else if rule == crate::Rule::WaitSecond {
                assert_eq!(final_counts, Some((2, 1, false)));
            } else {
                assert_eq!(final_counts, Some((2, 2, true)));
            }
        }
    }

    #[test]
    fn completed_prefix_attains_the_discrete_minimum() {
        for n in 0..=1000 {
            let b = super::count_b(n);
            let loss = |k| n.abs_diff(2 * k).max(n.abs_diff(3 * k));
            assert_eq!(loss(b), (0..=n).map(loss).min().unwrap());
            assert_eq!(5 * loss(b) - n, [0, 4, 3, 2, 6][(n % 5) as usize]);
        }
    }

    #[test]
    fn blocked_head_wait_and_exhausted_demand_have_distinct_meters() {
        use crate::Rule::WaitFirst;
        // Tick one: A,B,A; tick two: B,A, then B does not fit.
        replay(
            WaitFirst,
            [10, 6],
            &[2],
            |i, _| Some([[1, 1], [1, 4]][i]),
            |t, total, tasks: &[_; 2], live| {
                assert_eq!(live, 2);
                assert_eq!([10 * t - total[0], 6 * t - total[1]], [15, 1]);
                assert_eq!(tasks[0].debt, [-1, 5]);
                assert_eq!(tasks[1].debt, [1, -5]);
                assert_eq!(tasks[0].peak, [1, 6]);
            },
        );
        // A finishes on its first turn. Both subsequent calls are entirely B's.
        replay(
            WaitFirst,
            [8, 4],
            &[1],
            |i, k| (k <= i).then_some([[2, 1], [1, 1]][i]),
            |_, total, tasks: &[_; 2], live| {
                assert_eq!((live, total), (0, [4, 3]));
                assert_eq!(tasks[0].debt, [-2, -1]);
                assert_eq!(tasks[1].peak, [2, 1]);
            },
        );
    }
}
