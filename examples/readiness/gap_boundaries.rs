//! Every arm learns after service from the same closed positive gaps. For
//! h>0 the summed tariff is nondecreasing until a gap or block span is reached.
//! Thus only zero, these breakpoints and the incumbent (for ties) need testing.
use super::{Tariff, Tick, Work, prices, rungs, transition};
use std::collections::VecDeque;

const SPAN: usize = 120;
const CAP: usize = 512;
const FEES: u64 = 4;

#[derive(Default)]
struct Charges {
    eligibility: u64,
    update: u64,
    select: u64,
}

impl Charges {
    // One ledger access at the read price and one predicate at the test price
    // per inspected/inserted record, cost accumulation or candidate comparison.
    fn bill(&self, tariff: Tariff) -> i128 {
        let n = (self.eligibility + self.update + self.select) as i64;
        tariff.looks(n, n)
    }
}

struct Book {
    tariff: Tariff,
    hold: usize,
    scores: Vec<(usize, i128)>,
    // Only a newly discovered candidate needs the earlier receipts replayed.
    history: Option<Vec<(usize, usize)>>,
    cap: usize,
    accepted: usize,
    refused: usize,
    changes: usize,
    charges: Charges,
}

impl Book {
    fn new(tariff: Tariff, grid: Option<&str>, span: usize, cap: usize) -> Self {
        let hold = tariff.hold();
        let menu = match grid {
            Some(kind) => rungs(kind, hold, span),
            None if hold > 0 => vec![0, hold],
            None => vec![0],
        };
        Self {
            tariff,
            hold,
            charges: Charges {
                update: menu.len() as u64,
                ..Charges::default()
            },
            scores: menu.into_iter().map(|h| (h, 0)).collect(),
            history: grid.is_none().then(Vec::new),
            cap,
            accepted: 0,
            refused: 0,
            changes: 0,
        }
    }

    fn learn(&mut self, gap: usize, span: usize) {
        debug_assert!(gap > 0 && gap < span);
        if self.accepted == self.cap {
            self.refused += 1;
            return;
        }
        if let Some(past) = &mut self.history {
            for h in [gap, span] {
                if !self.scores.iter().any(|&(old, _)| {
                    self.charges.update += 1;
                    old == h
                }) {
                    let prior = past.iter().map(|&(g, s)| self.tariff.cost(h, g, s)).sum();
                    self.charges.update += 1 + past.len() as u64;
                    self.scores.push((h, prior));
                }
            }
            past.push((gap, span));
            self.charges.update += 1;
        }
        self.accepted += 1;
        let mut best = (i128::MAX, true, usize::MAX);
        for (h, sum) in &mut self.scores {
            *sum += self.tariff.cost(*h, gap, span);
            self.charges.update += 1;
            self.charges.select += 1;
            best = best.min((*sum, *h != self.hold, *h));
        }
        self.changes += usize::from(self.hold != best.2);
        self.hold = best.2;
    }
}

#[derive(Default)]
struct Bill {
    work: Work,
    late: usize,
    offered: usize,
}

// Cold block; drain the FIFO before final release. The learner never sees the
// next offer, the regime label, or the decision of another arm.
fn block(book: &mut Book, arrivals: &[usize], bill: &mut Bill) {
    let span = arrivals.len();
    let (mut last, mut ready, mut t) = (None, false, 0usize);
    let mut fifo = VecDeque::new();
    while t < span || ready || !fifo.is_empty() {
        let offers = arrivals.get(t).copied().unwrap_or(0);
        let queue = fifo.len();
        let timed = t < span && ready && queue + offers == 0 && book.hold > 0;
        let spanning = book.hold >= span;
        let prepare = timed && (spanning || last.is_some_and(|p| t - p - 1 < book.hold));
        let (next, left, mut w) = transition(
            ready,
            queue,
            Tick {
                offers,
                ..Tick::default()
            },
            prepare,
        );
        w.reads = 1 + u64::from(timed && !spanning);
        w.predicates = 1 + u64::from(timed);
        fifo.extend(std::iter::repeat_n(t, offers));
        if w.serving != 0 {
            bill.late += usize::from(t - fifo.pop_front().unwrap() > 1);
        }
        debug_assert_eq!(left, fifo.len());
        bill.offered += offers;
        bill.work = bill.work.join(w).unwrap();
        if t < span {
            book.charges.eligibility += 1;
            if offers > 0 {
                if let Some(p) = last {
                    let gap = t - p - 1;
                    if gap > 0 {
                        book.learn(gap, span);
                    }
                }
                last = Some(t);
            }
        }
        ready = next;
        t += 1;
    }
}

fn tape(gap: usize) -> [usize; SPAN] {
    std::array::from_fn(|t| {
        if t == 0 || t == SPAN - 1 {
            2
        } else {
            usize::from(t % (gap + 1) == 0)
        }
    })
}

pub(super) fn run() {
    let p = prices(FEES);
    let tariff = Tariff::new(p, true).unwrap();
    println!(
        "Cold 120-minute blocks; nine per tape, all closed gaps eligible; gap ledger cap {CAP}. Deadline: wait <=1. Prices {p:?}. One read + predicate per eligibility check, ledger operation or selection comparison; operation counts, not CPU time."
    );
    println!(
        "tape arm | evidence refused changes final_hold | eligibility update select | reads predicates idle warm serve wait moves late | service_bill + learning_bill = total"
    );
    for (name, gaps) in [("steady", [5; 3]), ("shift-return", [5, 19, 5])] {
        let mut measured = (0u128, 0usize);
        let mut cheapest_fixed = (u128::MAX, usize::MAX, "");
        for grid in [None, Some("golden"), Some("golden2"), Some("golden3")] {
            let mut book = Book::new(tariff, grid, SPAN, CAP);
            let mut bill = Bill::default();
            for gap in gaps {
                let input = tape(gap);
                for _ in 0..3 {
                    block(&mut book, &input, &mut bill);
                }
            }
            let w = bill.work;
            assert_eq!(w.serving as usize, bill.offered);
            let service = w.bill(&p).unwrap();
            let c = &book.charges;
            let learn = c.bill(tariff) as u128;
            if let Some(kind) = grid {
                cheapest_fixed = cheapest_fixed.min((service + learn, bill.late, kind));
            } else {
                measured = (service + learn, bill.late);
            }
            println!(
                "{name} {} | {} {} {} {} | {} {} {} | {} {} {} {} {} {} {} {} | {service} + {learn} = {}",
                grid.unwrap_or("observed"),
                book.accepted,
                book.refused,
                book.changes,
                book.hold,
                c.eligibility,
                c.update,
                c.select,
                w.reads,
                w.predicates,
                w.idle,
                w.warm,
                w.serving,
                w.waits,
                w.moves,
                bill.late,
                service + learn
            );
        }
        let (fixed_bill, fixed_late, kind) = cheapest_fixed;
        let choice = if measured.0 < fixed_bill && measured.1 <= fixed_late {
            "observed breakpoints"
        } else {
            "keep fixed grid"
        };
        println!(
            "{name}: {choice} (against cheapest fixed grid {kind}, including learning fees and one-minute misses)"
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn dense(tariff: Tariff, history: &[(usize, usize)], prior: usize) -> usize {
        let max = history
            .iter()
            .map(|&(_, span)| span)
            .max()
            .unwrap_or(0)
            .max(prior);
        (0..=max)
            .min_by_key(|&h| {
                (
                    history
                        .iter()
                        .map(|&(g, s)| tariff.cost(h, g, s))
                        .sum::<i128>(),
                    h != prior,
                    h,
                )
            })
            .unwrap()
    }

    #[test]
    fn every_prefix_matches_dense_including_span_and_exact_gap() {
        let tariff = Tariff::new([10, 0, 1, 8, 0, 0, 0], true).unwrap();
        let mut b = Book::new(tariff, None, 5, 64);
        let mut past = Vec::new();
        // A short last gap is worth spanning altogether; a long one instead
        // exposes the earlier five-minute span as the unique cheapest hold.
        for (gap, span) in [(1, 5); 15].into_iter().chain([(200, 225)]) {
            past.push((gap, span));
            let expected = dense(tariff, &past, b.hold);
            b.learn(gap, span);
            assert_eq!(b.hold, expected);
            assert_eq!(b.hold, if gap == 1 { 8 } else { 5 });
        }
        let tariff = Tariff::new([0, 0, 1, 10, 0, 0, 0], true).unwrap();
        let mut b = Book::new(tariff, None, SPAN, 64);
        past.clear();
        for g in [2, 40, 3, 1, 9, 5, 5, 12] {
            past.push((g, 50));
            let expected = dense(tariff, &past, b.hold);
            b.learn(g, 50);
            assert_eq!(b.hold, expected);
            if past.len() == 2 {
                assert_eq!(b.hold, 2); // Cover the short gap exactly; restart across the long one.
            }
        }
    }

    #[test]
    fn incumbent_survives_a_tie_and_evidence_cap() {
        let tariff = Tariff::new([0, 0, 1, 1, 0, 0, 0], true).unwrap();
        let mut b = Book::new(tariff, None, 8, 1);
        assert_eq!(b.hold, 1);
        assert_eq!(tariff.cost(0, 1, 8), tariff.cost(1, 1, 8));
        b.learn(1, 8);
        assert_eq!(b.hold, 1);
        let work = b.charges.select;
        b.learn(7, 8);
        assert_eq!(
            (b.hold, b.accepted, b.refused, b.charges.select),
            (1, 1, 1, work)
        );
    }

    #[test]
    fn drain_is_mandatory_and_trailing_silence_is_not_training() {
        let mut book = Book::new(Tariff::new(prices(FEES), true).unwrap(), None, 4, 10);
        let mut bill = Bill::default();
        block(&mut book, &[0, 0, 0, 3], &mut bill);
        assert_eq!(
            (
                bill.work.serving,
                bill.work.waits,
                bill.work.moves,
                bill.late
            ),
            (3, 6, 2, 2)
        );
        block(&mut book, &[1, 0, 0, 0], &mut bill);
        assert_eq!(book.accepted, 0);
        assert_eq!(book.hold, book.tariff.hold());
    }
}
