//! Where one more sample of a port with no law would help most.
//!
//! Inferred: model the gap by independent, zero-mean Gaussian steps of
//! variance `σ²`. Conditional on both endpoints at `a` and `b = a + L`,
//! the walk is a Gaussian bridge. Linear interpolation is its mean, and its
//! variance at tick `t` is `σ² (t − a)(b − t) / L`. Over the `L − 1`
//! unsampled ticks this sums to `σ² (L² − 1) / 6`. One sample at the middle
//! splits `L` into `h = ⌊L/2⌋` and `L − h` and removes `σ² (2h(L − h) + 1) / 6`.
//! That amount grows with `L`, and the middle removes the most of any tick.
//!
//! `σ²` is read near each gap from the squared increments of the gap and of
//! one gap on each side, divided by the ticks they span. Under the walk an
//! increment over `L` ticks has expected square `σ² L`, so this ratio is
//! unbiased for fixed sample times and a common variance. Selecting the next
//! tick from previous readings need not preserve that property.
//!
//! **Proved, one step variance.** With every `σ²` equal, the ranking always
//! splits a longest gap. Start from one gap of `W` ticks, with `W` divisible
//! by every power of two used. When `n = 2^k + j` gaps remain, `0 ≤ j < 2^k`,
//! `j` gaps of `W / 2^k` have been halved. So `Σ L² = W² (2^k − j/2) / 4^k`.
//! With `x = j / 2^k`, the ratio `n Σ L² / W²` is `(1 + x)(1 − x/2) ≤ 9/8`,
//! with equality only at `x = 1/2`, that is `n = 3 · 2^(k−1)`. It is 1 at
//! powers of two. Even spacing gives `Σ L² = W² / n`, the least for `n`
//! gaps. This 9/8 bound compares the continuous integrated variance
//! `σ² Σ L² / 6` of nested cuts with free placement. Summing at integer
//! ticks subtracts `n σ² / 6` from each cost, preserving the ordering at
//! fixed `n`, not the ratio.
use super::super::unit_law::gcd;
use super::Error;
use core::cmp::Ordering;
use std::{ops::Range, vec::Vec};

/// Inferred, not proved: what one sample at the middle of a gap would remove
/// if the port were a random walk. Fractions are `(numerator, denominator)`
/// in lowest terms with a positive denominator.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Gap {
    /// The gap lies between samples `left` and `left + 1`.
    pub left: usize,
    /// The ticks of those two samples.
    pub ticks: Range<i64>,
    /// The tick a new sample would take: the middle, rounded down.
    pub middle: i64,
    /// Step variance per tick, in squared counts: the squared increments
    /// between consecutive samples of `rests` over the ticks they span.
    pub step: (u128, u128),
    /// The samples `step` rests on.
    pub rests: Range<usize>,
    /// Expected squared interpolation error, summed over the gap's ticks,
    /// that a sample at `middle` removes.
    pub removes: (u128, u128),
}

impl Gap {
    /// `squares` over `span` is the step variance.
    pub(super) fn new(
        left: usize,
        ticks: Range<i64>,
        (squares, span): (u128, u128),
        rests: Range<usize>,
    ) -> Result<Self, Error> {
        let length = u128::from(ticks.end.abs_diff(ticks.start));
        let half = length / 2;
        let middle =
            i64::try_from(i128::from(ticks.start) + half as i128).map_err(|_| Error::Refused)?;
        let gain = 2 * half * (length - half) + 1;
        let removes = squares
            .checked_mul(gain)
            .zip(span.checked_mul(6))
            .ok_or(Error::Refused)?;
        Ok(Self {
            left,
            ticks,
            middle,
            step: lowest((squares, span)),
            rests,
            removes: lowest(removes),
        })
    }
}

/// Inferred, not proved: every gap of a port's samples with an unsampled
/// tick inside, ranked by what one sample at its middle would remove, most
/// first. Equal removals rank the longer gap first, then the earlier one.
/// `ticks` must strictly increase and match `values` in length, else
/// [`Error::Shape`]. Arithmetic that does not fit returns [`Error::Refused`].
///
/// ```
/// use morph::experimental::ports::gaps;
/// // A quiet start and a rough end, sampled every four ticks.
/// let ranked = gaps(&[0, 4, 8, 12, 16, 20], &[0, 1, 0, 1, 9, 1]).unwrap();
/// let middles: Vec<i64> = ranked.iter().map(|g| g.middle).collect();
/// assert_eq!(middles, [18, 14, 10, 2, 6]);
/// // Squares 64 + 64 over 8 ticks. A sample at 18 removes 16 (16 − 1) / 6 − 2 · 16 (4 − 1) / 6.
/// assert_eq!((ranked[0].step, ranked[0].removes), ((16, 1), (24, 1)));
/// assert_eq!(ranked[0].rests, 3..6);
/// ```
pub fn gaps(ticks: &[i64], values: &[i64]) -> Result<Vec<Gap>, Error> {
    if ticks.len() != values.len() || ticks.windows(2).any(|t| t[0] >= t[1]) {
        return Err(Error::Shape);
    }
    let n = ticks.len();
    let mut found = Vec::new();
    for left in 0..n.saturating_sub(1) {
        if ticks[left + 1].abs_diff(ticks[left]) < 2 {
            continue;
        }
        let near = left.saturating_sub(1)..(left + 2).min(n - 1);
        let (mut squares, mut span) = (0_u128, 0_u128);
        for j in near.clone() {
            let rise = u128::from(values[j + 1].abs_diff(values[j]));
            squares = rise
                .checked_mul(rise)
                .and_then(|s| squares.checked_add(s))
                .ok_or(Error::Refused)?;
            span += u128::from(ticks[j + 1].abs_diff(ticks[j]));
        }
        found.push(Gap::new(
            left,
            ticks[left]..ticks[left + 1],
            (squares, span),
            near.start..near.end + 1,
        )?);
    }
    rank(&mut found);
    Ok(found)
}

/// Most removed first, then longer, then earlier.
pub(super) fn rank(found: &mut [Gap]) {
    let length = |gap: &Gap| gap.ticks.end.abs_diff(gap.ticks.start);
    found.sort_by(|a, b| {
        compare(b.removes, a.removes)
            .then_with(|| length(b).cmp(&length(a)))
            .then_with(|| a.left.cmp(&b.left))
    });
}

fn lowest((numerator, denominator): (u128, u128)) -> (u128, u128) {
    let g = gcd(numerator, denominator);
    (numerator / g, denominator / g)
}

/// Compare two fractions with positive denominators by their continued
/// fractions, so no product can overflow.
pub(super) fn compare(mut a: (u128, u128), mut b: (u128, u128)) -> Ordering {
    let mut reversed = false;
    let order = loop {
        let (qa, ra) = (a.0 / a.1, a.0 % a.1);
        let (qb, rb) = (b.0 / b.1, b.0 % b.1);
        if qa != qb {
            break qa.cmp(&qb);
        }
        match (ra, rb) {
            (0, 0) => break Ordering::Equal,
            (0, _) => break Ordering::Less,
            (_, 0) => break Ordering::Greater,
            // ra / a.1 < rb / b.1 exactly when a.1 / ra > b.1 / rb.
            _ => {
                (a, b) = ((a.1, ra), (b.1, rb));
                reversed = !reversed;
            }
        }
    };
    if reversed { order.reverse() } else { order }
}
