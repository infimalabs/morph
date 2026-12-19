//! The observer sees the label, late map, physical starts, replies and verdict.
use super::{Budget, fault_masks};
use crate::ring_oracle::{arc, probes, receive, wins};

fn every_label<const N: usize>(width: usize, faults: u32) {
    let menu = probes(N, width..=N - width);
    let maps = || (0..N).map(|start| arc(N, width, start));
    let radix = faults + 2; // absent, or any allowance from zero to faults
    for mut code in 0..radix.pow(N as u32) {
        let label: [i8; N] = std::array::from_fn(|_| {
            let level = (code % radix) as i8 - 1;
            code /= radix;
            level
        });
        if label.contains(&(faults as i8)) {
            let feasible = maps().all(|goal| wins(label, goal, 2 * faults, 2, &menu));
            assert!(!feasible, "{label:?}");
        }
    }

    // Knowing the target before sealing permits sending membership for free.
    for (goal, next) in maps().zip(maps().cycle().skip(1)) {
        let all = [faults as i8; N];
        assert!(wins(all, goal, 2 * faults + 1, width as u32, &menu));
        assert!(!wins(all, goal, 2 * faults + 1, width as u32 + 1, &menu));
        for side in [false, true] {
            let label: [i8; N] = std::array::from_fn(|rank| {
                let inside = goal & (1 << rank) != 0;
                [-1, faults as i8][usize::from(inside == side)]
            });
            assert!(wins(label, goal, 0, 2, &[]));
            assert!(!wins(label, next, 0, 2, &[]));
        }
    }
}

#[test]
fn public_half_a_fresh_rank_prevents_saving_one_scan() {
    for faults in [1, 2] {
        every_label::<4>(2, faults);
        every_label::<6>(3, faults);
        every_label::<5>(2, faults);
    }
    let half = probes(4, 2..=2);
    assert!(wins([1, 0, 0, 0], 3, 2, 1, &half)); // exactness alone
    assert!(!wins([1, 0, 0, 0], 3, 2, 2, &half));
    assert!(!wins([1, 1], 1, 3, 2, &[1, 2])); // the verdict identifies the rank
    // The other reply to this scan is impossible, not a floor violation.
    assert!(wins(receive([0, 0, -1, -1], 3, false), 3, 0, 2, &half));
}

#[test]
fn public_half_count_distinct_ranks_not_fault_placements() {
    for m in [2, 3] {
        for faults in [1, 2] {
            let suffix = 2 * faults + 1;
            let budget = Budget { m, faults, suffix };
            let n = 2 * m as usize;
            for map in 0..n {
                let goal = arc(n, m as usize, map);
                let sides = [((1 << n) - 1) ^ goal, goal];
                let mut support = [0_u32; 32];
                for rank in 0..n {
                    let side = goal & (1 << rank) != 0;
                    let honest = if side { (1 << suffix) - 1 } else { 0 };
                    fault_masks(suffix, faults, |wrong| {
                        let word = honest ^ wrong;
                        let mut bits = (0..suffix).map(|i| word & (1 << i) != 0);
                        let verdict = budget.route(
                            false,
                            |start| {
                                assert_eq!(start, map as u32);
                                bits.next().unwrap()
                            },
                            || map as u32,
                        );
                        assert_eq!(verdict, side);
                        assert!(bits.next().is_none());
                        support[word as usize] |= 1 << rank;
                    });
                }
                for (word, &ranks) in support[..1 << suffix].iter().enumerate() {
                    assert_eq!(ranks, sides[usize::from(word.count_ones() > faults)]);
                }
            }
        }
    }
}

fn short_widths<const N: usize>(threshold: usize, floor: u32, faults: u32) {
    let mut left = [0; N];
    left[0] = faults as i8;
    for width in [threshold - 1, threshold] {
        let covers = |min| {
            let menu = probes(N, min..=N - width);
            (0..N).all(|start| wins(left, arc(N, width, start), faults + 1, floor, &menu))
        };
        assert_eq!(covers(1), width == threshold);
        assert!(!covers(width));
    }
}

#[test]
fn public_half_short_scans_save_reads_only_at_the_floor_threshold() {
    const NON_HALF_TRIPLE_FLOOR: usize = 11;
    short_widths::<7>(3, 2, 1);
    short_widths::<NON_HALF_TRIPLE_FLOOR>(5, 3, 1);
    short_widths::<9>(4, 2, 2);
}

#[test]
fn public_half_one_more_spent_lie_breaks_the_first_probe_inference() {
    // When scan {3,0} returns yes, opposite ranks for target {0,1} can tie.
    let half = probes(4, 2..=2);
    let first_scan = arc(4, 2, 3);
    let goal = arc(4, 2, 0);
    let tied = receive([2, -1, -1, 1], first_scan, true);
    let split = receive([2, -1, -1, 0], first_scan, true);
    assert!(!wins(tied, goal, 3, 1, &half));
    assert!(wins(split, goal, 3, 1, &half));
    assert!(!wins(split, goal, 3, 2, &half));
}
