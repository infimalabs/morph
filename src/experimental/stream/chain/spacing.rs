use super::{Chain, Decision, Error, Event, InferError, Reader, rank};
use std::{boxed::Box, collections::VecDeque, vec::Vec};

/// Evidence after the latest receipt, for proposals about *later* receipts.
/// A shortfall describes the search, not evidence against the missing width.
pub struct Spacing {
    capacity: usize,
    rounds: usize,
    budget: usize,
    words: VecDeque<i64>,
    scores: Vec<(u128, usize)>,
    // Last rejected fit (receipt, priority), indexed by width minus two.
    rejected: Vec<(u64, usize)>,
    /// Every lag tied for least absolute repeat error, including persistence
    /// (one). These are priorities, not fitted laws or a source count.
    pub leaders: Vec<usize>,
    /// Number of absolute differences evaluated on this push.
    pub comparisons: usize,
    /// Actual position fits tried on this push, excluding ordinary Chain work.
    pub fits: usize,
    /// First skipped width and the extra fits needed to fund it in full
    /// at its turn. A cheaper width may still have been tried afterwards.
    pub deferred: Option<(usize, usize)>,
}

impl Chain {
    /// Replace the order-bounded fallback with a search over the most recent
    /// `history` words. As in [`Chain::new`], the joint fit goes first and a
    /// sparse joint law still splits directly. Only the root changes policy.
    ///
    /// Rank all widths with `2 * order` complete rounds by the sum of absolute
    /// errors of repeating that lag over the same last `2 * order - 1` words.
    /// This costs fewer than `history` comparisons, even on a constant. On
    /// failed joint inference or a positional miss, try widths in that order
    /// (shortest first on ties), skipping the current route. A better rank
    /// permits an immediate retry. Otherwise wait for one complete round
    /// started after the failed fit, counting rounds from the first word.
    /// This can delay a retry by up to `2 * width - 1` receipts.
    /// Spend at most `fits` local inferences per receipt. Every position
    /// must have the same positive-order law; a proposal must then predict
    /// one fresh round.
    /// A later miss can replace a stale width even if some positions still hit.
    ///
    /// For `k = history / (2 * order)` the search uses O(history) extra space,
    /// O(k log k) sorting on search receipts and at most k ordinary child
    /// chains. Neither budget changes the scalar order or the error radius.
    /// Returns `None` for invalid order or less than one scalar fit of storage.
    pub fn with_spacing(order: usize, error: u64, history: usize, fits: usize) -> Option<Self> {
        let mut chain = Self::node(Reader::new(order, error)?, false);
        if history < 2 * order {
            return None;
        }
        chain.spacing = Some(Box::new(Spacing {
            capacity: history,
            rounds: 2 * order,
            budget: fits,
            words: VecDeque::new(),
            scores: Vec::new(),
            rejected: Vec::new(),
            leaders: Vec::new(),
            comparisons: 0,
            fits: 0,
            deferred: None,
        }));
        Some(chain)
    }

    /// Latest root search evidence, only with [`Chain::with_spacing`].
    pub fn spacing(&self) -> Option<&Spacing> {
        self.spacing.as_deref()
    }
}

impl Spacing {
    /// Extra words needed for `width` complete local fits, including any that
    /// would exceed storage. `None` if the required length overflows.
    pub fn missing(&self, width: usize) -> Option<usize> {
        Some(
            width
                .checked_mul(self.rounds)?
                .saturating_sub(self.words.len()),
        )
    }

    pub(super) fn record(&mut self, sample: i64) {
        if self.words.len() == self.capacity {
            self.words.pop_front();
        }
        self.words.push_back(sample);
        let n = self.words.len();
        let span = self.rounds - 1;
        self.scores.clear();
        self.leaders.clear();
        self.comparisons = (n / self.rounds) * span;
        self.fits = 0;
        self.deferred = None;
        let mut best = u128::MAX;
        for lag in 1..=n / self.rounds {
            // At most 2 * MAX_DEGREE - 1 differences of at most u64::MAX.
            let loss = (n - span..n)
                .map(|t| u128::from(self.words[t].abs_diff(self.words[t - lag])))
                .sum::<u128>();
            if loss < best {
                best = loss;
                self.leaders.clear();
            }
            if loss == best {
                self.leaders.push(lag);
            }
            if lag > 1 {
                self.scores.push((loss, lag));
            }
        }
    }

    pub(super) fn search(
        &mut self,
        event: Event,
        receipt: u64,
        current: Option<usize>,
        error: u64,
    ) -> Result<Option<Vec<Chain>>, Error> {
        if !matches!(
            event,
            Event::Scalar(Decision::Learning(_)) | Event::Strand { missed: true, .. }
        ) {
            return Ok(None);
        }
        self.scores.sort_unstable();
        let order = self.rounds / 2;
        self.rejected.resize(self.scores.len(), (0, usize::MAX));
        for (priority, &(_, width)) in self.scores.iter().enumerate() {
            if current == Some(width) {
                continue;
            }
            let (last, rank) = self.rejected[width - 2];
            let period = width as u64;
            // Round ends are the last words of disjoint width-sized chunks.
            // A promotion mid-round must not spend the same round again.
            if priority >= rank && receipt / period <= last.div_ceil(period) {
                continue;
            }
            let left = self.budget - self.fits;
            if width > left {
                self.deferred.get_or_insert((width, width - left));
                continue;
            }
            let from = self.words.len() - width * self.rounds;
            let children = Chain::positions(width, order, error, true, |i, lane| {
                self.fits += 1;
                lane.extend(self.words.range(from + i..).step_by(width));
                match rank::infer(lane, order) {
                    Ok(fit) => Ok(Some(fit.law)),
                    Err(InferError::Overflow) => Err(Error::ArithmeticLimit),
                    Err(_) => Ok(None),
                }
            })?;
            if children.is_some() {
                return Ok(children);
            }
            self.rejected[width - 2] = (receipt, priority);
        }
        Ok(None)
    }
}
