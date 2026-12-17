//! Follow a signed history through one scalar port. [`cubic_next`] carries
//! all three roots of a cubic at once; [`from_cubic_reads`] reopens the
//! history across charge switches. For the four-slot surface/bulk port,
//! [`next`] advances the history and [`energy_line`] returns `H(g) = offset + g*slope`.
//! Changing the gain on that same history changes the energy by the slope
//! times the gain change. No tick is taken by the reader.
//!
//! ```
//! use morph::experimental::joining::port;
//!
//! let state = port::next([0, 0, 1, 0], 0).unwrap();
//! let (offset, slope) = port::energy_line(state).unwrap();
//! assert_eq!((offset, slope), (1, 2)); // H(0) = 1; H(1) = 3
//! ```

use super::fit;

/// Advance `[previous, current]` by `next = y·current − previous`,
/// reducing `y³ = 1 + charge·y` on coefficients `[1, y, y²]` at this tick.
/// A switch keeps the coefficients, not the values at the old roots.
/// Read `current[2]` before stepping. This is not a Newton iteration.
///
/// To undo, swap the rows, step at the same charge and swap back.
/// `None` means a final coefficient would not fit `i64`.
pub fn cubic_next([old, now]: [[i64; 3]; 2], charge: i64) -> Option<[[i64; 3]; 2]> {
    let [a, b, c] = now.map(i128::from);
    let [x, y, z] = old.map(i128::from);
    let middle = a + i128::from(charge) * c - y;
    Some([now, [fit(c - x)?, fit(middle)?, fit(b - z)?]])
}

/// Recover the **middle two** rows from six consecutive `y²` readings of
/// [`cubic_next`]. Give the charges used just after readings three and four.
/// Other charges need not be known. This cannot certify the commands or
/// the tape. `None` means a recovered coefficient would not fit `i64`.
///
/// ```
/// use morph::experimental::joining::port::{cubic_next, from_cubic_reads};
///
/// // One unrecorded charge can change the next reading.
/// let tape = [0, 0, 1, 0, 0, 0];
/// for q in [3, 4] {
///     let mut pair = from_cubic_reads(tape, [q, 3]).unwrap();
///     for _ in 0..3 {
///         pair = cubic_next(pair, 3).unwrap();
///     }
///     assert_eq!(pair[1][2], q - 3);
/// }
/// ```
pub fn from_cubic_reads(readings: [i64; 6], charges: [i64; 2]) -> Option<[[i64; 3]; 2]> {
    let [a, b, c, d, e, f] = readings.map(i128::from);
    let [q, r] = charges.map(i128::from);
    Some([
        [fit(a + (2 - q) * c + e)?, fit(b + d)?, readings[2]],
        [fit(b + (2 - r) * d + f)?, fit(c + e)?, readings[3]],
    ])
}

/// Advance `[previous_surface, previous_bulk, surface, bulk]`, adding `kick`
/// at the surface only. A zero kick runs the shared Salem quartic. A kick of
/// `-surface` on every tick parks the history on an eight-tick orbit.
/// Signed signals, not masses. A refused step leaves the input untouched.
pub fn next(history: [i64; 4], kick: i64) -> Option<[i64; 4]> {
    let [ps, pb, s, b] = history.map(i128::from);
    Some([
        history[2],
        history[3],
        fit(2 * s + b - ps + i128::from(kick))?,
        fit(s - b - pb)?,
    ])
}

/// `(offset, slope)` of the held-gain quadratic `H(g) = offset + g*slope`
/// on `[previous_surface, previous_bulk, surface, bulk]`. No gain rounding:
/// for rational `g`, keep the denominator when evaluating the line.
/// The slope prices a gain switch on this history, not a surface kick.
/// Accepts the state returned by [`next`]. Returns `None` only if the
/// final intercept is outside `i128`; the slope always fits.
pub fn energy_line(history: [i64; 4]) -> Option<(i128, i128)> {
    let [p, q, s, b] = history.map(i128::from);
    let slope = p * s;
    // Each product fits; a partial sum of squares can overflow before the
    // cross terms cancel it. Track the signed multiples of 2^128 separately.
    let mut offset = 0_i128;
    let mut wraps = 0_i8;
    for term in [
        p * p,
        q * q,
        s * s,
        b * b,
        -slope,
        -slope,
        -p * b,
        -q * s,
        q * b,
    ] {
        let (sum, overflow) = offset.overflowing_add(term);
        if overflow {
            wraps += if term > 0 { 1 } else { -1 };
        }
        offset = sum;
    }
    (wraps == 0).then_some((offset, slope))
}

/// Recover the entering four-slot history from four consecutive surface
/// readings, first reading **before** the first `-surface` kick. Valid only
/// with that feedback and no other input; four readings cannot certify the
/// drive. `None` means the recovered history is outside `i64`.
pub fn from_parked_surface(readings: [i64; 4]) -> Option<[i64; 4]> {
    let [a, b, c, d] = readings.map(i128::from);
    Some([fit(-d)?, fit(a - c + d)?, readings[0], fit(b - a - d)?])
}

/// Signed deviations consistent with one nominated tick in a unit-feedback
/// pause. `surface` is the **net** extra kick, including any meter error used
/// by the feedback. These values do not identify the intent of the source.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ParkedImpulse {
    pub meter: i128,
    pub surface: i128,
    pub bulk: i128,
}

/// Interpret nine consecutive surface readings around the fifth reading.
/// First read the surface; then apply that tick's kicks. Away from the
/// nominated tick the model assumes clean readings and kick `-surface`.
///
/// With `r[i] = y[i] + y[i+4]`, any center-tick combination has residuals
/// `[meter, surface, surface + bulk, surface, meter]`, independent of the
/// entering history. `None` is inconsistent; a match (even all zeros) cannot
/// exclude other event times or prove that the pause or the meter is healthy.
pub fn impulse(y: [i64; 9]) -> Option<ParkedImpulse> {
    let [a, b, c, d, e] = std::array::from_fn(|i| i128::from(y[i]) + i128::from(y[i + 4]));
    (a == e && b == d).then_some(ParkedImpulse {
        meter: a,
        surface: b,
        bulk: c - b,
    })
}

/// One isolated source in the signed, unit-feedback port model.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Event {
    Surface,
    Bulk,
    Meter,
    FeedbackMeter,
}

/// All `(tick, source, signed amplitude)` compatible with an observed
/// disturbance. Tick zero is the first sample; sample before applying kicks.
/// A nonzero event must leave at least one visible residual. An empty iterator
/// means abstain: the tape is too short, quiet, or inconsistent. Clipping can
/// produce multiple answers. This assumes one event; it does not certify it.
pub fn candidates(y: &[i64]) -> impl Iterator<Item = (usize, Event, i128)> + '_ {
    use Event::*;
    // Coefficient at lag j-i for a disturbance at tick j and residual r_i.
    const SHAPES: [(Event, [i8; 5]); 4] = [
        (Surface, [0, 1, 1, 1, 0]),
        (Bulk, [0, 0, 1, 0, 0]),
        (Meter, [1, 0, 0, 0, 1]),
        (FeedbackMeter, [1, -1, -1, -1, 1]),
    ];
    let n = y.len().saturating_sub(4);
    let residual = move |i: usize| i128::from(y[i]) + i128::from(y[i + 4]);
    let ticks = (0..n).find(|&i| residual(i) != 0).map(|first| {
        let last = (first + 1..n).rfind(|&i| residual(i) != 0).unwrap_or(first);
        (first, last..=first + 4)
    });
    ticks.into_iter().flat_map(move |(first, range)| {
        let r = residual(first);
        range.flat_map(move |tick| {
            SHAPES.into_iter().filter_map(move |(kind, shape)| {
                let h = r * i128::from(shape[tick - first]);
                (h != 0
                    && (tick.saturating_sub(4)..=tick.min(n - 1))
                        .all(|i| residual(i) == h * i128::from(shape[tick - i])))
                .then_some((tick, kind, h))
            })
        })
    })
}
