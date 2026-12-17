//! A pool of whole workers whose size follows the work waiting, divided
//! among branches by what each has waiting.

use super::rules::{self, Rule, Tick};
use super::shop::Crew;

/// The most a size may be multiplied or divided by in a tick: `up / per`,
/// at least one.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Ratio {
    pub up: u64,
    pub per: u64,
}

impl Ratio {
    fn valid(self) -> bool {
        self.per >= 1 && self.up >= self.per
    }
}

/// A size that follows demand. Demand is the workers that would clear the
/// work waiting in `horizon` ticks, rounded up.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Follow {
    pub horizon: u64,
    /// Workers the size may stay above demand. It is never held below.
    pub slack: u64,
    /// The most the size may be.
    pub cap: Option<u64>,
    /// The most the size may grow by in a tick; it may always grow by one.
    /// This limit may leave the size below demand.
    pub grow: Option<Ratio>,
    /// The most the size may shrink by in a tick. This limit may leave the
    /// size more than the slack above demand.
    pub shrink: Option<Ratio>,
}

impl Follow {
    /// Follow at `horizon` with no slack, cap or rate limit.
    pub const fn at(horizon: u64) -> Self {
        Self {
            horizon,
            slack: 0,
            cap: None,
            grow: None,
            shrink: None,
        }
    }

    fn valid(self) -> bool {
        let ratios = [self.grow, self.shrink].into_iter().flatten();
        self.horizon >= 1 && self.cap != Some(0) && ratios.into_iter().all(Ratio::valid)
    }

    /// The size after one held at `held` meets `demand`: where it was if
    /// that is from demand to demand plus the slack and no more than the
    /// cap, otherwise the nearest size that is; then no further from `held`
    /// than the rate limits allow. None when the rule is not valid.
    pub fn size(self, held: u64, demand: u64) -> Option<u64> {
        if !self.valid() {
            return None;
        }
        let cap = self.cap.unwrap_or(u64::MAX);
        let (low, high) = (demand.min(cap), demand.saturating_add(self.slack).min(cap));
        let mut size = held.clamp(low, high);
        if let Some(Ratio { up, per }) = self.grow {
            let most = (u128::from(held) * u128::from(up)).div_ceil(u128::from(per));
            let most = u64::try_from(most).unwrap_or(u64::MAX);
            size = size.min(most.max(held.saturating_add(1)));
        }
        if let Some(Ratio { up, per }) = self.shrink {
            // `per <= up`, so this is at most `held`.
            let least = u128::from(held) * u128::from(per) / u128::from(up);
            size = size.max(least as u64);
        }
        Some(size)
    }
}

/// How the pool's size is chosen at each tick.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Size {
    /// The same size at every tick.
    Fixed(u64),
    Follow(Follow),
}

/// What one ready worker removes from its branch in a tick, and the ticks a
/// worker spends in a branch before it is ready.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Plant {
    pub rate: u64,
    pub warm: u64,
}

/// What one way of sizing and dividing did until no work was left.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Outcome {
    /// The demand and the size of each tick. Demand is at a horizon of one
    /// under a fixed size.
    pub demands: Vec<u64>,
    pub sizes: Vec<u64>,
    /// Worker-ticks: the sizes summed.
    pub paid: u128,
    /// Worker-ticks spent warming up.
    pub warming: u128,
    /// Work left waiting when each tick ended.
    pub left: Vec<u128>,
    /// Workers started plus workers stopped in the branches, from an empty
    /// pool. Releasing the pool after the last tick is not counted.
    pub moved: u128,
    /// The largest size.
    pub peak: u64,
}

impl Outcome {
    /// Ticks until every arrival had come and no work was left.
    pub fn ticks(&self) -> u64 {
        self.sizes.len() as u64
    }

    /// Work left waiting when each tick ended, summed over the ticks.
    pub fn waited(&self) -> u128 {
        self.left.iter().sum()
    }
}

impl Plant {
    /// Worker-ticks no run can pay less than for `work`: every one of them
    /// removes at most the rate. None when the rate is zero.
    pub fn floor(&self, work: u128) -> Option<u128> {
        (self.rate > 0).then(|| work.div_ceil(u128::from(self.rate)))
    }

    /// Run until every row of `arrivals` has come and no work is left. Row
    /// `t` is what reaches each branch when tick `t` begins. Each tick the
    /// size is set, the pool is divided by the work waiting, and every
    /// ready worker removes up to the rate from its branch.
    ///
    /// None when the rate is zero, a row has another length, the following
    /// rule is not valid, a fixed size is zero with work waiting, a sum
    /// does not fit, or a division cannot be made.
    pub fn run(&self, size: Size, divide: Rule, arrivals: &[Vec<u64>]) -> Option<Outcome> {
        let branches = arrivals.first().map_or(0, Vec::len);
        let valid = match size {
            Size::Fixed(_) => true,
            Size::Follow(follow) => follow.valid(),
        };
        if self.rate == 0 || !valid || arrivals.iter().any(|row| row.len() != branches) {
            return None;
        }
        let mut waiting = vec![0u64; branches];
        let mut held = vec![0u64; branches];
        let mut crews = vec![Crew::default(); branches];
        let mut out = Outcome::default();
        let mut pool = 0u64;
        let mut tick = Tick {
            weights: Vec::with_capacity(branches),
            cap: 0,
        };
        for now in 0u64.. {
            if let Some(row) = arrivals.get(usize::try_from(now).ok()?) {
                for (waiting, &more) in waiting.iter_mut().zip(row) {
                    *waiting = waiting.checked_add(more)?;
                }
            } else if waiting.iter().all(|&left| left == 0) {
                break;
            }
            let all: u128 = waiting.iter().map(|&left| u128::from(left)).sum();
            let (demand, next) = match size {
                Size::Fixed(fixed) => (self.demand(all, 1)?, fixed),
                Size::Follow(follow) => {
                    let demand = self.demand(all, follow.horizon)?;
                    (demand, follow.size(pool, demand)?)
                }
            };
            if next == 0 && all > 0 {
                return None;
            }
            // With nothing waiting the pool keeps the shape it has, and a
            // pool that holds nobody places nobody.
            let weights = if all > 0 { &waiting } else { &held };
            let counts = if next == 0 || weights.iter().all(|&weight| weight == 0) {
                vec![0; branches]
            } else {
                tick.weights.clone_from(weights);
                tick.cap = next;
                rules::divide(divide, &held, &tick)?
            };
            out.moved += rules::moved(&held, &counts);
            let due = now.checked_add(self.warm)?;
            for ((crew, &count), waiting) in crews.iter_mut().zip(&counts).zip(&mut waiting) {
                let ready = crew.hold(count, now, due);
                out.warming += u128::from(count - ready);
                *waiting -= (*waiting).min(ready.saturating_mul(self.rate));
            }
            out.paid += u128::from(next);
            out.left
                .push(waiting.iter().map(|&left| u128::from(left)).sum());
            out.peak = out.peak.max(next);
            out.demands.push(demand);
            out.sizes.push(next);
            (held, pool) = (counts, next);
        }
        Some(out)
    }

    /// Workers that would clear `all` in `horizon` ticks, rounded up.
    fn demand(&self, all: u128, horizon: u64) -> Option<u64> {
        let each = u128::from(self.rate) * u128::from(horizon);
        u64::try_from(all.div_ceil(each)).ok()
    }
}
