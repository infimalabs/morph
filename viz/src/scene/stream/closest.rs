//! The closest return of a whole-number feed: for each delay up to a maximum,
//! the squared differences of every two present samples that far apart in
//! clock time, within a finite lookback. Kept exactly as ticks arrive and
//! leave, so a reading never visits the history again. The definitions are in
//! docs/research/phase/two-tones.md.
use core::fmt::Write;
use std::collections::VecDeque;

/// Ticks a stream looks back over for its closest return.
pub(super) const LOOKBACK: usize = 4096;
/// Longest delay a stream compares.
pub(super) const LONGEST: usize = 512;

/// A sum of squared differences of `i64` samples, kept exactly. Each square
/// is below 2^128; `carry` counts how many times the sum passed 2^128.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) struct Squares {
    carry: u64,
    low: u128,
}

impl Squares {
    fn square(a: i64, b: i64) -> u128 {
        let d = u128::from(a.abs_diff(b));
        d * d
    }

    fn add(&mut self, x: u128) {
        let (low, over) = self.low.overflowing_add(x);
        (self.low, self.carry) = (low, self.carry + u64::from(over));
    }

    fn sub(&mut self, x: u128) {
        let (low, under) = self.low.overflowing_sub(x);
        (self.low, self.carry) = (low, self.carry - u64::from(under));
    }

    /// The sum times `n`: the high and low 128 bits.
    fn times(self, n: u64) -> (u128, u128) {
        let n = u128::from(n);
        let (lo, hi) = (u128::from(self.low as u64) * n, (self.low >> 64) * n);
        let (low, over) = lo.overflowing_add(hi << 64);
        (
            u128::from(self.carry) * n + (hi >> 64) + u128::from(over),
            low,
        )
    }

    fn value(self) -> f64 {
        self.carry as f64 * 2f64.powi(128) + self.low as f64
    }
}

impl From<u128> for Squares {
    fn from(low: u128) -> Self {
        Self { carry: 0, low }
    }
}

/// A delay whose mean squared difference is below every shorter delay's.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Record {
    pub(super) delay: usize,
    sum: Squares,
    pub(super) pairs: u64,
}

impl Record {
    /// Mean squared difference in counts squared.
    pub(super) fn mean(self) -> f64 {
        self.sum.value() / self.pairs as f64
    }

    /// Root-mean-square difference in counts.
    pub(super) fn distance(self) -> f64 {
        self.mean().sqrt()
    }

    /// Every pair at this delay is equal.
    pub(super) fn exact(self) -> bool {
        self.sum == Squares::default()
    }
}

/// The record delays among `sums`, given for delays 1, 2, … in order, each
/// with its pairs: a tie keeps the shorter delay, and a delay without pairs
/// is skipped. The last is the closest return.
pub(super) fn record_lows(
    sums: impl IntoIterator<Item = (Squares, u64)>,
) -> impl Iterator<Item = Record> {
    let mut best: Option<Record> = None;
    sums.into_iter()
        .zip(1..)
        .filter_map(move |((sum, pairs), delay)| {
            let closer = best.is_none_or(|b| sum.times(b.pairs) < b.sum.times(pairs));
            let record = Record { delay, sum, pairs };
            (pairs > 0 && closer).then(|| *best.insert(record))
        })
}

/// Squared differences at each delay over the newest ticks.
#[derive(Debug)]
pub(super) struct Returns {
    lookback: usize,
    /// The newest ticks, oldest first; a missing tick is `None`.
    ticks: VecDeque<Option<i64>>,
    /// For delay `d`, at `d - 1`: squared differences and pairs in `ticks`.
    sums: Vec<(Squares, u64)>,
}

impl Returns {
    /// Look back over `lookback` ticks; delays from 1 through `longest`, or
    /// through the longest that can pair within the lookback.
    pub(super) fn new(lookback: usize, longest: usize) -> Self {
        let lookback = lookback.max(1);
        Self {
            lookback,
            ticks: VecDeque::new(),
            sums: vec![Default::default(); longest.min(lookback - 1)],
        }
    }

    /// Read one tick, dropping the pairs of the tick that leaves.
    pub(super) fn push(&mut self, tick: Option<i64>) {
        if self.ticks.len() == self.lookback
            && let Some(Some(old)) = self.ticks.pop_front()
        {
            for ((sum, pairs), later) in self.sums.iter_mut().zip(&self.ticks) {
                if let Some(later) = *later {
                    sum.sub(Squares::square(old, later));
                    *pairs -= 1;
                }
            }
        }
        if let Some(word) = tick {
            for ((sum, pairs), earlier) in self.sums.iter_mut().zip(self.ticks.iter().rev()) {
                if let Some(earlier) = *earlier {
                    sum.add(Squares::square(earlier, word));
                    *pairs += 1;
                }
            }
        }
        self.ticks.push_back(tick);
    }

    /// Every record delay: what the offline controls read.
    #[cfg(test)]
    pub(super) fn records(&self) -> impl Iterator<Item = Record> + '_ {
        record_lows(self.sums.iter().copied())
    }

    /// Every delay's return, a record or not.
    #[cfg(test)]
    pub(super) fn every(&self) -> impl Iterator<Item = Record> + '_ {
        let delays = self.sums.iter().zip(1..);
        delays.map(|(&(sum, pairs), delay)| Record { delay, sum, pairs })
    }

    /// The closest return among delays up to half the ticks kept, so that
    /// without missing ticks each pairs at least half of them: its delay,
    /// root-mean-square difference and pairs, or that no pair is present.
    pub(super) fn summary(&self, out: &mut String) {
        let reach = self.sums.len().min(self.ticks.len() / 2);
        let _ = write!(
            out,
            "\nclosest return in the last {} ticks, delays 1 to {reach}: ",
            self.lookback
        );
        let _ = match record_lows(self.sums[..reach].iter().copied()).last() {
            None => write!(out, "too few samples, no pair yet"),
            Some(r) if r.exact() => write!(out, "delay {} exact over {} pairs", r.delay, r.pairs),
            Some(r) => write!(
                out,
                "delay {} · RMS {:.3} over {} pairs",
                r.delay,
                r.distance(),
                r.pairs
            ),
        };
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every pair of the window compared directly, delay by delay.
    fn direct(window: &[Option<i64>], longest: usize) -> Vec<Record> {
        let longest = longest.min(window.len().saturating_sub(1));
        record_lows((1..=longest).map(|d| {
            let mut sum = Squares::default();
            let mut pairs = 0;
            for (a, b) in window.iter().zip(&window[d..]) {
                if let (Some(a), Some(b)) = (*a, *b) {
                    sum.add(Squares::square(a, b));
                    pairs += 1;
                }
            }
            (sum, pairs)
        }))
        .collect()
    }

    fn read(feed: &[Option<i64>], lookback: usize, longest: usize) -> Returns {
        let mut returns = Returns::new(lookback, longest);
        feed.iter().for_each(|&tick| returns.push(tick));
        returns
    }

    #[test]
    fn wide_products_carry_past_two_to_the_128() {
        let sum = Squares {
            carry: 3,
            low: u128::MAX,
        };
        assert_eq!(sum.times(5), (19, u128::MAX - 4));
        assert_eq!(Squares::from(7).times(6), (0, 42));
        assert_eq!(
            Squares::square(i64::MIN, i64::MAX),
            u128::from(u64::MAX).pow(2)
        );
    }

    #[test]
    fn sliding_returns_match_every_window_compared_directly() {
        const LOOKBACK: usize = 16;
        let mut state = 0x9e37_79b9_7f4a_7c15_u64;
        let mut tick = |t: usize| {
            state = state
                .wrapping_mul(6_364_136_223_846_793_005)
                .wrapping_add(1);
            match (t, state >> 61) {
                // Missing ends and a gap.
                (0..3 | 150..153 | 297.., _) | (_, 0) => None,
                (_, 1) => Some(i64::MIN),
                (_, 2) => Some(i64::MAX),
                _ => Some((state >> 40) as i64 % 7 - 3),
            }
        };
        let feed: Vec<_> = (0..300).map(&mut tick).collect();
        let mut returns = Returns::new(LOOKBACK, 7);
        // Started 40 ticks later, it agrees once those ticks have left.
        let mut later = Returns::new(LOOKBACK, 7);
        let mut widest = 0.0f64;
        for (t, &x) in feed.iter().enumerate() {
            returns.push(x);
            let window = &feed[(t + 1).saturating_sub(LOOKBACK)..=t];
            let records: Vec<_> = returns.records().collect();
            assert_eq!(records, direct(window, 7), "tick {t}");
            widest = records.iter().map(|r| r.distance()).fold(widest, f64::max);
            if t >= 40 {
                later.push(x);
            }
            if t >= 40 + LOOKBACK - 1 {
                assert!(later.records().eq(records.iter().copied()), "tick {t}");
            }
        }
        // The extremes were in reach: a mean square above 2^126.
        assert!(widest > 2f64.powi(63), "{widest}");
        // The window ends missing, and no pair is left to compare.
        assert_eq!(read(&feed[290..], 4, 3).records().count(), 0);
    }

    #[test]
    fn opposite_extremes_return_exactly_at_two() {
        let feed: Vec<_> = (0..9)
            .map(|t| Some(if t % 2 == 0 { i64::MIN } else { i64::MAX }))
            .collect();
        let records: Vec<_> = read(&feed, 9, 4).records().collect();
        assert_eq!(records.iter().map(|r| r.delay).collect::<Vec<_>>(), [1, 2]);
        assert_eq!((records[0].pairs, records[0].sum.carry), (8, 7));
        assert_eq!(records[0].distance(), u64::MAX as f64);
        assert!(records[1].exact());
    }

    #[test]
    fn a_tie_keeps_the_shorter_delay_and_zero_is_not_too_few() {
        let some = |feed: &[i64]| feed.iter().copied().map(Some).collect::<Vec<_>>();
        let delays = |returns: Returns| -> Vec<(usize, u64)> {
            returns.records().map(|r| (r.delay, r.pairs)).collect()
        };
        let feed = some(&[0, 2, 1, 1]);
        // Delay 3 pairs 0 with 1: mean square 1, as at delay 2.
        assert_eq!(delays(read(&feed, 4, 3)), [(1, 3), (2, 2)]);
        assert!(read(&feed, 4, 3).records().eq(direct(&feed, 3)));
        let one = read(&some(&[7]), 4, 3);
        let mut text = String::new();
        one.summary(&mut text);
        assert!(text.ends_with("too few samples, no pair yet"), "{text}");
        let constant = read(&some(&[7, 7, 7]), 4, 3);
        text.clear();
        constant.summary(&mut text);
        assert!(text.ends_with("delay 1 exact over 2 pairs"), "{text}");
        // A missing tick keeps clock time: the two samples are two apart.
        let gap = read(&[Some(7), None, Some(9)], 4, 3);
        assert_eq!(delays(gap), [(2, 1)]);
    }

    #[test]
    fn a_reading_never_sees_a_changed_suffix() {
        let feed: Vec<_> = (0..40).map(|t| Some((t * t % 11) as i64)).collect();
        let mut changed = feed.clone();
        changed[30..].fill(Some(-5));
        let (mut a, mut b) = (Returns::new(16, 7), Returns::new(16, 7));
        for (&x, &y) in feed.iter().zip(&changed).take(30) {
            a.push(x);
            b.push(y);
            assert!(a.records().eq(b.records()));
        }
        a.push(feed[30]);
        b.push(changed[30]);
        assert!(!a.records().eq(b.records()));
    }
}
