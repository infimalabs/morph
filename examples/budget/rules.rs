//! Ways to give out turns whose cost is known only when they end, and a
//! meter for how far each task is from its share of what was spent.

use morph::credit::{Reservations, Ticket, reserve};
use morph::partition::Partition;
use morph::split::Weights;
use morph::turn::rank;
use std::num::NonZeroU64;

#[derive(Clone, Copy)]
pub enum Rule {
    /// Serve whoever would be owed most after a turn of this many units,
    /// then charge what the turn really cost. One unit is "charged after";
    /// the largest turn allowed is "reserve the largest, refund the change".
    Owed(u64),
    /// Go round in order. Each visit adds the task's share of a round of
    /// this many units, and the task keeps the turn while its carry is
    /// positive.
    Carry(u64),
    /// The kernel's equal turns: a turn counts one, whatever it cost.
    Turns,
    /// One turn each, in order, whatever the shares and costs.
    Rotation,
    /// A random position among the shares, whatever the costs.
    Lottery,
}

fn splitmix(state: &mut u64) -> u64 {
    *state = state.wrapping_add(0x9e37_79b9_7f4a_7c15);
    let mut z = *state;
    z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
    z ^ (z >> 31)
}

fn width(ends: &[u64], task: usize) -> u64 {
    ends[task] - task.checked_sub(1).map_or(0, |before| ends[before])
}

/// What a zero share means to a rule that keeps balances.
#[derive(Clone, Copy, PartialEq)]
pub enum Zero {
    /// The task can still take a turn. Its balance is ranked with the rest,
    /// as the kernel ranks every balance it is handed.
    Ranked,
    /// The task cannot take a turn. It is left out of the pick and its
    /// balance waits, unchanged, until it has a share again.
    Kept,
    /// The task cannot take a turn. When the host reports that it left, what
    /// it was owed, or owes, is shared out among the others in proportion to
    /// their shares.
    HandedOn,
}

/// What one rule keeps between turns. Shares arrive as cumulative whole
/// numbers of one fixed total, the same total on every call.
#[derive(Clone)]
pub struct Sharing {
    rule: Rule,
    zero: Zero,
    /// Balances in units of one spent unit over the shares' total.
    owed: Vec<i64>,
    pending: Option<Reservations<Vec<u64>, 1>>,
    ticket: Option<Ticket>,
    eligible: Vec<bool>,
    /// The tasks handed to the kernel, their balances and their cumulative
    /// shares.
    ranked: Vec<usize>,
    part: Vec<i64>,
    cuts: Vec<u64>,
    at: usize,
    fresh: bool,
    state: u64,
}

impl Sharing {
    /// Every task can always take a turn, whatever its share.
    pub fn new(rule: Rule, tasks: usize, seed: u64) -> Self {
        Self::with(rule, tasks, seed, Zero::Ranked)
    }

    pub fn with(rule: Rule, tasks: usize, seed: u64, zero: Zero) -> Self {
        Self {
            rule,
            zero,
            owed: vec![0; tasks],
            pending: None,
            ticket: None,
            eligible: Vec::new(),
            ranked: Vec::new(),
            part: Vec::new(),
            cuts: Vec::new(),
            at: 0,
            fresh: false,
            state: seed,
        }
    }

    /// Line up the eligible tasks, their balances and their original ends.
    fn gather(&mut self, ends: &[u64]) {
        self.ranked.clear();
        self.part.clear();
        self.cuts.clear();
        for (task, &end) in ends.iter().enumerate() {
            if self.zero != Zero::Kept || width(ends, task) > 0 {
                self.ranked.push(task);
                self.part.push(self.owed[task]);
                self.cuts.push(end);
            }
        }
    }

    fn scatter(&mut self) {
        for (&task, &owed) in self.ranked.iter().zip(&self.part) {
            self.owed[task] = owed;
        }
    }

    /// The kernel's pick among the ranked tasks, looking `look` units ahead.
    fn owed_most(&mut self, ends: &[u64], look: u64) -> Option<usize> {
        self.gather(ends);
        let served = reserve(&mut self.part, Partition::from_ends(&self.cuts)?, look)?;
        self.scatter();
        Some(self.ranked[served])
    }

    fn book(&mut self, shares: Partition<'_>, ends: &[u64], look: u64) -> Option<usize> {
        if self.pending.is_none() {
            // Each Sharing instance owns one synchronous account. Its tickets
            // never cross into another instance or leave this replay.
            let tasks = self.owed.len();
            self.pending =
                Reservations::new(0, NonZeroU64::new(shares.total())?, tasks, [vec![0; tasks]]);
        }
        let mask = if self.zero == Zero::Kept {
            self.eligible.clear();
            self.eligible
                .extend((0..ends.len()).map(|task| width(ends, task) > 0));
            Some(self.eligible.as_slice())
        } else {
            None
        };
        let ticket = self
            .pending
            .as_mut()?
            .issue(&mut self.owed, shares, mask, look)
            .ok()?;
        self.ticket = Some(ticket);
        Some(ticket.recipient())
    }

    pub fn owed(&self) -> &[i64] {
        &self.owed
    }

    /// Replace the balances; `owed` has one entry a task.
    pub fn set(&mut self, owed: &[i64]) {
        self.owed.copy_from_slice(owed);
    }

    /// Who takes the next turn. None when no task has a share or a balance
    /// would leave the range the kernel accepts.
    pub fn pick(&mut self, ends: &[u64]) -> Option<usize> {
        let shares = Partition::from_ends(ends)?;
        let (tasks, total) = (ends.len(), shares.total());
        match self.rule {
            Rule::Owed(look) => self.book(shares, ends, look),
            Rule::Turns => self.owed_most(ends, 1),
            Rule::Carry(round) => {
                if total == 0 {
                    return None;
                }
                loop {
                    let width = width(ends, self.at);
                    if width > 0 && !self.fresh {
                        let share = i64::try_from(round.checked_mul(width)?).ok()?;
                        self.owed[self.at] = self.owed[self.at].checked_add(share)?;
                        self.fresh = true;
                    }
                    if width > 0 && self.owed[self.at] > 0 {
                        return Some(self.at);
                    }
                    (self.at, self.fresh) = ((self.at + 1) % tasks, false);
                }
            }
            Rule::Rotation => {
                let mut order = (0..tasks).map(|step| (self.at + step) % tasks);
                let task = order.find(|&task| width(ends, task) > 0)?;
                self.at = (task + 1) % tasks;
                Some(task)
            }
            Rule::Lottery => Some(shares.locate(rank(splitmix(&mut self.state), total))?.0),
        }
    }

    /// Charge the turn `task` just took. None on overflow.
    pub fn charge(&mut self, ends: &[u64], task: usize, cost: u64) -> Option<()> {
        match self.rule {
            Rule::Owed(_) => {
                let ticket = self.ticket.filter(|ticket| ticket.recipient() == task)?;
                self.pending
                    .as_mut()?
                    .correct(&mut self.owed, ticket, cost)
                    .ok()?;
                self.ticket = None;
            }
            Rule::Carry(_) => {
                let total = i64::try_from(*ends.last()?).ok()?;
                let cost = i64::try_from(cost).ok()?;
                self.owed[task] = self.owed[task].checked_sub(cost.checked_mul(total)?)?;
            }
            Rule::Turns | Rule::Rotation | Rule::Lottery => {}
        }
        Some(())
    }

    /// The host reports that `task`, whose share in `ends` is now zero, can
    /// take no turn. Only handing on acts: its balance is shared out among
    /// the others in proportion to their shares, and a carry is dropped.
    pub fn left(&mut self, ends: &[u64], task: usize) {
        if self.zero != Zero::HandedOn {
            return;
        }
        let amount = std::mem::take(&mut self.owed[task]);
        if !matches!(self.rule, Rule::Owed(_) | Rule::Turns) {
            return;
        }
        let heirs: Vec<f64> = (0..ends.len())
            .map(|heir| width(ends, heir) as f64)
            .collect();
        let Some(weights) = Weights::of(&heirs) else {
            return;
        };
        let mut start = 0;
        for (owed, end) in self
            .owed
            .iter_mut()
            .zip(weights.ends(amount.unsigned_abs()))
        {
            *owed += amount.signum() * (end - start) as i64;
            start = end;
        }
    }
}

/// How far each task has been from its share of everything spent, read
/// after every turn in units of one spent unit over the shares' total.
pub struct Meter {
    earned: Vec<i128>,
    /// Spent units each task has used.
    pub spent: Vec<u64>,
    /// The most each task was ever behind its share, and ahead of it.
    pub behind: Vec<i128>,
    pub ahead: Vec<i128>,
    /// Spending inside the measured prefix.
    pub total: u64,
    /// Actual cost of the final indivisible turn beyond the observation horizon.
    pub excess: u64,
}

impl Meter {
    pub fn new(tasks: usize) -> Self {
        Self {
            earned: vec![0; tasks],
            spent: vec![0; tasks],
            behind: vec![0; tasks],
            ahead: vec![0; tasks],
            total: 0,
            excess: 0,
        }
    }

    /// Observe just the prefix up to `horizon`. The rule is charged the full turn separately.
    pub fn count_to(&mut self, ends: &[u64], task: usize, cost: u64, horizon: u64) {
        let inside = cost.min(horizon - self.total);
        self.excess += cost - inside;
        self.count(ends, task, inside);
    }

    /// One turn: `task` spent `cost` and every task earned its share of it.
    pub fn count(&mut self, ends: &[u64], task: usize, cost: u64) {
        self.total += cost;
        self.spent[task] += cost;
        for other in 0..ends.len() {
            self.earned[other] += i128::from(width(ends, other)) * i128::from(cost);
            let lag = self.lag(ends, other);
            self.behind[other] = self.behind[other].max(lag);
            self.ahead[other] = self.ahead[other].max(-lag);
        }
    }

    /// Earned minus spent now; positive is behind.
    pub fn lag(&self, ends: &[u64], task: usize) -> i128 {
        let total = ends.last().copied().unwrap_or(0);
        self.earned[task] - i128::from(total) * i128::from(self.spent[task])
    }

    /// What a task has earned so far, in spent units, rounded down.
    pub fn earned(&self, ends: &[u64], task: usize) -> u64 {
        let total = ends.last().copied().unwrap_or(1).max(1);
        (self.earned[task] / i128::from(total)) as u64
    }
}
