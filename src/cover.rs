//! A **point generator**, not a coverage guarantee. Choose indexed points
//! or a walk in sorted order. Each point's final coordinate is its slot
//! midpoint, `(rank + 1/2) / count`. Neither method bounds the largest hole.
//!
//! - **By index** (`powers`): use the largest real root `r > 1` of a monic
//!   polynomial with integer coefficients. Point `i` takes the turns
//!   `i/r`, `i/r²`, … modulo one. Each reciprocal power is rounded to the
//!   nearest odd step on the `2⁶⁴` circle before multiplication. [`golden`]
//!   and [`plastic`] store their steps as constants. For a cubic,
//!   `combinations` takes two integer combinations of `1/r` and `1/r²`.
//! - **In order** (`rests`): supply distinct real roots, for example from
//!   `real_rests`. For each candidate, evaluate the same integer polynomial
//!   `a₀ + a₁t + …` at every root `t`. The first value modulo one gives
//!   the turn. Subtract the first value **before wrapping** from the rest.
//!   Intermediate differences must fit a window and give heights within it.
//!   Enumerate by the last value minus the first, starting at zero.
//!
//! | Generator | Polynomial | Method | Coordinates |
//! |---|---|---|---|
//! | [`golden`] | `x² − x − 1` | powers; the root walk gives its mirror | turn, order |
//! | [`plastic`] | `x³ − x − 1` | powers | two turns, order |
//! | `crystal` | `x³ + x² − 2x − 1` | real-root walk | turn, height, order |
//! | `clocks::cover_four_rests` | `x⁴ − 4x² − x + 1` | real-root walk | turn, two heights, order |
//!
//! **Exact golden turns agree up to reflection.** For `k + it` at the
//! two roots `φ, −1/φ`, there is no height to restrict. The turn is `iφ`
//! modulo one. The difference `i(−1/φ − φ) = −i√5` puts `i = −j` at
//! rank `j` from zero. Since `φ = 1 + 1/φ`, the turn `−jφ` equals `−j/φ`
//! modulo one: the mirror of the exact reciprocal-power turn.
//!
//! **Measured.** At 1, 2, 3, 7, 64 and 4,096 dots the rounded golden
//! readings agree within `10⁻⁹` of a turn after reflection, with equal
//! orders. At ten counts from 1 to 1,048,576 `rests` on the heptagon's
//! three real roots gives `crystal`'s shares bit for bit: one function
//! reads the turn and one the height for both
//! (`two_rests_give_the_golden_disk_mirrored_and_three_the_strip`).
//!
//! **Measured: plastic differs at three points.** [`plastic`] uses the
//! only real root. `experimental::unified::covers::cubic` also uses the
//! complex pair, which `rests` cannot take. At two points
//! its turns mirror the first turns of [`plastic`] within `10⁻¹²` turns.
//! At three, pick either plastic turn in either direction: some experimental
//! turn is more than 1/20 turn from every turn in that selection
//! (`the_plastic_cover_leaves_the_family_at_the_plastic_law_at_three_dots`).
//!
//! **Measured: the closest pair depends on the count.** In the unit cube,
//! the larger minimum distance switches from reciprocal powers at 64 points
//! to the complex-pair method at the two larger counts. Units: `1/∛count`.
//!
//! | Count | Reciprocal powers | Including the complex pair |
//! |---:|---:|---:|
//! | 64 | 1.018 | 1.012 |
//! | 1,024 | 0.927 | 1.016 |
//! | 4,096 | 0.966 | 1.032 |
//!
//! These distances measure separation between points, not how far an
//! arbitrary location is from its nearest point
//! (`plastic_cube_spacing_depends_on_the_reading_and_count`).
//!
//! [`golden`] and [`plastic`] need no `std`. The general `powers` and
//! `rests` constructors and the `crystal` walk need `std`.

#[cfg(feature = "std")]
use crate::clocks::{self, Clocks, Rests};
use crate::turn;
#[cfg(feature = "std")]
use core::cmp::Ordering;
#[cfg(feature = "std")]
use std::vec::Vec;

/// The shares of dot `dot` of `count` for a chart that reads two: a golden
/// turn, then the dot's order. For `dot` below `count` both lie in `[0, 1)`,
/// and on the square no two of `count` dots fall closer than 0.9 of the
/// spacing `1 / sqrt(count)` over the tested counts; hexagonal packing would
/// give 1.07.
#[inline]
pub const fn golden(dot: u64, count: u64) -> [f64; 2] {
    [turn::share(turn::golden(dot)), turn::order(dot, count)]
}

/// The shares of dot `dot` of `count` for a chart that reads three: the
/// plastic pair, then the dot's order. For `dot` below `count` all three lie
/// in `[0, 1)`, and in the cube no two of `count` dots fall closer than 0.9
/// of the spacing `1 / cbrt(count)` over the tested counts; the densest
/// packing would give 1.12. A golden turn cannot serve here: read twice it
/// gives one line, and its square is its own turn reflected.
#[inline]
pub const fn plastic(dot: u64, count: u64) -> [f64; 3] {
    let (first, second) = turn::plastic(dot);
    [
        turn::share(first),
        turn::share(second),
        turn::order(dot, count),
    ]
}

/// Two clocks on one index: a golden turn with its constant changed by
/// plastic, and the unchanged plastic clock. With `ρ³ = ρ + 1`, take the
/// positive root `x = (1 + √(5 + 4ρ))/2` of `x(x−1) = ρ³`. The reading
/// basis is `(1/x, 1/ρ)`, not two independent steps `(1/φ, 1/ρ)`, nor
/// the first two inverse powers of the sextic root. Label `i` advances
/// both nearest-odd 64-bit steps by `i` modulo `2⁶⁴`; [`Powers::dot`]
/// reads their top 53 bits and the midpoint of slot `i` in index order.
/// In particular no numerical root is solved while placing dots.
#[cfg(feature = "experimental")]
pub const fn coupled() -> Powers<3> {
    Powers {
        steps: [0x79A3_8411_5974_92B1, turn::plastic(1).0, 0],
    }
}

/// Four readings of volume on the same rays. Longitude and height use
/// the first steps of the 7-gon and 14-gon, not two powers of one root.
/// Only [`Self::Order`] moves existing dots as the count grows.
#[cfg(feature = "experimental")]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Volume {
    /// Midpoint of the index's slot.
    Order,
    /// First turn of the 21-gon.
    TwentyOne,
    /// First turn of the 28-gon.
    TwentyEight,
    /// Sum of longitude minus height through this index, modulo one.
    Accumulated,
}

#[cfg(feature = "experimental")]
impl Volume {
    /// Angular positions before truncation to the chart's 53 bits.
    pub fn turns(i: u64) -> [u64; 2] {
        static STEPS: std::sync::LazyLock<[u64; 2]> = std::sync::LazyLock::new(|| {
            [[-1, -2, 1], [1, -2, -1]].map(|law| powers(law).unwrap().steps()[0])
        });
        STEPS.map(|step| i.wrapping_mul(step))
    }

    /// Longitude, height and volume shares for `i < count`. The three
    /// readings without order start at the centre of the ball.
    pub fn dot(self, i: u64, count: u64) -> [f64; 3] {
        // Substitute x³ − 3x in seven's law and divide out that law;
        // substitute x² − 2 in fourteen's law.
        static THIRD: std::sync::LazyLock<u64> =
            std::sync::LazyLock::new(|| powers([1, -8, 8, 6, -6, -1]).unwrap().steps()[0]);
        static HALF: std::sync::LazyLock<u64> =
            std::sync::LazyLock::new(|| powers([-7, 0, 14, 0, -7, 0]).unwrap().steps()[0]);
        let [a, b] = Self::turns(i);
        let volume = match self {
            Self::Order => turn::order(i, count),
            Self::TwentyOne => turn::share(i.wrapping_mul(*THIRD)),
            Self::TwentyEight => turn::share(i.wrapping_mul(*HALF)),
            Self::Accumulated => {
                let [x, y] = Self::turns(1);
                turn::share(accumulated(i, x.wrapping_sub(y)))
            }
        };
        [turn::share(a), turn::share(b), volume]
    }
}

/// Sum the relative turns at labels 1 through i. Divide before reducing:
/// i + 1 and the product need not fit a turn word.
#[cfg(feature = "experimental")]
pub(crate) fn accumulated(i: u64, difference: u64) -> u64 {
    let i = u128::from(i);
    let triangular = i * (i + 1) / 2;
    (triangular as u64).wrapping_mul(difference)
}

/// Generate `count` points from the three real roots of the heptagon
/// polynomial `x³ + x² − 2x − 1`. This specializes [`rests`] to a strip
/// of width `√(7·count)`. Starting at the integer pair `(0, 0)`, visit
/// pairs in order of the last value minus the first. Each point gives
/// a turn, a height across the strip, and the midpoint of its slot,
/// `(rank + 1/2) / count`.
///
/// Setup takes logarithmic time in `count`. The iterator advances one point
/// per step. For direct lookup by index, use [`plastic`] instead.
#[cfg(feature = "std")]
pub fn crystal(count: u64) -> Clocks {
    clocks::prepare(clocks::forms(), count, None)
        .expect("heptagon strip")
        .0
}

/// Generate `count` points from `D` distinct real roots of a monic
/// polynomial with integer coefficients. Each point has `D` coordinates
/// in `[0, 1)`: a turn, `D − 2` heights and a slot midpoint.
///
/// Root order matters. Evaluate each candidate `a₀ + a₁t + …` with
/// integer coefficients at each supplied root. The first value modulo
/// one gives the turn. The constant `a₀` cancels from all differences
/// and does not affect the turn. Subtract the unwrapped first value
/// from every other value. Keep candidates whose intermediate differences
/// lie in the window, and visit them in increasing order of the final
/// difference, starting at zero.
///
/// Each height gives the corresponding difference's position across the
/// window. Its width `w` satisfies `w^(D−1) = max(count, 1) · V`, where
/// `V` is the product of the absolute pairwise root differences. Its square
/// is the integer discriminant; when rounding leaves only one possible
/// integer, the walk uses its square root. The window starts at `−1/2`,
/// or at `−w/2` if narrower than one.
///
/// Each turn step is fixed on a circle of `2⁶⁴` places before multiplying
/// by its coefficient. When `rests[0]` is certified as the nearest binary64
/// to the corresponding root of the recovered integer polynomial and its
/// powers are known within `2⁻⁷⁰` of a turn, the steps come from those
/// coefficients. Each is within `2⁻⁶⁵ + 2⁻⁷⁰` of a turn of the exact power;
/// for the heptagon and 14-gon each is nearest. Otherwise the walk uses
/// binary64 powers of `rests[0]`, truncated toward zero. The sum wraps
/// exactly, but a large coefficient magnifies any step error.
///
/// Setup reduces an integer basis and enumerates a box of coefficients.
/// Each advance takes the first prepared step that stays in the window,
/// testing membership exactly for the supplied binary roots.
///
/// Returns `None` if `D < 2`, roots coincide, readings or addresses exceed
/// their grids, or the reduction and enumeration limits prevent certifying
/// a step list that covers the window.
#[cfg(feature = "std")]
pub fn rests<const D: usize>(rests: [f64; D], count: u64) -> Option<Rests<D>> {
    Rests::new(rests, count)
}

/// The `D` distinct real roots of a polynomial, greatest first, for
/// [`rests`]. Supply the coefficients `law` as for [`powers`].
///
/// Sturm's theorem counts and separates the roots using integer arithmetic,
/// never from a closed form. Each is bracketed between neighbouring
/// multiples of `2⁻ᶠ` and the upper one is rounded to binary64. Where every
/// coefficient is below `2ᵏ − 1` in magnitude, `f = 60 + k`: a nonzero
/// root exceeds `2⁻ᵏ` in magnitude, so its bracket is at most `2⁻⁸` of a
/// unit in its last place. A zero root is returned as zero.
///
/// `None` if `D` is zero, a root is nonreal or repeated, a coefficient is
/// `2³³ − 1` or more in size, or the Sturm chain exceeds its arithmetic
/// range.
#[cfg(feature = "std")]
pub fn real_rests<const D: usize>(law: [i64; D]) -> Option<[f64; D]> {
    use crate::polynomial::sturm;
    // Cauchy: every rest is below `1 + max |coefficient|` in size, and one
    // other than zero is above its reciprocal.
    let reach = law.iter().map(|c| c.unsigned_abs()).max()? + 1;
    let size = (u64::BITS - reach.leading_zeros()) as usize;
    if size > 33 {
        return None;
    }
    let fine = 60 + size;
    let seq = sturm::chain(law.into_iter().map(i128::from).chain([1]).collect()).ok()?;
    let end = sturm::variations(&seq, 1, 0).ok()?;
    if sturm::variations(&seq, -1, 0).ok()? - end != D {
        return None;
    }
    let edge = i128::from(reach) << fine;
    let mut found = [0.0; D];
    for (rank, rest) in found.iter_mut().enumerate() {
        // The rest with `rank` rests above it is the least point with no
        // more than `rank` above.
        let (mut lo, mut hi) = (-edge, edge);
        while hi - lo > 1 {
            let mid = lo + (hi - lo) / 2;
            let above =
                sturm::variations_by(&seq, |p| Ok(dyadic_sign(p, mid, fine) as i128)).ok()? - end;
            if above > rank {
                lo = mid;
            } else {
                hi = mid;
            }
        }
        *rest = hi as f64 / (1u128 << fine) as f64;
    }
    Some(found)
}

/// Sign of the polynomial at `n / 2^bits`, from its homogeneous integer
/// value.
#[cfg(feature = "std")]
fn dyadic_sign(law: &[i128], n: i128, bits: usize) -> Ordering {
    let degree = law.len() - 1;
    let (mut above, mut below) = (Whole::of(0), Whole::of(0));
    let mut power = Whole::of(1);
    for (i, &a) in law.iter().enumerate() {
        if a != 0 {
            let term = power.times(a.unsigned_abs()).shl(bits * (degree - i));
            let sum = if (a < 0) != (n < 0 && i % 2 == 1) {
                &mut below
            } else {
                &mut above
            };
            sum.add(&term);
        }
        power = power.times(n.unsigned_abs());
    }
    above.cmp(&below)
}

/// Bits of `1/r` that [`powers`] keeps. Each step's bracket is then at most
/// `D · 2⁻⁵⁶` of a grid unit wide.
#[cfg(feature = "std")]
const FINE: usize = 120;

/// Turns derived from the largest real root, accessible by index; see
/// [`powers`] and [`combinations`].
#[cfg(feature = "std")]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Powers<const D: usize> {
    /// The step of each turn on the `2⁶⁴` circle, then a zero in the
    /// order's slot.
    steps: [u64; D],
}

#[cfg(feature = "std")]
impl<const D: usize> Powers<D> {
    /// The turn steps on the `2⁶⁴` circle, excluding the final order slot.
    pub fn steps(&self) -> &[u64] {
        &self.steps[..D - 1]
    }

    /// The shares of dot `dot` of `count`: `D − 1` turns, each `dot` times
    /// its step on the `2⁶⁴` circle, then the dot's order.
    pub fn dot(&self, dot: u64, count: u64) -> [f64; D] {
        let mut shares = self.steps.map(|step| turn::share(dot.wrapping_mul(step)));
        shares[D - 1] = turn::order(dot, count);
        shares
    }
}

/// Generate points by index from reciprocal powers of one root.
/// `law` holds the integer coefficients of the monic polynomial
/// `x^D + law[D−1]·x^(D−1) + … + law[0]` below the leading one, lowest
/// first. Its largest real root `r` above one gives `D − 1` turns: dot `i` turns
/// by `i / rᵏ` for `k` from 1 to `D − 1`, then the last share is its order.
/// [`golden`] is this reading of `x² − x − 1` and [`plastic`] of
/// `x³ − x − 1`.
///
/// Each step is the odd whole number nearest `2⁶⁴ / rᵏ`, found in whole
/// numbers from the coefficients and never from a binary64 root. Bisection
/// brackets `1/r` within `2⁻¹²⁰`. A step is kept only when both ends of
/// its bracket round to it. For the golden and plastic polynomials the
/// steps match the constants in [`golden`] and [`plastic`], so their
/// points agree bit for bit.
///
/// For a cubic, [`Powers::dot`] returns two turns in increasing order of
/// exponent, then the fractional arrival rank. To swap the turns, call
/// [`combinations`] with `[[0, 1], [1, 0]]`.
///
/// Swapping axes reflects a square or cube without changing distances.
/// In a ball the first turn sets longitude and the second sets height.
/// In nine measured ball layouts, swapping the turns always put fewer
/// points nearer than 0.75 spacings to a neighbour, but increased the
/// maximum distance to the nearest point in seven. One spacing is the
/// cube root of volume per point. These are measurements, not bounds.
///
/// `None` if `D` is less than two, there is no real root above one, the
/// integer root count exceeds its arithmetic range, or a step's bracket
/// cannot distinguish the two nearest odd numbers.
#[cfg(feature = "std")]
pub fn powers<const D: usize>(law: [i64; D]) -> Option<Powers<D>> {
    if D < 2 {
        return None;
    }
    combined(law, |turn, power| i64::from(turn == power))
}

/// Generate points by index from two chosen combinations of a cubic's
/// reciprocal powers. With `α = 1/r` for the polynomial's largest real
/// root `r` above one, turn `[a, b]` is `a·α + b·α²`:
/// dot `i` turns by `i` times the first turn, then by `i` times the second,
/// and its last share is its order. `law` is read as [`powers`] reads it,
/// and the turns `[1, 0]`, `[0, 1]` are [`powers`]: the same steps, so the
/// same dots bit for bit, and `None` for the same polynomials.
///
/// Each step is the odd whole number nearest `2⁶⁴` times its turn, found in
/// whole numbers from the same bracket of `α` within `2⁻¹²⁰` and never from
/// a sum of rounded steps. A step is kept only when both ends of the turn's
/// bracket round to it. Every coefficient an `i32` holds is admitted: the
/// bracket of a turn is then at most `3 · 2⁻²⁵` of a grid unit wide.
///
/// `None` if `a·d = b·c` for the turns `[a, b]`, `[c, d]`, if [`powers`]
/// refuses the polynomial, or if a turn's bracket cannot distinguish the
/// two nearest odd numbers, as when `2⁶⁴` times the turn is an even
/// integer. When the polynomial is irreducible, `1`, `α` and `α²` are
/// independent, so `a·d = b·c` is exactly the case of a whole relation
/// between the turns: `m` times the first plus `n` times the second a
/// whole number, `m` and `n` not both zero, which lays the dots on lines.
/// Where it factors the three are dependent, every two turns have such a
/// relation, the pair [`powers`] deals included, and none is refused for
/// it.
#[cfg(feature = "std")]
pub fn combinations(law: [i64; 3], turns: [[i32; 2]; 2]) -> Option<Powers<3>> {
    let [[a, b], [c, d]] = turns.map(|turn| turn.map(i64::from));
    if a * d == b * c {
        return None;
    }
    combined(law, |turn, power| i64::from(turns[turn][power]))
}

/// The steps of `D − 1` turns, turn `t` the sum over `k` below `D − 1` of
/// `weight(t, k) / rᵏ⁺¹` for the law's largest real rest `r` above one:
/// each the odd whole number nearest `2⁶⁴` times its turn. The sizes of a
/// turn's weights must sum below `2⁶⁴`.
#[cfg(feature = "std")]
fn combined<const D: usize>(
    law: [i64; D],
    weight: impl Fn(usize, usize) -> i64,
) -> Option<Powers<D>> {
    let coefficients: Vec<_> = law.into_iter().map(i128::from).chain([1]).collect();
    let (lo, hi) = top_reciprocal(coefficients)?;
    // 1/r^k lies above lo^k / 2^(FINE k) and at most at hi^k / 2^(FINE k).
    // Hold both ends of every power as multiples of 2^-top.
    let top = FINE * (D - 1);
    let (mut low, mut high) = (Whole::of(1), Whole::of(1));
    let ends: Vec<_> = (1..D)
        .map(|k| {
            low = low.times(lo);
            high = high.times(hi);
            let up = top - FINE * k;
            [low.shl(up), high.shl(up)]
        })
        .collect();
    // Half of 2^64 times a turn is its multiple of 2^-top shifted down by
    // this. A floor common to both ends certifies its odd neighbour.
    let half = top - 63;
    let mut steps = [0; D];
    for (turn, step) in steps[..D - 1].iter_mut().enumerate() {
        // The turn is what is added less what is taken. A whole number of
        // turns moves no step, so lift both ends by the sizes taken to
        // keep them above zero.
        let (mut lifted, mut added) = (0u128, false);
        let (mut least, mut most) = (Whole::of(0), Whole::of(0));
        let (mut least_taken, mut most_taken) = (Whole::of(0), Whole::of(0));
        for (power, [low, high]) in ends.iter().enumerate() {
            let by = weight(turn, power);
            let size = u128::from(by.unsigned_abs());
            if by < 0 {
                most_taken.add(&high.times(size));
                least_taken.add(&low.times(size));
                lifted += size;
            } else if by > 0 {
                least.add(&low.times(size));
                most.add(&high.times(size));
                added = true;
            }
        }
        let lift = Whole::of(lifted).shl(top);
        least.add(&lift);
        least.less(&most_taken);
        most.add(&lift);
        most.less(&least_taken);
        let floor = least.shr(half);
        if floor != most.shr(half) {
            return None;
        }
        // With nothing added the turn can be its least end. If that is a
        // whole number of halves, the two odd neighbours tie.
        if !added && Whole::of(floor).shl(half) == least {
            return None;
        }
        *step = (floor as u64) << 1 | 1;
    }
    Some(Powers { steps })
}

/// Descartes' rule on law(x + 1) often isolates the root immediately.
#[cfg(feature = "std")]
fn top_reciprocal(law: Vec<i128>) -> Option<(u128, u128)> {
    use crate::polynomial::sturm;
    let degree = law.len() - 1;
    let mut moved = law.clone();
    for low in 0..degree {
        for at in (low..degree).rev() {
            moved[at] = moved[at].checked_add(moved[at + 1])?;
        }
    }
    let signs = moved.iter().filter(|&&c| c != 0).map(|&c| c > 0);
    let changes = signs
        .clone()
        .zip(signs.skip(1))
        .filter(|(a, b)| a != b)
        .count();
    if changes == 0 {
        return None;
    }
    let (mut lo, mut hi) = (0u128, 1u128 << FINE);
    let law = if changes == 1 {
        law
    } else {
        let seq = sturm::squarefree_chain(law).ok()?;
        let end = sturm::variations(&seq, 1, 0).ok()?;
        let mut roots = sturm::variations(&seq, 1, 1).ok()? - end;
        if roots == 0 {
            return None;
        }
        // Count roots strictly above the trial point. Once just one is
        // left, it is simple in seq[0] and sign bisection suffices.
        while roots > 1 && hi - lo > 1 {
            let mid = lo + (hi - lo) / 2;
            let above =
                sturm::variations_by(&seq, |p| Ok(reciprocal_sign(p, mid) as i128)).ok()? - end;
            if above == 0 {
                if reciprocal_sign(&seq[0], mid) == Ordering::Equal {
                    return Some((mid - 1, mid));
                }
                lo = mid;
            } else {
                hi = mid;
                roots = above;
            }
        }
        seq.into_iter().next()?
    };
    while hi - lo > 1 {
        let mid = lo + (hi - lo) / 2;
        if reciprocal_sign(&law, mid) == Ordering::Greater {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    Some((lo, hi))
}

/// Sign of the polynomial at 2^FINE / m, from its homogeneous integer
/// value. Cancel the common power of two before forming the terms.
#[cfg(feature = "std")]
fn reciprocal_sign(law: &[i128], m: u128) -> Ordering {
    let common = m.trailing_zeros();
    let shift = FINE - common as usize;
    let m = m >> common;
    let (mut above, mut below) = (Whole::of(0), Whole::of(0));
    let mut power = Whole::of(1);
    for (i, &a) in law.iter().enumerate().rev() {
        if a != 0 {
            let term = power.times(a.unsigned_abs()).shl(shift * i);
            let sum = if a < 0 { &mut below } else { &mut above };
            sum.add(&term);
        }
        if i != 0 {
            power = power.times(m);
        }
    }
    above.cmp(&below)
}

/// A whole number as little-endian 64-bit limbs, with no high zero limb.
#[cfg(feature = "std")]
#[derive(PartialEq, Eq)]
struct Whole(Vec<u64>);

#[cfg(feature = "std")]
impl Whole {
    fn of(value: u128) -> Self {
        Self(std::vec![value as u64, (value >> 64) as u64]).trimmed()
    }

    fn trimmed(mut self) -> Self {
        while self.0.last() == Some(&0) {
            self.0.pop();
        }
        self
    }

    fn times(&self, by: u128) -> Self {
        let by = [by as u64, (by >> 64) as u64];
        let mut limbs = std::vec![0u64; self.0.len() + 2];
        for (i, &a) in self.0.iter().enumerate() {
            let mut carry = 0u128;
            for (j, &b) in by.iter().enumerate() {
                let cell = u128::from(limbs[i + j]) + u128::from(a) * u128::from(b) + carry;
                limbs[i + j] = cell as u64;
                carry = cell >> 64;
            }
            limbs[i + 2] = carry as u64;
        }
        Self(limbs).trimmed()
    }

    fn shl(&self, bits: usize) -> Self {
        let (whole, part) = (bits / 64, bits % 64);
        let mut limbs = std::vec![0u64; whole];
        let mut carry = 0;
        for &limb in &self.0 {
            limbs.push(limb << part | carry);
            carry = if part == 0 { 0 } else { limb >> (64 - part) };
        }
        limbs.push(carry);
        Self(limbs).trimmed()
    }

    /// The number shifted down by `bits`, which must then fit in `u128`.
    fn shr(&self, bits: usize) -> u128 {
        let (whole, part) = (bits / 64, bits % 64);
        let limb = |at: usize| self.0.get(whole + at).copied().unwrap_or(0);
        let word = |at: usize| match part {
            0 => limb(at),
            _ => limb(at) >> part | limb(at + 1) << (64 - part),
        };
        debug_assert!(self.0.len() <= whole + 3);
        u128::from(word(0)) | u128::from(word(1)) << 64
    }

    fn add(&mut self, other: &Self) {
        let length = self.0.len().max(other.0.len()) + 1;
        self.0.resize(length, 0);
        let mut carry = 0u128;
        for (at, limb) in self.0.iter_mut().enumerate() {
            let cell =
                u128::from(*limb) + u128::from(other.0.get(at).copied().unwrap_or(0)) + carry;
            *limb = cell as u64;
            carry = cell >> 64;
        }
        while self.0.last() == Some(&0) {
            self.0.pop();
        }
    }

    /// Takes `other`, which must not exceed the number.
    fn less(&mut self, other: &Self) {
        let mut borrow = false;
        for (at, limb) in self.0.iter_mut().enumerate() {
            let taken = other.0.get(at).copied().unwrap_or(0);
            let (rest, under) = limb.overflowing_sub(taken);
            let (rest, under_again) = rest.overflowing_sub(u64::from(borrow));
            *limb = rest;
            borrow = under || under_again;
        }
        debug_assert!(!borrow && other.0.len() <= self.0.len());
        while self.0.last() == Some(&0) {
            self.0.pop();
        }
    }
}

#[cfg(feature = "std")]
impl PartialOrd for Whole {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

#[cfg(feature = "std")]
impl Ord for Whole {
    fn cmp(&self, other: &Self) -> Ordering {
        let length = self.0.len().cmp(&other.0.len());
        length.then_with(|| self.0.iter().rev().cmp(other.0.iter().rev()))
    }
}

#[cfg(test)]
mod tests {
    use super::{golden, plastic};
    use crate::closest::closest_pair;
    use std::vec::Vec;

    #[test]
    fn last_valid_order_does_not_wrap_to_the_first_dot() {
        for n in [1 << 53, u64::MAX] {
            assert_eq!(golden(n - 1, n)[1], 1.0_f64.next_down());
            assert_eq!(plastic(n - 1, n)[2], 1.0_f64.next_down());
        }
        assert_eq!(golden(6, 7)[1], 6.5 / 7.0);
        assert_eq!(plastic(1, 0)[2], f64::INFINITY);
        assert_eq!(golden(u64::MAX, u64::MAX)[1], 1.0);
    }

    #[cfg(feature = "experimental")]
    #[test]
    fn coupled_clock_changes_the_golden_turn_not_the_plastic_clock_or_order() {
        // Eliminate ρ: (x²−x−1)³ − (x²−x−1) − 1. `powers` isolates the
        // largest root and certifies rounding with integer arithmetic.
        let sextic = super::powers([-1, -2, -1, 5, 0, -3]).unwrap();
        let clock = super::coupled();
        assert_eq!(clock.steps()[0], sextic.steps()[0]);
        assert_ne!(clock.steps()[0], crate::turn::golden(1));
        for i in [0, 1, 4095, u64::MAX - 1] {
            let [a, b, order] = clock.dot(i, u64::MAX);
            assert_eq!(a, sextic.dot(i, u64::MAX)[0]);
            let [p, _, rank] = plastic(i, u64::MAX);
            assert_eq!([b, order], [p, rank]);
        }
    }

    /// Golden's and plastic's dots are the powers of their laws bit for bit.
    #[cfg(feature = "std")]
    #[test]
    fn golden_and_plastic_are_the_powers_of_their_laws() {
        let flat = super::powers([-1, -1]).unwrap();
        let solid = super::powers([-1, -1, 0]).unwrap();
        assert_eq!(flat.steps(), [0x9E37_79B9_7F4A_7C15]);
        assert_eq!(
            solid.steps(),
            [0xC13F_A9A9_02A6_328F, 0x91E1_0DA5_C79E_7B1D]
        );
        let bits = |shares: &[f64]| shares.iter().map(|s| s.to_bits()).collect::<Vec<_>>();
        for count in [1, u64::MAX] {
            for dot in [0, 1, 2, 1 << 63, u64::MAX] {
                assert_eq!(bits(&flat.dot(dot, count)), bits(&golden(dot, count)));
                assert_eq!(bits(&solid.dot(dot, count)), bits(&plastic(dot, count)));
            }
        }
    }

    /// At the heptagon's law `x³ + x² − 2x − 1` the steps are the odd whole
    /// numbers nearest `2⁶⁴/r` and `2⁶⁴/r²` for `r = 2cos(2π/7)`: by an
    /// 80-digit reference, `2⁶⁴/r` lies 0.887 past the first and `2⁶⁴/r²`
    /// 0.160 past the second.
    #[cfg(feature = "std")]
    #[test]
    fn the_powers_of_the_heptagon_law_round_to_the_nearest_odd_steps() {
        let steps = super::powers([-1, -2, 1]).unwrap();
        assert_eq!(
            steps.steps(),
            [0xCD4B_CA9C_B5C7_0D27, 0xA4A2_78EF_534E_FC7F]
        );
    }

    #[cfg(feature = "std")]
    #[test]
    fn only_the_largest_rest_sets_the_steps() {
        // (x−2)(x−3), (x−3)² and (x−1)(x−3): all turn by one third.
        for law in [[6, -5], [9, -6], [3, -4]] {
            assert_eq!(super::powers(law).unwrap().steps(), [0x5555_5555_5555_5555]);
        }
        assert_eq!(super::powers([5, -4]), None); // (x−2)² + 1
        assert_eq!(super::powers([2, 1, -3]), None); // (x−2)(x²−x−1): top step tied
    }

    /// No rest above one, a double rest at one, too low a degree, and a
    /// rest of two whose step `2⁶³` is a tie between two odd neighbours.
    #[cfg(feature = "std")]
    #[test]
    fn powers_refuse_a_law_without_one_rest_above_one_or_with_a_tied_step() {
        assert_eq!(super::powers([1, 0]), None);
        assert_eq!(super::powers([1, -2]), None);
        assert_eq!(super::powers([5]), None);
        assert_eq!(super::powers([]), None);
        assert_eq!(super::powers([-2, -1]), None);
    }

    /// `α · 2⁹⁴` and `α² · 2⁹⁴` floored, for the reciprocal `α` of the
    /// heptagon's greatest rest: the root of `x³ + 2x² − x − 1` near 0.8,
    /// bisected on 300 binary places in whole numbers outside this crate.
    #[cfg(feature = "std")]
    const HEPTAGON_TURNS: [i128; 2] = [
        15_884_013_314_666_725_986_401_581_642,
        12_737_989_673_057_738_035_822_123_661,
    ];

    /// `2⁶⁴` times the heptagon's turn `a·α + b·α²`, floored and modulo
    /// `2⁶⁴`, from [`HEPTAGON_TURNS`]: within `(|a| + |b|) / 2³⁰` and one
    /// of the turn.
    #[cfg(feature = "std")]
    fn heptagon_turn(turn: [i32; 2]) -> u64 {
        let [a, b] = turn.map(i128::from);
        ((a * HEPTAGON_TURNS[0] + b * HEPTAGON_TURNS[1]) >> 30) as u64
    }

    /// At the turns `[1, 0]`, `[0, 1]` the combinations are the dealer by
    /// powers: equal steps, so equal dots, and the same laws refused.
    #[cfg(feature = "std")]
    #[test]
    fn the_reciprocal_and_its_square_as_combinations_are_the_dealer_by_powers() {
        let laws = [
            [-1, -2, 1], // the heptagon
            [1, -2, -1], // the 14-gon
            [-1, -1, 0], // plastic
            [-1, 0, -1], // supergolden
            [-1, -2, 0], // (x + 1)(x² − x − 1): it factors, and is dealt
            [2, 1, -3],  // (x − 2)(x² − x − 1): a tied step
            [-1, -1, 2], // no certified step
            [1, 0, 0],   // no rest above one
        ];
        let mut dealt = 0;
        for law in laws {
            let by_powers = super::powers(law);
            let combined = super::combinations(law, [[1, 0], [0, 1]]);
            assert_eq!(combined, by_powers, "{law:?}");
            let (Some(by_powers), Some(combined)) = (by_powers, combined) else {
                continue;
            };
            dealt += 1;
            for count in [1, 100_000, u64::MAX] {
                for dot in [0, 1, 2, 99_999, 1 << 63, u64::MAX] {
                    assert_eq!(
                        combined.dot(dot, count).map(f64::to_bits),
                        by_powers.dot(dot, count).map(f64::to_bits)
                    );
                }
            }
        }
        assert_eq!(dealt, 5);
    }

    /// Every heptagon turn with coefficients from −6 to 6 has the odd step
    /// nearest `2⁶⁴` times it by the outside reference, and the least
    /// crowded pair's height step is not the wrapping sum of the rounded
    /// steps by powers.
    #[cfg(feature = "std")]
    #[test]
    fn a_combination_s_step_is_the_odd_number_nearest_the_turn_itself() {
        const HEPTAGON: [i64; 3] = [-1, -2, 1];
        for a in -6..=6 {
            for b in -6..=6 {
                if [a, b] == [0, 0] {
                    continue;
                }
                let turns = [[a, b], [-b, a]];
                let dealer = super::combinations(HEPTAGON, turns).unwrap();
                assert_eq!(
                    dealer.steps(),
                    turns.map(|turn| heptagon_turn(turn) | 1),
                    "{turns:?}"
                );
            }
        }
        let by_powers = super::powers(HEPTAGON).unwrap();
        let [reciprocal, square] = [by_powers.steps()[0], by_powers.steps()[1]];
        let least_crowded = super::combinations(HEPTAGON, [[0, 1], [1, -4]]).unwrap();
        assert_eq!(least_crowded.steps(), [square, 0x3AC1_E6DF_688B_1B2F]);
        let summed = reciprocal.wrapping_sub(square.wrapping_mul(4));
        let apart = least_crowded.steps()[1].wrapping_sub(summed);
        assert!((1..=5).contains(&apart), "{apart}");
    }

    /// Two turns are refused exactly when `a·d = b·c`, at small
    /// coefficients and at both ends of the range.
    #[cfg(feature = "std")]
    #[test]
    fn combinations_refuse_two_turns_that_are_multiples_of_one_number() {
        const HEPTAGON: [i64; 3] = [-1, -2, 1];
        const ENDS: [i32; 2] = [i32::MIN, i32::MAX];
        for turns in [
            [[0, 0], [0, 1]],
            [[1, 0], [0, 0]],
            [[1, 2], [2, 4]],
            [[1, -4], [-1, 4]],
            [[3, 0], [5, 0]],
            [[0, -6], [0, 6]],
            [[i32::MAX, i32::MAX], [i32::MIN, i32::MIN]],
            [[i32::MIN, i32::MIN], [i32::MIN, i32::MIN]],
            [[i32::MIN, 0], [i32::MAX, 0]],
        ] {
            assert_eq!(super::combinations(HEPTAGON, turns), None, "{turns:?}");
        }
        // Each coefficient at an end of the range: by the reference
        // bisection the four turns' steps are these.
        let reference = |turn: [i32; 2]| match turn {
            [i32::MAX, i32::MIN] => 0xE3F0_3DB7_A751_3253_u64,
            [i32::MIN, i32::MAX] => 0xAA21_7EBC_4F98_C409,
            [i32::MIN, i32::MIN] => 0xFB74_FB2D_7A04_564F,
            _ => 0x929C_C146_7CE5_A00B,
        };
        let mut dealt = 0;
        for a in ENDS {
            for b in ENDS {
                for c in ENDS {
                    for d in ENDS {
                        let turns = [[a, b], [c, d]];
                        let dealer = super::combinations(HEPTAGON, turns);
                        if i64::from(a) * i64::from(d) == i64::from(b) * i64::from(c) {
                            assert_eq!(dealer, None, "{turns:?}");
                            continue;
                        }
                        let dealer = dealer.unwrap();
                        assert_eq!(dealer.steps(), turns.map(reference), "{turns:?}");
                        for (step, turn) in dealer.steps().iter().zip(turns) {
                            let off = step.wrapping_sub(heptagon_turn(turn)) as i64;
                            assert!(off.abs() <= 6, "{turn:?} is {off} from the reference");
                        }
                        dealt += 1;
                    }
                }
            }
        }
        // Six of the sixteen have a·d = b·c.
        assert_eq!(dealt, 10);
    }

    /// At a rest of two every combination is a whole number of quarter
    /// turns: `2⁶⁴` times it is even, a tie between two odd numbers, whether
    /// the turn is added, taken or both. Every pair is refused.
    #[cfg(feature = "std")]
    #[test]
    fn combinations_refuse_a_turn_tied_between_two_odd_steps() {
        // (x − 2)(x² + x + 1): one real rest, two.
        const TWO: [i64; 3] = [-2, -1, -1];
        assert_eq!(super::powers(TWO), None);
        for a in -3..=3 {
            for b in -3..=3 {
                for c in -3..=3 {
                    for d in -3..=3 {
                        let turns = [[a, b], [c, d]];
                        assert_eq!(super::combinations(TWO, turns), None, "{turns:?}");
                    }
                }
            }
        }
    }

    /// A binary64 number other than zero as whole `digits · 2^exponent`.
    #[cfg(feature = "std")]
    fn parts(x: f64) -> (i128, i32) {
        let bits = x.to_bits();
        let unit = if x < 0.0 { -1 } else { 1 };
        let digits = unit * ((bits & ((1 << 52) - 1)) | 1 << 52) as i128;
        (digits, (bits >> 52 & 0x7ff) as i32 - 1075)
    }

    /// Sign of a law at a binary64 point other than zero, in whole numbers.
    #[cfg(feature = "std")]
    fn sign_at(law: &[i128], x: f64) -> core::cmp::Ordering {
        let (digits, exponent) = parts(x);
        if exponent < 0 {
            super::dyadic_sign(law, digits, -exponent as usize)
        } else {
            super::dyadic_sign(law, digits << exponent, 0)
        }
    }

    /// The heptagon's law, the 14-gon's, golden's with its factor `x + 1`,
    /// a law with one rest near a thousandth, and golden's own in two
    /// rests: the law changes sign between the neighbours of each returned
    /// rest, or vanishes at it.
    #[cfg(feature = "std")]
    #[test]
    fn real_rests_are_the_law_s_rests_to_the_last_place_greatest_first() {
        fn check<const D: usize>(law: [i64; D]) -> [f64; D] {
            let rests = super::real_rests(law).unwrap();
            assert!(rests.windows(2).all(|pair| pair[0] > pair[1]));
            let whole: Vec<_> = law.into_iter().map(i128::from).chain([1]).collect();
            for rest in rests {
                let (below, above) = (
                    sign_at(&whole, rest.next_down()),
                    sign_at(&whole, rest.next_up()),
                );
                assert!(
                    sign_at(&whole, rest).is_eq() || below != above,
                    "{law:?} {rest}"
                );
            }
            rests
        }
        check([-1, -2, 1]);
        check([1, -2, -1]);
        check([1, -1000, 3]);
        check([-1, -1]);
        assert_eq!(check([-1, -2, 0])[2], -1.0);
    }

    /// The crystal's rests are the heptagon law's, each the nearest
    /// binary64: read in whole numbers, the law changes sign between the
    /// two numbers halfway from a rest to its neighbours.
    #[cfg(feature = "std")]
    #[test]
    fn the_crystal_s_rests_are_its_law_s_each_to_the_nearest_binary64() {
        use crate::clocks::HEPTAGON;
        assert_eq!(super::real_rests([-1, -2, 1]), Some(HEPTAGON));
        let law = [-1, -2, 1, 1];
        for rest in HEPTAGON {
            let (digits, exponent) = parts(rest);
            let halfway = |n: i128| super::dyadic_sign(&law, n, (1 - exponent) as usize);
            let (below, above) = (halfway(2 * digits - 1), halfway(2 * digits + 1));
            assert!(below.is_ne() && below == above.reverse(), "{rest}");
        }
    }

    /// The sign in many limbs is the sign of the whole-number value where
    /// that fits a machine word.
    #[cfg(feature = "std")]
    #[test]
    fn dyadic_sign_is_the_sign_of_the_homogeneous_value() {
        use crate::polynomial::sturm;
        let law = [-1, -2, 1, 1];
        for bits in [0, 1, 7] {
            for n in -300..=300 {
                let value = sturm::at(&law, n, 1 << bits).unwrap();
                assert_eq!(
                    super::dyadic_sign(&law, n, bits),
                    value.cmp(&0),
                    "{n} {bits}"
                );
            }
        }
    }

    /// Plastic's law has a complex pair, `(x − 1)²(x + 2)` a repeated rest,
    /// the last a coefficient past the size read, and the empty law no rest.
    #[cfg(feature = "std")]
    #[test]
    fn real_rests_refuse_a_law_without_all_its_rests_real_and_apart() {
        assert_eq!(super::real_rests([-1, -1, 0]), None);
        assert_eq!(super::real_rests([2, -3, 0]), None);
        assert_eq!(super::real_rests([-1, -(1 << 33), 0]), None);
        assert_eq!(super::real_rests([]), None);
    }

    /// The closest pair of points in the unit cube of `D` dimensions, edges
    /// not joined, over the spacing `count^(-1/D)`.
    fn closest<const D: usize>(points: &[[f64; D]]) -> f64 {
        closest_pair(points) / (points.len() as f64).powf(-1.0 / D as f64)
    }

    /// Over these counts, Fibonacci and powers of two among them, the
    /// closest pair sits at 0.945 to 1.000 of the spacing on the square and
    /// 0.926 to 1.045 in the cube; a brute-force pass agrees at 1,000.
    #[test]
    fn the_covers_keep_dots_apart_on_the_square_and_in_the_cube() {
        for count in [
            1_000_u64, 1_597, 2_000, 2_584, 4_096, 6_765, 10_000, 17_711, 32_768,
        ] {
            let flat: Vec<_> = (0..count).map(|dot| golden(dot, count)).collect();
            let solid: Vec<_> = (0..count).map(|dot| plastic(dot, count)).collect();
            let shares = flat.iter().flatten().chain(solid.iter().flatten());
            assert!(shares.into_iter().all(|s| (0.0..1.0).contains(s)));
            let (square, cube) = (closest(&flat), closest(&solid));
            assert!(square > 0.9 && cube > 0.9, "{count}: {square} {cube}");
        }
    }

    /// A closed interval of reals. Each operation rounds its ends outward,
    /// so the interval holds the exact result.
    #[cfg(feature = "std")]
    #[derive(Clone, Copy, Debug)]
    struct Span(f64, f64);

    #[cfg(feature = "std")]
    impl Span {
        fn of(x: f64) -> Self {
            Self(x, x)
        }
        fn out(lo: f64, hi: f64) -> Self {
            Self(lo.next_down(), hi.next_up())
        }
        fn add(self, o: Self) -> Self {
            Self::out(self.0 + o.0, self.1 + o.1)
        }
        fn sub(self, o: Self) -> Self {
            Self::out(self.0 - o.1, self.1 - o.0)
        }
        fn mul(self, o: Self) -> Self {
            let p = [self.0 * o.0, self.0 * o.1, self.1 * o.0, self.1 * o.1];
            Self::out(
                p.into_iter().fold(f64::INFINITY, f64::min),
                p.into_iter().fold(f64::NEG_INFINITY, f64::max),
            )
        }
        /// By a positive divisor.
        fn div(self, o: Self) -> Self {
            assert!(o.0 > 0.0);
            self.mul(Self::out(1.0 / o.1, 1.0 / o.0))
        }
        fn sqrt(self) -> Self {
            Self::out(self.0.sqrt(), self.1.sqrt())
        }
        /// `sin(πθ)` for `θ` in `[0, ½)`.
        fn sin_pi(self) -> Self {
            let pi = Self::out(core::f64::consts::PI, core::f64::consts::PI);
            pi.mul(self).sin()
        }
        /// `sin y` where the sine rises, `y` in `[0, 1.57]`: its series
        /// stopped after a negative term lies below it and after a positive
        /// term above it.
        fn sin(self) -> Self {
            assert!(self.0 >= 0.0 && self.1 <= 1.57);
            let series = |y: Self, terms: usize| {
                let (mut sum, mut term) = (y, y);
                for k in 1..terms {
                    let n = (2 * k) as f64 * (2 * k + 1) as f64;
                    term = Self::of(0.0).sub(term.mul(y).mul(y).div(Self::of(n)));
                    sum = sum.add(term);
                }
                sum
            };
            Self(series(Self::of(self.0), 4).0, series(Self::of(self.1), 5).1)
        }
    }

    /// `π` times the squared distance, in spacings, between the golden
    /// disk's dots `a − ½` and `a + q − ½` whose turns lie `θ` apart:
    /// `q²/(√a + √b)² + 4√(ab) sin²(πθ)` with `b = a + q`.
    #[cfg(feature = "std")]
    fn golden_pair(q: u64, a: f64, theta: Span) -> Span {
        let (a, b) = (Span::of(a), Span::of(a + q as f64));
        let q = Span::of(q as f64);
        let sum = a.sqrt().add(b.sqrt());
        let sin = theta.sin_pi();
        q.mul(q)
            .div(sum.mul(sum))
            .add(Span::of(4.0).mul(a.mul(b).sqrt()).mul(sin).mul(sin))
    }

    /// Once both dots exist (n ≥ 4), dots 0 and 3 attain the minimum:
    /// for the exact turn `1/φ` and for the library's step on the `2⁶⁴`
    /// circle up to `2⁵²` dots. A dot's distance from another, in spacings,
    /// depends only on their indices, so the proof runs over all pairs at
    /// once. Differences below 100 are enumerated outward until a convex
    /// lower bound rises past the pair; larger differences are covered by
    /// the bound in `docs/research/phase/closest-pairs.md`, whose constants
    /// are checked here. All arithmetic is in outward-rounded intervals.
    #[cfg(feature = "std")]
    #[test]
    fn dots_zero_and_three_hold_the_golden_disk_closest_pair_at_every_count() {
        let root5 = Span::of(5.0).sqrt();
        let exact = |q: u64| {
            let x = Span::of(q as f64)
                .mul(root5.sub(Span::of(1.0)))
                .mul(Span::of(0.5));
            let off = x.sub(Span::of(x.0.round()));
            assert!(off.0 > 0.0 || off.1 < 0.0);
            if off.0 > 0.0 {
                off
            } else {
                Span::of(0.0).sub(off)
            }
        };
        // Positions on the 2⁶⁴ circle: the difference is exact in integers.
        let grid = |q: u64| {
            let p = crate::turn::golden(q);
            let d = p.min(p.wrapping_neg()) as f64;
            Span::out(d, d).mul(Span::of(2f64.powi(-64)))
        };
        // The step is the odd whole number nearest 2⁶⁴/φ, certified.
        assert_eq!(
            super::powers([-1, -1]).unwrap().steps(),
            [crate::turn::golden(1)]
        );
        for theta in [&exact as &dyn Fn(u64) -> Span, &grid] {
            let pair = golden_pair(3, 0.5, theta(3));
            for q in 1..100_u64 {
                let sin = theta(q).sin_pi();
                let s = sin.mul(sin);
                let q2 = Span::of((q * q) as f64);
                for k in 0_u64.. {
                    let a = k as f64 + 0.5;
                    if (q, k) != (3, 0) {
                        let d = golden_pair(q, a, theta(q));
                        assert!(d.0 > pair.1, "dots {k} and {}", k + q);
                    }
                    // q²/(4b) + 4as is below the pair's sum, convex in a,
                    // and here rising and past it.
                    let b = Span::of(a + q as f64);
                    let four = Span::of(4.0);
                    let low = q2.div(four.mul(b)).add(four.mul(Span::of(a)).mul(s));
                    let slope = four.mul(s).sub(q2.div(four.mul(b).mul(b)));
                    if low.0 > pair.1 && slope.0 >= 0.0 {
                        break;
                    }
                }
            }
            // From 100 on: qθ is at least 1/(√5 + 1/200), less 2⁻⁸ on the
            // grid up to a difference of 2²⁸. Where sin(πθ) < 1/32,
            // πθ < 1/16 and 1 − 2sin(πθ) > 15/16.
            assert!(Span::of(1.0 / 16.0).sin().0 > 1.0 / 32.0);
            let c = Span::of(1.0)
                .div(root5.add(Span::of(1.0).div(Span::of(200.0))))
                .sub(Span::of(2f64.powi(-8)));
            let pi = Span::out(core::f64::consts::PI, core::f64::consts::PI);
            let shrink = Span::of(1.0).sub(Span::of(1.0 / 256.0).div(Span::of(6.0)));
            let far = Span::of(2.0)
                .mul(pi)
                .mul(c)
                .mul(shrink)
                .mul(Span::of(15.0 / 16.0));
            assert!(far.0 > pair.1 && 100.0 / 32.0 > pair.1);
            // Past a difference of 2²⁸, up to 2⁵² dots, q²/(4b) ≥ 4.
            assert!(4.0 > pair.1);
        }
    }
}
