//! Online experiment. Only the grader sees unpaid counts and errors.
use super::{HIGH_TOTAL, READ_PRICE_DENOMINATOR, Rng, TRAIN_SEED, bit, choose, parse_recorded};
use std::collections::VecDeque;

const FEE: u64 = READ_PRICE_DENOMINATOR; // units per mistake; one unit per scalar
const PROBE: usize = 64;
const PERIOD: usize = 256;
type Block = [(u64, bool); PROBE - 1];
type Edge = (bool, usize);

struct Machine {
    group: Vec<usize>,
    edges: Vec<[Edge; 2]>,
}

// History h followed by bit b indexes row 2h+b. The low bits of that
// index are the next history. Stop only when both labelled edges agree.
fn compact(table: &[bool]) -> Machine {
    let n = table.len() / 2;
    let mut group = vec![0; n];
    let mut next = vec![0; n];
    let mut edges = Vec::with_capacity(n);
    loop {
        edges.clear();
        for (h, id) in next.iter_mut().enumerate() {
            let pair = [2 * h, 2 * h + 1].map(|i| (table[i], group[i % n]));
            *id = edges.iter().position(|p| *p == pair).unwrap_or_else(|| {
                edges.push(pair);
                edges.len() - 1
            });
        }
        if group == next {
            return Machine { group, edges };
        }
        std::mem::swap(&mut group, &mut next);
    }
}

#[test]
fn compact_states_agree_exactly_on_every_continuation() {
    for width in 1..=4 {
        let n = 1 << (width - 1);
        for mask in 0..1_u32 << (2 * n) {
            let table: Vec<_> = (0..2 * n).map(|i| mask & (1 << i) != 0).collect();
            let m = compact(&table);
            // After width-1 new bits the old history is gone. Compute each
            // output directly from the concatenated word, without transitions.
            let mut signatures = [0; 8];
            for h in 0..n {
                for len in 1..width {
                    for suffix in 0..1 << len {
                        let i = ((h << len) | suffix) % (2 * n);
                        signatures[h] = 2 * signatures[h] + bit(table[i]);
                    }
                }
                for a in 0..h {
                    assert_eq!(m.group[a] == m.group[h], signatures[a] == signatures[h]);
                }
                for i in [2 * h, 2 * h + 1] {
                    assert_eq!(m.edges[m.group[h]][i % 2], (table[i], m.group[i % n]));
                }
            }
        }
    }
}

#[derive(Clone, Copy, Debug)]
enum Rule {
    Table,
    Current,
    Lag,
    Force(bool), // same fit; decline reads that only change the next state
}

struct Model {
    cut: u64,
    warm: usize,
    prior: bool,
    machine: Machine,
    gain: f64,
}

fn fit(blocks: &VecDeque<Block>, rule: Rule) -> Option<Model> {
    let mut xs: Vec<_> = blocks.iter().flatten().map(|&(x, _)| x).collect();
    let n = xs.len();
    let cut = (*xs.select_nth_unstable(n / 2).1).max(1);
    let highs = blocks.iter().flatten().filter(|s| s.1).count();
    let prior = highs > n / 2;
    let base = highs.min(n - highs);
    let mut best = None;
    // Charge one training mistake per extra entry. At most 252 labels,
    // so even a perfect 128-entry table cannot pay for itself.
    for warm in 0.. {
        let size = 2 << warm;
        if size > base {
            break;
        }
        let mut counts = vec![[0_u32; 2]; size];
        let mut errors = 0;
        for block in blocks {
            let mut h = 0;
            for (t, &(x, y)) in block.iter().enumerate() {
                h = (2 * h + bit(x >= cut)) % size;
                if t < warm {
                    errors += bit(prior != y);
                } else {
                    counts[h][bit(y)] += 1;
                }
            }
        }
        let table: Vec<_> = if matches!(rule, Rule::Lag) {
            let wrong: u32 = counts
                .iter()
                .enumerate()
                .map(|(i, c)| c[bit(i < size / 2)])
                .sum();
            let invert = 2 * wrong as usize > n - warm * blocks.len();
            (0..size).map(|i| (i >= size / 2) ^ invert).collect()
        } else {
            counts.iter().map(|&c| choose(c, false)).collect()
        };
        let machine = compact(&table);
        let mut reads = warm * blocks.len();
        for (i, c) in counts.iter().enumerate() {
            errors += c[bit(!table[i])] as usize;
            let [a, b] = machine.edges[machine.group[i / 2]];
            if a != b {
                reads += (c[0] + c[1]) as usize;
            }
        }
        let loss = (errors + size - 1) as u64 * FEE + reads as u64;
        let gain = (base as u64 * FEE).saturating_sub(loss) as f64 / n as f64;
        if gain > 0.0 && best.as_ref().is_none_or(|m: &Model| gain > m.gain) {
            best = Some(Model {
                cut,
                warm,
                prior,
                machine,
                gain,
            });
        }
        if matches!(rule, Rule::Current) {
            break;
        }
    }
    best
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Menu {
    Counts,
    Score,
}

#[derive(Default, Debug, PartialEq, Eq)]
struct Receipt {
    counts: [Option<u64>; 4],
    alert: bool,
    previous_label: Option<bool>,
    states: usize,
}

impl Receipt {
    // Score menu: one known count can force high, never low.
    fn label(&self) -> Option<bool> {
        self.previous_label.or_else(|| {
            self.counts
                .iter()
                .flatten()
                .any(|&x| x > HIGH_TOTAL)
                .then_some(true)
        })
    }

    fn fees(&self) -> i64 {
        self.counts.iter().flatten().count() as i64 + i64::from(self.previous_label.is_some())
    }
}

#[derive(Default, Debug)]
struct Bill {
    errors: u64,
    counts: u64,
    scores: u64,
    later: u64,
}

impl Bill {
    fn total(&self) -> u64 {
        FEE * self.errors + self.counts + self.scores
    }
}

type Row = [u64; 4];
fn high(row: &Row) -> bool {
    row.iter().sum::<u64>() > HIGH_TOTAL
}

// A purchase of the preceding prediction's correctness is equivalent to
// revealing that binary label. Release it only after locking this prediction.
struct Market<'a> {
    menu: Menu,
    data: &'a [(Row, bool)],
    tick: usize,
    bill: Bill,
    receipt: Receipt,
    // When auditing, remember whether the preceding forecast differed from low.
    audit: Option<bool>,
    log: &'a mut dyn FnMut(usize, Receipt),
}

impl Market<'_> {
    fn count(&mut self, channel: usize) -> u64 {
        let x = self.data[self.tick].0[channel];
        assert!(self.receipt.counts[channel].replace(x).is_none());
        self.bill.counts += 1;
        x
    }

    fn commit(&mut self, alert: bool, score: bool) -> Option<bool> {
        let mut r = std::mem::take(&mut self.receipt);
        if self.menu == Menu::Score {
            assert!(r.counts.iter().flatten().count() <= 1);
        }
        r.alert = alert;
        self.bill.errors += u64::from(alert != self.data[self.tick].1);
        let audit = !score && self.audit == Some(true) && r.label().is_none();
        self.audit = self.audit.map(|_| alert);
        r.previous_label = (score || audit).then(|| {
            assert_eq!(self.menu, Menu::Score);
            self.bill.scores += 1;
            self.data[self.tick - 1].1
        });
        let reply = r.previous_label.filter(|_| score); // no audit feedback
        (self.log)(self.tick, r);
        self.tick += 1;
        reply
    }
}

fn learn(market: &mut Market<'_>, rule: Rule, offset: usize) {
    let mut memory: [VecDeque<Block>; 4] = std::array::from_fn(|_| VecDeque::with_capacity(4));
    let mut models: [Option<Model>; 4] = std::array::from_fn(|_| None);
    let mut prior = false;
    let scores = market.menu == Menu::Score;
    let end = market.data.len();
    for (turn, start) in (0..end).step_by(PERIOD).enumerate() {
        let j = (turn + offset) % 4;
        let ports = if scores { j..j + 1 } else { 0..4 };
        let mut blocks = [[(0, false); PROBE - 1]; 4];
        let mut prev = [0; 4];
        for i in 0..PROBE.min(end - start) {
            let mut row = [0; 4];
            for c in ports.clone() {
                row[c] = market.count(c);
            }
            let reply = market.commit(prior, scores && i > 0);
            if i > 0 {
                let y = reply.unwrap_or_else(|| high(&row));
                for c in ports.clone() {
                    blocks[c][i - 1] = (prev[c], y);
                }
            }
            prev = row;
        }
        if market.tick == end {
            break;
        }
        prior = blocks[j].iter().filter(|s| s.1).count() >= PROBE / 2;
        for c in ports {
            let samples = &mut memory[c];
            if samples.len() == 4 {
                samples.pop_front();
            }
            samples.push_back(blocks[c]);
            models[c] = fit(samples, rule);
        }
        let selected = models
            .iter()
            .enumerate()
            .filter_map(|(c, m)| Some((c, m.as_ref()?)))
            .min_by(|a, b| b.1.gain.total_cmp(&a.1.gain));
        let mut state = 0;
        for i in 0..(PERIOD - PROBE).min(end - market.tick) {
            let Some((c, m)) = selected else {
                market.commit(prior, false);
                continue;
            };
            market.receipt.states = m.machine.edges.len();
            if i < m.warm {
                state = 2 * state + bit(market.count(c) >= m.cut);
                if i + 1 == m.warm {
                    state = m.machine.group[state];
                }
                market.commit(m.prior, false);
                continue;
            }
            let [a, b] = m.machine.edges[state];
            let take_high = if a == b {
                false
            } else if a.0 != b.0 {
                market.count(c) >= m.cut
            } else if let Rule::Force(choice) = rule {
                choice
            } else {
                market.bill.later += 1;
                market.count(c) >= m.cut
            };
            let (alert, next) = if take_high { b } else { a };
            state = next;
            market.commit(alert, false);
        }
    }
}

fn majority(market: &mut Market<'_>) {
    let mut history = 0_u16;
    let mut used = 0;
    let mut push = |y| {
        history = (history << 1) | u16::from(y);
        used = (used + 1).min(16);
        2 * history.count_ones() > used
    };
    let mut alert = false;
    for t in 0..market.data.len() {
        if market.menu == Menu::Counts {
            let mut sum = 0;
            for i in 0..4 {
                sum += market.count(i);
                if sum > HIGH_TOTAL {
                    break;
                }
            }
            alert = push(sum > HIGH_TOTAL);
        }
        if let Some(y) = market.commit(
            alert,
            market.menu == Menu::Score && t > 0 && t + 1 < market.data.len(),
        ) {
            alert = push(y);
        }
    }
}

fn run(
    data: &[(Row, bool)],
    menu: Menu,
    policy: impl FnOnce(&mut Market<'_>),
    mut log: impl FnMut(usize, Receipt),
) -> Bill {
    let mut market = Market {
        menu,
        data,
        tick: 0,
        bill: Bill::default(),
        receipt: Receipt::default(),
        audit: None,
        log: &mut log,
    };
    policy(&mut market);
    assert_eq!(market.tick, data.len());
    market.bill
}

fn decisions(rows: &[Row]) -> Vec<(Row, bool)> {
    rows.windows(2).map(|p| (p[0], high(&p[1]))).collect()
}

#[test]
#[ignore = "prepare and link trace (docs/README.md#replay-recordings)"]
fn pay_from_the_first_forecast() {
    let data = decisions(&parse_recorded());
    let low = data.iter().filter(|x| x.1).count() as u64 * FEE;
    println!("always low: {low}/64");
    for menu in [Menu::Counts, Menu::Score] {
        let simple = run(&data, menu, majority, |_, _| {});
        println!("{menu:?} majority: {simple:?} {}/64", simple.total());
        let trial = |rule, offset| {
            let b = run(&data, menu, |m| learn(m, rule, offset), |_, _| {});
            println!("{menu:?} {rule:?} start {offset}: {b:?} {}/64", b.total());
            b
        };
        let full = trial(Rule::Table, 0);
        assert!(simple.total() < full.total() && full.total() < low);
        for rule in [Rule::Current, Rule::Force(false), Rule::Force(true)] {
            let other = trial(rule, 0);
            assert!(other.total() > full.total());
            assert!(other.later == 0 && other.scores == full.scores);
        }
        if menu == Menu::Score {
            assert!(trial(Rule::Table, 1).total() > low);
        }
    }
}

// Endpoints for both mistakes and bill minus always-low. On a high alert
// each unknown label can favor or oppose us. On low it changes both bills alike.
fn limits(log: &[Receipt]) -> [(u64, i64); 2] {
    let mut bounds = [(0, 0); 2];
    for (t, r) in log.iter().enumerate() {
        let fees = r.fees();
        let label = log.get(t + 1).and_then(Receipt::label);
        for (oppose, (mistakes, gap)) in [false, true].into_iter().zip(&mut bounds) {
            let wrong = label.map_or(oppose, |y| y != r.alert);
            *mistakes += u64::from(wrong);
            *gap += fees;
            if r.alert {
                *gap += if wrong { FEE as i64 } else { -(FEE as i64) };
            }
        }
    }
    bounds
}

// Pad everything older than the ninth one or eighth zero with the opposite bit.
fn decisive(mut word: u16) -> u16 {
    while word.count_ones() > 9 {
        word ^= 1 << word.ilog2();
    }
    while word.count_ones() < 8 {
        word ^= 1 << (!word).ilog2();
    }
    word
}

#[test]
fn a_decisive_suffix_needs_the_pending_alert_too() {
    let mut states = std::collections::HashSet::new();
    for word in 0..=u16::MAX {
        let tail = decisive(word);
        let alert = word.count_ones() > 8;
        assert_eq!(tail.count_ones() > 8, alert);
        for y in [0, 1] {
            let next = decisive((word << 1) | y);
            assert_eq!(decisive((tail << 1) | y), next);
            states.insert((next, alert));
        }
    }
    assert_eq!(states.len(), 37_180);
}

// Before t the word ends at t-1. The key's low bit is the forecast
// already made from labels through t-2, not the word's majority.
fn majority_limits(log: &[Receipt]) -> [i64; 2] {
    let tails: Vec<_> = (0..=u16::MAX).map(decisive).collect();
    const EMPTY: [i32; 2] = [i32::MAX, i32::MIN];
    let mut gaps = vec![EMPTY; 1 << 17];
    let mut next = vec![EMPTY; 1 << 17];
    gaps[0] = [0, 0];
    let mut active = vec![0_usize];
    let mut reached = Vec::new();
    for (t, r) in log.iter().enumerate() {
        let label = log.get(t + 1).and_then(Receipt::label);
        for key in active.drain(..) {
            let [lo, hi] = std::mem::replace(&mut gaps[key], EMPTY);
            let word = (key >> 1) as u16;
            let pending = key & 1 != 0;
            let alert = 2 * word.count_ones() > t.min(16) as u32;
            for y in [false, true] {
                if label.is_some_and(|known| known != y) {
                    continue;
                }
                let raw = (word << 1) | u16::from(y);
                let tail = if t < 15 { raw } else { tails[raw as usize] };
                let dest = 2 * usize::from(tail) + bit(alert);
                let cost = i32::from(r.alert != y) - i32::from(pending != y);
                let bounds = &mut next[dest];
                if *bounds == EMPTY {
                    reached.push(dest);
                }
                bounds[0] = bounds[0].min(lo + cost);
                bounds[1] = bounds[1].max(hi + cost);
            }
        }
        std::mem::swap(&mut gaps, &mut next);
        std::mem::swap(&mut active, &mut reached);
    }
    let fees = log.iter().map(Receipt::fees).sum::<i64>() - log.len().saturating_sub(2) as i64;
    let lo = active.iter().map(|&i| gaps[i][0]).min().unwrap();
    let hi = active.iter().map(|&i| gaps[i][1]).max().unwrap();
    [lo, hi].map(|d| fees + FEE as i64 * i64::from(d))
}

#[test]
fn buying_the_pivotal_score_still_leaves_the_final_target_sealed() {
    // Both buy 0(01)^8. Only the rival needs x, bought after the second low.
    for audit in [None, Some(false), Some(true)] {
        let mut receipts = Vec::new();
        let mut extremes = [i64::MAX, i64::MIN];
        for suffix in 0..8 {
            let x = suffix & 4 != 0;
            if audit.is_some_and(|known| known != x) {
                continue;
            }
            let mut rows = [[0; 4]; 21];
            for (t, row) in rows[1..].iter_mut().enumerate() {
                let y = if t < 17 {
                    t > 0 && t % 2 == 0
                } else {
                    suffix & (1 << (19 - t)) != 0
                };
                row[0] = u64::from(y) * (HIGH_TOTAL + 1);
            }
            let data = decisions(&rows);
            let buyer = run(
                &data,
                Menu::Score,
                |m| {
                    for t in 0..20 {
                        m.commit(false, (1..=17).contains(&t) || (audit.is_some() && t == 18));
                    }
                },
                |t, r| {
                    if t == receipts.len() {
                        receipts.push(r);
                    } else {
                        assert_eq!(receipts[t], r);
                    }
                },
            );
            let rival = run(&data, Menu::Score, majority, |t, r| {
                assert_eq!(r.alert, t == 19 && x);
                if t == 18 {
                    assert_eq!(r.previous_label, Some(x));
                }
            });
            let gap = buyer.total() as i64 - rival.total() as i64;
            if audit.is_none() && suffix & 3 == 1 {
                assert_eq!(gap, if x { 63 } else { -1 });
            }
            extremes = [extremes[0].min(gap), extremes[1].max(gap)];
        }
        assert_eq!(majority_limits(&receipts), extremes);
        if audit == Some(true) {
            assert_eq!(extremes, [-64, 64]);
        }
    }
}

#[test]
fn a_last_high_alert_can_still_reverse_the_bill() {
    let last = Receipt {
        counts: [Some(HIGH_TOTAL + 1), None, None, None],
        alert: true,
        ..Receipt::default()
    };
    // The count pins today's label, not the target of today's alert.
    assert_eq!(limits(&[last]), [(0, 1 - FEE as i64), (1, 1 + FEE as i64)]);
}

#[test]
#[ignore = "prepare and link trace (docs/README.md#replay-recordings)"]
fn the_same_paid_replies_can_hide_opposite_results() {
    let mut rows = parse_recorded();
    let data = decisions(&rows);
    let rival = run(&data, Menu::Score, majority, |_, _| {});
    let mut log: Vec<Receipt> = Vec::with_capacity(data.len());
    for audit in [false, true] {
        let policy = |m: &mut Market<'_>| {
            m.audit = audit.then_some(false);
            learn(m, Rule::Table, 0);
        };
        let bill = run(&data, Menu::Score, policy, |t, r| {
            if audit {
                if t > 0 && log[t - 1].alert && log[t].label().is_none() {
                    assert_eq!(r.previous_label, Some(data[t - 1].1));
                    log[t].previous_label = r.previous_label;
                }
                assert_eq!(log[t], r);
            } else {
                log.push(r);
            }
        });
        let bounds = limits(&log);
        let range = majority_limits(&log);
        let grade = bill.total() as i64 - rival.total() as i64;
        println!("audit={audit}, excess over majority {range:?}, recorded {grade}");
        assert_eq!(
            (range, grade),
            if audit {
                ([-166_794, 353_654], 24_566)
            } else {
                ([-261_862, 399_130], 22_618)
            }
        );
        println!(
            "audit={audit}, scores={}, (mistakes, excess bill) {bounds:?}",
            bill.scores
        );
        assert!(bounds[0].0 < bill.errors && bill.errors < bounds[1].0);
        assert!(bounds[0].1 < 0);
        if audit {
            assert!(bounds[1].1 < 0);
            assert_eq!(
                bounds[1].1 - bounds[0].1,
                2 * FEE as i64 * i64::from(log.last().unwrap().alert)
            );
        } else {
            assert!(bounds[1].1 > 0);
        }

        // Complete the tape without consulting hidden labels, even on its
        // last row: there is no purchase opportunity after the final forecast.
        let unpaid = Receipt::default();
        for (oppose, bound) in [false, true].into_iter().zip(bounds) {
            for (t, r) in log.iter().enumerate() {
                let next = log.get(t + 1).unwrap_or(&unpaid);
                let mut row = next.counts.map(Option::unwrap_or_default);
                if next.previous_label.unwrap_or(r.alert ^ oppose) {
                    row[bit(next.counts[0].is_some())] = HIGH_TOTAL + 1;
                }
                rows[t + 1] = row;
            }
            let b = run(&decisions(&rows), Menu::Score, policy, |t, r| {
                assert_eq!(r, log[t])
            });
            let low = rows[1..].iter().filter(|row| high(row)).count() as u64 * FEE;
            assert_eq!((b.errors, b.total() as i64 - low as i64), bound);
        }
    }
}

#[test]
fn even_adaptive_pairs_miss_the_parity_of_the_three_counts() {
    // Give the buyer the cue for free. Its second index may depend on the
    // first reply. The future triple itself fixes the hidden orientation.
    for cue in [false, true] {
        for first in 0..3 {
            for policy in 0..4 {
                let mut hist = [[0; 4]; 2];
                let mut highs = [0; 2];
                for word in 0_u32..8 {
                    let odd = word.count_ones() % 2 == 1;
                    let world = bit(odd ^ cue);
                    let a = (word >> first) & 1;
                    let second = (first + 1 + ((policy >> a) & 1)) % 3;
                    let b = (word >> second) & 1;
                    hist[world][(2 * a + b) as usize] += 1;
                    highs[world] += bit(8 * u64::from(word.count_ones()) > HIGH_TOTAL);
                }
                assert_eq!(hist, [[1; 4]; 2]);
                assert_eq!(highs, if cue { [1, 3] } else { [3, 1] });
            }
        }
    }
}

#[test]
fn the_same_delay_can_require_different_memories() {
    const LENGTH: usize = 8003;
    let mut rng = Rng(TRAIN_SEED);
    let mut history = 0_u8;
    let data: Vec<_> = (0..3 * LENGTH)
        .map(|t| {
            let row = std::array::from_fn(|_| u64::from(rng.bit()));
            let y = if t / LENGTH == 1 {
                history.count_ones() >= 2
            } else {
                history >= 4
            };
            history = (2 * history + row[3] as u8) & 7;
            (row, y)
        })
        .collect();
    for rule in [Rule::Table, Rule::Lag] {
        let mut end_states = [0; 3];
        let mut errors = [0; 3];
        let b = run(
            &data,
            Menu::Score,
            |m| learn(m, rule, 0),
            |t, r| {
                let part = t / LENGTH;
                errors[part] += bit(r.alert != data[t].1);
                // Check decisions too: a state count alone cannot identify a rule.
                if matches!(rule, Rule::Table)
                    && t % LENGTH >= LENGTH - PERIOD
                    && t % PERIOD >= PROBE + 3
                {
                    assert_eq!(r.alert, data[t].1);
                }
                if r.states != 0 {
                    end_states[part] = r.states;
                }
            },
        );
        println!(
            "{rule:?} final states {end_states:?}, errors {errors:?}, {b:?} {}/64",
            b.total()
        );
        if matches!(rule, Rule::Table) {
            assert_eq!(end_states, [8, 6, 8]);
        }
    }
}
