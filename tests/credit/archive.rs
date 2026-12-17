//! An early read must leave enough suffixes for every possible original.
use morph::credit::{Credit, Share};

const D: u128 = 1 << 64;
const P: u128 = (D - 1) / 3;

#[test]
fn the_same_label_does_not_extend_its_promise() {
    let third = Share::of(1, 2).unwrap();
    let cut = |n| Credit::from_bits(0).grant(n, third).1.bits().wrapping_neg();
    let mut cuts = [0, cut(1), cut(2), cut(3)];
    cuts[..3].sort_unstable();
    let word = 1;
    assert_eq!(cuts[..3].partition_point(|&x| x <= word), 1);
    let restored = cuts[0];
    cuts.sort_unstable();
    assert_eq!(cuts[0], restored);
    assert_eq!(cuts.partition_point(|&x| x <= word), 2);
    let paid = [restored, word].map(|b| {
        let (first, c) = Credit::from_bits(b).grant(2, third);
        (first, c.grant(1, third).0)
    });
    assert_eq!(paid, [(0, 0), (0, 1)]);
}

#[cfg(feature = "experimental-grants")]
#[test]
fn credit_range_reads_the_opening_but_only_the_last_winner_is_needed_to_continue() {
    use morph::experimental::grants::CreditRange;

    // Every eight-bit prefix, with both extreme suffixes.
    for prefix in 0..256_u64 {
        for suffix in [0, (1 << 56) - 1] {
            let word = (prefix << 56) | suffix;
            let mut issuer = Credit::from_bits(word);
            let mut range =
                CreditRange::new(Credit::from_bits(0), Credit::from_bits(u64::MAX)).unwrap();
            let mut last = 0;
            for bit in (0..64).rev() {
                let width = 1_u64 << bit;
                let p = if last == 0 {
                    width
                } else {
                    width.wrapping_neg()
                };
                let share = range.share_for_cut(width).unwrap();
                assert_eq!(share.numerator(), u128::from(p));
                let (paid, next) = issuer.grant(1, share);
                issuer = next;
                assert_eq!(paid, word >> bit & 1);
                let quote = range.grant(1, share);
                assert_eq!(quote.certain(), None);
                range = quote.after(paid).unwrap();
                last = paid;
                let low = if last == 1 { 0 } else { width.wrapping_neg() };
                let (a, b) = range.bounds();
                assert_eq!((a.bits(), b.bits()), (low, low + (width - 1)));
                assert_eq!(issuer.bits(), low | (word & (width - 1)));
            }
            assert_eq!(range.share_for_cut(1), None);
            let third = Share::of(1, 2).unwrap();
            assert_eq!(range.grant(1, third).certain().unwrap().0, 1 - last);
        }
    }
}

#[cfg(feature = "experimental-grants")]
#[test]
fn credit_range_prices_can_change_after_every_receipt() {
    use morph::experimental::grants::CreditRange;

    // Independent deadline check: every quote must admit some affordable cut.
    // One opening needs no receipt. Try one cell beyond the promised size.
    let mut capacity = [1_usize; 15];
    for t in 3..=14 {
        capacity[t] = capacity[t - 2] + capacity[t - 3];
    }
    for reserve in [0, 2] {
        let mut fits = [[false; 39]; 17];
        for t in 0..=14 + reserve {
            fits[t][1] = true;
            for n in 2..=38 {
                fits[t][n] = [(2, 3), (1, 5)].into_iter().all(|(a, b)| {
                    if b > t {
                        return b == 5 && reserve == 0;
                    }
                    (1..n).any(|k| fits[t - a][k] && fits[t - b][n - k])
                });
                assert_eq!(fits[t][n], n <= capacity[t.saturating_sub(reserve)]);
            }
        }
    }

    // Follow both routes to the same three groups, then finish the search.
    const U: u64 = 1 << 58;
    let initial = CreditRange::new(Credit::from_bits(0), Credit::from_bits(37 * U - 1)).unwrap();
    for first in [(3, 2), (1, 5)] {
        for cell in 0..37 {
            for tail in [0, U - 1] {
                let mut issuer = Credit::from_bits(cell * U + tail);
                let mut range = initial;
                let mut base = 0;
                let mut t = 14;
                while capacity[t] > 1 {
                    let grouping = t >= 12;
                    let (b, a) = match t {
                        14 => first,
                        12 | 13 => (2, 3),
                        5..=11 if t % 2 == 1 => (5, 1),
                        _ => (3, 2),
                    };
                    let k = capacity[t - b] as u64;
                    let share = range.share_for_cut(k * U).unwrap();
                    let (paid, next) = issuer.grant(1, share);
                    issuer = next;
                    range = range.grant(1, share).after(paid).unwrap();
                    base += paid * k;
                    t -= if paid == 0 { b } else { a };
                    let (low, high) = range.bounds();
                    assert_eq!(high.bits() - low.bits() + 1, capacity[t] as u64 * U);
                    assert_eq!(issuer.bits() - low.bits(), (cell - base) * U + tail);
                    if grouping && t < 12 {
                        let arrival = match cell {
                            0..16 => (0, 3),
                            16..28 => (16, 4),
                            _ => (28, 5),
                        };
                        assert_eq!((base, 14 - t), arrival);
                    }
                }
                assert_eq!(base, cell);
            }
        }
    }
}

#[cfg(feature = "experimental-grants")]
#[test]
fn credit_range_two_plastic_routes_rejoin_on_the_next_relative_cut() {
    use morph::experimental::grants::CreditRange;

    // One rung unit is 1/64 of the word space. Keep the within-unit bits.
    const U: u64 = 1 << 58;
    let range =
        |low, high| CreditRange::new(Credit::from_bits(low), Credit::from_bits(high)).unwrap();
    let initial = range(0, 37 * U - 1);
    let top = range(52 * U, u64::MAX);
    let bottom = range(0, 12 * U - 1);
    let half = Share::of(1, 1).unwrap();
    assert_eq!(top.grant(1, half).certain().unwrap().0, 1);
    assert_eq!(bottom.grant(1, half).certain().unwrap().0, 0);
    for side in [top, bottom] {
        assert_eq!(side.share_for_cut(0), None);
        assert_eq!(side.share_for_cut(12 * U), None);
    }

    let route = |word, cuts: [u64; 2], winners: [u64; 2]| {
        let mut issuer = Credit::from_bits(word);
        let mut possible = initial;
        for (k, winner) in cuts.into_iter().zip(winners) {
            let share = possible.share_for_cut(k * U).unwrap();
            let (paid, next) = issuer.grant(1, share);
            assert_eq!(paid, winner);
            issuer = next;
            possible = possible.grant(1, share).after(paid).unwrap();
        }
        (issuer, possible)
    };
    let high_offer = top.share_for_cut(7 * U).unwrap();
    let low_offer = bottom.share_for_cut(7 * U).unwrap();
    assert_eq!(high_offer, Share::of(5, 59).unwrap());
    assert_eq!(low_offer, Share::of(57, 7).unwrap());
    assert_eq!(top.grant(1, high_offer), bottom.grant(1, low_offer));
    for i in 0..12 {
        for tail in [0, U - 1] {
            let x = i * U + tail;
            let opening = 16 * U + x;
            let (a, left) = route(opening, [16, 12], [1, 0]);
            let (b, right) = route(opening, [28, 16], [0, 1]);
            assert_eq!((left, right), (top, bottom));
            assert_eq!((a.bits(), b.bits()), (52 * U + x, x));
            // Equal closing words alone can hide a different winner.
            assert_eq!(a.grant(1, Share::of(12, 52).unwrap()), (1, b));
            assert_eq!(b.grant(1, Share::NOTHING), (0, b));
            let agreed = a.grant(1, high_offer);
            assert_eq!(agreed, b.grant(1, low_offer));
            assert_eq!(agreed.0, u64::from(i >= 7));
            assert_eq!(agreed.1.bits(), x.wrapping_sub(7 * U));
        }
    }
}

#[cfg(feature = "experimental-grants")]
#[test]
fn credit_range_fixed_eighths_need_seven_reports() {
    use morph::experimental::grants::CreditRange;

    let eighth = Share::of(1, 7).unwrap();
    for prefix in 0..8_u64 {
        let mut range =
            CreditRange::new(Credit::from_bits(0), Credit::from_bits(u64::MAX)).unwrap();
        for report in 1..=7 {
            let quote = range.grant(1, eighth);
            // Prefixes 000 and 001 have the same first six reports.
            if prefix <= 1 && report == 7 {
                assert_eq!(quote.certain(), None);
            }
            range = quote.after(u64::from(report + prefix == 8)).unwrap();
        }
        let (low, high) = range.bounds();
        let cell = (prefix + 7) % 8;
        assert_eq!(low.bits(), cell << 61);
        assert_eq!(high.bits(), low.bits() + ((1 << 61) - 1));
    }
}

#[test]
fn one_odd_cut_needs_the_last_bit_only_twice() {
    let third = Share::of(1, 2).unwrap();
    let pay = |w| Credit::from_bits(w).grant(1, third).0;
    let (mut lo, mut hi) = (0, u64::MAX);
    let mut reads = 0u128;
    while lo < hi {
        // Only the half with different endpoint payments needs another bit.
        assert_eq!((pay(lo), pay(hi)), (0, 1));
        reads += u128::from(hi - lo) + 1;
        let mid = lo.midpoint(hi);
        match (pay(mid), pay(mid + 1)) {
            (0, 0) => lo = mid + 1,
            (1, 1) => hi = mid,
            (0, 1) => break,
            _ => unreachable!(),
        }
    }
    assert_eq!(hi - lo, 1);
    assert_eq!(reads, 2 * D - 2);
}

#[test]
fn packing_the_middle_cell_first_saves_a_read_on_half_the_words() {
    let menu = [Share::of(1, 3).unwrap(), Share::of(3, 1).unwrap()];
    let both = [0, 1, 2, 3].map(|q| {
        let [a, b] = menu.map(|s| Credit::from_bits(q << 62).grant(1, s).0);
        (a, b)
    });
    let quarter = menu[0];
    let half = Share::of(1, 1).unwrap();
    let tapes = [quarter, half].map(|second| {
        [0, 1, 2, 3].map(|q| {
            let (a, c) = Credit::from_bits(q << 62).grant(1, quarter);
            (a, c.grant(1, second).0)
        })
    });
    assert_eq!(tapes[0], [(0, 0), (0, 0), (0, 1), (1, 0)]);
    assert_eq!(tapes[1], [(0, 0), (0, 1), (0, 1), (1, 0)]);
    // The three ways to split quarters into halves. Neither tape's
    // homogeneous pair can share a prefix with the other's.
    for (order, reads) in [
        ([0, 1, 2, 3], [8, 6, 8]),
        ([0, 2, 1, 3], [8, 8, 8]),
        ([1, 2, 0, 3], [6, 8, 6]),
    ] {
        let cost = |rows: [(u64, u64); 4]| {
            4 + 2 * order
                .chunks_exact(2)
                .filter(|p| rows[p[0]] != rows[p[1]])
                .count()
        };
        assert_eq!([cost(both), cost(tapes[0]), cost(tapes[1])], reads);
    }
}

// Each child returns blocks in increasing order of size. Merge the two
// lists: equal neighbours form the next size, leaving an odd one first.
fn pack(rows: &mut [u8]) {
    if rows.len() == 1 {
        return;
    }
    let split = 1 << (rows[0] ^ rows[rows.len() - 1]).ilog2();
    let mut left = rows.partition_point(|r| r & split == 0);
    let mut right = rows.len() - left;
    pack(&mut rows[..left]);
    pack(&mut rows[left..]);
    while left != 0 && right != 0 {
        if left.trailing_zeros() <= right.trailing_zeros() {
            left &= left - 1;
        } else {
            let start = rows.len() - left - right;
            let size = 1 << right.trailing_zeros();
            rows[start..start + left + size].rotate_right(size);
            right -= size;
        }
    }
}

#[test]
fn one_order_settles_every_horizon_at_every_depth() {
    for mut rank in 0..5040 {
        let mut cuts = [1, 2, 3, 4, 5, 6, 7];
        let mut previous = 0;
        let mut openings = [0, 1, 2, 3, 4, 5, 6, 7].map(|q| Credit::from_bits(q << 61));
        let mut rows = [0u8; 8];
        for n in (1..=7).rev() {
            cuts.swap(n - 1, rank % n);
            rank /= n;
            let cut = cuts[n - 1];
            let p = (previous + 8 - cut) % 8;
            previous = cut;
            let share = Share::of(p, 8 - p).unwrap();
            for (c, row) in openings.iter_mut().zip(&mut rows) {
                let (a, next) = c.grant(1, share);
                *c = next;
                *row = 2 * *row + a as u8;
            }
        }
        let mut order = rows;
        pack(&mut order);
        for skip in 0..7 {
            let same = |a: &u8, b: &u8| a >> skip == b >> skip;
            for size in [2, 4, 8] {
                let bound: usize = rows.chunk_by(same).map(|cell| cell.len() / size).sum();
                let pure = order
                    .chunks_exact(size)
                    .filter(|block| block.iter().all(|x| same(x, &block[0])));
                assert_eq!(pure.count(), bound);
            }
        }
        order.sort_unstable();
        assert_eq!(order, rows);
    }
}

#[test]
fn a_shift_can_split_even_a_scattered_prefix() {
    // Choose every possible group of B words out of 16. Generate the
    // shifted cuts by advancing the credit, not from their predicted span.
    for g in [1, 2] {
        let shifts = [0, 1, 2, 3].map(|delay| {
            let mut cuts = 0u32;
            let mut credit = Credit::from_bits(0);
            for i in 0..7 {
                let p = if i < delay { g } else { 4 * g };
                credit = credit.grant(1, Share::of(p, 16 - p).unwrap()).1;
                cuts |= 1 << (credit.bits().wrapping_neg() >> 60);
            }
            cuts
        });
        for group in 1u32..1 << 16 {
            let size = group.count_ones();
            if size != 2 * g as u32 && size != 4 * g as u32 {
                continue;
            }
            // A cut strictly after the minimum and no later than the maximum.
            let span = (2u32 << group.ilog2()) - (2u32 << group.trailing_zeros());
            let split = shifts.iter().filter(|&&cuts| cuts & span != 0).count();
            assert!(split >= (size / g as u32 - 1) as usize);
        }
    }
    let l = 1u128 << 18;
    let m = 1u128 << 19;
    assert!(l - 1 + m - 1 <= 1_000_000);
    assert!(1_000_000 * (20 * m + 18 * l) < 111 * l * m);
}

// With k cuts, only the last interval in each nonempty run can still split.
fn lengths(k: u128) -> [u128; 3] {
    [k.div_ceil(3), k / 3, (k + 1) / 3]
}

#[test]
fn a_million_thirds_reward_early_stops_but_zero_waits() {
    let total = lengths(D);
    let tail = lengths(1_000_001);
    let mut bytes = [0; 2];
    for depth in [0, 2, 8, 16, 24, 32, 40, 48, 56] {
        let b = D >> depth;
        let mut settled = [0; 2];
        let mut end = 0;
        for i in 0..3 {
            // Only the last cell in each run can contain a whole block.
            let start = end + tail[i] - 1;
            end += total[i];
            settled[0] += (end / b).saturating_sub(start.div_ceil(b)) * b;
            settled[1] += (end - start) / b * b;
        }
        if depth == 2 {
            assert_eq!(settled, [D / 4, 3 * D / 4]);
        }
        if depth % 8 == 0 {
            for i in 0..2 {
                bytes[i] += D - settled[i];
            }
        }
    }
    assert_eq!(
        bytes.map(|v| (v * 1_000_000 + D / 2) / D),
        [1_011_765, 1_003_922]
    );

    // At depth 62 the one mixed block must take one from each cell.
    let third = Share::of(1, 2).unwrap();
    let cuts = [0, 3, 2, 1].map(|n| Credit::from_bits(0).grant(n, third).1.bits().wrapping_neg());
    assert_eq!(cuts, [0, 1, (P + 1) as u64, (2 * P + 1) as u64]);
    let [a, b, c, d] = cuts.map(u128::from);
    assert_eq!([b - a, c - b, d - c, D - d].map(|x| x % 4), [1; 4]);
    let first = |w| Credit::from_bits(w).grant(1, third).0;
    assert_eq!(cuts.map(first), [0, 0, 0, 1]);
    assert_eq!(first((1 << 63) - 1), first(0));
}

#[test]
fn a_single_million_payment_stop_needs_twenty_one_bits_of_sixty_five() {
    let slots = |read: u32| {
        let block = 1u128 << (65 - read);
        let total = lengths(D);
        let mut needed = 0;
        for (i, n) in lengths(1_000_001).into_iter().enumerate() {
            needed += n - 1 + (total[i] - n + 1).div_ceil(block);
        }
        needed
    };
    assert_eq!(slots(20), 1_524_287);
    assert_eq!(slots(21), 2_048_576);
    assert!(slots(20) > 1 << 20 && slots(21) <= 1 << 21);
}

// Count requests from the leaves up. Each new singleton needs one slot.
fn roots(t: u32) -> u128 {
    let mut last = lengths(D);
    let mut children = lengths(1 << t);
    for i in 0..3 {
        last[i] -= children[i] - 1;
    }
    for j in (2..t).rev() {
        let parents = lengths(1 << j);
        for i in 0..3 {
            last[i] = (last[i] + children[i] - parents[i]).div_ceil(2);
        }
        children = parents;
    }
    // Four cells starting at 0, 1, P+1, 2P+1 collapse to two at 0 and 2P+1.
    let left = (1 + last[0] + last[1]).div_ceil(2);
    (left + last[2].div_ceil(2)).div_ceil(2)
}

// Independent construction in word order. Group cuts by the first level
// admitting them: offer n = 3i + residue first appears when n < 2^j.
fn place(t: u32, mut visit: impl FnMut(u128, u128, u128, u128)) -> u128 {
    let mut free = 0u128;
    for (base, residue) in [(0, 0), (P + 1, 2), (2 * P + 1, 1)] {
        let mut first = 0;
        for j in 0..=64 {
            let end = (1u128 << j).saturating_sub(residue).div_ceil(3);
            if end > first {
                let stride = 1u128 << t.saturating_sub(j);
                let rank = free.next_multiple_of(stride);
                visit(base + first, rank, stride, end - first);
                free = rank + (end - first - 1) * stride + 1;
                first = end;
            }
        }
    }
    free
}

#[test]
fn sorted_records_attain_the_binary_capacity_bound() {
    let third = Share::of(1, 2).unwrap();
    for (stored, extra, need) in [
        (65, 6, 61),
        (65, 5, 45),
        (68, 5, 33),
        (69, 5, 32),
        (68, 4, 32),
    ] {
        let t = stored - extra;
        let mut next = 0;
        let mut previous = None;
        let free = place(t, |start, rank, stride, count| {
            assert_eq!(start, next);
            next += count;
            for i in [0, count - 1] {
                let word = start + i;
                let code = rank + i * stride;
                if word == 0 {
                    continue;
                }
                // The first separating offer is n = 3*word mod D. Check the
                // prefix boundary and the payment on both sides of that cut.
                let n = (3 * word % D) as u64;
                let unread = t.saturating_sub(n.ilog2() + 1);
                let before = if i == 0 {
                    previous.unwrap()
                } else {
                    code - stride
                };
                assert!(before >> unread < code >> unread);
                let paid = [word - 1, word].map(|w| {
                    let (a, c) = Credit::from_bits(w as u64).grant(n - 1, third);
                    (a, c.grant(1, third).0)
                });
                assert_eq!(paid, [(paid[0].0, 0), (paid[0].0, 1)]);
            }
            previous = Some(rank + (count - 1) * stride);
        });
        assert_eq!(next, D);
        assert_eq!(roots(t), need);
        assert_eq!(free.div_ceil(1 << t), need);
        assert_eq!(free <= 1 << stored, need <= 1 << extra);
    }
}
