//! A supply query keeps its opening. An installed plan becomes the next opening.
use morph::experimental::grants::{Group, Owner, repair};

#[path = "owner_prefix.rs"]
mod owner_prefix;
#[path = "owner_probe.rs"]
mod owner_probe;
#[path = "quota.rs"]
mod quota;
#[path = "restore.rs"]
mod restore;

// A slice at the return reader selects these diagonal positions at BOTH
// opening readers. Each set bit is one squared unit of Frobenius mass.
fn return_slices(c: u64, k: u64, slices: &mut [u64]) {
    slices.fill(0);
    for x in 0..=c {
        let mut owners = pair([x, c - x], c);
        install(&mut owners, 2 * c - k);
        let [y, other] = install(&mut owners, c);
        assert_eq!(y + other, c);
        slices[y as usize] |= 1 << x;
    }
}

#[test]
fn clipped_reader_price() {
    // Keep every opening in one bit mask. Check the coordinate selectors
    // independently of the two repairs, including both constant and identity.
    let mut masks = [0; u64::BITS as usize];
    for c in 0..u64::from(u64::BITS) {
        let all = u64::MAX >> (u64::from(u64::BITS) - 1 - c);
        for k in 0..=c {
            let slices = &mut masks[..=k as usize];
            return_slices(c, k, slices);
            let (large, singles) = slices.split_last().unwrap();
            for (y, &mask) in singles.iter().enumerate() {
                assert_eq!(mask, 1 << y);
            }
            assert_eq!(*large, all & (u64::MAX << k));
            let m = u64::from(large.count_ones());
            let removed = (all ^ large).count_ones();
            assert_eq!(u64::from(removed), k);
            assert_eq!(k + m, c + 1); // collinear: exponent one

            if k >= 3 && k == c.isqrt() {
                // d=2. Compare k with m^(2/Delta) without rounding.
                assert!(k.pow(3) < m.pow(2));
                assert_eq!(k.pow(4).cmp(&m.pow(2)), (k * k + k - 1).cmp(&c));
                assert!(k.pow(5) > m.pow(2));
            }
        }
    }

    // Same three cut ranks (10,10,2), different prices at Delta=4.
    let mut parity = [0_u64; 2];
    for x in 0..10 {
        parity[x % 2] |= 1 << x;
    }
    let squared_sum = |slices: &[u64]| {
        let a = slices[0].count_ones();
        let b = slices[1].count_ones();
        let root = (a * b).isqrt();
        assert_eq!(root * root, a * b);
        a + b + 2 * root
    };
    let mut clipped = [0; 2];
    return_slices(9, 1, &mut clipped);
    assert_eq!(squared_sum(&clipped), 16);
    assert_eq!(squared_sum(&parity), 20);
}

fn install<const N: usize>(owners: &mut [Owner; N], total: u64) -> [u64; N] {
    let mut counts = [0; N];
    // A feasible opening can absorb the entire change by issues or retirements.
    assert_eq!(repair(owners, total, 0, Some(&mut counts)), Ok(0));
    for (owner, count) in owners.iter_mut().zip(counts) {
        owner.assigned = count;
    }
    counts
}

fn pair(assigned: [u64; 2], max: u64) -> [Owner; 2] {
    assigned.map(|assigned| Owner {
        assigned,
        locked: 0,
        min: 0,
        max,
    })
}

#[test]
fn restoring_supply_is_not_undo() {
    let opening = pair([0, 2], 2);
    let [a, b] = opening.map(|o| Group::of(&[o]).unwrap());
    let (left, right) = a.join(b).unwrap().path().split(a, b).unwrap();
    let frozen = |n| [left.target(n).unwrap(), right.target(n).unwrap()];
    let mut down = opening;
    assert_eq!(install(&mut down, 1), frozen(1));
    assert_eq!(frozen(1), [0, 1]);
    assert_eq!(install(&mut down, 2), [1, 1]);
    assert_eq!(frozen(2), [0, 2]);
    let mut up = opening;
    assert_eq!(install(&mut up, 3), [1, 2]);
    assert_eq!(install(&mut up, 2), [0, 2]);

    // B can retire either of its two old units. A gets a new one. In
    // contrast, demanding the same counts without retirement costs a move.
    let target = opening.map(|o| Owner {
        min: 1,
        max: 1,
        ..o
    });
    assert_eq!(repair(&target, 2, 1, None), Ok(1));

    // Same total extrema and net change. Emptying and filling in opposite
    // orders erase the opening but force opposite assignments.
    for start in [[0, 1], [1, 0]] {
        let mut owners = pair(start, 1);
        for total in [2, 0] {
            install(&mut owners, total);
        }
        assert_eq!(install(&mut owners, 1), [1, 0]);
        let mut owners = pair(start, 1);
        for total in [0, 2] {
            install(&mut owners, total);
        }
        assert_eq!(install(&mut owners, 1), [0, 1]);
    }
}

#[test]
fn closed_tapes_project_each_flat_prefix() {
    // A's lock binds, B's minimum binds, and C can be fixed or free.
    let owner = |min, locked, max, assigned| Owner {
        assigned,
        locked,
        min,
        max,
    };
    for cap in 0..=2 {
        for a in 1..=3 {
            for b in 1..=3 {
                for c in 0..=cap {
                    let start = [owner(0, 1, 3, a), owner(1, 0, 3, b), owner(0, 0, cap, c)];
                    for first in 2..=6 + cap {
                        for turn in 2..=6 + cap {
                            check_cycle(start, first, turn);
                        }
                    }
                }
            }
        }
    }
}

fn check_cycle(opening: [Owner; 3], first: u64, turn: u64) {
    let mut owners = opening;
    let start = opening.iter().map(|o| o.assigned).sum::<u64>();
    let mut total = start;
    let mut capacity = 0;
    let capacities = opening.map(|o| {
        capacity += i128::from(o.max - o.min.max(o.locked));
        capacity
    });
    let mut low = [0; 3];
    let mut high = capacities;
    let reversing = (start.min(first)..=start.max(first)).contains(&turn);
    let tape = [first, turn, first, start];
    let mut at_first = [0; 3];
    for (step, next) in tape.into_iter().enumerate() {
        let counts = install(&mut owners, next);
        let change = i128::from(next) - i128::from(total);
        total = next;
        // Compose the two endpoint images, independently of the observed counts.
        let shift = i128::from(next) - i128::from(start);
        let (mut initial, mut observed) = (0, 0);
        for (i, o) in opening.iter().enumerate() {
            let floor = o.min.max(o.locked);
            initial += i128::from(o.assigned - floor);
            observed += i128::from(counts[i] - floor);
            low[i] = (low[i] + change).clamp(0, capacities[i]);
            high[i] = (high[i] + change).clamp(0, capacities[i]);
            assert_eq!(observed, (initial + shift).clamp(low[i], high[i]));
        }
        if step == 0 {
            at_first = counts;
        } else if step == 2 && reversing {
            assert_eq!(counts, at_first);
        }
    }
    let once = owners;
    for next in tape {
        install(&mut owners, next);
    }
    assert_eq!(owners, once);
}

#[test]
fn draining_from_the_right_keeps_a_left_packed_opening() {
    let mut packed = pair([2, 0], 2);
    let mut ordinary = packed;
    let mut previous = 2;
    for total in [3, 2, 0, 4, 1, 2] {
        install(&mut ordinary, total);
        if total < previous {
            packed.reverse();
            install(&mut packed, total);
            packed.reverse();
        } else {
            install(&mut packed, total);
        }
        assert_eq!(
            packed.map(|o| o.assigned),
            [total.min(2), total.saturating_sub(2)]
        );
        if previous == 3 && total == 2 {
            assert_eq!(ordinary.map(|o| o.assigned), [1, 1]);
        }
        previous = total;
    }
}
