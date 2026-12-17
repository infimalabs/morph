//! Spend a fixed count of expensive forecasts per round on the ports whose
//! words recently changed; every other port gets persistence. Each port keeps
//! its own words whatever it is granted, so only forecast work is omitted.
use super::{BufRead, office};
use morph::credit::{Credit, Share, serve};
use morph::experimental::stream::Adaptive;
use morph::split::IntegerWeights;
use std::collections::VecDeque;

/// The expensive forecast replays `Adaptive` over a port's newest [`WINDOW`]
/// words: an exact reader of order [`ORDER`], repeats and lines up to delay
/// [`DELAY`], scored on the last [`HORIZON`] predictions.
const ORDER: usize = 4;
const DELAY: usize = 8;
const HORIZON: usize = 32;
const WINDOW: usize = HORIZON + 2 * DELAY;
/// A port weighs as many of its last `RECENT` receipts as persistence missed.
const RECENT: usize = 32;
/// One total for every partition handed to `serve`.
const TOTAL: u64 = 1 << 20;
/// The weighted policy spends one unit in `1 + 3` in turn.
const TURN: (u64, u64) = (1, 3);

#[derive(Clone, Copy, Debug, PartialEq)]
enum Policy {
    /// Persistence for every port.
    Cheap,
    /// Every unit in turn: equal shares.
    Equal,
    /// One unit in four in turn, the rest by weight.
    Weighted,
    /// An expensive forecast for every port that can use one.
    Exhaustive,
}

/// Whole units per round for ports that can each use at most one.
struct Allocator {
    budget: u64,
    turn: Share,
    carry: Credit,
    cursor: usize,
    /// Weighted units owed to each port, in `1 / TOTAL`.
    owed: Vec<i64>,
}

impl Allocator {
    fn new(budget: u64, turn: Share, ports: usize) -> Self {
        Self {
            budget,
            turn,
            carry: Credit::EVEN,
            cursor: 0,
            owed: vec![0; ports],
        }
    }

    /// Mark the ports paid this round and return the units none could use.
    /// Carried credit splits the budget into turn and weighted units. Turn
    /// units go to the next ports with demand in cyclic order, each at most
    /// once. Weighted units go one at a time by `serve` among the ports with
    /// demand not yet paid, in proportion to `weights`, equally if all of
    /// theirs are zero.
    fn grant(&mut self, demand: &[bool], weights: &[u64], paid: &mut [bool]) -> u64 {
        let n = demand.len();
        paid.fill(false);
        let (turns, carry) = self.carry.grant(self.budget, self.turn);
        self.carry = carry;
        let mut left = turns;
        for _ in 0..n {
            if left == 0 {
                break;
            }
            let p = self.cursor;
            self.cursor = (p + 1) % n;
            if demand[p] {
                paid[p] = true;
                left -= 1;
            }
        }
        let mut unused = left;
        let (mut open, mut parts, mut owed, mut ends) = (vec![], vec![], vec![], vec![]);
        for _ in turns..self.budget {
            open.clear();
            open.extend((0..n).filter(|&p| demand[p] && !paid[p]));
            if open.is_empty() {
                unused += 1;
                continue;
            }
            parts.clear();
            parts.extend(open.iter().map(|&p| weights[p]));
            if parts.iter().all(|&w| w == 0) {
                parts.fill(1);
            }
            ends.resize(open.len(), 0);
            let shares = IntegerWeights::of(&parts)
                .and_then(|w| w.partition(TOTAL, &mut ends))
                .expect("a positive weight per open port");
            owed.clear();
            owed.extend(open.iter().map(|&p| self.owed[p]));
            let i = serve(&mut owed, shares).expect("balances within the serve bound");
            for (&p, &balance) in open.iter().zip(&owed) {
                self.owed[p] = balance;
            }
            paid[open[i]] = true;
        }
        unused
    }
}

#[derive(Default)]
struct Port {
    /// Base observations since the last missing receipt, newest last.
    words: VecDeque<i64>,
    /// Whether persistence missed each of the last `RECENT` receipts.
    misses: VecDeque<bool>,
    missed: u64,
}

#[derive(Clone, Debug, Default, PartialEq)]
struct Score {
    /// Receipts with a forecast standing before they arrived.
    scored: u64,
    /// Of those, forecasts other than the receipt.
    misses: u64,
    /// Absolute error, in the port's own counts.
    error: u128,
    /// Expensive forecasts this port was granted.
    paid: u64,
    /// Longest run of rounds the port could use one and was not granted it.
    wait: u64,
    run: u64,
}

#[derive(Debug, Default, PartialEq)]
struct Report {
    /// Receipts appended to a port's words: the same under every policy.
    observations: u64,
    /// Expensive forecasts computed, each one `Adaptive` replay of `WINDOW` words.
    evaluations: u64,
    /// Budget units no port could use.
    unused: u64,
    ports: Vec<Score>,
}

fn expensive(words: &VecDeque<i64>) -> i64 {
    let mut contest = Adaptive::new(ORDER, 0, DELAY, HORIZON).expect("positive limits");
    for &word in words {
        contest.push(word);
    }
    contest.forecast().expect("a word was read").value
}

/// Each round grants units before its receipts arrive. A port can use one
/// when it reports this round and holds `WINDOW` words since its last
/// missing receipt; a missing receipt clears its words and weight.
fn replay(rows: &[Vec<Option<i64>>], policy: Policy, budget: u64) -> Report {
    let n = rows.first().map_or(0, Vec::len);
    let turn = match policy {
        Policy::Equal => Share::ALL,
        _ => Share::of(TURN.0, TURN.1).unwrap(),
    };
    let mut allocator = Allocator::new(budget, turn, n);
    let mut ports: Vec<Port> = (0..n).map(|_| Port::default()).collect();
    let mut report = Report {
        ports: vec![Score::default(); n],
        ..Report::default()
    };
    let (mut demand, mut weights, mut paid) = (vec![false; n], vec![0; n], vec![false; n]);
    for row in rows {
        assert_eq!(row.len(), n);
        for (p, port) in ports.iter().enumerate() {
            demand[p] = row[p].is_some() && port.words.len() == WINDOW;
            weights[p] = port.missed;
        }
        match policy {
            Policy::Cheap => paid.fill(false),
            Policy::Exhaustive => paid.copy_from_slice(&demand),
            Policy::Equal | Policy::Weighted => {
                report.unused += allocator.grant(&demand, &weights, &mut paid);
            }
        }
        for (p, (port, &receipt)) in ports.iter_mut().zip(row).enumerate() {
            let score = &mut report.ports[p];
            if demand[p] && paid[p] {
                score.paid += 1;
                score.run = 0;
            } else if demand[p] {
                score.run += 1;
                score.wait = score.wait.max(score.run);
            }
            let Some(word) = receipt else {
                *port = Port::default();
                continue;
            };
            let last = port.words.back().copied();
            let forecast = if paid[p] {
                report.evaluations += 1;
                Some(expensive(&port.words))
            } else {
                last
            };
            if let Some(value) = forecast {
                score.scored += 1;
                score.misses += u64::from(value != word);
                score.error += u128::from(value.abs_diff(word));
            }
            if let Some(last) = last {
                if port.misses.len() == RECENT {
                    port.missed -= u64::from(port.misses.pop_front().unwrap());
                }
                port.misses.push_back(last != word);
                port.missed += u64::from(last != word);
            }
            if port.words.len() == WINDOW {
                port.words.pop_front();
            }
            port.words.push_back(word);
            report.observations += 1;
        }
    }
    report
}

fn print(name: &str, policy: Policy, budget: u64, report: &Report) {
    let misses: u64 = report.ports.iter().map(|s| s.misses).sum();
    println!(
        "{name} {policy:?} budget {budget}: {} observations, {} evaluations, {} unused, {misses} misses",
        report.observations, report.evaluations, report.unused
    );
    for (p, s) in report.ports.iter().enumerate() {
        println!(
            "  port {p}: paid {}, longest wait {}, misses {} of {}, error {}",
            s.paid, s.wait, s.misses, s.scored, s.error
        );
    }
}

/// Every port is granted at least once in this many rounds in a row while
/// all can use a unit: the carried credit grants at least `turn * budget *
/// rounds - 1` turn units, and `ports` of them reach every port.
fn bound(ports: u64, budget: u64) -> u64 {
    let (k, m) = TURN;
    ((ports + 1) * (k + m)).div_ceil(k * budget)
}

#[test]
fn a_round_spends_or_reports_every_unit() {
    let turn = Share::of(TURN.0, TURN.1).unwrap();
    let mut allocator = Allocator::new(3, turn, 4);
    let mut paid = [false; 4];
    for (demand, weights, unused) in [
        // No port can use a unit.
        ([false; 4], [5; 4], 3),
        // Two ports for three units, with no weight between them.
        ([true, false, true, false], [0, 9, 0, 9], 1),
        // Tied weights.
        ([true; 4], [7; 4], 0),
    ] {
        assert_eq!(allocator.grant(&demand, &weights, &mut paid), unused);
        let granted = paid.iter().filter(|&&p| p).count() as u64;
        assert_eq!(granted + unused, 3);
        assert!(paid.iter().zip(&demand).all(|(&p, &d)| d || !p));
    }
    // Tied weights over many rounds: each port within one unit of its share.
    let mut counts = [0u64; 4];
    for _ in 0..400 {
        assert_eq!(allocator.grant(&[true; 4], &[7; 4], &mut paid), 0);
        for (count, &p) in counts.iter_mut().zip(&paid) {
            *count += u64::from(p);
        }
    }
    assert!(counts.iter().all(|&c| c.abs_diff(300) <= 1), "{counts:?}");
}

const CYCLE: [i64; 5] = [3, 9, -4, 7, 0];
const LATE: [i64; 7] = [8, -2, 5, 1, 0, -6, 3];
const ROUNDS: usize = 600;
const REVERSED: usize = 300;
const CHANGED: usize = 400;

/// A cycle, a line, the cycle reversed in time from `REVERSED`, a copy of
/// the first port, a level that starts a cycle at `CHANGED`, and a level.
fn constructed() -> Vec<Vec<Option<i64>>> {
    (0..ROUNDS)
        .map(|t| {
            let cycle = CYCLE[t % 5];
            let reversed = if t < REVERSED {
                cycle
            } else {
                CYCLE[(5 - t % 5) % 5]
            };
            let late = if t < CHANGED { 50 } else { LATE[t % 7] };
            [cycle, 3 * t as i64, reversed, cycle, late, 50]
                .map(Some)
                .to_vec()
        })
        .collect()
}

#[test]
fn attention_moves_to_a_port_that_starts_changing() {
    let rows = constructed();
    let budget = 2;
    let policies = [
        Policy::Cheap,
        Policy::Equal,
        Policy::Weighted,
        Policy::Exhaustive,
    ];
    let [cheap, equal, weighted, exhaustive] = policies.map(|policy| {
        let report = replay(&rows, policy, budget);
        print("constructed", policy, budget, &report);
        report
    });
    for report in [&equal, &weighted] {
        assert_eq!(report.evaluations + report.unused, budget * ROUNDS as u64);
    }
    for report in [&cheap, &equal, &exhaustive] {
        assert_eq!(report.observations, weighted.observations);
    }
    let total = |r: &Report| r.ports.iter().map(|s| s.misses).sum::<u64>();
    println!(
        "misses: cheap {}, equal {}, weighted {}, exhaustive {}",
        total(&cheap),
        total(&equal),
        total(&weighted),
        total(&exhaustive)
    );
    assert!(total(&exhaustive) < total(&weighted) && total(&weighted) < total(&equal));
    // No port waits past the bound, quiet ones included.
    let limit = bound(rows[0].len() as u64, budget);
    assert!(weighted.ports.iter().all(|s| s.wait < limit), "{limit}");
    // The copy is granted as often as its original, within one unit.
    for report in [&equal, &weighted] {
        assert!(report.ports[0].paid.abs_diff(report.ports[3].paid) <= 1);
    }
    // Count the grants before the change with a run that stops there.
    let before = replay(&rows[..CHANGED], Policy::Weighted, budget);
    let quiet = before.ports[4].paid;
    let after = weighted.ports[4].paid - quiet;
    println!(
        "late port granted {quiet} in {} rounds before the change, {after} in {} after",
        CHANGED - WINDOW,
        ROUNDS - CHANGED
    );
    assert!(after * (CHANGED - WINDOW) as u64 > 2 * quiet * (ROUNDS - CHANGED) as u64);
    // Once its window fills, every expensive forecast of the cycle is exact.
    assert_eq!(exhaustive.ports[0].misses, WINDOW as u64 - 1);
    // Reversing the cycle in time costs less than one more cycle of misses.
    let reversal = exhaustive.ports[2].misses - exhaustive.ports[0].misses;
    println!("reversal: {reversal} more exhaustive misses than the unreversed copy");
    assert!(reversal < CYCLE.len() as u64);
}

#[test]
#[ignore = "pipe verified datatraining.txt then datatest2.txt on stdin"]
fn attention_office() {
    let mut lines = std::io::stdin().lock().lines().map(Result::unwrap);
    // No word, weight or credit crosses the gap between the files.
    for (name, count) in [("office first", 8143), ("office later", 9752)] {
        let rows: Vec<Vec<Option<i64>>> = office(&mut lines, count)
            .into_iter()
            .map(|row| row.map(|x| Some((x * 1000.).round() as i64)).to_vec())
            .collect();
        for (policy, budget) in [
            (Policy::Cheap, 0),
            (Policy::Equal, 1),
            (Policy::Weighted, 1),
            (Policy::Equal, 2),
            (Policy::Weighted, 2),
            (Policy::Exhaustive, 4),
        ] {
            let report = replay(&rows, policy, budget);
            assert_eq!(report.observations, 4 * count as u64);
            print(name, policy, budget, &report);
        }
    }
    assert!(lines.next().is_none());
}
