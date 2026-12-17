//! Reopen the frozen port choice on every tick. The hindsight comparators
//! only receive losses, never observations or a chance to refit the past.
use super::{BufRead, REACH, office};
use morph::experimental::stream::Reader;
use std::collections::VecDeque;

mod budget;
mod delays;
mod fees;

const SPAN: usize = 60;
const SWITCH: f64 = 0.25;

// Same straight line as the frozen replay: forecast the target's change
// from an earlier level. These fixtures fit the sums exactly in i128.
#[derive(Default)]
struct Fit {
    n: i128,
    x: i128,
    y: i128,
    xx: i128,
    xy: i128,
}

impl Fit {
    fn add(&mut self, x: i64, y: i64, sign: i128) {
        let (x, y) = (i128::from(x), i128::from(y));
        self.n += sign;
        self.x += sign * x;
        self.y += sign * y;
        self.xx += sign * x * x;
        self.xy += sign * x * y;
    }

    fn change(&self, x: i64) -> Option<f64> {
        let d = self.n * self.xx - self.x * self.x;
        if d == 0 {
            return None;
        }
        let slope = (self.n * self.xy - self.x * self.y) as f64 / d as f64;
        Some((self.y as f64 + slope * (self.n * i128::from(x) - self.x) as f64) / self.n as f64)
    }
}

#[derive(Default)]
struct Account {
    recent: f64,
    losses: VecDeque<f64>,
    fixed: f64,
    once: f64,
}

impl Account {
    fn score(&mut self, loss: f64, best_prefix: f64) {
        // Stay on the current path or change from the best fixed prefix
        // just before this tick. Switching to itself can never help.
        self.once = self.once.min(best_prefix + SWITCH) + loss;
        self.fixed += loss;
        if self.losses.len() == SPAN {
            self.recent -= self.losses.pop_front().unwrap();
        }
        self.recent += loss;
        self.losses.push_back(loss);
    }
}

#[derive(Debug, Default, PartialEq)]
struct Bill {
    observed: usize,
    withheld: usize,
    wrong: usize,
    switches: usize,
    refusal: f64,
    error: f64,
}

impl Bill {
    fn total(&self) -> f64 {
        self.error + self.refusal + self.switches as f64 * SWITCH
    }
}

#[derive(Debug, PartialEq, Clone, Copy)]
struct Receipt {
    choice: usize,
    value: Option<f64>,
    cost: f64,
}

struct Trial<const N: usize> {
    target: usize,
    past: VecDeque<[i64; N]>,
    exact: Reader,
    fits: Vec<Fit>,
    offers: Vec<Option<f64>>,
    accounts: Vec<Account>,
    last: usize,
    bill: Bill,
}

impl<const N: usize> Trial<N> {
    fn new(target: usize) -> Self {
        let pairs = REACH * N;
        let size = 2 + 2 * pairs; // copies, trend, exact, fitted changes
        Self {
            target,
            past: VecDeque::with_capacity(SPAN + REACH),
            exact: Reader::new(REACH, 0).unwrap(),
            fits: (0..pairs).map(|_| Fit::default()).collect(),
            offers: vec![None; size],
            accounts: (0..size).map(|_| Account::default()).collect(),
            last: 0,
            bill: Bill::default(),
        }
    }

    // Arm zero always copies the target at lag one. Cycle source order
    // from the target so ties among equal costs put own history first.
    fn issue(&mut self) -> (usize, f64) {
        let p = &self.past;
        let t = self.target;
        let count = self.fits.len();
        let last = p.back().map(|r| r[t]);
        for (i, fit) in self.fits.iter().enumerate() {
            let port = (t + i / REACH) % N;
            let lag = i % REACH + 1;
            let x = p.len().checked_sub(lag).map(|j| p[j][port]);
            self.offers[i] = x.map(|v| v as f64);
            self.offers[count + 2 + i] = x.and_then(|v| Some(last? as f64 + fit.change(v)?));
        }
        self.offers[count] = p
            .len()
            .checked_sub(2)
            .map(|j| 2. * p[j + 1][t] as f64 - p[j][t] as f64);
        self.offers[count + 1] = self.exact.forecast().map(|v| v as f64);
        let mut choice = self.last;
        let mut price = self.accounts[choice].recent;
        for (i, a) in self.accounts.iter().enumerate() {
            if a.recent + SWITCH < price {
                price = a.recent + SWITCH;
                choice = i;
            }
        }
        let changes = p.len().saturating_sub(1).min(SPAN);
        let movement: u64 = (1..=changes)
            .map(|d| p[p.len() - d][t].abs_diff(p[p.len() - d - 1][t]))
            .sum();
        (choice, (movement as f64 / changes.max(1) as f64).max(1.))
    }

    fn observe(&mut self, row: [i64; N]) -> Receipt {
        let (choice, scale) = self.issue();
        self.settle(row, choice, scale)
    }

    fn settle(&mut self, row: [i64; N], choice: usize, scale: f64) -> Receipt {
        let t = self.target;
        let y = row[t];
        let error = |v: f64| ((v - y as f64).abs() / scale).min(2.);
        let refuse = self.offers[0].map_or(1., |v| error(v) + 1.);
        let prefix = self
            .accounts
            .iter()
            .map(|a| a.fixed)
            .fold(f64::INFINITY, f64::min);
        for (a, offer) in self.accounts.iter_mut().zip(&self.offers) {
            a.score(offer.map_or(refuse, error), prefix);
        }
        let value = self.offers[choice];
        let changed = choice != self.last;
        let bill = &mut self.bill;
        bill.observed += 1;
        bill.switches += usize::from(changed);
        if let Some(v) = value {
            bill.wrong += usize::from(v != y as f64);
            bill.error += error(v);
        } else {
            bill.withheld += 1;
            bill.refusal += refuse;
        }
        self.last = choice;
        let p = &mut self.past;
        if let Some(last) = p.back() {
            for (i, fit) in self.fits.iter_mut().enumerate() {
                let port = (t + i / REACH) % N;
                let lag = i % REACH + 1;
                if let Some(j) = p.len().checked_sub(lag) {
                    if j >= SPAN {
                        fit.add(
                            p[j - SPAN][port],
                            p[p.len() - SPAN][t] - p[p.len() - SPAN - 1][t],
                            -1,
                        );
                    }
                    fit.add(p[j][port], y - last[t], 1);
                }
            }
        }
        if p.len() == SPAN + REACH {
            p.pop_front();
        }
        p.push_back(row);
        self.exact.push(y);
        Receipt {
            choice,
            value,
            cost: value.map_or(refuse, error) + if changed { SWITCH } else { 0. },
        }
    }

    fn report(&self, name: &str) -> [f64; 4] {
        let best = self
            .accounts
            .iter()
            .map(|a| a.fixed)
            .fold(f64::INFINITY, f64::min);
        let once = self
            .accounts
            .iter()
            .map(|a| a.once)
            .fold(f64::INFINITY, f64::min);
        let own = self.accounts[0].fixed;
        let total = self.bill.total();
        assert!(once <= best && best <= own);
        println!(
            "{name} {} {:?} total {total:.2}, persist {own:.2}, fixed {best:.2}, one switch {once:.2}, regrets {:.2}/{:.2}",
            self.target,
            self.bill,
            total - best,
            total - once
        );
        [total, own, best, once]
    }
}

#[test]
fn online_ports_switch_and_recover_without_a_boundary_label() {
    let word = |i: u64| (morph::turn::golden(i * i) >> 44) as i64;
    let rows: Vec<_> = (0..360)
        .map(|i| {
            let other = (120..240).contains(&i);
            [
                word(if other { i + 500 } else { i }),
                word(i + 3),
                word(i + 502),
            ]
        })
        .collect();
    let play = |input: &[[i64; 3]]| {
        let mut trial = Trial::new(0);
        let trace: Vec<_> = input.iter().map(|&row| trial.observe(row)).collect();
        (trace, trial)
    };
    let (trace, trial) = play(&rows);
    let [cost, persist, fixed, _] = trial.report("changing");
    assert!(cost < fixed && fixed < persist);
    for (start, arm) in [(0, REACH + 2), (120, 2 * REACH + 1), (240, REACH + 2)] {
        let run = &trace[start..start + 120];
        let settle = run
            .iter()
            .rposition(|r| r.choice != arm)
            .map_or(0, |i| i + 1);
        assert!(settle <= SPAN);
        // The first correct choice still incurs the change fee.
        assert_eq!(run[settle].cost, SWITCH);
        for (i, receipt) in run.iter().enumerate().skip(settle) {
            assert_eq!(receipt.value, Some(rows[start + i][0] as f64));
        }
        println!(
            "segment {start}: settled after {settle}, cost {:.2}",
            run.iter().map(|r| r.cost).sum::<f64>()
        );
    }
    let mut altered = rows.clone();
    altered[123..].fill([0; 3]);
    let (other, _) = play(&altered);
    assert_eq!(other[..123], trace[..123]);
    assert_eq!(play(&rows[..123]).0, trace[..123]);
    assert_eq!(other[123].value, trace[123].value);
    let mut unrelated = Trial::new(0);
    for i in 0..360 {
        unrelated.observe([word(i + 2000), word(i + 4000), word(i + 6000)]);
    }
    let [cost, _, best, _] = unrelated.report("unrelated");
    assert!(cost > best);
}

#[test]
fn online_ports_price_a_single_switch_on_the_same_receipts() {
    let mut arms = [Account::default(), Account::default()];
    for loss in [[0., 1.], [0., 2.], [1., 0.], [1., 0.], [0.5, 1.]] {
        let prefix = arms[0].fixed.min(arms[1].fixed);
        for (arm, value) in arms.iter_mut().zip(loss) {
            arm.score(value, prefix);
        }
    }
    assert_eq!(arms[0].fixed, 2.5);
    assert_eq!(arms[1].once, SWITCH + 1.);
    assert_eq!(arms[0].once, 2.5);
    // Alternating growth has law (T+1)² but no short repeat.
    let mut wave = Trial::new(0);
    assert_eq!(wave.observe([0]).cost, 1.);
    for i in 1..120 {
        wave.observe([if i % 2 == 0 { i } else { -i }]);
    }
    assert_eq!(wave.last, REACH + 1);
    let miss = wave.observe([0]);
    assert_eq!(miss.value, Some(120.));
}

fn measured<const N: usize>(name: &str, rows: impl Iterator<Item = [i64; N]>, count: usize) {
    let mut trials = std::array::from_fn::<_, N, _>(Trial::new);
    for row in rows {
        for trial in &mut trials {
            trial.observe(row);
        }
    }
    for trial in trials {
        assert_eq!(trial.bill.observed, count);
        trial.report(name);
    }
}

#[test]
#[ignore = "pipe the verified Rennes CSV on stdin"]
fn online_ports_rennes() {
    measured(
        "Rennes",
        super::super::rennes::recording().into_iter(),
        5000,
    );
}

#[test]
#[ignore = "pipe verified datatraining.txt then datatest2.txt on stdin"]
fn online_ports_office() {
    let mut lines = std::io::stdin().lock().lines().map(Result::unwrap);
    // No sample, score or law crosses the gap between the files.
    for (name, count) in [("office first", 8143), ("office later", 9752)] {
        let rows = office(&mut lines, count);
        measured(
            name,
            rows.into_iter()
                .map(|row| row.map(|x| (x * 1000.).round() as i64)),
            count,
        );
    }
    assert!(lines.next().is_none());
}
