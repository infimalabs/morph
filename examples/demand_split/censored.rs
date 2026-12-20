//! Two queues, expiring requests, and a counter charged per attempted read.
use super::settle::{Desk, Rule, movement};
use morph::menu::{Offer, Table};
use morph::split::IntegerWeights;

const CAP: u64 = 4; // Public bound on requests per queue per issue.
const LOW: u64 = 2;
const HIGH: u64 = 4;
const UNITS_PER_JOB: u64 = 8; // Counter fees are in eighth-job units.
const EVEN: Counts = [1, 1];
const LEG: usize = 8;
const TRAIN: [Counts; 4] = [[1, 1], [2, 1], [2, 1], [1, 1]];
type Counts = [u64; 2];
type Epoch = usize;

fn budget(epoch: Epoch) -> u64 {
    if epoch.is_multiple_of(2) { LOW } else { HIGH }
}

fn split(budget: u64, weights: Counts) -> Counts {
    let weights =
        IntegerWeights::of(&weights).unwrap_or_else(|| IntegerWeights::of(&EVEN).unwrap());
    let first = weights.ends(budget).next().unwrap();
    [first, budget - first]
}

fn service(units: Counts, demand: Counts) -> Counts {
    std::array::from_fn(|i| units[i].min(demand[i]))
}

fn sum([a, b]: Counts) -> u64 {
    a + b
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct Bounds {
    low: Counts,
    high: Counts,
}

impl Bounds {
    fn from_service(units: Counts, served: Counts) -> Self {
        let high = std::array::from_fn(|i| {
            if served[i] == units[i] {
                CAP
            } else {
                served[i]
            }
        });
        Self { low: served, high }
    }

    fn exact(demand: Counts) -> Self {
        Self {
            low: demand,
            high: demand,
        }
    }

    fn contains(self, demand: Counts) -> bool {
        (0..2).all(|i| (self.low[i]..=self.high[i]).contains(&demand[i]))
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct Quote {
    units: Counts,
    weight: u64,
    missed: u64,
    visits: u64,
}

// Both menus offer 0..=budget. Before the exact-spend filter the joint
// table must hold every total up to twice the largest budget.
type Queues = Table<2, { 2 * HIGH as usize + 1 }>;

// Score every legal split on the same finite persistence model. Each world
// in the previous issue's compatible box has weight one. If its last exact
// count is still compatible, persistence gets another full box's weight.
fn quote(bounds: Bounds, budget: u64, hint: Option<Counts>, keep: Counts) -> Quote {
    let width = |i: usize| bounds.high[i] - bounds.low[i] + 1;
    let mass = width(0) * width(1);
    let hint = hint.filter(|&point| bounds.contains(point));
    let weight = if hint.is_some() { 2 * mass } else { mass };
    // The perfect-information service bound depends on both queues together.
    let mut bound = 0;
    for a in bounds.low[0]..=bounds.high[0] {
        for b in bounds.low[1]..=bounds.high[1] {
            bound += budget.min(a + b);
        }
    }
    if let Some(point) = hint {
        bound += mass * budget.min(sum(point));
    }

    // The kth unit serves exactly the worlds with at least k requests.
    // Count the extra point in each marginal, not a product of marginals.
    let n = budget as usize + 1;
    let keep = split(budget, keep)[0];
    let mut cuts = std::array::from_fn::<_, { HIGH as usize + 1 }, _>(|k| k);
    cuts[..n].sort_unstable_by_key(|&k| ((k as u64).abs_diff(keep), k));
    let queue = |i: usize| {
        let mut entries = [None; HIGH as usize + 1];
        let mut saving = 0;
        for k in 0..=budget {
            if k != 0 {
                saving += (bounds.high[i] + 1).saturating_sub(k.max(bounds.low[i])) * width(1 - i);
                if hint.is_some_and(|point| point[i] >= k) {
                    saving += mass;
                }
            }
            entries[k as usize] = Some(Offer {
                spend: k as usize,
                saving,
                ..Offer::default()
            });
        }
        if i == 0 {
            entries = cuts.map(|k| entries[k]);
        }
        Queues::leaf(i, 0, &entries[..n]).unwrap()
    };
    let joint = queue(0).join(&queue(1)).unwrap();
    let plan = joint
        .select(budget as usize, 0, |o| o.spend == budget as usize)
        .unwrap()
        .plan;
    let cut = cuts[plan.selected[0].unwrap()] as u64;
    Quote {
        units: [cut, budget - cut],
        weight,
        missed: bound - plan.offer.saving,
        visits: mass + (2 * n + n * n) as u64,
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum RuleSet {
    Hold,
    Trained,
    Delivered,
    Explore,
    NoCounter,
    NoMemory,
}

impl RuleSet {
    fn uses_box(self) -> bool {
        matches!(self, Self::Explore | Self::NoCounter | Self::NoMemory)
    }

    fn can_buy(self) -> bool {
        matches!(self, Self::Explore | Self::NoMemory)
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct Issue {
    epoch: Epoch,
    units: Counts,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct Observation {
    issue: Issue,
    served: Counts,
    bounds: Bounds,
    requested: bool,
    refined: bool,
}

#[derive(Clone, Copy)]
struct Counter {
    epoch: Epoch,
    arrives: Epoch,
    rejected: Counts,
}

#[derive(Clone, Copy)]
struct Checkpoint {
    next: Epoch,
    pending: Option<Issue>,
    last: Option<Observation>,
    exact: Counts,
    plan: Option<Quote>,
}

struct Dispatcher {
    rule: RuleSet,
    next: Epoch,
    pending: Option<Issue>,
    last: Option<Observation>,
    forecast: Desk, // Last is a persistence forecast of measured exact demand only.
    fixed: Counts,
    plan: Option<Quote>,
}

impl Dispatcher {
    fn new(rule: RuleSet, fixed: Counts, exact: Counts) -> Self {
        let mut forecast = Desk::new(Rule::Last, 2, 1);
        forecast.receive(&exact);
        Self {
            rule,
            next: 0,
            pending: None,
            last: None,
            forecast,
            fixed,
            plan: None,
        }
    }

    fn exact(&self) -> Counts {
        self.forecast.weights().try_into().unwrap()
    }

    fn checkpoint(&self) -> Checkpoint {
        Checkpoint {
            next: self.next,
            pending: self.pending,
            last: self.last,
            exact: self.exact(),
            plan: self.plan,
        }
    }

    fn resume(rule: RuleSet, fixed: Counts, saved: Checkpoint) -> Self {
        Self {
            next: saved.next,
            pending: saved.pending,
            last: saved.last,
            plan: saved.plan,
            ..Self::new(rule, fixed, saved.exact)
        }
    }

    fn issue(&mut self) -> (Issue, u64) {
        assert!(self.pending.is_none(), "settle before issuing again");
        let b = budget(self.next);
        let (units, work) = match (self.rule, self.last) {
            (RuleSet::Hold, _) => (split(b, EVEN), 0),
            (RuleSet::Delivered, Some(last)) => (split(b, last.served), 0),
            (rule, Some(last)) if rule.uses_box() => {
                if let Some(plan) = self.plan.take() {
                    (plan.units, 0)
                } else {
                    let plan = self.quote(last);
                    (plan.units, plan.visits)
                }
            }
            _ => (split(b, self.fixed), 0),
        };
        let issue = Issue {
            epoch: self.next,
            units,
        };
        self.next += 1;
        self.pending = Some(issue);
        (issue, work)
    }

    fn settle(&mut self, epoch: Epoch, served: Counts) -> bool {
        let Some(issue) = self.pending.filter(|i| i.epoch == epoch) else {
            return false;
        };
        self.pending = None;
        let bounds = Bounds::from_service(issue.units, served);
        if bounds.low == bounds.high {
            self.forecast.receive(&served);
        }
        self.last = Some(Observation {
            issue,
            served,
            bounds,
            requested: false,
            refined: false,
        });
        true
    }

    fn quote(&self, last: Observation) -> Quote {
        let hint = (self.rule != RuleSet::NoMemory).then(|| self.exact());
        quote(last.bounds, budget(self.next), hint, last.issue.units)
    }

    fn request(&mut self, allowed: bool, fee: u64) -> (bool, u64) {
        if !self.rule.can_buy() || !allowed {
            return (false, 0);
        }
        let last = self.last.unwrap();
        if last.requested {
            return (false, 0);
        }
        let plan = self.quote(last);
        let buy = plan.missed * UNITS_PER_JOB > fee * plan.weight;
        self.plan = Some(plan);
        self.last.as_mut().unwrap().requested = buy;
        (buy, plan.visits)
    }

    fn deliver(&mut self, counter: Counter) -> bool {
        let Some(last) = &mut self.last else {
            return false;
        };
        if !last.requested
            || last.refined
            || self.pending.is_some()
            || counter.epoch != last.issue.epoch
            || counter.arrives != self.next
        {
            return false;
        }
        let demand = std::array::from_fn(|i| last.served[i] + counter.rejected[i]);
        if !last.bounds.contains(demand) {
            return false;
        }
        last.bounds = Bounds::exact(demand);
        last.refined = true;
        self.forecast.receive(&demand);
        self.plan = None;
        true
    }
}

fn fixed_weights() -> Counts {
    (0..=HIGH)
        .map(|cut| [cut, HIGH - cut])
        .max_by_key(|&weights| {
            let served: u64 = TRAIN
                .iter()
                .enumerate()
                .map(|(epoch, &demand)| sum(service(split(budget(epoch), weights), demand)))
                .sum();
            (served, std::cmp::Reverse(weights[0].abs_diff(weights[1])))
        })
        .unwrap()
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
struct Score {
    served: u64,
    unmet: u64,
    stranded: u64,
    moves: u64,
    reads: u64,
    fees: u64,
    work: u64,
    worst: u64,
    recovery: Option<usize>,
}

impl Score {
    fn record(&mut self, issue: Issue, demand: Counts, served: Counts, previous: Counts) {
        let paid = sum(served);
        let spare = sum(issue.units) - paid;
        let unmet = sum(demand) - paid;
        self.served += paid;
        self.unmet += unmet;
        self.stranded += spare;
        // Budget changes supply/destroy units; only matched increases and
        // decreases are owner-to-owner transfers.
        self.moves += movement(&previous, &issue.units).min(movement(&issue.units, &previous));
        self.worst = self
            .worst
            .max((0..2).map(|i| demand[i] - served[i]).max().unwrap());
        if issue.epoch % 2 == 1 && paid == sum(issue.units).min(sum(demand)) {
            self.recovery.get_or_insert(issue.epoch % LEG);
        }
    }
}

fn replay(rule: RuleSet, fee: u64, scrambled: bool, allowed: bool) -> [Score; 3] {
    let mut desk = Dispatcher::new(rule, fixed_weights(), *TRAIN.last().unwrap());
    let mut scores = [Score::default(); 3];
    let mut previous = [0; 2];
    let mut in_flight = [None::<Counter>; 2];
    for epoch in 0..3 * LEG {
        for slot in &mut in_flight {
            if slot.is_some_and(|receipt| receipt.arrives == epoch) {
                desk.deliver(slot.take().unwrap());
            }
        }
        let (issue, work) = desk.issue();
        let phase = epoch / LEG;
        let true_phase = if scrambled { epoch / 2 % 3 } else { phase };
        let demand = if true_phase == 1 { [4, 1] } else { [1, 1] };
        let served = service(issue.units, demand);
        assert!(desk.settle(epoch, served));
        let score = &mut scores[phase];
        score.record(issue, demand, served, previous);
        score.work += work;
        previous = issue.units;
        if epoch + 1 < 3 * LEG {
            let (buy, work) = desk.request(allowed, fee);
            score.work += work;
            if buy {
                score.reads += 1;
                score.fees += fee;
                let arrives = epoch + if epoch % 5 == 4 { 2 } else { 1 };
                let rejected = std::array::from_fn(|i| demand[i] - served[i]);
                in_flight[epoch % 2] = Some(Counter {
                    epoch,
                    arrives,
                    rejected,
                });
            }
        }
    }
    scores
}

pub(super) fn report() {
    println!(
        "Expiring requests; caps {LOW}/{HIGH}, max {CAP} per queue. Work counts worlds, menu entries and joined pairs, not elapsed time."
    );
    let fixed = fixed_weights();
    let mut before = Dispatcher::new(RuleSet::Explore, EVEN, [3, 1]);
    let (issue, _) = before.issue();
    let demand = [1, 3];
    let served = service(issue.units, demand);
    assert!(before.settle(issue.epoch, served));
    assert!(before.request(true, 0).0);
    let saved = before.checkpoint();
    let mut restored = Dispatcher::resume(RuleSet::Explore, EVEN, saved);
    let rejected = std::array::from_fn(|i| demand[i] - served[i]);
    assert!(restored.deliver(Counter {
        epoch: issue.epoch,
        arrives: 1,
        rejected
    }));
    println!(
        "Trained weights {fixed:?}; next after restart with a timely counter {:?}, without it {:?}.",
        restored.issue().0.units,
        Dispatcher::resume(RuleSet::Explore, EVEN, saved)
            .issue()
            .0
            .units,
    );
    println!(
        "Columns: served unmet stranded moves reads fees work worst-queue recovery (first oracle-matching high-budget tick)."
    );
    for (fee, scrambled, allowed) in [
        (0, false, true),
        (1, false, true),
        (2, false, true),
        (0, false, false),
        (0, true, true),
    ] {
        println!(
            "fee={fee}/{UNITS_PER_JOB} job permitted={allowed} order={}",
            if scrambled {
                "interleaved"
            } else {
                "quiet/surge/return"
            }
        );
        for rule in [
            RuleSet::Hold,
            RuleSet::Trained,
            RuleSet::Delivered,
            RuleSet::Explore,
            RuleSet::NoCounter,
            RuleSet::NoMemory,
        ] {
            for (leg, s) in replay(rule, fee, scrambled, allowed)
                .into_iter()
                .enumerate()
            {
                println!(
                    "{rule:?} {leg}: {} {} {} {} {} {} {} {} {:?}",
                    s.served,
                    s.unmet,
                    s.stranded,
                    s.moves,
                    s.reads,
                    s.fees,
                    s.work,
                    s.worst,
                    s.recovery
                );
            }
        }
    }
}

#[cfg(test)]
#[path = "censored_tests.rs"]
mod tests;
