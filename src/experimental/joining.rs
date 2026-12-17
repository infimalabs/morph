//! Grow or shrink an exact integer window by joining two earlier sizes, and
//! park its two discrepancies while a short rule runs.
//!
//! Unstable: this module exists only under the `experimental` Cargo feature.
//! Its names and contracts may change or disappear.
//!
//! Windows are oldest first. The short rule appends `a + b` to `[a, b, c]`;
//! the long rule appends `u + c` to `[u, v, a, b, c]`. Both rules, their
//! inverses, [`park`] and [`restore`] take their windows by value. They return
//! `None` only if a result field does not fit `i64`. A refusal leaves the
//! caller's window unchanged. Checks such as [`long_checked_order`] can also
//! reject a sample that disagrees with the rule.
//!
//! State to keep: the live window and, across a switch, the parked pair. Every
//! short and long step is reversible; undo a sequence in reverse order.
//! A live triple read without its parked pair cannot tell which long window
//! it came from. For [`positive_step`], keep the returned shift to undo it.
//!
//! [`restore`] undoes [`park`] at the same tick: it returns the long window the
//! caller entered with. It does not resume the forecast an uninterrupted long
//! rule would have reached after the short ticks. From `[2, 1, 2, 2, 3]`,
//! parked at once and followed by twelve short ticks, the short rule gives 114
//! next, the long rule on the restored chart gives 115, and the uninterrupted
//! long rule gives 129.
//!
//! Six [`long_next`] steps return the discrepancies to their starting values,
//! not necessarily the window. This advances the long rule instead of parking.
//! With unbounded integers, waiting enough whole turns lets any fixed finite
//! plan of long and golden steps run from nonnegative counts without going
//! negative. There is no `i64` guarantee. See “What can rotate with the
//! six-step clock?” in `docs/proofs/joining.md` and
//! `cargo test --features experimental --example frame_rulers six_beat`.
//!
//! `LOCAL.JOIN.M` and `LOCAL.JOIN.G` (in `docs/proofs/joining.md`)
//! derive the integer matrices and the dual readouts of
//! [`tap::Direction`]. Run `cargo run --features experimental
//! --example joining_return` for the signed and versioned replay.
//!
//! ```
//! use morph::experimental::joining::{
//!     long_next, long_prev, park, restore, short_next, short_prev,
//! };
//!
//! // Two long ticks, a switch, three short ticks.
//! let start = [2, 1, 2, 2, 3];
//! let entry = long_next(start).and_then(long_next).unwrap();
//! let (mut live, parked) = park(entry).unwrap();
//! assert_eq!((entry, live, parked), ([2, 2, 3, 5, 6], [3, 5, 6], [1, 1]));
//! for _ in 0..3 {
//!     live = short_next(live).unwrap();
//! }
//! assert_eq!(live, [8, 11, 14]);
//!
//! // Undo in reverse order: the short ticks, the switch, the long ticks.
//! for _ in 0..3 {
//!     live = short_prev(live).unwrap();
//! }
//! let back = restore(live, parked).unwrap();
//! assert_eq!(long_prev(back).and_then(long_prev), Some(start));
//!
//! // Without the parked pair a different entry window explains the same triple.
//! assert_eq!(restore(live, [0, 0]), Some([2, 3, 3, 5, 6]));
//! ```
//!
//! The following worked composition uses the forward and inverse steps as
//! controls. Run `harmonic_read` from the repository checkout.
#![doc = ::core::include_str!("../../docs/proofs/harmonics.md")]

pub mod address;
pub mod port;
pub mod tap;

const fn fit(value: i128) -> Option<i64> {
    if value < i64::MIN as i128 || value > i64::MAX as i128 {
        None
    } else {
        Some(value as i64)
    }
}

/// Next sample of the opposite-sign plastic return, `xⁿ(x³−x−1)−(x³+x²−1)`.
/// An oldest-first window of length `n+3` sets the delay; at least four
/// samples are required. Overlapping taps at short delays count separately.
/// The polynomial is reciprocal: reading the same window backwards gives
/// the preceding sample instead. Neither operation certifies the input law.
/// Returns `None` for a short window or an answer outside `i64`.
///
/// ```
/// use morph::experimental::joining::plastic_return_next;
/// // Two-tick delay: the next value is 2·3 + 2·4 − 1.
/// assert_eq!(plastic_return_next(&[1, 2, 3, 4, 5]), Some(13));
/// assert_eq!(plastic_return_next(&[13, 5, 4, 3, 2]), Some(1));
/// ```
pub fn plastic_return_next(history: &[i64]) -> Option<i64> {
    let &[a, _, c, d, ..] = history else {
        return None;
    };
    let n = history.len() - 3;
    fit(
        i128::from(history[n + 1]) + i128::from(history[n]) + i128::from(d) + i128::from(c)
            - i128::from(a),
    )
}

/// Signed residual of the shared Salem quartic on five oldest-first samples.
/// On the plastic parent recurrence it negates each tick. Zero means the
/// alternating component is absent, not that the history has stopped.
/// The alternating sample itself is one third of this exact numerator.
pub const fn salem_clock_residual([a, b, c, d, e]: [i64; 5]) -> i128 {
    a as i128 - b as i128 - c as i128 - d as i128 + e as i128
}

/// Read `(alternating numerator, six-step phase pair)` on the shared
/// seventh-degree rung. For consecutive windows of that recurrence the
/// result advances as `(k, [u, v]) -> (-k, [v, v-u])`. Both zero means
/// a quartic history, not a stopped one. Does not certify the input law.
pub const fn salem_clock_split([a, b, c, d, e, f, g]: [i64; 7]) -> (i128, [i128; 2]) {
    let x = salem_clock_residual([a, b, c, d, e]);
    let y = salem_clock_residual([b, c, d, e, f]);
    let z = salem_clock_residual([c, d, e, f, g]);
    (x - y + z, [x + y, y + z])
}

/// Append `a + b` to `[a, b, c]` and drop `a`.
pub const fn short_next([a, b, c]: [i64; 3]) -> Option<[i64; 3]> {
    match a.checked_add(b) {
        Some(next) => Some([b, c, next]),
        None => None,
    }
}

/// Undo [`short_next`]: recover the dropped oldest size as `c - a`.
///
/// The same step shrinks a row of **exclusive ends**. For the Padovan
/// widths `21 | 7 | 9`, read the wider outer piece first. Steps 2, 6, 5
/// give local ends inside the respective pieces, in that same convention.
/// The caller stops when a piece would disappear; a signed window need
/// not be a partition. See “Which side must a child remember?” in
/// `docs/research/handbook/hosts.md`.
///
/// ```
/// use morph::experimental::joining::short_prev;
///
/// let mut rows = std::iter::successors(Some([21, 28, 37]), |&ends| short_prev(ends))
///     .take_while(|&[a, b, c]| 0 < a && a < b && b < c);
/// assert_eq!(rows.nth(2), Some([12, 16, 21])); // step 2
/// assert_eq!(rows.nth(2), Some([5, 7, 9]));    // step 5
/// assert_eq!(rows.next(), Some([4, 5, 7]));    // step 6
/// assert_eq!(rows.last(), Some([2, 3, 4]));    // next would be [2, 2, 3]
/// ```
pub const fn short_prev([a, b, c]: [i64; 3]) -> Option<[i64; 3]> {
    match c.checked_sub(a) {
        Some(dropped) => Some([dropped, a, b]),
        None => None,
    }
}

/// Take the smallest strictly positive move from a positive plastic window.
///
/// Let `T` be [`short_next`]. Take `T v - v` if all three entries are
/// positive, otherwise `T v + v`. Return the new window and the equivalent
/// number of short steps (`-4` or `3`). `None` means a nonpositive input or
/// a result outside `i64`; the intermediate `T v` need not fit.
///
/// Among all positive runs of those two moves from this start, repeating
/// this rule minimizes every slot at every tick. The window alone restarts
/// it. To rewind, undo the sum of the shifts with [`short_prev`] for a
/// positive sum or [`short_next`] for a negative one.
///
/// ```
/// use morph::experimental::joining::positive_step;
/// // Opposite moves arrive at the same window.
/// assert_eq!(positive_step([1, 1, 1]), Some(([2, 2, 3], 3)));
/// assert_eq!(positive_step([5, 7, 9]), Some(([2, 2, 3], -4)));
/// ```
pub fn positive_step([a, b, c]: [i64; 3]) -> Option<([i64; 3], i64)> {
    if a <= 0 || b <= 0 || c <= 0 {
        return None;
    }
    let gap = c - b;
    if a < b && 0 < gap && gap < a {
        // Form a + b - c without requiring a + b to fit.
        return Some(([b - a, gap, a - gap], -4));
    }
    let ab = a.checked_add(b)?;
    let total = ab.checked_add(c)?;
    Some(([ab, b + c, total], 3))
}

/// Which dots survive growth and retreat on a rotating partition.
///
/// On growth the first cell becomes the last; cells keep their offsets
/// and can gain new dots at the right. Retreat undoes that placement,
/// deleting the arrivals. Regrowth creates fresh dots, not the deleted ones.
/// The number of cells stays fixed. Keep the partition at the lowest level
/// visited, not the whole path. See `docs/math/recurrences/totals.md`.
///
/// ```
/// use morph::{experimental::joining::Excursion, partition::Partition};
///
/// let large = Partition::from_ends(&[3, 7, 9]).unwrap();
/// let small = Partition::from_ends(&[1, 2, 3]).unwrap();
/// let shrink = Excursion { down: 4, up: 0 };
/// let refill = shrink.then(shrink.reverse()).unwrap();
/// let survived = |rank| large.rank(refill.carry(small, large.locate(rank)?)?);
/// assert_eq!(survived(3), Some(3));
/// assert_eq!(survived(4), None); // occupied again, but not by the original
/// ```
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct Excursion {
    /// Steps from the start down to the minimum.
    pub down: usize,
    /// Steps from the minimum up to the finish.
    pub up: usize,
}

impl Excursion {
    /// Concatenate paths sharing a boundary. A climb cancels a later descent.
    /// Returns `None` if either reduced distance exceeds `usize`.
    pub fn then(self, next: Self) -> Option<Self> {
        let cancel = self.up.min(next.down);
        Some(Self {
            down: self.down.checked_add(next.down - cancel)?,
            up: next.up.checked_add(self.up - cancel)?,
        })
    }

    /// Invert the correspondence on survivors only, using the same minimum.
    pub fn reverse(self) -> Self {
        Self {
            down: self.up,
            up: self.down,
        }
    }

    /// Move a `(cell, offset)` between the endpoint views. `None` means
    /// the address is outside the cell set or its offset missed the minimum.
    /// The caller supplies the lowest partition in its own cell order and
    /// checks the placement rule. No log of intervening views is needed.
    pub fn carry(
        self,
        lowest: crate::partition::Partition<'_>,
        (cell, offset): (usize, u64),
    ) -> Option<(usize, u64)> {
        let width = lowest.prefix_len(lowest.total());
        if cell >= width {
            return None;
        }
        // Both sums are below twice the length of a slice of u64.
        let at_low = (cell + self.down % width) % width;
        lowest.rank((at_low, offset))?;
        Some(((at_low + width - self.up % width) % width, offset))
    }
}

/// Recover the oldest-first short window from its total and the totals after
/// one and two [`short_next`] steps. Totals are widened because the sum of
/// three `i64` slots need not fit `i64`. `None` means a recovered slot does
/// not fit. A fourth total must equal the first plus the second under this
/// law; agreement does not certify the law or any later observation.
pub fn short_from_totals([s0, s1, s2]: [i128; 3]) -> Option<[i64; 3]> {
    let b = fit(s1.checked_sub(s0)?)?;
    let c = fit(s2.checked_sub(s1)?)?;
    let a = fit(s0.checked_sub(i128::from(b) + i128::from(c))?)?;
    Some([a, b, c])
}

/// Append `u + c` to `[u, v, a, b, c]` and drop `u`.
pub const fn long_next([u, v, a, b, c]: [i64; 5]) -> Option<[i64; 5]> {
    match u.checked_add(c) {
        Some(next) => Some([v, a, b, c, next]),
        None => None,
    }
}

/// Undo [`long_next`]: recover the dropped oldest size as `e - d`.
pub const fn long_prev([a, b, c, d, e]: [i64; 5]) -> Option<[i64; 5]> {
    match e.checked_sub(d) {
        Some(dropped) => Some([dropped, a, b, c, d]),
        None => None,
    }
}

/// Minimal rational recurrence order of the scalar history continued by
/// [`long_next`]. Five samples fit every time; a sixth can falsify the law
/// by disagreeing with its predicted sample. This is not an ambient rank.
pub fn long_active_order(window: [i64; 5]) -> u8 {
    let [a, b, c, d, e] = window.map(i128::from);
    let turn = d != a + b || e != b + c; // cubic residual sees the turn
    let plastic = a + c != b || b + d != c || c + e != d; // Φ₆ sees plastic
    2 * u8::from(turn) + 3 * u8::from(plastic)
}

/// Classify the first five samples only if the held law predicts the sixth.
pub fn long_checked_order([a, b, c, d, e, next]: [i64; 6]) -> Option<u8> {
    (i128::from(next) == i128::from(e) + i128::from(a)).then(|| long_active_order([a, b, c, d, e]))
}

/// Split a long window into its live triple and the two amounts by which its
/// last two sizes miss the short rule: `[b - v - u, c - a - v]`.
/// A pair of zeros means the window already follows the short rule.
pub const fn park([u, v, a, b, c]: [i64; 5]) -> Option<([i64; 3], [i64; 2])> {
    let (u, v) = (u as i128, v as i128);
    let first = fit(b as i128 - v - u);
    let second = fit(c as i128 - a as i128 - v);
    match (first, second) {
        (Some(first), Some(second)) => Some(([a, b, c], [first, second])),
        _ => None,
    }
}

/// Undo [`park`] at the same tick: rebuild the two oldest sizes from a live
/// triple and its parked pair. Step the triple back to the switch first.
pub const fn restore([a, b, c]: [i64; 3], [first, second]: [i64; 2]) -> Option<[i64; 5]> {
    let v = c as i128 - a as i128 - second as i128;
    let u = b as i128 - v - first as i128;
    match (fit(u), fit(v)) {
        (Some(u), Some(v)) => Some([u, v, a, b, c]),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::{long_next, long_prev, park, positive_step, restore, short_next, short_prev};

    const MAX: i64 = i64::MAX;
    const MIN: i64 = i64::MIN;

    #[test]
    fn three_short_totals_recover_the_slots_but_do_not_certify_the_tape() {
        let observe = |mut v: [i64; 3]| {
            std::array::from_fn::<_, 4, _>(|i| {
                if i != 0 {
                    v = short_next(v).unwrap();
                }
                v.into_iter().map(i128::from).sum::<i128>()
            })
        };
        let left = observe([1, 2, 4]);
        let right = observe([4, 2, 1]);
        assert_eq!(left, [7, 9, 13, 16]);
        assert_eq!(right, [7, 9, 10, 16]);
        let advanced = (0..5).fold([1, 2, 4], |v, _| short_next(v).unwrap());
        assert_eq!(advanced.map(i128::from), [left[0], left[1], left[2]]);
        assert_eq!(observe([3, 6, 12]), left.map(|s| 3 * s));
        for start in [[1, 2, 4], [4, 2, 1], [-5, 2, 4], [0, MAX, 0], [0, MIN, 0]] {
            let [a, b, c, d] = observe(start);
            assert_eq!(super::short_from_totals([a, b, c]), Some(start));
            assert_eq!(d, a + b);
        }
        // A valid prefix cannot certify a later reading: reject at offset 1.
        let residual = |[a, b, _, d]: [i128; 4]| d - a - b;
        let mut shifted = observe(short_next([1, 2, 4]).unwrap());
        shifted[3] += 1;
        assert_eq!((residual(left), residual(shifted)), (0, 1));
        for impossible in [
            [i128::from(MAX) + 1; 3],
            [0, i128::MAX, 0],
            [0, 0, i128::MIN],
            [i128::MIN, i128::MAX, 0],
        ] {
            assert_eq!(super::short_from_totals(impossible), None);
        }
    }

    #[test]
    fn quintic_observed_order_needs_five_samples_and_is_shift_invariant() {
        let order = super::long_active_order;
        let turn = [1, 0, -1, -1, 0];
        let plastic = [-1, 2, 1, 1, 3];
        let mixed = std::array::from_fn(|j| turn[j] + plastic[j]);
        assert_eq!(mixed, [0, 2, 0, 0, 3]); // signed cancellations hide individual modes
        for (w, expected) in [
            ([0; 5], 0),
            (turn, 2),
            (plastic, 3),
            (mixed, 5),
            ([0, 0, 0, 0, 1], 5),
        ] {
            assert_eq!(order(w), expected);
            assert_eq!(order(long_next(w).unwrap()), expected);
            assert_eq!(order(long_prev(w).unwrap()), expected);
        }
        assert_eq!(order([MAX, 0, -MAX, -MAX, 0]), 2);
        assert_eq!(order([MAX, MIN, MAX, -1, -1]), 3);
        assert_eq!(super::long_checked_order([0, 2, 0, 0, 3, 3]), Some(5));
        assert_eq!(super::long_checked_order([0, 2, 0, 0, 3, 4]), None);
        assert_eq!(super::long_checked_order([MAX, 0, 0, 0, 1, MIN]), None);
    }

    #[test]
    fn salem_clock_keeps_the_sign_across_the_full_sample_range() {
        let hi = i128::from(MAX);
        let lo = i128::from(MIN);
        let read = super::salem_clock_residual;
        assert_eq!(read([MAX, MIN, MIN, MIN, MAX]), 2 * hi - 3 * lo);
        assert_eq!(read([MIN, MAX, MAX, MAX, MIN]), 2 * lo - 3 * hi);
    }

    #[test]
    fn salem_clock_split_replays_the_seventh_degree_parent() {
        for (mut w, mut k, u, v) in [
            ([1, 1, 1, 1, 2, 3, 5], 0, 0, 0),
            ([0, 0, 0, 0, 1, 0, 2], 3, 0, 0),
            ([0, 0, 0, 0, 1, 0, -1], 0, 0, -3),
            ([0, 0, 0, 0, 1, 0, 0], 1, 0, -2),
        ] {
            let phase = [u, v, v - u, -u, -v, u - v];
            for i in 0..36 {
                let [a, b, c, d, e, f, g] = w;
                let (amplitude, [u, v]) = super::salem_clock_split(w);
                assert_eq!((amplitude, u, v), (k, phase[i % 6], phase[(i + 1) % 6]));
                let residual = super::salem_clock_residual;
                assert_eq!(k + 2 * u - v, 3 * residual([a, b, c, d, e]));
                assert_eq!(u + v - k, 3 * residual([b, c, d, e, f]));
                assert_eq!(k - u + 2 * v, 3 * residual([c, d, e, f, g]));
                // (E³ + 1)F(E) = E⁷ − E⁶ − E⁵ − E² − E + 1.
                w = [b, c, d, e, f, g, g + f + c + b - a];
                k = -k;
            }
        }
    }

    fn windows<const N: usize>() -> impl Iterator<Item = [i64; N]> {
        (0..5_usize.pow(N as u32)).map(|mut code| {
            std::array::from_fn(|_| {
                let digit = (code % 5) as i64 - 2;
                code /= 5;
                digit
            })
        })
    }

    #[test]
    fn positive_step_needs_no_more_room_in_any_slot_than_any_legal_path() {
        fn compare(v: [i64; 3], minima: &[[i64; 3]]) {
            let Some((&minimum, rest)) = minima.split_first() else {
                return;
            };
            let t = short_next(v).unwrap();
            for sign in [-1, 1] {
                let other: [i64; 3] = std::array::from_fn(|i| t[i] + sign * v[i]);
                if other.iter().all(|&x| x > 0) {
                    assert!(minimum.iter().zip(other).all(|(&x, y)| x <= y));
                    compare(other, rest);
                }
            }
        }
        for start in windows::<3>().map(|v| v.map(|x| x + 3)) {
            let mut v = start;
            let minima = std::array::from_fn::<_, 10, _>(|_| {
                let (next, shift) = positive_step(v).unwrap();
                let expected = match shift {
                    -4 => (0..4).fold(v, |w, _| short_prev(w).unwrap()),
                    3 => (0..3).fold(v, |w, _| short_next(w).unwrap()),
                    _ => unreachable!(),
                };
                assert_eq!(next, expected);
                assert!(next.iter().all(|&x| x > 0));
                v = next;
                v
            });
            compare(start, &minima);
        }
    }

    #[test]
    fn positive_step_merges_five_possible_starts_in_one_turn() {
        let mut v = [1; 3];
        let mut totals = [0; 7];
        for total in &mut totals {
            *total = v.iter().sum::<i64>();
            v = positive_step(v).unwrap().0;
        }
        assert_eq!(totals, [3, 7, 16, 5, 12, 4, 9]);
        assert_eq!(v, [1; 3]);

        // All seven phases, five merging starts each, then the first miss.
        let mut start = v;
        for j in 0..42 {
            let mut end = start;
            let mut net = 0;
            for _ in 0..7 {
                let (next, shift) = positive_step(end).unwrap();
                end = next;
                net += shift;
            }
            let phase = (0..j % 7).fold(v, |w, _| short_next(w).unwrap());
            assert_eq!(end == phase, j < 35);
            assert_eq!((net..0).fold(end, |w, _| short_next(w).unwrap()), start);
            start = short_next(start).unwrap();
        }
    }

    #[test]
    fn positive_step_rewinds_a_long_descent_without_a_move_log() {
        let start = (0..132).fold([1; 3], |v, _| short_next(v).unwrap());
        let mut v = start;
        let mut net = 0;
        for _ in 0..33 {
            let (next, shift) = positive_step(v).unwrap();
            net += shift;
            v = next;
        }
        assert_eq!((v, net), ([1; 3], -132));
        assert_eq!((net..0).fold(v, |w, _| short_next(w).unwrap()), start);
        assert_eq!(positive_step(v), Some(([2, 2, 3], 3)));
    }

    #[test]
    fn positive_step_checks_the_result_not_the_intermediate_sum() {
        assert_eq!(
            positive_step([MAX - 2, MAX - 1, MAX]),
            Some(([1, 1, MAX - 3], -4))
        );
        assert_eq!(positive_step([1, 1, MAX - 2]), Some(([2, MAX - 1, MAX], 3)));
        assert_eq!(positive_step([1, 1, MAX - 1]), None);
        assert_eq!(positive_step([MAX, 1, 1]), None);
        for v in [[0, 1, 1], [1, MIN, 2], [1, 1, 0]] {
            assert_eq!(positive_step(v), None);
        }
    }

    #[test]
    fn every_small_signed_window_returns_through_either_direction_first() {
        for w in windows::<3>() {
            assert_eq!(short_next(w).and_then(short_prev), Some(w));
            assert_eq!(short_prev(w).and_then(short_next), Some(w));
        }
        for w in windows::<5>() {
            assert_eq!(long_next(w).and_then(long_prev), Some(w));
            assert_eq!(long_prev(w).and_then(long_next), Some(w));
            let (live, parked) = park(w).unwrap();
            assert_eq!(restore(live, parked), Some(w));
            let [first, second, a, b, c] = w;
            let rebuilt = restore([a, b, c], [first, second]).unwrap();
            assert_eq!(park(rebuilt), Some(([a, b, c], [first, second])));
        }
    }

    #[test]
    fn a_result_that_fits_survives_an_intermediate_overflow() {
        // b - v leaves i64 before u brings it back.
        let low = [-1, 1, 0, MIN, 0];
        assert_eq!(park(low), Some(([0, MIN, 0], [MIN, -1])));
        assert_eq!(restore([0, MIN, 0], [MIN, -1]), Some(low));
        // c - a leaves i64 before the parked amount brings it back.
        let high = [0, MAX, -1, 0, MAX];
        assert_eq!(park(high), Some(([-1, 0, MAX], [-MAX, 1])));
        assert_eq!(restore([-1, 0, MAX], [-MAX, 1]), Some(high));
    }

    #[test]
    fn a_field_outside_i64_is_refused_forward_and_backward() {
        assert_eq!(short_next([MAX, 1, 0]), None);
        assert_eq!(short_next([MIN, -1, 0]), None);
        assert_eq!(long_next([MAX, 0, 0, 0, 1]), None);
        assert_eq!(long_next([MIN, 0, 0, 0, -1]), None);
        assert_eq!(park([-1, -1, 0, MAX, 0]), None);
        assert_eq!(park([0, 1, MAX, 0, MIN]), None);

        assert_eq!(short_prev([-1, 0, MAX]), None);
        assert_eq!(short_prev([1, 0, MIN]), None);
        assert_eq!(long_prev([0, 0, 0, -1, MAX]), None);
        assert_eq!(long_prev([0, 0, 0, 1, MIN]), None);
        assert_eq!(restore([-1, 0, MAX], [0, 0]), None);
        assert_eq!(restore([0, MAX, 0], [0, 1]), None);
    }

    #[test]
    fn restoring_a_later_triple_does_not_resume_the_long_forecast() {
        let start = [2, 1, 2, 2, 3];
        let (mut live, parked) = park(start).unwrap();
        let mut uninterrupted = start;
        for _ in 0..12 {
            live = short_next(live).unwrap();
            uninterrupted = long_next(uninterrupted).unwrap();
        }
        let chart = restore(live, parked).unwrap();
        let next = |w: Option<[i64; 5]>| w.map(|w| w[4]);
        assert_eq!(short_next(live).map(|w| w[2]), Some(114));
        assert_eq!(next(long_next(chart)), Some(115));
        assert_eq!(next(long_next(uninterrupted)), Some(129));
    }
}
