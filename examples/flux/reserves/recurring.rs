//! Synthetic held-out offers under the existing carried-worker reserve band.
use super::{DAY, Did, FIRST, Pool, WIDE, band, step};
use std::collections::VecDeque;

#[path = "exchange.rs"]
mod exchange;

const SHORT: usize = 240;
const EXTRA: usize = DAY / 2;
const WARM: u64 = 3;
const MOVE: u64 = 4;

#[derive(Clone, Copy, Debug, Default)]
struct Row {
    other: u64,
    protected: u64,
}

impl Row {
    fn total(self) -> u64 {
        self.other + self.protected
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Rule {
    Held,
    Frozen,
    Trained,
    Window,
    Daily,
    Extra,
}

const RULES: [Rule; 6] = [
    Rule::Held,
    Rule::Frozen,
    Rule::Trained,
    Rule::Window,
    Rule::Daily,
    Rule::Extra,
];

// Both cases share the unscored opening day. The held-out shifts have distinct
// timing, length and recurrence; neither class is imputed during quiet rows.
fn offers(late: bool) -> Vec<Row> {
    let mut tape = vec![Row::default(); 4 * DAY];
    for (t, row) in tape.iter_mut().enumerate() {
        let day = t / DAY;
        let m = t % DAY;
        let (start, duration) = match (day, late) {
            (0, _) => (420, 550),
            (1, false) => (131, 407),
            (2, false) => (613, 511),
            (3, false) => (277, 333),
            (1, true) => (731, 503),
            (2, true) => (317, 609),
            (3, true) => (887, 379),
            _ => unreachable!(),
        };
        if (start..start + duration).contains(&m) {
            let phase = (m - start) % 43;
            row.other = if phase < 4 { 53 } else { 5 + (t % 3) as u64 };
            row.protected = if phase < 11 { 9 } else { 0 };
        }
    }
    *tape.last_mut().unwrap() = Row {
        other: 17,
        protected: 13,
    };
    tape
}

#[derive(Default, Debug, PartialEq, Eq)]
struct Result {
    service: Did,
    offered: [u64; 2],
    immediate: [u64; 2],
    done: [u64; 2],
    reviews: usize,
    changes: usize,
    shadows: usize,
    review_trace: Vec<(usize, u64)>,
    drain: usize,
    slots: Vec<u64>,
}

impl Result {
    fn service_bill(&self) -> u128 {
        self.service.paid + self.service.waited + u128::from(MOVE) * self.service.moved()
    }

    fn charged_cents(&self) -> u128 {
        100 * self.service_bill() + 500 * self.reviews as u128 + self.shadows as u128
    }
}

fn choose(open: &Pool, work: &[Row], start: usize, shadow: &mut Pool) -> u64 {
    WIDE.into_iter()
        .min_by_key(|&spare| {
            shadow.clone_from(open);
            work.iter()
                .enumerate()
                .map(|(i, row)| step(shadow, spare, WARM, start + i, row.total()).cost(MOVE))
                .sum::<u128>()
        })
        .unwrap()
}

fn replay(rows: &[Row], rule: Rule) -> Result {
    let mut out = Result::default();
    let mut pool = Pool::with_warmup(WARM as usize);
    let mut shadow = Pool::with_warmup(WARM as usize);
    let mut day_start = pool.clone();
    let mut recent_start = pool.clone();
    let mut pending = VecDeque::new();
    let mut reserve = FIRST;
    let mut warmup = Did::default();
    for t in 0.. {
        let arrived = rows.get(t);
        if arrived.is_none() && pool.waiting == 0 {
            break;
        }
        let m = t % DAY;
        // No reads after the last supplied row; observed zeros are real input.
        if arrived.is_some() {
            let is_extra = rule == Rule::Extra;
            if m == DAY - SHORT || (is_extra && m == EXTRA - SHORT) {
                recent_start.clone_from(&pool);
            }
            let review = match rule {
                Rule::Held => false,
                Rule::Frozen | Rule::Trained => t == DAY,
                Rule::Window | Rule::Daily => m == 0,
                Rule::Extra => m == 0 || m == EXTRA,
            };
            if t >= DAY && review {
                let (duration, open) = match rule {
                    Rule::Trained | Rule::Daily => (DAY, &day_start),
                    _ => (SHORT, &recent_start),
                };
                let start = t - duration;
                let next = choose(open, &rows[start..t], start, &mut shadow);
                out.reviews += 1;
                out.changes += usize::from(next != reserve);
                out.shadows += duration * WIDE.len();
                out.review_trace.push((t, next));
                reserve = next;
            }
            if m == 0 {
                day_start.clone_from(&pool);
            }
        } else {
            out.drain += 1;
        }

        let row = arrived.copied().unwrap_or_default();
        // FIFO by minute, protected first within each minute. Service amount
        // comes from the common pool; the meter never changes headcount.
        let classes = [row.protected, row.other];
        for (index, count) in classes.into_iter().enumerate() {
            if count != 0 {
                pending.push_back((t, index, count));
            }
            if t >= DAY {
                out.offered[index] += count;
            }
        }
        let before = pool.waiting + row.total();
        let meter = if t < DAY {
            &mut warmup
        } else {
            &mut out.service
        };
        pool.minute(band(reserve), WARM, t as u64, row.total(), meter);
        let mut served = before - pool.waiting;
        if t >= DAY {
            if t == DAY {
                assert_eq!(before, row.total(), "opening backlog");
            }
            out.slots.push(served);
        }
        while served != 0 {
            let (time, index, count) = pending.front_mut().unwrap();
            let taken = served.min(*count);
            if *time >= DAY {
                out.done[*index] += taken;
                if *time == t {
                    out.immediate[*index] += taken;
                }
            }
            served -= taken;
            *count -= taken;
            if *count == 0 {
                pending.pop_front();
            }
        }
    }
    assert!(pending.is_empty());
    out
}

#[test]
fn recurring_reserves() {
    for late in [false, true] {
        let rows = offers(late);
        let results = RULES.map(|rule| replay(&rows, rule));
        for (index, (rule, result)) in RULES.into_iter().zip(&results).enumerate() {
            assert_eq!(result.offered, results[0].offered);
            assert_eq!(result.done, result.offered);
            assert!(result.drain > 0);
            assert_eq!(result.reviews, [0, 1, 1, 3, 3, 6][index]);
            assert!(result.review_trace.iter().all(|&(t, _)| t < rows.len()));
            println!(
                "{} {rule:?}: offered {:?}, same-minute {:?}, rent {}, waiting {}, starts {}, stops {}, service {}, reviews {}, changed {}, shadow {}, charged-cent {}, drain {}",
                if late { "late" } else { "early" },
                result.offered,
                result.immediate,
                result.service.paid,
                result.service.waited,
                result.service.started,
                result.service.stopped,
                result.service_bill(),
                result.reviews,
                result.changes,
                result.shadows,
                result.charged_cents(),
                result.drain,
            );
        }
        let [held, frozen, trained, window, daily, extra] = &results;
        assert_eq!(frozen.review_trace[0], window.review_trace[0]);
        assert_eq!(frozen.review_trace[0], extra.review_trace[0]);
        assert_eq!(trained.review_trace[0], daily.review_trace[0]);
        assert_eq!(trained.review_trace, [(DAY, 3)]);
        let (held_bill, trained_bill) = if late {
            (130_134, 103_440)
        } else {
            (119_357, 88_622)
        };
        assert_eq!((held.charged_cents(), held.drain), (100 * held_bill, 1));
        assert_eq!(
            (trained.charged_cents(), trained.drain),
            (100 * trained_bill, 4)
        );
        assert_eq!(daily.service_bill() < trained.service_bill(), late);
        assert!(trained.charged_cents() < daily.charged_cents());
        assert_eq!(frozen.service, window.service);
        assert_eq!(frozen.immediate, window.immediate);
        assert!(frozen.charged_cents() < window.charged_cents());
        assert_eq!(
            daily.charged_cents() < frozen.charged_cents(),
            late,
            "daily should buy lower service cost only on the late chronology"
        );
        assert!(extra.immediate[0] > window.immediate[0]);
        assert!(extra.charged_cents() > window.charged_cents());
        // Editing the first row of the held-out day can alter service but
        // cannot alter today's opening selection, which only saw day one.
        let mut changed = rows;
        changed[DAY].protected += 1_000;
        for (rule, base) in RULES.into_iter().zip(results) {
            assert_eq!(
                replay(&changed, rule).review_trace.first(),
                base.review_trace.first()
            );
        }
    }
}
