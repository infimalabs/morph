//! Bound the contrast of one fixed binary qubit measurement without fitting a
//! state or taking a floating-point square root.

use core::{num::NonZeroU32, ops::RangeInclusive};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Refusal {
    /// A probability interval is empty or outside the common denominator.
    InvalidInterval,
    /// No fixed binary effect can fit the supplied intervals.
    IncompatibleReads,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Bounds {
    /// Bounds on the midpoint of the event probabilities, in units of
    /// `1 / (2 * denominator)`.
    pub doubled_midpoint: RangeInclusive<u64>,
    /// Bounds on the squared maximum probability difference between any two
    /// input states, in units of `1 / denominator²`.
    pub squared_contrast: RangeInclusive<u128>,
}

/// Pass three `[positive, negative]` pairs for orthogonal Pauli axes. Each
/// range encloses the probability numerator for the same fixed event, using
/// `denominator` for all six. The caller owns calibration and simultaneous
/// coverage of the six intervals.
///
/// For pair differences `d`, the maximum contrast is `|d| / denominator`.
/// This checks whether at least one physical effect fits all six closed
/// intervals exactly, with no rounding or tolerance. It also encloses the
/// squared contrast, exactly for point data but not necessarily tightly for
/// intervals. The probabilities inside the intervals need not be on the
/// endpoint grid.
pub fn certify(
    denominator: NonZeroU32,
    reads: [[RangeInclusive<u32>; 2]; 3],
) -> Result<Bounds, Refusal> {
    let q = i64::from(denominator.get());
    let (mut s_min, mut s_max) = (0, 2 * q);
    let (mut d2_min, mut d2_max) = (0, 0);
    let mut axes = [(0, 0); 3];
    for ([positive, negative], axis) in reads.into_iter().zip(&mut axes) {
        if positive.is_empty()
            || negative.is_empty()
            || i64::from(*positive.end()) > q
            || i64::from(*negative.end()) > q
        {
            return Err(Refusal::InvalidInterval);
        }
        let (p_min, p_max) = (i64::from(*positive.start()), i64::from(*positive.end()));
        let (n_min, n_max) = (i64::from(*negative.start()), i64::from(*negative.end()));
        s_min = s_min.max(p_min + n_min);
        s_max = s_max.min(p_max + n_max);
        *axis = (p_min.max(n_min), p_max.min(n_max));
        let (lo, hi) = (p_min - n_max, p_max - n_min);
        let a = u128::from(lo.unsigned_abs());
        let b = u128::from(hi.unsigned_abs());
        let near = if lo <= 0 && hi >= 0 { 0 } else { a.min(b) };
        let far = a.max(b);
        d2_min += near * near;
        d2_max += far * far;
    }
    if s_min > s_max {
        return Err(Refusal::IncompatibleReads);
    }
    // The two effect eigenvalues must both lie in [0, 1].
    let center = q.clamp(s_min, s_max);
    let cap = center.min(2 * q - center) as u128;
    let d2_max = d2_max.min(cap * cap);
    if d2_min > d2_max || !fits_effect(q, s_min, s_max, axes) {
        return Err(Refusal::IncompatibleReads);
    }
    Ok(Bounds {
        doubled_midpoint: s_min as u64..=s_max as u64,
        squared_contrast: d2_min..=d2_max,
    })
}

fn fits_effect(q: i64, lo: i64, hi: i64, axes: [(i64, i64); 3]) -> bool {
    let square = |x: i64| i128::from(x).pow(2);
    let fits = |s: i64| {
        let needed: i128 = axes
            .iter()
            .map(|&(a, b)| square(0.max(2 * a - s).max(s - 2 * b)))
            .sum();
        needed <= square(s.min(2 * q - s))
    };
    if fits(lo) || (hi != lo && fits(hi)) {
        return true;
    }
    if lo == hi {
        return false;
    }

    // The nearest allowed difference on each axis has magnitude
    // max(0, 2a-s, s-2b). Its active line and the physical cap change only
    // at these cuts. Each segment therefore has a quadratic gap.
    let clamp = |s: i64| s.clamp(lo, hi);
    let mut cuts = [lo, hi, clamp(q), lo, lo, lo, lo, lo, lo];
    for ((a, b), cut) in axes.into_iter().zip(cuts[3..].chunks_exact_mut(2)) {
        cut[0] = clamp(if a <= b { 2 * a } else { a + b });
        cut[1] = clamp(if a <= b { 2 * b } else { a + b });
    }
    cuts.sort_unstable();
    for cut in cuts.windows(2) {
        let (left, right) = (cut[0], cut[1]);
        if left == right {
            continue;
        }
        if right != hi && fits(right) {
            return true;
        }
        // Select each active line at the segment midpoint, without division.
        // If the gap is convex, its derivative divided by two is A*s+B.
        let twice_middle = left + right;
        let mut a = -1;
        let mut b = if twice_middle > 2 * q { 2 * q } else { 0 };
        for (lower, upper) in axes {
            let falling = 4 * lower - twice_middle;
            let rising = twice_middle - 4 * upper;
            if falling > 0 && falling >= rising {
                a += 1;
                b -= 2 * lower;
            } else if rising > 0 {
                a += 1;
                b -= 2 * upper;
            }
        }
        // A positive A is 1 or 2, and B is even: the vertex is integral
        // in sum units, even though the corresponding probabilities may not be.
        if a > 0 {
            let vertex = -b / a;
            if left < vertex && vertex < right && fits(vertex) {
                return true;
            }
        }
    }
    false
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::vec::Vec;

    #[test]
    fn a_quiet_hub_and_a_constant_background_have_no_contrast() {
        let q = NonZeroU32::new(20).unwrap();
        for background in [0, 7] {
            let bounds = certify(
                q,
                core::array::from_fn(|_| [background..=background, background..=background]),
            )
            .unwrap();
            assert_eq!(
                bounds.doubled_midpoint,
                u64::from(2 * background)..=u64::from(2 * background)
            );
            assert_eq!(bounds.squared_contrast, 0..=0);
        }
    }

    #[test]
    fn strongest_direction_can_lie_between_axes() {
        let q = NonZeroU32::new(20).unwrap();
        let bounds = certify(q, [[13..=13, 7..=7], [10..=10, 10..=10], [14..=14, 6..=6]]).unwrap();
        // The measured differences are 0.3 and 0.4; the strongest pair is
        // along ±(3/5, 0, 4/5) with event probabilities 0.75 and 0.25.
        assert_eq!(bounds.squared_contrast, 100..=100);
        assert_eq!(bounds.doubled_midpoint, 20..=20);
    }

    #[test]
    fn interval_data_distinguish_a_guaranteed_contrast_from_unresolved() {
        let q = NonZeroU32::new(20).unwrap();
        let bounds = certify(q, [[12..=14, 6..=8], [10..=10, 10..=10], [13..=15, 5..=7]]).unwrap();
        assert_eq!(bounds.squared_contrast, 52..=164);
        let unresolved =
            certify(q, [[9..=11, 9..=11], [9..=11, 9..=11], [9..=11, 9..=11]]).unwrap();
        assert_eq!(unresolved.squared_contrast, 0..=12);
        let dim = certify(q, [[0..=1, 0..=1], [0..=1, 0..=1], [0..=1, 0..=1]]).unwrap();
        assert_eq!(dim.squared_contrast, 0..=3);
    }

    #[test]
    fn rejects_invalid_or_incompatible_data_instead_of_certifying_blindness() {
        let q = NonZeroU32::new(20).unwrap();
        for bad in [RangeInclusive::new(8, 7), 0..=21] {
            assert_eq!(
                certify(q, [[bad, 10..=10], [10..=10, 10..=10], [10..=10, 10..=10]]),
                Err(Refusal::InvalidInterval)
            );
        }
        // Constant-at-one values on one axis and constant-at-zero on another.
        assert_eq!(
            certify(q, [[20..=20, 20..=20], [0..=0, 0..=0], [10..=10, 10..=10]]),
            Err(Refusal::IncompatibleReads)
        );
        // Common midpoint, but no effect can distinguish X, Y and Z perfectly.
        assert_eq!(
            certify(q, [[20..=20, 0..=0], [20..=20, 0..=0], [20..=20, 0..=0]]),
            Err(Refusal::IncompatibleReads)
        );
    }

    #[test]
    fn maximum_denominator_keeps_the_physical_contrast_cap_exact() {
        let n = u32::MAX;
        let q = NonZeroU32::new(n).unwrap();
        let bounds = certify(q, [[0..=n, 0..=n], [0..=n, 0..=n], [n..=n, 0..=0]]).unwrap();
        let square = u128::from(n).pow(2);
        assert_eq!(bounds.squared_contrast, square..=square);
        assert_eq!(bounds.doubled_midpoint, u64::from(n)..=u64::from(n));
    }

    #[test]
    fn shared_sum_can_force_an_impossible_contrast_or_an_interior_tangency() {
        let q = NonZeroU32::new(8).unwrap();
        let pair = [1..=6, 0..=1];
        // The old independent lower bounds (0 and 1) are below their caps.
        // At s=6 the first box just fits, with d=(4,4,2). Neither endpoint
        // nor any piece boundary fits it.
        assert!(certify(q, [pair.clone(), pair.clone(), [4..=4, 0..=4]]).is_ok());
        assert_eq!(
            certify(q, [pair.clone(), pair, [5..=5, 0..=4]]),
            Err(Refusal::IncompatibleReads)
        );
    }

    #[test]
    fn a_fixed_effect_can_require_off_grid_probabilities() {
        let q = NonZeroU32::new(1).unwrap();
        let bounds = certify(q, [[1..=1, 0..=0], [0..=1, 0..=1], [0..=1, 0..=1]]).unwrap();
        // The first pair saturates the cap. The other probabilities must
        // both be 1/2 on both axes, although the endpoint grid has only 0,1.
        assert_eq!(bounds.doubled_midpoint, 1..=1);
        assert_eq!(bounds.squared_contrast, 1..=1);
    }

    #[test]
    fn agrees_with_enumerated_physical_effects_on_small_boxes() {
        let q = NonZeroU32::new(2).unwrap();
        let ranges = [0..=0, 0..=1, 0..=2, 1..=1, 1..=2, 2..=2];
        let mut physical = Vec::new();
        // Probabilities in half-endpoint units; directly enumerate
        // (p_x,p_y,p_z) and shared sum, with n_i = sum - p_i.
        for sum in 0_i32..=8 {
            let cap = sum.min(8 - sum).pow(2);
            for x in 0..=4 {
                for y in 0..=4 {
                    for z in 0..=4 {
                        let p = [x, y, z];
                        let n = p.map(|value| sum - value);
                        let contrast: i32 = p.iter().map(|value| (2 * value - sum).pow(2)).sum();
                        if n.iter().all(|value| (0..=4).contains(value)) && contrast <= cap {
                            physical.push(core::array::from_fn::<_, 3, _>(|i| {
                                [p[i] as u32, n[i] as u32]
                            }));
                        }
                    }
                }
            }
        }
        for mut box_number in 0..ranges.len().pow(6) {
            let reads = core::array::from_fn(|_| {
                core::array::from_fn(|_| {
                    let range = ranges[box_number % ranges.len()].clone();
                    box_number /= ranges.len();
                    range
                })
            });
            let feasible = physical.iter().any(|effect| {
                effect.iter().zip(&reads).all(|(pair, bounds)| {
                    pair.iter()
                        .zip(bounds)
                        .all(|(p, range)| (2 * range.start()..=2 * range.end()).contains(p))
                })
            });
            assert_eq!(certify(q, reads.clone()).is_ok(), feasible, "{reads:?}");
        }
    }
}
