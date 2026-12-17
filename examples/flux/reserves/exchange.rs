//! Reorder jobs, never staffing. Only the audit sees the full service tape.
use super::{DAY, Pool, Row, Rule, WARM, offers, replay, step};

#[path = "targets.rs"]
mod targets;

fn pairs(old: u64, last_other: u64, row: Row, slots: u64, cap: u64) -> u64 {
    let left = old.saturating_sub(slots);
    let queue = old + row.total() - slots;
    let guaranteed = slots.min(queue.div_ceil(2));
    cap.min(old.min(last_other).saturating_sub(left))
        .min(row.protected.saturating_sub(slots.saturating_sub(old)))
        .min(guaranteed.saturating_sub(left))
}

// A class index in arrival order identifies a job even across staffing rules.
// Rotate actual tickets, then read waits independently of the count formula.
fn dispatch(rows: &[Row], slots: &[u64], cap: u64) -> [Vec<usize>; 2] {
    let mut waits = [Vec::new(), Vec::new()];
    let mut issued = [0; 2];
    let mut queue = std::collections::VecDeque::new();
    let mut last_other = 0;
    for (t, &s) in slots.iter().enumerate() {
        let row = rows.get(t).copied().unwrap_or_default();
        let old = queue.len() as u64;
        for (class, n) in [row.protected, row.other].into_iter().enumerate() {
            for _ in 0..n {
                queue.push_back((t, class, issued[class]));
                issued[class] += 1;
            }
        }
        let x = pairs(old, last_other, row, s, cap);
        if x != 0 {
            let start = s.min(old) - x;
            let end = s.max(old) + x;
            queue.make_contiguous()[start as usize..end as usize]
                .rotate_left((old - start) as usize);
        }
        for (arrival, class, rank) in queue.drain(..s as usize) {
            assert_eq!(rank, waits[class].len());
            waits[class].push(t - arrival);
        }
        last_other = row.other;
    }
    assert!(queue.is_empty());
    waits
}

fn check(fifo: &[Vec<usize>; 2], changed: &[Vec<usize>; 2]) -> usize {
    let trades = [0, 1].map(|class| {
        assert_eq!(fifo[class].len(), changed[class].len());
        let mut n = 0;
        for (&before, &after) in fifo[class].iter().zip(&changed[class]) {
            if before != after {
                assert_eq!((before, after), (1, 2 * class));
                n += 1;
            }
        }
        n
    });
    assert_eq!(trades[0], trades[1]);
    trades[0]
}

fn immediate(waits: &[usize]) -> usize {
    waits.iter().filter(|&&w| w == 0).count()
}

#[test]
fn same_count_is_not_the_same_service() {
    for late in [false, true] {
        let rows = offers(late);
        let rules = [Rule::Frozen, Rule::Window, Rule::Daily, Rule::Extra];
        let [_, _, daily, extra] = rules.map(|rule| {
            let result = replay(&rows, rule);
            let jobs = &rows[DAY..];
            let fifo = dispatch(jobs, &result.slots, 0);
            assert_eq!(
                fifo.each_ref().map(|w| immediate(w) as u64),
                result.immediate
            );
            let two = dispatch(jobs, &result.slots, 2);
            let trades = check(&fifo, &two);
            let cents = result.charged_cents() + result.slots.len() as u128 + 100 * trades as u128;
            println!(
                "late={late} {rule:?}: {} checks, {trades} pairs, {cents} cents",
                result.slots.len()
            );
            let [before, _] = fifo;
            let [after, _] = two;
            (before, after, cents)
        });
        let shared = |waits: &[usize]| {
            waits
                .iter()
                .zip(&extra.0)
                .filter(|&(a, b)| *a == 0 && *b == 0)
                .count()
        };
        let counts = [immediate(&daily.1), immediate(&extra.1)];
        if late {
            assert_eq!(counts, [566, 389]);
        } else {
            assert_eq!([shared(&daily.0), shared(&daily.1)], [21, 75]);
            assert_eq!(counts, [448, 580]);
            assert_eq!([daily.2, extra.2], [8_983_624, 9_203_825]);
        }
        println!(
            "late={late}: immediate {counts:?}, shared with FIFO Extra before {} after {}",
            shared(&daily.0),
            shared(&daily.1)
        );
    }
}

// Only protected job dates enter the calculation. Each prefix must fit
// even if every ordinary job served before t by FIFO is due by t.
fn limits(slots: &[u64], born: &[usize], waits: &[usize]) -> (Vec<usize>, Vec<usize>) {
    let mut upper = Vec::with_capacity(slots.len());
    let mut lower = vec![0; slots.len()];
    for (&a, &wait) in born.iter().zip(waits) {
        lower[a + wait] += 1;
    }
    let (mut arrivals, mut done) = (0, 0);
    for (t, &s) in slots.iter().enumerate() {
        while arrivals < born.len() && born[arrivals] == t {
            arrivals += 1;
        }
        upper.push(arrivals.min(done + s as usize));
        done += lower[t];
        lower[t] = done;
    }
    (upper, lower)
}

fn cover(upper: &mut [usize], lower: &mut [usize], born: &[usize], target: &[usize]) {
    for t in (1..upper.len()).rev() {
        upper[t - 1] = upper[t - 1].min(upper[t]);
    }
    for (i, &a) in born.iter().enumerate() {
        if target[i] == 0 && i < upper[a] {
            lower[a] = lower[a].max(i + 1);
        }
    }
    for t in 1..lower.len() {
        lower[t] = lower[t].max(lower[t - 1]);
    }
}

#[test]
fn only_the_ceiling_needs_future_slots() {
    // O,P arrive a minute apart. Of the two orders, P,O would make O
    // wait until 3 instead of 1. It becomes feasible at two extra minutes.
    let (mut hi, mut lo) = limits(&[0, 1, 0, 1], &[1], &[2]);
    assert_eq!(hi, [0, 1, 0, 1]);
    cover(&mut hi, &mut lo, &[1], &[0]);
    assert_eq!(hi, [0, 0, 0, 1]);
    assert_eq!(lo, hi);

    // O,P,O,P. Each ordinary job must get one of its two adjacent
    // slots, leaving the other to its partner. Only the last P is a target.
    let (mut hi, mut lo) = limits(&[0, 1, 1, 1, 1], &[1, 3], &[1, 1]);
    cover(&mut hi, &mut lo, &[1, 3], &[1, 0]);
    assert_eq!(hi, [0, 1, 1, 2, 2]); // P,O,P,O
    assert_eq!(lo, [0, 0, 1, 2, 2]); // O,P,P,O
}

#[test]
fn which_extra_jobs_can_daily_cover_with_hindsight() {
    for late in [false, true] {
        let tape = offers(late);
        let slots = replay(&tape, super::Rule::Daily).slots;
        let rows = &tape[DAY..];
        let fifo = dispatch(rows, &slots, 0);
        let [target, _] = dispatch(rows, &replay(&tape, super::Rule::Extra).slots, 0);
        let born = [0, 1].map(|class| {
            rows.iter()
                .enumerate()
                .flat_map(|(t, row)| {
                    let n = [row.protected, row.other][class];
                    std::iter::repeat_n(t, n as usize)
                })
                .collect::<Vec<_>>()
        });

        let (mut upper, mut lower) = limits(&slots, &born[0], &fifo[0]);
        let cut = 3806 - DAY;
        if late {
            assert_eq!(&upper[cut - 1..=cut], &[2637, 2636]);
        } else {
            let mut remaining = target.as_slice();
            let mut missing = 0;
            for (row, &s) in rows.iter().zip(&slots) {
                let (now, rest) = remaining.split_at(row.protected as usize);
                missing += immediate(now).saturating_sub(s as usize);
                remaining = rest;
            }
            assert_eq!(missing, 25);
        }
        cover(&mut upper, &mut lower, &born[0], &target);
        if late {
            assert_eq!(upper[cut - 1], 2636);
        }

        let shared = |i: usize| target[i] == 0 && i < upper[born[0][i]];

        // Realize each prefix schedule in rank order. Check every job,
        // including the ordinary ones whose arrival minute cannot be lost.
        let realize = |protected: &[usize]| {
            let mut done = [0; 2];
            let (mut covered, mut delayed) = (0, 0);
            for (t, &s) in slots.iter().enumerate() {
                let p = protected[t].checked_sub(done[0]).unwrap();
                let o = (s as usize).checked_sub(p).unwrap();
                for i in done[0]..done[0] + p {
                    let wait = t.checked_sub(born[0][i]).unwrap();
                    assert!(wait <= fifo[0][i]);
                    assert_eq!(wait == 0 && target[i] == 0, shared(i));
                    covered += usize::from(shared(i));
                }
                for i in done[1]..done[1] + o {
                    let wait = t.checked_sub(born[1][i]).unwrap();
                    let old = fifo[1][i];
                    assert!(wait == old || (old > 0 && wait == old + 1));
                    delayed += usize::from(wait > old);
                }
                done = [done[0] + p, done[1] + o];
            }
            assert_eq!(done, born.each_ref().map(Vec::len));
            (covered, delayed)
        };
        let best = realize(&upper);
        let least = realize(&lower);
        assert_eq!(least, if late { (171, 248) } else { (347, 554) });
        assert_eq!(least.0, best.0);
        assert!(least.1 < best.1);
        println!("late={late}: shared and delayed, earliest {best:?}, least delay {least:?}");
    }
}

fn service(rows: &[Row], warm: u64, reserve: impl Fn(usize) -> u64) -> Vec<u64> {
    let mut pool = Pool::with_warmup(warm as usize);
    let mut slots = Vec::new();
    while slots.len() < rows.len() || pool.waiting != 0 {
        let t = slots.len();
        let n = rows.get(t).copied().unwrap_or_default().total();
        let before = pool.waiting + n;
        step(&mut pool, reserve(t), warm, t, n);
        slots.push(before - pool.waiting);
    }
    slots
}

#[test]
fn the_tail_and_the_next_cut_both_matter() {
    let zero_reserve = |rows: &[Row]| service(rows, WARM, |_| 0);
    let p = |protected| Row {
        protected,
        other: 0,
    };
    let o = |other| Row {
        protected: 0,
        other,
    };
    let a = [p(3), p(0), p(0), o(1), p(1)];
    let b = [
        Row {
            protected: 2,
            other: 1,
        },
        p(0),
        p(0),
        p(1),
        p(1),
    ];
    let slots = zero_reserve(&a);
    assert_eq!(slots, zero_reserve(&b));
    assert_eq!(slots[3], 2);
    // One job of each class left at t=3, but only a has an ordinary tail.
    for (rows, n) in [(a, 1), (b, 0)] {
        assert_eq!(
            check(&dispatch(&rows, &slots, 0), &dispatch(&rows, &slots, 2)),
            n
        );
    }
    let cut = [p(4), p(0), p(0), p(0), o(2), p(2), p(0)];
    let slots = zero_reserve(&cut);
    assert_eq!(&slots[5..7], &[2, 1]);
    assert_eq!(pairs(2, 2, cut[5], slots[5], 2), 1);
    let [_, ordinary] = dispatch(&cut, &slots, 2);
    assert_eq!(ordinary, [1, 2]);
}

#[test]
fn every_swap_preserves_class_order_and_immediate_ordinary_service() {
    let mut changed = 0;
    for mut code in 0..6usize.pow(5) {
        let rows: [_; 5] = std::array::from_fn(|_| {
            let (protected, other) = [(0, 0), (1, 0), (0, 1), (2, 0), (1, 1), (0, 2)][code % 6];
            code /= 6;
            Row { protected, other }
        });
        for warm in [0, 1, 3] {
            for phase in [0, 1] {
                let slots = service(&rows, warm, |t| 2 * ((t + phase) % 2) as u64);
                let fifo = dispatch(&rows, &slots, 0);
                let two = dispatch(&rows, &slots, 2);
                changed += usize::from(check(&fifo, &two) != 0);
            }
        }
    }
    assert_eq!(changed, 14_981);
}

// At minute one, advance all protected arrivals. The last is at `position`
// in the remaining FIFO queue. After the guaranteed minutes, lose one tick.
#[test]
fn a_service_floor_needs_an_end_date() {
    for position in 1..=8 {
        for advance in 1..=position {
            let rows = [
                Row {
                    other: position,
                    protected: 0,
                },
                Row {
                    other: 0,
                    protected: advance,
                },
            ];
            for width in 1..=position {
                for duration in 0..=position {
                    let mut slots = vec![0, advance];
                    let mut pending = position;
                    for _ in 0..duration {
                        slots.push(width.min(pending));
                        pending -= width.min(pending);
                    }
                    slots.extend([0, pending]);
                    // After advancing the whole batch, only ordinary jobs
                    // remain. Their earliest dates decide feasibility.
                    let [_, fifo] = dispatch(&rows, &slots, 0);
                    let fits = slots[2..]
                        .iter()
                        .enumerate()
                        .flat_map(|(i, &n)| std::iter::repeat_n(i + 2, n as usize))
                        .zip(fifo)
                        .all(|(now, old)| now <= old + 1);
                    assert_eq!(fits, advance <= width && position <= width * duration);
                }
            }
        }
    }
}

#[test]
fn the_second_ordinary_pair_can_still_miss() {
    for m in 1..=15 {
        let pending = (1 << m) + 2;
        let last = 4 + m;
        let mut rows = vec![Row::default(); last + 1];
        rows[0].other = 4;
        rows[2].other = pending - 4;
        rows[3].protected = 2;
        let quiet = service(&rows, WARM, |_| 0);
        rows[last].other = 1;
        let busy = service(&rows, WARM, |_| 0);
        assert_eq!(quiet[3..5], [2, 2]);
        assert_eq!(quiet[..last], busy[..last]);
        if m == 1 {
            assert_eq!(quiet, [0, 0, 0, 2, 2, 1, 1]);
            assert_eq!(busy, [0, 0, 0, 2, 2, 2, 1]);
        }
        for (slots, input, possible) in [(&quiet, &rows[..last], 1), (&busy, &rows[..], 2)] {
            assert_eq!(slots[last], possible);
            let [fifo, _] = dispatch(input, slots, 0);
            let (mut hi, mut lo) = limits(slots, &[3, 3], &fifo);
            cover(&mut hi, &mut lo, &[3, 3], &[0, 0]);
            assert_eq!(hi[3], possible as usize);
        }
    }
}

#[test]
fn silence_gives_the_fewest_slots_only_under_the_promised_reserve() {
    // Reach a mix of ready, warming and recently cut crews. Compare the
    // quiet continuation with every four-minute suffix over these arrivals.
    let arrivals = |mut code: usize| -> [u64; 4] {
        std::array::from_fn(|_| {
            let n = [0, 1, 4, 11][code % 4];
            code /= 4;
            n
        })
    };
    for warm in [0, 1, WARM] {
        let mut pool = Pool::with_warmup(warm as usize);
        for reserve in [0, 1, 4] {
            for past in (0..256).map(arrivals) {
                let mut open = Pool::with_warmup(warm as usize);
                for (t, n) in past.into_iter().enumerate() {
                    step(&mut open, reserve, warm, t, n);
                }
                let mut run = |future: [u64; 4]| {
                    pool.clone_from(&open);
                    let mut slots = [0; 4];
                    for (i, n) in future.into_iter().enumerate() {
                        let before = pool.waiting + n;
                        step(&mut pool, reserve, warm, i + 4, n);
                        slots[i] = before - pool.waiting;
                    }
                    slots
                };
                let quiet = run([0; 4]);
                for future in (1..256).map(arrivals) {
                    let actual = run(future);
                    assert!(quiet.iter().zip(actual).all(|(&q, n)| q <= n));
                }
            }
        }
    }

    let mut rows = [Row::default(); 7];
    rows[0].other = 4;
    rows[4].other = 2;
    rows[5].protected = 2;
    for (hold, possible) in [(false, 1), (true, 2)] {
        let slots = service(&rows, WARM, |t| u64::from(t == 5 || (hold && t > 5)));
        assert_eq!(&slots[5..7], &[2, possible]);
        let [fifo, _] = dispatch(&rows, &slots, 0);
        let (mut hi, mut lo) = limits(&slots, &[5, 5], &fifo);
        cover(&mut hi, &mut lo, &[5, 5], &[0, 0]);
        assert_eq!(hi[5], possible as usize);
    }
}
