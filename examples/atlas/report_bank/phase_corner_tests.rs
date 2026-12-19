//! Normalize the modal xy to 00, with at least as many 10 as 01 votes.
use super::{Masks, conflicts, low, take};

fn subsets(mask: u32) -> impl Iterator<Item = u32> {
    std::iter::successors(Some(mask), move |&s| (s != 0).then(|| (s - 1) & mask))
}

fn receipts(order: Masks) -> u32 {
    order.into_iter().map(u32::count_ones).sum()
}

fn combine(left: Masks, right: Masks) -> Masks {
    std::array::from_fn(|i| left[i] | right[i])
}

// The first t+1 suppliers give the four corner counts, in order 00,10,01,11.
fn opening([a, b, e, d]: [u32; 4]) -> Masks {
    let diagonal = low(a + b + e + d) ^ low(a + b + e);
    let x = low(a + b) ^ low(a);
    let y = low(a + b + e) ^ low(a + b);
    [x | diagonal, y | diagonal, 0]
}

fn middle([a, b, e, d]: [u32; 4]) -> Masks {
    let t = a + b + e + d - 1;
    let x = (b + e).saturating_sub(1);
    let z = (a + d.max(e).max(1) - 1).min(t);
    // Fill the untouched bank from opposite ends, even if overlap is necessary.
    [low(x) << (2 * t + 1 - x), 0, low(z) << (t + 1)]
}

fn finish(t: u32, prior: Masks, reply: Masks) -> Option<Masks> {
    let bad = conflicts(prior, reply);
    let live = |i: usize| bad[i].count_ones() <= t;
    let mut last = [0; 3];
    let mut seen = false;
    for i in (0..8).filter(|&i| live(i)) {
        seen = true;
        for j in (0..i).filter(|&j| live(j)) {
            let diff = i ^ j;
            assert!(diff <= 4, "two z values must agree on xy");
            assert_ne!((i & 3, j & 3), (2, 1));
            if diff.is_power_of_two() {
                let axis = diff.trailing_zeros() as usize;
                assert_eq!(last[axis], 0, "at most one surviving edge per axis");
                let fresh = low(2 * t + 1) & !(bad[i] | bad[j] | prior[axis]);
                let need = 2 * t + 1 - bad[i].count_ones() - bad[j].count_ones();
                last[axis] = take(fresh, need);
            }
        }
    }
    seen.then_some(last)
}

// Enumerate final answers. A truth survives iff one fixed set of at most t
// suppliers covers all its disagreements on the combined physical tape.
fn check(t: u32, prefix: Masks, order: Masks) {
    let xy = low(t + 1);
    let prior = combine([xy, xy, 0], order);
    let fresh = low(2 * t + 1) ^ xy;
    assert_eq!((order[0] | order[2]) & !fresh, 0);
    assert_eq!(order[1], 0);
    for x in subsets(order[0]) {
        for z in subsets(order[2]) {
            let reply = combine(prefix, [x, 0, z]);
            let Some(last) = finish(t, prior, reply) else {
                continue;
            };
            let all = combine(prior, last);
            assert_eq!(receipts(all), receipts(prior) + receipts(last));
            assert!(receipts(all) <= 4 * t + 3);
            for sx in subsets(last[0]) {
                for sy in subsets(last[1]) {
                    for sz in subsets(last[2]) {
                        let tape = combine(reply, [sx, sy, sz]);
                        let mut products = 0_u8;
                        for (i, bad) in conflicts(all, tape).into_iter().enumerate() {
                            if bad.count_ones() <= t {
                                products |= 1 << (i.count_ones() % 2);
                            }
                        }
                        assert_ne!(products, 3);
                    }
                }
            }
        }
    }
}

#[test]
fn phase_purchase_three_orders_cover_every_corner_and_middle_reply() {
    for t in 0..=8 {
        for a in 1..=t + 1 {
            for b in 0..=a.min(t + 1 - a) {
                for e in 0..=b.min(t + 1 - a - b) {
                    let d = t + 1 - a - b - e;
                    if d <= a {
                        let counts = [a, b, e, d];
                        let prefix = opening(counts);
                        check(t, prefix, middle(counts));
                        if d == 0 && e > 0 {
                            // With both neighbors present one may also nest x in a longer z order.
                            check(
                                t,
                                prefix,
                                [low(b + e - 1) << (t + 1), 0, low(a + b - 1) << (t + 1)],
                            );
                        }
                    }
                }
            }
        }
    }
}

// Minimum order separating 000 from each one-bit alternative. They agree
// on the other axes, which can therefore always be answered identically.
fn literal_minima(t: u32, prior: Masks, reply: Masks) -> Masks {
    std::array::from_fn(|axis| {
        let available = low(2 * t + 1) & !prior[axis];
        subsets(available)
            .filter(|&order| {
                let mut all = prior;
                all[axis] |= order;
                subsets(order).all(|answer| {
                    let mut tape = reply;
                    tape[axis] |= answer;
                    let bad = conflicts(all, tape);
                    bad[0].count_ones() > t || bad[1 << axis].count_ones() > t
                })
            })
            .map(u32::count_ones)
            .min()
            .unwrap()
    })
}

#[test]
fn phase_purchase_two_simultaneous_disputes_break_the_modal_middle() {
    for t in [8, 10] {
        let counts = [t - 2, 2, 1, 0];
        let first = [low(t + 1), low(t + 1), 0];
        let prefix = opening(counts);
        let z = low(t - 2) << (t + 1);
        let unanimous = combine(first, [0, 0, z]);
        assert_eq!(literal_minima(t, unanimous, prefix), [t - 1, t - 2, 0]);
        assert!(receipts(unanimous) + 2 * t - 3 > 4 * t + 3);

        // One joint supplier reports the larger neighbor, another flips z.
        // At t=10 even ordering just x at these two sites loses to spreading it.
        let joint = low(2) << (t + 1);
        let y = if t == 8 { joint } else { 0 };
        let prior = combine(first, [joint, y, z]);
        let reply = combine(prefix, [1 << (t + 1), 0, 2 << (t + 1)]);
        assert_eq!(literal_minima(t, prior, reply), [t - 4, 0, t - 4]);
        assert!(receipts(prior) + 2 * (t - 4) > 4 * t + 3);
        check(t, prefix, middle(counts));
    }
}

#[test]
fn phase_purchase_a_split_can_make_the_extra_axis_redundant() {
    let counts = [3, 1, 1, 0];
    let [x, _, z] = middle(counts);
    let reply = combine(opening(counts), [0, 0, 1 << 5]);
    for (extra, expected) in [(0, 15), (x, 16)] {
        let prior = [low(5) | extra, low(5), z];
        let last = finish(4, prior, reply).unwrap();
        assert_eq!(receipts(prior) + receipts(last), expected);
        assert_eq!(last.map(u32::count_ones), literal_minima(4, prior, reply));
    }
}
