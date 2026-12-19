//! Enumerate vote multiplicities but check the orders on named suppliers.
use super::{literal_suffices, optimum};

#[path = "phase_corner_tests.rs"]
mod corner;

type Masks = [u32; 3];

fn low(n: u32) -> u32 {
    (1 << n) - 1
}

// Keep high stamps first, so a prepaid x at the end of the z bank
// participates exactly when that supplier voted with the z majority.
fn take(mut mask: u32, n: u32) -> u32 {
    assert!(mask.count_ones() >= n);
    while mask.count_ones() > n {
        mask &= mask - 1;
    }
    mask
}

fn follow(t: u32, [x, xy, z]: Masks, [rx, ry, rz]: Masks) -> Masks {
    let p = xy.count_ones() - t;
    let votes = [!rx & !ry, rx & !ry, !rx & ry, rx & ry].map(|m| m & xy);
    let mode = votes.into_iter().max_by_key(|m| m.count_ones()).unwrap();
    let v = (xy ^ mode).count_ones();
    let u = rz.count_ones(); // normalize the z majority to zero
    if v < p + u {
        return [0, 0, take(mode, (t + p).saturating_sub(2 * v))];
    }
    let counts = votes.map(u32::count_ones);
    let [nx, ny] = [1, 2].map(|axis| {
        let mut need = 0;
        for i in 0..4 {
            let (a, b) = (counts[i], counts[i ^ axis]);
            if a.min(b) >= p + u {
                need = need.max(a + b + 1 - 2 * (p + u));
            }
        }
        need
    });
    let fresh = z ^ rz;
    let mut last = [take(fresh, nx) & !x, take(fresh, ny), 0];
    let paid = x & z;
    if paid != 0 && nx + ny > t + p + 1 {
        // Both neighbors of the modal corner have exhausted their budgets.
        let agrees = (rx & paid != 0) == (rx & mode != 0);
        last[usize::from(!agrees)] = 0;
    }
    last
}

// Independent of the voting rule: compare the eight possible truths,
// charging every conflicting domain once, across all coordinates.
fn conflicts(first: Masks, reply: Masks) -> [u32; 8] {
    std::array::from_fn(|i| {
        let mut mask = 0;
        for axis in 0..3 {
            let expected = if i & (1 << axis) != 0 { first[axis] } else { 0 };
            mask |= expected ^ reply[axis];
        }
        mask
    })
}

fn bill(t: u32, first: Masks, reply: Masks) -> u32 {
    let bad = conflicts(first, reply);
    if bad.iter().all(|m| m.count_ones() > t) {
        return 0;
    }
    let last = follow(t, first, reply);
    let mut cost = 0;
    for axis in 0..3 {
        assert_eq!(last[axis] & (first[axis] | !low(2 * t + 1)), 0);
        cost += first[axis].count_ones() + last[axis].count_ones();
    }
    for i in [0, 3, 5, 6] {
        for diff in [1, 2, 4, 7] {
            let (a, b) = (bad[i], bad[i ^ diff]);
            if a.count_ones().max(b.count_ones()) <= t {
                let separating = match diff {
                    1 => last[0],
                    2 => last[1],
                    4 => last[2],
                    _ => last[0] | last[1] | last[2],
                };
                let new = (separating & !(a | b)).count_ones();
                assert!(new + a.count_ones() + b.count_ones() > 2 * t);
            }
        }
    }
    cost
}

fn worst(t: u32, p: u32, prepay: bool) -> u32 {
    let xy = low(t + p);
    let z = low(2 * t + 1) ^ xy;
    let paid = if prepay { 1 << (2 * t) } else { 0 };
    let first = [xy | paid, xy, z];
    let mut peak = 0;
    // Three cuts give the four xy vote classes. Only the prepaid source
    // breaks permutation symmetry inside the z bank.
    for a in 0..=t + p {
        for b in a..=t + p {
            for c in b..=t + p {
                let x = low(a) ^ low(b) ^ low(c) ^ xy;
                let y = low(b) ^ xy;
                for u in 0..=z.count_ones() / 2 {
                    let minority = low(u) << (t + p);
                    peak = peak.max(bill(t, first, [x, y, minority]));
                    if prepay {
                        peak = peak.max(bill(t, first, [x | paid, y, minority]));
                        if u > 0 {
                            let split = take(z, u);
                            peak = peak.max(bill(t, first, [x, y, split]));
                            peak = peak.max(bill(t, first, [x | paid, y, split]));
                        }
                    }
                }
            }
        }
    }
    peak
}

#[test]
fn phase_purchase_prepaid_sign_beats_every_symmetric_block_every_fifth_budget() {
    assert_eq!(bill(0, [1, 1, 0], [0; 3]), optimum(0));
    for t in 1..=11 {
        let symmetric = (1..=t).map(|p| worst(t, p, false)).min().unwrap();
        assert_eq!(symmetric, optimum(t) + u32::from(t % 5 == 0));
        assert_eq!(worst(t, t.div_ceil(5), t % 5 == 0), optimum(t));
    }
}

#[test]
fn phase_purchase_prepaid_stamp_is_not_always_fresh() {
    let xy = low(6);
    let paid = 1 << 10;
    let z = low(11) ^ xy;
    let first = [xy | paid, xy, z];
    let narrow = |m: u32| u16::try_from(m).unwrap();
    for (reply, extra) in [
        ([0; 3], 6),
        ([1 << 4, 1 << 5, 0], 4),        // x excludes the x neighbor
        ([1 << 4 | paid, 1 << 5, 0], 3), // x excludes the y neighbor
        ([3 << 3, 1 << 5, 0], 6),        // one below the two-axis peak
        ([3 << 4, 0, paid], 3),          // x bought from a known z liar
    ] {
        let mut last = follow(5, first, reply);
        assert_eq!(bill(5, first, reply), 18 + extra);
        let accepts = |order: Masks| {
            literal_suffices(5, first.map(narrow), reply.map(narrow), order.map(narrow))
        };
        assert!(accepts(last));
        if reply[2] == paid {
            last[0] &= last[0] - 1;
            assert!(!accepts(last));
        }
    }
}
