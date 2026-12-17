//! Price one modeled readiness path; neither the ledger nor its bill is a capacity receipt.
//!
//! Read the [cost proof](#host-cost-1) and the [deadline counterexample](#host-floor-1).
//! In a Morph checkout, compare policies on generated workloads:
//! `cargo run --locked --offline --features experimental --example readiness`.
//! See `docs/research/coordination/readiness.md` for the model and decision rules.
//!
//! ## HOST-COST-1
//! Counts in the ordered basis `(read, predicate, idle, warm, serving, wait, move)`
//! and prices in its reciprocal basis must describe the **same** units on every path.
//! Both counts and nonnegative prices are exact integers. In the real extension
//! with orthogonal basis vectors of nonzero lengths, the scalar part of the
//! product of a cost vector and its dual price vector is the ordinary dot product:
//! `scalar(e_i * e^j) = δ_i^j`. A passive change of unit multiplies a component
//! by `k` and divides its unit price by `k`; the bill is unchanged where both are
//! representable. For disjoint compatible path segments, distributivity gives
//! `bill(v + w) = bill(v) + bill(w)` under fixed prices; [`Work::join`] and
//! [`Work::bill`] refuse unrepresentable totals.
//!
//! ## HOST-FLOOR-1
//! On-demand FIFO replay of offers `[0,1,3,0]` and `[0,2,1,1]` yields the
//! same seven totals, but waits `[1,1,2,3]` and `[1,2,2,2]`: two versus
//! three jobs wait longer than one minute. The grade-one work vectors are
//! equal, so no reader of that vector, geometric or otherwise, can recover
//! this deadline count. Keep it separately if it is an acceptance criterion.
//!
//! ```
//! use morph::experimental::readiness::Work;
//! let sample = Work { waits: 1, moves: 2, ..Work::default() };
//! assert_eq!(sample.bill(&[0, 0, 0, 0, 0, 16, 64]), Some(144));
//! let too_large = Work { waits: u64::MAX, ..Work::default() };
//! assert!(too_large.join(sample).is_none()); // no wrapped ledger
//! ```

/// Counts for disjoint events; worker and job durations must use one declared time unit.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct Work {
    pub reads: u64,
    pub predicates: u64,
    pub idle: u64,
    pub warm: u64,
    pub serving: u64,
    pub waits: u64,
    pub moves: u64,
}

impl Work {
    /// Concatenate two disjoint path segments. The caller owns the boundary state.
    pub fn join(self, other: Self) -> Option<Self> {
        Some(Self {
            reads: self.reads.checked_add(other.reads)?,
            predicates: self.predicates.checked_add(other.predicates)?,
            idle: self.idle.checked_add(other.idle)?,
            warm: self.warm.checked_add(other.warm)?,
            serving: self.serving.checked_add(other.serving)?,
            waits: self.waits.checked_add(other.waits)?,
            moves: self.moves.checked_add(other.moves)?,
        })
    }

    /// Contract with prices per read, predicate, idle, warm, serving, wait and move.
    /// Returns no bill on overflow. No normalization, score or action is implicit.
    pub fn bill(self, prices: &[u64; 7]) -> Option<u128> {
        [
            self.reads,
            self.predicates,
            self.idle,
            self.warm,
            self.serving,
            self.waits,
            self.moves,
        ]
        .into_iter()
        .zip(prices)
        .try_fold(0u128, |acc, (n, &p)| {
            acc.checked_add(u128::from(n) * u128::from(p))
        })
    }
}
