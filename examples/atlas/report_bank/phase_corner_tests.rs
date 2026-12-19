//! Normalize the modal xy to 00, with at least as many 10 as 01 votes.
use super::source_mask as low;
use super::*;

// The first t+1 suppliers give the four corner counts, in order 00,10,01,11.
fn opening([a, b, e, d]: [u32; 4]) -> Triple {
    let diagonal = low(a + b + e + d) ^ low(a + b + e);
    let x = low(a + b) ^ low(a);
    let y = low(a + b + e) ^ low(a + b);
    [x | diagonal, y | diagonal, 0]
}

fn middle([a, b, e, d]: [u32; 4]) -> Triple {
    let t = a + b + e + d - 1;
    let x = (b + e).saturating_sub(1);
    let z = (a + d.max(e).max(1) - 1).min(t);
    // Fill the untouched bank from opposite ends, even if overlap is necessary.
    [low(x) << (2 * t + 1 - x), 0, low(z) << (t + 1)]
}

// Check the additional geometric claim of the spread and nested orders.
// The modal control need not isolate z: even antipodes can survive it.
fn check_edges(t: u32, bad: [u32; 8]) {
    let live = |i: usize| bad[i].count_ones() <= t;
    let mut edges = 0;
    for i in (0..8).filter(|&i| live(i)) {
        for j in (0..i).filter(|&j| live(j)) {
            let diff = i ^ j;
            assert!(diff <= 4, "two z values must agree on xy");
            assert_ne!((i & 3, j & 3), (2, 1));
            if diff.is_power_of_two() {
                assert_eq!(edges & diff, 0, "at most one surviving edge per axis");
                edges |= diff;
            }
        }
    }
}

// Enumerate final answers. A truth survives iff one fixed set of at most t
// suppliers covers all its disagreements on the combined physical tape.
fn check(t: u32, prefix: Triple, order: Triple, isolates_z: bool) {
    let xy = low(t + 1);
    let first = [xy, xy, 0];
    let prior = joined(first, order);
    let menu = low(2 * t + 1);
    assert_eq!(count(prior), count(first) + count(order));
    assert_eq!(joined(prior, [menu; 3]), [menu; 3]);
    assert_eq!(order[1], 0);
    if isolates_z {
        assert_eq!(order[2] & xy, 0);
    }
    for answer in replies(order) {
        let reply = joined(prefix, answer);
        let bad = conflicts(prior, reply);
        if bad.iter().all(|b| b.count_ones() > t) {
            continue;
        }
        if isolates_z {
            check_edges(t, bad);
        }
        let last = single_flips(prior, bad, t);
        let all = joined(prior, last);
        assert_eq!(count(all), count(prior) + count(last));
        assert!(count(all) <= 4 * t + 3);
        assert!(separates_all(bad, last, t));
        for suffix in replies(last) {
            let mut products = 0_u8;
            for (i, bad) in conflicts(all, joined(reply, suffix))
                .into_iter()
                .enumerate()
            {
                if bad.count_ones() <= t {
                    products |= 1 << (i.count_ones() % 2);
                }
            }
            assert_ne!(products, 3);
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
                        check(t, prefix, middle(counts), true);
                        if t == FAULTS {
                            check(t, prefix, three_waves::middle(prefix), false);
                        }
                        if d == 0 && e > 0 {
                            // With both neighbors present one may also nest x in a longer z order.
                            check(
                                t,
                                prefix,
                                [low(b + e - 1) << (t + 1), 0, low(a + b - 1) << (t + 1)],
                                true,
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
fn literal_minima(t: u32, prior: Triple, reply: Triple) -> [u32; 3] {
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
        let unanimous = joined(first, [0, 0, z]);
        assert_eq!(literal_minima(t, unanimous, prefix), [t - 1, t - 2, 0]);
        assert!(count(unanimous) + 2 * t - 3 > 4 * t + 3);

        // One joint supplier reports the larger neighbor, another flips z.
        // At t=10 even ordering just x at these two sites loses to spreading it.
        let joint = low(2) << (t + 1);
        let y = if t == 8 { joint } else { 0 };
        let prior = joined(first, [joint, y, z]);
        let reply = joined(prefix, [1 << (t + 1), 0, 2 << (t + 1)]);
        assert_eq!(literal_minima(t, prior, reply), [t - 4, 0, t - 4]);
        assert!(count(prior) + 2 * (t - 4) > 4 * t + 3);
        check(t, prefix, middle(counts), true);
    }
}

#[test]
fn phase_purchase_a_split_can_make_the_extra_axis_redundant() {
    let counts = [3, 1, 1, 0];
    let [x, _, z] = middle(counts);
    let reply = joined(opening(counts), [0, 0, 1 << 5]);
    for (extra, expected) in [(0, 15), (x, 16)] {
        let prior = [low(5) | extra, low(5), z];
        let last = single_flips(prior, conflicts(prior, reply), 4);
        assert_eq!(count(prior) + count(last), expected);
        assert_eq!(last.map(u32::count_ones), literal_minima(4, prior, reply));
    }
}
