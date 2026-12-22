//! How much fits under a common limit, and what finishes exactly there?
//!
//! For lengths `x` and threshold `z`, the total is `sum(min(x, z))`.
//! A length equal to `z` still contributes to the slope from the left,
//! but not from the right. The total alone loses that distinction.
//!
//! Scan once with [`Reading::scan`] or combine disjoint batches at the same
//! threshold. For repeated changes of threshold, [`Lengths`] borrows a sorted
//! slice and one caller-supplied `u128` per length. Sorting, if needed, costs
//! extra; keep the scan for small batches or frequently changing inputs.
//! Neither route verifies membership, snapshot identity or units.
//!
//! ```
//! use morph::clip::Lengths;
//! let mut sums = [0; 3];
//! let jobs = Lengths::prepare(&[1, 2, 9], &mut sums).unwrap();
//! let at_two = jobs.read(2);
//! assert_eq!(at_two.total(), 5);
//! assert_eq!(at_two.left_slope(), Some(2));
//! assert_eq!(at_two.right_slope(), 1);
//! assert_eq!(jobs.read(3).total(), 6);
//! ```
//!
//! # What if only the reading survives?
//!
//! For the same batch, how many jobs exceed a new limit `t`? At the saved
//! limit `h`, use [`Reading::right_slope`]. One unit earlier, use
//! [`Reading::left_slope`]: a whole length exceeds `h - 1` exactly when it
//! reaches `h`. This works even if the lengths are gone.
//!
//! Earlier still, `count() - below()` jobs certainly exceed `t`. Among the
//! other `m = below()` jobs with sum `s = sum_below()`, exactly `k` more can
//! exceed `t` if and only if `0 <= k <= m` and
//!
//! ```text
//! k(t + 1) <= s <= m t + k(h - 1 - t).
//! ```
//!
//! Put `k` lengths in `[t + 1, h - 1]` and the rest in `[0, t]`. Their
//! minima and maxima give the bounds. Adding units up to each maximum
//! realizes every intermediate sum without changing the saved reading.
//!
//! For `h < t < u64::MAX`, any count from zero through `right_slope()`
//! fits: each length above `h` could be `t` or `t + 1`. At `u64::MAX` none
//! can exceed the limit. Act on a count comparison only if all possible
//! counts agree on it. These bounds assume no other information about jobs.

/// A fixed-threshold reading. Counts include duplicates and zero lengths.
/// A new threshold may leave only [bounds on the active count](index.html#what-if-only-the-reading-survives).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Reading {
    threshold: u64,
    count: usize,
    below: usize,
    at_most: usize,
    sum_below: u128,
}

impl Reading {
    /// Read an unsorted batch in one pass with constant space.
    pub fn scan(lengths: &[u64], threshold: u64) -> Self {
        let mut below = 0;
        let mut equal = 0;
        let mut sum_below = 0;
        for &x in lengths {
            if x < threshold {
                below += 1;
                sum_below += u128::from(x);
            } else if x == threshold {
                equal += 1;
            }
        }
        Self {
            threshold,
            count: lengths.len(),
            below,
            at_most: below + equal,
            sum_below,
        }
    }

    /// Combine disjoint batches in the same units. Returns `None` on a
    /// threshold mismatch or if the combined count would exceed `usize`.
    /// The caller must ensure the batches do not overlap.
    pub fn checked_merge(self, other: Self) -> Option<Self> {
        if self.threshold != other.threshold {
            return None;
        }
        // Each rank is at most count. With at most 64-bit usize, even
        // count copies of u64::MAX fit in u128, including after a merge.
        let count = self.count.checked_add(other.count)?;
        Some(Self {
            threshold: self.threshold,
            count,
            below: self.below + other.below,
            at_most: self.at_most + other.at_most,
            sum_below: self.sum_below + other.sum_below,
        })
    }

    /// The common limit in the supplied units.
    pub fn threshold(self) -> u64 {
        self.threshold
    }

    /// Number of lengths read.
    pub fn count(self) -> usize {
        self.count
    }

    /// Number strictly below the threshold.
    pub fn below(self) -> usize {
        self.below
    }

    /// Number at or below the threshold.
    pub fn at_most(self) -> usize {
        self.at_most
    }

    /// Sum of lengths strictly below the threshold.
    pub fn sum_below(self) -> u128 {
        self.sum_below
    }

    /// Sum including the lengths exactly at the threshold.
    pub fn sum_at_most(self) -> u128 {
        self.sum_below + u128::from(self.threshold) * (self.at_most - self.below) as u128
    }

    /// Sum after clipping each length to the threshold.
    pub fn total(self) -> u128 {
        self.sum_below + u128::from(self.threshold) * (self.count - self.below) as u128
    }

    /// Left slope of the continuous clipped total: count at or above the
    /// threshold. There is no left slope on the nonnegative domain at zero.
    pub fn left_slope(self) -> Option<usize> {
        (self.threshold != 0).then_some(self.count - self.below)
    }

    /// Right slope of the continuous clipped total: count strictly above
    /// the threshold, including when the threshold is zero.
    pub fn right_slope(self) -> usize {
        self.count - self.at_most
    }
}

/// An ordered view for repeated thresholds on one frozen batch. Rebuild
/// when lengths, membership, order or units change, even at equal totals.
#[derive(Clone, Copy, Debug)]
pub struct Lengths<'a> {
    sorted: &'a [u64],
    sums: &'a [u128],
}

impl<'a> Lengths<'a> {
    /// Check nondecreasing order and write cumulative sums in one pass.
    /// Returns `None` for unordered input or a buffer of the wrong length.
    /// Supply exactly one scratch slot per length; its old contents are
    /// ignored and it may be partially written on failure.
    pub fn prepare(sorted: &'a [u64], sums: &'a mut [u128]) -> Option<Self> {
        if sorted.len() != sums.len() {
            return None;
        }
        let mut previous = 0;
        let mut total = 0;
        for (&x, slot) in sorted.iter().zip(sums.iter_mut()) {
            if x < previous {
                return None;
            }
            previous = x;
            total += u128::from(x);
            *slot = total;
        }
        Some(Self { sorted, sums })
    }

    /// Read in logarithmic time with at most two binary searches. Total,
    /// ranks and sums are nondecreasing in the threshold; the number left
    /// above it is nonincreasing. For an uncertain threshold, check both
    /// endpoints before relying on a monotone decision. The count of exact
    /// ties need not be monotone.
    pub fn read(self, threshold: u64) -> Reading {
        let below = self.sorted.partition_point(|&x| x < threshold);
        let rest = &self.sorted[below..];
        let equal = if rest.first() == Some(&threshold) {
            rest.partition_point(|&x| x == threshold)
        } else {
            0
        };
        Reading {
            threshold,
            count: self.sorted.len(),
            below,
            at_most: below + equal,
            sum_below: if below == 0 { 0 } else { self.sums[below - 1] },
        }
    }
}

#[cfg(test)]
mod tests;
