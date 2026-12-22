//! Exact squared projections of a complete window of signed sample pairs.

/// Why a paired window could not be captured.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum CaptureError<E> {
    /// The caller refused a pair (for example, a missing or misaligned member).
    Pair(E),
    /// An accumulated moment exceeded the signed `i128` range.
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
    /// Fold validated pairs, retaining no samples. Stops at the first error
    /// without returning a partial window. An empty window sums to zero.
    ///
    /// Supply one item for every expected pair, including errors for missing
    /// pairs. The caller checks identity, frame, units, time, and completeness;
    /// terminating the iterator early does not report a missing pair.
    pub fn capture<E>(
        pairs: impl IntoIterator<Item = Result<(i64, i64), E>>,
    ) -> Result<Self, CaptureError<E>> {
        let mut gram = Self {
            xx: 0,
            xy: 0,
            yy: 0,
        };
        for pair in pairs {
            let (x, y) = pair.map_err(CaptureError::Pair)?;
            let (x, y) = (i128::from(x), i128::from(y));
            gram.xx = gram.xx.checked_add(x * x).ok_or(CaptureError::Overflow)?;
            gram.xy = gram.xy.checked_add(x * y).ok_or(CaptureError::Overflow)?;
            gram.yy = gram.yy.checked_add(y * y).ok_or(CaptureError::Overflow)?;
        }
        Ok(gram)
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
