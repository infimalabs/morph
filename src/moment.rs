//! Exact readings from signed planar samples.
//!
//! [`Gram`] keeps sample energy without order. [`Transitions`] keeps projected
//! change energy, peak change and signed sweep over consecutive pairs. Neither
//! recovers the trace; use a direct fold when only one known reading is needed.

/// Why a paired window could not be captured.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum CaptureError<E> {
    /// The caller refused a pair (for example, a missing or misaligned member).
    Pair(E),
    /// An intermediate or accumulated reading exceeded the supported range.
    Overflow,
}

/// Three sums of products from the same paired window, without sample order.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Gram {
    xx: i128,
    xy: i128,
    yy: i128,
}

impl Gram {
    const ZERO: Self = Self {
        xx: 0,
        xy: 0,
        yy: 0,
    };

    /// Fold validated pairs, retaining no samples. Stops at the first error
    /// without returning a partial window. An empty window sums to zero.
    ///
    /// Supply one item for every expected pair, including errors for missing
    /// pairs. The caller checks identity, frame, units, time, and completeness;
    /// terminating the iterator early does not report a missing pair.
    pub fn capture<E>(
        pairs: impl IntoIterator<Item = Result<(i64, i64), E>>,
    ) -> Result<Self, CaptureError<E>> {
        let mut gram = Self::ZERO;
        for pair in pairs {
            let (x, y) = pair.map_err(CaptureError::Pair)?;
            let (x, y) = (i128::from(x), i128::from(y));
            gram.xx = gram.xx.checked_add(x * x).ok_or(CaptureError::Overflow)?;
            gram.xy = gram.xy.checked_add(x * y).ok_or(CaptureError::Overflow)?;
            gram.yy = gram.yy.checked_add(y * y).ok_or(CaptureError::Overflow)?;
        }
        Ok(gram)
    }

    fn checked_add(&self, other: &Self) -> Option<Self> {
        Some(Self {
            xx: self.xx.checked_add(other.xx)?,
            xy: self.xy.checked_add(other.xy)?,
            yy: self.yy.checked_add(other.yy)?,
        })
    }

    /// Return the unnormalized sum of `(u*x + v*y)²` over the captured pairs.
    ///
    /// `None` means an intermediate or the result exceeded `i128`, even if
    /// cancellation would make the final answer fit. `(0, 0)` returns zero;
    /// normalized directions and threshold decisions belong to the caller.
    pub fn project(&self, u: i64, v: i64) -> Option<i128> {
        let (u, v) = (i128::from(u), i128::from(v));
        let left = (u * u).checked_mul(self.xx)?;
        let mixed = (u * v).checked_mul(self.xy)?.checked_mul(2)?;
        let right = (v * v).checked_mul(self.yy)?;
        left.checked_add(mixed)?.checked_add(right)
    }
}

type Pair = (i64, i64);

/// Fixed-size summary of the transitions in an ordered sample block.
///
/// Keeps the first and last samples so two blocks can count their seam once.
/// It does not close the path, keep individual transitions, or imply a
/// continuous-motion bound, winding, or forecast.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Transitions(Option<Block>);

#[derive(Clone, Debug, Eq, PartialEq)]
struct Block {
    first: Pair,
    last: Pair,
    differences: Gram,
    peak: Option<u128>,
    sweep: i128,
}

impl Transitions {
    /// Read each expected sample in order, with no allocation.
    ///
    /// The caller checks sample identity, adjacency, frame, origin, units and
    /// completeness. Report a missing expected sample as `Err`; ending the
    /// iterator early instead claims the block is complete. No partial result
    /// is returned on error.
    ///
    /// Differences are widened before subtraction. An edge product, running
    /// moment or running sweep that exceeds `i128` returns
    /// [`CaptureError::Overflow`], even if later cancellation would fit.
    pub fn capture<E>(
        pairs: impl IntoIterator<Item = Result<(i64, i64), E>>,
    ) -> Result<Self, CaptureError<E>> {
        let mut pairs = pairs.into_iter();
        let Some(first) = pairs.next().transpose().map_err(CaptureError::Pair)? else {
            return Ok(Self(None));
        };
        let mut block = Block {
            first,
            last: first,
            differences: Gram::ZERO,
            peak: None,
            sweep: 0,
        };
        for pair in pairs {
            block
                .push(pair.map_err(CaptureError::Pair)?)
                .ok_or(CaptureError::Overflow)?;
        }
        Ok(Self(Some(block)))
    }

    /// Join chronological blocks and count the transition between them once.
    ///
    /// Nonempty blocks must share a frame, origin and units, with no gap or
    /// overlap. The caller verifies these facts; this summary cannot. A
    /// verified empty block is an identity, not evidence for a missing block.
    /// Returns `None` if a seam product or an intermediate sum exceeds
    /// `i128`. Signed overflow can depend on grouping; successful summaries
    /// agree regardless of the partition.
    pub fn join(&self, next: &Self) -> Option<Self> {
        let (Some(left), Some(right)) = (&self.0, &next.0) else {
            return Some(Self(self.0.as_ref().or(next.0.as_ref()).cloned()));
        };
        let mut block = left.clone();
        block.push(right.first)?;
        block.differences = block.differences.checked_add(&right.differences)?;
        block.peak = block.peak.max(right.peak);
        block.sweep = block.sweep.checked_add(right.sweep)?;
        block.last = right.last;
        Some(Self(Some(block)))
    }

    /// Read the first and last signed samples in capture order.
    ///
    /// `None` means an empty block. A singleton returns `(p, p)`, as can
    /// a longer block that returns to its start. A successful join exposes
    /// the outer samples, with an empty block contributing neither.
    ///
    /// These are the original coordinates, not anonymized data, a count, or
    /// proof of alignment, identity or freshness. Keep that evidence separately.
    /// Widen before subtracting the endpoints and check products and sums.
    pub fn endpoints(&self) -> Option<(Pair, Pair)> {
        self.0.as_ref().map(|b| (b.first, b.last))
    }

    /// Sum `(u*dx + v*dy)²` over consecutive steps, without normalization.
    ///
    /// An empty or one-sample block sums to zero. Returns `None` on any
    /// overflowing intermediate, as in [`Gram::project`].
    pub fn project(&self, u: i64, v: i64) -> Option<i128> {
        self.0
            .as_ref()
            .map_or(Some(0), |b| b.differences.project(u, v))
    }

    /// Largest `dx² + dy²` among consecutive steps. `None` means no step;
    /// `Some(0)` means at least one step, all between identical readings.
    pub fn peak_squared_step(&self) -> Option<u128> {
        self.0.as_ref().and_then(|b| b.peak)
    }

    /// Sum `x_i*y_{i+1} - y_i*x_{i+1}` about the supplied origin.
    ///
    /// No last-to-first edge is included. The sum is zero with no steps,
    /// and may also cancel to zero on a moving path.
    ///
    /// For a verified common translation `p_i → p_i + h`, add
    /// `det(h, last - first)` to the saved sum: each edge gains
    /// `det(h, p_{i+1} - p_i)`, so interior samples cancel. Moving the origin
    /// by `h` instead translates the samples by `-h`. Projected changes and
    /// the peak stay fixed. Obtain the net displacement from [`Self::endpoints`]
    /// or save it separately if discarding the block. Widen before subtracting,
    /// and check the correction and sum.
    /// This does not validate an unknown offset or any other calibration change.
    pub fn signed_sweep(&self) -> i128 {
        self.0.as_ref().map_or(0, |b| b.sweep)
    }
}

impl Block {
    fn push(&mut self, next: Pair) -> Option<()> {
        let (x, y) = (i128::from(self.last.0), i128::from(self.last.1));
        let (u, v) = (i128::from(next.0), i128::from(next.1));
        let (dx, dy) = (u - x, v - y);
        let xx = dx.checked_mul(dx)?;
        let yy = dy.checked_mul(dy)?;
        // The squared terms bound the mixed term. Their unsigned sum fits
        // u128 even when it does not fit i128.
        self.differences = self.differences.checked_add(&Gram {
            xx,
            xy: dx * dy,
            yy,
        })?;
        let step = xx.unsigned_abs() + yy.unsigned_abs();
        self.peak = self.peak.max(Some(step));
        // The difference of two products of signed i64s fits i128.
        self.sweep = self.sweep.checked_add(x * v - y * u)?;
        self.last = next;
        Some(())
    }
}

#[cfg(test)]
mod tests;
