//! One optional measurement per tick. The free prediction is the online trial
//! on the target alone. Only the scorer knows which source leads it, if any.
use super::{REACH, SPAN, Trial, VecDeque};
use morph::{credit::serve, paid_read::price_read, split::IntegerWeights};
use std::array;

#[derive(Debug, Clone, Copy, PartialEq)]
enum Policy {
    Fixed,
    Rotate,
    Earned,
    All,
}

// A bought level lies below, at or above the local forecast. Actions are
// leave it alone, subtract one recent scale, add one recent scale.
type Loss = [u64; 3];

#[derive(Debug, PartialEq)]
struct Pair {
    tick: usize,
    reply: usize,
    losses: Loss,
    saved: i64,
}

#[derive(Debug, Default, PartialEq)]
struct Book {
    recent: VecDeque<Pair>,
    joint: [Loss; 3],
    saved: i64,
}

impl Book {
    fn action(&self, reply: usize) -> usize {
        let mass = self.recent.len() as u64;
        if mass == 0 || !price_read(&self.joint, mass, 0).unwrap().buy {
            return 0;
        }
        // This row may not have appeared yet. Ties favor no correction.
        let loss = self.joint[reply];
        (0..3).min_by_key(|&i| loss[i]).unwrap()
    }

    // Price on the past table; reward only a correction issued out of sample.
    fn gain(&self) -> i64 {
        self.saved.max(0) / (self.recent.len() as i64 + 4)
    }

    fn settle(&mut self, tick: usize, offer: Option<(usize, usize)>, losses: Loss) {
        if let Some(old) = self.recent.pop_front_if(|p| p.tick + SPAN == tick) {
            self.saved -= old.saved;
            for (cell, loss) in self.joint[old.reply].iter_mut().zip(old.losses) {
                *cell -= loss;
            }
        }
        if let Some((reply, action)) = offer {
            let saved = losses[0] as i64 - losses[action] as i64;
            self.saved += saved;
            for (cell, loss) in self.joint[reply].iter_mut().zip(losses) {
                *cell += loss;
            }
            self.recent.push_back(Pair {
                tick,
                reply,
                losses,
                saved,
            });
        }
    }
}

#[derive(Debug, PartialEq)]
struct Market<const N: usize> {
    owed: [i64; N],
    past: [[Option<i64>; N]; REACH],
    books: [[Book; REACH]; N],
}

#[derive(Debug, PartialEq)]
struct Order<const N: usize> {
    buy: [bool; N],
    offers: [[Option<(usize, usize)>; REACH]; N],
    used: Option<(usize, usize)>, // port and lag
    action: usize,
}

impl<const N: usize> Market<N> {
    fn new() -> Self {
        Self {
            owed: [0; N],
            past: [[None; N]; REACH],
            books: array::from_fn(|_| array::from_fn(|_| Book::default())),
        }
    }

    fn order(&mut self, policy: Policy, tick: usize, base: Option<f64>) -> Order<N> {
        let mut buy = [false; N];
        match policy {
            Policy::Fixed => buy[0] = true,
            Policy::Rotate => buy[tick % N] = true,
            Policy::Earned => {
                // A positive floor reserves exploration. Carry balances on
                // one fixed grid even when the winning port or lag changes.
                let weights: [u64; N] = array::from_fn(|p| {
                    1 + self.books[p].iter().map(Book::gain).max().unwrap() as u64 / 50
                });
                let mut ends = [0; N];
                let shares = IntegerWeights::of(&weights)
                    .unwrap()
                    .partition(65536, &mut ends)
                    .unwrap();
                buy[serve(&mut self.owed, shares).unwrap()] = true;
                assert_eq!(self.owed.iter().sum::<i64>(), 0);
            }
            Policy::All => buy.fill(true),
        }
        let mut best = 0;
        let mut action = 0;
        let mut used = None;
        let offers = array::from_fn(|p| {
            array::from_fn(|j| {
                let lag = j + 1;
                let x = self.past[tick.checked_sub(lag)? % REACH][p]?;
                let reply = match (x as f64).partial_cmp(&base?)? {
                    std::cmp::Ordering::Less => 0,
                    std::cmp::Ordering::Equal => 1,
                    std::cmp::Ordering::Greater => 2,
                };
                let book = &self.books[p][j];
                let candidate = book.action(reply);
                let gain = book.gain();
                if candidate != 0 && gain > best {
                    best = gain;
                    action = candidate;
                    used = Some((p, lag));
                }
                Some((reply, candidate))
            })
        });
        Order {
            buy,
            offers,
            used,
            action,
        }
    }

    fn settle(
        &mut self,
        tick: usize,
        order: &Order<N>,
        losses: Loss,
        read: impl Fn(usize) -> Option<i64>,
    ) {
        for (books, offers) in self.books.iter_mut().zip(&order.offers) {
            for (book, &offer) in books.iter_mut().zip(offers) {
                book.settle(tick, offer, losses);
            }
        }
        self.past[tick % REACH] = array::from_fn(|p| if order.buy[p] { read(p) } else { None });
    }
}

struct Score<const N: usize> {
    purchases: [usize; N],
    delivered: [usize; N],
    corrected: usize,
    loss: u64,
    recovery: Vec<Option<usize>>,
    segments: Vec<(usize, u64)>,
}

// Keep the target separate. Even the all-port control starts with empty books.
fn replay<const N: usize>(
    name: &str,
    rows: impl Iterator<Item = (i64, [Option<i64>; N])>,
    leads: &[(usize, usize, usize)],
) {
    let policies = [Policy::Fixed, Policy::Rotate, Policy::Earned, Policy::All];
    let mut markets = policies.map(|_| Market::<N>::new());
    let mut scores = policies.map(|_| Score {
        purchases: [0; N],
        delivered: [0; N],
        corrected: 0,
        loss: 0,
        recovery: vec![None; leads.len()],
        segments: vec![(0, 0); leads.len()],
    });
    let mut local = Trial::<1>::new(0);
    let mut own = 0;
    for (tick, (y, ports)) in rows.enumerate() {
        let (choice, scale) = local.issue();
        let base = local.offers[choice].or_else(|| local.past.back().map(|r| r[0] as f64));
        let orders: [_; 4] = array::from_fn(|i| markets[i].order(policies[i], tick, base));
        let losses = [0., -scale, scale].map(|offset| {
            base.map_or(0, |v| {
                (1000. * ((v + offset - y as f64).abs() / scale).min(2.)).round() as u64
            })
        });
        own += losses[0];
        local.settle([y], choice, scale);
        for (i, order) in orders.iter().enumerate() {
            let policy = policies[i];
            let score = &mut scores[i];
            let units = order.buy.iter().filter(|&&b| b).count();
            assert_eq!(units, if policy == Policy::All { N } else { 1 });
            for (count, &buy) in score.purchases.iter_mut().zip(&order.buy) {
                *count += usize::from(buy);
            }
            score.loss += losses[order.action];
            score.corrected += usize::from(order.used.is_some());
            if let Some(k) = leads.iter().rposition(|&(start, _, _)| tick >= start) {
                let (start, port, lag) = leads[k];
                score.segments[k].0 += usize::from(order.buy[port]);
                score.segments[k].1 += losses[order.action];
                if tick >= start + lag
                    && order.used == Some((port, lag))
                    && losses[order.action] < losses[0]
                {
                    score.recovery[k].get_or_insert(tick - start);
                }
            }
            markets[i].settle(tick, order, losses, |p| ports[p]);
            for (n, sample) in score
                .delivered
                .iter_mut()
                .zip(markets[i].past[tick % REACH])
            {
                *n += usize::from(sample.is_some());
            }
        }
    }
    for (policy, score) in policies.into_iter().zip(scores) {
        let Score {
            purchases,
            delivered,
            corrected,
            loss,
            recovery,
            segments,
        } = score;
        let budget = local.bill.observed * if policy == Policy::All { N } else { 1 };
        let spent: usize = purchases.iter().sum();
        println!(
            "{name} {policy:?}: spent {spent} {purchases:?}, unspent {}, coverage {delivered:?}, corrections {corrected}, loss {loss} vs own {own}",
            budget - spent
        );
        if !leads.is_empty() {
            println!("  (lead purchases, loss) {segments:?}, recovery {recovery:?}");
        }
        if policy == Policy::Earned && !leads.is_empty() {
            assert!(recovery.iter().all(Option::is_some));
            assert!(loss < own);
            assert!(delivered.iter().sum::<usize>() < spent);
        }
    }
}

#[test]
fn budget_ports_ignore_every_unbought_value() {
    let mut a = Market::<3>::new();
    let mut b = Market::<3>::new();
    for tick in 0..3 * SPAN {
        let left = a.order(Policy::Earned, tick, Some(0.));
        let right = b.order(Policy::Earned, tick, Some(0.));
        assert_eq!(left, right);
        let losses = if tick.is_multiple_of(2) {
            [1000, 0, 2000]
        } else {
            [1000, 2000, 0]
        };
        let level = |p: usize| Some(if (tick + p).is_multiple_of(2) { -1 } else { 1 });
        a.settle(tick, &left, losses, |p| {
            assert!(left.buy[p]);
            level(p)
        });
        b.settle(tick, &right, losses, |p| {
            if left.buy[p] {
                level(p)
            } else {
                Some(i64::MAX)
            }
        });
        assert_eq!(a, b);
    }
}

#[test]
fn budget_ports_hidden_leads() {
    let word = |i: u64| (morph::turn::golden(i * i) >> 44) as i64;
    let rows = (0..360).map(|t| {
        let away = (120..240).contains(&t);
        let y = word(if away { t + 500 } else { t });
        (
            y,
            [(!away).then(|| word(t + 3)), Some(word(t + 502)), Some(y)],
        )
    });
    replay("switch", rows, &[(0, 0, 3), (120, 1, 2), (240, 0, 3)]);
}

#[test]
#[ignore = "pipe the verified Rennes CSV on stdin"]
fn budget_ports_rennes() {
    let rows = super::super::super::rennes::recording()
        .into_iter()
        .map(|[a, b, c]| (a, [Some(b), Some(c)]));
    assert_eq!(rows.len(), 5000);
    replay("Rennes 1", rows, &[]);
}

#[test]
#[ignore = "pipe verified datatraining.txt then datatest2.txt on stdin"]
fn budget_ports_office() {
    let (first, later) = super::super::office_rows();
    for (name, file) in [("office first", first), ("office later", later)] {
        let rows = file.into_iter().map(|row| {
            let [a, b, c, d] = row.map(|x| (x * 1000.).round() as i64);
            (d, [Some(a), Some(b), Some(c)])
        });
        replay(name, rows, &[]);
    }
}
