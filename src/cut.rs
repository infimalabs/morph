//! The action of a ratio on a cut position.
//!
//! A cut in an ordered whole holds one share of it under each measure. When
//! the share remaining beyond the cut under one measure is a power of the
//! share remaining under another, that power carries the cut from the first
//! measure to the second. With the power held as a [`LogScale`] this is a
//! group action on [0, 1]: the identity fixes every cut, composing powers
//! composes transports, and the inverse power undoes one. Survival analysis
//! knows the family as proportional hazards, or Lehmann alternatives.
//! Conjugating by the reflection `t -> 1 - t` gives the plain power `t^g`.

use crate::LogScale;
use std::vec::Vec;

/// Monotone transport of a cut: `1 - (1 - share)^g`, with `g` the factor of
/// `power`. In real arithmetic this is an increasing bijection of [0, 1] for
/// every power. The endpoints and the identity are exact in binary64. For
/// interior cuts, rounding can erase the inverse: at power 64, even 0.5
/// rounds to 1. On the grid `k/64` (`k = 0..=64`), tests bound absolute error
/// by `1e-13` for composition, inversion and half-step subdivision of the
/// named powers. This is not a uniform error bound over all powers and cuts.
///
/// Returns `None` for an invalid share or, at an interior cut only, a
/// power whose [`LogScale::factor`] is not finite and positive in binary64.
pub fn transport(share: f64, power: LogScale) -> Option<f64> {
    if !(0.0..=1.0).contains(&share) {
        return None;
    }
    if share == 0.0 || share == 1.0 || power == LogScale::IDENTITY {
        return Some(share);
    }
    Some(raised(share, power.factor()?))
}

/// `1 - (1 - share)^factor` at an interior share.
#[inline]
fn raised(share: f64, factor: f64) -> f64 {
    -(factor * (-share).ln_1p()).exp_m1()
}

/// Consecutive steps acting on the same side of a cut.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Run {
    /// Composition of the full steps, in input order.
    pub whole: LogScale,
    /// Fraction of `whole` applied by the chain.
    pub part: LogScale,
    /// Whether this run acts on the cut rather than on its complement.
    pub reflected: bool,
}

/// An ordered cut transport, prepared once for use on multiple cuts.
///
/// # Can two shards return by a deadline?
///
/// Start two copies of each shard together. Assume all four read times
/// are independent with the same distribution. At each deadline, carry
/// the probability of finishing, **not** the milliseconds. With `elapsed`
/// set to 1, `(two, false)` takes the first of two replies (both must miss
/// to miss); `(two, true)` waits for both (both must hit to hit).
///
/// ```
/// use morph::{LogScale, cut::Chain};
///
/// // This model gives the four entries equal weight, including the tie.
/// let on_time = |ms: u32| [10, 20, 50, 50].into_iter().filter(|&t| t <= ms).count() as f64 / 4.0;
/// let two = LogScale::from_factor(2.0).unwrap();
/// let first = (two, false);
/// let both = (two, true);
/// let mixed = Chain::new([first, both], 1.0).unwrap(); // fastest copy of each shard
/// let paired = Chain::new([both, first], 1.0).unwrap(); // fastest complete replica
/// let meets = |plan: &Chain, ms| plan.carry(on_time(ms)).unwrap() >= 0.55;
/// let deadline = |plan: &Chain| [10, 20, 50].into_iter().find(|&ms| meets(plan, ms));
/// assert_eq!(deadline(&mixed), Some(20));
/// assert_eq!(deadline(&paired), Some(50));
///
/// // Work backwards from the service target: undo the last step first.
/// let required = Chain::new([(two.inverse(), true), (two.inverse(), false)], 1.0).unwrap();
/// let per_read = required.carry(0.55).unwrap();
/// assert!(on_time(10) < per_read && per_read < on_time(20));
/// ```
///
/// Mix only if the shards are compatible. With one common delay for all
/// four reads, both plans finish with the single-read probability instead.
#[derive(Clone, Debug, PartialEq)]
pub struct Chain {
    runs: Vec<Run>,
    /// The factor of each run's part, or `None` where binary64 cannot hold
    /// it: materialized once, not for every cut carried.
    factors: Vec<Option<f64>>,
}

impl Chain {
    /// Group adjacent `(power, reflected)` steps, then apply `elapsed` of
    /// each run. An invalid fraction, log overflow or refused fraction
    /// returns `None`. No steps means identity.
    pub fn new(steps: impl IntoIterator<Item = (LogScale, bool)>, elapsed: f64) -> Option<Self> {
        if !(0.0..=1.0).contains(&elapsed) {
            return None;
        }
        let mut runs: Vec<Run> = Vec::new();
        for (power, reflected) in steps {
            match runs.last_mut() {
                Some(run) if run.reflected == reflected => run.whole = run.whole.compose(power)?,
                _ => runs.push(Run {
                    whole: power,
                    part: power,
                    reflected,
                }),
            }
        }
        for run in &mut runs {
            run.part = run.whole.fraction(elapsed)?;
        }
        let factors = runs.iter().map(|run| run.part.factor()).collect();
        Some(Self { runs, factors })
    }

    /// Composed runs in application order, before and after subdivision.
    pub fn runs(&self) -> &[Run] {
        &self.runs
    }

    /// Whether every applied run has the identity scale.
    pub fn is_identity(&self) -> bool {
        self.runs.iter().all(|run| run.part == LogScale::IDENTITY)
    }

    /// Carry a valid cut through all runs. The reflected map is `cut^g`,
    /// evaluated directly to avoid rounding a tiny input's complement to one.
    /// Endpoints stay fixed. Interior runs require a materializable factor.
    pub fn carry(&self, mut cut: f64) -> Option<f64> {
        if !(0.0..=1.0).contains(&cut) {
            return None;
        }
        for (run, factor) in self.runs.iter().zip(&self.factors) {
            if cut == 0.0 || cut == 1.0 {
                break;
            }
            if run.part != LogScale::IDENTITY {
                let factor = (*factor)?;
                cut = if run.reflected {
                    cut.powf(factor)
                } else {
                    raised(cut, factor)
                };
            }
        }
        Some(cut)
    }

    /// Classify the movements of the quarter and three-quarter cuts.
    /// Absolute displacement below `1e-12` counts as stationary. This is
    /// a two-point reading, not a proof about the entire map.
    pub fn shape(&self) -> Option<Shape> {
        let direction = |probe| {
            let delta = self.carry(probe)? - probe;
            Some(if delta.abs() < 1e-12 {
                0
            } else {
                delta.signum() as i8
            })
        };
        Some(match (direction(0.25)?, direction(0.75)?) {
            (0, 0) => Shape::Stationary,
            (-1, 1) => Shape::Spreads,
            (1, -1) => Shape::Gathers,
            (low, high) if low + high > 0 => Shape::TowardOne,
            _ => Shape::TowardZero,
        })
    }
}

/// Directions observed at a chain's two probe cuts.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Shape {
    /// Neither probe moved beyond the resolution.
    Stationary,
    /// At least one probe moved toward one and neither toward zero.
    TowardOne,
    /// At least one probe moved toward zero and neither toward one.
    TowardZero,
    /// The lower probe moved down and the upper probe moved up.
    Spreads,
    /// The lower probe moved up and the upper probe moved down.
    Gathers,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ordered_runs_act_on_the_selected_side() {
        let two = LogScale::from_factor(2.0).unwrap();
        let chain =
            Chain::new([(two, false), (two, false), (two, true), (two, true)], 0.5).unwrap();
        assert_eq!(chain.runs()[0].whole, two.compose(two).unwrap());
        assert_eq!(chain.runs()[1].part, two);
        assert!((chain.carry(0.5).unwrap() - 0.5625).abs() < 1e-15);
        assert_eq!(chain.shape(), Some(Shape::Spreads));
        let reversed = Chain::new([(two, true), (two, false)], 1.0).unwrap();
        assert!((reversed.carry(0.5).unwrap() - 0.4375).abs() < 1e-15);
        assert_eq!(reversed.shape(), Some(Shape::Spreads));
        let inverse = two.inverse();
        let gathers = Chain::new([(inverse, true), (inverse, false)], 1.0).unwrap();
        assert_eq!(gathers.shape(), Some(Shape::Gathers));
        for (reflected, shape) in [(false, Shape::TowardOne), (true, Shape::TowardZero)] {
            let run = Chain::new([(two, reflected)], 1.0).unwrap();
            assert_eq!(run.shape(), Some(shape));
            let other = Chain::new([(two, !reflected)], 1.0).unwrap();
            assert!((run.carry(0.25).unwrap() + other.carry(0.75).unwrap() - 1.0).abs() < 1e-15);
        }
    }

    #[test]
    fn parallel_deadlines_match_joint_completions() {
        // Row = shard, column = replica. Compute completion times directly,
        // independently of the power law used by Chain.
        let finish = |[a, b, c, d]: [u32; 4]| [a.min(b).max(c.min(d)), a.max(c).min(b.max(d))];
        let times = [10, 20, 50, 50];
        let two = LogScale::from_factor(2.0).unwrap();
        for (i, join_first) in [false, true].into_iter().enumerate() {
            let steps = [(two, join_first), (two, !join_first)];
            let plan = Chain::new(steps, 1.0).unwrap();
            let undo = steps.into_iter().rev().map(|(g, side)| (g.inverse(), side));
            let required = Chain::new(undo, 1.0).unwrap().carry(0.55).unwrap();
            for ms in [0, 10, 20, 49, 50] {
                let hits = (0usize..256)
                    .filter(|&n| {
                        let trial = core::array::from_fn(|k| times[(n >> (2 * k)) & 3]);
                        finish(trial)[i] <= ms
                    })
                    .count();
                let single = times.iter().filter(|&&t| t <= ms).count() as f64 / 4.0;
                let observed = hits as f64 / 256.0;
                assert!((plan.carry(single).unwrap() - observed).abs() < 1e-14);
                assert_eq!(single >= required, observed >= 0.55);

                let shared = times.iter().filter(|&&t| finish([t; 4])[i] <= ms).count();
                assert_eq!(shared as f64 / 4.0, single);
                if ms == 20 {
                    assert_eq!(observed, [9.0 / 16.0, 7.0 / 16.0][i]);
                    assert_ne!(observed, single);
                }
            }
        }
    }

    #[test]
    fn chain_identity_and_refusals() {
        let huge = LogScale::from_ln(f64::MAX).unwrap();
        let tiny = LogScale::from_ln(f64::from_bits(1)).unwrap();
        for chain in [
            Chain::new([], 1.0).unwrap(),
            Chain::new([(huge, true), (huge.inverse(), true)], 1.0).unwrap(),
            Chain::new([(huge, true)], 0.0).unwrap(),
        ] {
            assert!(chain.is_identity());
            assert_eq!(chain.shape(), Some(Shape::Stationary));
            assert_eq!(chain.carry(1e-300), Some(1e-300));
            assert_eq!(chain.carry(-0.1), None);
            assert_eq!(chain.carry(f64::NAN), None);
        }
        assert!(Chain::new([], f64::NAN).is_none());
        assert!(Chain::new([(huge, false); 2], 0.0).is_none());
        assert!(Chain::new([(tiny, true)], 0.5).is_none());
        for reflected in [true, false] {
            let chain = Chain::new([(huge, reflected)], 1.0).unwrap();
            assert_eq!(chain.carry(0.0), Some(0.0));
            assert_eq!(chain.carry(1.0), Some(1.0));
            assert_eq!(chain.carry(1e-300), None);
            assert_eq!(chain.shape(), None);
        }
        let half = LogScale::from_factor(0.5).unwrap();
        let chain = Chain::new([(half, true)], 1.0).unwrap();
        assert_eq!(chain.carry(1e-300), Some(1e-150));
    }
}
