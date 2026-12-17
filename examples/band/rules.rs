//! Rules that hold a whole-number size within a tolerance of demand, the
//! oracle's schedule, and the demand that is worst for a rule.

#[cfg(feature = "std")]
use morph::split::{self, Weights};

/// A size is allowed at a demand when it is at most `under` below it, at
/// most `over` above it, and not below zero.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Band {
    pub under: u64,
    pub over: u64,
}

impl Band {
    pub const fn even(tolerance: u64) -> Self {
        Self {
            under: tolerance,
            over: tolerance,
        }
    }

    /// The lowest and the highest allowed size.
    pub const fn allowed(self, demand: u64) -> (u64, u64) {
        (demand.saturating_sub(self.under), demand + self.over)
    }

    /// How many sizes are allowed at a demand of at least `under`.
    pub const fn sizes(self) -> u64 {
        self.under + self.over + 1
    }
}

/// Where to go when demand leaves the held size outside the band.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Rule {
    /// Onto the demand.
    Centre,
    /// To the nearest allowed size.
    Nearest,
    /// To the middle of the sizes still allowed: those allowed at every
    /// tick of the current stretch.
    Middle,
}

/// The sizes in both ranges, if any.
fn both(a: (u64, u64), b: (u64, u64)) -> Option<(u64, u64)> {
    let range = (a.0.max(b.0), a.1.min(b.1));
    (range.0 <= range.1).then_some(range)
}

/// One rule holding one size.
pub struct Holder {
    rule: Rule,
    band: Band,
    size: u64,
    still: Option<(u64, u64)>,
}

impl Holder {
    pub const fn new(rule: Rule, band: Band, size: u64) -> Self {
        Self {
            rule,
            band,
            size,
            still: None,
        }
    }

    pub const fn size(&self) -> u64 {
        self.size
    }

    /// The sizes allowed at every tick of the current stretch. A stretch
    /// ends at the first demand that allows none of them.
    pub const fn still(&self) -> Option<(u64, u64)> {
        self.still
    }

    /// The size held at this demand.
    pub fn step(&mut self, demand: u64) -> u64 {
        let allowed = self.band.allowed(demand);
        let still = self
            .still
            .and_then(|still| both(still, allowed))
            .unwrap_or(allowed);
        self.still = Some(still);
        if both((self.size, self.size), allowed).is_none() {
            self.size = match self.rule {
                Rule::Centre => demand,
                Rule::Nearest => self.size.clamp(allowed.0, allowed.1),
                Rule::Middle => still.0 + (still.1 - still.0) / 2,
            };
        }
        self.size
    }
}

/// What holding a size through a demand sequence cost.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Run {
    /// Workers started and workers stopped, over all changes of size.
    pub started: u64,
    pub stopped: u64,
    /// Ticks on which the size changed.
    pub changes: u64,
    /// Worker-ticks above and below demand.
    pub above: u64,
    pub below: u64,
}

pub fn replay(rule: Rule, band: Band, start: u64, demands: &[u64]) -> Run {
    let mut holder = Holder::new(rule, band, start);
    let mut run = Run::default();
    for &demand in demands {
        let from = holder.size();
        let to = holder.step(demand);
        run.started += to.saturating_sub(from);
        run.stopped += from.saturating_sub(to);
        run.changes += u64::from(to != from);
        run.above += to.saturating_sub(demand);
        run.below += demand.saturating_sub(to);
    }
    run
}

/// The least that any schedule staying inside the band from `start` pays,
/// where a tick's move costs `cost(from, to)`: every allowed size is tried
/// at every tick.
pub fn least(band: Band, start: u64, demands: &[u64], cost: impl Fn(u64, u64) -> u64) -> u64 {
    let mut reach = vec![(start, 0u64)];
    for &demand in demands {
        let (low, high) = band.allowed(demand);
        reach = (low..=high)
            .map(|to| {
                let paid = reach.iter().map(|&(from, paid)| paid + cost(from, to));
                (to, paid.min().unwrap_or(u64::MAX))
            })
            .collect();
    }
    reach.iter().map(|&(_, paid)| paid).min().unwrap_or(0)
}

/// The fewest stretches the demands divide into with some size allowed
/// throughout each, and the sizes allowed throughout the first.
pub fn stretches(band: Band, demands: &[u64]) -> (u64, Option<(u64, u64)>) {
    let (mut count, mut first, mut still) = (0, None, None);
    for &demand in demands {
        let allowed = band.allowed(demand);
        still = still.and_then(|still| both(still, allowed)).or_else(|| {
            count += 1;
            Some(allowed)
        });
        if count == 1 {
            first = still;
        }
    }
    (count, first)
}

/// Changes per stretch that every rule deciding without sight of later
/// demand can be made to concede, and that `Rule::Middle` never passes,
/// with `sizes` sizes in the band: one more than the times `sizes` halves.
pub const fn conceded(sizes: u64) -> u64 {
    sizes.ilog2() as u64 + 1
}

/// A demand built tick by tick against one rule. It shuts out the size the
/// rule holds and keeps the larger side of the sizes still allowed, so the
/// stretch lasts as long as it can; a rule that leaves those sizes is shut
/// out again without narrowing them. `start` must be well above the band.
pub fn worst_for(rule: Rule, band: Band, start: u64, ticks: usize) -> Vec<u64> {
    let mut holder = Holder::new(rule, band, start);
    let mut demand = start;
    (0..ticks)
        .map(|_| {
            let (now, size) = (demand, holder.step(demand));
            let (low, high) = holder.still().unwrap_or((size, size));
            demand = if size < low {
                low + band.under
            } else if size > high {
                high - band.over
            } else if high - size >= size - low {
                size + 1 + band.under
            } else {
                size - 1 - band.over
            };
            now
        })
        .collect()
}

/// What one change of size costs, by direction.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Costs {
    pub up: u32,
    pub down: u32,
}

/// What a rule's place among `count` sizes still allowed can cost: with
/// `below` of them under the held size, a fall in demand leaves those and
/// costs a change down, a rise leaves the others and costs a change up.
fn exposed(costs: Costs, worst: &[u32], count: usize, below: usize) -> u32 {
    let above = count - 1 - below;
    let down = if below > 0 {
        costs.down + worst[below]
    } else {
        0
    };
    let up = if above > 0 {
        costs.up + worst[above]
    } else {
        0
    };
    down.max(up)
}

/// By count of sizes still allowed, the most that forced changes can cost
/// before none of them is left, for a rule that keeps `sit(count)` of them
/// below the size it holds.
pub fn forced(costs: Costs, top: usize, sit: impl Fn(usize) -> usize) -> Vec<u32> {
    let mut worst = vec![0; top + 1];
    for count in 2..=top {
        worst[count] = exposed(costs, &worst, count, sit(count).min(count - 1));
    }
    worst
}

/// The least of `forced` over every place to sit.
pub fn least_forced(costs: Costs, top: usize) -> Vec<u32> {
    let mut worst = vec![0; top + 1];
    for count in 2..=top {
        let places = (0..count).map(|below| exposed(costs, &worst, count, below));
        worst[count] = places.min().unwrap_or(0);
    }
    worst
}

/// The counts at which `sit` is not a best place even if every later place
/// is a best one. `best` is `least_forced` at the same costs.
pub fn misplaced(costs: Costs, best: &[u32], sit: impl Fn(usize) -> usize) -> Vec<usize> {
    let dearer =
        |&count: &usize| exposed(costs, best, count, sit(count).min(count - 1)) > best[count];
    (2..best.len()).filter(dearer).collect()
}

pub const fn halfway(count: usize) -> usize {
    (count - 1) / 2
}

#[cfg(feature = "std")]
/// How many of `count` sizes to keep below the held one, cut by the kernel
/// at the share that lets the dearer direction rule out more: the two
/// shares are the powers `down` and `up` of the one base that makes them
/// sum to one.
pub fn share_cut(costs: Costs) -> Option<impl Fn(usize) -> usize> {
    let (mut low, mut high) = (0.0f64, 1.0);
    for _ in 0..64 {
        let base = f64::midpoint(low, high);
        if base.powi(costs.up as i32) + base.powi(costs.down as i32) > 1.0 {
            high = base;
        } else {
            low = base;
        }
    }
    let odds = split::from_weights(low.powi(costs.down as i32), low.powi(costs.up as i32))?;
    let parts = split::shares(odds);
    Some(move |count: usize| {
        let first = Weights::of(&parts).and_then(|parts| parts.ends(count as u64 - 1).next());
        first.unwrap_or(0) as usize
    })
}
