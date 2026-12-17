//! A representative promises the same payments, not the same closing word.
use morph::credit::{Credit, Share};
use morph::partition::Partition;

#[test]
fn a_repeated_word_can_point_to_opposite_next_winners() {
    let quarter = Share::of(1, 3).unwrap();
    let rest = Share::of(3, 1).unwrap();
    let (first, after_one) = Credit::EVEN.grant(1, quarter);
    let (_, after_two) = after_one.grant(1, rest);
    assert_eq!(after_two, Credit::EVEN);
    assert_eq!([first, after_two.grant(1, rest).0], [0, 1]);
}

#[test]
fn two_auditors_query_one_opening_or_commit_two_grants() {
    // Four aligned words. Threshold zero gives ALL; the padded threshold
    // four gives NOTHING, so the last differences also use real grants.
    let cuts = [0, 1, 2, 3, 4].map(|h| Share::of(4 - h, h).unwrap());
    for b in 0..4 {
        let opening = Credit::from_bits((b as u64) << 62);
        let paid = cuts.map(|share| opening.grant(1, share).0 as i32);
        let high = (b >> 1) as i32;
        let low = (b & 1) as i32;
        assert_eq!(paid[2], high);
        assert_eq!(paid[3], high & low);
        let (_, after_half) = opening.grant(1, cuts[2]);
        assert_eq!(after_half.grant(1, cuts[1]).0, [1, 1, 0, 1][b]);

        let mut table = paid.map(|a| paid.map(|c| a * c));
        for h in 0..4 {
            let (first, next) = opening.grant(1, cuts[h]);
            for k in 0..4 {
                let (second, _) = next.grant(1, cuts[k]);
                assert_eq!(first * second, u64::from(b >= h + k));
                table[h][k] = table[h][k] - table[h + 1][k] - table[h][k + 1] + table[h + 1][k + 1];
                assert_eq!(table[h][k], i32::from(b == h && b == k));
            }
        }
        for h in (0..4).rev() {
            for k in (0..4).rev() {
                table[h][k] += table[h + 1][k] + table[h][k + 1] - table[h + 1][k + 1];
                assert_eq!(table[h][k], i32::from(b >= h.max(k)));
            }
        }
    }
}

#[test]
fn distinct_payment_histories_count_the_groups_not_the_largest_group() {
    // All three-offer tapes in quarters. The four aligned openings suffice
    // because no step can move a lower bit into a payment.
    for code in 0..125 {
        let tape = [1, 5, 25].map(|place| code / place % 5);
        let mut visits = [0; 4];
        let mut residue = 0;
        visits[0] = 1;
        for n in tape {
            residue = (residue + n) % 4;
            visits[residue] += 1;
        }

        let shares = tape.map(|n| Share::of(n as u64, 4 - n as u64).unwrap());
        let mut histories = 0u8;
        for start in 0..4 {
            let mut credit = Credit::from_bits(start << 62);
            let mut history = 0;
            let mut positions = [credit; 4];
            for (slot, share) in positions[1..].iter_mut().zip(shares) {
                let (winner, next) = credit.grant(1, share);
                history = 2 * history + winner;
                credit = next;
                *slot = next;
            }
            histories |= 1 << history;
            let most = positions.map(|c| positions.iter().filter(|&&p| p == c).count());
            assert_eq!(most.into_iter().max(), visits.into_iter().max());
        }
        let q = histories.count_ones() as usize;
        let m = visits.into_iter().max().unwrap();
        assert_eq!(q, visits.iter().filter(|&&n| n > 0).count());
        assert!(q * m >= 4);
        assert_eq!(q * m == 4, visits.iter().all(|&n| n == 0 || n == m));
    }
}

#[test]
fn a_third_recovers_the_cursor_only_with_a_known_opening() {
    let third = Share::of(1, 2).unwrap();
    let half = Share::of(1, 1).unwrap();
    for start in [Credit::EVEN, Credit::from_bits(u64::MAX)] {
        for position in [0, 1, 2, 3, 1 << 63, u64::MAX] {
            let (_, saved) = start.grant(position, third);
            let recovered = start.bits().wrapping_sub(saved.bits()).wrapping_mul(3);
            assert_eq!(recovered, position);

            let (_, saved) = start.grant(position, half);
            let lap = position / 2;
            assert_eq!(2 * lap + u64::from(saved != start), position);
        }
        let last = start.grant(u64::MAX, third).1;
        assert_eq!(last.grant(1, third).1, start);
    }

    // The same saved word fits position zero from EVEN or one from here.
    let other = Credit::from_bits(Credit::EVEN.bits() - third.numerator() as u64);
    assert_ne!(other, Credit::EVEN);
    assert_eq!(other.grant(1, third).1, Credit::EVEN);
}

#[test]
fn a_missing_reply_leaves_the_same_cursor_on_both_sides_of_delivery() -> std::io::Result<()> {
    use std::fs;
    use std::io::ErrorKind;
    use std::path::{Path, PathBuf};

    struct Scratch(PathBuf);
    impl Drop for Scratch {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    // Only entries under ledger count. Each staged file is already closed
    // and immutable. Linking publishes the whole decision without replacing
    // a concurrent winner. The payload for a single unit is its recipient.
    fn commit(proposal: &Path, entry: &Path) -> std::io::Result<u8> {
        match fs::hard_link(proposal, entry) {
            Ok(()) => {}
            Err(e) if e.kind() == ErrorKind::AlreadyExists => {}
            Err(e) => return Err(e),
        }
        let stored = fs::read(entry)?;
        if stored[0] != fs::read(proposal)?[0] {
            return Err(ErrorKind::InvalidInput.into());
        }
        Ok(stored[1])
    }

    let stamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let root = std::env::temp_dir().join(format!("morph-grant-{}-{stamp}", std::process::id()));
    fs::create_dir(&root)?;
    let root = Scratch(root);
    let third = Share::of(1, 2).unwrap();
    let (a, proposed) = Credit::EVEN.grant(1, third);
    assert_eq!(a, 0); // B, then A if the first grant stands.
    for committed in [false, true] {
        for first in ["fresh", "retry", "cancel"] {
            let run = root.0.join(format!("{committed}-{first}"));
            let ledger = run.join("ledger");
            fs::create_dir_all(&ledger)?;
            fs::write(run.join("pending"), proposed.bits().to_le_bytes())?;
            fs::write(run.join("send"), b"B+")?;
            if committed {
                fs::hard_link(run.join("send"), ledger.join("1"))?;
            }
            // Stop before publication or just after it, always before reply.
            // Reopen using only the same pending credit and the known tape.
            let bytes = fs::read(run.join("pending"))?;
            let saved = Credit::from_bits(u64::from_le_bytes(bytes.try_into().unwrap()));
            let position = Credit::EVEN
                .bits()
                .wrapping_sub(saved.bits())
                .wrapping_mul(3);
            assert_eq!(position, 1);
            let entry = ledger.join(position.to_string());
            if first == "fresh" {
                // Skip, then retry under a fresh ID. One loses, the other doubles.
                let count = || fs::read_dir(&ledger).unwrap().count();
                assert_eq!(count(), usize::from(committed));
                assert_eq!(commit(&run.join("send"), &ledger.join("2"))?, b'+');
                assert_eq!(count(), 1 + usize::from(committed));
                continue;
            }

            // Both requests are ready. Exercise both orders at the commit point.
            let retry = run.join("retry");
            let cancel = run.join("cancel");
            fs::write(&retry, b"B+")?;
            fs::write(&cancel, b"B-")?;
            let cancelled = first == "cancel" && !committed;
            let outcome = if cancelled { b'-' } else { b'+' };
            if first == "cancel" {
                assert_eq!(commit(&cancel, &entry)?, outcome);
            }
            let reply = commit(&retry, &entry)?;
            assert_eq!(reply, outcome);
            assert_eq!(commit(&cancel, &entry)?, outcome);
            assert_eq!(commit(&retry, &entry)?, outcome);
            let conflict = run.join("conflict");
            fs::write(&conflict, b"A+")?;
            assert_eq!(
                commit(&conflict, &entry).unwrap_err().kind(),
                ErrorKind::InvalidInput
            );
            assert_eq!(fs::read_dir(&ledger)?.count(), 1);
            assert_eq!(fs::read(&entry)?, [b'B', outcome]);

            let restored = if reply == b'+' { saved } else { Credit::EVEN };
            assert_eq!(restored.grant(1, third).0, u64::from(!cancelled));
            if cancelled {
                // Another offer to B repeats the arithmetic, not the offer ID.
                assert_eq!(restored.grant(1, third).1, saved);
                assert_eq!(commit(&retry, &entry)?, b'-');
                assert_eq!(commit(&retry, &ledger.join("2"))?, b'+');
            }
        }
    }
    Ok(())
}

#[test]
fn displayed_quarter_prices_the_right_to_change_the_next_offer() {
    let quarter = Share::of(1, 3).unwrap();
    let rest = Share::of(3, 1).unwrap();
    let center = Credit::EVEN.bits() + (1 << 62);
    let low = center - 256;
    let high = center + 512;
    let mut orders = [0; 2];
    let grid = |p: u64| Share::of(p, p.wrapping_neg()).unwrap();
    let (first, carry) = Credit::EVEN.grant(1, Share::NOTHING);
    for b in low - 1..=high + 1 {
        let (second, saved) = carry.grant(1, grid(b - Credit::EVEN.bits()));
        assert_eq!((first, second, saved.bits()), (0, 0, b));
        let displays_quarter = saved.owed() == 0.25;
        assert_eq!(displays_quarter, (low..=high).contains(&b));
        if !displays_quarter {
            continue;
        }

        let (x, next) = saved.grant(1, quarter);
        let (y, end) = next.grant(1, rest);
        assert_eq!((x + y, end), (1, saved));
        orders[x as usize] += 1;
        let index = b - low;
        assert_eq!(x == 0, index >> 8 == 0);
        if b > low {
            // This offer cuts between b-1 and b, even within a single order.
            let cut = Share::of(b.wrapping_neg(), b).unwrap();
            assert_eq!(Credit::from_bits(b - 1).grant(1, cut).0, 0);
            assert_eq!(saved.grant(1, cut).0, 1);
        }
    }
    assert_eq!(orders, [256, 513]);

    let half = Share::of(1, 1).unwrap();
    let span = high - low;
    let mut endpoints = [low, high].map(Credit::from_bits);
    let q = quarter.numerator() as u64;
    // Only commit the halves. Try the cuts on both sides of the ambiguous offer.
    for (offer, expected, commit) in [
        (half, Some(1), true),
        (half, Some(0), true),
        (quarter, None, false),
        (grid(q - 513), Some(0), false),
        (grid(q - 512), None, false),
        (grid(q + 255), None, false),
        (grid(q + 256), Some(1), false),
    ] {
        let [(paid, next), (other, upper)] = endpoints.map(|c| c.grant(1, offer));
        let limit = next.bits().checked_add(span);
        assert_eq!(limit.map(|_| paid), expected);
        assert_eq!(limit, (paid == other).then_some(upper.bits()));
        if commit {
            endpoints = [next, upper];
        }
    }
}

#[cfg(feature = "experimental-grants")]
#[test]
fn credit_range_a_late_receipt_recovers_the_order_not_the_word() {
    use morph::experimental::grants::CreditRange;

    let center = 3_u64 << 62;
    let candidates = |lo, hi| CreditRange::new(Credit::from_bits(lo), Credit::from_bits(hi));
    let saved = candidates(center - 256, center + 512).unwrap();
    let quarter = Share::of(1, 3).unwrap();
    let rest = Share::of(3, 1).unwrap();
    let quote = saved.grant(1, quarter);
    assert_eq!(quote.certain(), None);
    assert_eq!(quote.after(2), None);
    for (paid, post, before) in [
        (
            0,
            candidates(u64::MAX - 255, u64::MAX),
            candidates(center - 256, center - 1),
        ),
        (1, candidates(0, 512), candidates(center, center + 512)),
    ] {
        assert_eq!(quote.after(paid), post);
        let next = post.unwrap().grant(1, rest);
        let branch = before.unwrap();
        assert_eq!(next.certain(), Some((1 - paid, branch)));
        // Each further pair preserves the entire branch, not just its endpoints.
        assert_eq!(
            branch.grant(1, quarter).certain(),
            Some((paid, post.unwrap()))
        );
    }
}

#[cfg(feature = "experimental-grants")]
#[test]
fn credit_range_batches_match_integer_quotients_and_remainders() {
    use morph::experimental::grants::CreditRange;

    let zero = Credit::from_bits(0);
    let top = Credit::from_bits(u64::MAX);
    assert_eq!(CreditRange::new(top, zero), None);
    let all = CreditRange::new(zero, top).unwrap();
    let almost = Share::of(u64::MAX, 1).unwrap();
    let third = Share::of(1, 2).unwrap();
    for units in [0, 1, 2, 3, u64::MAX] {
        for share in [Share::NOTHING, third, almost, Share::ALL] {
            let total = u128::from(units) * share.numerator();
            let quote = all.grant(units, share);
            let first = (total >> 64) as u64;
            let last = ((total + u128::from(u64::MAX)) >> 64) as u64;
            assert_eq!(quote.amounts(), first..=last);
            assert_eq!(quote.certain(), (first == last).then_some((first, all)));
            for paid in first..=last {
                let (lo, hi) = quote.after(paid).unwrap().bounds();
                let base = u128::from(paid) << 64;
                assert_eq!(u128::from(lo.bits()), total.saturating_sub(base));
                assert_eq!(
                    u128::from(hi.bits()),
                    (total + u128::from(u64::MAX) - base).min(u128::from(u64::MAX))
                );
            }
            for c in [zero, Credit::EVEN, top] {
                let point = CreditRange::new(c, c).unwrap();
                let (paid, next) = c.grant(units, share);
                let only = CreditRange::new(next, next).unwrap();
                assert_eq!(point.grant(units, share).certain(), Some((paid, only)));
                assert_eq!(point.grant(units, share).after(paid ^ 1), None);
            }
        }
    }
}

#[test]
fn adjacent_words_can_first_disagree_after_a_quarter_turn_of_ticks() {
    let exact = Credit::EVEN.grant(2, Share::of(1, 7).unwrap()).1;
    let carry = Credit::EVEN.grant(1, Share::of(1, 11).unwrap()).1;
    let short = carry.grant(1, Share::of(1, 5).unwrap()).1;
    assert_eq!(exact.bits(), short.bits() + 1);
    let pair = [exact, short];
    let winners = |n, p| pair.map(|c| c.grant(n - 1, p).1.grant(1, p).0);
    assert_eq!(winners(1, Share::of(1, 3).unwrap()), [1, 0]);
    let half = Share::of(1, 1).unwrap();
    assert_eq!(winners(1, half), [1, 1]);
    assert_eq!(pair.map(|c| c.grant(2, half).1), pair);

    let third = Share::of(1, 2).unwrap();
    let n = 1_u64 << 62;
    for offset in [n - 1, n + 1] {
        assert_eq!(exact.grant(offset, third).0, short.grant(offset, third).0);
    }
    assert_eq!(winners(n, third), [1, 0]);
    assert_eq!(winners(n + 1, third), [0, 1]);
}

#[test]
fn every_allowed_prefix_matters_not_just_the_last_total() {
    // Exclusive ends in eighths, including the end of the whole word range.
    let mut ends = vec![8];
    for (n, count) in [1, 3, 6, 8].into_iter().enumerate() {
        if n > 0 {
            for i in 0..ends.len() {
                for p in [1, 3] {
                    ends.push((ends[i] + 7 - p) % 8 + 1);
                }
            }
            ends.sort_unstable();
            ends.dedup();
        }
        let cells = Partition::from_ends(&ends).unwrap();
        assert_eq!(ends.len(), count);
        let history = |mut c: Credit, offers: usize| {
            let mut winners = 0;
            for i in 0..n {
                let p = if offers & (1 << i) == 0 { 1 } else { 3 };
                let (a, next) = c.grant(1, Share::of(p, 8 - p).unwrap());
                winners = 2 * winners + a;
                c = next;
            }
            winners
        };
        for x in 0..8 {
            let (i, _) = cells.locate(x).unwrap();
            let start = Credit::from_bits(cells.range(i).unwrap().start << 61);
            let last = Credit::from_bits((x << 61) | ((1 << 61) - 1));
            let same =
                |other| (0..1 << n).all(|offers| history(start, offers) == history(other, offers));
            assert!(same(last));
            if i > 0 {
                assert!(!same(Credit::from_bits(start.bits() - 1)));
            }
        }
    }
}

#[test]
fn a_code_can_expire_before_its_remembered_original_disagrees() {
    let p = Share::of(1, 3).unwrap();
    for bits in 3..=62 {
        let m = 1_u64 << bits;
        let q = Share::of(m + 1, 3 * m - 1).unwrap();
        let step = 1_u64 << (62 - bits);
        let top = 3 * m * step;
        let first = [0, top - step - 1];
        let middle = [top - step, top - 1];
        let last = [top, u64::MAX];
        let known = [top, top + step];

        // Batch the common prefix, then inspect the first different winner.
        let split = |words: [u64; 2], quarters, extra, final_share| {
            let paid = words.map(|word| {
                let (a, c) = Credit::from_bits(word).grant(quarters, p);
                let (b, c) = c.grant(extra, q);
                (a, b, c.grant(1, final_share).0)
            });
            let [(a, b, _), _] = paid;
            assert_eq!(paid, [(a, b, 0), (a, b, 1)]);
        };
        split(first, 1, 0, p);
        split(last, 3, 0, q);
        split(known, 1, m - 2, q);
        for word in last {
            let c = Credit::from_bits(word);
            assert_eq!(c.grant(4, p), (1, c));
        }

        // On the smallest grid replay every ordering, not just the witnesses.
        if m == 8 {
            // Q alone visits every possible cut, so no menu order can
            // separate the two extreme words of the middle code.
            for n in 1..=32 {
                let [a, b] = middle.map(|w| Credit::from_bits(w).grant(n, q).0);
                assert_eq!(a, b);
            }
            for (words, deadline) in [
                (first, Some(2)),
                (last, Some(4)),
                (known, Some(8)),
                (middle, None),
            ] {
                let earliest = (0..256).filter_map(|tape| {
                    let mut pair = words.map(Credit::from_bits);
                    (1..=8).find(|i| {
                        let share = if tape & (1 << (i - 1)) == 0 { p } else { q };
                        let [(a, lo), (b, hi)] = pair.map(|c| c.grant(1, share));
                        pair = [lo, hi];
                        a != b
                    })
                });
                assert_eq!(earliest.min(), deadline);
            }
        }
    }
}

#[test]
fn three_runs_replace_a_sorted_table_but_do_not_extend_the_deadline() {
    let third = Share::of(1, 2).unwrap();
    let p = third.numerator();
    let cut = |n| u128::from(Credit::from_bits(0).grant(n, third).1.bits().wrapping_neg());
    let runs = |n: u128| {
        [
            (0, n / 3 + 1),
            (p + 1, (n + 1) / 3),
            (2 * p + 1, n.div_ceil(3)),
        ]
    };
    for n in 0..=16 {
        let mut reference: Vec<_> = (0..=n).map(cut).collect();
        reference.sort_unstable();
        let positions = runs(n.into()).into_iter().flat_map(|(a, len)| a..a + len);
        assert!(positions.eq(reference));
    }
    let n = 1_000_000;
    let code = |b: u128| {
        runs(n.into())
            .into_iter()
            .map(|(a, len)| (b + 1).saturating_sub(a).min(len))
            .sum::<u128>()
            - 1
    };
    let next = cut(n + 1);
    assert_eq!(code(next - 1), code(next));
    let [lo, hi] = [next - 1, next].map(|b| Credit::from_bits(b as u64).grant(n, third));
    assert_eq!(lo.0, hi.0);
    assert_eq!([lo, hi].map(|(_, c)| c.grant(1, third).0), [0, 1]);
    assert_eq!(code(u64::MAX.into()), u128::from(n));
}

#[test]
fn keeping_high_bits_preserves_batches_on_the_represented_grid() {
    for (share, bits) in [
        (Share::NOTHING, 0),
        (Share::ALL, 0),
        (Share::of(1, 1).unwrap(), 1),
        (Share::of(1, 3).unwrap(), 2),
        (Share::from_fraction(1.0 / 3.0).unwrap(), 54),
        (Share::of(2, 1).unwrap(), 63),
        (Share::of(1, 2).unwrap(), 64),
    ] {
        let width = 1_u128 << (64 - bits);
        assert_eq!(share.numerator().trailing_zeros().min(64), 64 - bits);
        let mask = !((width - 1) as u64);
        let mut full = Credit::from_bits(u64::MAX);
        let mut saved = Credit::from_bits(mask);
        for n in [0, 1, 3, u64::MAX] {
            let (a, next) = full.grant(n, share);
            let (b, restored) = saved.grant(n, share);
            assert_eq!((a, next.bits() & mask), (b, restored.bits()));
            full = next;
            saved = restored;
        }
        if bits > 0 {
            // The first threshold is an odd multiple of the retained width.
            let cut = (share.numerator() as u64).wrapping_neg();
            assert_eq!(
                [cut ^ width as u64, cut].map(|x| Credit::from_bits(x).grant(1, share).0),
                [0, 1]
            );
        }
    }
}
