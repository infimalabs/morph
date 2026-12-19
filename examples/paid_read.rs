#[path = "paid_read/audit.rs"]
mod audit;
#[path = "paid_read/audit_cadence.rs"]
mod audit_cadence;
#[path = "paid_read/calibration.rs"]
mod calibration;
#[path = "paid_read/carousel.rs"]
mod carousel;
#[path = "paid_read/dispatch.rs"]
mod dispatch;
#[path = "paid_read/headroom.rs"]
mod headroom;
#[path = "paid_read/inspection_half.rs"]
mod inspection_half;
#[path = "paid_read/joint.rs"]
mod joint;
#[path = "paid_read/queue.rs"]
mod queue;
#[path = "paid_read/shared.rs"]
mod shared;
#[path = "paid_read/stamped.rs"]
mod stamped;

use morph::{
    experimental::evidence::{Verdict, decide},
    paid_read::price_read,
};

#[derive(Clone, Copy)]
enum AgeBand {
    Young,
    Old,
}

#[derive(Debug, PartialEq, Eq)]
struct EmptySupport;

// Joint counts of [young, old] for each reply available by the deadline.
// Rows: delivered young, delivered old, no band by the deadline. Counts are
// exact fixture masses; a zero row is impossible, not a zero-cost action tie.
fn review(
    rows: [[u64; 2]; 3],
    fee: u64,
    acquire: impl FnOnce() -> Option<AgeBand>,
) -> Result<bool, EmptySupport> {
    let mass = rows.iter().flatten().sum();
    if mass == 0 {
        return Err(EmptySupport);
    }
    let loss = rows.map(|[young, old]| [8 * old, 8 * young]);
    let value = price_read(&loss, mass, fee).unwrap();
    if value.buy {
        let counts = match acquire() {
            Some(AgeBand::Young) => rows[0],
            Some(AgeBand::Old) => rows[1],
            None => rows[2],
        };
        match counts {
            [0, 0] => Err(EmptySupport),
            [young, old] => Ok(old > young),
        }
    } else {
        Ok(rows.iter().map(|r| r[1]).sum::<u64>() > mass / 2)
    }
}

fn priced_queue() {
    // Ordinary control: try all eight maps from three replies to review/no review.
    for young in 1..=4 {
        for old in 1..=4 {
            let rows = [[young, 0], [0, old], [young, old]];
            let mistakes = |mask: usize| -> u64 {
                rows.iter()
                    .enumerate()
                    .map(|(i, r)| r[1 - ((mask >> i) & 1)])
                    .sum()
            };
            let (errors, mask) = (0..8).map(|m| (mistakes(m), m)).min().unwrap();
            let stop = mistakes(0).min(mistakes(7));
            for fee in 0..=4 {
                let buy = 8 * errors + fee * 2 * (young + old) < 8 * stop;
                let replies = [Some(AgeBand::Young), Some(AgeBand::Old), None];
                for (i, reply) in replies.into_iter().enumerate() {
                    let mut issued = 0;
                    let answer = review(rows, fee, || {
                        issued += 1;
                        reply
                    });
                    assert_eq!(issued, usize::from(buy));
                    assert_eq!(
                        answer,
                        Ok(if buy {
                            mask & (1 << i) != 0
                        } else {
                            old > young
                        })
                    );
                }
            }
        }
    }
    // Both possible readings move the odds but leave "no review" cheapest.
    assert_eq!(
        review([[3, 1], [2, 1], [0, 0]], 1, || panic!("unearned read")),
        Ok(false)
    );
    println!(
        "SENSE.VALUE: 240 priced outcomes agree with literal decisions; previews cost zero reads, missing is not young"
    );
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<_> = std::env::args().skip(1).collect();
    match args.as_slice() {
        [] => previews(),
        [mode] if mode == "--audit" => audit::demo(),
        [mode] if mode == "--audit-cadence" => audit_cadence::run(),
        [mode] if mode == "--calibration" => calibration::demo(),
        [mode, rest @ ..] if mode == "--carousel" => carousel::cli(rest)?,
        [mode] if mode == "--dispatch" => dispatch::demo(),
        [mode] if mode == "--dispatch-rejoin" => dispatch::rejoin(),
        [mode] if mode == "--guarded-dispatch" => dispatch::guarded()?,
        [mode] if mode == "--drift" => calibration::drift::demo(),
        [mode] if mode == "--headroom" => headroom::demo(),
        [mode] if mode == "--stamped" => stamped::demo(),
        [mode] if mode == "--queue" => queue::cli(None)?,
        [mode, path] if mode == "--queue" => queue::cli(Some(path))?,
        [mode] if mode == "--joint-queue" => joint::cli(None)?,
        [mode, path] if mode == "--joint-queue" => joint::cli(Some(path))?,
        [mode, rest @ ..] if mode == "--paired-audit" => joint::paired::cli(rest)?,
        [mode] if mode == "--shared-queue" => shared::run(),
        [mode] if mode == "--effort" => queue::effort::run(None)?,
        [mode, tape] if mode == "--effort" => queue::effort::run(Some(tape))?,
        _ => {
            return Err(concat!(
                "usage: paid_read [--queue [FILE|-] | --joint-queue [FILE|-]",
                " | --paired-audit [CAP FILE|-] | --paired-audit tune [[CAP] FILE|-]",
                " | --dispatch | --shared-queue | --effort [TAPE] | --audit | --audit-cadence",
                " | --guarded-dispatch | --dispatch-rejoin",
                " | --calibration | --drift | --headroom | --stamped",
                " | --carousel EPOCH CHUTES jump|slide|home TICKS GAP+|- ...]"
            )
            .into());
        }
    }
    Ok(())
}

fn previews() {
    // World 0: empty. 1/2: young, different owners. 3/4: old, different owners.
    let old = 0b11000;
    let occupied = 0b11110;
    assert_eq!(decide(occupied, old, Some(old), 3, 3), Verdict::Buy);
    assert_eq!(
        decide(occupied, old, Some(occupied), 3, 3),
        Verdict::Insufficient
    );
    assert_eq!(
        decide(occupied & old, old, None, 3, 3),
        Verdict::Action(true)
    );
    assert_eq!(
        decide(occupied & !old, old, None, 3, 3),
        Verdict::Action(false)
    );
    // No permission or no delivered second receipt: occupancy alone remains ambiguous.
    assert_eq!(decide(occupied, old, None, 3, 3), Verdict::Insufficient);
    assert_eq!(decide(old, old, None, 3, 4), Verdict::Stale);
    assert_eq!(decide(0, old, Some(old), 3, 4), Verdict::Stale);
    assert_eq!(decide(0, old, Some(old), 3, 3), Verdict::Contradiction);
    assert_eq!(decide(0, old, None, 3, 3), Verdict::Contradiction);
    // Cross-check the bit reader against ordinary enumeration, not itself.
    for possible in 0..32 {
        for purchase in 0..32 {
            let unanimous = |set| {
                let mut values = (0..5)
                    .filter(|i| set & (1u64 << i) != 0)
                    .map(|i| old & (1 << i) != 0);
                let first = values.next()?;
                values.all(|v| v == first).then_some(first)
            };
            let expected = match unanimous(possible) {
                Some(v) => Verdict::Action(v),
                None if possible == 0 => Verdict::Contradiction,
                None if [purchase, !purchase]
                    .iter()
                    .any(|p| unanimous(possible & p).is_some()) =>
                {
                    Verdict::Buy
                }
                None => Verdict::Insufficient,
            };
            assert_eq!(decide(possible, old, Some(purchase), 3, 3), expected);
        }
    }
    priced_queue();
    println!(
        "SENSE.FIBER.M/G: 1024 support/purchase pairs match a literal table; old vs young resolved, occupancy repeat insufficient, version change refuses"
    );
}

#[cfg(test)]
#[path = "paid_read/jumping.rs"]
mod jumping;
#[cfg(test)]
#[path = "paid_read/ring_oracle.rs"]
mod ring_oracle;
#[cfg(test)]
#[path = "paid_read/starts.rs"]
mod starts;

#[cfg(test)]
mod tests {
    use super::price_read;

    use super::carousel::{Support, arc_mask, update};

    fn inspect(n: u32, state: Support, (first, len): (u32, u32), rank: u32, lie: bool) -> Support {
        let answer = ((rank + n - first) % n < len) ^ lie;
        let yes = arc_mask(n, first, len);
        let matching = if answer { yes } else { !yes };
        update(state, matching)
    }

    // Pair opposite ends. Each gap needs one end plus one for each
    // neighbor that can still lie. Round up in the final gap.
    fn last_batch((live, clean): Support) -> Vec<(u32, u32)> {
        if live.is_power_of_two() {
            return Vec::new();
        }
        let last = 127 - live.leading_zeros();
        let mut left = last;
        let ends = (0..=last)
            .filter(|&i| live & (1 << i) != 0)
            .flat_map(move |right| {
                let gap = 1 + ((clean >> left) & 1) + ((clean >> right) & 1);
                left = right;
                std::iter::repeat_n(right, gap as usize)
            })
            .chain(std::iter::once(last));
        let half = (live.count_ones() + 2 * clean.count_ones()).div_ceil(2) as usize;
        ends.clone()
            .take(half)
            .zip(ends.skip(half))
            .map(|(a, b)| (a, b - a))
            .collect()
    }

    #[test]
    fn ring_inspections_with_one_pause() {
        // Zero first calls replay the fixed list. At n=2 two coincident
        // first cuts settle an agreement; a split needs just one more call.
        let fixed = (2u32..=32)
            .chain([64, 128])
            .map(|n| (n, 0, (3 * n).div_ceil(2)));
        for (n, k, budget) in fixed.chain([
            (2, 1, 2),
            (2, 2, 1),
            (8, 4, 3),
            (12, 3, 5),
            (20, 5, 5),
            (80, 10, 10),
            (128, 13, 13),
            (128, 16, 10),
        ]) {
            let all = u128::MAX >> (128 - n);
            let start = |i: u32| i * n / (2 * k);
            let mut worst = 0;
            let mut spent_only = false;
            for rank in 0..n {
                for miss in 0..=k {
                    let pause = (0..k).fold((all, all), |state, i| {
                        let arc = (start(i), start(i + k) - start(i));
                        inspect(n, state, arc, rank, miss == i)
                    });
                    // Restart from just the masks. Commit the entire list
                    // before any reply, even when the first lie is certain.
                    let batch = last_batch(pause);
                    spent_only |= pause.1 == 0;
                    worst = worst.max(batch.len());
                    let honest = batch.len();
                    for lie in (if miss == k { 0 } else { honest })..=honest {
                        let mut state = pause;
                        for (i, &arc) in batch.iter().enumerate() {
                            state = inspect(n, state, arc, rank, lie == i);
                        }
                        assert_eq!(state.0, 1 << rank);
                        assert_eq!(state.1 != 0, miss == k && lie == honest);
                    }

                    // Remove one separation of clean neighbors. Each
                    // denies one of the remaining two, yielding a tie.
                    if rank == 0 && miss == k && pause.1 & 3 == 3 {
                        let mut splits = batch.iter().filter(|&&(first, len)| {
                            let yes = |r: u32| (r + n - first) % n < len;
                            yes(0) != yes(1)
                        });
                        splits.next().unwrap();
                        assert_eq!(splits.count(), 2);
                    }
                }
            }
            assert_eq!(worst, budget as usize);
            assert_eq!(spent_only, k >= 2);
        }
    }

    #[test]
    fn ring_inspections_correct_one_false_answer() {
        // Choose (first rank, length) in physical order. Dead ranks inside
        // the window still belong to the arc, but do not count toward half.
        fn choose(n: u32, live: u128, clean: u128, left: u32) -> (u32, u32) {
            if live.is_power_of_two() {
                return (0, 1); // Pad an early solution to test late lies too.
            }
            let c = clean.count_ones();
            let (origin, take) = if c == 1 {
                (
                    (clean.trailing_zeros() + 1) % n,
                    // A false yes can bring the excluded clean rank along.
                    (live.count_ones() - 1).min((1 << (left - 1)) - 1),
                )
            } else {
                (0, live.count_ones() / 2)
            };
            let mut start = origin;
            let mut window = 0u128;
            for offset in 0..n {
                let end = (origin + offset) % n;
                window |= live & (1 << end);
                if window.count_ones() == take {
                    if (window & clean).count_ones() == c / 2 {
                        return (start, (end + n - start) % n + 1);
                    }
                    // Only the two-even-count case slides, without wrapping.
                    start = window.trailing_zeros() + 1;
                    window &= window - 1;
                }
            }
            unreachable!("the complementary half reverses the imbalance")
        }

        let perfect_packing = 16;
        for n in [2u32, 4, 8, perfect_packing, 32, 64, 128] {
            let all = u128::MAX >> (128 - n);
            let price = (1..).find(|&q| n * (q + 1) <= 1 << q).unwrap();
            if n == perfect_packing {
                assert_eq!(price, 7);
            }
            if n == 128 {
                assert_eq!(price, 11);
            }
            for rank in 0..n {
                for lie in 0..=price {
                    let mut state = (all, all);
                    for i in 0..price {
                        let arc = choose(n, state.0, state.1, price - i);
                        state = inspect(n, state, arc, rank, lie == i);
                    }
                    assert_eq!(state.0, 1 << rank);
                    assert_eq!(state.1 != 0, lie == price);
                }
            }
        }
    }

    // Resume after a reply. Once only one clean rank remains, verify
    // its two boundaries, starting with the one under the head.
    fn slide(n: u32, head: u32, (live, clean): Support) -> u32 {
        let m = n / 2;
        let next = (head + 1) % n;
        if clean.count_ones() > 1 {
            return next;
        }
        let prev = (head + n - 1) % n;
        let rank = clean.trailing_zeros();
        [head, prev, next]
            .into_iter()
            .find(|&gap| {
                let boundary = gap % m == rank % m || gap % m == (rank + 1) % m;
                let yes = arc_mask(n, gap, m) & live;
                (clean == 0 || boundary) && yes != 0 && yes != live
            })
            .unwrap()
    }

    #[test]
    fn ring_inspections_with_a_sliding_semicircle() {
        for m in 1..=64u32 {
            let n = 2 * m;
            let all = u128::MAX >> (128 - n);
            let budget = if m == 1 { 3 } else { m + 3 };
            let mut worst = 0;
            for rank in 0..n {
                // Fixed sweeps: no lie allowance, or three reads per stop.
                let honest = (0..m).fold((all, 0), |s, g| inspect(n, s, (g, m), rank, false));
                assert_eq!(honest.0, 1 << rank);
                for lie in 0..=3 * m {
                    let fixed = (0..3 * m)
                        .fold((all, all), |s, i| inspect(n, s, (i / 3, m), rank, i == lie));
                    assert_eq!(fixed.0, 1 << rank);
                }
                for lie in 0..=budget {
                    let mut head = 0;
                    let mut state = (all, all);
                    for tick in 0..budget {
                        state = inspect(n, state, (head, m), rank, tick == lie);
                        if state.0.is_power_of_two() {
                            worst = worst.max(tick + 1);
                            break;
                        }
                        let gap = slide(n, head, state);
                        let step = head.abs_diff(gap);
                        assert!(step <= 1 || step == n - 1);
                        head = gap;
                    }
                    assert_eq!(state.0, 1 << rank, "m={m}, rank={rank}, lie={lie}");
                }
            }
            assert_eq!(worst, budget);
        }
    }

    #[test]
    fn ring_inspections_one_tick_short() {
        // Independent decision search: both replies must work after
        // some legal move. A rank at the arc start always answers yes.
        fn wins(n: u32, state: Support, head: u32, left: u32) -> bool {
            state.0.count_ones() <= 1
                || left > 0
                    && [head, (head + 1) % n, (head + n - 1) % n]
                        .into_iter()
                        .any(|g| {
                            [false, true].into_iter().all(|flip| {
                                let child = inspect(n, state, (g, n / 2), g, flip);
                                wins(n, child, g, left - 1)
                            })
                        })
        }
        for m in 2..=7 {
            let all = (1 << (2 * m)) - 1;
            let after_yes = inspect(2 * m, (all, all), (0, m), 0, false);
            assert!(!wins(2 * m, after_yes, 0, m + 1));
        }

        // Two other legal prefixes give the same masks. With three
        // ticks left the head determines the only winning first move.
        for (path, gap) in [([0, 0, 1, 1], 2), ([0, 1, 1, 0], 5)] {
            let state = path
                .into_iter()
                .fold((63, 63), |s, g| inspect(6, s, (g, 3), 1, false));
            assert_eq!(state, (6, 6));
            let head = path[3];
            for g in [head, (head + 1) % 6, (head + 5) % 6] {
                let enough = [false, true]
                    .into_iter()
                    .all(|flip| wins(6, inspect(6, state, (g, 3), g, flip), g, 2));
                assert_eq!(enough, g == gap);
            }
        }
    }

    #[test]
    fn pooled_marks_need_the_whole_lap() {
        for n in (4..=32u32).step_by(2) {
            let m = n / 2;
            for w in 1..n {
                let ticks = if w == 1 { n - 1 } else { n };
                let tape = |marks: u128| {
                    (0..ticks).fold(0u128, |bits, g| {
                        bits | (u128::from(arc_mask(n, g, w) & marks != 0) << g)
                    })
                };
                if w >= m {
                    for a in 0..m {
                        assert_eq!(tape((1 << a) | (1 << (a + m))), (1 << n) - 1);
                    }
                    continue;
                }
                for a in 0..n {
                    for b in a + 1..n {
                        let marks = (1 << a) | (1 << b);
                        let mut bits = tape(marks);
                        if w == 1 && bits.count_ones() == 1 {
                            bits |= 1 << (n - 1);
                        }
                        let next = (bits >> 1) | ((bits & 1) << (n - 1));
                        let mut ends = bits & !next;
                        if ends.is_power_of_two() {
                            let first_mark =
                                (ends.trailing_zeros() + n + w - bits.count_ones()) % n;
                            ends |= 1 << first_mark;
                        }
                        assert_eq!(ends, marks);
                    }
                }
                if w > 1 {
                    // Common constant prefix, then only the far gap differs.
                    let (k, a, b, c) = if w == m - 1 {
                        (2 * w - 1, 2 * w - 2, w - 1, w - 2)
                    } else {
                        (n - w - 2, n - 3, n - 2, n - 1)
                    };
                    let x = tape((1 << a) | (1 << b));
                    let y = tape((1 << a) | (1 << c));
                    assert_eq!(x ^ y, 1 << (n - 1));
                    assert_eq!((x ^ (x >> 1)).trailing_zeros(), k - 1);
                    assert_eq!(k + k.min(n - k), n);
                }
            }
        }
    }

    #[test]
    fn pooled_marks_can_use_empty_quarters_with_free_jumps() {
        for n in [16u32, 32, 64, 128] {
            let w = n / 4;
            for a in 0..n {
                for b in a + 1..n {
                    let marks = (1 << a) | (1 << b);
                    let mut calls = 0;
                    let mut ask = |g| {
                        calls += 1;
                        arc_mask(n, g, w) & marks != 0
                    };
                    let quarters = [0, w, 2 * w, 3 * w].map(&mut ask);
                    let cut = quarters.iter().position(|&hit| !hit).unwrap();
                    let mut positive = (1..4).map(|i| (cut + i) % 4).filter(|&i| quarters[i]);
                    let first = positive.next().unwrap();
                    let last = positive.next().unwrap_or(first);
                    let mut found = 0u128;
                    for (quarter, suffix) in [(first, false), (last, true)] {
                        let start = quarter as u32 * w;
                        let (mut lo, mut hi) = (start, start + w);
                        while hi - lo > 1 {
                            let mid = (lo + hi) / 2;
                            let gap = if suffix { mid } else { (mid + n - w) % n };
                            if ask(gap) == suffix {
                                lo = mid;
                            } else {
                                hi = mid;
                            }
                        }
                        found |= 1 << lo;
                    }
                    assert_eq!(found, marks);
                    assert_eq!(calls, 2 * n.ilog2());
                }
            }
        }
    }

    #[test]
    fn inspection_after_sealing_can_pay_on_the_second_use() {
        // Yesterday: copy. Each day's sign flips independently with odds 1:31.
        // Rows: today's sign. Columns: copy or invert all later cues.
        for uses in 0..=2 {
            let mut loss = [[0_u64; 2]; 2];
            for flips in 0_u32..1 << (uses + 1) {
                let mass = 31_u64.pow(uses + 1 - flips.count_ones());
                let today = (flips & 1) as usize;
                let mut sign = today;
                for day in 1..=uses {
                    sign ^= ((flips >> day) & 1) as usize;
                    loss[today][1 - sign] += 64 * mass;
                }
            }
            let mass = 32_u64.pow(uses + 1);
            let value = price_read(&loss, mass, 3).unwrap();
            // Only today's flip improves on yesterday's choice. The advantage
            // of knowing it decays by 15/16 per tick, here in 128ths.
            let gain = (1..=uses)
                .map(|j| 256 * 15_u64.pow(j) / 16_u64.pow(j))
                .sum::<u64>();
            assert_eq!(128 * (value.stop - value.informed), mass * gain);
            assert_eq!(value.buy, uses == 2);
        }
    }

    #[test]
    fn inspection_deadline_costs_checks_even_when_nothing_changes() {
        // A bit per tick, earliest first. The one paid reply is the sign
        // on inspection ticks, the cue otherwise. Scores never feed back.
        let replies = |checks: u8, cues: u8, signs: u8| (checks & signs) | (!checks & cues);
        for d in 1..=8 {
            let detects = |checks: u8| {
                (0..=8 - d).all(|start| {
                    let reversed = u8::MAX << start;
                    let unchanged = replies(checks, 0x53, 0);
                    let changed = replies(checks, 0x53, reversed);
                    (unchanged ^ changed).trailing_zeros() < start + d
                })
            };
            let least = (0..=u8::MAX)
                .filter(|&m| detects(m))
                .map(u8::count_ones)
                .min();
            assert_eq!(least, Some(8 / d));
            let periodic = (1..=8 / d).fold(0_u8, |m, i| m | (1 << (i * d - 1)));
            assert!(detects(periodic));
            assert!(!detects(periodic & (periodic - 1)));

            // On inspection ticks guess low. Average over all fair cue tapes.
            let fees = 8 + 2 * periodic.count_ones();
            let bill: u32 = (0..=u8::MAX)
                .map(|c| fees + 64 * (replies(periodic, c, 0) ^ c).count_ones())
                .sum();
            assert_eq!(bill, 256 * (8 + 34 * (8 / d)));
        }

        // Inspect twice, then stop. A permanent reversal immediately after
        // the last check is invisible. Even arbitrary common forecasts pay.
        let checks = 0b0000_0101;
        let tail = 0b1111_1000;
        for cues in 0..=u8::MAX {
            assert_eq!(replies(checks, cues, 0), replies(checks, cues, tail));
            for forecasts in 0..=u8::MAX {
                let misses = |signs: u8| ((forecasts ^ cues ^ signs) & tail).count_ones();
                assert_eq!(misses(0) + misses(tail), 5);
            }
        }
    }

    #[test]
    fn acquisition_distinguishes_impossible_replies_from_action_ties() {
        use super::{AgeBand, EmptySupport, review};

        // Same purchase and timeout; only the second calibration permits it.
        assert_eq!(
            review([[1, 0], [0, 1], [0, 0]], 0, || None),
            Err(EmptySupport)
        );
        assert_eq!(review([[1, 0], [0, 1], [1, 1]], 0, || None), Ok(false));
        // Timeout can also be evidence for review. Here a timely old reply
        // (not just a missing reply) contradicts the calibration.
        let rows = [[1, 0], [0, 0], [0, 1]];
        assert_eq!(review(rows, 0, || None), Ok(true));
        assert_eq!(review(rows, 0, || Some(AgeBand::Old)), Err(EmptySupport));
        // Both an empty prior and a price tie stop before acquisition.
        assert_eq!(
            review([[0; 2]; 3], 0, || panic!("no prior")),
            Err(EmptySupport)
        );
        assert_eq!(review(rows, 4, || panic!("price tie")), Ok(false));
    }

    #[test]
    fn a_noisy_read_can_pay_without_settling_the_action() {
        use super::{AgeBand, Verdict, decide, review};

        // Worlds (reply, age): (young, young), (young, old),
        // (old, young), (old, old). Both possible replies leave both ages.
        assert_eq!(
            decide(0b1111, 0b1010, Some(0b0011), 0, 0),
            Verdict::Insufficient
        );
        // At eight units per mistake, stopping costs 4 per case. Buying
        // costs 2 in expected mistakes plus 1 in fees. Both acts are risky.
        let rows = [[3, 1], [1, 3], [0, 0]];
        assert_eq!(review(rows, 1, || Some(AgeBand::Young)), Ok(false));
        assert_eq!(review(rows, 1, || Some(AgeBand::Old)), Ok(true));
        assert_eq!(review(rows, 2, || panic!("break-even fee")), Ok(false));
    }

    // Counts of worlds L and R; on-time labels are truthful, otherwise
    // there is one common, observed deadline. A wrong route costs four.
    fn quote(l: u64, r: u64, late_l: u64, late_r: u64, fee: u64) -> (u64, bool) {
        let loss = [
            [0, 4 * (l - late_l)],
            [4 * (r - late_r), 0],
            [4 * late_r, 4 * late_l],
        ];
        let v = price_read(&loss, l + r, fee).unwrap();
        (v.stop - v.informed, v.buy)
    }

    #[test]
    fn delivery_marginals_do_not_determine_purchase() {
        // Equal priors, four of eight replies on time in both experiments.
        assert_eq!(quote(4, 4, 2, 2, 1), (8, false));
        assert_eq!(quote(4, 4, 0, 4, 1), (16, true));
        // Independent delivery: below, at and above the break-even rate.
        assert_eq!(quote(4, 4, 3, 3, 1), (4, false));
        assert_eq!(quote(4, 4, 1, 1, 1), (12, true));
        assert_eq!(quote(2, 6, 0, 0, 1), (8, false));
    }

    #[test]
    fn delivery_price_range_attains_both_ends() {
        // Even margins include the exact even split of the missing mass.
        const N: u64 = 16;
        for l in (0..=N).step_by(2) {
            let r = N - l;
            let rare = l.min(r);
            for late in (0..=N).step_by(2) {
                let mut low = u64::MAX;
                let mut high = 0;
                let mut worst_fallback_errors = 0;
                for a in late.saturating_sub(r)..=l.min(late) {
                    let b = late - a;
                    let (saving, _) = quote(l, r, a, b, 0);
                    low = low.min(saving);
                    high = high.max(saving);
                    worst_fallback_errors = worst_fallback_errors.max(if l < r { a } else { b });
                }
                assert_eq!(low, 4 * rare.saturating_sub(late / 2));
                assert_eq!(high, 4 * rare.min(N - late));
                assert_eq!(worst_fallback_errors, rare.min(late));
            }
        }
    }

    #[test]
    fn second_noisy_reply_needs_joint_evidence_before_the_deadline() {
        // 16 prior parts, 32 conditional parts and 16 half-units per mistake.
        const MASS: u64 = 16 * 32;
        let pair = |p, a, b| {
            let zero = [16 + a, 8 - a, 8 - a, a];
            let one = [b, 8 - b, 8 - b, 16 + b];
            std::array::from_fn::<_, 4, _>(|i| [16 * p * one[i], 16 * (16 - p) * zero[i]])
        };
        let single = |rows: [[u64; 2]; 4]| {
            std::array::from_fn::<_, 2, _>(|i| {
                std::array::from_fn::<_, 2, _>(|action| {
                    rows[2 * i][action] + rows[2 * i + 1][action]
                })
            })
        };
        for p in 6..=8 {
            let mut limits = (u64::MAX, 0);
            for a in 0..=8 {
                for b in 0..=8 {
                    let rows = pair(p, a, b);
                    let first = single(rows);
                    let second = single([rows[0], rows[2], rows[1], rows[3]]);
                    assert_eq!(first, second);
                    assert!(first.iter().flatten().all(|&loss| loss > 0));
                    let quote = price_read(&rows, MASS, 2).unwrap();
                    let rules =
                        (0..16).map(|map| (0..4).map(|i| rows[i][map >> i & 1]).sum::<u64>());
                    let before = price_read(&first, MASS, 1).unwrap();
                    assert_eq!((before.stop, before.informed), (p * 32 * 16, MASS * 4));
                    assert!(before.buy);
                    assert_eq!(quote.informed, rules.min().unwrap());
                    limits = (limits.0.min(quote.informed), limits.1.max(quote.informed));
                }
            }
            assert_eq!(limits, (p * 8 * 16, 4 * MASS));
        }

        let rows = pair(8, 1, 7);
        assert!(rows.iter().flatten().all(|&loss| loss > 0));
        let first = single(rows);
        // An independent timely fraction t/3. On timeout the first reply
        // remains observable; stopping here means not buying the second.
        for t in 0..=3 {
            let combined = std::array::from_fn::<_, 6, _>(|i| {
                if i < 4 {
                    rows[i].map(|loss| t * loss)
                } else {
                    first[i - 4].map(|loss| (3 - t) * loss)
                }
            });
            let v = price_read(&combined, 3 * MASS, 0).unwrap();
            let saving = 12 * MASS - v.informed;
            assert_eq!(saving, t * 3 * MASS / 2);
            assert_eq!(saving > 3 * MASS, t == 3);
            let sealed = combined.map(|row| [row[0]]);
            let v = price_read(&sealed, 3 * MASS, 1).unwrap();
            assert_eq!(v.stop, v.informed);
            assert!(!v.buy);
        }
    }
}
