//! Shares of one whole: a pair from log odds, or ordered parts from weights.
//! Keeping the log odds or the weights preserves information that disappears
//! when shares are rounded for display or allocation.

#[cfg(feature = "std")]
mod drift;
#[cfg(feature = "std")]
pub use drift::PrefixDrift;

mod integer;
pub use integer::{GOLDEN, IntegerWeights, PLASTIC};

use crate::partition::Partition;

#[cfg(feature = "std")]
use crate::LogScale;

/// Fractions `[first, second]` with the given odds first / second. The array
/// can be borrowed by [`Weights::of`]. Compute the smaller tail directly,
/// even if its complement rounds to one. An extreme tail can round to zero.
#[cfg(feature = "std")]
pub fn shares(odds: LogScale) -> [f64; 2] {
    let x = odds.ln();
    let tail = (-x.abs()).exp();
    let smaller = tail / (1.0 + tail);
    let larger = 1.0 - smaller;
    if x < 0.0 {
        [smaller, larger]
    } else {
        [larger, smaller]
    }
}

/// First share minus second: the hyperbolic tangent of half the log odds, in
/// [-1, 1]. Zero is the even split, and inverting the odds changes the sign.
/// Avoids cancellation near even: log odds `1e-20` gives `5e-21`, where
/// subtracting the shares gives zero. The smallest subnormal log odds round
/// to zero on halving; extreme odds saturate at -1 or 1.
#[cfg(feature = "std")]
pub fn margin(odds: LogScale) -> f64 {
    (0.5 * odds.ln()).tanh()
}

/// Log odds from a margin in (-1, 1): twice its inverse hyperbolic tangent.
/// Zero gives identity; NaN or a margin at or beyond either endpoint returns `None`. This is the
/// real inverse of [`margin`]; round-trip error in log odds is at most
/// `1e-15` in tests of the nine named ratios, not for arbitrary saturated odds.
#[cfg(feature = "std")]
pub fn from_margin(margin: f64) -> Option<LogScale> {
    LogScale::from_ln(2.0 * margin.atanh())
}

/// Recover log odds from any two finite, strictly positive weights. This
/// accepts an ordered share pair or the raw weights before normalization.
/// A rounded zero tail cannot recover finite odds. A rounded positive tail
/// recovers the odds of the supplied numbers, up to floating-point rounding.
#[cfg(feature = "std")]
pub fn from_weights(first: f64, second: f64) -> Option<LogScale> {
    if !(first.is_finite() && second.is_finite() && first > 0.0 && second > 0.0) {
        return None;
    }
    let (lo, hi) = (first.min(second), first.max(second));
    let magnitude = if hi - lo <= lo {
        // Subtraction is exact when the positive operands are within a factor of two.
        ((hi - lo) / lo).ln_1p()
    } else {
        let ratio = hi / lo;
        if ratio.is_finite() {
            ratio.ln()
        } else {
            hi.ln() - lo.ln()
        }
    };
    Some(LogScale(if first < second {
        -magnitude
    } else {
        magnitude
    }))
}

/// Ordered parts of one whole by nonnegative weight, borrowed from the host.
/// Order is part of the value: cuts and ends follow it, and splitting the same
/// weights under a different grouping gives different parts.
/// Proof card `CORE.WEIGHTS` (`docs/proofs/weights.md`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Weights<'a> {
    parts: &'a [f64],
    total: f64,
}

impl<'a> Weights<'a> {
    /// Accept finite nonnegative weights whose sum is positive and finite.
    pub fn of(parts: &'a [f64]) -> Option<Self> {
        let mut total = 0.0;
        for &part in parts {
            if !(part >= 0.0 && part.is_finite()) {
                return None;
            }
            total += part;
        }
        (total > 0.0 && total.is_finite()).then_some(Self { parts, total })
    }

    /// Right edge of each part as a share of the whole. Edges never decrease
    /// and the last is exactly one; a zero weight repeats the edge before it.
    /// The sums and division use binary64, so these are represented shares,
    /// not necessarily the exact ratios of the input weights.
    pub fn cuts(self) -> impl Iterator<Item = f64> + 'a {
        let mut running = 0.0;
        self.parts.iter().map(move |&part| {
            running += part;
            running / self.total
        })
    }

    /// Exclusive end of each part in whole units of `total`. Ends never
    /// decrease and the last is exactly `total`, so the parts conserve it.
    /// Multiply the cut returned by [`Self::cuts`] by the original integer
    /// total exactly, then round once to the nearest integer, ties to even.
    /// This preserves the whole, not the original weights.
    pub fn ends(self, total: u64) -> impl Iterator<Item = u64> + 'a {
        self.cuts().map(move |cut| whole_units(cut, total))
    }

    /// Write the same ends as [`Self::ends`] into caller storage and borrow
    /// them as a partition. A length other than one slot per weight returns
    /// `None` without writing anything.
    pub fn partition<'buf>(self, total: u64, buffer: &'buf mut [u64]) -> Option<Partition<'buf>> {
        partition(self.ends(total), self.parts.len(), buffer)
    }
}

fn partition(
    ends: impl Iterator<Item = u64>,
    count: usize,
    buffer: &mut [u64],
) -> Option<Partition<'_>> {
    if buffer.len() != count {
        return None;
    }
    for (slot, end) in buffer.iter_mut().zip(ends) {
        *slot = end;
    }
    Some(Partition::from_ordered(buffer))
}

// `cut` is a finite binary64 in [0, 1]. Its 53-bit significand times any
// 64-bit total fits in 117 bits. No float conversion of `total` is needed.
pub(crate) fn whole_units(cut: f64, total: u64) -> u64 {
    if cut == 1.0 {
        return total;
    }
    let bits = cut.to_bits();
    let exponent = bits >> 52;
    if exponent < 1023 - 65 {
        return 0; // Even u64::MAX times a cut below 2^-65 is less than 1/2.
    }
    let significand = (1 << 52) | (bits & ((1 << 52) - 1));
    let product = u128::from(significand) * u128::from(total);
    let shift = 1023 + 52 - exponent;
    let floor = product >> shift;
    let half = (floor << shift) + (1 << (shift - 1));
    floor as u64 + u64::from(product > half || (product == half && floor & 1 == 1))
}

#[cfg(test)]
mod tests {
    use super::Weights;
    use std::vec::Vec;

    fn cuts(parts: &[f64]) -> Vec<f64> {
        Weights::of(parts).unwrap().cuts().collect()
    }

    fn ends(parts: &[f64], total: u64) -> Vec<u64> {
        Weights::of(parts).unwrap().ends(total).collect()
    }

    #[test]
    fn partition_preserves_the_buffer_on_length_refusal() {
        let floats = Weights::of(&[0.0, 1.0, 1.0, 0.0]).unwrap();
        let integers = super::IntegerWeights::of(&[0, 1, 1, 0]).unwrap();
        let mut short = [9; 3];
        let mut long = [7; 5];
        assert!(floats.partition(5, &mut short).is_none());
        assert!(integers.partition(5, &mut short).is_none());
        assert_eq!(short, [9; 3]);
        assert!(floats.partition(5, &mut long).is_none());
        assert!(integers.partition(5, &mut long).is_none());
        assert_eq!(long, [7; 5]);
    }

    #[test]
    fn partition_preserves_rounded_empty_cells_and_total() {
        let floats = Weights::of(&[0.0, 1.0, 1.0, 0.0]).unwrap();
        let integers = super::IntegerWeights::of(&[0, 1, 1, 0]).unwrap();
        for (total, cut) in [(0, 0), (5, 2), (u64::MAX, 1 << 63)] {
            let mut a = [9; 4];
            let mut b = [9; 4];
            for view in [
                floats.partition(total, &mut a).unwrap(),
                integers.partition(total, &mut b).unwrap(),
            ] {
                assert_eq!(view.total(), total);
                assert_eq!(view.range(0), Some(0..0));
                assert_eq!(view.range(1), Some(0..cut));
                assert_eq!(view.range(2), Some(cut..total));
                assert_eq!(view.range(3), Some(total..total));
                assert_eq!(view.locate(0), (total != 0).then_some((1, 0)));
                assert_eq!(view.locate(total), None);
            }
            assert_eq!(a, [0, cut, total, total]);
            assert_eq!(b, a);
        }
    }

    #[test]
    fn weights_cut_one_whole_in_order() {
        for bad in [
            &[][..],
            &[0.0, 0.0],
            &[1.0, -1e-300],
            &[1.0, f64::NAN],
            &[1.0, f64::INFINITY],
            &[f64::MAX, f64::MAX],
        ] {
            assert!(Weights::of(bad).is_none(), "{bad:?}");
        }
        // Two weights cut where the binary split of their odds does.
        #[cfg(feature = "std")]
        for charge in [1.0, 2.0] {
            let odds = crate::cubic::CubicStep::new(charge, crate::cubic::Orientation::Forward)
                .unwrap()
                .scale();
            let pair = cuts(&[odds.factor().unwrap(), 1.0]);
            assert!((pair[0] - super::shares(odds)[0]).abs() <= f64::EPSILON);
            assert_eq!(pair[1], 1.0);
        }
        assert_eq!(
            cuts(&[0.0, 3.0, 0.0, 1.0, 0.0]),
            [0.0, 0.75, 0.75, 1.0, 1.0]
        );
        // The last edge is exactly one however the running sum rounded.
        let edges = cuts(&[0.1, 0.2, 0.3, 1e-30, 0.7, f64::MIN_POSITIVE]);
        assert!(edges.windows(2).all(|pair| pair[0] <= pair[1]));
        assert_eq!(edges.last(), Some(&1.0));
    }

    #[test]
    fn ends_conserve_whole_units() {
        // Two equal shares of three slots, rounded separately, would hand out four.
        assert_eq!(ends(&[1.0, 1.0], 3), [2, 3]);
        // Half of 13,457 bytes by measure is 6,728, wherever half by count falls.
        assert_eq!(ends(&[1.0, 1.0], 13_457), [6_728, 13_457]);
        // Fourteen processors over four equal lanes: ties go to the even boundary.
        assert_eq!(ends(&[1.0; 4], 14), [4, 7, 10, 14]);
        assert_eq!(ends(&[0.0, 2.0, 0.0, 1.0, 0.0], 9), [0, 6, 6, 9, 9]);
        assert_eq!(ends(&[1.0, 1.0, 1.0], 0), [0, 0, 0]);

        // Power-of-two sums make the rational oracle exact for the *cut*,
        // independently of how the implementation multiplies and rounds.
        let mut state = 0x9E37_79B9_7F4A_7C15_u64;
        let mut next = |bound: u64| {
            state = state
                .wrapping_mul(6_364_136_223_846_793_005)
                .wrapping_add(1_442_695_040_888_963_407);
            (state >> 33) % bound
        };
        for _ in 0..2_000 {
            let mut integers: Vec<u64> = (0..=next(12)).map(|_| next(1 << 20)).collect();
            let sum: u64 = integers.iter().sum();
            if sum == 0 {
                continue;
            }
            integers.push(sum.next_power_of_two() - sum);
            let sum = u128::from(sum.next_power_of_two());
            let total = (next(1 << 30) << 34) | (next(1 << 30) << 4) | next(16);
            let parts: Vec<f64> = integers.iter().map(|&weight| weight as f64).collect();
            let mut running = 0_u128;
            for (end, weight) in ends(&parts, total).into_iter().zip(&integers) {
                running += u128::from(*weight);
                let exact = 2 * u128::from(total) * running;
                assert!((2 * u128::from(end) * sum).abs_diff(exact) <= sum);
            }
        }

        // Past binary64 integer precision the parts still conserve the whole.
        for total in [u64::MAX, u64::MAX - 1, (1 << 53) + 1] {
            let landed = ends(&[3.0, 0.0, 1.0, 1e-9, 2.0, 0.0], total);
            assert!(landed.windows(2).all(|pair| pair[0] <= pair[1]));
            assert_eq!(landed.last(), Some(&total));
        }
    }

    #[test]
    fn represented_ends_match_nearest_rational_grid_point() {
        // At most four weights in 0..=3: each positive cut is >= 1/12,
        // hence its binary64 value is an exact integer multiple of 2^-56.
        const DEN: u64 = 1 << 56;
        for n in 1..=4 {
            for code in 1..4_usize.pow(n) {
                let parts: Vec<_> = (0..n).map(|i| ((code >> (2 * i)) & 3) as f64).collect();
                let view = Weights::of(&parts).unwrap();
                for budget in 0..=12 {
                    for (cut, end) in view.cuts().zip(view.ends(budget)) {
                        let target = (cut * DEN as f64) as u64 * budget;
                        let nearest = (0..=budget)
                            .min_by_key(|&k| ((k * DEN).abs_diff(target), k % 2))
                            .unwrap();
                        assert_eq!(end, nearest, "{parts:?}, {budget}, {cut}");
                    }
                }
            }
        }
    }

    #[test]
    fn rounding_a_parent_again_moves_the_pixel() {
        let root = ends(&[2.0, 1.0, 2.0], 1);
        assert_eq!(root, [0, 1, 1]); // B owns the pixel
        let ab = ends(&[3.0, 2.0], 1)[0];
        assert_eq!(root[1] - root[0], ab);
        assert_eq!(ends(&[2.0, 1.0], ab), [1, 1]); // rounding in AB hands it to A
    }

    #[test]
    fn ends_round_the_represented_cut_once() {
        // 5/6 rounds up in binary64. Three times that cut is *above* 2.5.
        assert_eq!(ends(&[5.0, 1.0], 3), [3, 3]);
        // The represented 3/22 is below the rational tie at 7.5 units.
        assert_eq!(ends(&[3.0, 19.0], 55), [7, 55]);
        assert_eq!(ends(&[3.0, 1.0], u64::MAX), [(3 << 62) - 1, u64::MAX]);
        let threshold = 2_f64.powi(-65);
        for (cut, expected) in [(threshold, 0), (threshold.next_up(), 1)] {
            assert_eq!(ends(&[cut, 1.0], u64::MAX), [expected, u64::MAX]);
        }
    }
}
