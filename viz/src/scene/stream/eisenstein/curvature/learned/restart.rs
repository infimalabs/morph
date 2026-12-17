//! Fixed age, live comparison, and budgeted restart on paired receipts.
use super::{AGES, HORIZON, Learner, frame, minus, norm, sample, signed, split};
use std::collections::VecDeque;

const FREEZE: usize = 2000;
const CEILING: usize = AGES[2];
pub(super) type Contrast = [i128; 2];

// A cold search needs the oldest lag plus a complete score window.
const UPDATES: usize = CEILING + HORIZON;
const WIDTH: usize = 2 * CEILING + 1;
const ROUND: usize = UPDATES * WIDTH;
const BUDGET: usize = 2 * ROUND;
const INTERVAL: usize = 20 * HORIZON;

pub(super) fn loss(actual: Contrast, predicted: Contrast) -> u128 {
    norm(minus(actual, predicted)) as u128
}

struct Monitor {
    rule: Rule,
    method: usize,
    alarm: bool,
    // Nonoverlapping batches of paired receipts. Neither forecast is refitted.
    batch: usize,
    costs: [u128; 2],
    search: Option<Learner>,
    charged: usize,
    checks: usize,
    changes: usize,
    peak: usize,
}

impl Monitor {
    fn new(pool: &Learner, method: usize, alarm: bool) -> Self {
        let rule = Rule::extract(pool, method);
        Self {
            peak: rule.age + 1 + 2 * usize::from(alarm),
            rule,
            method,
            alarm,
            batch: 0,
            costs: [0; 2],
            checks: 0,
            search: None,
            charged: 0,
            changes: 0,
        }
    }

    fn label(&self) -> &'static str {
        if self.alarm { "alarm" } else { "clock" }
    }

    fn report(&self) {
        println!(
            "{} cumulative: {} discovery charges, {} paired checks, {} changes, peak {} contrast slots",
            self.label(),
            self.charged,
            self.checks,
            self.changes,
            self.peak
        );
    }

    fn settle(
        &mut self,
        t: usize,
        row: Option<Contrast>,
        offer: Option<Contrast>,
        line: Option<Contrast>,
    ) {
        self.rule.push(row);
        let Some(z) = row else {
            if self.search.take().is_some() {
                println!("{} aborted {t}, no refund: {}", self.label(), self.charged);
            }
            self.batch = 0;
            self.costs = [0; 2];
            return;
        };
        if let Some(pool) = &mut self.search {
            // The incumbent keeps issuing while the cold pool learns.
            pool.push(z);
            self.charged += WIDTH;
            let n = pool.past.len();
            self.peak = self
                .peak
                .max(self.rule.age + 1 + 2 * usize::from(self.alarm) + n);
            if n == UPDATES + 1 {
                let next = pool.forecast.unwrap().0;
                self.rule = Rule::extract(pool, next);
                self.changes += usize::from(next != self.method);
                self.method = next;
                self.search = None;
                println!(
                    "{} settled {t}: method {next}, charged {}",
                    self.label(),
                    self.charged
                );
            }
            return;
        }
        if self.charged + ROUND > BUDGET {
            return;
        }
        if self.alarm {
            let (Some(fixed), Some(line)) = (offer, line) else {
                return;
            };
            self.checks += 1;
            self.costs[0] += loss(z, fixed);
            self.costs[1] += loss(z, line);
            self.batch += 1;
            if self.batch < HORIZON {
                return;
            }
            let [incumbent, local] = self.costs;
            self.batch = 0;
            self.costs = [0; 2];
            if incumbent <= local {
                return;
            }
            print!("{incumbent} > {local}: ");
        } else if !(t + 1 - FREEZE).is_multiple_of(INTERVAL) {
            return;
        }
        // Use just this reading. No replay of the line or the rule's changes.
        let mut cold = Learner::new(CEILING);
        cold.push(z);
        self.search = Some(cold);
        println!(
            "{} seed {t}, charge next {}..={} at {WIDTH} each",
            self.label(),
            t + 1,
            t + UPDATES
        );
    }
}

// Audit only. Neither the other offers nor the partition boundaries are
// exposed to a sleeping policy. last_bad is a one-based offset, zero if exact.
#[derive(Default, Debug)]
struct Comparison {
    rows: usize,
    shared: usize,
    refused: [usize; 4],
    loss: [u128; 4],
    last_bad: [usize; 4],
}

impl Comparison {
    fn observe(&mut self, offers: [Option<Contrast>; 4], row: Option<Contrast>) {
        self.rows += 1;
        let Some(z) = row else { return };
        let shared = offers.iter().all(Option::is_some);
        self.shared += usize::from(shared);
        for (j, offer) in offers.into_iter().enumerate() {
            self.refused[j] += usize::from(offer.is_none());
            if offer != Some(z) {
                self.last_bad[j] = self.rows;
            }
            if shared {
                self.loss[j] += loss(z, offer.unwrap());
            }
        }
    }
}

// z[t-1] + sign * (z[t-age] - z[t-age-1]). Persistence has age zero.
struct Rule {
    age: usize,
    sign: i128,
    last: Option<Contrast>,
    changes: VecDeque<Contrast>,
}

impl Rule {
    fn extract(pool: &Learner, method: usize) -> Self {
        let age = pool.ages[method.div_ceil(2)];
        let mut rule = Self {
            age,
            sign: if method == 0 {
                0
            } else if method % 2 == 1 {
                1
            } else {
                -1
            },
            last: None,
            changes: VecDeque::with_capacity(age),
        };
        for &z in pool.past.iter().skip(pool.past.len() - age - 1) {
            rule.push(Some(z));
        }
        rule
    }

    fn forecast(&self) -> Option<Contrast> {
        let b = self.last?;
        if self.age == 0 {
            return Some(b);
        }
        if self.changes.len() < self.age {
            return None;
        }
        Some(core::array::from_fn(|i| {
            b[i] + self.sign * self.changes[0][i]
        }))
    }

    fn push(&mut self, row: Option<Contrast>) {
        if let Some(now) = row {
            if self.age > 0
                && let Some(last) = self.last
            {
                if self.changes.len() == self.age {
                    self.changes.pop_front();
                }
                self.changes.push_back(minus(now, last));
            }
        } else {
            self.changes.clear();
        }
        self.last = row;
    }
}

struct Trial {
    live: Learner,
    winner: usize,
    fixed: Rule,
    line: Rule,
    previous: Option<usize>,
    monitors: [Monitor; 2],
    tick: usize,
}

#[derive(Debug, Default)]
struct Block {
    missing: usize,
    refused: [usize; 3],
    shared: usize,
    loss: [u128; 3],
    scored: usize,
    switches: usize,
    comparison: Comparison,
}

impl Trial {
    fn train(feed: impl Fn(usize) -> Contrast) -> Self {
        let mut live = Learner::new(CEILING);
        let mut previous = None;
        for t in 0..FREEZE {
            previous = live.forecast.map(|(j, _)| j);
            live.push(feed(t));
        }
        let winner = live.forecast.unwrap().0;
        let fixed = Rule::extract(&live, winner);
        let line = Rule::extract(&live, 1);
        println!(
            "freeze at {FREEZE}: {}; prefix scored {}",
            super::name(winner),
            (FREEZE - 1) * live.standings.len()
        );
        Self {
            monitors: [true, false].map(|alarm| Monitor::new(&live, winner, alarm)),
            tick: FREEZE,
            live,
            winner,
            fixed,
            line,
            previous,
        }
    }

    // Boundaries only partition the bill; no predictor sees them. One score
    // is a candidate charged on a new target, not expiry of an old charge.
    fn measure(&mut self, label: &str, rows: impl Iterator<Item = Option<Contrast>>) -> Block {
        let mut result = Block::default();
        for row in rows {
            let fixed = self.fixed.forecast();
            let line = self.line.forecast();
            let live = self.live.forecast;
            let live_value = live.map(|(_, value)| value);
            let [alarm, clock] = self.monitors.each_ref().map(|m| m.rule.forecast());
            result
                .comparison
                .observe([fixed, live_value, alarm, clock], row);
            for (monitor, offer) in self.monitors.iter_mut().zip([alarm, clock]) {
                monitor.settle(self.tick, row, offer, line);
            }
            self.tick += 1;
            let at = self.live.past.len();
            assert_eq!(fixed, self.live.predict(self.winner, at));
            assert_eq!(line, self.live.predict(1, at));
            self.fixed.push(row);
            self.line.push(row);
            let Some(z) = row else {
                result.missing += 1;
                self.previous = None;
                self.live = Learner::new(CEILING);
                continue;
            };
            let offers = [fixed, live_value, line];
            for (refused, offer) in result.refused.iter_mut().zip(offers) {
                *refused += usize::from(offer.is_none());
            }
            if let [Some(a), Some(b), Some(c)] = offers {
                result.shared += 1;
                for (total, offer) in result.loss.iter_mut().zip([a, b, c]) {
                    *total += loss(z, offer);
                }
            }
            let method = live.map(|(j, _)| j);
            result.switches += usize::from(self.previous.zip(method).is_some_and(|(a, b)| a != b));
            self.previous = method;
            if self.live.push(z).is_some() {
                result.scored += self.live.standings.len();
            }
        }
        println!("{label}: fixed/live/line, live scores and switches: {result:?}");
        for monitor in &self.monitors {
            monitor.report();
        }
        result
    }
}

pub(super) fn recorded(z: impl Fn(usize) -> Contrast, expected_live: (u128, usize)) {
    let mut trial = Trial::train(&z);
    let clean = trial.measure("recorded", (FREEZE..5000).map(|t| Some(z(t))));
    assert_eq!(clean.shared, 3000);
    assert_eq!((clean.loss[1], clean.switches), expected_live);
    let mut trial = Trial::train(&z);
    let gap = trial.measure(
        "omit 3500",
        (FREEZE..5000).map(|t| (t != 3500).then(|| z(t))),
    );
    assert_eq!(gap.refused, [trial.fixed.age + 1, 1, 2]);
    assert_eq!(gap.shared, 2999 - (trial.fixed.age + 1).max(2));
}

#[test]
fn a_frozen_half_turn_goes_stale_then_wins_on_return() {
    let six = |t| split(sample(t)).1;
    let mut trial = Trial::train(six);
    assert_eq!((trial.fixed.sign, trial.fixed.age), (-1, 3));
    let steady = trial.measure("six", (FREEZE..3000).map(|t| Some(six(t))));
    assert_eq!((steady.loss[0], steady.loss[1], steady.switches), (0, 0, 0));
    let nine = |t| Some(split(frame(t)).1);
    let early = trial.measure("first 70 slower", (3000..3070).map(nine));
    let late = trial.measure("last 930 slower", (3070..4000).map(nine));
    assert!(early.loss[1] > 0);
    assert_eq!(late.loss[1], 0);
    assert!(late.loss[0] > late.loss[1]);
    let back = trial.measure("first 70 back", (4000..4070).map(|t| Some(six(t))));
    assert!(back.loss[0] < back.loss[1]);
    let stable = trial.measure("last 930 back", (4070..5000).map(|t| Some(six(t))));
    assert_eq!((stable.loss[0], stable.loss[1]), (0, 0));
}

fn wave(t: usize, end: usize) -> Contrast {
    if (3000..end).contains(&t) {
        split(frame(t)).1
    } else {
        split(sample(t)).1
    }
}

#[test]
fn restart_can_avoid_a_transient_but_lags_live_discovery() {
    for end in [4000, 3010] {
        let mut trial = Trial::train(|t| wave(t, end));
        let mut start = FREEZE;
        for stop in [3000, end, 5000] {
            let block = trial.measure(
                &format!("to {stop}"),
                (start..stop).map(|t| Some(wave(t, end))),
            );
            let c = block.comparison;
            assert_eq!(c.shared, stop - start);
            if end == 4000 && start >= 3000 {
                assert!(c.last_bad[2] < c.rows);
                assert!(c.loss[2] < c.loss[3]);
            }
            start = stop;
        }
        let [alarm, scheduled] = trial.monitors;
        assert_eq!(scheduled.charged, BUDGET);
        assert!(alarm.charged <= BUDGET);
        if end == 4000 {
            assert_eq!((alarm.changes, alarm.method), (2, 6));
        } else {
            assert_eq!(alarm.charged, 0);
        }
    }
}

#[test]
fn restart_decisions_precede_the_hidden_change_and_gaps_consume_budget() {
    let trace = |end, gap| {
        let mut trial = Trial::train(|t| wave(t, end));
        let [alarm, clock] = &mut trial.monitors;
        (FREEZE..4200)
            .map(|t| {
                let before = [&*alarm, &*clock].map(|m| (m.rule.forecast(), m.method, m.charged));
                let row = (Some(t) != gap).then(|| wave(t, end));
                let line = trial.line.forecast();
                trial.line.push(row);
                for (m, (offer, _, _)) in [&mut *alarm, &mut *clock].into_iter().zip(before) {
                    m.settle(t, row, offer, line);
                }
                before
            })
            .collect::<Vec<_>>()
    };
    let changed = trace(4000, None);
    assert_eq!(changed[..=1000], trace(3000, None)[..=1000]);
    assert_eq!(changed[..=2000], trace(4200, None)[..=2000]);
    let cut = trace(4000, Some(3250));
    assert_eq!(changed[..=1250], cut[..=1250]);
    assert_eq!(cut[1251][1], (None, 6, 50 * WIDTH));
    assert_eq!(cut[1254][1].2, 50 * WIDTH);
}

#[test]
fn two_identical_alarm_costs_hide_different_perfect_rivals() {
    let [a, b, c] = signed::STEPS;
    let cycles: [(&[_], u128); 3] = [(&[a, b], 3), (&[a, b, c], 3), (&[a, b, c, b], 8994)];
    for (cycle, expected) in cycles {
        let period = cycle.len();
        let step = |t: usize| cycle[t % period];
        let returns = |t| step(t) == step(t - 2);
        let mut trial = Trial::train(|_| [0, 0]);
        assert_eq!(trial.winner, 0);
        let mut point = [0, 0];
        let mut turns = signed::Turns::default();
        turns.push(Some(point));
        let mut signed_loss = 0;
        let rows = (0..3000).map(|t| {
            let prediction = turns.forecast();
            assert_eq!(prediction.is_some(), t >= 3);
            let issued = prediction.unwrap_or(point);
            if t >= 3 {
                // Repeat the last triple's return/visit decision, without turn signs.
                let lag = if returns(t - 1) { 2 } else { 3 };
                assert_eq!(minus(issued, point), step(t - lag));
            }
            let [x, y] = step(t);
            point = [point[0] + x, point[1] + y];
            let cost = loss(point, issued);
            if t >= 3 {
                assert_eq!(cost, 3 * u128::from(returns(t) != returns(t - 1)));
            }
            signed_loss += cost;
            turns.push(Some(point));
            Some(point)
        });
        let block = trial.measure("blind", rows);
        assert_eq!(signed_loss, expected);
        let alarm = block.comparison.loss[2];
        assert_eq!(alarm, 3000);
        println!("cycle {period}: signed with persistence {signed_loss}, alarm {alarm}");
        assert_eq!(block.loss[0], 3000);
        assert_eq!(block.loss[2], 1 + 2999 * 3);
        assert_eq!(trial.monitors[0].charged, 0);
        assert_eq!(trial.monitors[1].method, 2 * period - 1);
        assert!(block.comparison.loss[3] < block.comparison.loss[2]);
    }
}
