//! Decide on the arrivals, not the future service tape. Only the audit reads ahead.
use super::super::{EXTRA, FIRST, Result, Rule};
use super::{DAY, Pool, Row, WARM, cover, dispatch, limits, offers, replay, service, step};
use std::collections::VecDeque;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Check {
    Counts,
    Quiet,
    WithTickets,
}

struct Live {
    check: Check,
    fifo: VecDeque<bool>,
    arrivals: usize,
    served: usize,    // protected completions in the unchanged FIFO queue
    issued: usize,    // protected completions with requests
    work: [usize; 3], // copies, minutes, extra tickets read
}

impl Live {
    fn admit(&mut self, t: usize, row: Row, slots: usize, want: usize, pool: &Pool, reserve: u64) {
        let old = self.arrivals;
        let upper = self.served + slots;
        self.arrivals += row.protected as usize;
        self.fifo
            .extend(std::iter::repeat_n(true, row.protected as usize));
        self.fifo
            .extend(std::iter::repeat_n(false, row.other as usize));
        self.served += self.fifo.drain(..slots).filter(|&p| p).count();
        self.issued = self.issued.max(self.served);
        if want == 0 || old >= upper || self.served == self.arrivals {
            return;
        }

        let q = self.fifo.len();
        let y = self.arrivals - self.served;
        let tail = row.other as usize;
        let floor = if (t + 1).is_multiple_of(DAY) {
            0
        } else {
            reserve as usize
        };
        let g = slots.min(q).min(q.div_ceil(2) + floor);
        let h = y.min(g.saturating_sub(q - y - tail));
        let ask = (old + want).min(upper).min(self.served + g);
        let safe = self.served + h + (y - h + tail).div_ceil(2);
        let mut rank = ask.min(safe);
        if self.check != Check::Counts && ask > old.max(safe) {
            // A higher new rank might fit. Silence gives a guarantee only
            // until the morning review, so don't use an incomplete drain.
            self.work[0] += 1;
            let mut copy = pool.clone();
            let mut ceiling = ask;
            let mut read = 0;
            let mut found = 0;
            for minute in t + 1..(t / DAY + 1) * DAY {
                let before = copy.waiting;
                step(&mut copy, reserve, WARM, minute, 0);
                let count = (before - copy.waiting) as usize;
                let z = q - before as usize;
                let least = y.min(z.saturating_sub(q - y - tail));
                // Only inspect a ticket if this cut could lower the answer.
                // A later cut can reuse the same prefix.
                let need = ceiling.saturating_sub(self.served + count);
                if self.check == Check::WithTickets && least < need {
                    while found < need && read < z {
                        found += usize::from(self.fifo[read]);
                        read += 1;
                    }
                }
                ceiling = ceiling.min(self.served + least.max(found) + count);
                self.work[1] += 1;
                if copy.waiting == 0 {
                    assert!(ceiling >= rank);
                    rank = ceiling;
                    break;
                }
            }
            self.work[2] += read;
        }
        if rank > old {
            self.issued = self.issued.max(rank);
        }
    }
}

// Generate just this minute's request: how many new protected tickets
// does the other rule reach after clearing its old backlog?
fn live(tape: &[Row], daily: &Result, source: &[u64], check: Check) -> (Vec<usize>, [usize; 3]) {
    let mut pool = Pool::with_warmup(WARM as usize);
    let mut reserve = FIRST;
    let mut state = Live {
        check,
        fifo: VecDeque::new(),
        arrivals: 0,
        served: 0,
        issued: 0,
        work: [0; 3],
    };
    let mut schedule = Vec::with_capacity(daily.slots.len());
    let mut backlog = 0;
    for t in 0..DAY + daily.slots.len() {
        if let Some(&(_, next)) = daily.review_trace.iter().find(|&&(time, _)| time == t) {
            reserve = next;
        }
        let row = tape.get(t).copied().unwrap_or_default();
        let before = pool.waiting + row.total();
        step(&mut pool, reserve, WARM, t, row.total());
        if t < DAY {
            continue;
        }
        let slots = before - pool.waiting;
        assert_eq!(slots, daily.slots[t - DAY]);
        let other = source.get(t - DAY).copied().unwrap_or(0);
        let want = row.protected.min(other.saturating_sub(backlog));
        backlog = backlog + row.total() - other;
        state.admit(t, row, slots as usize, want as usize, &pool, reserve);
        schedule.push(state.issued);
    }
    assert!(state.fifo.is_empty());
    (schedule, state.work)
}

#[test]
fn who_tells_daily_which_jobs_to_serve() {
    for (late, shifted, smaller) in [
        (false, false, false),
        (true, false, false),
        (true, true, false),
        (false, false, true),
    ] {
        let mut tape = offers(late);
        if shifted {
            tape[DAY..2 * DAY].rotate_right(120);
        }
        if smaller {
            for row in &mut tape[DAY..] {
                if row.other == 53 {
                    row.other = 27;
                }
            }
        }
        let rows = &tape[DAY..];
        let daily = replay(&tape, Rule::Daily);
        let extra = replay(&tape, Rule::Extra);
        let slots = &daily.slots;
        let [fifo, _] = dispatch(rows, slots, 0);
        let [target, _] = dispatch(rows, &extra.slots, 0);
        let born: Vec<_> = rows
            .iter()
            .enumerate()
            .flat_map(|(t, r)| std::iter::repeat_n(t, r.protected as usize))
            .collect();
        let (mut upper, lower) = limits(slots, &born, &fifo);
        let mut best = lower.clone();
        cover(&mut upper, &mut best, &born, &target);
        let score = |x: &[usize]| {
            let mut delay = 0;
            let mut previous = 0;
            for (t, &rank) in x.iter().enumerate() {
                assert!(rank >= previous && rank >= lower[t] && rank <= upper[t]);
                delay += rank - lower[t];
                previous = rank;
            }
            let hits = born
                .iter()
                .enumerate()
                .filter(|&(i, &a)| i < x[a] && target[i] == 0)
                .count();
            (hits, delay)
        };
        let (exact, work) = live(&tape, &daily, &extra.slots, Check::WithTickets);
        assert_eq!(exact, best);
        let (hits, delay) = score(&exact);
        let charge = |delay: usize, [copies, ticks, tickets]: [usize; 3]| {
            daily.charged_cents()
                + (slots.len() + 100 * delay + 500 * copies + ticks + tickets) as u128
        };
        let caller = charge(delay, work);
        println!(
            "late={late} shifted={shifted} smaller={smaller}: {hits} for {delay}, work {work:?}, caller {caller} cents"
        );
        if smaller {
            let (counts, _) = live(&tape, &daily, &extra.slots, Check::Counts);
            let (quiet, cost) = live(&tape, &daily, &extra.slots, Check::Quiet);
            assert!(
                counts
                    .iter()
                    .zip(&quiet)
                    .zip(&best)
                    .all(|((&x, &y), &z)| x <= y && y <= z)
            );
            let (cheap, middle) = (score(&counts), score(&quiet));
            println!("counts {cheap:?}; quiet {middle:?} with {cost:?}");
            assert_eq!(cheap, (407, 482));
            assert_eq!(middle, (415, 490));
            assert_eq!((hits, delay), (423, 498));
            assert_eq!(cost, [8, 32, 0]);
            assert_eq!(work, [8, 32, 67]);
            let slots_only = charge(middle.1, cost);
            let first = slots_only - charge(cheap.1, [0; 3]);
            let second = caller - slots_only;
            assert_eq!((first, second), (4832, 867));
            println!("extra cents for eight more jobs each: {first} then {second}");
            continue;
        }
        assert_eq!(work, [0; 3]);
        let noon = service(&tape, WARM, |t| {
            if t < DAY {
                FIRST
            } else if t % DAY >= EXTRA && tape[t / DAY * DAY + EXTRA - 1].total() > 0 {
                23
            } else {
                0
            }
        });
        let (guess, checks) = live(&tape, &daily, &noon[DAY..], Check::WithTickets);
        let (shared, waits) = score(&guess);
        let parallel = (500 + rows.len()) as u128;
        let guessed = charge(waits, checks) + parallel;
        let tracked = caller + parallel + (500 * extra.reviews + extra.shadows) as u128;
        assert_eq!(
            (daily.reviews + extra.reviews, daily.shadows + extra.shadows),
            (9, 144_000)
        );
        println!("guess {shared} for {waits}: {guessed} cents; tracking {tracked} cents");
        if shifted {
            assert_eq!(extra.review_trace[2], (2 * DAY, 4));
            for (i, &a) in born.iter().enumerate() {
                if target[i] == 0 && i < exact[a] && i >= guess[a] {
                    assert!((DAY..DAY + EXTRA).contains(&a));
                }
            }
            assert_eq!((shared, waits, hits, delay), (232, 248, 321, 337));
            assert_eq!(tracked - guessed, 47_900);
        } else {
            assert_eq!(extra.review_trace[2], (2 * DAY, 0));
            assert_eq!((hits, delay), if late { (171, 248) } else { (347, 554) });
            assert_eq!(guess, best);
            assert_eq!(tracked - guessed, 39_000);
        }
    }
}
