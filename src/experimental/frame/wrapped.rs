//! Wrapped plastic clocks and frames. [`plastic_gain_phase`] fits byte
//! histories. [`plastic_sum_phase`], [`mixed_sum_phase`] and
//! [`mixed_norm_phase`] count sums; [`plastic_exchange`] updates a frame.
//!
//! An unknown **constant receive-side offset** needs one more consecutive
//! observation than [`plastic_gain_phase`]. The plastic update gives
//! `bias = y0 + y1 - y3`, including across a wrap. A fifth count can check
//! the same offset on a second window; do not substitute a forecast for it.
//!
//! ```
//! use morph::experimental::frame::wrapped::plastic_gain_phase;
//! let [a,b,c,d,e] = [238u8, 30, 250, 18, 30]; // five received counts
//! let bias = a.wrapping_add(b).wrapping_sub(d);
//! assert_eq!(bias, 250);
//! let centered = [a,b,c].map(|x| x.wrapping_sub(bias));
//! let fit = plastic_gain_phase([6,0,4], centered).unwrap();
//! assert_eq!((fit.gain, fit.gain_modulus, fit.lag, fit.period), (6,128,223,224));
//! assert_eq!(b.wrapping_add(c).wrapping_sub(e), bias);
//! ```

use super::SixRegister;
use crate::ring::Plastic;
use core::num::Wrapping;

/// A two-bit reading that advances on `ρx + x` and holds on `ρx − x`.
///
/// Supply power-basis coefficients, not three successive counts. Only the
/// low three bits of each matter. Returns `None` exactly when all are even.
/// Otherwise the reading of a product is the sum of the readings modulo four.
/// Subtract a reference reading to cancel any common multiplier with an
/// odd coefficient, even if that multiplier changes between observations.
///
/// The phase difference counts sums modulo four, not elapsed ticks or
/// their order. If the reference also steps, it counts sums **relative**
/// to that reference. See `docs/math/plastic/counters.md` for the proof.
///
/// ```
/// use morph::{experimental::frame::wrapped::plastic_sum_phase, ring::Plastic};
/// let mark = Plastic([0, 1, 0]);
/// let next = mark.checked_mul_rho().unwrap();
/// let phase = |x| plastic_sum_phase(x).unwrap();
/// let sum = mark.checked_add(next).unwrap();
/// let difference = next.checked_sub(mark).unwrap();
/// assert_eq!((phase(sum) + 4 - phase(mark)) % 4, 1);
/// assert_eq!(phase(difference), phase(mark));
/// ```
pub fn plastic_sum_phase(mark: Plastic) -> Option<u8> {
    phase_and_cube(mark.0.map(|x| x as u8)).map(|(phase, _)| phase)
}

/// Read the plastic sum phase of a [`SixRegister`] through an unknown golden gain.
///
/// Use the same ordered basis `1, ρ, ρ² | φ, φρ, φρ²` at both readings.
/// Only the low three bits per slot matter. Returns `None` for an all-even
/// mark. On units, products add readings modulo four. Multiplication by
/// any golden unit leaves the reading alone; multiplication by a plastic
/// unit adds its [`plastic_sum_phase`]. Other gains can change the reading
/// too: this does not factor an arbitrary mixed mark.
/// If the two reports can use opposite golden roots, use [`mixed_norm_phase`].
///
/// ```
/// use morph::experimental::frame::{SixRegister, wrapped::mixed_sum_phase};
/// let x = SixRegister([[1, 0, 0], [0, 2, 0]]); // 1 + 2φρ
/// let y = x.golden_step().unwrap();
/// assert_eq!(mixed_sum_phase(x), Some(1));
/// assert_eq!(mixed_sum_phase(y), Some(1));
/// // Three plastic steps multiply by ρ³ = 1 + ρ.
/// let sum = (0..3).try_fold(y, |v, _| v.plastic_step()).unwrap();
/// assert_eq!(mixed_sum_phase(sum), Some(2));
/// ```
pub fn mixed_sum_phase(mark: SixRegister) -> Option<u8> {
    let x = mark.0.map(|row| row.map(|v| (v & 7) as u8));
    if x.iter().flatten().all(|v| v & 1 == 0) {
        return None;
    }
    // The residue field has 64 elements. As for the plastic phase, take
    // z = (x^63 - 1)/2 mod 4, then read the ρ² coefficient of z - z².
    let cube = mixed_mul8(mixed_mul8(x, x), x);
    let seventh = mixed_mul8(mixed_mul8(cube, cube), x);
    let mut power = seventh;
    for _ in 0..3 {
        power = mixed_mul8(power, power);
    }
    let [a, b] = mixed_mul8(power, seventh).map(|row| row.map(|v| v >> 1));
    Some(a[2].wrapping_sub(mul8(a, a)[2] + mul8(b, b)[2]) & 3)
}

// φ² = 1 + φ. The second row is (a+b)(c+d) - ac.
fn mixed_mul8([a, b]: [[u8; 3]; 2], [c, d]: [[u8; 3]; 2]) -> [[u8; 3]; 2] {
    let add = |x: [u8; 3], y: [u8; 3]| core::array::from_fn(|i| (x[i] + y[i]) & 7);
    let ac = mul8(a, c);
    let sum = mul8(add(a, b), add(c, d));
    [
        add(ac, mul8(b, d)),
        core::array::from_fn(|i| sum[i].wrapping_sub(ac[i]) & 7),
    ]
}

/// Compare mixed marks without agreeing on a golden root.
///
/// Returns the [`plastic_sum_phase`] of the product with the golden
/// conjugate, or `None` for an all-even mark. Products add modulo four.
/// Under plastic sums and differences and arbitrary golden unit gains,
/// **only the high bit** toggles, once per sum. Compare high bits for
/// parity; retain both bits if composing reports. Use [`mixed_sum_phase`]
/// for the count modulo four when the golden root stays fixed.
///
/// ```
/// use morph::experimental::frame::{SixRegister, wrapped::mixed_norm_phase};
/// let x = SixRegister([[1, 0, 0], [0, -2, 2]]);
/// let other_root = SixRegister([[1, -2, 2], [0, 2, -2]]);
/// assert_eq!(mixed_norm_phase(x), Some(1));
/// assert_eq!(mixed_norm_phase(other_root), Some(1));
/// let sum = (0..3).try_fold(other_root, |v, _| v.plastic_step()).unwrap();
/// assert_eq!(mixed_norm_phase(sum), Some(3));
/// ```
pub fn mixed_norm_phase(mark: SixRegister) -> Option<u8> {
    let (norm, _) = norm_and_conjugate(mark);
    phase_and_cube(norm.map(|x| x.0 as u8 & 7)).map(|(phase, _)| phase)
}

type Row = [Wrapping<i64>; 3];

// (a + φb)(a + (1-φ)b) = a(a+b) - b². The low bits serve either width.
fn norm_and_conjugate(mark: SixRegister) -> (Row, [Row; 2]) {
    let [a, b] = mark.0.map(|row| row.map(Wrapping));
    let sum = core::array::from_fn(|i| a[i] + b[i]);
    let product = row_product(a, sum);
    let square = row_product(b, b);
    let norm = core::array::from_fn(|i| product[i] - square[i]);
    (norm, [sum, b.map(|x| -x)])
}

fn adjugate_and_norm([a, b, c]: Row) -> (Row, i64) {
    // Cross the last two rows of multiplication by a + bρ + cρ²:
    // (b, a+c, b+c) × (c, b, a+c). Only the constant slot survives.
    let p = (a + c) * (a + c) - b * (b + c);
    let q = c * c - a * b;
    let r = b * b - c * (a + c);
    ([p, q, r], (a * p + b * r + c * q).0)
}

pub(super) fn inverse_candidate(mark: SixRegister) -> Option<SixRegister> {
    let (norm, conjugate) = norm_and_conjugate(mark);
    let ([p, q, r], determinant) = adjugate_and_norm(norm);
    let reciprocal = match determinant {
        1 => [p, q, r],
        -1 => [-p, -q, -r],
        _ => return None,
    };
    let rows = conjugate.map(|row| row_product(row, reciprocal).map(|v| v.0));
    Some(SixRegister(rows))
}

// ρ³ = 1 + ρ, ρ⁴ = ρ + ρ². At most five products of sevens per byte.
fn mul8(x: [u8; 3], y: [u8; 3]) -> [u8; 3] {
    let low = |v: u8| v & 7;
    row_product(x.map(low), y.map(low)).map(low)
}

fn row_product<T>([a, b, c]: [T; 3], [d, e, f]: [T; 3]) -> [T; 3]
where
    T: Copy + core::ops::Add<Output = T> + core::ops::Mul<Output = T>,
{
    let high = b * f + c * e;
    let top = c * f;
    [
        a * d + high,
        a * e + b * d + high + top,
        a * f + b * e + c * d + top,
    ]
}

fn cube8(x: [u8; 3]) -> [u8; 3] {
    mul8(mul8(x, x), x)
}

fn phase_and_cube(x: [u8; 3]) -> Option<(u8, [u8; 3])> {
    if x.iter().all(|v| v & 1 == 0) {
        return None;
    }
    let cube = cube8(x);
    // x^7 is one modulo two. Dropping the low bit of each coefficient
    // therefore gives exactly (x^7 - 1)/2 modulo four.
    let t = mul8(mul8(cube, cube), x).map(|v| v >> 1);
    Some((t[2].wrapping_sub(mul8(t, t)[2]) & 3, cube))
}

/// Apply `A += weight * u[write] * v[read]ᵀ` to a table of returns.
///
/// For an invertible frame `A`, supply `returns[i][j] = v[i]ᵀ A⁻¹ u[j]`.
/// Each triple, including `weight`, is in ascending powers of ρ modulo
/// eight. The port vectors stay fixed. On success add the returned change
/// to the [`plastic_sum_phase`] of the determinant modulo four. The updated
/// table is ready for the next exchange. `None` means the proposed frame
/// is not invertible modulo eight; nothing changed.
///
/// This updates only the table, not the host's frame. Negate the weight
/// modulo eight at the same ports to undo. See `docs/math/plastic/counters.md`.
///
/// # Panics
///
/// Panics if `read` or `write` is outside the table.
///
/// ```
/// use morph::experimental::frame::wrapped::plastic_exchange;
/// // One mark, initially 1. Adding 1 would give a nonunit.
/// let mut returns = [[[1, 0, 0]]];
/// assert_eq!(plastic_exchange(&mut returns, 0, 0, [1, 0, 0]), None);
/// // Add ρ instead. The new mark is ρ³, not the old return 1.
/// assert_eq!(plastic_exchange(&mut returns, 0, 0, [0, 1, 0]), Some(1));
/// assert_eq!(plastic_exchange(&mut returns, 0, 0, [0, 7, 0]), Some(3));
/// assert_eq!(returns, [[[1, 0, 0]]]);
/// ```
pub fn plastic_exchange<const W: usize>(
    returns: &mut [[[u8; 3]; W]],
    read: usize,
    write: usize,
    weight: [u8; 3],
) -> Option<u8> {
    let (above, rest) = returns.split_at_mut(read);
    let (pivot, below) = rest.split_first_mut().unwrap();
    let mut factor = mul8(weight, pivot[write]);
    factor[0] += 1;
    let (phase, cube) = phase_and_cube(factor)?;
    // Every unit has 28th power one. Scale the pivot row by factor⁻¹
    // first; all other rows can then use it without a scratch copy.
    let inverse = cube8(cube8(cube));
    for x in &mut *pivot {
        *x = mul8(*x, inverse);
    }
    for row in above.iter_mut().chain(below) {
        let scale = mul8(weight, row[write]);
        if scale == [0; 3] {
            continue;
        }
        for (cell, &base) in row.iter_mut().zip(pivot.iter()) {
            let delta = mul8(scale, base);
            *cell = core::array::from_fn(|i| cell[i].wrapping_sub(delta[i]) & 7);
        }
    }
    Some(phase)
}

/// Append one site to a path with unit edges, even at a singular prefix.
///
/// Pass consecutive determinants `[previous, current]` and the new diagonal,
/// all in ascending powers of ρ modulo eight. Start with `[0, 1]`. The ratio
/// `previous / current` is the last diagonal entry of the inverse only
/// when `current` has an odd coefficient. The pair needs no inverse.
/// To remove the site, swap the pair, step with the same diagonal and swap
/// back. Retain that diagonal if it cannot be reproduced.
///
/// ```
/// use morph::experimental::frame::wrapped::plastic_path_step;
/// let empty = [[0, 0, 0], [1, 0, 0]];
/// let d = [7, 2, 1]; // ρ⁴ + ρ⁻⁴
/// let mut pair = empty;
/// for _ in 0..6 {
///     pair = plastic_path_step(pair, d);
/// }
/// assert_eq!(pair[1], [0; 3]);
/// // Even an unknown seventh diagonal leaves the same pair.
/// assert_eq!(plastic_path_step(pair, [4, 1, 5]), empty);
/// ```
pub fn plastic_path_step([previous, current]: [[u8; 3]; 2], diagonal: [u8; 3]) -> [[u8; 3]; 2] {
    let product = mul8(diagonal, current);
    let next = core::array::from_fn(|i| product[i].wrapping_sub(previous[i]) & 7);
    [current.map(|v| v & 7), next]
}

/// All compatible integer gains and lags, independently reduced to their
/// least nonnegative residues. A modulus or period of one imposes no constraint.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GainPhase {
    pub gain: u8,
    pub gain_modulus: u16,
    pub lag: u16,
    pub period: u16,
}

/// Given two oldest-first triples, solve `capture = gain * T^lag(base)`
/// for `T(a,b,c)=(b,c,a+b)` in native wrapping byte arithmetic. `None`
/// means that no such integer pair exists. A match is not evidence of a
/// physical source, noise tolerance, an absolute tick, or an unwrapped gain.
///
/// ```
/// use morph::experimental::frame::wrapped::{plastic_gain_phase, GainPhase};
/// // One tick backward from (6,0,4) gives (-2,6,0); multiply by six and wrap.
/// assert_eq!(plastic_gain_phase([6,0,4],[244,36,0]), Some(GainPhase {
///     gain: 6, gain_modulus: 128, lag: 223, period: 224,
/// }));
/// assert_eq!(plastic_gain_phase([1,0,0],[1,2,0]), None);
/// ```
pub fn plastic_gain_phase(base: [u8; 3], capture: [u8; 3]) -> Option<GainPhase> {
    let valuation = |[a, b, c]: [u8; 3]| (a | b | c).trailing_zeros();
    let (k, j) = (valuation(base), valuation(capture));
    if j < k {
        return None;
    }
    let gain_modulus = 256 >> k;
    if j == 8 {
        return Some(GainPhase {
            gain: 0,
            gain_modulus,
            lag: 0,
            period: 1,
        });
    }
    // In power order (a,c,b), a tick multiplies by ρ. Clear the
    // primitive base once, leaving its odd norm in the gain.
    let row = |[a, b, c]: [u8; 3], shift: u32| [a, c, b].map(|v| Wrapping(i64::from(v >> shift)));
    let (adj, norm) = adjugate_and_norm(row(base, k));
    let mut x = row_product(row(capture, j), adj);
    let mut lag = 0;
    // Divide by ρ until the nonzero binary residue is 1.
    while (x[1].0 | x[2].0) & 1 != 0 {
        let [a, b, c] = x;
        x = [b - a, c, a];
        lag += 1;
    }
    let mut period = 7;
    let mut back = [1, 2, -2].map(Wrapping); // ρ⁻⁷
    for bit in 1..(8 - j) {
        if bit > 1 {
            back = row_product(back, back);
        }
        // At this bit ρ^(-period) toggles ρ², and only at bit 1
        // also ρ. The first decides the lag; the second checks it.
        if x[2].0 & (1 << bit) != 0 {
            x = row_product(x, back);
            lag += period;
        }
        if x[1].0 & (1 << bit) != 0 {
            return None;
        }
        period *= 2;
    }
    // The remainder is scalar. Odd bytes satisfy u^64 = 1.
    let odd = (x[0].0 as u8).wrapping_mul((norm as u8).wrapping_pow(63)) & (u8::MAX >> j);
    Some(GainPhase {
        gain: odd << (j - k),
        gain_modulus,
        lag,
        period,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mixed_phase_ignores_golden_gain_but_not_golden_conjugation() {
        let phase = mixed_sum_phase;
        for i in 0..512 {
            let row = [0, 3, 6].map(|s| (i >> s) & 7);
            let expected = plastic_sum_phase(Plastic(row.map(i128::from)));
            let x = SixRegister([row, [0; 3]]);
            assert_eq!(phase(x), expected);
            assert_eq!(phase(x.undo_golden().unwrap()), expected);
            for a in 0..8 {
                for b in 0..8 {
                    let product = SixRegister([a, b].map(|g| row.map(|v| g * v)));
                    let count = expected.filter(|_| (a | b) & 1 != 0);
                    assert_eq!(phase(product), count);
                    assert_eq!(mixed_norm_phase(product), count.map(|p| (2 * p) & 3));
                }
            }
        }

        // 1 + 4ρ² squares to 1 modulo eight. It takes y to its golden
        // conjugate, so their norms agree even though their phases differ.
        let y = SixRegister([[1, 0, 0], [0, 0, 4]]);
        let conjugate = SixRegister([[1, 0, 4], [0, 0, -4]]);
        assert_eq!((phase(y), phase(conjugate)), (Some(0), Some(2)));
        assert_eq!(mixed_norm_phase(y), mixed_norm_phase(conjugate));
    }

    #[test]
    fn mixed_phase_needs_two_equal_reports_to_compose_one_relative_sum() {
        // H = 1 + 2φ(ρ²−ρ). Compute H times its conjugate independently.
        let b = Plastic([0, -2, 2]);
        let a = Plastic([1, 0, 0]);
        let norm = a
            .checked_add(b)
            .unwrap()
            .checked_sub(b.checked_mul(b).unwrap())
            .unwrap();
        let relative_sum = (0..7).try_fold(a, |x, _| x.checked_mul_rho()).unwrap();
        assert_eq!(norm.0.map(|v| v & 7), relative_sum.0);
        assert_eq!(plastic_sum_phase(relative_sum), Some(1));
        let h = SixRegister([[1, 0, 0], [0, -2, 2]]);
        let other = SixRegister([[1, -2, 2], [0, 2, -2]]);
        assert_eq!(mixed_norm_phase(h), Some(1));
        assert_eq!(mixed_norm_phase(other), Some(1));
        let product = SixRegister([relative_sum.0.map(|v| v as i64), [0; 3]]);
        assert_eq!(mixed_norm_phase(product), Some(2));
    }

    #[test]
    fn mixed_phase_adds_on_a_gain_that_is_not_a_separate_pair() {
        // Multiply by 1 + 2φρ using actual register steps. Three more
        // multiplications undo it modulo eight, including on mixed inputs.
        for parity in 1..64 {
            let start = SixRegister(core::array::from_fn(|i| {
                core::array::from_fn(|j| ((parity >> (3 * i + j)) & 1) - 4)
            }));
            let initial = mixed_sum_phase(start).unwrap();
            let mut x = start;
            for n in 1..=4 {
                let moved = x.golden_step().unwrap().plastic_step().unwrap();
                for (v, w) in x.0.iter_mut().flatten().zip(moved.0.into_iter().flatten()) {
                    *v += 2 * w;
                }
                assert_eq!(mixed_sum_phase(x), Some((initial + n) & 3));
                assert_eq!(
                    mixed_sum_phase(x.undo_plastic().unwrap()),
                    Some((initial + n + 1) & 3)
                );
            }
            let reduce = |x: SixRegister| x.0.map(|row| row.map(|v| v & 7));
            assert_eq!(reduce(x), reduce(start));
        }
    }

    #[test]
    fn a_hidden_seventh_diagonal_is_visible_from_the_sixth_site() {
        let mu = [7, 2, 1];
        let one = [1, 0, 0];
        let zero = [0; 3];
        let empty = [zero, one];
        let mut pair = empty;
        for _ in 1..=5 {
            let next = plastic_path_step(pair, mu);
            let [a, b] = plastic_path_step([next[1], next[0]], mu);
            assert_eq!([b, a], pair);
            assert_ne!(next, empty);
            assert!(next[1].iter().any(|v| v & 1 != 0));
            pair = next;
        }
        let sixth = plastic_path_step(pair, mu);
        assert_eq!(sixth, [[7, 0, 0], zero]);
        let [a, b] = plastic_path_step([sixth[1], sixth[0]], mu);
        assert_eq!([b, a], pair);
        for index in 0..512 {
            let h = [0, 3, 6].map(|s| ((index >> s) & 7) as u8);
            assert_eq!(plastic_path_step(sixth, h), empty);
            let [a, b] = plastic_path_step([one, zero], h);
            assert_eq!([b, a], sixth);
            // The tip reading cannot see h, but the return one site back
            // is -h. Compare a local exchange with rebuilding both sites.
            let mut port = [[h.map(|v| v.wrapping_neg() & 7)]];
            let rebuilt = plastic_path_step(plastic_path_step(pair, [6, 2, 1]), h);
            let det = Plastic(rebuilt[1].map(i128::from));
            assert_eq!(rebuilt[1], [(h[0] + 1) & 7, h[1], h[2]]);
            let change = plastic_exchange(&mut port, 0, 0, [7, 0, 0]);
            assert_eq!(change, plastic_sum_phase(det));
        }
    }

    #[test]
    fn a_shear_is_silent_until_the_opposite_crossing_is_used() {
        let one = [1, 0, 0];
        let zero = [0; 3];
        let rho = Plastic([0, 1, 0]);
        let unit = Plastic([1, 0, 0]);
        let phase = |x| plastic_sum_phase(x).unwrap();
        for a in [zero, one] {
            let mut returns = [[one, zero], [zero, one]];
            assert_eq!(plastic_exchange(&mut returns, 0, 1, a), Some(0));
            let a = Plastic(a.map(i128::from));
            for (b, sheared) in [(rho, Some(0)), (unit, None), (Plastic([0, -1, 0]), Some(1))] {
                let mut next = returns;
                let change = plastic_exchange(&mut next, 1, 0, b.0.map(|v| v as u8));
                assert_eq!(change, if a == unit { sheared } else { Some(0) });
                // In a different basis, scale row 0 by ρ and add column
                // 0 to column 1. [[1,b],[a,1]] becomes [[ρ,ρ(1+b)],[a,1+a]].
                let main = rho.checked_mul(unit.checked_add(a).unwrap()).unwrap();
                let other = a
                    .checked_mul(unit.checked_add(b).unwrap())
                    .unwrap()
                    .checked_mul_rho()
                    .unwrap();
                let det = main.checked_sub(other).unwrap();
                assert_eq!(change.map(|p| (p + phase(rho)) & 3), plastic_sum_phase(det));
            }
        }
    }

    #[test]
    fn exchanges_follow_a_three_axis_frame_and_undo_in_reverse() {
        // Start with A = [[1,1,1],[0,1,1+b],[a,0,1]], a=b=0.
        // Read coordinates 0,2 and write coordinates 1,2. Direct expansion
        // gives det = 1+ab and this submatrix of adj(A): [[-1,b],[a,1]].
        let one = [1, 0, 0];
        let zero = [0; 3];
        let initial = [[[7, 0, 0], zero], [zero, one]];
        let mut table = initial;
        assert_eq!(plastic_exchange(&mut table, 0, 1, one), Some(0));
        let sheared = table;
        assert_eq!(plastic_exchange(&mut table, 1, 0, one), None);
        assert_eq!(table, sheared);
        let lift = |x: [u8; 3]| Plastic(x.map(i128::from));
        for k in 0..512 {
            let b = [0, 3, 6].map(|s| ((k >> s) & 7) as u8);
            let det = lift(one).checked_add(lift(b)).unwrap();
            let changed = plastic_exchange(&mut table, 1, 0, b);
            assert_eq!(changed, plastic_sum_phase(det));
            if let Some(delta) = changed {
                let adj = [[[7, 0, 0], b], [one, one]];
                for (x, y) in table.iter().flatten().zip(adj.iter().flatten()) {
                    let scaled = det.checked_mul(lift(*x)).unwrap();
                    assert_eq!(scaled.0.map(|v| (v & 7) as u8), *y);
                }
                let undo = b.map(u8::wrapping_neg);
                assert_eq!(
                    plastic_exchange(&mut table, 1, 0, undo),
                    Some((4 - delta) & 3)
                );
            }
            assert_eq!(table, sheared);
        }
        assert_eq!(plastic_exchange(&mut table, 0, 1, [7, 0, 0]), Some(0));
        assert_eq!(table, initial);
    }

    #[test]
    fn smaller_exchange_steps_require_more_bits_of_the_return() {
        // Read each weight from the same opening, not in succession.
        let mut reports = [0u64; 512];
        for shift in (0..=2).rev() {
            for (index, report) in reports.iter_mut().enumerate() {
                let x = [0, 3, 6].map(|s| ((index >> s) & 7) as u8);
                for d in 1u8..8 {
                    let c = [0, 1, 2].map(|i| ((d >> i) & 1) << shift);
                    let reply = plastic_exchange(&mut [[x]], 0, 0, c);
                    *report = (*report << 3) | u64::from(reply.unwrap_or(4));
                }
            }
            let mask = 7 >> shift;
            let mut distinct = [0u64; 512];
            let mut count = 0;
            for (i, &report) in reports.iter().enumerate() {
                let retained = i & (mask * 0o111);
                assert_eq!(report, reports[retained]);
                if i == retained {
                    distinct[count] = report;
                    count += 1;
                }
            }
            distinct[..count].sort_unstable();
            assert!(distinct[..count].windows(2).all(|w| w[0] != w[1]));
        }
    }

    #[test]
    fn plastic_sum_phase_follows_both_marks_through_a_change_of_units() {
        let mark = |i: usize| Plastic([0, 3, 6].map(|s| ((i >> s) & 7) as i128));
        let phase: [_; 512] = core::array::from_fn(|i| plastic_sum_phase(mark(i)));
        for (i, &p) in phase.iter().enumerate() {
            assert_eq!(p.is_none(), i & 0o111 == 0);
            let Some(p) = p else { continue };
            for (j, &q) in phase.iter().enumerate() {
                let Some(q) = q else { continue };
                let [a, b, c] = mark(i).checked_mul(mark(j)).unwrap().0;
                let slot = (a & 7) + 8 * (b & 7) + 64 * (c & 7);
                assert_eq!(phase[slot as usize], Some((p + q) % 4));
            }
        }

        let step = |x: Plastic, sum| {
            let next = x.checked_mul_rho().unwrap();
            if sum {
                next.checked_add(x)
            } else {
                next.checked_sub(x)
            }
            .unwrap()
        };
        let read = |x| plastic_sum_phase(x).unwrap();
        // Represent the reading by a relative step in the same ring.
        let mut x = Plastic([1, 0, 0]);
        let u = Plastic([1, 2, 2]); // ρ^7
        for count in 0..4 {
            assert_eq!(read(x), count);
            x = Plastic(x.checked_mul(u).unwrap().0.map(|v| v & 7));
        }
        assert_eq!(x, Plastic([1, 0, 0]));

        let a = Plastic([1, 1, 1]);
        let b = Plastic([-2, 1, 0]);
        let before = (read(a) + 4 - read(b)) % 4;
        for (left, right, delta) in [
            (false, false, 0),
            (true, true, 0),
            (true, false, 1),
            (false, true, 3),
        ] {
            let change = |x| Plastic([3, 0, 1]).checked_mul(x).unwrap();
            let after = read(change(step(a, left))) + 4 - read(change(step(b, right)));
            assert_eq!(after % 4, (before + delta) % 4);
        }
    }

    #[test]
    fn sum_count_on_both_rulers_with_and_without_the_intermediate_bits() {
        // Multiply by r, then add or subtract the old mark. Both laws
        // reduce r^D to 1+r. Zero sign is a plain shift for normalization.
        fn tick<const D: usize>(v: [u8; D], sign: u8) -> [u8; D] {
            let mut w = v;
            w.rotate_right(1);
            w[1] = w[1].wrapping_add(w[0]);
            core::array::from_fn(|i| w[i].wrapping_add(sign.wrapping_mul(v[i])))
        }
        fn check<const D: usize>(back: usize, project: impl Fn([u8; D]) -> u8) {
            // A full loop can be hidden inside any untimed history.
            let start = tick([1; D], 1);
            let mut end = start;
            for _ in 0..back {
                end = tick(end, 1);
            }
            for _ in 0..D {
                end = tick(end, u8::MAX);
            }
            assert_eq!(end, start);

            let mut one = [0; D];
            one[0] = 1;
            let minus = u8::MAX;
            assert_ne!(tick(one, 1), tick(one, minus));
            assert_eq!(tick(tick(one, 1), minus), tick(tick(one, minus), 1));
            let mut readings = [0; 129];
            for (count, reading) in readings.iter_mut().enumerate() {
                let (mut state, mut baseline, mut parity) = (one, one, 0);
                for i in 0..128 {
                    let tap = baseline.iter().position(|v| v & 1 != 0).unwrap();
                    state = tick(state, if i < count { 1 } else { minus });
                    baseline = tick(baseline, minus);
                    assert_eq!(state.map(|v| v & 1), baseline.map(|v| v & 1));
                    let next = ((state[tap] ^ baseline[tap]) >> 1) & 1;
                    assert_eq!(next ^ parity, u8::from(i < count));
                    parity = next;
                }
                for _ in 0..128 * back {
                    state = tick(state, 0);
                }
                *reading = project(state);
                if count == 128 {
                    assert_eq!(state, one);
                }
            }
            for (i, &x) in readings.iter().enumerate() {
                for (j, &y) in readings[..i].iter().enumerate() {
                    assert_eq!((x ^ y).trailing_zeros(), 1 + (i - j).trailing_zeros());
                }
            }
        }
        check::<2>(1, |[a, b]| a.wrapping_add(b));
        check::<3>(4, |[_, _, c]| c);
    }

    #[test]
    fn four_biased_words_match_the_direct_affine_orbit() {
        // For each two-bit offset, store the actual (lag,gain) pairs by record.
        let mut possible = [[0u64; 256]; 4];
        let mut x = [1usize, 0, 0];
        for n in 0..14 {
            let [a, b, c] = x;
            for gain in 0..4 {
                for (bias, records) in possible.iter_mut().enumerate() {
                    let code = [a, b, c, a + b]
                        .into_iter()
                        .rev()
                        .fold(0, |v, y| 4 * v + ((gain * y + bias) & 3));
                    records[code] |= 1 << (4 * n + gain);
                }
            }
            x = [b, c, (a + b) & 3];
        }
        for code in 0..256 {
            let oracle = possible.each_ref().map(|records| records[code]);
            let [a, b, c, d]: [u8; 4] = core::array::from_fn(|i| ((code >> (2 * i)) as u8) << 6);
            let bias = a.wrapping_add(b).wrapping_sub(d);
            let mut found = [0u64; 4];
            if let Some(r) = plastic_gain_phase([64, 0, 0], [a, b, c].map(|v| v.wrapping_sub(bias)))
            {
                for n in (r.lag..14).step_by(usize::from(r.period)) {
                    for g in (u16::from(r.gain)..4).step_by(usize::from(r.gain_modulus)) {
                        found[usize::from(bias >> 6)] |= 1 << (4 * n + g);
                    }
                }
            }
            assert_eq!(found, oracle);
        }
    }

    #[test]
    fn explicitly_enumerated_two_bit_solution_sets() {
        let triple = |v: usize| [(v & 3) as u8, ((v >> 2) & 3) as u8, (v >> 4) as u8];
        for s in (0..64).map(triple) {
            let mut actual = [0u64; 64];
            let mut x = s;
            for n in 0..14 {
                for g in 0..4 {
                    let [a, b, c] = x.map(|v| (v * g) & 3);
                    actual[usize::from(a + 4 * b + 16 * c)] |= 1 << (4 * n + g as usize);
                }
                let [a, b, c] = x;
                x = [b, c, (a + b) & 3];
            }
            for (index, solutions) in actual.into_iter().enumerate() {
                let read = plastic_gain_phase(s.map(|x| x << 6), triple(index).map(|x| x << 6));
                let mut found = 0;
                if let Some(r) = read {
                    for n in 0..14u16 {
                        for g in 0..4u16 {
                            if n % r.period == r.lag && g % r.gain_modulus == u16::from(r.gain) {
                                found |= 1 << (4 * n + g);
                            }
                        }
                    }
                }
                assert_eq!(found, solutions, "base={s:?}, capture={:?}", triple(index));
            }
        }
    }

    #[test]
    fn seven_fit_bits_repair_drift_invisible_to_volume_and_sum_phase() {
        // The policy sees only whether the proposed low bits fit.
        fn lift(
            mut guess: u8,
            bits: core::ops::Range<u8>,
            mut fits: impl FnMut(u8, u8) -> bool,
        ) -> u8 {
            for bit in bits {
                if !fits(guess, bit + 1) {
                    guess |= 1 << bit;
                }
            }
            guess
        }

        fn guarded(mut fits: impl FnMut(u8, u8) -> bool) -> u8 {
            let mut certified = 0;
            for (start, end) in [(0, 4), (4, 7)] {
                let guess = lift(certified, start..end, &mut fits);
                if !fits(guess, end) {
                    // The lie is spent, even if it was the check itself.
                    return lift(certified, start..7, fits);
                }
                certified = guess;
            }
            certified
        }

        let base = [3, 0, 2];
        let clean = [0, 6, 9]; // three times the next Perrin window
        let mark = |[a, b, c]: [u8; 3]| Plastic([a, c, b].map(i128::from));
        let bytes = |Plastic([a, b, c])| [a, c, b].map(|v| v as u8);
        let mut power = [1, 0, 0];
        let powers: [_; 128] = core::array::from_fn(|_| {
            let current = power;
            power = bytes(mark(power).checked_mul(Plastic([81, 0, 162])).unwrap());
            current
        });
        let adjust = |v, m: u8| bytes(mark(v).checked_mul(mark(powers[m as usize])).unwrap());
        let norm = mark(clean).norm().unwrap() as u8;
        let phase = plastic_sum_phase(mark(clean));
        let mut capture = clean;
        for m in 0..128u8 {
            assert_eq!(mark(capture).norm().unwrap() as u8, norm);
            assert_eq!(plastic_sum_phase(mark(capture)), phase);
            let fits = |guess, bits: u8| {
                let pack = |v: [u8; 3]| v.map(|x| x << (7 - bits));
                plastic_gain_phase(pack(adjust(base, guess)), pack(capture)).is_some()
            };
            assert_eq!(lift(0, 0..7, fits), m);
            assert_eq!(adjust(capture, m.wrapping_neg() & 127), clean);
            if m == 64 {
                // Without checks, one false final yes impersonates drift zero.
                assert_eq!(lift(0, 0..7, |r, k| fits(r, k) ^ (k == 7)), 0);
            }
            // Zero means honest. Only the nine honest-path calls can be
            // the first lie, including checks five and nine.
            for lie in 0..=9 {
                let mut calls = 0;
                let recovered = guarded(|r, k| {
                    calls += 1;
                    fits(r, k) ^ (calls == lie)
                });
                assert_eq!(recovered, m, "lie at {lie}");
                assert_eq!(calls, if lie == 0 { 9 } else { 12 });
            }
            // Generate E = 81(I + 2T²) directly on successive counts.
            let [a, b, c] = capture.map(u32::from);
            capture = [a + 2 * c, b + 2 * (a + b), c + 2 * (b + c)].map(|v| (81 * v) as u8);
        }
    }

    #[test]
    fn every_precision_and_byte_phase_including_wraparound() {
        let base = [3, 0, 2]; // Perrin: signed volume -23, not an integer unit.
        for k in 0..8 {
            let period = 7u16 << (7 - k);
            let gain = 193u8 << k;
            let mut x = base.map(|v: u8| v.wrapping_mul(gain));
            for n in 0..=period {
                assert_eq!(
                    plastic_gain_phase(base, x),
                    Some(GainPhase {
                        gain,
                        gain_modulus: 256,
                        lag: n % period,
                        period
                    })
                );
                x = [x[1], x[2], x[0].wrapping_add(x[1])];
            }
        }
        assert_eq!(
            plastic_gain_phase([0; 3], [0; 3]),
            Some(GainPhase {
                gain: 0,
                gain_modulus: 1,
                lag: 0,
                period: 1
            })
        );
        assert_eq!(plastic_gain_phase([0; 3], [0, 1, 0]), None);
        assert_eq!(plastic_gain_phase([2, 0, 0], [1, 0, 0]), None);
    }
}
