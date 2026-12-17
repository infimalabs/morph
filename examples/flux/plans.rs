//! Station plans and the cost of replaying them against an unbroken band.
use super::throttle::{START, STATIONS};
use crate::{Change, Price, Week};

/// Seeds every random plan is drawn with, counted from one.
pub(crate) const SEEDS: u64 = 16;

/// SplitMix64: the same numbers for the same seed on every machine.
pub(crate) struct Rng(pub(crate) u64);

impl Rng {
    pub(crate) fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mixed = (self.0 ^ (self.0 >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        let mixed = (mixed ^ (mixed >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        mixed ^ (mixed >> 31)
    }

    /// A whole number below `bound`.
    pub(crate) fn below(&mut self, bound: usize) -> usize {
        ((u128::from(self.next()) * bound as u128) >> 64) as usize
    }
}

/// A neighbouring station: the only one at either end, else either.
fn beside(at: usize, rng: &mut Rng) -> usize {
    match at {
        0 => 1,
        last if last + 1 == STATIONS.len() => last - 1,
        _ if rng.below(2) == 0 => at - 1,
        _ => at + 1,
    }
}

/// A plan of changes at random. Except during a burst, each minute after
/// the first begins an event with one chance in `gap`: a step to a
/// neighbouring station; a jump to a station at least two away; a return
/// to the station held before, or a step when there is none; a burst of
/// three steps in three minutes. Every event changes the band.
pub(crate) fn drawn(gap: usize, seed: u64, minutes: usize) -> Vec<Change> {
    let mut rng = Rng(seed ^ ((gap as u64) << 32));
    let (mut at, mut before, mut burst) = (START, START, 0);
    let mut plan = vec![(0, STATIONS[at])];
    for now in 1..minutes {
        let kind = if burst > 0 {
            burst -= 1;
            0
        } else if rng.below(gap) == 0 {
            rng.below(4)
        } else {
            continue;
        };
        let to = match kind {
            1 => {
                let far = (0..STATIONS.len()).filter(|to| to.abs_diff(at) >= 2);
                let pick = rng.below(far.clone().count());
                far.clone().nth(pick).expect("a station two away")
            }
            2 if before != at => before,
            3 => {
                burst = 2;
                beside(at, &mut rng)
            }
            _ => beside(at, &mut rng),
        };
        (before, at) = (at, to);
        plan.push((now, STATIONS[at]));
    }
    plan
}

/// Requests include repeated targets: a rate-limited setting can still be catching up.
pub(crate) fn requests<'a>(
    week: &'a Week<'_>,
    gap: usize,
    memory: usize,
    moving: impl Into<crate::Tariff> + Copy + 'a,
) -> impl Iterator<Item = Change> + 'a {
    debug_assert!(memory >= gap);
    let mut scores = [0u128; STATIONS.len()];
    (gap..week.jobs.len()).step_by(gap).map(move |at| {
        let from = at.saturating_sub(memory);
        let prev = (at - gap).saturating_sub(memory);
        for (&spare, score) in STATIONS.iter().zip(&mut scores) {
            let new = week.span(spare, at - gap, gap, moving);
            if memory == gap {
                *score = new;
            } else {
                *score -= week.span(spare, prev, from - prev, moving);
                *score += new;
            }
        }
        let best = (0..scores.len()).min_by_key(|&i| scores[i]).unwrap();
        (at, STATIONS[best])
    })
}

/// A whole-week plan beside its stitched baseline.
#[derive(Clone, Copy, Default)]
pub(crate) struct Weighed {
    pub(crate) price: Price,
    /// The baseline's worker-minutes paid plus job-minutes waited.
    pub(crate) quiet: u128,
    /// The baseline's workers started and stopped.
    pub(crate) moves: u128,
    /// Changes of band after the first minute.
    pub(crate) changes: u64,
    /// The most workers the pool started or stopped in one minute.
    pub(crate) jump: u64,
    /// The most jobs left waiting when a minute ended.
    pub(crate) peak: u64,
}

impl Weighed {
    pub(crate) fn base(self, moving: u64) -> u128 {
        self.quiet + u128::from(moving) * self.moves
    }

    /// The plan's own cost: its baseline and its price.
    pub(crate) fn cost(self, moving: u64) -> i128 {
        self.base(moving) as i128 + self.price.at(moving)
    }
}

/// Run `plan` from an empty pool for the whole stream and set every minute
/// beside the same minute of the band then in force, held all week.
pub(crate) fn weigh(week: &Week, plan: &[Change]) -> Weighed {
    let run = week.run(plan);
    let mut changes = plan.iter().peekable();
    let mut spare = STATIONS[START];
    let mut out = Weighed {
        changes: plan.len().saturating_sub(1) as u64,
        ..Weighed::default()
    };
    for now in 0.. {
        while let Some(&(_, to)) = changes.next_if(|&&(at, _)| at <= now) {
            spare = to;
        }
        let (mine, base) = (run.get(now), week.line(spare).get(now));
        if mine.is_none() && base.is_none() {
            break;
        }
        let mine = mine.copied().unwrap_or_default();
        let base = base.copied().unwrap_or_default();
        out.price.add(mine, base);
        out.quiet += u128::from(base.size) + u128::from(base.waiting);
        out.moves += u128::from(base.moved);
        out.jump = out.jump.max(mine.moved);
        out.peak = out.peak.max(mine.waiting);
    }
    out
}

/// The least a single station held all week costs at this price.
pub(crate) fn best_held(week: &Week, moving: u64) -> u128 {
    let whole = |spare| week.span(spare, 0, usize::MAX, moving);
    STATIONS.into_iter().map(whole).min().unwrap_or(0)
}

/// The least the stations cost stretch by stretch: for each `gap` minutes
/// of the stream, the least any station's run, held all week, cost in
/// them; the last stretch runs to the end of every run. Known only
/// afterwards, and no pool could run it: nothing is charged where one
/// stretch's station gives way to the next.
pub(crate) fn best_local(week: &Week, gap: usize, moving: u64) -> u128 {
    let stretch = |at: usize| {
        let len = if at + gap < week.jobs.len() {
            gap
        } else {
            usize::MAX
        };
        let cost = |spare| week.span(spare, at, len, moving);
        STATIONS.into_iter().map(cost).min().unwrap_or(0)
    };
    (0..week.jobs.len()).step_by(gap).map(stretch).sum()
}

/// A part of a whole, with the warm-up and the price of its row.
pub(crate) type Share = (i128, u128, u64, u64);
