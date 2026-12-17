use std::{vec, vec::Vec};

/// The lowest-order law supported by the supplied window, not a claim about
/// its source or future readings.
#[derive(Debug, PartialEq, Eq)]
pub struct Inference {
    /// Oldest coefficient first. Nonzero orders can go directly into
    /// [`super::Reader`]. The all-zero window has order zero and law `[1]`.
    pub law: Vec<i64>,
    /// Number of supplied words covered by the exact residual check.
    pub checked: usize,
}

/// Why a window did not produce an integer forecasting law.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum InferError {
    /// Fewer than twice the requested order ceiling consecutive words.
    TooShort,
    /// No recurrence through the requested order ceiling fits the window.
    NoRecurrence,
    /// The least-order primitive law does not have unit leading coefficient.
    NonMonic,
    /// A checked intermediate exceeded `i128`, or no monic sign fits `i64`.
    /// This is not evidence against a law.
    Overflow,
}

use InferError::{NoRecurrence, NonMonic, Overflow, TooShort};

/// Infer the shortest homogeneous recurrence of an exact, consecutive window.
/// The law is checked on the entire supplied window, with no bank or tolerance.
/// Fraction-free Berlekamp–Massey uses `O(window.len() * max_order)` wide
/// arithmetic updates and `O(max_order)` workspace, plus Euclidean normalization.
/// Finite-word exhaustion can occur even when the final coefficients would fit.
///
/// ```
/// use morph::experimental::rank::infer;
/// let fitted = infer(&[1, 1, 2, 3, 5, 8], 3).unwrap();
/// assert_eq!(fitted.law, [-1, -1, 1]);
/// assert_eq!(fitted.checked, 6);
/// ```
pub fn infer(window: &[i64], max_order: usize) -> Result<Inference, InferError> {
    run(window, max_order, |_| {})
}

pub(super) fn gcd(mut a: u128, mut b: u128) -> u128 {
    while b != 0 {
        (a, b) = (b, a % b);
    }
    a
}

fn residual(
    coefficients: impl Iterator<Item = i128>,
    words: impl Iterator<Item = i64>,
    work: &mut impl FnMut(usize),
) -> Result<i128, InferError> {
    coefficients.zip(words).try_fold(0i128, |sum, (c, w)| {
        work(2);
        sum.checked_add(c.checked_mul(i128::from(w)).ok_or(Overflow)?)
            .ok_or(Overflow)
    })
}

fn run(
    window: &[i64],
    max_order: usize,
    mut work: impl FnMut(usize),
) -> Result<Inference, InferError> {
    if window.len() / 2 < max_order {
        return Err(TooShort);
    }
    let mut current = vec![1i128];
    let mut previous = vec![1i128];
    let mut next = Vec::new();
    // Connection coefficients are newest first. A previous discrepancy is
    // always stored at the same scale as its previous connection polynomial.
    let mut back_end = 0;
    let mut back_error = 1i128;
    for (i, _) in window.iter().enumerate() {
        // Keep a zero oldest coefficient: dropping it would change which
        // initial words the law is required to explain.
        let order = current.len() - 1;
        let error = residual(
            current.iter().copied(),
            window[i - order..=i].iter().rev().copied(),
            &mut work,
        )?;
        if error == 0 {
            continue;
        }
        // A nonzero discrepancy at 2L <= i forces the new minimal order i+1-L.
        let grow = order <= i / 2;
        let new_order = if grow { i + 1 - order } else { order };
        if new_order > max_order {
            return Err(NoRecurrence);
        }
        let shift = i + 1 - back_end;
        // Magnitude 2^127 casts to MIN; using that negative common divisor
        // instead reverses the sign of the entire update, not the law.
        let divisor = gcd(back_error.unsigned_abs(), error.unsigned_abs()) as i128;
        let (a, b) = (back_error / divisor, error / divisor);
        work(2);
        let mut content = 0;
        // b_old*C − d*z^shift*B is the usual field update, cleared of its
        // denominators. Remove scalar content without changing the law.
        next.resize(new_order + 1, 0);
        for (j, out) in next.iter_mut().enumerate() {
            let c = if let Some(&c) = current.get(j) {
                work(1);
                a.checked_mul(c).ok_or(Overflow)?
            } else {
                0
            };
            *out = match j.checked_sub(shift).and_then(|k| previous.get(k)) {
                Some(&p) => {
                    work(2);
                    c.checked_sub(b.checked_mul(p).ok_or(Overflow)?)
                        .ok_or(Overflow)?
                }
                None => c,
            };
            content = gcd(content, out.unsigned_abs());
        }
        if content != 1 {
            for c in &mut next {
                work(1);
                *c /= content as i128;
            }
        }
        if grow {
            std::mem::swap(&mut current, &mut previous);
            (back_end, back_error) = (i + 1, error);
        }
        std::mem::swap(&mut current, &mut next);
    }

    let newest = &current;
    if newest[0].unsigned_abs() != 1 {
        return Err(NonMonic);
    }
    // Re-read every supplied word under the final law, not just the updates
    // that discovered it. Budget exhaustion here is also inconclusive.
    for words in window.windows(newest.len()) {
        let remainder = residual(
            newest.iter().rev().copied(),
            words.iter().copied(),
            &mut work,
        )?;
        debug_assert_eq!(remainder, 0);
    }
    let convert = |sign| {
        newest
            .iter()
            .rev()
            .map(|&c| i64::try_from(c.checked_mul(sign)?).ok())
            .collect::<Option<Vec<_>>>()
    };
    let law = convert(newest[0])
        .or_else(|| convert(-newest[0]))
        .ok_or(Overflow)?;
    Ok(Inference {
        law,
        checked: window.len(),
    })
}

#[cfg(test)]
mod tests;
