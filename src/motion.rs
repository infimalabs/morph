//! Bound the next sampled jerk of an integer count.
//!
//! The caller verifies three successive observations on the same equal-step
//! clock, in the same frame and units. A band describes a closed set of
//! possible counts; the guarantee is for every combination across the three
//! bands. Missing or irregular samples need new evidence, not a forecast.
//! This is a one-step count constraint, not a continuous motion bound, a
//! tie rule, or permission to execute a command.

use core::ops::RangeInclusive;

const MAX_JERK: u128 = 4 * u64::MAX as u128;

/// Attained extrema of the zero-jerk next count, reusable while only the
/// candidate, legal interval or jerk cap changes. Keep the observations
/// separately to advance after the next verified sample.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Jerk {
    low: i128,
    high: i128,
}

impl Jerk {
    /// Prepare from three count bands, oldest to newest. Use `x..=x` for an
    /// exact observation. Returns `None` for any empty or inverted band.
    ///
    /// Successive differences give `y - c`, with `c = x₀ - 3x₁ + 3x₂`.
    /// The Cartesian product attains the minimum at the low endpoints of
    /// `x₀` and `x₂` and the high endpoint of `x₁`, and the maximum at the
    /// opposite corners. The signed extrema can lie outside the count range.
    pub fn from_bands(bands: [RangeInclusive<u64>; 3]) -> Option<Self> {
        if bands.iter().any(RangeInclusive::is_empty) {
            return None;
        }
        let [(old_lo, old_hi), (mid_lo, mid_hi), (new_lo, new_hi)] = bands.map(|band| {
            let (lo, hi) = band.into_inner();
            (i128::from(lo), i128::from(hi))
        });
        Some(Self {
            low: old_lo - 3 * mid_hi + 3 * new_lo,
            high: old_hi - 3 * mid_lo + 3 * new_hi,
        })
    }

    /// Attained minimum and maximum zero-jerk counts. An integer between
    /// them need not be attainable.
    pub fn centers(self) -> (i128, i128) {
        (self.low, self.high)
    }

    /// Largest sampled third-difference magnitude for this exact next count.
    /// Distance from `next` is maximized at an attained endpoint.
    pub fn worst(self, next: u64) -> u128 {
        let next = i128::from(next);
        next.abs_diff(self.low).max(next.abs_diff(self.high))
    }

    /// All legal counts whose sampled jerk magnitude is at most `cap` for
    /// every history in the bands. Returns `None` if there is no such count.
    /// Both endpoints must be within `cap` of the count, so the robust bound
    /// is the intersection of `legal` with `[high - cap, low + cap]`.
    pub fn admissible(self, legal: RangeInclusive<u64>, cap: u128) -> Option<RangeInclusive<u64>> {
        if legal.is_empty() {
            return None;
        }
        // For M = u64::MAX, c is in [-3M, 4M], and y in [0, M].
        // Thus no magnitude exceeds 4M; bound cap before casting.
        let cap = cap.min(MAX_JERK) as i128;
        let lo = i128::from(*legal.start()).max(self.high - cap);
        let hi = i128::from(*legal.end()).min(self.low + cap);
        // A nonempty intersection is already inside the u64 legal range.
        if lo <= hi {
            Some(lo as u64..=hi as u64)
        } else {
            None
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn third([a, b, c, d]: [u64; 4]) -> i128 {
        let [a, b, c, d] = [a, b, c, d].map(i128::from);
        let [u, v, w] = [b - a, c - b, d - c];
        (w - v) - (v - u)
    }

    #[test]
    fn every_small_band_and_legal_interval() {
        let bands = || (0..=3).flat_map(|lo| (lo..=3).map(move |hi| lo..=hi));
        for a in bands() {
            for b in bands() {
                for c in bands() {
                    let read = Jerk::from_bands([a.clone(), b.clone(), c.clone()]).unwrap();
                    let mut low = i128::MAX;
                    let mut high = i128::MIN;
                    let mut worst = [0; 6];
                    for x in a.clone() {
                        for y in b.clone() {
                            for z in c.clone() {
                                let center = -third([x, y, z, 0]);
                                low = low.min(center);
                                high = high.max(center);
                                for (next, magnitude) in worst.iter_mut().enumerate() {
                                    *magnitude = (*magnitude)
                                        .max(third([x, y, z, next as u64]).unsigned_abs());
                                }
                            }
                        }
                    }
                    assert_eq!(read.centers(), (low, high));
                    assert_eq!(worst, core::array::from_fn(|y| read.worst(y as u64)));
                    for lo in 0..6 {
                        for hi in lo..6 {
                            for cap in 0..=17 {
                                let fits = (lo..=hi).filter(|&y| worst[y as usize] <= cap);
                                assert!(
                                    read.admissible(lo..=hi, cap).into_iter().flatten().eq(fits)
                                );
                            }
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn inverted_disjoint_and_wide() {
        let inverted = RangeInclusive::new(1, 0);
        assert_eq!(Jerk::from_bands([0..=0, inverted.clone(), 0..=0]), None);
        let hole = Jerk::from_bands([0..=0, 0..=1, 3..=3]).unwrap();
        let centers = [0, 1].map(|middle| -third([0, middle, 3, 0]));
        assert_eq!(centers, [9, 6]);
        assert_eq!(hole.centers(), (6, 9));
        assert_eq!(hole.admissible(0..=10, 0), None);
        assert_eq!(hole.admissible(0..=10, 2), Some(7..=8));
        assert_eq!(hole.admissible(inverted, u128::MAX), None);

        let max = u64::MAX;
        let wide = Jerk::from_bands([0..=max, 0..=max, 0..=max]).unwrap();
        assert_eq!(
            wide.centers(),
            (-third([0, max, 0, 0]), -third([max, 0, max, 0]))
        );
        let limit = third([0, max, 0, max]).unsigned_abs();
        assert_eq!(wide.worst(max), limit);
        assert_eq!(wide.worst(0), limit);
        assert_eq!(wide.admissible(0..=max, limit - 1), Some(1..=max - 1));
        assert_eq!(wide.admissible(0..=max, u128::MAX), Some(0..=max));
        let zero = Jerk::from_bands([0..=0, 0..=0, 0..=0]).unwrap();
        assert_eq!(zero.admissible(0..=max, 0), Some(0..=0));
        let negative = Jerk::from_bands([0..=0, max..=max, 0..=0]).unwrap();
        assert_eq!(
            negative.admissible(0..=max, 3 * u128::from(max)),
            Some(0..=0)
        );
    }
}
