//! Persistence, the local line and old one-tick changes, added or
//! subtracted, compete before each contrast through Morph's own `lead`,
//! the competition its adaptive scalar reader runs.
use super::{AGES, minus, norm, split};
use crate::scene::stream::{counts::HORIZON, ordered::sample, strides::frame};
use morph::experimental::stream::lead;
use std::collections::VecDeque;

mod restart;
mod rungs;
mod signed;

/// Persistence first, then for each positive age on the chosen grid the
/// latest contrast plus, then minus, the change `k` ticks back. Plus at age
/// one is the local line. Each pays its squared error on the last
/// [`HORIZON`] targets; one short of history pays persistence's and is
/// silent, so it cannot be chosen.
struct Learner {
    ages: Vec<usize>,
    /// Ages from this index on are trial slots that [`Learner::explore`]
    /// refills from `queue`.
    fixed: usize,
    /// Ages off the grid, in the fixed order trial slots take them.
    queue: VecDeque<usize>,
    /// The oldest age any slot may hold.
    depth: usize,
    past: VecDeque<[i128; 2]>,
    standings: Vec<(u128, usize)>,
    /// Targets each method has paid for since it was admitted.
    scored: Vec<usize>,
    /// Each method's error on the latest contrast.
    paid: Vec<u128>,
    forecast: Option<(usize, [i128; 2])>,
    /// Method scores paid so far, warmups included.
    work: u64,
    /// By age: ever admitted, and ever scored on a full window.
    admitted: Vec<bool>,
    tried: Vec<bool>,
}

impl Learner {
    fn new(ceiling: usize) -> Self {
        Self::on((0..=ceiling).collect(), 0)
    }

    // Distinct Padovan ages, with the repeated initial values omitted.
    fn rungs(ceiling: usize) -> Vec<usize> {
        let mut ages = vec![0, 1];
        let (mut a, mut b, mut c) = (2, 3, 4);
        while a <= ceiling {
            ages.push(a);
            (a, b, c) = (b, c, a + b);
        }
        ages
    }

    fn ladder(ceiling: usize) -> Self {
        Self::on(Self::rungs(ceiling), 0)
    }

    /// The ladder with the ceiling itself as a last rung.
    fn last(ceiling: usize) -> Self {
        let mut ages = Self::rungs(ceiling);
        if ages.last() != Some(&ceiling) {
            ages.push(ceiling);
        }
        Self::on(ages, 0)
    }

    /// The ladder plus `slots` trial ages cycling through every other age
    /// up to the ceiling, smallest first.
    fn trial(ceiling: usize, slots: usize) -> Self {
        let rungs = Self::rungs(ceiling);
        let mut queue: VecDeque<_> = (2..=ceiling).filter(|k| !rungs.contains(k)).collect();
        let mut ages = rungs;
        ages.extend(queue.drain(..slots));
        let mut learner = Self::on(ages, slots);
        learner.queue = queue;
        learner.depth = ceiling;
        learner.admitted.resize(ceiling + 1, false);
        learner.tried.resize(ceiling + 1, false);
        learner
    }

    fn on(ages: Vec<usize>, slots: usize) -> Self {
        let methods = 2 * ages.len() - 1;
        let depth = *ages.iter().max().unwrap();
        let mut admitted = vec![false; depth + 1];
        for &k in &ages {
            admitted[k] = true;
        }
        Self {
            past: VecDeque::new(),
            fixed: ages.len() - slots,
            queue: VecDeque::new(),
            depth,
            ages,
            standings: vec![(0, 0); methods],
            scored: vec![0; methods],
            paid: vec![0; methods],
            forecast: None,
            work: 0,
            tried: vec![false; depth + 1],
            admitted,
        }
    }

    fn trial_slot(&self, j: usize) -> bool {
        j > 0 && j.div_ceil(2) >= self.fixed
    }

    // Method `j`'s forecast of the contrast at `at` from those before it.
    fn predict(&self, j: usize, at: usize) -> Option<[i128; 2]> {
        let b = self.past[at.checked_sub(1)?];
        if j == 0 {
            return Some(b);
        }
        let k = self.ages[j.div_ceil(2)];
        let a = self.past[at.checked_sub(k + 1)?];
        let [u, v] = minus(self.past[at - k], a);
        Some(if j % 2 == 1 {
            [b[0] + u, b[1] + v]
        } else {
            [b[0] - u, b[1] - v]
        })
    }

    fn cost(&self, j: usize, at: usize) -> (u128, bool) {
        let issued = self.predict(j, at);
        let value = issued.unwrap_or(self.past[at - 1]);
        (norm(minus(self.past[at], value)) as u128, issued.is_none())
    }

    /// Score every method on `c`, then choose for the next contrast. Returns
    /// the squared error of the previous choice, if there was one.
    fn push(&mut self, c: [i128; 2]) -> Option<u128> {
        let error = self
            .forecast
            .map(|(_, value)| norm(minus(c, value)) as u128);
        self.past.push_back(c);
        let n = self.past.len() - 1;
        if n > 0 {
            self.work += self.standings.len() as u64;
            for j in 0..self.standings.len() {
                let (loss, silent) = self.cost(j, n);
                self.scored[j] += 1;
                // A target scored before admission is never removed.
                let left = (self.scored[j] > HORIZON).then(|| self.cost(j, n - HORIZON));
                let standing = &mut self.standings[j];
                standing.0 += loss;
                standing.1 += usize::from(silent);
                if let Some((loss, silent)) = left {
                    standing.0 -= loss;
                    standing.1 -= usize::from(silent);
                }
                self.paid[j] = loss;
                if j % 2 == 1 && self.scored[j] == HORIZON {
                    self.tried[self.ages[j.div_ceil(2)]] = true;
                }
            }
        }
        // Keep the oldest age for the oldest scored target.
        if self.past.len() == HORIZON + self.depth + 2 {
            self.past.pop_front();
        }
        let at = self.past.len();
        // A trial age competes only once it has paid for a whole window.
        let standings = (0..self.standings.len()).map(|j| {
            let warm = !self.trial_slot(j) || self.scored[j] >= HORIZON;
            (warm && self.predict(j, at).is_some()).then_some(self.standings[j])
        });
        self.forecast = lead(standings).map(|(j, _)| (j, self.predict(j, at).unwrap()));
        error
    }

    /// Replace each trial age that has had its whole window and is neither
    /// the next forecast nor the zoned incumbent. Its scores go with it.
    fn explore(&mut self, held: Option<usize>) {
        let busy = |j| self.forecast.is_some_and(|(f, _)| f == j) || held == Some(j);
        let done: Vec<_> = (self.fixed..self.ages.len())
            .filter(|&i| self.scored[2 * i - 1] >= HORIZON && !busy(2 * i - 1) && !busy(2 * i))
            .collect();
        for i in done {
            let Some(next) = self.queue.pop_front() else {
                return;
            };
            self.queue.push_back(self.ages[i]);
            self.ages[i] = next;
            self.admitted[next] = true;
            for j in [2 * i - 1, 2 * i] {
                self.standings[j] = (0, 0);
                self.scored[j] = 0;
            }
        }
    }

    // The same leader contests the incumbent before the next target.
    // A refused comparison issues nothing; it cannot authorize a switch.
    fn zoned(&self, held: &mut Option<usize>) -> Option<(usize, [i128; 2])> {
        let (best, value) = self.forecast?;
        if let Some(old) = *held
            && old != best
            && !switch(self.standings[best].0, self.standings[old].0)?
        {
            return Some((old, self.predict(old, self.past.len())?));
        }
        *held = Some(best);
        Some((best, value))
    }
}

// For a positive challenger loss a below b, b/a exceeds plastic iff
// (b/a)^3 - b/a - 1 > 0. Compare the two unsigned sides, not a difference.
fn switch(a: u128, b: u128) -> Option<bool> {
    if a >= b || a == 0 {
        return Some(a < b);
    }
    Some(
        b.checked_pow(3)?
            > a.checked_pow(2)?
                .checked_mul(b)?
                .checked_add(a.checked_pow(3)?)?,
    )
}

#[test]
fn close_losses_keep_the_incumbent_and_overflow_does_not_authorize_a_switch() {
    assert_eq!(switch(0, 0), Some(false));
    assert_eq!(switch(0, u128::MAX), Some(true));
    assert_eq!(switch(1000, 1324), Some(false));
    assert_eq!(switch(1000, 1325), Some(true));
    assert_eq!(switch(1, u128::MAX), None);
    assert_eq!(switch((1 << 42) * 5 / 4, (1 << 42) * 3 / 2), None);
}

fn name(j: usize) -> String {
    match j {
        0 => "persistence".into(),
        _ => format!(
            "{} the change {} back",
            ["minus", "plus"][j % 2],
            j.div_ceil(2)
        ),
    }
}

#[derive(Default, Debug)]
struct Score {
    loss: u128,
    changes: usize,
    refused: usize,
    previous: Option<usize>,
}

impl Score {
    fn settle(&mut self, issued: Option<usize>, paid: &[u128], count: bool) {
        if count {
            if let Some(j) = issued {
                self.loss += paid[j];
                self.changes += usize::from(self.previous.is_some_and(|i| i != j));
            } else {
                self.refused += 1;
            }
        }
        self.previous = issued;
    }
}

#[derive(Default)]
struct Run {
    /// Only the hidden-change control needs the forecast history.
    choices: Vec<Option<(usize, [i128; 2])>>,
    zoned: Vec<Option<(usize, [i128; 2])>>,
    plain: Score,
    zone: Score,
    /// Each method's own squared error on the same targets, in hindsight.
    fixed: Vec<u128>,
    /// How often each method was chosen on those targets.
    chosen: Vec<usize>,
    /// Age of each forecast; only the hidden-change controls keep it.
    aged: Vec<Option<usize>>,
    /// Method scores paid by the end of each tick, likewise.
    spent: Vec<u64>,
    /// Method scores paid in all, warmups included.
    work: u64,
    /// By age: ever admitted, and ever scored on a whole window.
    admitted: Vec<bool>,
    tried: Vec<bool>,
}

/// A missing contrast starts a fresh learner: no change spans a gap.
fn run(rows: impl Iterator<Item = Option<[i128; 2]>>, mut learner: Learner, from: usize) -> Run {
    let methods = learner.standings.len();
    let mut held = None;
    let mut result = Run {
        fixed: vec![0; methods],
        chosen: vec![0; methods],
        ..Run::default()
    };
    for (t, row) in rows.enumerate() {
        let Some(c) = row else {
            learner.past.clear();
            learner.standings.fill((0, 0));
            learner.scored.fill(0);
            learner.forecast = None;
            held = None;
            result.plain.previous = None;
            result.zone.previous = None;
            if from == 0 {
                result.choices.push(None);
                result.zoned.push(None);
            }
            continue;
        };
        let choice = learner.forecast;
        let age = choice.map(|(j, _)| learner.ages[j.div_ceil(2)]);
        let zoned = learner.zoned(&mut held);
        learner.push(c);
        learner.explore(held);
        let j = choice.map(|(j, _)| j);
        result.plain.settle(j, &learner.paid, t >= from);
        result
            .zone
            .settle(zoned.map(|(i, _)| i), &learner.paid, t >= from);
        if t >= from
            && let Some(j) = j
        {
            result.chosen[j] += 1;
            for (total, paid) in result.fixed.iter_mut().zip(&learner.paid) {
                *total += paid;
            }
        }
        if from == 0 {
            result.choices.push(choice);
            result.zoned.push(zoned);
            result.aged.push(age);
            result.spent.push(learner.work);
        }
    }
    result.work = learner.work;
    result.admitted = learner.admitted;
    result.tried = learner.tried;
    result
}

/// Learned choices on the transfer replay's 3,000 targets, with memory for
/// each of its ages, beside every method fixed in hindsight.
pub(super) fn survey(z: impl Fn(usize) -> [i128; 2], expected: [(u128, usize); 5]) {
    let found = AGES.map(|ceiling| {
        let replay = |grid, learner: Learner| {
            let methods = learner.standings.len();
            let s = run((0..5000).map(|t| Some(z(t))), learner, 2000);
            assert_eq!((s.plain.refused, s.zone.refused), (0, 0));
            println!(
                "{grid} {ceiling}: {methods} scores per tick, loss/changes {}/{}, zoned {}/{}",
                s.plain.loss, s.plain.changes, s.zone.loss, s.zone.changes
            );
            s
        };
        let s = replay("every", Learner::new(ceiling));
        let sparse = replay("ladder", Learner::ladder(ceiling));
        if ceiling == 1 {
            assert_eq!(s.plain.loss, sparse.plain.loss);
            assert_eq!(s.zone.loss, sparse.zone.loss);
        }
        let best = (0..s.fixed.len()).min_by_key(|&j| s.fixed[j]).unwrap();
        let most = (0..s.chosen.len()).max_by_key(|&j| s.chosen[j]).unwrap();
        println!(
            "ceiling {ceiling}: learned {} with {} changes, chose {} {} times; \
             best in hindsight {} {}; persistence {}, line {}",
            s.plain.loss,
            s.plain.changes,
            name(most),
            s.chosen[most],
            name(best),
            s.fixed[best],
            s.fixed[0],
            s.fixed[1],
        );
        (s.plain.loss, s.plain.changes)
    });
    assert_eq!(found, expected);
    restart::recorded(z, found[2]);
}

#[test]
fn a_learned_sign_and_age_follow_a_hidden_change_in_rate() {
    // Six ticks a turn, then nine from tick 1,000; memory for 100 ticks.
    let (ceiling, change, end) = (AGES[2], 1000, 2000);
    let six = |t| Some(split(sample(t)).1);
    let slower = |t| {
        if t < change {
            six(t)
        } else {
            Some(split(frame(t)).1)
        }
    };
    for (grid, new) in [
        ("every", Learner::new as fn(usize) -> Learner),
        ("ladder", Learner::ladder),
    ] {
        let steady = run((0..end).map(six), new(ceiling), 0);
        let changed = run((0..end).map(slower), new(ceiling), 0);
        for (mode, before, after) in [
            ("plain", &steady.choices, &changed.choices),
            ("zone", &steady.zoned, &changed.zoned),
        ] {
            assert_eq!(before[..=change], after[..=change]);
            let exact = |t: usize| after[t].is_some_and(|(_, p)| p == split(frame(t)).1);
            let recovery = (change..end)
                .rev()
                .take_while(|&t| exact(t))
                .last()
                .unwrap()
                - change;
            println!("{grid} {mode}: exact again after {recovery} ticks");
            // Ten ticks for nine back to hold only slower contrasts,
            // then 60 to clear the faster ones from its score.
            assert_eq!(recovery, 10 + HORIZON);
        }
        if grid == "every" {
            assert_eq!(changed.choices[change].unwrap().0, 6);
            assert_eq!(changed.choices[end - 1].unwrap().0, 17);
        }

        // After a gap the learner reads the rest as if it were all it had seen.
        let gap = run(
            (0..end).map(|t| if t == change { None } else { slower(t) }),
            new(ceiling),
            0,
        );
        let fresh = run((change + 1..end).map(slower), new(ceiling), 0);
        assert_eq!(gap.choices[change + 1..], fresh.choices[..]);
        assert_eq!(gap.zoned[change + 1..], fresh.zoned[..]);
    }
}
