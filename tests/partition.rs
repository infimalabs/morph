//! The selected set is an input, never a quota. Each compatible run gets a
//! plan before execution. The clock and receipts here are independent controls.

#[allow(dead_code)]
#[path = "support/retry.rs"]
mod retry;
#[allow(dead_code)]
#[path = "support/retry_partition.rs"]
mod retry_partition;

use crate::retry_partition::{Estimate, Refusal, partition};
use morph::partition::ordered::Cut;
use std::ops::Range;

#[path = "partition/choices.rs"]
mod choices;
#[path = "partition/evidence.rs"]
mod evidence;
#[path = "partition/pinned.rs"]
mod pinned;
#[path = "partition/replay.rs"]
mod replay;
mod support;

// Enumerate boundaries, then bill actual successful prefixes of failed groups
// by walking backwards. No dynamic-programming recurrence in the oracle.
fn bill(items: &[Estimate], plan: &[Range<usize>], price: u64, limit: u32) -> Option<u128> {
    let mut cost = u128::from(price) * plan.len() as u128;
    let mut next = 0;
    for group in plan {
        assert_eq!(group.start, next);
        assert!(!group.is_empty());
        next = group.end;
        // With nonnegative durations the last start is the latest. Reserve
        // one tick of headroom for it if it has zero measured duration.
        let trailing_zero = items[group.end - 1].ticks? == 0;
        let mut left = limit.checked_sub(u32::from(trailing_zero))?;
        let mut stops = 0_u128;
        for item in items[group.clone()].iter().rev() {
            let ticks = item.ticks?;
            left = left.checked_sub(ticks)?;
            cost += stops * u128::from(ticks);
            stops += u128::from(item.retries);
        }
    }
    assert_eq!(next, items.len());
    Some(cost)
}

#[test]
fn every_cut_of_small_runs() {
    let mut scratch = [Cut::default(); 7];
    for n in 1..=scratch.len() {
        for (pattern, durations) in
            (0..1_usize << n).flat_map(|mask| [(mask, [1, 2, 3]), (mask, [3, 0, 0])])
        {
            let items = (0..n)
                .map(|i| Estimate {
                    ticks: Some(durations[i % durations.len()]),
                    retries: u32::from(pattern & (1 << i) != 0),
                })
                .collect::<Vec<_>>();
            for (price, limit) in [(0, 3), (2, 7), (4, 20)] {
                let actual = partition(&items, price, limit, &mut scratch)
                    .unwrap()
                    .collect::<Vec<_>>();
                let mut best = None;
                for mask in 0..1_usize << (n - 1) {
                    let mut start = 0;
                    let mut groups = vec![];
                    for end in 1..=n {
                        if end == n || mask & (1 << (end - 1)) != 0 {
                            groups.push(start..end);
                            start = end;
                        }
                    }
                    if let Some(cost) = bill(&items, &groups, price, limit) {
                        best = Some(best.map_or(cost, |old: u128| old.min(cost)));
                    }
                }
                assert_eq!(bill(&items, &actual, price, limit), best);
            }
        }
    }
}

#[test]
fn admission_is_complete_or_refused() {
    let mut scratch = [Cut::default(); 2];
    let item = Estimate {
        ticks: Some(u32::MAX),
        retries: u32::MAX,
    };
    let missing = Estimate {
        ticks: None,
        ..item
    };
    assert_eq!(partition(&[], 0, 0, &mut []).unwrap().next(), None);
    assert_eq!(
        partition(&[item], 0, 0, &mut []).err(),
        Some(Refusal::Storage)
    );
    assert_eq!(
        partition(&[item], 1, 1, &mut scratch).err(),
        Some(Refusal::Oversize(0))
    );
    assert_eq!(
        partition(&[missing], 1, 1, &mut scratch).err(),
        Some(Refusal::Unknown(0))
    );
    let ranges = partition(&[item; 2], u64::MAX, u32::MAX, &mut scratch).unwrap();
    assert!(ranges.eq([0..1, 1..2]));
    let zero = Estimate {
        ticks: Some(0),
        ..item
    };
    assert_eq!(
        partition(&[zero], 0, 0, &mut scratch).err(),
        Some(Refusal::Oversize(0))
    );
    assert!(
        partition(&[zero; 2], 0, 1, &mut scratch)
            .unwrap()
            .eq(std::iter::once(0..2))
    );
}
