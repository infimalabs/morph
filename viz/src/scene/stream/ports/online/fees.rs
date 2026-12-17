//! When does a change of forecast earn back its fee? Every policy takes one
//! trial's issued offers and paid losses, silence included, and differs only
//! in when it changes. The fee is fixed outside the policies. The margin is
//! the extra trailing loss a change must save before a policy pays that fee.
use super::{REACH, SPAN, SWITCH, Trial, VecDeque};
use std::array;

// Margin zero is the original rule. The last margin never changes: own
// persistence. Trailing losses are at most 3 per receipt, so 180 per window.
const MARGINS: [f64; 6] = [0., SWITCH, 1., 4., 16., f64::INFINITY];
const PERSIST: usize = MARGINS.len() - 1;

// Keep the incumbent on ties, otherwise take the first minimum, as
// `Trial::issue` does. A change happens only if it beats the incumbent's
// trailing loss by the fee plus the margin.
fn pick(recent: &[f64], on: usize, margin: f64) -> usize {
    let mut choice = on;
    let mut price = recent[on];
    for (i, &r) in recent.iter().enumerate() {
        if r + SWITCH + margin < price {
            price = r + SWITCH + margin;
            choice = i;
        }
    }
    choice
}

/// One policy's issued arms, paid on the trial's receipts.
#[derive(Debug, Default)]
struct Path {
    on: usize,
    loss: f64,
    switches: usize,
    costs: VecDeque<f64>,
    recent: f64,
}

impl Path {
    fn pay(&mut self, choice: usize, loss: f64) {
        let changed = choice != self.on;
        self.on = choice;
        self.switches += usize::from(changed);
        self.loss += loss;
        if self.costs.len() == SPAN {
            self.recent -= self.costs.pop_front().unwrap();
        }
        let cost = loss + if changed { SWITCH } else { 0. };
        self.recent += cost;
        self.costs.push_back(cost);
    }

    fn fees(&self) -> f64 {
        self.switches as f64 * SWITCH
    }
}

// A change the original rule asks for, taken or forgone. It is judged after
// SPAN receipts, or earlier when the policy changes again.
#[derive(Debug, PartialEq)]
struct Change {
    from: usize,
    to: usize,
    ticks: usize,
    saved: f64,
}

/// Raise the margin after a change that did not save its fee on the
/// following receipts, lower it after one that did. One change is open at a
/// time; a taken change closes a forgone one early.
#[derive(Debug, Default)]
struct Learned {
    path: Path,
    level: usize,
    open: Option<Change>,
    raised: usize,
    lowered: usize,
}

impl Learned {
    fn judge(&mut self) {
        if let Some(change) = self.open.take() {
            if change.saved < SWITCH {
                self.level = (self.level + 1).min(PERSIST - 1);
                self.raised += 1;
            } else {
                self.level = self.level.saturating_sub(1);
                self.lowered += 1;
            }
        }
    }

    fn choose(&mut self, recent: &[f64]) -> usize {
        let on = self.path.on;
        let wanted = pick(recent, on, 0.);
        let choice = pick(recent, on, MARGINS[self.level]);
        if choice != on {
            self.judge();
        }
        if wanted != on && (choice != on || self.open.is_none()) {
            self.open = Some(Change {
                from: on,
                to: wanted,
                ticks: 0,
                saved: 0.,
            });
        }
        choice
    }

    fn settle(&mut self, choice: usize, losses: &[f64]) {
        self.path.pay(choice, losses[choice]);
        if let Some(change) = &mut self.open {
            change.saved += losses[change.from] - losses[change.to];
            change.ticks += 1;
            if change.ticks == SPAN {
                self.judge();
            }
        }
    }
}

/// The original rule, the learned margin, and the fixed margins with
/// persistence competing under the original rule for who issues.
struct Policies {
    recent: Vec<f64>,
    losses: Vec<f64>,
    ladder: [Path; MARGINS.len()],
    learned: Learned,
    on: usize,
    selected: Path,
}

impl Policies {
    fn new(arms: usize) -> Self {
        Self {
            recent: Vec::with_capacity(arms),
            losses: Vec::with_capacity(arms),
            ladder: Default::default(),
            learned: Learned::default(),
            on: 0,
            selected: Path::default(),
        }
    }

    /// Issue every choice before reading the row, then pay all of them.
    /// Return the original, learned and selected arms.
    fn observe<const N: usize>(&mut self, trial: &mut Trial<N>, row: [i64; N]) -> [usize; 3] {
        let (original, scale) = trial.issue();
        self.recent.clear();
        self.recent.extend(trial.accounts.iter().map(|a| a.recent));
        let arms: [usize; MARGINS.len()] =
            array::from_fn(|i| pick(&self.recent, self.ladder[i].on, MARGINS[i]));
        assert_eq!(arms[0], original);
        let learned = self.learned.choose(&self.recent);
        self.on = pick(&self.ladder.each_ref().map(|p| p.recent), self.on, 0.);
        let selected = arms[self.on];
        trial.settle(row, original, scale);
        self.losses.clear();
        (self.losses).extend(trial.accounts.iter().map(|a| *a.losses.back().unwrap()));
        for (path, arm) in self.ladder.iter_mut().zip(arms) {
            path.pay(arm, self.losses[arm]);
        }
        self.learned.settle(learned, &self.losses);
        self.selected.pay(selected, self.losses[selected]);
        [original, learned, selected]
    }

    fn report<const N: usize>(&self, name: &str, trial: &Trial<N>) -> [f64; 6] {
        let original = &self.ladder[0];
        let persist = &self.ladder[PERSIST];
        let own = &trial.accounts[0];
        assert_eq!(
            (original.switches, persist.switches),
            (trial.bill.switches, 0)
        );
        // Same charges, summed in another order.
        let billed = trial.bill.error + trial.bill.refusal;
        assert!((original.loss - billed).abs() <= 1e-9 * billed.max(1.));
        assert_eq!(persist.loss, own.fixed);
        let best = (trial.accounts.iter().map(|a| a.fixed)).fold(f64::INFINITY, f64::min);
        let once = (trial.accounts.iter().map(|a| a.once)).fold(f64::INFINITY, f64::min);
        let line = |path: &Path| {
            format!(
                "{:.2} = {:.2} + {} × {SWITCH}",
                path.loss + path.fees(),
                path.loss,
                path.switches
            )
        };
        let l = &self.learned;
        println!("{name} {}:", trial.target);
        println!("  original {}", line(original));
        println!("  persist {}", line(persist));
        println!(
            "  learned {}, margin {}, raised {}, lowered {}",
            line(&l.path),
            MARGINS[l.level],
            l.raised,
            l.lowered
        );
        println!("  selected {}", line(&self.selected));
        let ladder = self.ladder.each_ref().map(|p| p.loss + p.fees());
        println!("  margins {MARGINS:?}: {ladder:.2?}");
        println!("  best fixed {best:.2}, one change {once:.2}");
        let total = |p: &Path| p.loss + p.fees();
        [
            total(original),
            total(persist),
            total(&l.path),
            total(&self.selected),
            best,
            once,
        ]
    }
}

fn changing() -> Vec<[i64; 3]> {
    let word = |i: u64| (morph::turn::golden(i * i) >> 44) as i64;
    (0..360)
        .map(|i| {
            let other = (120..240).contains(&i);
            [
                word(if other { i + 500 } else { i }),
                word(i + 3),
                word(i + 502),
            ]
        })
        .collect()
}

fn play(rows: &[[i64; 3]]) -> (Vec<[usize; 3]>, Policies, Trial<3>) {
    let mut trial = Trial::new(0);
    let mut policies = Policies::new(trial.accounts.len());
    let trace = rows
        .iter()
        .map(|&row| policies.observe(&mut trial, row))
        .collect();
    (trace, policies, trial)
}

#[test]
fn fees_use_prior_receipts_within_one_window() {
    let rows = changing();
    let (trace, policies, _) = play(&rows);
    let mut altered = rows.clone();
    altered[123..].fill([0; 3]);
    let (other, ..) = play(&altered);
    // The choice for tick 123 is issued before its row is read.
    assert_eq!(other[..=123], trace[..=123]);
    assert_eq!(play(&rows[..123]).0, trace[..123]);
    let l = &policies.learned;
    let paths = policies.ladder.iter().chain([&l.path, &policies.selected]);
    for path in paths {
        assert_eq!(path.costs.len(), SPAN);
    }
    assert!(l.open.as_ref().is_none_or(|c| c.ticks < SPAN));
    assert!(l.level < PERSIST);
    // Silence is paid: the first tick has no copy to offer.
    let mut lone = Trial::new(0);
    let mut alone = Policies::new(lone.accounts.len());
    assert_eq!(alone.observe(&mut lone, [7]), [0; 3]);
    assert_eq!(alone.selected.loss, 1.);
}

#[test]
fn fees_on_a_changing_lead_and_unrelated_inputs() {
    let rows = changing();
    let (trace, policies, trial) = play(&rows);
    let [original, persist, learned, selected, best, once] = policies.report("changing", &trial);
    let mut delays = [[0; 3]; 3];
    for (k, (start, arm)) in [(0, REACH + 2), (120, 2 * REACH + 1), (240, REACH + 2)]
        .into_iter()
        .enumerate()
    {
        let run = &trace[start..start + 120];
        for (p, delay) in delays.iter_mut().enumerate() {
            delay[k] = run.iter().rposition(|r| r[p] != arm).map_or(0, |i| i + 1);
        }
    }
    println!("  settled after, by segment: original, learned, selected {delays:?}");
    // Every judged change saved its fee, so the margin stays at zero.
    assert_eq!((policies.learned.raised, policies.learned.lowered), (0, 3));
    assert!(
        delays
            .iter()
            .all(|&d| d == delays[0] && d.iter().all(|&s| s < SPAN))
    );
    assert_eq!([learned, selected], [original; 2]);
    assert!(original < once && once <= best && best < persist);
    let word = |i: u64| (morph::turn::golden(i * i) >> 44) as i64;
    let mut trial = Trial::new(0);
    let mut policies = Policies::new(trial.accounts.len());
    for i in 0..360 {
        policies.observe(&mut trial, [word(i + 2000), word(i + 4000), word(i + 6000)]);
    }
    let [original, persist, learned, selected, best, _] = policies.report("unrelated", &trial);
    // Every policy pays more than the best fixed candidate, adaptation most.
    assert!(best < original && original < learned && learned < selected && selected < persist);
}

fn measured<const N: usize>(name: &str, rows: impl Iterator<Item = [i64; N]>) {
    let mut trials = array::from_fn::<_, N, _>(Trial::new);
    let mut policies = array::from_fn::<_, N, _>(|t| Policies::new(trials[t].accounts.len()));
    for row in rows {
        for (trial, policy) in trials.iter_mut().zip(&mut policies) {
            policy.observe(trial, row);
        }
    }
    for (trial, policy) in trials.iter().zip(&policies) {
        let [original, _, learned, ..] = policy.report(name, trial);
        assert!(learned < original);
    }
}

#[test]
#[ignore = "pipe the verified Rennes CSV on stdin"]
fn fees_rennes() {
    measured(
        "Rennes",
        super::super::super::rennes::recording().into_iter(),
    );
}

#[test]
#[ignore = "pipe verified datatraining.txt then datatest2.txt on stdin"]
fn fees_office() {
    let (first, later) = super::super::office_rows();
    for (name, file) in [("office first", first), ("office later", later)] {
        let rows = file.into_iter();
        measured(
            name,
            rows.map(|row| row.map(|x| (x * 1000.).round() as i64)),
        );
    }
}
