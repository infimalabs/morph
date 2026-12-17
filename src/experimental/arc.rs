//! Common directions on the exact turn grid, alignment and circle warps in binary64.

use core::f64::consts::PI;

/// Directions making a strictly positive dot product with every supplied mark.
/// Marks use [`crate::turn`] positions: one revolution is 2⁶⁴ ticks.
/// The answer is an open arc on the continuous circle or the empty set.
///
/// ```
/// use morph::experimental::arc::Facing;
/// let eighth = 1_u64 << 61;
/// let both = Facing::toward(7 * eighth).intersect(Facing::toward(eighth));
/// assert_eq!(both.bounds(), Some([7 * eighth, eighth])); // across zero
/// assert_eq!(both.intersect(Facing::toward(4 * eighth)).bounds(), None);
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Facing {
    start: u64,
    width: u64,
}

impl Facing {
    /// All directions less than a quarter turn from `mark`.
    pub const fn toward(mark: u64) -> Self {
        Self {
            start: mark.wrapping_sub(1 << 62),
            width: 1 << 63,
        }
    }

    /// Combine batches in the same frame, in any order. No marks are needed
    /// again. Touching endpoints do not count; an empty result stays empty.
    #[must_use]
    pub fn intersect(self, other: Self) -> Self {
        // Both widths are at most half a turn. Only the later start
        // along the shorter separation can lie inside the other arc.
        let (a, b) = if other.start.wrapping_sub(self.start) < 1 << 63 {
            (self, other)
        } else {
            (other, self)
        };
        let offset = b.start.wrapping_sub(a.start);
        let width = b.width.min(a.width.saturating_sub(offset));
        Self {
            start: if width == 0 { 0 } else { b.start },
            width,
        }
    }

    /// Excluded endpoints in increasing turn order, wrapping through zero
    /// if necessary. A one-tick span admits real directions but no grid
    /// mark. `None` means no direction at all.
    pub fn bounds(self) -> Option<[u64; 2]> {
        (self.width != 0).then(|| [self.start, self.start.wrapping_add(self.width)])
    }
}

/// The common rotation minimizing `Σ weight · |R from − to|²` for paired
/// marks, with a fixed origin. Start at zero. Keep **both** sums, not just
/// the rotation, to add later marks. Batches in the same frame add componentwise.
///
/// For a rigid turn in space, read the two coordinates perpendicular to
/// the axis in an oriented orthonormal frame. The axial cost is constant.
/// To insert a frame between two others, pair each of its marks with both
/// neighbors, weighting each leg by mass divided by elapsed time.
///
/// ```
/// use morph::experimental::arc::Alignment;
/// let mark = [1., 0.];
/// let left = Alignment::default().with_pair(mark, [1., 0.], 3.).unwrap();
/// let both = left.with_pair(mark, [0., 1.], 4.).unwrap();
/// assert_eq!(both.rotation(), Some([0.6, 0.8]));
/// ```
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Alignment {
    /// Weighted sum of dot products.
    pub dot: f64,
    /// Weighted sum of signed parallelogram areas, from then to.
    pub cross: f64,
}

impl Alignment {
    /// Add one pair. `None` for negative weight or nonfinite arithmetic.
    /// Use common units keeping products and sums in range. Near cancellation
    /// rounding can change the direction or hide a tie.
    pub fn with_pair(self, [x, y]: [f64; 2], [u, v]: [f64; 2], weight: f64) -> Option<Self> {
        let dot = self.dot + weight * (x * u + y * v);
        let cross = self.cross + weight * (x * v - y * u);
        (weight >= 0. && dot.is_finite() && cross.is_finite()).then_some(Self { dot, cross })
    }

    /// `[cos, sin]` of the minimizing rotation. Only the term
    /// `−2(dot · cos + cross · sin)` varies. A zero sum leaves every
    /// rotation tied; return `None` then or for a nonfinite sum.
    pub fn rotation(self) -> Option<[f64; 2]> {
        let scale = self.dot.abs().max(self.cross.abs());
        if scale == 0. || !self.dot.is_finite() || !self.cross.is_finite() {
            return None;
        }
        // Even the length of a finite pair can overflow or round to a subnormal.
        let (x, y) = (self.dot / scale, self.cross / scale);
        let norm = (x * x + y * y).sqrt();
        Some([x / norm, y / norm])
    }
}

// (cos πt, sin πt). Reduce about the nearest axis so exact half turns land
// on that axis and short arcs near a full turn retain their small complement.
fn half_angle(t: f64) -> (f64, f64) {
    let t = t % 2.0;
    about_axis(t, (2.0 * t).round() as i32)
}

// (cos πt, sin πt) from the quarter turn nearest t, for |t| < 2.
#[inline]
fn about_axis(t: f64, quadrant: i32) -> (f64, f64) {
    let (s, c) = ((t - 0.5 * f64::from(quadrant)) * PI).sin_cos();
    match quadrant.rem_euclid(4) {
        0 => (c, s),
        1 => (-s, c),
        2 => (-c, -s),
        _ => (s, -c),
    }
}

/// A point warp on half-angle directions: `(x : y) ↦ (h*x : v*y)`.
/// A common nonzero factor in `(h, v)` does not change the map.
/// Equal coefficients fix every turn, so only its representative changes.
/// [`Warp`] instead measures positive arc widths: a rank-one map does not
/// assign such widths, and a mirror reverses their orientation.
///
/// The ordinary strength `w` has pair `(1+w, 1-w)`. For `|w| > 1` it is
/// the warp of strength `1/w` followed by reflection `t ↦ -t`; `(1, -1)`
/// is the pure reflection. `(1, 0)` and `(0, 1)` each collapse all but one
/// half-angle direction.
///
/// Compose by multiplying corresponding entries: `(h₁*h₂, v₁*v₂)`.
/// Opposite rank-one ends compose to the zero pair, undefined everywhere.
/// On the positive-ratio branch, rapidity is `ln(h/v)/2`, so composition
/// adds rapidities.
#[derive(Clone, Copy, Debug)]
pub struct ProjectiveWarp {
    h: f64,
    v: f64,
}

impl ProjectiveWarp {
    /// Prepare a finite homogeneous pair. Only the zero pair lacks a direction.
    pub fn new(h: f64, v: f64) -> Option<Self> {
        if !h.is_finite() || !v.is_finite() || (h == 0.0 && v == 0.0) {
            return None;
        }
        // Scale small pairs up, never large pairs down: a subnormal nonzero
        // coefficient must still act on its axis beside a huge coefficient.
        let scale = h.abs().max(v.abs()).min(1.0);
        Some(Self {
            h: h / scale,
            v: v / scale,
        })
    }

    /// Image of a finite start in turns, represented in `(-0.5, 0.5]`.
    /// `None` means a nonfinite input or a direction mapped to `(0, 0)`.
    pub fn turn(self, start: f64) -> Option<f64> {
        if !start.is_finite() {
            return None;
        }
        if self.h == self.v {
            // A scalar leaves the homogeneous direction unchanged. Subtract
            // the nearest whole turn, keeping even the smallest negative turn.
            let t = start - start.round();
            return Some(if t == -0.5 { 0.5 } else { t });
        }
        let (c, s) = half_angle(start);
        let (mut x, mut y) = (self.h * c, self.v * s);
        if x.abs().max(y.abs()) < f64::MIN_POSITIVE {
            // Near an axis both products can be subnormal. Recover their
            // ratio before rounding by scaling the half-angle vector first.
            let up = 1.0 / f64::MIN_POSITIVE;
            x = self.h * (c * up);
            y = self.v * (s * up);
        }
        if x == 0.0 && y == 0.0 {
            return None;
        }
        // Choose the same projective representative for (x,y) and (-x,-y).
        let y = if x.is_sign_negative() { -y } else { y };
        let t = y.atan2(x.abs()) / PI;
        Some(if t == -0.5 { 0.5 } else { t })
    }
}

/// Fraction of a full turn occupied by an oriented arc after applying
/// `z ↦ (z + warp)/(1 + warp*z)` on the unit circle. `start` and `width`
/// are in turns in the unwarped frame; add the shared phase to `start`.
/// The caller keeps the labels, phase and base arcs, not just this reading.
///
/// Requires a finite start, `|warp| < 1` and `0 < width <= 1`. Refuses a
/// proper arc if rounding gives it zero or the entire circle. Results are
/// binary64 estimates; they are not integer grants or a bitwise inverse.
///
/// ```
/// use morph::experimental::arc::warped_fraction;
/// let left = warped_fraction(1.0/3.0, -0.25, 0.5).unwrap();
/// let right = warped_fraction(1.0/3.0, 0.25, 0.5).unwrap();
/// assert!(left < 0.3 && right > 0.7);
/// assert!((left + right - 1.0).abs() < 1e-14);
/// ```
pub fn warped_fraction(warp: f64, start: f64, width: f64) -> Option<f64> {
    Warp::new(warp, start)?.fraction(width)
}

/// A warp read from one start: all that [`warped_fraction`] derives from
/// those two, kept so that each width costs one half-angle and one
/// arctangent. Prepare it once to move many fractions.
///
/// ```
/// use morph::experimental::arc::{warped_fraction, Warp};
/// let warp = Warp::new(1.0/3.0, -0.25).unwrap();
/// assert_eq!(warp.fraction(0.5), warped_fraction(1.0/3.0, -0.25, 0.5));
/// ```
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Warp {
    still: bool,
    // The start's half-angle vector, the squeeze diag(h,v), the vector
    // squeezed, and hv.
    start: (f64, f64),
    squeeze: (f64, f64),
    squeezed: (f64, f64),
    wedge: f64,
    // The squeeze along the start when the start lies on an axis.
    along: Option<f64>,
}

impl Warp {
    /// Requires a finite start and `|warp| < 1`.
    pub fn new(warp: f64, start: f64) -> Option<Self> {
        if !(warp.abs() < 1.0 && start.is_finite()) {
            return None;
        }
        let (x, y) = half_angle(start);
        let (h, v) = (1.0 + warp, 1.0 - warp);
        let along = if y == 0.0 {
            Some(h)
        } else if x == 0.0 {
            Some(v)
        } else {
            None
        };
        Some(Self {
            still: warp == 0.0,
            start: (x, y),
            squeeze: (h, v),
            squeezed: (h * x, v * y),
            wedge: h * v,
            along,
        })
    }

    /// What [`warped_fraction`] returns for this warp and start at `width`,
    /// with the same requirement `0 < width <= 1` and the same refusals.
    #[inline]
    pub fn fraction(&self, width: f64) -> Option<f64> {
        if !(width > 0.0 && width <= 1.0) {
            return None;
        }
        if self.still || width == 1.0 {
            return Some(width);
        }
        let ((x, y), (h, v), (hx, vy)) = (self.start, self.squeeze, self.squeezed);
        // The nearest quarter turn of a width in (0, 1], with no rounding call.
        let quadrant = i32::from(width >= 0.25) + i32::from(width >= 0.75);
        let (c, s) = about_axis(width, quadrant);
        // Projectively squeeze each half-angle vector by diag(h,v). Use the
        // analytic wedge: subtracting endpoint angles can erase a narrow arc.
        let dot = match self.along {
            // On an axis one coordinate of the start is zero and the other
            // ±1, so each fused sum below is a single exact product and the
            // result is the same to the last bit.
            Some(g) => g * (g * c),
            None => hx * (h * x.mul_add(c, -y * s)) + vy * (v * y.mul_add(c, x * s)),
        };
        let fraction = (self.wedge * s).atan2(dot) / PI;
        (fraction > 0.0 && fraction < 1.0).then_some(fraction)
    }
}

/// The rapidity of a warp, `atanh warp`. Warps in a row add rapidities, so
/// a warp steps evenly when its rapidity moves at a constant rate.
///
/// ```
/// use morph::experimental::arc::{rapidity, strength};
/// let both = strength(rapidity(0.5) + rapidity(0.25));
/// assert!((both - 0.75 / 1.125).abs() < 1e-15);
/// ```
pub fn rapidity(warp: f64) -> f64 {
    warp.atanh()
}

/// The warp of a rapidity, `tanh rapidity`: the inverse of [`rapidity`].
pub fn strength(rapidity: f64) -> f64 {
    rapidity.tanh()
}

/// Estimate an oriented initial arc midpoint from two bounded share readings.
/// `step` is the known **signed** advance in turns between readings. `bins`
/// are inclusive `[low, high]` share intervals strictly inside `(0, 1)`.
/// `warp` and material `width` must match the forward [`warped_fraction`].
///
/// Returns one interval wholly inside `(-0.5, 0)` or `(0, 0.5)` turns. Refuses
/// invalid calibration, inconsistent observations, unresolved mirrors, and
/// intersections touching an axis or the half-turn seam. Zero warp, full width
/// and integral or half-integral steps cannot distinguish the mirrors.
///
/// Binary64 estimate, not an outward-rounded enclosure. Widen measurements
/// for their uncertainty and numerical error before calling; near a flat
/// response or a half-integral step even small errors can mask orientation.
pub fn midpoint_interval(
    warp: f64,
    width: f64,
    step: f64,
    bins: [[f64; 2]; 2],
) -> Option<[f64; 2]> {
    let step = step % 1.0;
    if !(0.0 < warp.abs() && warp.abs() < 1.0 && 0.0 < width && width < 1.0 && step.is_finite())
        || (2.0 * step).fract() == 0.0
    {
        return None;
    }
    let (c, s) = half_angle(width);
    let wedge = (1.0 - warp) * (1.0 + warp) * s;
    let bias = (1.0 + warp * warp) * c;
    let images = |[low, high]: [f64; 2]| {
        if !(0.0 < low && low <= high && high < 1.0) {
            return None;
        }
        let cosine = |share| {
            let (c, s) = half_angle(share);
            (wedge * c / s - bias) / (2.0 * warp)
        };
        let (a, b) = (cosine(low), cosine(high));
        if !a.is_finite() || !b.is_finite() {
            return None;
        }
        let (min, max) = (a.min(b).max(-1.0), a.max(b).min(1.0));
        if min > max {
            return None;
        }
        let lo = max.acos() / core::f64::consts::TAU;
        let hi = min.acos() / core::f64::consts::TAU;
        Some([[lo, hi], [-hi, -lo]])
    };
    let first = images(bins[0])?;
    let second = images(bins[1])?;
    let mut result = None;
    for [l, h] in first {
        for [next_l, next_h] in second {
            // Both principal bearings are in [-1/2,1/2], and |step| < 1.
            for wrap in [-1.0, 0.0, 1.0] {
                let lo = l.max(next_l - step + wrap);
                let hi = h.min(next_h - step + wrap);
                if lo <= hi {
                    if result.is_some() || lo <= 0.0 && 0.0 <= hi || lo == -0.5 || hi == 0.5 {
                        return None;
                    }
                    result = Some([lo, hi]);
                }
            }
        }
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn facing_batches_agree_with_every_view_between_and_on_eighths() {
        // Every endpoint is an eighth. Test it and the open cell after it.
        let batches: [Facing; 255] = core::array::from_fn(|i| {
            let mask = i + 1;
            (0_u64..8)
                .filter(|&i| mask & (1 << i) != 0)
                .map(|i| Facing::toward(i << 61))
                .reduce(Facing::intersect)
                .unwrap()
        });
        let batch = |mask: usize| batches[mask - 1];
        for mask in 1..256 {
            let all = batch(mask);
            for view in 0_u64..16 {
                let faces = (0..8).all(|i| {
                    let d = view.abs_diff(2 * i);
                    mask & (1 << i) == 0 || d.min(16 - d) < 4
                });
                let inside = all.bounds().is_some_and(|[a, b]| {
                    let x = view << 60;
                    x != a && x.wrapping_sub(a) < b.wrapping_sub(a)
                });
                assert_eq!(inside, faces, "mask {mask}, view {view}");
            }
            for other in 1..256 {
                assert_eq!(all.intersect(batch(other)), batch(mask | other));
            }
        }
    }

    #[test]
    fn facing_one_tick_is_not_an_antipodal_tie() {
        let q = 1_u64 << 62;
        let first = Facing::toward(0);
        let narrow = first.intersect(Facing::toward(2 * q - 1));
        assert_eq!(narrow.bounds(), Some([q - 1, q]));
        assert_eq!(first.intersect(Facing::toward(2 * q)).bounds(), None);
        assert_eq!(narrow.intersect(Facing::toward(3 * q)).bounds(), None);
        assert_eq!(narrow.intersect(Facing::toward(q)), narrow);
    }

    #[test]
    fn alignment_needs_the_strength_of_the_previous_direction() {
        let first = |w| {
            Alignment::default()
                .with_pair([1., 1.], [-0.5, 3.5], w)
                .unwrap()
        };
        let next = |a: Alignment| a.with_pair([1., 0.], [-3., -4.], 2.).unwrap().rotation();
        assert_eq!(first(1.).rotation(), first(3.).rotation());
        assert_eq!(next(first(1.)), Some([-0.6, -0.8]));
        assert_eq!(next(first(2.)), None);
        assert_eq!(next(first(3.)), Some([0.6, 0.8]));
        // Rotate the measuring axes, not the marks relative to one another.
        let turned = Alignment::default().with_pair([-1., 1.], [-3.5, -0.5], 1.);
        assert_eq!(turned, Some(first(1.)));
        // A middle mark visits the same two neighbors in reverse.
        // The price travels with the leg, not with its position in time.
        let visit = |u, v, left: f64| {
            let mark = [2., -1.];
            Alignment::default()
                .with_pair(mark, u, 1. / left)
                .unwrap()
                .with_pair(mark, v, 1. / (1. - left))
                .unwrap()
                .rotation()
        };
        let (a, b) = ([1., 1.], [0., 2.]);
        assert_eq!(visit(a, b, 0.25), visit(b, a, 0.75));
        assert_ne!(visit(a, b, 0.25), visit(b, a, 0.25));
    }

    #[test]
    fn alignment_keeps_extreme_directions_but_refuses_nonfinite_sums() {
        for scale in [f64::from_bits(1), f64::MAX] {
            let pair = Alignment {
                dot: scale,
                cross: -scale,
            };
            let [c, s] = pair.rotation().unwrap();
            assert_eq!(s, -c);
            assert!((c * c + s * s - 1.).abs() <= f64::EPSILON);
        }
        let empty = Alignment::default();
        assert_eq!(empty.with_pair([1., 0.], [0., 1.], -1.), None);
        assert_eq!(empty.with_pair([2., 0.], [f64::MAX, 0.], 1.), None);
    }

    #[test]
    fn scalar_pairs_keep_turns_exact_across_the_seam() {
        for scale in [1.0, -3.0, f64::MAX, f64::from_bits(1)] {
            let identity = ProjectiveWarp::new(scale, scale).unwrap();
            for (start, expected) in [
                (0.1, 0.1),
                (-f64::from_bits(1), -f64::from_bits(1)),
                (-0.5, 0.5),
                (1.5, 0.5),
                (1.0_f64.next_down(), -f64::EPSILON / 2.0),
                (-2.75, 0.25),
                (f64::MAX, 0.0),
            ] {
                assert_eq!(identity.turn(start), Some(expected));
            }
            assert_eq!(identity.turn(f64::INFINITY), None);
        }
    }

    #[test]
    fn projective_ends_have_one_undefined_start_each() {
        let horizontal = ProjectiveWarp::new(1.0, 0.0).unwrap();
        let vertical = ProjectiveWarp::new(0.0, -1.0).unwrap();
        for start in [-2.0, 0.0, 3.0] {
            assert_eq!(horizontal.turn(start), Some(0.0));
            assert_eq!(vertical.turn(start), None);
            assert_eq!(horizontal.turn(start + 0.5), None);
            assert_eq!(vertical.turn(start + 0.5), Some(0.5));
        }
        for start in [0.5_f64.next_down(), 0.125, -0.125] {
            assert_eq!(horizontal.turn(start), Some(0.0));
            assert_eq!(vertical.turn(start), Some(0.5));
        }
        let extreme = ProjectiveWarp::new(f64::from_bits(1), f64::MAX).unwrap();
        assert_eq!(extreme.turn(0.0), Some(0.0));
        assert_eq!(extreme.turn(f64::NAN), None);
        for (h, v) in [(0.0, -0.0), (1.0, f64::INFINITY), (f64::NAN, 1.0)] {
            assert!(ProjectiveWarp::new(h, v).is_none());
        }
    }

    #[test]
    fn projective_products_compose_on_both_sides_of_an_end() {
        let pair = |h, v| ProjectiveWarp::new(h, v).unwrap();
        let ordinary = |w| pair(1.0 + w, 1.0 - w);
        for t in [-0.375, 0.125, 0.25] {
            let reflected = pair(1.0, -1.0).turn(t).unwrap();
            assert!((reflected + t).abs() < 1e-15);
            let past = ordinary(2.0).turn(t).unwrap();
            assert!((past + ordinary(0.5).turn(t).unwrap()).abs() < 1e-15);
            assert_eq!(pair(-6.0, 2.0).turn(t), Some(past));
            let stacked = ordinary(-0.25).turn(ordinary(0.5).turn(t).unwrap());
            let product = pair(1.5 * 0.75, 0.5 * 1.25).turn(t).unwrap();
            let added = ordinary(strength(rapidity(0.5) + rapidity(-0.25))).turn(t);
            assert!((stacked.unwrap() - product).abs() < 1e-15);
            assert!((added.unwrap() - product).abs() < 1e-15);
        }
    }

    #[test]
    fn midpoint_readout_refuses_invalid_and_axis_crossing_observations() {
        let mid = 0.25;
        let bin = |m| {
            let s = warped_fraction(0.5, m - 0.25, 0.5).unwrap();
            [s - 1e-10, s + 1e-10]
        };
        let bins = [bin(mid), bin(mid + 0.125)];
        let decoded = midpoint_interval(0.5, 0.5, 0.125, bins).unwrap();
        assert!(decoded[0] < mid && mid < decoded[1]);
        for bad in [[0.0, 0.6], [0.4, 1.0], [0.6, 0.4], [f64::NAN, 0.6]] {
            for invalid in [[bad, bins[1]], [bins[0], bad]] {
                assert_eq!(midpoint_interval(0.5, 0.5, 0.125, invalid), None);
            }
        }
        for (a, f, step) in [(1.0, 0.5, 0.125), (0.5, 0.0, 0.125), (0.5, 0.5, f64::NAN)] {
            assert_eq!(midpoint_interval(a, f, step, bins), None);
        }
        for axis in [0.0, 0.5] {
            assert_eq!(
                midpoint_interval(0.5, 0.5, 0.125, [bin(axis), bin(axis + 0.125)]),
                None
            );
        }
    }

    #[test]
    fn arcs_compose_across_the_seam_and_the_full_turn_is_fixed() {
        let f = |start, width| warped_fraction(-0.7, start, width).unwrap();
        for start in [-0.875, 0.0, 0.5, 17.875] {
            assert!((f(start, 0.25) + f(start + 0.25, 0.625) - f(start, 0.875)).abs() < 1e-14);
            assert!((f(start, 0.875) + f(start + 0.875, 0.125) - 1.0).abs() < 1e-14);
            assert_eq!(f(start, 1.0), 1.0);
        }
    }

    #[test]
    fn narrow_arc_is_not_the_difference_of_rounded_endpoints() {
        let width = 2.0_f64.powi(-60);
        assert_eq!(0.5 + width, 0.5);
        let measured = warped_fraction(1.0 / 3.0, 0.5, width).unwrap();
        assert!((measured / width - 2.0).abs() < 1e-14);
    }

    #[test]
    fn refuses_singular_warps_and_empty_or_unrepresentable_shares() {
        for (a, t, f) in [
            (1.0, 0.0, 1.0),
            (-1.0, 0.0, 0.5),
            (f64::NAN, 0.0, 0.5),
            (0.0, f64::INFINITY, 0.5),
            (0.0, 0.0, 0.0),
            (0.0, 0.0, 1.1),
            (0.5, 0.0, f64::from_bits(1)),
            (0.9, 0.0, 1.0_f64.next_down()),
        ] {
            assert_eq!(warped_fraction(a, t, f), None);
        }
    }

    // `warped_fraction` as it stood before a warp could be prepared.
    fn unprepared(warp: f64, start: f64, width: f64) -> Option<f64> {
        if !(warp.abs() < 1.0 && start.is_finite() && width > 0.0 && width <= 1.0) {
            return None;
        }
        if warp == 0.0 || width == 1.0 {
            return Some(width);
        }
        let (x, y) = half_angle(start);
        let (c, s) = half_angle(width);
        let (h, v) = (1.0 + warp, 1.0 - warp);
        let dot = (h * x) * (h * x.mul_add(c, -y * s)) + (v * y) * (v * y.mul_add(c, x * s));
        let fraction = (h * v * s).atan2(dot) / PI;
        (fraction > 0.0 && fraction < 1.0).then_some(fraction)
    }

    // Widths over (0, 1], ending on the full turn.
    fn widths(count: u32) -> impl Iterator<Item = f64> {
        (1..=count).map(move |k| f64::from(k) / f64::from(count))
    }

    #[test]
    fn a_prepared_warp_moves_fractions_exactly_as_one_call_does() {
        // Starts on an axis, where a fraction takes the short path, and off.
        let starts = [-17.875, -3.0, -0.5, -0.25, 0.0, 0.1, 0.5, 1.0, 1.5, 17.0];
        for warp in [-0.9, -1.0 / 3.0, 0.0, 1e-300, 0.25, 0.99] {
            for start in starts {
                let prepared = Warp::new(warp, start).unwrap();
                let scaled = widths(4096).flat_map(|w| [w, w * 1e-9, w * 1e-300, 1.0 - w * 1e-9]);
                for width in scaled.chain([f64::from_bits(1), 2.0_f64.powi(-60)]) {
                    let moved = prepared.fraction(width).map(f64::to_bits);
                    assert_eq!(moved, warped_fraction(warp, start, width).map(f64::to_bits));
                    assert_eq!(moved, unprepared(warp, start, width).map(f64::to_bits));
                }
                for width in [0.0, -0.5, 1.1, f64::NAN] {
                    assert_eq!(prepared.fraction(width), None);
                }
            }
        }
        for (warp, start) in [(1.0, 0.0), (-1.0, 0.0), (f64::NAN, 0.0), (0.5, f64::NAN)] {
            assert_eq!(Warp::new(warp, start), None);
        }
    }

    #[test]
    fn two_warps_in_a_row_are_one_warp_of_the_summed_rapidity() {
        // A warp fixes turn 0, so it moves the point at turn t to the
        // fraction of the arc from 0 to t.
        let moved = |warp, t| warped_fraction(warp, 0.0, t).unwrap();
        for (first, second) in [(0.5, 0.25), (0.9, -0.4), (-0.3, -0.6), (0.7, -0.7)] {
            let both = strength(rapidity(first) + rapidity(second));
            for start in [0.125, 0.4, 0.75] {
                for width in [0.01, 0.2, 0.25] {
                    let between = warped_fraction(first, start, width).unwrap();
                    let twice = warped_fraction(second, moved(first, start), between).unwrap();
                    let once = Warp::new(both, start).and_then(|warp| warp.fraction(width));
                    assert!((twice - once.unwrap_or(width)).abs() < 1e-14);
                }
            }
        }
        assert!((strength(rapidity(0.6)) - 0.6).abs() < 1e-15);
    }
}
