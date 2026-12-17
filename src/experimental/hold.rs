//! Hold an already-started worker after service. A tariff prices operations; it
//! is not a measurement of the host. A cheap hold does not predict an arrival.

use std::{vec, vec::Vec};

/// Prices per read, test, idle, warm, serving, waiting and move, as in `readiness::Work`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Tariff {
    read: i64,
    test: i64,
    idle: i64,
    restart: i64,
    horizon: usize,
    reopen: i64,
}

impl Tariff {
    /// A free block-end release removes one move from reopening, not from restarting.
    /// An idle price of zero has no finite break-even horizon.
    /// Returns `None` if the horizon cannot be addressed or the price of a
    /// held minute or a restart with its clock exceeds the signed ledger unit.
    pub fn new(prices: [u64; 7], billed_release: bool) -> Option<Self> {
        let [read, test, idle, warm, _, wait, moved] = prices.map(i128::from);
        if idle == 0 {
            return None;
        }
        let start = warm + wait + moved;
        let restart = start + moved;
        let limit = i128::from(i64::MAX);
        if idle + read + test > limit || restart + 3 * read + 2 * test > limit {
            return None;
        }
        Some(Self {
            read: read as i64,
            test: test as i64,
            idle: idle as i64,
            restart: restart as i64,
            reopen: (start + if billed_release { moved } else { 0 }) as i64,
            horizon: usize::try_from((restart + idle - 1) / idle).ok()?,
        })
    }

    pub fn hold(self) -> usize {
        self.horizon
    }
    pub fn restart(self) -> i64 {
        self.restart
    }
    pub fn reopen(self) -> i64 {
        self.reopen
    }
    pub fn idle(self) -> i64 {
        self.idle
    }
    pub fn looks(self, reads: i64, tests: i64) -> i128 {
        i128::from(reads) * i128::from(self.read) + i128::from(tests) * i128::from(self.test)
    }
    /// Price a candidate hold on one completed gap of empty minutes in a block
    /// of `span` minutes. Includes the age clock and any restart; excludes
    /// learning work, mandatory service and release at the block boundary.
    pub fn cost(self, hold: usize, gap: usize, span: usize) -> i128 {
        let minute = self.idle + self.test + if hold < span { self.read } else { 0 };
        let held = hold.min(gap) as i128 * i128::from(minute);
        held + if gap > hold {
            i128::from(self.restart) + if hold > 0 { self.looks(3, 2) } else { 0 }
        } else {
            0
        }
    }
}

/// How much extra room to grant after summing the alternatives in a comparison account.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Slack {
    None,
    Once,
    Linear,
    Ratio(f64),
}

const GOLDEN: f64 = crate::ring::Golden::PHI;

fn golden_twice(seed: usize, span: usize) -> Vec<usize> {
    let mut holds = vec![0];
    if seed == 0 {
        return holds;
    }
    let prior = (seed as f64 / GOLDEN).round() as usize;
    let (mut a, mut b) = (prior, seed);
    'down: loop {
        holds.push(b);
        for _ in 0..2 {
            let from = b;
            while b == from {
                if a == 0 || a > b {
                    break 'down;
                }
                (a, b) = (b - a, a);
            }
        }
    }
    holds[1..].reverse();
    (a, b) = (prior, seed);
    while b < span {
        for _ in 0..2 {
            let from = b;
            while b == from {
                // An unaddressable rung already spans any representable block.
                let Some(next) = a.checked_add(b) else {
                    holds.push(usize::MAX);
                    return holds;
                };
                (a, b) = (b, next);
            }
        }
        holds.push(b);
    }
    holds
}

/// Price closed gaps in brackets between candidate holds. The ladder is fixed on
/// the first learned gap; a block-spanning hold needs no per-minute age read.
/// Equal sums retain the current hold. If several strictly cheaper holds tie,
/// take the shortest. The unit of a gap is empty minutes, not offer timestamps.
#[derive(Clone, Debug)]
pub struct GapAccount {
    tariff: Tariff,
    rungs: Vec<usize>,
    sums: Vec<i128>,
    spans: Vec<(usize, Vec<[i128; 2]>)>,
    index: usize,
    room: i128,
    grant: i128,
    spacing: u64,
    summed: u64,
    weight: u32,
    growth: Slack,
}

impl GapAccount {
    /// The published account: every second golden rung, spacing grown by one golden step.
    pub fn golden_twice(tariff: Tariff, first_span: u32) -> Self {
        let seed = tariff.hold();
        Self::on_ladder(
            tariff,
            golden_twice(seed, first_span as usize),
            seed,
            Slack::Ratio(GOLDEN),
        )
        .unwrap()
    }

    /// Compare alternative ladders under the same decision rule. Rungs must
    /// start at zero and increase strictly; the initial hold must be on the ladder.
    pub fn on_ladder(
        tariff: Tariff,
        rungs: Vec<usize>,
        start: usize,
        growth: Slack,
    ) -> Option<Self> {
        if rungs.first() != Some(&0)
            || rungs.windows(2).any(|p| p[0] >= p[1])
            || matches!(growth, Slack::Ratio(r) if !r.is_finite() || r <= 1.0)
        {
            return None;
        }
        let index = rungs.binary_search(&start).ok()?;
        Some(Self {
            tariff,
            sums: vec![0; rungs.len()],
            rungs,
            spans: Vec::new(),
            index,
            room: 0,
            grant: 0,
            spacing: 1,
            summed: 0,
            weight: 0,
            growth,
        })
    }
    pub fn hold(&self) -> usize {
        self.rungs[self.index]
    }
    pub fn rungs(&self) -> &[usize] {
        &self.rungs
    }
    pub fn summings(&self) -> u64 {
        self.summed
    }
    pub fn span_count(&self) -> usize {
        self.spans.len()
    }
    /// Last rebuild's unspent allowance (after subsequent gaps), slack granted and next spacing.
    pub fn allowance(&self) -> (i128, i128, u64) {
        (self.room, self.grant, self.spacing)
    }
    /// Counts and total minutes by bracket, separately for each observed block length.
    pub fn brackets(&self) -> &[(usize, Vec<[i128; 2]>)] {
        &self.spans
    }

    fn rebuild(
        rungs: &[usize],
        spans: &[(usize, Vec<[i128; 2]>)],
        tariff: Tariff,
        sums: &mut [i128],
    ) {
        sums.fill(0);
        for (span, bins) in spans {
            let (mut minutes, mut longer) = (0, 0);
            for ((&h, sum), bin) in rungs.iter().zip(&mut *sums).zip(bins) {
                minutes += bin[1];
                *sum += minutes * tariff.cost(h, 1, *span);
            }
            for ((&h, sum), bin) in rungs.iter().zip(&mut *sums).zip(&bins[1..]).rev() {
                longer += bin[0];
                *sum += longer * tariff.cost(h, h.saturating_add(1), *span);
            }
        }
    }
    /// Independent replay diagnostics may ask for the current totals even on a skipped rebuild.
    pub fn totals_into(&self, sums: &mut [i128]) {
        assert_eq!(sums.len(), self.rungs.len());
        Self::rebuild(&self.rungs, &self.spans, self.tariff, sums);
    }
    /// Add a completed gap in a learning block, possibly representing several
    /// equal gaps for a comparison policy. Refuses zero weight or more than
    /// `u32::MAX` represented gaps per account without changing the state.
    pub fn learn(&mut self, gap: u32, span: u32, weight: u32) -> Option<usize> {
        if weight == 0 {
            return None;
        }
        self.weight = self.weight.checked_add(weight)?;
        let (gap, span, w) = (gap as usize, span as usize, i128::from(weight));
        let n = self.rungs.len();
        let index = self.rungs.partition_point(|&h| h < gap);
        let bins = match self.spans.iter().position(|(s, _)| *s == span) {
            Some(k) => &mut self.spans[k].1,
            None => {
                self.spans.push((span, vec![[0; 2]; n + 1]));
                &mut self.spans.last_mut().unwrap().1
            }
        };
        bins[index][0] += w;
        bins[index][1] += w * gap as i128;
        let cost = |h| self.tariff.cost(h, gap, span);
        self.room -= w * (cost(self.hold()) - cost(0).min(cost(self.rungs[n - 1])));
        if self.room < 0 {
            Self::rebuild(&self.rungs, &self.spans, self.tariff, &mut self.sums);
            self.summed += 1;
            let (best, &least) = self
                .sums
                .iter()
                .enumerate()
                .min_by_key(|(_, s)| *s)
                .unwrap();
            let moved = least < self.sums[self.index];
            if moved {
                self.index = best;
            }
            let lead = self
                .sums
                .iter()
                .enumerate()
                .filter(|(k, _)| *k != self.index)
                .map(|(_, s)| s - least)
                .min()
                .unwrap_or(0);
            let grows = matches!(self.growth, Slack::Linear | Slack::Ratio(_));
            let looks =
                2 * (n as i128 + 1) * self.spans.len() as i128 * i128::from(self.tariff.read)
                    + 2 * n as i128 * i128::from(self.tariff.test);
            self.grant = match self.growth {
                Slack::None => 0,
                Slack::Once => looks,
                _ => (looks + self.tariff.looks(1, 1)).saturating_mul(i128::from(self.spacing)),
            };
            self.room = lead.saturating_add(self.grant);
            if grows {
                self.spacing = if moved {
                    1
                } else {
                    match self.growth {
                        Slack::Ratio(r) => self
                            .spacing
                            .saturating_add(1)
                            .max((self.spacing as f64 * r).ceil() as u64),
                        _ => self.spacing.saturating_add(1),
                    }
                };
            }
        }
        Some(self.hold())
    }
}

/// Keep one worker warm on the golden-twice ladder. Start each service block
/// with `begin_block`; only closed positive gaps ending in waking blocks train
/// the account. Sleeping blocks keep their hold. No arrivals are predicted.
///
/// ```
/// use morph::experimental::hold::{GoldenHold,Tariff};
/// let prices = Tariff::new([1,1,16,16,16,16,16], true).unwrap();
/// let mut worker = GoldenHold::new(prices);
/// worker.begin_block(12);
/// assert_eq!(worker.hold(),4);
/// assert_eq!(worker.observe_gap(14),Some(0));
/// ```
pub struct GoldenHold {
    tariff: Tariff,
    book: Option<GapAccount>,
    span: u32,
    clock: BlockClock,
}

/// Wake on block one; lengthen the interval after an unchanged waking block.
#[derive(Clone, Debug)]
pub struct BlockClock {
    space: usize,
    left: usize,
    awake: bool,
    since: usize,
}
impl Default for BlockClock {
    fn default() -> Self {
        Self {
            space: 1,
            left: 1,
            awake: false,
            since: 0,
        }
    }
}
impl BlockClock {
    pub fn starting_at(hold: usize) -> Self {
        Self {
            since: hold,
            ..Self::default()
        }
    }
    pub fn begin(&mut self, hold: usize) -> bool {
        if self.awake {
            self.space = if hold == self.since {
                self.space.saturating_add(1)
            } else {
                1
            };
            self.left = self.space;
        }
        self.left -= 1;
        self.awake = self.left == 0;
        self.since = hold;
        self.awake
    }
    pub fn awake(&self) -> bool {
        self.awake
    }
    pub fn since(&self) -> usize {
        self.since
    }
}
impl GoldenHold {
    pub fn new(tariff: Tariff) -> Self {
        Self {
            tariff,
            book: None,
            span: 0,
            clock: BlockClock::default(),
        }
    }
    pub fn hold(&self) -> usize {
        self.book
            .as_ref()
            .map_or(self.tariff.hold(), GapAccount::hold)
    }
    /// Whether gaps completed in this block train the account.
    pub fn awake(&self) -> bool {
        self.clock.awake()
    }
    /// Read-only accounting diagnostics. No account exists before the first learned gap.
    pub fn account(&self) -> Option<&GapAccount> {
        self.book.as_ref()
    }
    pub fn begin_block(&mut self, span: u32) {
        self.span = span;
        self.clock.begin(self.hold());
    }
    /// Zero empty minutes is not a learned gap. Returns `None` before the first
    /// nonempty block or at the account's represented-gap limit.
    pub fn observe_gap(&mut self, gap: u32) -> Option<usize> {
        if self.span == 0 {
            return None;
        }
        if !self.clock.awake() || gap == 0 {
            return Some(self.hold());
        }
        self.book
            .get_or_insert_with(|| GapAccount::golden_twice(self.tariff, self.span))
            .learn(gap, self.span, 1)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn prices_set_the_horizon_and_both_release_costs() {
        for p in [1, 2, 4, 8, 16, 32] {
            for (wait, release, extra, discount) in [
                (16, true, 0, 0),
                (8, true, 0, 0),
                (32, true, 1, 0),
                (16, false, 0, 16 * p),
            ] {
                let t = Tariff::new([1, 1, 16, 16, 16, wait, 16 * p], release).unwrap();
                let restart = 32 * p + 16 + wait;
                assert_eq!(
                    (t.hold(), t.restart(), t.reopen()),
                    (
                        (2 * p + 2 + extra) as usize,
                        restart as i64,
                        (restart - discount) as i64
                    )
                );
            }
        }
    }

    #[test]
    fn wide_tariff_is_checked_before_a_controller_can_use_it() {
        let moved = 1_u64 << 32;
        let t = Tariff::new([1, 1, 16, 16, 16, 16, moved], true).unwrap();
        assert_eq!((t.hold(), t.restart()), (536_870_914, 8_589_934_624));
        let mut controller = GoldenHold::new(t);
        controller.begin_block(12);
        assert_eq!(controller.observe_gap(4), Some(t.hold()));
        assert!(Tariff::new([1, 1, 0, 16, 16, 16, moved], true).is_none());
        assert!(Tariff::new([0, 0, 1, 0, 0, 0, u64::MAX], false).is_none());
        assert!(Tariff::new([i64::MAX as u64, 1, 1, 0, 0, 0, 0], false).is_none());
        let top = golden_twice(4, usize::MAX);
        assert_eq!(top.last(), Some(&usize::MAX));
        assert!(top.windows(2).all(|w| w[0] < w[1]));
    }
}
