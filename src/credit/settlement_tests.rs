use super::{reserve, serve, settle};
use crate::partition::Partition;
use std::collections::BTreeSet;
use std::vec;

fn shares(ends: &[u64]) -> Partition<'_> {
    Partition::from_ends(ends).unwrap()
}

// Ordinary ledger: earn each width times the *actual* units of work,
// pay the entire cost at the picked index. Never apply a corrective delta.
fn ledger(before: [i64; 3], widths: [u64; 3], units: u64, picked: usize) -> [i128; 3] {
    let total: i128 = widths.into_iter().map(i128::from).sum();
    std::array::from_fn(|i| {
        let earned = i128::from(units) * i128::from(widths[i]);
        let spent = if i == picked {
            i128::from(units) * total
        } else {
            0
        };
        i128::from(before[i]) + earned - spent
    })
}

#[test]
fn every_reachable_cost_prefix_on_sixths_attains_both_limits() {
    // Three recipients, W=6, C=2. The theorem gives these exact balance
    // numerators at L=1 and L=2; the search doesn't assume a witness path.
    for (look, low, high) in [(1, -10, 14), (2, -8, 10)] {
        let mut seen = BTreeSet::from([[0; 3]]);
        let mut frontier = vec![[0; 3]];
        let mut extremes = (0, 0);
        while let Some(before) = frontier.pop() {
            for a in 0..=6 {
                for b in a..=6 {
                    let widths = [a, b - a, 6 - b];
                    let ends = [a, b, 6];
                    let mut picked = before;
                    let m = reserve(&mut picked, shares(&ends), look).unwrap();
                    let scores: [i128; 3] = std::array::from_fn(|i| {
                        i128::from(before[i]) + i128::from(look) * i128::from(widths[i])
                    });
                    let top = scores.iter().max().unwrap();
                    let expected = scores.iter().position(|v| v == top).unwrap();
                    assert_eq!(m, expected);
                    assert_eq!(
                        picked.map(i128::from),
                        ledger(before, widths, look, expected)
                    );
                    for cost in 0..=2 {
                        let mut next = picked;
                        settle(&mut next, shares(&ends), m, look, cost).unwrap();
                        assert_eq!(next.map(i128::from), ledger(before, widths, cost, expected));
                        for &balance in &next {
                            assert!((low..=high).contains(&balance));
                            extremes = (extremes.0.min(balance), extremes.1.max(balance));
                        }
                        if seen.insert(next) {
                            frontier.push(next);
                        }
                    }
                }
            }
        }
        assert_eq!(extremes, (low, high));
    }
}

// For L=2, get the second recipient ahead by W (or W+1 on the last
// safe odd grid), then give it the whole share. The first wins the tie.
fn at_second_pick(w: u64) -> [i64; 2] {
    let first = w - 3 * w / 4;
    let mut b = [0; 2];
    assert_eq!(serve(&mut b, shares(&[2 * first, 2 * w])), Some(1));
    settle(&mut b, shares(&[first, w]), 1, 2, 4).unwrap();
    assert_eq!(serve(&mut b, shares(&[0, 2 * w])), Some(0));
    b
}

#[test]
fn settlement_and_next_pick_have_distinct_grid_edges() {
    // With C=5 the settled positive limit is 4W. At the first unsafe W
    // the first recipient fits i64::MIN but the second exceeds i64::MAX.
    for (w, safe) in [((1 << 61) - 1, true), (1 << 61, false)] {
        let mut b = at_second_pick(w);
        let provisional = b;
        assert_eq!(settle(&mut b, shares(&[0, w]), 0, 2, 5), safe.then_some(()));
        if safe {
            assert_eq!(b[1] as i128, 4 * i128::from(w) - 1);
        } else {
            assert_eq!(b, provisional);
        }
    }
    // With C=7 the settled limit is 6W, the next provisional score 8W.
    for (w, safe) in [((1 << 60) - 1, true), (1 << 60, false)] {
        let mut b = at_second_pick(w);
        settle(&mut b, shares(&[0, w]), 0, 2, 7).unwrap();
        let settled = b;
        assert_eq!(serve(&mut b, shares(&[0, 2 * w])), safe.then_some(1));
        if safe {
            assert_eq!(b, settled);
        } else {
            assert_eq!(settled[1], 6 * w as i64);
            assert_eq!(b, settled);
        }
    }
}

#[test]
fn only_final_balances_need_fit() {
    let w = 1u64 << 57;
    let ends = [w / 2, w];
    let mut b = [0; 2];
    let m = serve(&mut b, shares(&ends)).unwrap();
    settle(&mut b, shares(&ends), m, 1, 65).unwrap();
    let lag = 65 * (w / 2) as i64;
    assert_eq!(b, [-lag, lag]); // (65-1)*W itself exceeds i64::MAX
    let mut one = [i64::MIN];
    settle(&mut one, shares(&[i64::MAX as u64]), 0, 1, u64::MAX).unwrap();
    assert_eq!(one, [i64::MIN]);
}

#[test]
fn invalid_turns_and_late_underflow_preserve_post_pick_state() {
    for (ends, m, look, cost) in [
        (&[0, 0][..], 0, 1, 1),
        (&[2][..], 0, 1, 2),
        (&[1, 1, 2][..], 0, 1, 2),
        (&[1, 2][..], 2, 1, 1),
        (&[1, 2][..], 1, 0, 0),
        (&[1, 2][..], 0, u64::MAX, u64::MAX),
        (&[1, 2][..], 0, 1 << 62, 0),
        (&[1, 2][..], 1, 1, 2),
    ] {
        let mut b = [0, i64::MIN];
        assert_eq!(settle(&mut b, shares(ends), m, look, cost), None);
        assert_eq!(b, [0, i64::MIN]);
    }
}

#[test]
fn refused_reservations_do_not_change_balances() {
    for (ends, units, mut owed) in [
        ([1, 2], 0, [3, -3]),
        ([0, 0], 2, [3, -3]),
        ([1, 2], 1 << 62, [0, 0]), // fits u64 but not i64
        ([1, 2], u64::MAX, [0, 0]),
        ([0, 1], 2, [0, i64::MAX - 1]),    // second score overflows
        ([1, 2], 2, [i64::MIN, i64::MIN]), // winner cannot pay
    ] {
        let before = owed;
        assert_eq!(reserve(&mut owed, shares(&ends), units), None);
        assert_eq!(owed, before);
    }
}
