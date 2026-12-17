//! **Can I fetch point `i` directly? What moves on append?**
//!
//! [`cover::plastic`] takes an index in constant time. [`cover::crystal`]
//! returns an iterator: `nth(7)` skips seven points to give the eighth.
//! Changing the count changes the strip it walks, so a given rank need
//! not select the same integer pair.
//!
//! With `plastic`, [point 7](Clocks) keeps both turns when the count grows
//! from 8 to 9. Its normalized rank `(i + 1/2) / count` changes from `15/16`
//! to `5/6`. The disk uses only the two turns, so the point stays put. The
//! solid ball uses the rank for enclosed volume, so the point moves inward.
//!
//! **What does the crystal walk order?** Let `t₁ > t₂ > t₃` be the roots
//! `2cos(2πm/7)` of `t³ + t² − 2t − 1`. Evaluate `k + i·t + j·t²` at each
//! root for an integer pair `(i, j)`. The first value modulo one gives
//! the turn. Subtract the unwrapped first value from the second and third
//! to get the *reach* and *climb*. The integer `k` cancels. Keep pairs
//! whose reach lies in a strip of width `√(7n)` and visit them in order
//! of increasing climb. The walk uses two fixed steps and their sum.
//!
//! **Proved for the lattice, not the ball.** The three values of a
//! nonzero element multiply to a nonzero integer. For two distinct pairs,
//! choose the integer difference in `k` to put the turn difference `u` in
//! `(−1/2, 1/2]`. With reach difference `x` and climb difference `y`,
//! `|u·(x + u)·(y + u)| ≥ 1`. Scaling these three factors by numbers
//! whose product is one preserves the bound. By the arithmetic–geometric
//! mean inequality their Euclidean norm is at least `√3`. The lattice cell
//! volume is `|(t₂ − t₁)(t₃ − t₁)(t₃ − t₂)| = 7`, so the separation is at
//! least `√3/∛7 ≈ 0.905` ideal spacings.
//!
//! **Measured in the ball.** The chart reads turn, height across the strip
//! and normalized rank, not the three polynomial values. Map them to
//! longitude, equal-area height and equal-volume radius in the unit ball.
//! At 4,181 and 131,072 points, three spacings clear of the axis and the
//! centre, the closest pair is 0.90 and 0.89 spacings respectively where
//! [`cover::plastic`] holds 0.66. The fifth percentile of nearest-neighbour
//! distance is 0.906 and 0.908 spacings, against 0.728 and 0.739 for
//! `plastic`. Over the whole ball `plastic` has the larger minimum
//! separation at both counts (see
//! `docs/research/phase/cover-readings.md`). Near the axis and the centre
//! longitude loses resolution, and some pairs fall within half a spacing.
//!
//! Among irreducible monic integer cubics with three real roots, none has
//! a larger proved floor under diagonal squeezes of the readings: [49 is
//! the least totally real cubic field discriminant](https://oeis.org/A006832),
//! and the power-basis discriminant is the field's times a squared index.
//! The heptagon attains 49. This ranks the bound, not distances in a ball.
//!
//! **What a chart keeps.** **Proved** for a linear chart of the turn, the
//! reach and the climb: two dots stay `0.905 × crossing × λ` spacings
//! apart. The crossing is the experimental `bend::crossing` of the chart's
//! three share directions: a stretch along a share costs nothing and a lean
//! of one toward another does. `λ = (√(4 + e²) − e)/2` is what
//! the turn's shear of reach and climb leaves, `e` the length a unit of
//! reach and one of climb take together over a whole turn's. In a curved
//! chart this reads the chart's derivative and holds to first order. In the
//! ball it is under 0.95 at 159 dots of 32,768, at the axis and the centre,
//! where the turn's direction is short; every crowded dot is one of them.
//! Flat layers from pole to pole hold volume as the ball does, lean, and
//! crowd thirty-five times as many.
//!
//! **Limits.** The lattice planes can appear as sheets. Changing the count
//! shifts each slot's midpoint, though rounding can hide the shift.
//! For a caller's cubic, `experimental::unified::covers` also offers a
//! sequential walk.
//!
//! **One family across degrees.** [`cover`] defines the family and lists
//! its members: [`cover::rests`] is the same form for a law with any number
//! of real rests, golden's two rests give the golden disk, mirrored, and
//! the three above give the strip of [`cover::crystal`]. [`cover_four_rests`]
//! reads `x⁴ − 4x² − x + 1` and gives four shares, for a 4-ball. The proof
//! above does not depend on the degree: `d` readings multiply to a nonzero
//! whole number, so under every squeeze two whole numbers stay
//! `√d / D^(1/2d)` ideal spacings apart, `D` the discriminant. For this law
//! that is `2/1957^(1/8) ≈ 0.775`.
//!
//! **The walk across degrees.** The dots of [`cover::rests`] are walked as
//! the strip's are. Which whole number comes next in order of climb depends
//! only on where the present one sits in the window: it is the present one
//! plus the least step that stays inside. **Proved**: for each window
//! finitely many steps serve, and listing whole numbers of small reach in
//! order of climb until their fits cover the window finds them all. In the
//! strip they are the two steps and their sum. **Measured, not proved**:
//! see `docs/proofs/turn.md` for how many steps two reaches take. No bound
//! for every size is proved. [`window_rests`] opens the same window without
//! moving an address.

use core::f64::consts::PI;
mod rests_setup;
mod turn_grid;
mod window_basis;

use crate::cover;
use std::vec::Vec;
#[cfg(test)]
use turn_grid::{HEPTAGON_LAW, law_steps};
use turn_grid::{HEPTAGON_STEPS, around, turn_share, turn_steps};

/// The whole numbers `[i, j]` of a dot.
type Pair = [i64; 2];

/// The rests of the heptagon's law `x³ + x² − 2x − 1`, greatest first:
/// `2 cos(2πm/7)` for `m` from 1 to 3, each the nearest binary64.
pub(crate) const HEPTAGON: [f64; 3] = [
    1.246_979_603_717_467,
    -0.445_041_867_912_628_8,
    -1.801_937_735_804_838_3,
];

/// The turn, reach and climb of a pair `[i, j]`, each as the two numbers
/// that multiply `i` and `j`.
pub(crate) const fn forms() -> [[f64; 2]; 3] {
    let [t1, t2, t3] = HEPTAGON;
    [
        [t1, t1 * t1],
        [t2 - t1, t2 * t2 - t1 * t1],
        [t3 - t1, t3 * t3 - t1 * t1],
    ]
}

#[cfg(test)]
fn read(form: [f64; 2], [i, j]: Pair) -> f64 {
    (i as f64).mul_add(form[0], j as f64 * form[1])
}

/// A reading on its grid, below the window's width there, as a share on
/// `[0, 1)`. Binary64 rounds a reading in the last grid units of a wide
/// window up to the width. The scale is a power of two, so its product
/// with the width is exact and the one division rounds once.
#[inline]
fn across_share(across: i128, scale: f64, width: f64) -> f64 {
    // A reading that fits 64 bits unsigned converts in one instruction. A
    // wider one keeps its top 64 bits with the last set for anything lost
    // below them: binary64 keeps 53, so the one rounding falls as it would
    // on the whole reading. Neither path converts a 128-bit number, which
    // is a library call.
    #[inline]
    fn wide(across: i128) -> f64 {
        let size = across.unsigned_abs();
        let (high, low) = ((size >> 64) as u64, size as u64);
        let near = if high == 0 {
            low as f64
        } else {
            let lead = high.leading_zeros();
            let top = high << lead | low >> 1 >> (63 - lead);
            let place = f64::from_bits(u64::from(1023 + 64 - lead) << 52);
            (top | u64::from(low << lead != 0)) as f64 * place
        };
        if across < 0 { -near } else { near }
    }
    let across = u64::try_from(across).map_or_else(|_| wide(across), |near| near as f64);
    (across / (scale * width)).min(1.0 - f64::EPSILON / 2.0)
}

/// Integer coordinates for a binary64 linear form. Include the offset in
/// the grid rather than rounding it before a half-open strip comparison.
fn grid<const N: usize>(form: [f64; N], offset: f64) -> Option<([i64; N], f64)> {
    let mut shift = 0;
    for x in form.into_iter().chain([offset]) {
        if !x.is_finite() {
            return None;
        }
        if x != 0.0 {
            let bits = x.abs().to_bits();
            let exp = ((bits >> 52) as i32).max(1);
            let mantissa = (bits & ((1 << 52) - 1)) | (u64::from(bits >> 52 != 0) << 52);
            shift = shift.max(1075 - exp - mantissa.trailing_zeros() as i32);
        }
    }
    let scale = 2.0_f64.powi(shift);
    let scaled = form.map(|x| x * scale);
    scaled
        .iter()
        .all(|x| x.abs() < (1_u64 << 62) as f64)
        .then(|| (scaled.map(|x| x as i64), scale))
}

/// Keep an exact grid when possible. Otherwise use the finest finite
/// binary scale with room for the largest coefficient and the inset.
/// Rounding costs at most half a grid unit, not half an ulp of the
/// *smaller* coefficient. Both admission and display use this grid.
fn strip_grid(form: [f64; 2], inset: f64) -> Option<(Pair, f64)> {
    grid(form, inset).or_else(|| {
        let [a, b] = form;
        let largest = a.abs().max(b.abs()).max(inset);
        if !a.is_finite() || !b.is_finite() || !inset.is_finite() {
            return None;
        }
        // Scale the leading bit to bit 61, below the signed dot-product cap.
        let exponent = (largest.to_bits() >> 52) as i32 - 1023;
        let scale = 2.0_f64.powi((61 - exponent).min(1023));
        Some((form.map(|x| (x * scale).round_ties_even() as i64), scale))
    })
}

fn dot<const N: usize>(form: [i64; N], whole: [i64; N]) -> i128 {
    let terms = form.into_iter().zip(whole);
    terms.map(|(a, i)| i128::from(a) * i128::from(i)).sum()
}

/// Change the integer basis by whole multiples only. Work in i128 while
/// reducing: a horizontal basis vector can be large even for a small strip.
fn combine(a: Pair, k: i128, b: Pair) -> Option<Pair> {
    let coord = |i: usize| {
        i64::try_from(i128::from(a[i]).checked_add(k.checked_mul(i128::from(b[i]))?)?).ok()
    };
    Some([coord(0)?, coord(1)?])
}

struct Basis {
    steps: [Pair; 2],
    first: Pair,
}

fn strip_basis(r: Pair, c: Pair, width: i128, offset: i128) -> Option<Basis> {
    // Bezout gives a step up by the smallest positive climb on this binary
    // grid. The primitive horizontal step runs along a row of equal climb.
    let (mut a, mut b) = ([c[0].signum(), 0], [0, c[1].signum()]);
    let (mut u, mut v) = (c[0].abs(), c[1].abs());
    while v != 0 {
        (a, b) = (b, combine(a, -i128::from(u / v), b)?);
        (u, v) = (v, u % v);
    }
    if u == 0 {
        return None;
    }
    let mut right = [c[1] / u, -c[0] / u];
    if dot(r, right) < 0 {
        right = right.map(|x| -x);
    }
    let span = dot(r, right);
    if span == 0 {
        return None;
    }
    let first = combine([0, 0], -(offset / span), right)?;
    // Choose the left step whose reach is in (-max(W,span), -max(W,span)+span].
    let k = (width.max(span) - 1)
        .checked_add(dot(r, a))?
        .div_euclid(span);
    let mut left = combine(a, -k, right)?;
    loop {
        let (dr, dl) = (dot(r, right), -dot(r, left));
        if dr.max(dl) < width {
            break;
        }
        if dr == 0 || dl == 0 {
            // The strip fits just one column. Only its vertical step fits.
            let vertical = if dr == 0 { right } else { left };
            return Some(Basis {
                steps: [vertical; 2],
                first,
            });
        }
        // Batch the Euclidean additions, stopping as soon as the larger
        // reach fits or changes sides in the comparison. Never cross zero.
        if dr >= dl {
            right = combine(right, (dr / dl).min((dr - width) / dl + 1), left)?;
        } else {
            left = combine(left, (dl / dr).min((dl - width) / dr + 1), right)?;
        }
    }
    Some(Basis {
        steps: [right, left],
        first,
    })
}

/// Sequential iterator from [`cover::crystal`]. Each point gives
/// `[turn, height, order]` in `[0, 1)`. Reaching rank `i` from the start
/// takes `i + 1` steps. Compare direct lookup with [`cover::plastic`].
/// The placement comparison uses the `experimental` feature.
///
/// ```
/// use morph::cover;
///
/// let before = cover::plastic(7, 8);
/// let after = cover::plastic(7, 9);
/// assert_eq!(before[..2], after[..2]);
/// assert_eq!([before[2], after[2]], [15.0 / 16.0, 5.0 / 6.0]);
///
/// let mut walk = cover::crystal(8);
/// assert_eq!(walk.nth(7).unwrap()[2], before[2]);
/// assert_eq!(walk.next(), None);
///
/// #[cfg(feature = "experimental")]
/// {
///     use morph::experimental::bend::{Chart, Form};
///     let disk = Form::of(Chart::Disk);
///     let ball = Form::of(Chart::Ball);
///     assert_eq!(disk.place(&before).unwrap(), disk.place(&after).unwrap());
///     let radius = |p: [f64; 3]| p[0].hypot(p[1]).hypot(p[2]);
///     assert!(radius(ball.place(&after).unwrap()) < radius(ball.place(&before).unwrap()));
/// }
/// ```
#[derive(Clone, Debug)]
pub struct Clocks {
    /// The steps of the turn around the `2⁶⁴` circle, one for each number
    /// of a pair.
    turn: [u64; 2],
    reach: Pair,
    scale: f64,
    offset: i128,
    bound: i128,
    steps: [Pair; 2],
    width: f64,
    pair: Pair,
    dealt: u64,
    count: u64,
}

pub(crate) fn room([_, r, c]: [[f64; 2]; 3]) -> f64 {
    (r[0] * c[1] - r[1] * c[0]).abs()
}

/// The room one whole number takes among the readings of a law with these
/// rests: the product of their differences, which is the root of the
/// law's discriminant. The law's coefficients are whole, so that
/// discriminant is a whole number. Where the rounding of the rests and of
/// the product provably leaves its square within a quarter of one whole
/// number, the room is the root of that number, rounded once.
fn rests_room<const D: usize>(rests: [f64; D]) -> f64 {
    let (mut room, mut slack) = (1.0, 0.0);
    for (a, t) in rests.iter().enumerate() {
        for s in &rests[..a] {
            let apart = (t - s).abs();
            room *= apart;
            // Each rest is within a unit in its last place of the law's;
            // the subtraction and the product each round once more.
            slack += (t.abs() + s.abs()) / apart + 2.0;
        }
    }
    let square = room * room;
    let (whole, slip) = (square.round(), square * slack * (4.0 * f64::EPSILON));
    if whole >= 1.0 && slip < 0.25 && (square - whole).abs() <= slip {
        whole.sqrt()
    } else {
        room
    }
}

/// The width of a window of `sides` equal sides that holds `count` whole
/// numbers of this room.
fn window_width(room: f64, count: u64, sides: usize) -> f64 {
    let volume = room * count.max(1) as f64;
    match sides {
        1 => volume,
        2 => volume.sqrt(),
        _ => volume.powf(1.0 / sides as f64),
    }
}

/// The strip's two steps of the turn. The crystal's forms take the
/// heptagon's. Another turn that is a rest and its square takes its own
/// law's by [`turn_steps`], and any other its binary64 numbers, each cut at
/// 64 places.
// Run once a deal. Out of line so that the strip's setup is, but for this
// call, the code it was when it took the steps from the binary64 numbers.
#[inline(never)]
fn strip_steps(forms: [[f64; 2]; 3]) -> [u64; 2] {
    let [turn, reach, climb] = forms;
    if forms == self::forms() {
        [HEPTAGON_STEPS[1], HEPTAGON_STEPS[2]]
    } else if turn[1] == turn[0] * turn[0] {
        let rests = [turn[0], turn[0] + reach[0], turn[0] + climb[0]];
        let [_, first, second] = turn_steps(rests);
        [first, second]
    } else {
        turn.map(around)
    }
}

pub(crate) fn prepare(
    forms: [[f64; 2]; 3],
    count: u64,
    window_room: Option<f64>,
) -> Option<(Clocks, Pair, f64)> {
    let [_, reach, c] = forms;
    let room = window_room.unwrap_or_else(|| room(forms));
    let width = window_width(room, count, 2);
    // Keep the offset fixed across sizes, even for a very thin unit cell.
    let inset = 0.5_f64.min(room.sqrt() / 2.0);
    let (r, scale) = strip_grid(reach, inset)?;
    let (c, depth_scale) = strip_grid(c, 0.0)?;
    let scaled = width * scale;
    if !(scaled > 0.0 && scaled < i128::MAX as f64 && width < f64::INFINITY) {
        return None;
    }
    let bound = scaled.ceil() as i128;
    let offset = (inset * scale).round_ties_even() as i128;
    let basis = strip_basis(r, c, bound, offset)?;
    let pair = if window_room.is_some() {
        basis.first
    } else {
        [0, 0]
    };
    // Invert the two forms on the enclosing rectangle. Include one
    // successor beyond the last item. Reserve headroom for pair addition.
    let rise: f64 = basis
        .steps
        .into_iter()
        .map(|s| dot(c, s) as f64 / depth_scale)
        .sum();
    let top = if window_room.is_some() {
        width + rise
    } else {
        rise * (count as f64 + 1.0)
    };
    let grid_room = dot(r, [c[1], -c[0]]).unsigned_abs() as f64 / scale / depth_scale;
    for i in 0..2 {
        let extent = (width * (c[i] as f64 / depth_scale).abs()
            + top * (r[i] as f64 / scale).abs())
            / grid_room;
        if !extent.is_finite() || extent >= (1_u64 << 61) as f64 {
            return None;
        }
    }
    Some((
        Clocks {
            turn: strip_steps(forms),
            reach: r,
            scale,
            offset,
            bound,
            steps: basis.steps,
            width,
            pair,
            dealt: 0,
            count,
        },
        c,
        depth_scale,
    ))
}

/// Open a square in the reach and climb readings rather than stopping at a
/// prescribed number of dots. Each item is `(integer address, [turn, height,
/// depth])` in increasing climb. Unlike [`cover::crystal`], increasing `size`
/// keeps every admitted address but need not yield exactly `size` items.
///
/// For width `W = sqrt(7 * size)`, admit `0 <= reach + 1/2 < W` and
/// `0 <= climb < W`. Height and depth are those numerators divided by W.
/// The comparisons are exact for this implementation's binary coefficients
/// and rounded width; the displayed shares are rounded only after admission.
/// No stored population, sort, or search per point. Zero size yields no dots.
pub fn window_three(size: u64) -> impl Iterator<Item = ([i64; 2], [f64; 3])> {
    window(forms(), size, 7.0).expect("heptagon window")
}

pub(crate) fn window(
    forms: [[f64; 2]; 3],
    size: u64,
    area: f64,
) -> Option<impl Iterator<Item = (Pair, [f64; 3])>> {
    let (mut walk, climb, scale) = prepare(forms, size, Some(area))?;
    let scaled = walk.width * scale;
    if scaled >= i128::MAX as f64 {
        return None;
    }
    let bound = scaled.ceil() as i128;
    Some(core::iter::from_fn(move || {
        let depth = dot(climb, walk.pair);
        if size == 0 || depth >= bound {
            return None;
        }
        let (pair, across) = walk.advance();
        Some((
            pair,
            [
                turn_share(walk.turn, pair),
                across_share(across, walk.scale, walk.width),
                across_share(depth, scale, walk.width),
            ],
        ))
    }))
}

impl Clocks {
    /// Range of raw climb minus the linear climb assigned to rank, in
    /// heptagon lattice units. A constant offset cancels in pair differences.
    #[cfg(all(test, feature = "experimental"))]
    pub(crate) fn heptagon_rank_error_span(mut self) -> f64 {
        let climb = forms()[2];
        let (mut lo, mut hi) = (0.0_f64, 0.0_f64);
        while self.dealt < self.count {
            let nominal = self.width * self.dealt as f64 / self.count as f64;
            let (pair, _) = self.advance();
            let error = read(climb, pair) - nominal;
            lo = lo.min(error);
            hi = hi.max(error);
        }
        hi - lo
    }

    /// The current pair, and how far across the strip it lies on the reach
    /// grid; then on to the next pair in order of climb. Any pair that climbs
    /// and fits the strip is a sum of the two steps with no step taken
    /// backward, because a difference of them reaches at least the strip's
    /// width. At most one step fits from here, since together they reach the
    /// width; where neither fits their sum does, and nothing that fits climbs
    /// less.
    fn advance(&mut self) -> (Pair, i128) {
        let [right, left] = self.steps;
        let pair = self.pair;
        // Half a unit in from the strip's edge, read from the whole numbers
        // each time so nothing drifts.
        let across = dot(self.reach, pair) + self.offset;
        let step = if across + dot(self.reach, right) < self.bound {
            right
        } else if across + dot(self.reach, left) >= 0 {
            left
        } else {
            [right[0] + left[0], right[1] + left[1]]
        };
        self.pair = [pair[0] + step[0], pair[1] + step[1]];
        self.dealt = self.dealt.saturating_add(1);
        (pair, across)
    }
}

#[cfg(all(test, feature = "experimental"))]
mod beat_replay;

// The steps cover the window by width, independently of its starting
// point. For the ball comparison both walks begin at the origin; moving
// the lower edge to zero keeps it, but can change every successor.
#[cfg(all(test, feature = "experimental"))]
impl Clocks {
    pub(crate) fn current_address(&self) -> [i64; 2] {
        self.pair
    }

    /// Keep the climb grid that `cover::crystal` discards after preparation.
    pub(crate) fn crystal_with_climb(count: u64) -> impl Iterator<Item = ([f64; 3], i128)> {
        let (mut walk, climb, _) = prepare(forms(), count, None).unwrap();
        (0..count).map(move |_| {
            let depth = dot(climb, walk.pair);
            (walk.next().unwrap(), depth)
        })
    }

    pub(crate) fn at_window_edge(mut self) -> Self {
        assert_eq!(self.pair, [0; 2]);
        self.offset = 0;
        self
    }
}

#[cfg(all(test, feature = "experimental"))]
impl Rests<3> {
    pub(crate) fn current_address(&self) -> [i64; 2] {
        [self.whole[1], self.whole[2]]
    }

    pub(crate) fn current_climb(&self) -> i128 {
        dot(self.forms[2], self.whole)
    }

    pub(crate) fn at_window_edge(mut self) -> Self {
        assert_eq!(self.whole, [0; 3]);
        self.inset[1] = 0;
        self
    }
}

impl Iterator for Clocks {
    type Item = [f64; 3];

    fn next(&mut self) -> Option<[f64; 3]> {
        if self.dealt == self.count {
            return None;
        }
        let order = crate::turn::order(self.dealt, self.count);
        let (pair, across) = self.advance();
        Some([
            turn_share(self.turn, pair),
            across_share(across, self.scale, self.width),
            order,
        ])
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        let left = usize::try_from(self.count - self.dealt).ok();
        (left.unwrap_or(usize::MAX), left)
    }
}

/// The rests `t₁ > t₂ > t₃ > t₄` of `x⁴ − 4x² − x + 1`.
fn four_rests() -> [f64; 4] {
    [2.06, 0.40, -0.69, -1.76].map(|seed: f64| {
        (0..8).fold(seed, |x, _| {
            let value = ((x * x - 4.0) * x - 1.0) * x + 1.0;
            x - value / ((4.0 * x * x - 8.0) * x - 1.0)
        })
    })
}

/// The `count` dots of a chart that reads four shares: a turn, two heights
/// and an order, by [`cover::rests`] on the four rests of `x⁴ − 4x² − x + 1`,
/// largest first. One whole number of this law takes room `√1957`, and the
/// law holds no law of two rests inside it. `None` as [`cover::rests`] is.
pub fn cover_four_rests(count: u64) -> Option<Rests<4>> {
    cover::rests(four_rests(), count)
}

/// Where the unit 4-ball puts a dot of [`cover_four_rests`] by its last two
/// shares: `[across, fourth]`, its distance from the centre over the first
/// three axes and its fourth coordinate. The polar angle ψ from the fourth
/// axis is the one below which `polar` of the 3-sphere lies,
/// `(ψ − sin ψ cos ψ)/π = polar`, and the radius `order^(1/4)` holds
/// volume. The turn and the height lay the direction over the first three
/// axes as on the ball, so laying `[turn, height, across³]` on
/// the experimental `bend::Chart::Ball` puts the dot at its first
/// three coordinates, at that chart's scale. `None` for a share off
/// `[0, 1]`; `polar` 0 and 1 land on the poles.
///
/// The cap `ψ − sin ψ cos ψ` is odd about the equator, so ψ is solved on
/// the half nearer the pole and mirrored. Near the pole the cap is
/// `(2/3)ψ³(1 − ψ²/5 + …)`, so ψ starts at `∛(3π·share/2)`; below `10⁻⁸`
/// that start is within `ψ²/15 < 10⁻¹⁷` of the root, relatively, and is
/// kept. Otherwise four Newton steps follow on the slope `2 sin²ψ`, with the
/// cap summed as its series below ψ = ½, where the difference would cancel.
/// Measured, not proved: against a bisection on the same cap run to the
/// last bit, at every dot of `cover_four_rests(32,768)`, at 10,001 even
/// shares from 0 to 1 and at every power of ten down to 10⁻³⁰⁰, both
/// coordinates are within `10⁻¹⁵` of the radius.
#[must_use]
pub fn four_ball(polar: f64, order: f64) -> Option<[f64; 2]> {
    if !((0.0..=1.0).contains(&polar) && (0.0..=1.0).contains(&order)) {
        return None;
    }
    // `1 − polar` is exact on the upper half.
    let (sin, cos) = polar_angle(polar.min(1.0 - polar)).sin_cos();
    let radius = order.sqrt().sqrt();
    let fourth = if polar > 0.5 { -cos } else { cos };
    Some([radius * sin, radius * fourth])
}

/// The angle ψ on `[0, π/2]` whose cap holds `share ≤ ½` of the 3-sphere,
/// as [`four_ball`] states.
fn polar_angle(share: f64) -> f64 {
    let start = (1.5 * PI).cbrt() * share.cbrt();
    if start < 1e-8 {
        return start;
    }
    let target = PI * share;
    (0..4).fold(start, |psi, _| {
        psi - (cap(psi) - target) / (2.0 * psi.sin().powi(2))
    })
}

/// `ψ − sin ψ cos ψ`, which is `(x − sin x)/2` at `x = 2ψ`. Below ψ = ½ it
/// is summed as `x³/3!·(1 − x²/(4·5)·(1 − x²/(6·7)·(…)))` through `x¹⁹`,
/// whose next term is under `10⁻¹⁸` of the sum.
fn cap(psi: f64) -> f64 {
    if psi > 0.5 {
        return psi - psi.sin() * psi.cos();
    }
    let x = 2.0 * psi;
    let y = x * x;
    let nested = (2..=9_u32).rev().fold(1.0, |nested, k| {
        1.0 - y * nested / f64::from(2 * k * (2 * k + 1))
    });
    x * y * nested / 12.0
}

/// Walk a quartic's four distinct real roots as two turns, one reach and
/// the midpoint of the order slot. The turns are the intercept and slope
/// (modulo one) of the line through the first two readings. The last two
/// readings minus that line give the strip's reach and climb.
///
/// The law is explicit: changing the roots or their order changes the
/// cover. Returns `None` for coincident roots or unrepresentable forms,
/// strip or addresses. No allocation per dot.
pub fn cover_two_turns(
    [a, b, c, d]: [f64; 4],
    count: u64,
) -> Option<impl Iterator<Item = [f64; 4]>> {
    let sum = a + b;
    let intercept = [-a * b, -a * b * sum];
    let slope = [sum, a * a + a * b + b * b];
    if a == b || !intercept.into_iter().chain(slope).all(f64::is_finite) {
        return None;
    }
    let residual = |z| {
        let factor = (z - a) * (z - b);
        [factor, factor * (sum + z)]
    };
    let (mut strip, _, _) = prepare([intercept, residual(c), residual(d)], count, None)?;
    let slope = slope.map(around);
    Some((0..count).map(move |k| {
        let (pair, across) = strip.advance();
        [
            turn_share(strip.turn, pair),
            turn_share(slope, pair),
            across_share(across, strip.scale, strip.width),
            crate::turn::order(k, count),
        ]
    }))
}

/// The whole numbers of a law with `D` real rests inside a window that
/// opens with `size`, each with its shares: the turn, each reach across the
/// window and the climb across it. `rests` are as [`cover::rests`] takes
/// them, and with `W` its window's width at `size` dots a whole number is
/// admitted when each reach lies in that window and its climb lies within
/// `W` of zero. They come in order of climb, about `size` of them. A larger
/// `size` admits every whole number a smaller one does. An address is the
/// whole number, coefficients from the constant up, its first reading
/// within half a unit of zero. `None` as [`cover::rests`] is.
pub fn window_rests<const D: usize>(
    rests: [f64; D],
    size: u64,
) -> Option<impl Iterator<Item = ([i64; D], [f64; D])>> {
    let mut walk = Rests::new(rests, size)?;
    let deep = if size == 0 { 0 } else { walk.bound[D - 1] };
    Some(core::iter::from_fn(move || {
        let (mut whole, across) = walk.advance();
        if across[D - 1] >= deep {
            return None;
        }
        let turn = walk.turn(whole);
        whole[0] = -(walk.reading(whole).round() as i64);
        let share = |r: usize| match r {
            0 => turn,
            r => across_share(across[r], walk.scale[r], walk.width),
        };
        Some((whole, core::array::from_fn(share)))
    }))
}

/// What one step adds: to the whole number, and to each reading on its
/// grid.
type Step<const D: usize> = ([i64; D], [i128; D]);

/// The dots of [`cover::rests`], in order of climb: each a turn, `D − 2`
/// heights and an order, as shares on `[0, 1)`.
#[derive(Clone, Debug)]
pub struct Rests<const D: usize> {
    /// The turn's rest to each power, and each as a step around the `2⁶⁴`
    /// circle.
    power: [f64; D],
    turn: [u64; D],
    /// Reading `r` less the turn as whole multiples of the coefficients, on
    /// that reading's own binary grid, `scale[r]` units of it to one.
    forms: [[i64; D]; D],
    scale: [f64; D],
    /// Reach `r` lies in the window when `0 <= reach + inset[r] < bound[r]`
    /// on its grid; `bound[D − 1]` is the same width on the climb's.
    inset: [i128; D],
    bound: [i128; D],
    width: f64,
    /// The steps, least climb first.
    steps: Vec<Step<D>>,
    #[cfg(test)]
    candidates: usize,
    /// The present whole number, its constant left at zero.
    whole: [i64; D],
    dealt: u64,
    count: u64,
}

impl<const D: usize> Rests<D> {
    pub(crate) fn new(rests: [f64; D], count: u64) -> Option<Self> {
        Self::prepare::<false>(rests, count)
    }

    /// The first reading of a whole number whose constant is zero.
    fn reading(&self, whole: [i64; D]) -> f64 {
        (1..D).map(|k| self.power[k] * whole[k] as f64).sum()
    }

    /// The first reading of a whole number modulo one, as a share. Its
    /// first coefficient counts whole turns and drops out.
    fn turn(&self, mut whole: [i64; D]) -> f64 {
        whole[0] = 0;
        turn_share(self.turn, whole)
    }

    /// The present whole number and its readings less the turn, each on its
    /// grid and each reach measured from the window's edge; then on to the
    /// next whole number in order of climb.
    fn advance(&mut self) -> ([i64; D], [i128; D]) {
        let whole = self.whole;
        let across: [i128; D] = core::array::from_fn(|r| dot(self.forms[r], whole) + self.inset[r]);
        let fits = |(_, adds): &&Step<D>| {
            (1..D - 1).all(|r| (0..self.bound[r]).contains(&(across[r] + adds[r])))
        };
        let (step, _) = self
            .steps
            .iter()
            .find(fits)
            .expect("steps cover the window");
        for (a, s) in self.whole.iter_mut().zip(step) {
            *a += s;
        }
        self.dealt = self.dealt.saturating_add(1);
        (whole, across)
    }
}

impl<const D: usize> Iterator for Rests<D> {
    type Item = [f64; D];

    fn next(&mut self) -> Option<[f64; D]> {
        if self.dealt == self.count {
            return None;
        }
        let order = crate::turn::order(self.dealt, self.count);
        let (whole, across) = self.advance();
        let turn = self.turn(whole);
        Some(core::array::from_fn(|r| match r {
            0 => turn,
            r if r == D - 1 => order,
            r => across_share(across[r], self.scale[r], self.width),
        }))
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        let left = usize::try_from(self.count - self.dealt).ok();
        (left.unwrap_or(usize::MAX), left)
    }
}

/// No coefficient of a whole number may reach this: binary64 counts every
/// whole number below it.
const MOST: f64 = (1_u64 << 52) as f64;

/// No reading on its grid may reach this, so sums of a few stay in range.
const LIMIT: f64 = (1_u128 << 100) as f64;

/// The most cells [`Rests::new`] searches for the steps of one window.
const MOST_CELLS: f64 = (1_u64 << 24) as f64;

#[cfg(test)]
mod tests;
