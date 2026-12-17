//! Sparse integer histories for the plastic ladder of [`super::StarLadder`].
//! An `n+1`-word window of rank `n >= 3` follows the `E_n` recurrence only
//! when its residual vanishes. Rank three is an algebraic extension: even
//! the `c = 0` path of the plastic ladder `T(1,2,c)` has rank four. The extra
//! word lets forward and backward ticks use five reads. [`SalemFactor`]
//! reads the Salem factor of `E_n` from its rank `n` alone, and
//! [`lap_acts_on_even_unimodular`] the whole lap's verdict.
//!
//! This module names a rung by its rank `n`, the star's node count, as
//! `E_n` does; [`super::StarLadder`] numbers its rungs by the growing arm
//! `c`. On the plastic ladder rank `n` is rung `c = n − 4`, the star
//! `T(1, 2, n − 4)`:
//!
//! ```
//! use morph::experimental::star::{Star, StarLadder, plastic::SalemFactor};
//!
//! let ladder = StarLadder::new(1, 2).unwrap();
//! for c in 6..=61 {
//!     let n = c as usize + 4;
//!     assert_eq!(Star::new(1, 2, c).unwrap().rank() as usize, n);
//!     // Rung c's law is E_n: degree n, 9 − n at 1, and at −1 one at an
//!     // even rank and zero at an odd one, the values SalemFactor reads.
//!     let law = ladder.rung(c).unwrap();
//!     let at = |x: i64| law.iter().rev().fold(0, |sum, &a| sum * x + a);
//!     assert_eq!((law.len() - 1, at(1), at(-1)), (n, 9 - n as i64, (n % 2 == 0) as i64));
//!     let factor = SalemFactor::of_rank(n).unwrap();
//!     assert_eq!(at(1) % factor.at_one, 0);
//! }
//! ```

mod port;
pub use port::{Port, PortError};

/// `E_n(shift)` on oldest-first words, or `None` below rank three. This is
/// constant along the unrestricted sparse recurrence, not necessarily zero.
/// An `i128` covers a sum over any valid `i64` slice (weights at most two).
pub fn residual(words: &[i64]) -> Option<i128> {
    if words.len() < 4 {
        return None;
    }
    let n = words.len() - 1;
    // E_j = minus the prefix sum through j of coefficients of (X−1)E.
    Some(
        words
            .iter()
            .enumerate()
            .map(|(j, &x)| {
                let weight = 1 - i128::from(j >= 2) - i128::from(j >= 3)
                    + i128::from(j >= n - 2)
                    + i128::from(j >= n - 1);
                weight * i128::from(x)
            })
            .sum(),
    )
}

/// The same signed [`residual`] from at most five cumulative counts.
///
/// `count(k)` supplies the sum of the first `k` words, starting from zero,
/// on one fixed tape. It need not supply the tape itself. Requested lengths
/// increase strictly; coincident terms cancel before any reads. The caller
/// is responsible for the counts referring to the same origin and unit.
/// `None` if `n < 3`, `n + 1` overflows, or a required count is unavailable.
///
/// ```
/// use morph::experimental::star::plastic::residual_from_counts;
///
/// // A pulse at the end of every 23 slots, oldest slot first.
/// let pulses = |k: u64| Some(k / 23);
/// assert_eq!(residual_from_counts(9, pulses), Some(0));
/// assert_eq!(residual_from_counts(32, pulses), Some(-1));
/// ```
pub fn residual_from_counts(n: u64, mut count: impl FnMut(u64) -> Option<u64>) -> Option<i128> {
    let end = n.checked_add(1)?;
    let mut c = |k| count(k).map(i128::from);
    // Summing each run of equal weights leaves only the jumps of E_n.
    Some(match n {
        0..=2 => return None,
        3 => -c(1)? + c(3)? + c(4)?,
        4 => c(5)?,
        5 => c(2)? - c(4)? + c(6)?,
        _ => c(2)? + c(3)? - c(n - 2)? - c(n - 1)? + c(end)?,
    })
}

fn next_from(n: usize, at: impl Fn(usize) -> i64) -> Option<i64> {
    let at = |j| i128::from(at(j));
    i64::try_from(at(0) + at(n - 2) + at(n - 1) - at(2) - at(3)).ok()
}

/// Next word under `(X−1)E_n`, even for a nonzero residual. Returns `None`
/// below rank three or if the final signed result is not representable.
/// To run **only** `E_n` histories use [`History::new`].
pub fn filter_next(words: &[i64]) -> Option<i64> {
    if words.len() < 4 {
        return None;
    }
    next_from(words.len() - 1, |j| words[j])
}

/// Caller-owned ring of rank `words.len()−1`. Admission scans the window
/// once; each tick then reads only the sparse taps and overwrites one word.
/// A refused tick changes neither the words nor the head.
pub struct History<'a> {
    words: &'a mut [i64],
    head: usize,
}
impl<'a> History<'a> {
    /// Accept a chronological window iff its rank is at least three and its
    /// residual is zero. No offset is silently rounded or subtracted.
    pub fn new(words: &'a mut [i64]) -> Option<Self> {
        if residual(words)? != 0 {
            return None;
        }
        Some(Self { words, head: 0 })
    }
    fn index(&self, j: usize) -> usize {
        let i = self.head + j;
        if i >= self.words.len() {
            i - self.words.len()
        } else {
            i
        }
    }
    /// Two slices which, concatenated, give the current chronological history.
    pub fn as_slices(&self) -> (&[i64], &[i64]) {
        let (second, first) = self.words.split_at(self.head);
        (first, second)
    }
    /// Append and return the newest word; `None` on final `i64` overflow.
    pub fn advance(&mut self) -> Option<i64> {
        let y = next_from(self.words.len() - 1, |j| self.words[self.index(j)])?;
        self.words[self.head] = y;
        self.head = self.index(1);
        Some(y)
    }
    /// Prepend and return the oldest word. The parent law is anti-reciprocal,
    /// hence the same taps on the reversed window implement the inverse.
    pub fn retreat(&mut self) -> Option<i64> {
        let n = self.words.len() - 1;
        let y = next_from(n, |j| self.words[self.index(n - j)])?;
        self.head = self.index(n);
        self.words[self.head] = y;
        Some(y)
    }
}

/// The cyclotomic factors an `E_n` can carry, `Φ₂, Φ₃, Φ₅, Φ₈, Φ₁₂, Φ₁₈`
/// and `Φ₃₀`, as (modulus, residue, degree, value at 1, value at −1): rank
/// `n` carries one exactly when `n` has that residue. The odd ranks' value
/// at −1 already has `Φ₂`'s zero taken out, so its entry there is 1.
const TURNS: [(usize, usize, usize, usize, usize); 7] = [
    (2, 1, 1, 2, 1),
    (3, 0, 2, 3, 1),
    (5, 4, 4, 5, 1),
    (8, 5, 4, 2, 2),
    (12, 6, 4, 1, 1),
    (18, 7, 6, 1, 3),
    (30, 8, 8, 1, 1),
];

/// The Salem factor `S_n` of `E_n`, the rank-`n` star `T(1, 2, n − 4)`: the
/// characteristic polynomial `E_n` of its Coxeter element with its
/// cyclotomic part `C_n` divided out, `E_n = C_n S_n`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SalemFactor {
    /// The degree `d_n`.
    pub degree: usize,
    /// `S_n(1)`, which is negative.
    pub at_one: i64,
    /// `S_n(−1)`, which is positive.
    pub at_minus_one: i64,
}

impl SalemFactor {
    /// Read the Salem factor of `E_n` from its rank `n` alone; no polynomial
    /// is built. Rank `n` is rung `n − 4` of [`super::StarLadder`]`::new(1, 2)`.
    /// The whole law is `9 − n` at 1. At −1 it is 1 at an even rank and,
    /// with `x + 1` taken out, `(n − 1)/2` at an odd one. Dividing by the
    /// values of each cyclotomic factor `E_n` carries leaves those of
    /// `S_n`. `None` below rank ten, which has no Salem factor, or if a
    /// final endpoint value does not fit an `i64`.
    ///
    /// ```
    /// use morph::experimental::star::plastic::SalemFactor;
    ///
    /// let twelve = SalemFactor::of_rank(12).unwrap();
    /// assert_eq!((twelve.degree, twelve.at_one, twelve.at_minus_one), (10, -1, 1));
    /// assert!(twelve.acts_on_even_unimodular());
    /// assert_eq!(SalemFactor::of_rank(9), None);
    /// ```
    pub fn of_rank(n: usize) -> Option<Self> {
        if n < 10 {
            return None;
        }
        let mut degree = n;
        let mut magnitude = n - 9;
        let mut at_minus_one = if n % 2 == 1 { n / 2 } else { 1 };
        for &(modulus, residue, removed, one, minus_one) in &TURNS {
            if n % modulus == residue {
                degree -= removed;
                magnitude /= one;
                at_minus_one /= minus_one;
            }
        }
        Some(Self {
            degree,
            at_one: i64::try_from(-(magnitude as i128)).ok()?,
            at_minus_one: i64::try_from(at_minus_one).ok()?,
        })
    }

    /// Whether `S_n` is the characteristic polynomial of an isometry of some
    /// even unimodular lattice: `|S_n(1)|` and `S_n(−1)` are squares and
    /// `d_n ≡ 2 (mod 4)`. The conditions are Gross and McMullen's; for an
    /// irreducible factor Bayer-Fluckiger and Taelman make them sufficient.
    pub fn acts_on_even_unimodular(&self) -> bool {
        let square = |v: i64| v.unsigned_abs().isqrt().pow(2) == v.unsigned_abs();
        square(self.at_one) && square(self.at_minus_one) && self.degree % 4 == 2
    }
}

/// Whether the whole lap of `E_n`, the Coxeter element of the rank-`n` star
/// `T(1, 2, n − 4)` (rung `n − 4` of [`super::StarLadder`]`::new(1, 2)`),
/// keeps some even unimodular lattice: exactly when `n` is even and
/// `|9 − n|` is a square. `E_8` is its own such lattice. From rank ten up
/// these are the ranks `9 + m²` with `m` odd, where `1/m` of the continued
/// affine marks completes the root lattice; elsewhere `|E_n(1)| = |9 − n|`
/// is not a square or the rank is odd. `false` below rank three, where the
/// series has no diagram.
///
/// ```
/// use morph::experimental::star::plastic::{SalemFactor, lap_acts_on_even_unimodular};
///
/// // Opposite controls: at twelve only the Salem factor passes, at
/// // eighteen only the whole lap.
/// let factor = |n| SalemFactor::of_rank(n).unwrap().acts_on_even_unimodular();
/// assert!(factor(12) && !lap_acts_on_even_unimodular(12));
/// assert!(!factor(18) && lap_acts_on_even_unimodular(18));
/// ```
pub fn lap_acts_on_even_unimodular(n: usize) -> bool {
    let from_nine = n.abs_diff(9);
    n >= 3 && n.is_multiple_of(2) && from_nine.isqrt().pow(2) == from_nine
}
