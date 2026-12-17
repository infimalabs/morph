//! Step one signed pump state, read its margin and its station, and list the
//! states one tick earlier.
//!
//! Unstable: this module exists only under the `experimental` Cargo feature.
//! Its names and contracts may change or disappear.
//!
//! The forward [`tick`] at charge `q` sends a state `x` to `(2x³ + 1) / (3x² − q)`, one
//! Newton step toward a solution of `x³ = 1 + q x`. Unity, plastic and golden
//! are positive resting values at charges 0, 1 and 2. A positive start need
//! not stay positive: at charge 2, `0.5` lands exactly on the fixed point `−1`.
//! [`hold`] accepts the caller's starting value and holds one charge for a
//! bounded number of ticks. It reports a small last step, a refusal, or an
//! exhausted budget; it does not assume that all starting values converge.
//! For a positive start, [`entry`] classifies the next move without taking it.
//! [`slope`] is the tick's exact derivative, and [`two_cycles`] lists the
//! starts that one tick exchanges, with how far two ticks stretch near them.
//! [`tick_at`] and [`hold_at`] accept a [`CubicStep`] and drive either station
//! family in its own coordinate. Both advance time; [`earlier_at`] lists the
//! states one such tick earlier. [`entry`], [`margin`], [`station`],
//! [`other_rests`] and [`earlier`] describe only the forward cubic.
//!
//! **Changing charges within the forward family.** From unity, any sequence in `[-1,1]`
//! stays positive in real arithmetic. More generally, let `r` be the positive
//! rest at the smallest allowed charge. Starting at or above `r`, no throw
//! or pole is possible if the largest charge is strictly below `3r²`.
//! This is a sufficient interval bound, not a claim that every wider drive
//! fails. Outside it, even below the cubic fold `3 / cbrt(4)` a tick can
//! throw, but the held subfold charge has no negative root to settle on.
//! At the fold the double negative root has zero margin. Above it two simple
//! negative roots exist: a throw can settle on one if the charge is held.
//! See [`entry`] for the proof and the distinction between a throw and a lock.
//!
//! State to keep: the state, and the charge applied at each tick. A tick is
//! not reversible from its landing alone, because up to three earlier states
//! share one landing. Keep which of them was taken, an index into [`earlier`],
//! and undo a drive in reverse order. A reduced reading: [`station`] names a
//! charge only for a state at rest, and the landing without the recorded index
//! does not name the state before it.
//!
//! A branch index does not guarantee floating-point rollback. Near a resting
//! value, rounding a landing can merge or remove branches. Near a pole, even
//! the nearest representable predecessor can give a noticeably different
//! landing. Save the old `f64` itself for bitwise undo. The real-arithmetic
//! drive bound is not a bitwise error bound or a promise of recovery after a throw.
//!
//! ```
//! use morph::experimental::pump::{earlier, tick};
//!
//! // Drive unity's resting state through plastic, golden and unity, noting at
//! // each tick which of the listed earlier states it came from.
//! let commands = [1.0, 2.0, 0.0];
//! let (start, mut state, mut taken) = (1.0_f64, 1.0_f64, [0; 3]);
//! for (index, &charge) in taken.iter_mut().zip(&commands) {
//!     let next = tick(state, charge).unwrap();
//!     let came_from = |x: &Option<f64>| x.is_some_and(|x| (x - state).abs() < 1e-9);
//!     *index = earlier(next, charge).iter().position(came_from).unwrap();
//!     state = next;
//! }
//! let landing = state;
//!
//! // Undo in reverse order from the landing, the commands and the notes.
//! for (&index, &charge) in taken.iter().zip(&commands).rev() {
//!     state = earlier(state, charge)[index].unwrap();
//! }
//! assert!((state - start).abs() < 1e-9);
//!
//! // The landing alone leaves three candidates for the state before it.
//! assert_eq!(earlier(landing, 0.0).iter().flatten().count(), 3);
//! ```
//!
//! The `pump_degree` example compares this cubic API with degrees two to seven;
//! no general-degree library operation is implied.
#![doc = ::core::include_str!("../../docs/proofs/pump/degree.md")]
#![doc = ::core::include_str!("../../docs/proofs/pump/pi.md")]

use crate::cubic::{CubicStep, Orientation};

/// Nearest `f64` to the forward cubic's fold charge `3/∛4`. Use this
/// coordinate to label a sweep, not to request exact root coincidence:
/// it lies **below** the fold, while its next representable neighbor is above.
/// [`RestCharge::Fold`] names the algebraic landmark without rounding.
///
/// ```
/// use morph::experimental::{dial, pump::{FOLD_CHARGE, RestCharge, RestPair, other_rests}};
/// let x = dial::fold().rest;
/// assert_eq!(other_rests(x, RestCharge::Fold), Some(RestPair::Coincident(-x / 2.0)));
/// assert!(matches!(other_rests(x, RestCharge::Known(FOLD_CHARGE)), Some(RestPair::Spiraling { .. })));
/// assert!(matches!(other_rests(x, RestCharge::Known(FOLD_CHARGE.next_up())), Some(RestPair::Real { .. })));
/// ```
pub const FOLD_CHARGE: f64 = 1.889_881_574_842_309_7;

// For finite binary64 charges: the exact fold lies strictly between
// FOLD_CHARGE and its successor. See the integer bracket in DIAL.CHART.
pub(super) fn below_fold(q: f64) -> bool {
    q <= FOLD_CHARGE
}

/// Append one trace to a chronological two-register carrier product.
///
/// For `v_next = y*v - old`, pass the row-major product so far (initially
/// `[one, zero, zero, one]`). The result is `S(y) * product`, not the reverse.
/// Supply `mul_sub(y, v, old)` in the caller's arithmetic: an exact value, or
/// an outward enclosure of `y*v - old` for interval inputs. The product alone
/// does not establish that the trace sequence will repeat.
#[must_use]
pub fn carrier_append<T: Copy>(
    [a, b, c, d]: [T; 4],
    y: T,
    mul_sub: impl Fn(T, T, T) -> T,
) -> [T; 4] {
    [mul_sub(y, a, c), mul_sub(y, b, d), a, b]
}

/// One tick at `charge`, or `None` when the denominator is zero or the result
/// is not finite.
pub fn tick(state: f64, charge: f64) -> Option<f64> {
    let denominator = margin(state, charge)?;
    if denominator == 0.0 {
        return None;
    }
    let next = (2.0 * state * state * state + 1.0) / denominator;
    next.is_finite().then_some(next)
}

/// The exact slope of [`tick`] at `state`: `6x·L(x)/L′(x)²` for the law
/// `L(x) = x³ − qx − 1`, or `None` exactly where [`tick`] refuses or when the
/// slope is not finite.
///
/// It is computed as `(6x/L′(x))·(x − tick(x))`, so it is defined on the
/// whole of the tick's domain without forming `x³` or `L′²`. It is zero at a
/// rest and at `x = 0`, and tends to `2/3` far out. Near a rest it reads the
/// small slope to an absolute error of a few rounding units, not a relative one.
///
/// ```
/// use morph::experimental::pump::{slope, tick};
///
/// // At charge 2 the tick sends 1 to 3; at charge 3, 1 is a pole.
/// assert_eq!(tick(1.0, 2.0), Some(3.0));
/// // N′(1) = 6·1·(1 − 2 − 1)/(3 − 2)² = −12.
/// assert_eq!(slope(1.0, 2.0), Some(-12.0));
/// assert_eq!(slope(0.0, 2.0), Some(0.0));
/// assert_eq!(slope(1.0, 3.0), None);
/// ```
pub fn slope(state: f64, charge: f64) -> Option<f64> {
    let next = tick(state, charge)?;
    let denominator = margin(state, charge)?;
    let slope = 6.0 * state / denominator * (state - next);
    slope.is_finite().then_some(slope)
}

/// A binary64 estimate of a real exchange under the forward Newton map.
/// Near a pole the rounded states need not exchange under [`tick`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TwoCycle {
    /// The two states, lower first.
    pub states: [f64; 2],
    /// Product of the two derivatives on the mathematical cycle, estimated
    /// before rounding its states for [`tick`]. Magnitude above one repels;
    /// a cycle through zero is flat.
    pub stretch: f64,
}

// Last binary64 below (675/343)^(1/3). The test cubes both neighbors as integers.
const BELOW_BIRTH: f64 = 1.253_150_459_234_085_4;

/// The real two-cycles of the forward [`tick`] at `charge`, ordered by the
/// sum of their states, or all `None` for a non-finite charge.
///
/// If one tick sends `x` to `y` and `y` back to `x` with `x ≠ y`, then
/// subtracting and adding the two tick equations and dividing by `x − y`
/// gives, for `s = x + y` and `p = xy`,
///
/// `4s³ − 7qs − 5 = 0` and `p = (2s² − q)/5`.
///
/// The states must be distinct (`s² − 4p > 0`) and neither may be a pole.
/// Below `3∛25/7` there are no real exchanges. At that birth one pair occurs
/// twice; between birth and `3/∛4` there are two pairs. At the exact fold one
/// pair collapses and the other contains a pole, leaving **none**. Above it
/// there is one. Neither threshold is a binary64 charge.
///
/// The comparisons against both thresholds are exact. The states and stretch
/// are estimates. A cycle is dropped if its tick overflows. Near the fold,
/// rounding a state can change its landing substantially or even give zero
/// [`margin`]. This is not a test that a computed orbit repeats.
/// At `q = ∛2` one cycle is `{−1/q, 0}` with zero stretch.
///
/// ```
/// use morph::experimental::pump::{tick, two_cycles};
///
/// // At charge 2 exactly one real two-cycle; it repels.
/// let cycles: Vec<_> = two_cycles(2.0).into_iter().flatten().collect();
/// let [cycle] = cycles[..] else { panic!("one cycle") };
/// let [a, b] = cycle.states;
/// assert!((tick(a, 2.0).unwrap() - b).abs() < 1e-14);
/// assert!((tick(b, 2.0).unwrap() - a).abs() < 1e-14);
/// assert!(cycle.stretch > 100.0);
/// // At or below zero charge there are none.
/// assert_eq!(two_cycles(-1.0), [None; 3]);
/// ```
pub fn two_cycles(charge: f64) -> [Option<TwoCycle>; 3] {
    let q = charge;
    if !q.is_finite() || q <= BELOW_BIRTH {
        return [None; 3];
    }
    // Newton on a simple sum only. In [birth, 2) the positive root
    // lies between 1.7 and 2.1. For q >= 2 the only useful sum is
    // the middle root in (−0.4, 0); no need to cube a large charge.
    let mut s = if q < 2.0 { 2.0 } else { 0.0 };
    for _ in 0..5 {
        s = (8.0 * s * s * s + 5.0) / (12.0 * s * s - 7.0 * q);
    }
    let width = |s: f64| (4.0 * q - 3.0 * s * s) / 5.0;
    let divisor = |s: f64| 12.0 * s * s - q;
    let pair = |s: f64, width_squared: f64, divisor: f64| {
        let product = (2.0 * s * s - q) / 5.0;
        let large = 0.5 * (s - width_squared.sqrt());
        TwoCycle {
            states: [large, product / large],
            // The two tick denominators multiply to −width_squared * divisor / 5.
            stretch: 180.0 * (product / divisor),
        }
    };
    if q >= 2.0 {
        let cycle = pair(s, width(s), divisor(s));
        // The larger magnitude exhausts the tick numerator first.
        return [None, tick(cycle.states[0], q).map(|_| cycle), None];
    }

    // Keep the low part of q³ to measure the gaps, not to choose sides.
    let square = q * q;
    let cube = square * q;
    let tail = square.mul_add(q, -cube) + q.mul_add(q, -square) * q;
    let birth = 343.0_f64.mul_add(cube, -675.0) + 343.0 * tail;
    let fold = (4.0 * cube - 27.0) + 4.0 * tail;
    // Divide the Vandermonde by the derivative at the positive sum h.
    let h = s;
    let gap = birth.sqrt() / (12.0 * h * h - 7.0 * q);
    let low = -0.5 * (h + gap);
    let middle = 1.25 / (low * h);
    // At the fold the low pair merges and the middle pair hits a pole.
    // Recover the vanishing factors from the products over all three sums.
    let wide = width(middle);
    let first = below_fold(q).then(|| {
        let narrow = fold / (80.0 * width(h) * wide);
        pair(low, narrow, divisor(low))
    });
    let second = pair(middle, wide, -100.0 * fold / (divisor(h) * divisor(low)));
    [first, Some(second), None]
}

/// One native Newton step on the law selected by `command`. Forward uses
/// `x³ − qx − 1`; reciprocal uses `x³ + qx² − 1` **at the same charge**.
/// The input is the current signed state, unchanged even when switching
/// families. This neither takes its reciprocal nor undoes the last tick.
///
/// At the five named charges there are ten labels, nine positive rests:
/// the two commands at zero use the same polynomial and the same tick.
/// As with [`tick`], a zero or nonfinite denominator or a nonfinite landing
/// refuses the move. The reciprocal denominator is `x(3x + 2q)`.
///
/// ```
/// use morph::cubic::{CubicStep, Orientation::{Forward, Reciprocal}};
/// use morph::experimental::pump::tick_at;
///
/// let supergolden = CubicStep::new(-1.0, Reciprocal).unwrap();
/// let supersilver = CubicStep::new(-2.0, Reciprocal).unwrap();
/// let golden = CubicStep::new(2.0, Forward).unwrap();
/// let x = tick_at(1.0, supergolden).unwrap();
/// assert_eq!(x, 2.0);
/// assert_eq!(tick_at(x, supersilver), Some(2.25));
/// assert_eq!(tick_at(x, golden), Some(1.7)); // same state, other law
/// ```
pub fn tick_at(state: f64, command: CubicStep) -> Option<f64> {
    let q = command.charge();
    if command.orientation() == Orientation::Forward || q == 0.0 {
        return tick(state, q);
    }
    let slope = state * (3.0 * state + 2.0 * q);
    if !slope.is_finite() || slope == 0.0 {
        return None;
    }
    let next = (state * state * (2.0 * state + q) + 1.0) / slope;
    next.is_finite().then_some(next)
}

/// Why [`hold`] or [`hold_at`] stopped. `ticks` counts successful updates;
/// `state` is the last accepted value, or the original input if there was none.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Hold {
    /// The last accepted step met the movement tolerance.
    Rested { state: f64, ticks: usize },
    /// Invalid input or a refused step. The failed attempt is not counted.
    Refused { state: f64, ticks: usize },
    /// The budget ran out. A long transient and a cycle are not distinguished.
    NotSettled { state: f64, ticks: usize },
}

/// Apply at most `limit` ticks from `start`, without changing the charge.
///
/// A finite input with zero budget is untested (`NotSettled`); nonfinite
/// input is `Refused` even with zero budget. `Rested` means the last two
/// states differ by at most `1e-13 * (1 + |new state|)`. It is neither a
/// bound on root error nor proof that the rounded value will never change.
///
/// Above the fold `3 / cbrt(4)` (about 1.89), different starts can reach
/// different signed roots. At `charge = cbrt(2)`, zero instead cycles
/// between `0` and `-1/charge` in exact arithmetic. A negative landing is
/// not itself a stop.
///
/// ```
/// use morph::experimental::pump::{hold, Hold};
///
/// let Hold::Rested { state: positive, .. } = hold(2.0, 2.0, 32) else { panic!() };
/// let Hold::Rested { state: negative, ticks } = hold(0.5, 2.0, 32) else { panic!() };
/// assert!((positive - (1.0 + 5.0_f64.sqrt()) / 2.0).abs() < 1e-12);
/// assert_eq!((negative, ticks), (-1.0, 2)); // landing, then one unchanged tick
/// ```
pub fn hold(start: f64, charge: f64, limit: usize) -> Hold {
    if !charge.is_finite() {
        return Hold::Refused {
            state: start,
            ticks: 0,
        };
    }
    hold_with(start, limit, |x| tick(x, charge))
}

/// Hold a family-selected command using [`tick_at`]. The budget, refusal,
/// and last-step stopping criterion are the same as for [`hold`]. A named
/// positive rest is not a guarantee that an arbitrary start will reach it.
pub fn hold_at(start: f64, command: CubicStep, limit: usize) -> Hold {
    hold_with(start, limit, |x| tick_at(x, command))
}

/// Hold `start` under any tick, with the budget, refusal and last-step rule
/// of [`hold`]. A `step` that returns `None` or a nonfinite value refuses
/// without counting the tick or replacing the last accepted state. The hold
/// rests once two successive states differ by at most `1e-13 * (1 + |new state|)`.
/// This is a step-size test, not a bound on root error.
///
/// ```
/// use morph::experimental::laguerre::MonicLaw;
/// use morph::experimental::pump::{Hold, hold_with};
///
/// // Laguerre's tick on golden's forward law x³ − 2x − 1.
/// let law = MonicLaw::new(&[-1.0, -2.0, 0.0]).unwrap();
/// let Hold::Rested { state, ticks } = hold_with(0.5, 32, |x| law.tick(x)) else { panic!() };
/// assert!((state - (1.0 + 5.0_f64.sqrt()) / 2.0).abs() < 1e-12 && ticks < 8);
/// ```
pub fn hold_with(start: f64, limit: usize, step: impl Fn(f64) -> Option<f64>) -> Hold {
    if !start.is_finite() {
        return Hold::Refused {
            state: start,
            ticks: 0,
        };
    }
    let mut state = start;
    for ticks in 0..limit {
        let Some(next) = step(state).filter(|x| x.is_finite()) else {
            return Hold::Refused { state, ticks };
        };
        if (next - state).abs() <= 1e-13 * (1.0 + next.abs()) {
            return Hold::Rested {
                state: next,
                ticks: ticks + 1,
            };
        }
        state = next;
    }
    Hold::NotSettled {
        state,
        ticks: limit,
    }
}

/// The finite denominator of the tick, `3x² − q`, or `None` on nonfinite
/// arithmetic. `Some(0.0)` is a pole. For a positive state a negative margin
/// means an accepted tick lands negative; it does not predict a later return.
pub fn margin(state: f64, charge: f64) -> Option<f64> {
    let value = 3.0 * state * state - charge;
    value.is_finite().then_some(value)
}

/// The first move from a positive state at unit gain, classified by its margin.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Entry {
    /// Positive margin; a finite landing is positive.
    Safe,
    /// Zero margin; there is no finite affine intersection.
    Pole,
    /// Negative margin; a finite landing is negative, not necessarily locked.
    Thrown,
}

/// Read the sign of [`margin`] without evaluating [`tick`] or changing state.
/// Returns `None` outside positive states or when the margin is not finite.
/// Classification uses the same rounded denominator as `tick`, not a tolerance;
/// it does not guarantee the numerator or quotient fits in `f64`.
///
/// See [DIAL.ENTRY.M](#dialentrym) and [DIAL.ENTRY.G](#dialentryg) below.
///
/// ```
/// use morph::experimental::pump::{entry, Entry};
/// assert_eq!(entry(1.0, 2.0), Some(Entry::Safe));
/// assert_eq!(entry(1.0, 3.0), Some(Entry::Pole));
/// assert_eq!(entry(1.0, std::f64::consts::PI), Some(Entry::Thrown));
/// assert_eq!(entry(-1.0, 3.0), None);
/// ```
///
#[doc = ::core::include_str!("../../docs/proofs/pump/entry.md")]
pub fn entry(state: f64, charge: f64) -> Option<Entry> {
    if state <= 0.0 {
        return None;
    }
    let m = margin(state, charge)?;
    Some(if m > 0.0 {
        Entry::Safe
    } else if m < 0.0 {
        Entry::Thrown
    } else {
        Entry::Pole
    })
}

/// The charge at which `state` rests, `x² − 1/x`, or `None` at zero or when
/// the result is not finite. For a state still moving this is the charge that
/// would hold it where it is, not the charge being applied.
pub fn station(state: f64) -> Option<f64> {
    if state == 0.0 {
        return None;
    }
    let charge = state * state - 1.0 / state;
    charge.is_finite().then_some(charge)
}

/// Evidence for the charge at which a supplied real state rests.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum RestCharge {
    /// Check the supplied rest against this binary64 charge.
    Known(f64),
    /// Infer the charge with [`station`]; cannot authenticate that the pump settled.
    FromRest,
    /// The caller means the exact algebraic fold `3 / cbrt(4)`, not its rounded neighbor.
    Fold,
}

/// The two other roots of the rest equation, not predecessors of a tick.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum RestPair {
    /// Two real roots, in increasing order. Sorting is not a cyclic orientation.
    Real { lower: f64, upper: f64 },
    /// Roots `real ± i*imag`, with `imag > 0`; this describes roots, not measured motion.
    Spiraling { real: f64, imag: f64 },
    /// The other two roots are the same (simple input at the explicitly named fold).
    Coincident(f64),
}

/// Read the other two solutions from a real algebraic rest without driving the pump.
/// Filter candidates by a scaled cubic residual; see [DIAL.SWAP.M](#dialswapm)
/// and [DIAL.SWAP.G](#dialswapg) for the formula, domains and numerical limits.
///
/// ```
/// use morph::experimental::pump::{other_rests, RestCharge, RestPair};
/// let Some(RestPair::Real { lower, upper }) = other_rests(-1.0, RestCharge::Known(2.0)) else { panic!() };
/// assert!((upper - (1.0 + 5.0_f64.sqrt()) / 2.0).abs() < 1e-15);
/// assert!((lower + upper - 1.0).abs() < 1e-15);
/// assert_eq!(other_rests(1.0, RestCharge::Known(2.0)), None);
/// ```
#[doc = ::core::include_str!("../../docs/proofs/pump/swap.md")]
pub fn other_rests(x: f64, charge: RestCharge) -> Option<RestPair> {
    let q = match charge {
        RestCharge::Known(q) => q,
        RestCharge::FromRest => station(x)?,
        RestCharge::Fold => FOLD_CHARGE,
    };
    let m = margin(x, q)?;
    let scale = (x * x * x).abs().max((q * x).abs()).max(1.0);
    let residual = x.mul_add(x, -q).mul_add(x, -1.0);
    if x == 0.0 || m == 0.0 || !scale.is_finite() || residual.abs() > 32.0 * f64::EPSILON * scale {
        return None;
    }
    if charge == RestCharge::Fold {
        return (x > 0.0).then_some(RestPair::Coincident(-0.5 * x));
    }
    // The compensated discriminant measures separation, not the fold side.
    let qq = q * q;
    let four_q = 4.0 * q;
    let delta = four_q
        .mul_add(q.mul_add(q, -qq), four_q.mul_add(qq, -27.0))
        .abs();
    if !delta.is_finite() || delta == 0.0 {
        return None;
    }
    if below_fold(q) {
        let imag = 0.5 * delta.sqrt() / m.abs();
        return (x > 0.0 && imag > 0.0 && imag.is_finite()).then_some(RestPair::Spiraling {
            real: -0.5 * x,
            imag,
        });
    }
    // For negative x, deflate instead of dividing by a nearly vanishing margin:
    // (y-z)²=x²-4/x, a sum of positive terms. For positive x, d/m avoids
    // cancellation in that deflated discriminant near the fold.
    let gap = if x < 0.0 {
        x.mul_add(x, -4.0 / x).sqrt()
    } else {
        delta.sqrt() / m.abs()
    };
    let far = -0.5 * x - 0.5 * gap.copysign(x);
    let near = (1.0 / x) / far;
    (far.is_finite() && near.is_finite() && far != near && near != 0.0).then_some(RestPair::Real {
        lower: far.min(near),
        upper: far.max(near),
    })
}

/// Approximate the distinct real predecessors of a landing, ascending with
/// `None` padding. Return no candidates if the inverse coefficients exceed
/// the finite working range. A candidate is listed only if [`tick`] carries it
/// back to within `2⁻²⁶·(1 + |state|)` of `state`. This is a bound on the
/// landing error, not on the recovered state. See [`earlier_at`].
///
/// Even the **right branch** may not identify the old `f64`. At zero charge
/// the exact tick increases strictly for `x > 1`. These adjacent starts on
/// that branch nevertheless produce the same represented landing:
///
/// ```
/// use morph::experimental::pump::{earlier, tick};
///
/// let a = 1.25_f64;
/// let starts = [a, a.next_up()];
/// let y = 157.0_f64 / 150.0;
/// assert_eq!(starts.map(|x| tick(x, 0.0)), [Some(y); 2]);
///
/// let candidate = earlier(y, 0.0).into_iter().flatten().find(|&x| x > 1.0).unwrap();
/// assert!((tick(candidate, 0.0).unwrap() - y).abs() <= f64::EPSILON.sqrt() * (1.0 + y));
///
/// // If these two starts are the entire menu, save one bit before the tick.
/// // Neither the common landing nor the branch choice supplies that bit.
/// for x in starts {
///     let high = x != a;
///     let restored = f64::from_bits(a.to_bits() + u64::from(high));
///     assert_eq!(restored.to_bits(), x.to_bits());
/// }
/// ```
pub fn earlier(state: f64, charge: f64) -> [Option<f64>; 3] {
    let y = state;
    let constant = charge.mul_add(y, 1.0);
    let at_y = (-y).mul_add(y, charge).mul_add(y, 1.0);
    predecessors(y, 0.0, constant, at_y, |x| tick(x, charge))
}

/// The predecessors of a [`tick_at`] landing under the same labelled
/// command, on the same signed state, in the format of [`earlier`].
/// Forward commands and the zero charge return exactly [`earlier`].
///
/// A reciprocal landing `y` comes from the real roots of
/// `2x³ + (q − 3y)x² − 2qyx + 1 = 0`, excluding the poles `0` and `−2q/3`
/// of the native step; an approximation refused by [`tick_at`] is omitted.
/// The turning points of this cubic are `−q/3` and `y`, so one solver serves
/// both families: the forward cubic is the same shape about `0`.
///
/// Clearing the denominator `x(3x + 2q)` adds a root at a pole exactly
/// when the law has a double root there, at the fold charge `3 / cbrt(4)`
/// and state `−cbrt(2)`. That would be a root for **every** target. No `f64`
/// charge equals the fold. Near it, moving a candidate by one ulp can move
/// its landing by order one. Both families therefore check the actual tick,
/// not just the cleared cubic. The tolerance factor `2⁻²⁶ = sqrt(f64::EPSILON)`
/// allows about half a significand of error relative to `1 + |state|`.
/// This gives an absolute allowance near zero and scales with large targets.
/// A sensitive candidate is kept if its represented landing passes; a missing
/// candidate does not prove that no real predecessor exists. Store the old
/// represented state for bitwise undo.
///
/// ```
/// use morph::cubic::{CubicStep, Orientation::{Forward, Reciprocal}};
/// use morph::experimental::pump::{earlier_at, tick_at};
///
/// // Supergolden sends unity to 2; so do (5 − √33)/4 and (5 + √33)/4.
/// let supergolden = CubicStep::new(-1.0, Reciprocal).unwrap();
/// let [Some(low), Some(one), Some(high)] = earlier_at(2.0, supergolden) else { panic!() };
/// assert_eq!(one, 1.0);
/// assert!((low - (5.0 - 33_f64.sqrt()) / 4.0).abs() < 1e-15);
/// assert!((high - (5.0 + 33_f64.sqrt()) / 4.0).abs() < 1e-15);
///
/// // Record a mixed drive and the branch taken at each tick.
/// let supersilver = CubicStep::new(-2.0, Reciprocal).unwrap();
/// let golden = CubicStep::new(2.0, Forward).unwrap();
/// let commands = [supergolden, supersilver, golden];
/// let (mut state, mut taken) = (1.0_f64, [0; 3]);
/// for (index, &command) in taken.iter_mut().zip(&commands) {
///     let next = tick_at(state, command).unwrap();
///     let came_from = |x: &Option<f64>| x.is_some_and(|x| (x - state).abs() < 1e-9);
///     *index = earlier_at(next, command).iter().position(came_from).unwrap();
///     state = next;
/// }
/// let landing = state;
/// assert!((landing - 761.0 / 422.0).abs() < 1e-14);
///
/// // Undo with the commands and the branch notes, in reverse order.
/// for (&index, &command) in taken.iter().zip(&commands).rev() {
///     state = earlier_at(state, command)[index].unwrap();
/// }
/// assert!((state - 1.0).abs() < 1e-9);
///
/// // Neither the other family in reverse order nor the reciprocal reading
/// // returns to unity: both land near 0.68 and 0.55 instead.
/// let other = |c: &CubicStep| {
///     let family = if c.orientation() == Forward { Reciprocal } else { Forward };
///     CubicStep::new(c.charge(), family).unwrap()
/// };
/// let switched = commands.iter().rev().try_fold(landing, |x, c| tick_at(x, other(c)));
/// assert!((switched.unwrap() - 0.682_498_505).abs() < 1e-9);
/// assert!((1.0 / landing - 422.0 / 761.0).abs() < 1e-15);
/// ```
pub fn earlier_at(state: f64, command: CubicStep) -> [Option<f64>; 3] {
    let q = command.charge();
    if command.orientation() == Orientation::Forward || q == 0.0 {
        return earlier(state, q);
    }
    let y = state;
    // Values at the turning points: 1 + q²y/3 + q³/27 at −q/3, −R_q(y) at y.
    let at_turn = q * q * 9.0_f64.mul_add(y, q) / 27.0 + 1.0;
    let at_y = (-(y * y)).mul_add(y + q, 1.0);
    predecessors(y, -q / 3.0, at_turn, at_y, |x| tick_at(x, command))
}

/// Distinct real roots, ascending, of `2s³ − 3(y − turn)s² + at_turn` in
/// `s = x − turn`. Its turning points are `turn` and `y`, where it takes the
/// values `at_turn` and `at_y`. A root is kept only if `land` carries it to
/// within `2⁻²⁶·(1 + |y|)` of `y`.
fn predecessors(
    y: f64,
    turn: f64,
    at_turn: f64,
    at_y: f64,
    land: impl Fn(f64) -> Option<f64>,
) -> [Option<f64>; 3] {
    // Half the significand: a well-conditioned root lands within a few ulps.
    let allowance = (1.0 + y.abs()) / 67_108_864.0;
    let mut roots = [None; 3];
    if !(at_turn.is_finite() && at_y.is_finite()) {
        return roots;
    }
    let rise = y - turn;
    // Taylor forms about both turning points, F(y+t) = F(y) + (3·rise+2t)t²
    // near y, avoid a difference of two O(y³) terms near a pole.
    let value = |x: f64| {
        let t = x - y;
        if t.abs() < 0.25 * rise.abs() {
            (3.0 * rise + 2.0 * t).mul_add(t * t, at_y)
        } else {
            let s = x - turn;
            (-3.0_f64).mul_add(rise, 2.0 * s).mul_add(s * s, at_turn)
        }
    };

    // F'(x) = 6(x-turn)(x-y). Split at both instead of using a discriminant.
    // For |s| >= bound, |2s-3·rise| >= |s|/2 and |s³|/2 > |at_turn|.
    let bound = 2.0 * rise.abs().max(at_turn.abs().cbrt()).max(1.0);
    let (a, fa, b, fb) = if y < turn {
        (y, at_y, turn, at_turn)
    } else {
        (turn, at_turn, y, at_y)
    };
    let cuts = [
        (turn - bound, f64::NEG_INFINITY),
        (a, fa),
        (b, fb),
        (turn + bound, f64::INFINITY),
    ];
    let mut count = 0;
    for &[(lo, fl), (hi, fh)] in cuts.array_windows::<2>() {
        if lo == hi {
            continue;
        }
        let root = if fl == 0.0 {
            lo // an extremum on the axis is one distinct root
        } else if fh != 0.0 && fl.is_sign_negative() != fh.is_sign_negative() {
            bisect(lo, hi, fl, &value)
        } else {
            continue;
        };
        if land(root).is_some_and(|landing| (landing - y).abs() <= allowance) {
            roots[count] = Some(root);
            count += 1;
        }
    }
    roots
}

fn bisect(mut lo: f64, mut hi: f64, mut fl: f64, value: &impl Fn(f64) -> f64) -> f64 {
    loop {
        let mid = lo.midpoint(hi);
        if mid == lo || mid == hi {
            return if fl.abs() <= value(hi).abs() { lo } else { hi };
        }
        let f = value(mid);
        if f == 0.0 {
            return mid;
        }
        if f.is_sign_negative() == fl.is_sign_negative() {
            lo = mid;
            fl = f;
        } else {
            hi = mid;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{Entry, Hold, earlier, entry, hold, margin, station, tick};
    use crate::cubic::{CubicStep, Orientation::Forward};

    #[test]
    fn native_commands_have_their_own_first_step_and_positive_rest() {
        use super::{hold_at, tick_at};
        use crate::cubic::Orientation::Reciprocal;

        for (family, first) in [
            (Forward, [0.6, 0.75, 1.0, 1.5, 3.0]),
            (Reciprocal, [-1.0, 2.0, 1.0, 0.8, 5.0 / 7.0]),
        ] {
            for (q, expected) in (-2..=2).zip(first) {
                let command = CubicStep::new(f64::from(q), family).unwrap();
                assert_eq!(tick_at(1.0, command), Some(expected));
                let Hold::Rested { state, .. } = hold_at(3.0, command, 32) else {
                    panic!("did not settle at {command:?}");
                };
                assert!((state - command.scale().factor().unwrap()).abs() < 1e-12);
            }
        }
        let neutral = CubicStep::new(0.0, Reciprocal).unwrap();
        for x in [-0.5, 0.0, 1.25, f64::MAX] {
            assert_eq!(tick_at(x, neutral), tick(x, 0.0));
        }
    }

    #[test]
    fn native_reciprocal_command_respects_poles_budget_and_signed_state() {
        use super::{hold_at, tick_at};
        use crate::cubic::Orientation::Reciprocal;

        let command = CubicStep::new(-1.5, Reciprocal).unwrap();
        assert_eq!(tick_at(2.0, command), Some(11.0 / 6.0));
        assert_eq!(
            hold_at(1.0, command, 0),
            Hold::NotSettled {
                state: 1.0,
                ticks: 0
            }
        );
        assert_eq!(
            hold_at(1.0, command, 1),
            Hold::Refused {
                state: 1.0,
                ticks: 0
            }
        );
        assert_eq!(
            hold_at(2.0, command, 1),
            Hold::NotSettled {
                state: 11.0 / 6.0,
                ticks: 1
            }
        );
        for x in [0.0, f64::NAN, f64::INFINITY, f64::MAX, 1e103] {
            assert_eq!(tick_at(x, command), None);
        }
        assert!(matches!(
            hold_at(f64::NAN, command, 0),
            Hold::Refused { ticks: 0, .. }
        ));
        let forward = CubicStep::new(-2.0, Forward).unwrap();
        let reciprocal = CubicStep::new(-2.0, Reciprocal).unwrap();
        let thrown = tick_at(1.0, reciprocal).unwrap();
        assert_eq!(thrown, -1.0);
        assert_eq!(tick_at(thrown, forward), Some(-0.2));
    }

    #[test]
    fn driven_charge_band_and_subfold_escape() {
        // All six-step words on the endpoints and midpoint, from neutral.
        // The proof covers the continuum and arbitrary duration.
        for mut choices in 0..3_u32.pow(6) {
            let mut state = 1.0;
            for _ in 0..6 {
                let charge = f64::from(choices % 3) - 1.0;
                choices /= 3;
                assert_eq!(entry(state, charge), Some(Entry::Safe));
                state = tick(state, charge).unwrap();
                assert!(state > 2.0 / 3.0);
            }
        }
        // Both charges are below the fold; the second still throws.
        let low = tick(1.0, -1.5).unwrap();
        assert_eq!(entry(low, 1.5), Some(Entry::Thrown));
        assert!(tick(low, 1.5).unwrap() < 0.0);
    }

    #[test]
    fn reversal_throw_persists_at_two_but_can_be_released() {
        let mut state = 1.0;
        for q in [-2.0, -1.0, -2.0] {
            state = tick(state, q).unwrap();
        }
        assert_eq!(entry(state, 2.0), Some(Entry::Thrown));
        let thrown = tick(state, 2.0).unwrap();
        assert!((-0.943..-0.942).contains(&thrown));

        // Counterfactual: hold +2 instead of sending the remaining votes.
        let Hold::Rested { state: locked, .. } = hold(thrown, 2.0, 16) else {
            panic!("reversal landing did not settle at held charge two");
        };
        assert!((locked + 1.0).abs() < 1e-12);
        // Actual reversal suffix: three negative opportunity windows in total,
        // then the changed charge releases the state. Not a permanent lock.
        state = tick(thrown, 1.0).unwrap();
        assert!(state < 0.0);
        state = tick(state, 2.0).unwrap();
        assert!(state < 0.0);
        state = tick(state, -2.0).unwrap();
        assert!(state > 0.0);
        assert!(tick(state, 0.0).unwrap() > 0.0);
    }

    #[test]
    fn entry_distinguishes_the_pole_from_a_throw_and_from_invalid_input() {
        assert_eq!(entry(1.0, 3.0_f64.next_down()), Some(Entry::Safe));
        assert_eq!(entry(1.0, 3.0), Some(Entry::Pole));
        assert_eq!(entry(1.0, 3.0_f64.next_up()), Some(Entry::Thrown));
        for x in [0.0, -0.0, -1.0, f64::MAX, f64::INFINITY, f64::NAN] {
            assert_eq!(entry(x, 0.0), None);
        }
        for q in [f64::INFINITY, f64::NEG_INFINITY, f64::NAN] {
            assert_eq!(entry(1.0, q), None);
        }
        // A finite positive slope is not a guarantee of representable tick arithmetic.
        assert_eq!(entry(1e110, 0.0), Some(Entry::Safe));
        assert_eq!(tick(1e110, 0.0), None);
    }

    #[test]
    fn whole_charges_rest_where_the_research_printed_them() {
        let printed = [0.3222, 0.4534, 0.6823, 1.0, 1.3247, 1.6180, 1.8794];
        for (charge, printed) in (-3..=3).map(f64::from).zip(printed) {
            let Hold::Rested { state: x, .. } = hold(2.0, charge, 64) else {
                panic!("positive start did not settle at charge {charge}");
            };
            assert!((x - printed).abs() < 5e-5, "{charge}: {x}");
            assert!((tick(x, charge).unwrap() - x).abs() < 1e-15);
            assert!((station(x).unwrap() - charge).abs() < 1e-12);
            if let Some(step) = CubicStep::new(charge, Forward) {
                assert!((step.scale().factor().unwrap() - x).abs() < 1e-12);
            }
        }
        assert_eq!(station(0.0), None);
        assert_eq!(tick(1.0, 3.0), None);
        assert_eq!(tick(f64::MAX, 0.0), None);
        for invalid in [f64::INFINITY, f64::NEG_INFINITY, f64::NAN] {
            assert_eq!(tick(1.0, invalid), None);
            assert_eq!(tick(invalid, 1.0), None);
            assert_eq!(station(invalid), None);
            assert_eq!(earlier(1.0, invalid), [None; 3]);
            assert_eq!(earlier(invalid, 1.0), [None; 3]);
        }
        assert_eq!(margin(f64::MAX, 0.0), None);
    }

    #[test]
    fn hold_reports_only_accepted_ticks_and_keeps_the_last_state() {
        assert_eq!(
            hold(0.5, 2.0, 1),
            Hold::NotSettled {
                state: -1.0,
                ticks: 1
            }
        );
        assert_eq!(
            hold(0.5, 2.0, 2),
            Hold::Rested {
                state: -1.0,
                ticks: 2
            }
        );
        assert_eq!(
            hold(1.0, 3.0, 8),
            Hold::Refused {
                state: 1.0,
                ticks: 0
            }
        );
        assert_eq!(
            hold(1.0, 3.0, 0),
            Hold::NotSettled {
                state: 1.0,
                ticks: 0
            }
        );
        assert!(
            matches!(hold(f64::NAN, 0.0, 0), Hold::Refused { state, ticks: 0 } if state.is_nan())
        );
        assert_eq!(
            hold(1.0, f64::INFINITY, 0),
            Hold::Refused {
                state: 1.0,
                ticks: 0
            }
        );

        let q = 2.0_f64.cbrt();
        let Hold::NotSettled { state, ticks: 31 } = hold(0.0, q, 31) else {
            panic!("the two-cycle is not a rest");
        };
        assert!((state + 1.0 / q).abs() < 1e-12);
    }

    #[test]
    fn a_positive_state_lands_negative_exactly_when_the_charge_exceeds_three_squares() {
        // States in sixteenths up to 4 and charges in quarters from -3 to 3,
        // against the same rule in exact integers.
        for i in 1..=64_i32 {
            for j in -12..=12_i32 {
                let (state, charge) = (f64::from(i) / 16.0, f64::from(j) / 4.0);
                let landing = tick(state, charge);
                assert_eq!(landing.is_none(), 64 * j == 3 * i * i);
                assert_eq!(margin(state, charge).unwrap() < 0.0, 64 * j > 3 * i * i);
                if let Some(next) = landing {
                    assert_eq!(next < 0.0, 64 * j > 3 * i * i);
                }
            }
        }
    }

    #[test]
    fn near_pole_landing_keeps_both_small_predecessors() {
        // Exactly 1 + 53·2⁻⁴⁶, just above the charge-3 pole.
        let source = f64::from_bits(1.0_f64.to_bits() + 0xd40);
        let landing = tick(source, 3.0).unwrap();
        let [Some(left), Some(right), Some(large)] = earlier(landing, 3.0) else {
            panic!("missing branch at {landing}");
        };
        assert!(left > -1.0 && left < 0.0 && right < large);
        assert!(right.to_bits().abs_diff(source.to_bits()) <= 1);
        for x in [left, right, large] {
            assert!((tick(x, 3.0).unwrap() / landing - 1.0).abs() < 0.002);
        }
    }

    #[test]
    fn every_listed_earlier_state_steps_forward_to_the_landing() {
        // Counts of one, two and three earlier states for landings from -5 to 5
        // in sixteenths, frozen so a changed branch list cannot pass silently.
        let printed = [
            [161, 0, 0],
            [160, 1, 0],
            [155, 1, 5],
            [96, 1, 64],
            [37, 1, 123],
            [39, 2, 120],
            [55, 0, 106],
        ];
        for (charge, printed) in (-3..=3).map(f64::from).zip(printed) {
            let mut counts = [0; 3];
            for landing in (-80..=80).map(|i| f64::from(i) / 16.0) {
                let listed = earlier(landing, charge);
                for x in listed.iter().flatten() {
                    let again = tick(*x, charge).unwrap();
                    assert!((again - landing).abs() <= 1e-9, "{charge} {landing} {x}");
                }
                assert!(listed.iter().flatten().is_sorted());
                counts[listed.iter().flatten().count() - 1] += 1;
            }
            assert_eq!(counts, printed, "{charge}");
        }
        assert_eq!(earlier(f64::MAX, 1.0), [None; 3]);
    }

    #[test]
    fn reciprocal_predecessor_identities_hold_in_integers() {
        // Polynomial identities in x, y, q of degree at most three in each,
        // checked on a 9 × 7 × 5 integer grid, which determines them.
        for q in -2..=2_i64 {
            for y in -3..=3_i64 {
                for x in -4..=4_i64 {
                    let reciprocal = x * x * x + q * x * x - 1;
                    let slope = x * (3 * x + 2 * q);
                    let forward = x * x * x - q * x - 1;
                    let cleared = 2 * x * x * x + (q - 3 * y) * x * x - 2 * q * y * x + 1;
                    // Newton numerators are x P' − P; clearing gives N − y P'.
                    assert_eq!(x * slope - reciprocal, 2 * x * x * x + q * x * x + 1);
                    assert_eq!(x * (3 * x * x - q) - forward, 2 * x * x * x + 1);
                    assert_eq!(cleared, x * slope - reciprocal - y * slope);
                    // Turning points −q/3 and y: 27 G = 2u³ − 3(3y + q)u² + 27 G(−q/3).
                    let u = 3 * x + q;
                    let at_turn = 27 + 9 * q * q * y + q * q * q;
                    assert_eq!(
                        27 * cleared,
                        2 * u * u * u - 3 * (3 * y + q) * u * u + at_turn
                    );
                    // Inversion: x³ F_q(1/x) = 1 − q x² − x³ = −R_q(x).
                    assert_eq!(1 - q * x * x - x * x * x, -reciprocal);
                }
                let at_y = 2 * y * y * y + (q - 3 * y) * y * y - 2 * q * y * y + 1;
                assert_eq!(at_y, -(y * y * y + q * y * y - 1));
                // At the pole 3x = −2q the cleared cubic forgets the target.
                let p = -2 * q;
                let at_pole = 2 * p * p * p + 3 * (q - 3 * y) * p * p - 18 * q * y * p + 27;
                let disc = crate::cubic::discriminant([-1, -q, 0]).unwrap();
                assert_eq!(i128::from(at_pole), -disc);
            }
        }
    }

    #[test]
    fn reciprocal_predecessors_match_exact_branch_counts_and_step_back() {
        use super::{earlier_at, tick_at};
        use crate::cubic::Orientation::Reciprocal;

        // Landings in sixteenths, charges in quarters. The scaled cubic
        // 64 G = 128x³ + (16j − 12i)x² − 2ij x + 64 has as many distinct real
        // roots as the sign of its exact discriminant says: three, two or one.
        // No root is a pole: G(0) = 1 and 432 G(−2q/3) = 432 − j³ ≠ 0.
        let mut kinds = [0; 3];
        for j in (-8..=8_i128).filter(|&j| j != 0) {
            assert_ne!(j * j * j, 432);
            let command = CubicStep::new(j as f64 / 4.0, Reciprocal).unwrap();
            for i in -80..=80_i128 {
                let landing = i as f64 / 16.0;
                let (a, b, c, d) = (128, 16 * j - 12 * i, -2 * i * j, 64);
                // For P = 64 G, a² P(u/a) is monic with discriminant
                // a² times that of P, hence the same sign.
                let disc = crate::cubic::discriminant([a * a * d, a * c, b]).unwrap();
                let expected = (2 + disc.signum()) as usize;
                kinds[expected - 1] += 1;
                let listed = earlier_at(landing, command);
                assert_eq!(listed.iter().flatten().count(), expected, "{j} {i}");
                assert!(listed.iter().flatten().is_sorted());
                for x in listed.iter().flatten() {
                    let again = tick_at(*x, command).unwrap();
                    assert!((again - landing).abs() <= 1e-9, "{j} {i} {x}");
                }
            }
        }
        // One, two (a double root) and three predecessors all occur.
        assert!(kinds.iter().all(|&n| n > 0), "{kinds:?}");

        // Double roots on the axis are returned once and exactly: the landing
        // 2 rests at −7/4, and the turning point −1/2 maps to −3/2 at 3/2.
        let rest = CubicStep::new(-1.75, Reciprocal).unwrap();
        let [Some(other), Some(2.0), None] = earlier_at(2.0, rest) else {
            panic!()
        };
        assert!((other + 0.125).abs() < 1e-15);
        let turn = CubicStep::new(1.5, Reciprocal).unwrap();
        assert_eq!(earlier_at(-1.5, turn), [Some(-2.0), Some(-0.5), None]);
        assert_eq!(tick_at(-0.5, turn), Some(-1.5));
    }

    #[test]
    fn reciprocal_predecessors_agree_with_the_affine_forward_reduction() {
        use super::{earlier_at, tick_at};
        use crate::cubic::Orientation::Reciprocal;

        // z = −q/3 + h x with h³ = 1 − 2q³/27 turns R_q into h³ F_Q,
        // Q = q²/(3h²). Newton steps commute with this map, so it carries
        // forward predecessors to reciprocal ones.
        for q in [-2.0, -1.0, -0.3, 0.7, 1.0, 1.5, 2.0] {
            let command = CubicStep::new(q, Reciprocal).unwrap();
            let h = (1.0 - 2.0 * q * q * q / 27.0).cbrt();
            let charge = q * q / (3.0 * h * h);
            for landing in (-40..=40).map(|i| f64::from(i) / 8.0) {
                let mapped = earlier((landing + q / 3.0) / h, charge)
                    .map(|x| x.map(|x| h.mul_add(x, -q / 3.0)));
                let direct = earlier_at(landing, command);
                let (m, d) = (mapped.iter().flatten(), direct.iter().flatten());
                if m.clone().count() != d.clone().count() {
                    // Only a double root that the direct cubic meets exactly
                    // at a turning point, −q/3 or the landing itself (a rest),
                    // may be split or lost by the rounded map.
                    assert!(
                        [-q / 3.0, landing]
                            .iter()
                            .any(|t| direct.contains(&Some(*t))),
                        "{q} {landing}: {mapped:?} vs {direct:?}"
                    );
                    assert_eq!(m.count().abs_diff(d.count()), 1);
                    continue;
                }
                for (m, d) in m.zip(d) {
                    assert!(
                        (m - d).abs() <= 1e-9 * (1.0 + d.abs()),
                        "{q} {landing}: {mapped:?} vs {direct:?}"
                    );
                }
                for x in [-1.75, 0.4, 2.5] {
                    let z = h.mul_add(x, -q / 3.0);
                    let (Some(native), Some(reduced)) = (tick_at(z, command), tick(x, charge))
                    else {
                        continue;
                    };
                    assert!(
                        (native - h.mul_add(reduced, -q / 3.0)).abs()
                            <= 1e-9 * (1.0 + native.abs())
                    );
                }
            }
        }
        // The map sends the fold to the fold: Q(3/cbrt 4) = 3/cbrt 4.
        let fold = super::FOLD_CHARGE;
        let h = (1.0 - 2.0 * fold * fold * fold / 27.0).cbrt();
        assert!((fold * fold / (3.0 * h * h) - fold).abs() < 1e-14);
    }

    #[test]
    fn near_the_fold_every_listed_predecessor_steps_back() {
        use super::{earlier_at, tick_at};
        use crate::cubic::Orientation::Reciprocal;

        // At the exact fold the cleared cubic vanishes at the pole for every
        // target. Each neighbouring f64 charge keeps a real root within
        // rounding of that pole, where one ulp moves the landing by order
        // one. It is listed only when its rounded tick happens to land;
        // usually it is refused. Every listed state lands on the target.
        let fold = super::FOLD_CHARGE;
        for (family, pole) in [(Forward, -0.5_f64.cbrt()), (Reciprocal, -2.0_f64.cbrt())] {
            let (mut listed, mut refused) = (0, 0);
            for charge in [fold.next_down(), fold, fold.next_up()] {
                let command = CubicStep::new(charge, family).unwrap();
                for landing in [-5.0, -2.0, -0.5, 0.25, 1.0, 2.0, 5.0] {
                    let found = earlier_at(landing, command);
                    for x in found.iter().flatten() {
                        let again = tick_at(*x, command).unwrap();
                        let allowance = (1.0 + f64::abs(landing)) / 67_108_864.0;
                        assert!((again - landing).abs() <= allowance, "{family:?} {charge}");
                        listed += 1;
                    }
                    refused +=
                        usize::from(!found.iter().flatten().any(|x| (x - pole).abs() < 1e-6));
                }
            }
            assert!(
                listed >= 21 && refused > 0,
                "{family:?}: {listed} {refused}"
            );
        }

        // A double root keeps its place: the landing is insensitive there.
        // At the forward rest 1 of charge 0 the turning point y = 1 is a root.
        assert_eq!(earlier(1.0, 0.0)[1], Some(1.0));
        let rest = CubicStep::new(-1.75, Reciprocal).unwrap();
        assert_eq!(earlier_at(2.0, rest)[1], Some(2.0));
    }

    #[test]
    fn any_tick_is_held_by_the_rule_of_hold() {
        use super::hold_with;
        use crate::experimental::laguerre::MonicLaw;

        // The pump's own tick: the same hold, bit for bit.
        for charge in [-0.5, 0.0, 1.0, 1.9, 2.0, 3.5] {
            for start in [-2.5, -1.0, -0.3, 0.0, 0.43, 1.0, 3.0] {
                for limit in [0, 1, 7, 64] {
                    let own = hold(start, charge, limit);
                    assert_eq!(hold_with(start, limit, |x| tick(x, charge)), own);
                }
            }
        }
        let refused = Hold::Refused {
            state: f64::INFINITY,
            ticks: 0,
        };
        assert_eq!(hold_with(f64::INFINITY, 8, Some), refused);
        assert_eq!(
            hold_with(1.0, 8, |_| None),
            Hold::Refused {
                state: 1.0,
                ticks: 0
            }
        );
        for bad in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
            assert_eq!(
                hold_with(1.0, 2, |x| Some(if x == 1.0 { 2.0 } else { bad })),
                Hold::Refused {
                    state: 2.0,
                    ticks: 1
                }
            );
        }

        // Laguerre's plus branch on the forward law above the fold: every
        // start rests on a root within a few ticks, and never on the middle
        // one, where the law's slope is negative.
        for charge in [2.0, 2.5, 3.0, 4.0] {
            let law = MonicLaw::new(&[-1.0, -charge, 0.0]).unwrap();
            let (mut positive, mut lower) = (0, 0);
            for step in 0..=120 {
                let start = -3.0 + 0.05 * f64::from(step);
                let Hold::Rested { state, ticks } = hold_with(start, 32, |x| law.tick(x)) else {
                    panic!("{charge} {start}");
                };
                let [value, slope, _] = law.at(state);
                assert!(value.abs() < 1e-12 * (1.0 + state.abs().powi(3)));
                assert!(
                    slope > 0.0 && ticks <= 12,
                    "{charge} {start} {state} {ticks}"
                );
                positive += usize::from(state > 0.0);
                lower += usize::from(state < 0.0);
            }
            assert!(positive > 40 && lower > 20, "{charge}: {positive} {lower}");
        }
    }

    #[test]
    fn two_cycles_at_the_algebraic_thresholds_exclude_poles() {
        // Write x = unit*t, so N(x)/unit = (2t³+c)/(3t²−q).
        // Units: the double sum at birth divided by 35, then 2^(−1/3)/10.
        // Factor the cleared second iterate directly, including multiplicities.
        let birth = [(35, 70), (35, 70), (-70, 1540)];
        let fold = [(-20, 100), (-5, -50), (25, 190)];
        for (q, c, factors, genuine) in [
            (2100_i128, -68600, birth, [true, true, false]),
            (300, 2000, fold, [false; 3]),
        ] {
            // Ten points determine this degree-nine polynomial.
            for t in 0..10_i128 {
                let n = 2 * t.pow(3) + c;
                let d = 3 * t * t - q;
                let twice = 2 * n.pow(3) + c * d.pow(3) - t * d * (3 * n * n - q * d * d);
                let pairs = factors.map(|(s, p)| t * t - s * t + p);
                let fixed = t.pow(3) - q * t - c;
                assert_eq!(twice, -20 * fixed * pairs.iter().product::<i128>());
            }
            for ((s, p), expected) in factors.into_iter().zip(genuine) {
                // Reduce n(t) − (s−t)d(t) modulo t²−st+p. Only divide
                // if d(t)d(s−t) is nonzero and the roots are real and distinct.
                assert_eq!([c + q * s - 2 * s * p, 2 * s * s - 5 * p - q], [0, 0]);
                let denominators = 9 * p * p - 3 * q * (s * s - 2 * p) + q * q;
                assert_eq!(s * s > 4 * p && denominators != 0, expected);
            }
        }
    }

    #[test]
    fn two_cycles_on_adjacent_charges_at_birth_and_fold() {
        use super::{BELOW_BIRTH, FOLD_CHARGE, two_cycles};

        // q=m/2^52. Compare b*m³ to a*2^156 exactly. The signed low limb
        // is the entire difference if the high limb matches its sign.
        let bracket = |lower: f64, a: u128, b: u128| {
            let offsets = [lower, lower.next_up()].map(|q| {
                assert!((1.0..2.0).contains(&q));
                let m = (1_u128 << 52) + u128::from(q.to_bits() - 1.0_f64.to_bits());
                let (low, high) = (m * m).carrying_mul(b * m, 0);
                let diff = low as i128;
                assert_eq!(high + u128::from(diff < 0), a << 28);
                // Local displacement q−∛(a/b) to first order.
                diff as f64 * 2.0_f64.powi(-156) / (3.0 * b as f64 * q * q)
            });
            assert!(offsets[0] < 0.0 && offsets[1] > 0.0);
            offsets
        };
        let check = |q, expected: &[[f64; 2]]| {
            let mut found = two_cycles(q).into_iter().flatten();
            for want in expected {
                let [x, y] = found.next().unwrap().states;
                for (u, v, target) in [(x, y, want[0]), (y, x, want[1])] {
                    assert!(
                        (u - target).abs() < 16.0 * f64::EPSILON,
                        "{q}: {u} vs {target}"
                    );
                    // The landing error is amplified by the reciprocal margin.
                    let d = margin(u, q).unwrap().abs();
                    if d == 0.0 {
                        assert_eq!(tick(u, q), None);
                    } else {
                        assert!((tick(u, q).unwrap() - v).abs() * d < 64.0 * f64::EPSILON);
                    }
                }
            }
            assert_eq!(found.next(), None);
        };

        // Independent local expansions, not the products used by the solver.
        let [_, above] = bracket(BELOW_BIRTH, 675, 343);
        let s = -5.0_f64.cbrt() / 2.0;
        let birth = [-1.0, 1.0].map(|sign| {
            let ds = sign * (7.0 * above / 12.0).sqrt();
            let gap = (27.0_f64 / 35.0).sqrt();
            [1.0 + gap, 1.0 - gap].map(|factor| {
                let x = s * factor / 2.0;
                x + ds * (x - 0.8 * s) / (2.0 * x - s)
            })
        });
        check(BELOW_BIRTH, &[]);
        check(BELOW_BIRTH.next_up(), &birth);

        let [below, above] = bracket(FOLD_CHARGE, 27, 4);
        let a = 0.5_f64.cbrt();
        let dx = (-below).sqrt() / 3.0;
        let across_pole = [-a, 0.5 * a];
        check(FOLD_CHARGE, &[[-a - dx, -a + dx], across_pole]);
        check(FOLD_CHARGE.next_up(), &[across_pole]);
        for (q, dq) in [(FOLD_CHARGE, below), (FOLD_CHARGE.next_up(), above)] {
            let stretch = two_cycles(q)[1].unwrap().stretch;
            assert!((stretch * dq - 27.0 * a * a).abs() < 1e-12);
        }
    }

    #[test]
    fn the_slope_is_the_tick_derivative_and_two_cycles_swap_under_one_tick() {
        use super::{TwoCycle, slope, two_cycles};
        use std::vec::Vec;
        const PLASTIC: f64 = crate::ring::Plastic::RHO;

        // Against a central difference away from poles.
        for charge in [-1.0, 0.0, 1.0, 2.0, 3.5] {
            for k in -20..=20 {
                let x = f64::from(k) / 7.0 + 0.05;
                let (Some(exact), Some(up), Some(down)) = (
                    slope(x, charge),
                    tick(x + 1e-6, charge),
                    tick(x - 1e-6, charge),
                ) else {
                    continue;
                };
                if margin(x, charge).unwrap().abs() < 0.5 {
                    continue;
                }
                let central = (up - down) / 2e-6;
                assert!(
                    (exact - central).abs() < 1e-5 * (1.0 + exact.abs()),
                    "{charge} {x}"
                );
            }
        }
        // Zero at the rest; the tick's domain, up to the largest landing.
        assert_eq!(slope(1.0, 0.0), Some(0.0));
        assert!(slope(PLASTIC, 1.0).unwrap().abs() < 1e-14);
        let far = slope(1e100, 1.0).unwrap();
        assert!((far - 2.0 / 3.0).abs() < 1e-12, "{far}");
        assert_eq!(slope(f64::MAX, 1.0), None);
        assert_eq!(slope(f64::NAN, 1.0), None);

        // At ∛2 the cycle {−1/q, 0} from `hold` is in the list, flat at 0,
        // beside a repelling one.
        let q = 2.0_f64.cbrt();
        let cycles: Vec<TwoCycle> = two_cycles(q).into_iter().flatten().collect();
        assert_eq!(cycles.len(), 2);
        let flat = cycles
            .iter()
            .find(|c| (c.states[0] + 1.0 / q).abs() < 1e-14)
            .unwrap();
        assert!(flat.states[1].abs() < 1e-14 && flat.stretch.abs() < 1e-12);
        assert!(cycles.iter().any(|c| c.stretch > 1.0));

        // Every listed cycle swaps under one tick, with the chain-rule stretch:
        // two between 3∛25/7 and the fold, one above it, none once the tick
        // overflows on the cycle.
        for (charge, count) in [
            (1.25, 0),
            (1.26, 2),
            (1.5, 2),
            (1.88, 2),
            (1.9, 1),
            (3.0, 1),
            (10.0, 1),
            (1e6, 1),
            (1e100, 1),
            (1e200, 1),
            (1e250, 0),
            (f64::MAX, 0),
        ] {
            let cycles: Vec<TwoCycle> = two_cycles(charge).into_iter().flatten().collect();
            assert_eq!(cycles.len(), count, "{charge}");
            for TwoCycle {
                states: [a, b],
                stretch,
            } in cycles
            {
                let scale = 1.0 + a.abs().max(b.abs());
                assert!(
                    (tick(a, charge).unwrap() - b).abs() < 1e-12 * scale,
                    "{charge}"
                );
                assert!(
                    (tick(b, charge).unwrap() - a).abs() < 1e-12 * scale,
                    "{charge}"
                );
                let product = slope(a, charge).unwrap() * slope(b, charge).unwrap();
                assert!((stretch - product).abs() < 1e-12 * (1.0 + stretch.abs()));
            }
        }
        // No real two-cycle at or below zero charge, nor at plastic's.
        for charge in [-5.0, 0.0, 1.0, f64::NAN, f64::INFINITY] {
            assert_eq!(two_cycles(charge), [None; 3], "{charge}");
        }
    }

    #[test]
    fn two_cycles_predict_the_scale_of_repeated_landings() {
        let cycle = super::two_cycles(2.0).into_iter().flatten().next().unwrap();
        let center = cycle.states[1];
        let scale = cycle.stretch;
        let control = scale.sqrt();
        let mut rests = [0; 3];
        let mut changed = [0; 2];
        let offset = |i| (f64::from(2 * i + 1) / 64.0 - 1.0) / 1024.0;
        for row in 0..64 {
            for column in 0..64 {
                let landing = |factor: f64| {
                    let q = 2.0 + 2.5 * offset(row) / factor;
                    let start = center + 3.0 * offset(column) / factor;
                    let result = hold(start, q, 64);
                    let Hold::Rested { state: x, .. } = result else {
                        panic!("start {start}, charge {q}: {result:?}");
                    };
                    assert!((x * (x * x - q) - 1.0).abs() < 1e-12);
                    // All charges exceed the fold. The middle root alone has negative slope.
                    if x > 0.0 {
                        2
                    } else {
                        usize::from(margin(x, q).unwrap() < 0.0)
                    }
                };
                let base = landing(1.0);
                rests[base] += 1;
                changed[0] += usize::from(landing(scale) != base);
                changed[1] += usize::from(landing(control) != base);
            }
        }
        std::println!("rests low to high {rests:?}; changed at {scale} and {control}: {changed:?}");
        assert!(rests.into_iter().all(|count| count > 400));
        assert!(0 < changed[0] && changed[0] * 50 < 64 * 64);
        assert!(changed[0] < changed[1]);
    }
}
