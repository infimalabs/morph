use super::*;
use morph::{credit::serve, partition::Partition};
use std::collections::HashSet;

#[test]
fn a_clocked_return_can_repeat_the_same_half_unit_loss() {
    for pairs in [1, 7, 1000] {
        for rule in RULES {
            let r = run(
                rule,
                [1, 1],
                1,
                2 * pairs,
                |t, i| i == 0 || t % 2 == 0,
                |_, _| Some(1),
            );
            let bound = if matches!(rule, Rule::HandOn | Rule::Front) {
                pairs as i64 * W / 2
            } else {
                W / 2
            };
            assert_eq!(r.peak[0], bound, "{rule:?} at {pairs}");
            if pairs > 1 {
                assert_eq!(r.returned_peak[1], W / 2);
                // Task zero returns, then stays while its peer churns.
                let returned = run(
                    rule,
                    [1, 1],
                    1,
                    2 * pairs + 2,
                    |t, i| match t {
                        0 => i == 0,
                        1 => i == 1,
                        _ => i == 0 || t % 2 == 0,
                    },
                    |_, _| Some(1),
                );
                assert_eq!(returned.returned_peak[0], bound);
            }
        }
    }
}

#[test]
fn frozen_subsets_stay_inside_the_exact_cut_bound() {
    // Exhaust every reachable frozen balance, not just short service words.
    // W=60; even shares among each nonempty subset of three divide W exactly.
    let mut seen = HashSet::from([[0; 3]]);
    let mut stack = vec![[0; 3]];
    while let Some(b) = stack.pop() {
        for mask in 1..8 {
            let mut book = Ledger::new();
            book.b = b;
            book.change(
                from_fn(|i| i64::from(mask & (1 << i) != 0)),
                Rule::Freeze,
                2,
            );
            let i = book.pick(2).unwrap();
            for c in 1..=2 {
                let mut after = book;
                after.charge(i, c);
                assert_eq!(after.b.iter().sum::<i64>(), 0);
                assert!(after.b.iter().all(|x| x.abs() <= 2 * W));
                if seen.insert(after.b) {
                    stack.push(after.b);
                }
            }
        }
    }
}

// Keep the ledger by identity, but hand serve only the ready slice.
fn unit_pick<const N: usize, const R: usize>(
    mut b: [i64; N],
    ready: [usize; R],
    widths: [u64; R],
) -> [i64; N] {
    let mut slice = ready.map(|i| b[i]);
    let mut total = 0;
    let ends = widths.map(|w| {
        total += w;
        total
    });
    let pick = serve(&mut slice, Partition::from_ends(&ends).unwrap()).unwrap();

    // Independently charge the identity that least increases squared error.
    for (i, w) in ready.into_iter().zip(widths) {
        b[i] += w as i64;
    }
    let cost = total as i64;
    let winner = ready
        .into_iter()
        .min_by_key(|&i| (b[i] - cost).pow(2) - b[i].pow(2))
        .unwrap();
    b[winner] -= cost;
    assert_eq!(ready[pick], winner);
    assert_eq!(slice, ready.map(|i| b[i]));
    b
}

#[test]
fn sleeping_and_ready_at_zero_width_give_different_picks() {
    let b = unit_pick([0; 3], [1, 2], [3, 4]);
    assert_eq!(b, [0, 3, -3]);
    assert_eq!(unit_pick(b, [0, 1, 2], [2, 0, 5]), [2, -4, 2]);
    let asleep = unit_pick(b, [0, 2], [2, 5]);
    assert_eq!(asleep, [-5, 3, 2]);
    assert_eq!(unit_pick(asleep, [1, 2], [3, 4]), [-5, -1, 6]);
}

#[test]
fn the_same_final_ledger_can_hide_a_one_unit_breach() {
    let tape = [
        [0, 2, 2, 2],
        [2, 0, 2, 2],
        [4, 0, 0, 2],
        [2, 0, 4, 0],
        [0, 0, 5, 1],
        [3, 0, 0, 3],
    ];
    for (sleep, expected_peak) in [(false, 6), (true, 7)] {
        let mut balances = [0; 4];
        let mut calls = [0; 4];
        let mut peak = 0;
        for (t, widths) in tape.into_iter().enumerate() {
            let next = if sleep && t == 3 {
                // D sleeps only on turn four, already at zero width.
                let [a, b, c, _] = widths;
                unit_pick(balances, [0, 1, 2], [a, b, c])
            } else {
                unit_pick(balances, [0, 1, 2, 3], widths)
            };
            for i in 0..4 {
                if balances[i] + widths[i] as i64 - next[i] == 6 {
                    calls[i] += 1;
                }
                peak = peak.max(next[i].abs());
            }
            balances = next;
            if t == 4 {
                assert_eq!(balances[3], if sleep { 7 } else { 1 });
            }
        }
        assert_eq!(peak, expected_peak);
        assert_eq!(balances, [-1, -4, 1, 4]);
        assert_eq!(calls, [2, 1, 2, 1]);
    }
}

#[test]
fn ready_pairs_attain_the_sharp_grid_bound() {
    use morph::credit::{reserve, settle};
    use std::ops::RangeInclusive;

    fn check<const N: usize>(start: [i64; N], total: u64, costs: RangeInclusive<u64>, bound: u64) {
        let cap = *costs.end();
        let mut seen = HashSet::from([start]);
        let mut stack = vec![start];
        let mut peak = 0;
        while let Some(b) = stack.pop() {
            peak = peak.max(b.into_iter().map(i64::unsigned_abs).max().unwrap());
            assert!(peak <= bound, "{b:?} on {total} at {costs:?}");
            for i in 0..N {
                for j in i + 1..N {
                    for w in 0..=total {
                        let ends = [w, total];
                        let shares = Partition::from_ends(&ends).unwrap();
                        let mut pair = [b[i], b[j]];
                        let pick = reserve(&mut pair, shares, cap).unwrap();
                        // The full charge is one squared-error pick on the enlarged grid.
                        let full = unit_pick(b, [i, j], [cap * w, cap * (total - w)]);
                        assert_eq!(pair, [full[i], full[j]]);
                        for cost in costs.clone() {
                            let mut charged = pair;
                            settle(&mut charged, shares, pick, cap, cost).unwrap();
                            let mut next = b;
                            for (k, value) in [i, j].into_iter().zip(charged) {
                                assert_eq!(
                                    (value - b[k]) * cap as i64,
                                    (full[k] - b[k]) * cost as i64
                                );
                                next[k] = value;
                            }
                            if seen.insert(next) {
                                stack.push(next);
                            }
                        }
                    }
                }
            }
        }
        assert_eq!(peak, bound);
    }
    for total in 1..=7 {
        assert_eq!(unit_pick([0], [0], [total]), [0]);
        for cap in 1..=3 {
            let gap = if total == 1 { 0 } else { cap * total - 1 };
            check([0; 2], total, 0..=cap, gap.div_ceil(2));
            check([0; 3], total, 0..=cap, gap);
            if cap > 1 {
                check([0; 3], total, cap..=cap, cap * (total - 1));
            }
        }
    }
    check([-3, 3], 1, 0..=2, 3);
    check([0; 4], 2, 1..=1, 2);
    let mut b = [0; 4];
    for pair in [[0, 1], [2, 3], [1, 3], [0, 2]] {
        b = unit_pick(b, pair, [1, 1]);
    }
    assert_eq!(b, [-2, 0, 0, 2]);

    // One unit earned each. Move one holding from C to B before locking.
    let locked = [0, 0, 2, 2].map(|held| 3 * (1 - held));
    let moved = [0, 1, 1, 2].map(|held| 3 * (1 - held));
    check(locked, 3, 1..=1, 4);
    check(moved, 3, 1..=1, 3);
    assert_eq!(unit_pick(locked, [0, 1], [1, 2]), [4, 2, -3, -3]);
    assert_eq!(unit_pick(moved, [0, 1], [1, 2]), [1, 2, 0, -3]);
    // Even giving A the turn instead leaves B five ticks behind.
    assert!(locked[0] + 1 > 3 && locked[1] + 2 > 3);
}

#[test]
fn asking_before_a_forced_pick_saves_readings() {
    type State = [i8; 3];
    const PAIRS: [[usize; 2]; 3] = [[0, 1], [0, 2], [1, 2]];

    // Either ready task can win. The third keeps its balance.
    fn picks(b: State, [i, j]: [usize; 2], cost: i8) -> [State; 2] {
        [cost, -cost].map(|transfer| {
            let mut next = b;
            next[i] -= transfer;
            next[j] += transfer;
            next
        })
    }

    // Finite deadline: no promise beyond the last scheduled turn.
    fn survives(b: State, costs: &[i8], reads: &[bool]) -> bool {
        if b.iter().any(|x| x.abs() > 4) {
            return false;
        }
        let Some((&read, rest)) = reads.split_first() else {
            return true;
        };
        PAIRS.into_iter().all(|pair| {
            let safe = |cost, winner: usize| survives(picks(b, pair, cost)[winner], costs, rest);
            if read {
                costs.iter().all(|&c| (0..2).any(|w| safe(c, w)))
            } else {
                (0..2).any(|w| costs.iter().all(|&c| safe(c, w)))
            }
        })
    }

    fn potentials(b: State) -> Option<[u8; 2]> {
        let mut sizes = b.map(i8::abs);
        sizes.sort_unstable();
        match sizes {
            [0, 0, 0] | [0, 4, 4] => Some([0, 0]),
            [0, 1, 1] | [0, 3, 3] => Some([1, 2]),
            [0, 2, 2] => Some([3, 4]),
            [1, 2, 3] => Some([2, 3]),
            [1, 3, 4] => Some([1, 1]),
            _ => None,
        }
    }

    for x in -4..=4 {
        for y in -4..=4 {
            let b = [x, y, -x - y];
            // Excluded ledgers fail within two turns even with both readings.
            // The certificates below give a safe continuation for all others.
            let Some(h) = potentials(b) else {
                assert!(!survives(b, &[1, 3], &[true; 2]), "{b:?}");
                continue;
            };
            for (rule, price) in [2, 3].into_iter().enumerate() {
                let mut worst = 0;
                for pair in PAIRS {
                    let [short, long] = [1, 3].map(|cost| {
                        picks(b, pair, cost).map(|s| potentials(s).map_or(u8::MAX, |v| v[rule]))
                    });
                    let skip = short[0].max(long[0]).min(short[1].max(long[1]));
                    let read = short[0].min(short[1]).max(long[0].min(long[1]));
                    assert_ne!(read, u8::MAX, "{b:?} {pair:?}");
                    if rule == 0 {
                        // Order before seeing the pair. Only type 123 has h = 2.
                        let sleeper = 3 - pair[0] - pair[1];
                        let odd = b[sleeper] % 2 != 0;
                        let buy = h[0] != 0 && odd == (h[0] == 2);
                        let score = if buy { price + read } else { skip };
                        assert!(score <= h[0] + 1, "{b:?} {pair:?}");
                    }
                    let best = if rule == 1 && skip != u8::MAX {
                        skip // Can only ask when forced.
                    } else {
                        skip.min(price + read)
                    };
                    worst = worst.max(best);
                }
                assert_eq!(worst, h[rule] + price - 1, "{b:?}");
            }
        }
    }

    assert!(!survives([0; 3], &[1, 3], &[true, true, false, true, true]));

    let full = &[1, 2, 3];
    assert!(!survives([0; 3], full, &[true; 5]));
    assert!(survives([0; 3], full, &[false, true, false, false]));
    assert!(!survives([0; 3], full, &[true, false, true, true]));
}

#[test]
fn reset_and_cap_bound_both_signs_when_widths_and_availability_change() {
    for rule in [Rule::Reset, Rule::Cap, Rule::Debt] {
        let mut book = Ledger::new();
        let c = 8;
        let mut state = 1_u64;
        for _ in 0..4096 {
            state = state.wrapping_mul(6364136223846793005).wrapping_add(1);
            let w = from_fn::<_, 4, _>(|i| ((state >> (8 * i + 32)) & 3) as i64);
            book.change(w, rule, c);
            if let Some(i) = book.pick(c) {
                book.charge(i, 1 + ((state >> 13) % 8) as i64);
            }
            for subset in 1_u32..16 {
                let k = subset.count_ones() as i64;
                let sum: i64 = (0..4)
                    .filter(|i| subset & (1 << i) != 0)
                    .map(|i| book.b[i])
                    .sum();
                assert!(2 * sum.abs() <= W * c * k * (7 - k));
            }
        }
    }
}

#[test]
fn which_task_handing_on_robs_depends_on_the_listing_order() {
    for pairs in [1, 7, 1000] {
        for (guest, calls) in [(1, [2 * pairs, 0]), (0, [pairs, pairs])] {
            for rule in [Rule::HandOn, Rule::Front] {
                let r = run(rule, [1, 1], 1, 2 * pairs, alternating(guest), |_, _| {
                    Some(1)
                });
                // Listed second the returning task gets nothing; listed first
                // it gets every call it contests, twice its share. Either way
                // both tasks end half a unit off for each contested call.
                assert_eq!(r.calls, calls, "{rule:?} at {pairs}");
                assert_eq!(r.peak, [pairs as i64 * W / 2; 2]);
            }
            for rule in [Rule::Freeze, Rule::Reset, Rule::Cap, Rule::Debt] {
                let r = run(rule, [1, 1], 1, 2 * pairs, alternating(guest), |_, _| {
                    Some(1)
                });
                assert_eq!(r.peak, [W / 2; 2], "{rule:?} at {pairs}");
            }
        }
    }
}

#[test]
fn handing_on_conserves_calls_without_bounding_service_debt() {
    const CYCLES: usize = 8;
    let debt = CYCLES as i64 * W / 2;
    for (guest, fixed, calls, longest, lag) in [
        (1, false, [2 * CYCLES, 0], [0, CYCLES], [-debt, debt]),
        (0, false, [CYCLES; 2], [0, 1], [-debt, debt]),
        (1, true, [CYCLES; 2], [1; 2], [0; 2]),
        (0, true, [CYCLES; 2], [1; 2], [0; 2]),
    ] {
        let alternating = alternating(guest);
        let open = |t, i| fixed || alternating(t, i);
        let mut book = Ledger::<2>::new();
        let mut missed = [0; 2];
        let mut peak_wait = [0; 2];
        for t in 0..2 * CYCLES {
            let ready = from_fn(|i| i64::from(open(t, i)));
            book.change(ready, Rule::HandOn, 1);
            assert_eq!(book.b.iter().sum::<i64>(), 0);
            let grant = book.pick(1).unwrap();
            assert_eq!(grant, if fixed { t % 2 } else { t % 2 * (1 - guest) });
            book.charge(grant, 1);
            assert_eq!(book.b.iter().sum::<i64>(), 0);
            for i in 0..2 {
                if i == grant {
                    missed[i] = 0;
                } else if ready[i] != 0 {
                    missed[i] += 1;
                    peak_wait[i] = peak_wait[i].max(missed[i]);
                }
            }
        }
        let report = run(Rule::HandOn, [1, 1], 1, 2 * CYCLES, open, |_, _| Some(1));
        assert_eq!(peak_wait, longest);
        assert_eq!(report.spent, 2 * CYCLES as i64);
        assert_eq!(report.calls, calls);
        assert_eq!(report.lag, lag);
        assert_eq!(report.returned_peak[guest], if fixed { 0 } else { W / 2 });
    }
}

#[test]
fn the_kernel_handed_only_the_ready_tasks_makes_every_frozen_pick_and_balance() {
    let lines = file_lines();
    let largest = *lines.iter().flatten().max().unwrap();
    let calls = lines.iter().map(Vec::len).sum::<usize>();
    let ticks = calls + 60;
    let line = |i: usize, k: usize| lines[i].get(k).copied();
    for guest in [0, 1] {
        let unit = |_, _| Some(1);
        assert_eq!(
            kernel(Zero::Kept, 1, [1, 1], 200, alternating(guest), unit),
            Ok(200)
        );
    }
    for look in [1, 8] {
        let run = kernel(Zero::Kept, look, UNEQUAL, 180, unequal_open, unequal_cost);
        assert_eq!(run, Ok(180));
    }
    for look in [1, largest] {
        let run = kernel(Zero::Kept, look, [1; 3], ticks, file_open, line);
        assert_eq!(run, Ok(calls));
    }
    // Handed every balance, the kernel can pick a task that is not ready:
    // the paused task is owed more than any ready task one unit ahead.
    let all = |look| kernel(Zero::Ranked, look, UNEQUAL, 180, unequal_open, unequal_cost);
    assert_eq!((all(1), all(8)), (Err(43), Ok(180)));
    let all = kernel(Zero::Ranked, largest, [1; 3], ticks, file_open, line);
    assert_eq!(all, Ok(calls));
}
