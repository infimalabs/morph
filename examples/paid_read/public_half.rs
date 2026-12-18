//! The observer sees the label, late map, physical starts, replies and verdict.
use super::{Budget, fault_masks, literal};

// One public label or continuation. An absent rank has -1. If two histories
// of a rank emit the same label, its larger allowance admits both futures.
fn receive<const N: usize>(mut left: [i8; N], start: u32, bit: bool) -> [i8; N] {
    for (rank, remaining) in left.iter_mut().enumerate() {
        if *remaining >= 0 && literal(N as u32 / 2, start, rank as u32) != bit {
            *remaining -= 1;
        }
    }
    left
}

// Try immediate publication or every physical start with independent
// continuations. No minimum-overlap choice or prescribed lie path here.
fn wins<const N: usize>(left: [i8; N], map: u32, slots: u32, floor: usize) -> bool {
    let mut count = [0; 2];
    for (rank, &remaining) in left.iter().enumerate() {
        if remaining >= 0 {
            count[usize::from(literal(N as u32 / 2, map, rank as u32))] += 1;
        }
    }
    if count.contains(&0) {
        let ranks = count[0] + count[1];
        return ranks == 0 || ranks >= floor;
    }
    slots > 0
        && (0..N as u32).any(|start| {
            [false, true]
                .into_iter()
                .all(|bit| wins(receive(left, start, bit), map, slots - 1, floor))
        })
}

fn every_label<const N: usize>(faults: u32) {
    let radix = faults + 2; // absent, or any allowance from zero to faults
    for mut code in 0..radix.pow(N as u32) {
        let label: [i8; N] = std::array::from_fn(|_| {
            let level = (code % radix) as i8 - 1;
            code /= radix;
            level
        });
        if label.contains(&(faults as i8)) {
            let mut maps = 0..N as u32;
            assert!(!maps.all(|g| wins(label, g, 2 * faults, 2)), "{label:?}");
        }
    }

    // If the half was agreed before sealing, publish its bit directly.
    for map in 0..N as u32 {
        for side in [false, true] {
            let known: [i8; N] = std::array::from_fn(|rank| {
                if literal(N as u32 / 2, map, rank as u32) == side {
                    faults as i8
                } else {
                    -1
                }
            });
            assert!(wins(known, map, 0, 2));
            assert!(!wins(known, (map + 1) % N as u32, 0, 2));
        }
    }
}

#[test]
fn public_half_a_fresh_rank_prevents_saving_one_scan() {
    every_label::<4>(1);
    every_label::<6>(1);
    every_label::<4>(2); // including labels reached with both lies spent
    every_label::<6>(2);
    assert!(wins([1, 0, 0, 0], 0, 2, 1)); // exactness alone
    assert!(!wins([1, 0, 0, 0], 0, 2, 2));
    assert!(!wins([1, 1], 0, 3, 2)); // even the answer identifies the rank
}

#[test]
fn public_half_count_distinct_ranks_not_fault_placements() {
    for m in [2, 3] {
        for faults in [1, 2] {
            let suffix = 2 * faults + 1;
            let budget = Budget { m, faults, suffix };
            for map in 0..2 * m {
                // One constant label. Starts and stopping time are fixed by
                // the map, so the bit string indexes the entire public trace.
                let mut ranks = [0_u32; 32];
                for rank in 0..2 * m {
                    let side = literal(m, map, rank);
                    fault_masks(suffix, faults, |wrong| {
                        let mut bits = 0;
                        let mut used = 0;
                        let answer = budget.route(
                            false,
                            |start| {
                                assert_eq!(start, map);
                                let bit = side ^ (wrong & (1 << used) != 0);
                                bits |= usize::from(bit) << used;
                                used += 1;
                                bit
                            },
                            || map,
                        );
                        assert_eq!((used, answer), (suffix, side));
                        ranks[bits] |= 1 << rank;
                    });
                }
                for mask in &ranks[..1 << suffix] {
                    assert_eq!(mask.count_ones(), m);
                }
            }
        }
    }
}

#[test]
fn public_half_one_more_spent_lie_breaks_the_first_probe_inference() {
    // Target {0,1}. The first test {3,0} agrees at the opposite ranks
    // 0 and 3. A shared yes leaves three slots, not necessarily a tie.
    let tied = receive([2, -1, -1, 1], 3, true);
    let split = receive([2, -1, -1, 0], 3, true);
    assert!(!wins(tied, 0, 3, 1));
    assert!(wins(split, 0, 3, 1));
    assert!(!wins(split, 0, 3, 2));
}
