//! Issue each tick's units before its requests arrive and settle them after,
//! under every rule `demand_split` compares. The Stream view includes this
//! file, so the splits it shows for the four Google queues are these.

use morph::experimental::stream::Adaptive;
use morph::split::IntegerWeights;

/// The exact reader's highest order, its error per count and the longest
/// delay a repeat or line may use. Study choices, not fitted to any result.
const READER: (usize, u64, usize) = (6, 0, 8);

/// What the units are given by.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Rule {
    /// The same weight for every queue.
    Equal,
    /// Each queue's requests in the previous tick.
    Last,
    /// Each queue's adaptive forecast, issued before its next receipt.
    Forecast,
}

pub const RULES: [Rule; 3] = [Rule::Equal, Rule::Last, Rule::Forecast];

/// One rule's issuer, holding only receipts already delivered.
pub struct Desk {
    pub rule: Rule,
    last: Vec<u64>,
    pub readers: Vec<Adaptive>,
}

pub fn reader(horizon: usize) -> Adaptive {
    let (order, error, delays) = READER;
    Adaptive::new(order, error, delays, horizon).expect("valid limits")
}

impl Desk {
    /// `horizon` is the number of receipts the forecast's methods are
    /// scored on; the other rules ignore it.
    pub fn new(rule: Rule, queues: usize, horizon: usize) -> Self {
        let readers = match rule {
            Rule::Forecast => (0..queues).map(|_| reader(horizon)).collect(),
            _ => Vec::new(),
        };
        Self {
            rule,
            last: vec![0; queues],
            readers,
        }
    }

    /// What each queue is expected to request next, from earlier receipts
    /// alone; equal division expects nothing and weighs every queue one.
    pub fn weights(&self) -> Vec<u64> {
        match self.rule {
            Rule::Equal => vec![1; self.last.len()],
            Rule::Last => self.last.clone(),
            Rule::Forecast => self
                .readers
                .iter()
                .map(|r| r.forecast().map_or(0, |f| f.value.max(0).unsigned_abs()))
                .collect(),
        }
    }

    /// The units for the next tick.
    pub fn issue(&self, budget: u64) -> Vec<u64> {
        split(budget, &self.weights())
    }

    /// Deliver this tick's requests, one count per queue.
    pub fn receive(&mut self, requests: &[u64]) {
        self.last.copy_from_slice(requests);
        for (reader, &count) in self.readers.iter_mut().zip(requests) {
            reader.push(i64::try_from(count).expect("a count within i64"));
        }
    }
}

/// Whole units per weight, summing to `budget`; equal if every weight is zero.
pub fn split(budget: u64, weights: &[u64]) -> Vec<u64> {
    let mut units = Vec::with_capacity(weights.len());
    divide(budget, weights, &mut units);
    units
}

pub fn divide(budget: u64, weights: &[u64], units: &mut Vec<u64>) {
    let even;
    let shares = match IntegerWeights::of(weights) {
        Some(shares) => shares,
        None => {
            even = vec![1; weights.len()];
            IntegerWeights::of(&even).expect("at least one queue")
        }
    };
    let mut start = 0;
    units.clear();
    units.extend(shares.ends(budget).map(|end| {
        let width = end - start;
        start = end;
        width
    }));
}

pub fn served(units: &[u64], requests: &[u64]) -> u64 {
    // Bounded by one budget, unlike demand or total service across ticks.
    units.iter().zip(requests).map(|(&u, &r)| u.min(r)).sum()
}

fn miss(weights: &[u64], requests: &[u64]) -> u128 {
    weights
        .iter()
        .zip(requests)
        .map(|(&w, &r)| u128::from(w.abs_diff(r)))
        .sum()
}

#[derive(Clone, Copy, Default)]
pub struct Receipt {
    pub served: u128,
    pub miss: u128,
}

pub struct Candidate {
    pub weights: Vec<u64>,
    pub units: Vec<u64>,
    pub recent: Receipt,
}

// One repeat and one line per delay, then the exact reader.
pub const METHODS: usize = 2 * READER.2 + 1;

/// Each column of the readers' offers is one method across all queues.
/// A silent offer already carries persistence. Before the first receipt
/// every method issues the same equal split. Earlier columns win ties.
pub struct Contest {
    pub candidates: [Candidate; METHODS],
    history: Vec<[Receipt; METHODS]>,
    // One loss per queue and method. The horizon is shared with history.
    pub losses: Vec<[u128; METHODS]>,
    loss_history: Vec<[u64; METHODS]>,
    pub local_weights: Vec<u64>,
    pub local_units: Vec<u64>,
    oldest: usize,
}

impl Contest {
    pub fn new(queues: usize, horizon: usize) -> Self {
        Self {
            candidates: std::array::from_fn(|_| Candidate {
                weights: vec![0; queues],
                units: Vec::with_capacity(queues),
                recent: Receipt::default(),
            }),
            history: vec![[Receipt::default(); METHODS]; horizon],
            losses: vec![[0; METHODS]; queues],
            loss_history: vec![[0; METHODS]; queues * horizon],
            local_weights: vec![0; queues],
            local_units: Vec::with_capacity(queues),
            oldest: 0,
        }
    }

    // Indices in the same slate, chosen by count miss and service respectively.
    pub fn issue(&mut self, readers: &[Adaptive], budget: u64) -> [usize; 2] {
        for (q, reader) in readers.iter().enumerate() {
            for (bid, offer) in self.candidates.iter_mut().zip(reader.offers()) {
                bid.weights[q] = offer.value.max(0).unsigned_abs();
            }
            // Identical fallback, clipping and first-method ties to Count,
            // but minimize one queue's loss at a time before dividing.
            let losses = &self.losses[q];
            let local = (0..METHODS).min_by_key(|&i| losses[i]).unwrap();
            self.local_weights[q] = self.candidates[local].weights[q];
        }
        divide(budget, &self.local_weights, &mut self.local_units);
        let mut count = 0;
        let mut service = 0;
        for i in 0..METHODS {
            let bid = &mut self.candidates[i];
            divide(budget, &bid.weights, &mut bid.units);
            let recent = bid.recent;
            if recent.miss < self.candidates[count].recent.miss {
                count = i;
            }
            if recent.served > self.candidates[service].recent.served {
                service = i;
            }
        }
        [count, service]
    }

    // Settle every issued split once. Local and Count use the same errors.
    pub fn receive(&mut self, requests: &[u64]) -> &[Receipt; METHODS] {
        let next = (self.oldest + 1) % self.history.len();
        let row = &mut self.history[self.oldest];
        let start = self.oldest * requests.len();
        for (i, (bid, old)) in self.candidates.iter_mut().zip(row.iter_mut()).enumerate() {
            bid.recent.served -= old.served;
            bid.recent.miss -= old.miss;
            old.served = u128::from(served(&bid.units, requests));
            old.miss = 0;
            for (q, (&weight, &request)) in bid.weights.iter().zip(requests).enumerate() {
                let previous = &mut self.loss_history[start + q][i];
                let loss = &mut self.losses[q][i];
                *loss -= u128::from(*previous);
                *previous = weight.abs_diff(request);
                *loss += u128::from(*previous);
                old.miss += u128::from(*previous);
            }
            bid.recent.served += old.served;
            bid.recent.miss += old.miss;
        }
        self.oldest = next;
        row
    }
}

/// Sums over the ticks of a replay. `served + unmet` is the requests and
/// `served + stranded` the units issued. `lost` is how far `served` falls
/// short of the most any split could serve, `min(budget, requests)` in each
/// tick, so it excludes the unavoidable shortage and spare.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Score {
    pub served: u128,
    pub unmet: u128,
    pub stranded: u128,
    pub lost: u128,
    /// Sum over queues of the gap between expected and actual requests;
    /// `None` for equal division, which expects nothing.
    pub miss: Option<u128>,
    /// Ticks in which this rule served fewer, or more, than the last tick's
    /// demand did.
    pub behind: u64,
    pub ahead: u64,
}

/// What no split can avoid: requests over the budget and units over the
/// requests, summed over ticks, and the most any split could serve.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Bound {
    pub requests: u128,
    pub shortage: u128,
    pub spare: u128,
    pub best: u128,
}

/// Compare decisions at three levels: method, allocated units and jobs served.
#[derive(Default)]
pub struct Comparison {
    /// Switches since the previous tick, by count and service respectively.
    pub switches: [usize; 2],
    pub different_methods: usize,
    pub different_splits: usize,
    pub different_service: usize,
    /// Ticks when Local issued different units than Count or Forecast.
    pub local_vs_count: usize,
    pub local_vs_forecast: usize,
    /// Minimum units changing queues between ticks, excluding initial placement.
    pub count_moves: u128,
    pub local_moves: u128,
}

// Every unit above the previous allocation must come from a shrinking queue.
// Equal total budgets make these transfers sufficient as well as necessary.
pub fn movement(previous: &[u64], current: &[u64]) -> u64 {
    current
        .iter()
        .zip(previous.iter())
        .map(|(&now, &old)| now.saturating_sub(old))
        .sum()
}

pub fn transfers(previous: &mut Vec<u64>, current: &mut Vec<u64>) -> u128 {
    let moved = u128::from(movement(previous, current));
    std::mem::swap(previous, current);
    moved
}

/// Every rule a tick at a time, each tick's units issued before its
/// requests are delivered. [`replay`] runs it over a whole recording.
pub struct Run {
    budget: u64,
    desks: [Desk; 3],
    contest: Contest,
    // Both break the initial tie in favor of persistence.
    previous: [usize; 2],
    /// Count's and Local's units for the last tick; empty before the first.
    pub issued: [Vec<u64>; 2],
    pub bound: Bound,
    /// Equal, last, per-queue forecast, shared count, shared service and
    /// per-queue count (Local).
    pub scores: [Score; 6],
    pub comparison: Comparison,
}

impl Run {
    /// `horizon` is the forecast's, as in [`Desk::new`].
    pub fn new(budget: u64, horizon: usize, queues: usize) -> Self {
        Self {
            budget,
            desks: RULES.map(|rule| Desk::new(rule, queues, horizon)),
            contest: Contest::new(queues, horizon),
            previous: [0; 2],
            issued: [Vec::with_capacity(queues), Vec::with_capacity(queues)],
            bound: Bound::default(),
            scores: [Score::default(); 6],
            comparison: Comparison::default(),
        }
    }

    /// Issue this tick's units, then deliver its requests, one count per
    /// queue. Returns the jobs Count and Local each served and the units
    /// each moved from its previous tick.
    pub fn tick(&mut self, requests: &[u64]) -> [(u128, u128); 2] {
        let budget = self.budget;
        let comparison = &mut self.comparison;
        let picks @ [count, service] = self.contest.issue(&self.desks[2].readers, budget);
        for (i, method) in picks.into_iter().enumerate() {
            comparison.switches[i] += usize::from(method != self.previous[i]);
        }
        self.previous = picks;
        if count != service {
            comparison.different_methods += 1;
            let candidates = &self.contest.candidates;
            comparison.different_splits +=
                usize::from(candidates[count].units != candidates[service].units);
        }
        comparison.local_vs_count +=
            usize::from(self.contest.local_units != self.contest.candidates[count].units);
        let local = (
            u128::from(served(&self.contest.local_units, requests)),
            Some(miss(&self.contest.local_weights, requests)),
        );
        let row = self.contest.receive(requests);
        comparison.different_service += usize::from(row[count].served != row[service].served);
        let shared = picks.map(|i| (row[i].served, Some(row[i].miss)));
        let total: u128 = requests.iter().copied().map(u128::from).sum();
        let capacity = u128::from(budget);
        let best = total.min(capacity);
        let bound = &mut self.bound;
        bound.requests += total;
        bound.shortage += total - best;
        bound.spare += capacity - best;
        bound.best += best;
        let contest = &mut self.contest;
        let read = self.desks.each_mut().map(|desk| {
            let weights = desk.weights();
            let units = split(budget, &weights);
            assert_eq!(units.iter().sum::<u64>(), budget);
            if desk.rule == Rule::Forecast {
                comparison.local_vs_forecast += usize::from(units != contest.local_units);
            }
            let result = (
                u128::from(served(&units, requests)),
                (desk.rule != Rule::Equal).then(|| miss(&weights, requests)),
            );
            desk.receive(requests);
            result
        });
        let [count_issued, local_issued] = &mut self.issued;
        let moved = [
            transfers(count_issued, &mut contest.candidates[count].units),
            transfers(local_issued, &mut contest.local_units),
        ];
        comparison.count_moves += moved[0];
        comparison.local_moves += moved[1];
        let last = read[1].0;
        let settled = [(shared[0].0, moved[0]), (local.0, moved[1])];
        let results = read.into_iter().chain(shared).chain([local]);
        for (score, (served, miss)) in self.scores.iter_mut().zip(results) {
            score.served += served;
            score.unmet += total - served;
            score.stranded += capacity - served;
            score.lost += best - served;
            if let Some(miss) = miss {
                score.miss = Some(score.miss.unwrap_or(0) + miss);
            }
            score.behind += u64::from(served < last);
            score.ahead += u64::from(served > last);
        }
        settled
    }
}

/// Replay `ticks` (one count per queue each) under every rule, issuing each
/// tick's units before its requests are delivered. `horizon` is the
/// forecast's, as in [`Desk::new`]. Each count must fit in `i64` for the
/// reader. Totals across queues and ticks can exceed a single `u64` budget.
/// Scores are as [`Run::scores`] lists them.
pub fn replay(budget: u64, horizon: usize, ticks: &[Vec<u64>]) -> (Bound, [Score; 6], Comparison) {
    let mut run = Run::new(budget, horizon, ticks.first().map_or(0, Vec::len));
    for requests in ticks {
        run.tick(requests);
    }
    (run.bound, run.scores, run.comparison)
}
