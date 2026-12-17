//! Voronoi cell radii for a set of sites. Clip each cell to the region:
//! keep points no farther from its site than from any other. The radius
//! is the distance from the site to the farthest point in that clipped
//! cell. Unlike [`Prepared::reach`](crate::experimental::bend::Prepared::reach),
//! this is a length, not a test displacement in local spacings.
//!
//! - [`radii`] and [`ball_radii`] use straight-line distances in the closed
//!   unit disk and **solid** unit ball. For just the largest radius use
//!   [`Radii::largest`] or [`BallRadii::largest`].
//! - [`sphere_radii`] measures chords through the unit sphere, not arcs
//!   along its surface. [`curved_radii`] also returns chords: curvature
//!   `k = 0` gives the flat disk, `k = 4` the sphere of radius `1/2`.
//! - [`cylinder_radii`] measures **along** the unrolled cylinder.
//!
//! Read one cell at a time with [`Radii`], [`BallRadii`], [`SphereRadii`]
//! or [`CurvedRadii`]. Use [`cells`](cells()) for surface outlines.
//!
//! # Numerical contract
//!
//! Distances round to floating point. Even an exact decision about which
//! neighbours, corners or rim crossings belong to a cell does not certify
//! an upper bound on its radius. The returned radii can leave gaps.
//! On the bent disk the nearest site minimizes the chord on `|x|² + k y² = 2y`.
//!
//! The disk and sphere readers take their neighbours from one finder. It
//! is exact for the addresses it is given: each side test is the sign of
//! a polynomial in them, read from rounded sums only where their error
//! bound tells the sign, and exactly otherwise. A flat site is its own
//! address. A bent disk's address is rounded from its dot, to twice a
//! float's width; a sign which that rounding could move is read from the
//! dots themselves in whole numbers, so the neighbours are the dots' own
//! at every curvature. A sphere's addresses are projected from its
//! normalized directions and rounded: there the finder is exact for the
//! addresses and not for the directions.
//!
//! - [`radii`], the flat disk, decides for the sites as given. A corner
//!   is the centre of the circle through a face of the hull, never the
//!   crossing of two rounded lines. Whether it lies in the disk and which
//!   rim crossings its edges hold are signs, bounded or exact. Each
//!   distance rounds. A cell that misses the closed disk gets zero.
//!   A single point of tangency counts. Nonfinite coordinates give `None`.
//! - [`curved_radii`] and [`rim_radii`] refuse nonfinite inputs, curvature
//!   above four and sites outside the disk by more than rounding. For an
//!   admitted site whose computed squared length exceeds one, they divide
//!   by the computed length. The rounded coordinates can still be outside.
//!   Both decide which candidates exist for the resulting sites: floats
//!   settle a sign only where rounding cannot change it, and whole numbers
//!   and their square roots settle it otherwise. Each chord rounds.
//!   [`curved_radii`] gives zero for a cell proved to miss the disk and
//!   refuses the whole reading if it loses a nonempty cell's radius.
//!   [`rim_radii`] gives an inner `None` for a cell missing the rim, and
//!   for every cell at `k = 4`. Invalid input gives outer `None` instead.
//! - [`sphere_radii`], the unit sphere, rounds throughout. It normalizes
//!   each direction, treats neighbours within `16 * f64::EPSILON` of it
//!   in unit-sphere chord length as one site, and clips each share in a
//!   rounded tangent plane or on the faces of a cube. It refuses the
//!   origin and nonfinite coordinates.
//! - [`cells`](cells()) returns rounded tangent-plane outlines; a
//!   polygonal rim is not a curved boundary. [`ball_radii`] reads the
//!   **solid** ball using spatial boxes, not this finder.
//!
//! A small absolute error can be large compared with a thin cell: on cells
//! a billionth across beside the rim, a float step **of the disk** is many
//! steps of the cell's own radius.
//!
//! Measured on six flat layouts with squeezed dots: both
//! disk readers matched 23 of 26 radii rounded from 1,500 decimal digits
//! and missed the other three by one step of the radius. On five bent
//! layouts from curvature −1 to one step short of 4, the bent reader
//! matched all six chords rounded from 1,400 digits. These checks against
//! every bisector and the rim are not error bounds. Replay:
//! `cargo test --features experimental --lib fill::tests::squeezed`.
//!
//! # Sizes on the golden disk
//!
//! A single radius for all dots must reach the farthest point of the
//! largest-radius cell. In the golden disk layouts tested, two cells
//! share that point on the rim. Giving each edge dot its own radius
//! lets the interior dots share a smaller one without moving any centre.
//! Use [`radii`] for individual cells or [`Radii::largest`] for a common
//! radius. Both round distances; neither guarantees an upper bound.

use core::cmp::Ordering;
use std::vec::Vec;

use hull::Neighbours;

pub use crate::closest::{closest_pair, crowded};

mod ball;
mod cells;
pub(super) mod curved;
mod cylinder;
mod disk;
mod hull;
mod largest;
mod sphere;
pub use ball::{BallRadii, ball_radii, ball_radius_from_chord};
pub use cells::{Cells, Corner, cells};
#[cfg(test)]
use curved::vector_radii;
pub use curved::{CurvedRadii, curved_radii, rim_radii};
pub use cylinder::cylinder_radii;
pub use sphere::{SphereRadii, sphere_radii};

/// A square about the unit disk, anticlockwise: every cell starts as it.
const SQUARE: [[f64; 2]; 4] = [[-2.0, -2.0], [2.0, -2.0], [2.0, 2.0], [-2.0, 2.0]];

/// For each point, the distance to the farthest point of its cell: the part
/// of the closed unit disk no farther from it than from any other point.
/// In exact geometry this is the least radius that covers the site's own
/// cell. A site whose cell misses the disk gets zero, and repeated sites
/// share a cell. The rounded distances are not certified upper bounds.
/// An overflowing final radius is positive infinity; a nonfinite input
/// coordinate returns `None`.
/// See the [numerical contract](crate::experimental::fill#numerical-contract).
///
/// A point within 2 of the centre on both axes is read about itself, so
/// the bisectors and rim crossings do not have to subtract a small cell
/// from a disk-sized coordinate. The chord of an owned rim crossing and
/// the reach to the opposite rim point are those of [`curved_radii`] at
/// zero. A point farther out is read about the centre. In either frame
/// an uncertain tangency is decided from the two original sites: the
/// bisector misses if `((q−p)·(q+p))² > 4|q−p|²`,
/// and equality keeps its single rim point.
///
/// A cell's corners are the centres of the circles through the point and
/// two of its neighbours that hold no other point: the lower faces of the
/// hull below. Which corners there are is the hull's exact sign, and no
/// corner is found by crossing two rounded lines. A corner's reach is its
/// circle's radius, the product of the face's three sides over twice its
/// doubled area: the value at curvature zero of the one form
/// [`curved_radii`] reads at every curvature. A thin face takes that
/// radius from its three sites in twice a float's width, and in whole
/// numbers where that does not settle it: a face can have area too small
/// for a float while its corner is an ordinary distance away. Whether
/// that corner is inside the disk and which rim crossings lie on its
/// edges are decided by bounded signs or exactly from the sites. The
/// distances themselves still round.
///
/// Measured, not proved: on pairs one to sixteen steps apart on the
/// axes at the circle and on boxed centres from 1e-2 down to the least
/// positive spacing, the tests compare with the closed form to a relative
/// tolerance of `2 * f64::EPSILON`. For crowded sites off the axes, the
/// all-site referee checks the chosen corners, rim ends and distances
/// in eight frames. Neither test gives a general error bound.
/// `cargo test --release --features experimental --lib mirrors_of_crowded_cells -- --ignored --nocapture`.
///
/// Negating an axis or exchanging the two moves every point without
/// rounding and changes no cell. A corner's parts are rounded alike in
/// every such frame, since each sum rounds a number and its negative
/// alike and no sum depends on which axis comes first. Where a reading
/// ends on the rim, its crossing is worked in the order of the axes and
/// a fresh reading in a moved frame can differ in its last digits.
/// Measured, not proved: dot 2,960 of the 4,096-dot
/// plastic disk reaches farthest at the same corner in all eight frames
/// and reads the same to the last digit in each, 1.22 units of the last
/// digit above that corner worked from every site in twice the digits.
/// Replay:
/// `cargo test --release --features experimental --lib one_cell_in_the_eight_axis_frames -- --ignored --nocapture`.
///
/// For an exterior site the exact bisector equation is
/// `2(q−p)·x = |q|²−|p|²`. Multiplying the entire equation by a binary
/// scale leaves its rim crossings unchanged, and the reader keeps a high
/// and a low part for each scaled coefficient until they are found. Its
/// corners are read as an interior site's are, from the three sites of
/// the face, however far out the sites lie. Measured: the off-axis
/// exterior wedge in
/// `a_translated_exterior_wedge_keeps_its_tip_under_reflection` and its
/// reflections reach their circumcentre within two units of the reference
/// radius's last digit. This is not a bound for all angles.
///
/// ```
/// use morph::experimental::fill::radii;
///
/// // Two dots split the disk along a diameter, and each must reach the
/// // diameter's ends.
/// let both = radii(&[[0.5, 0.0], [-0.5, 0.0]]).unwrap();
/// assert!(both.iter().all(|r| (r - 1.25_f64.sqrt()).abs() <= 1e-12));
/// // One dot alone must reach the far side of the rim.
/// assert_eq!(radii(&[[0.25, 0.0]]), Some(vec![1.25]));
/// ```
pub fn radii(points: &[[f64; 2]]) -> Option<Vec<f64>> {
    // The batch can borrow the sites throughout; only the resumable
    // iterator needs its own copy.
    let near = flat_neighbours(points)?;
    let mut cell = disk::Cell::default();
    Some(
        (0..points.len())
            .map(|at| cell.radius(points, near.fan(at), at))
            .collect(),
    )
}

fn flat_neighbours(points: &[[f64; 2]]) -> Option<Neighbours> {
    points
        .iter()
        .all(|[x, y]| x.is_finite() && y.is_finite())
        .then(|| Neighbours::flat(points))
}

/// [`radii`] read a cell at a time. Each step gives one point's place among
/// the points and its radius, in the order given, so a reader can stop
/// between cells, or keep only what it wants of them. The largest alone is
/// [`Radii::largest`].
///
/// A point's cell is cut by the points it shares an edge with on the convex
/// hull of the points lifted to `z = |x|² / 2`, where the points nearer one
/// point than another lie to one side of a plane: on average six of them,
/// however the dots gather. Exact side tests determine these neighbours
/// and the faces whose corners [`radii`] reads.
pub struct Radii {
    points: Vec<[f64; 2]>,
    near: Neighbours,
    cell: disk::Cell,
    /// How many of `points` have been read.
    done: usize,
    /// The search for the largest radius, once begun.
    search: Option<largest::Search<2>>,
}

impl Radii {
    /// The cells of `points`, none read yet; `None` for a nonfinite
    /// coordinate.
    pub fn new(points: &[[f64; 2]]) -> Option<Self> {
        let near = flat_neighbours(points)?;
        Some(Self::with_neighbours(points.to_vec(), near))
    }

    /// The unit disk dealt by [`crate::cover::golden`]: the first share
    /// is longitude, the square root of the second is radius. Return
    /// counts of the turn propose the neighbours. When the proposed
    /// triangles do not certify the lower hull of the rounded dots,
    /// the same hull search as [`Self::new`] supplies them instead.
    pub fn golden(count: usize) -> Self {
        let points: Vec<_> = (0..count)
            .map(|i| {
                let [turn, area] = crate::cover::golden(i as u64, count as u64);
                let (s, c) = (core::f64::consts::TAU * turn).sin_cos();
                let r = area.sqrt();
                [r * c, r * s]
            })
            .collect();
        Self::from_return_counts(points)
    }

    /// Read the supplied sites in deal order, trying the neighbour gaps of
    /// the golden turn. No site is regenerated: turns and rounding of the
    /// caller's disk are included in the certificate. Like [`Self::new`],
    /// returns `None` for a nonfinite coordinate.
    ///
    /// A wrong guess can cost a proposed fan per site before paying for
    /// the usual hull search. Use [`Self::new`] for an unknown layout.
    pub fn from_golden_sites(points: Vec<[f64; 2]>) -> Option<Self> {
        if points.iter().flatten().any(|c| !c.is_finite()) {
            return None;
        }
        Some(Self::from_return_counts(points))
    }

    fn from_return_counts(points: Vec<[f64; 2]>) -> Self {
        let near = Neighbours::return_fans(&points).unwrap_or_else(|| Neighbours::flat(&points));
        Self::with_neighbours(points, near)
    }

    fn with_neighbours(points: Vec<[f64; 2]>, near: Neighbours) -> Self {
        Self {
            points,
            near,
            cell: disk::Cell::default(),
            done: 0,
            search: None,
        }
    }

    /// The largest radius of all the cells, read from few of them: the
    /// greatest of [`radii`], bit for bit while the reading of a cell
    /// rounds within a billionth of its radius. No points give zero.
    ///
    /// It bounds the farthest any place in the disk lies from its nearest
    /// point over boxes of the disk, and reads only the cells that can hold
    /// that place. Points that share the largest radius to within the
    /// rounding are all read, and so are points that leave the hole as
    /// large all round the rim, as on a circle about the centre.
    ///
    /// `pause` is asked between cells and between runs of boxes; when it
    /// says to stop this returns `None`, and the next call goes on from
    /// there. The cells [`Iterator::next`] still has to give are untouched.
    ///
    /// ```
    /// use morph::experimental::fill::{Radii, radii};
    ///
    /// let points = [[0.5, 0.0], [-0.5, 0.0], [0.0, 0.25]];
    /// let all = radii(&points).unwrap();
    /// let largest = Radii::new(&points).unwrap().largest(|| false);
    /// assert_eq!(largest, all.into_iter().reduce(f64::max));
    /// ```
    pub fn largest(&mut self, pause: impl FnMut() -> bool) -> Option<f64> {
        let Self {
            points,
            near,
            cell,
            search,
            ..
        } = self;
        let search = search.get_or_insert_with(|| largest::Search::new(points.len()));
        search.run(points, |at| cell.radius(points, near.fan(at), at), pause)
    }
}

impl Iterator for Radii {
    /// A point's place among the points given, and its radius.
    type Item = (usize, f64);

    fn next(&mut self) -> Option<Self::Item> {
        let Self {
            points,
            near,
            cell,
            done,
            ..
        } = self;
        let at = *done;
        if at == points.len() {
            return None;
        }
        *done += 1;
        Some((at, cell.radius(points, near.fan(at), at)))
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        let left = self.points.len() - self.done;
        (left, Some(left))
    }
}

impl ExactSizeIterator for Radii {}

/// A finite binary64 magnitude is `mantissa * 2^(shift - 1074)`, including subnormals.
fn parts(x: f64) -> (u64, usize) {
    let bits = x.abs().to_bits();
    let exponent = (bits >> 52) as usize;
    let mantissa = (bits & ((1 << 52) - 1)) | (u64::from(exponent != 0) << 52);
    (mantissa, exponent.saturating_sub(1))
}

/// Signed bisector offset (|q|²-|p|²)/(2 * normal_scale), clamped outside
/// the working square. Large, nearly equal squares must cancel *before*
/// rounding: two sites can share a huge coordinate and differ only in height.
fn outer_offset<const D: usize>(
    p: [f64; D],
    q: [f64; D],
    normal_scale: f64,
    halved: bool,
) -> [f64; 2] {
    const BASE: i128 = 1 << 52;
    // All binary64 squares fit in 4196 bits in units of 2^-2148. Leave a
    // sign limb above the sum of up to three squares. Only exterior cuts use this.
    let mut digits = [0_i128; 82];
    for (point, sign) in [(q, 1), (p, -1)] {
        for value in point {
            let (m, shift) = parts(value);
            let product = i128::from(m) * i128::from(m);
            let (i, bits) = (2 * shift / 52, 2 * shift % 52);
            digits[i] += sign * ((product % BASE) << bits);
            digits[i + 1] += sign * ((product / BASE) << bits);
        }
    }
    let carry = |digits: &mut [i128; 82]| {
        for i in 0..digits.len() - 1 {
            digits[i + 1] += digits[i] >> 52;
            digits[i] &= BASE - 1;
        }
    };
    carry(&mut digits);
    let negative = digits[digits.len() - 1] < 0;
    if negative {
        digits.iter_mut().for_each(|v| *v = -*v);
        carry(&mut digits);
    }
    let Some(k) = digits.iter().rposition(|&v| v != 0) else {
        return [0.0; 2];
    };
    // Retain the leading three limbs. Even if the first holds only one
    // bit this gives 105 significant bits before division. Add the smaller
    // limbs separately so a disk-sized high part does not absorb them.
    let mut top = [digits[k] as f64, 0.];
    for i in 1..=k.min(2) {
        top = hull::sum2(
            top,
            [digits[k - i] as f64 * (BASE as f64).powi(-(i as i32)), 0.],
        );
    }
    let (m, shift) = parts(normal_scale);
    // top/m lies between 2^-53 and 2^52. Above this range the bisector
    // misses the square; below it the offset rounds to zero. Split the
    // scale so neither intermediate power can overflow or underflow.
    let power = (52 * k as i32 - 1075 - shift as i32 - i32::from(halved)).clamp(-1200, 64);
    let sign = if negative { -1. } else { 1. };
    let offset = hull::quotient2(top, [m as f64, 0.])
        .map(|v| v * 2.0_f64.powi(power / 2) * 2.0_f64.powi(power - power / 2) * sign);
    if offset[0].abs() >= 8. {
        [8. * sign, 0.]
    } else {
        offset
    }
}

/// The line midway between two points, held from the disk's centre as an
/// exterior cut holds it: a place `x` is past it by `x · (a, b) + c`,
/// positive nearer `q`. None for one point twice.
fn outer_bisector(p: [f64; 2], q: [f64; 2]) -> Option<[f64; 6]> {
    if p == q {
        return None;
    }
    let halved = (0..2).any(|i| !(q[i] - p[i]).is_finite());
    let d = [0, 1].map(|i| {
        if halved {
            hull::two_difference(0.5 * q[i], 0.5 * p[i])
        } else {
            hull::two_difference(q[i], p[i])
        }
    });
    // A common binary unit normalises the line without rounding its
    // direction a second time. Its largest component is in [1, 2).
    let bits = d[0][0].abs().max(d[1][0].abs()).to_bits();
    let exponent = bits & (0x7ff << 52);
    let scale = f64::from_bits(if exponent == 0 {
        1 << bits.ilog2()
    } else {
        exponent
    });
    let [a, b] = d.map(|pair| pair.map(|v| v / scale));
    let c = outer_offset(p, q, scale, halved);
    Some([a[0], b[0], -c[0], a[1], b[1], -c[1]])
}

/// Keep the part of the convex `polygon` no farther from `p` than from `q`:
/// one cut of a cell cut by every dot in turn, whatever their order. Two
/// points in the square cut about their middle; any other pair cuts as an
/// exterior cut does.
#[cfg(test)]
fn cut(polygon: &mut Vec<[f64; 2]>, spare: &mut Vec<[f64; 2]>, p: [f64; 2], q: [f64; 2]) {
    if p == q || polygon.is_empty() {
        return;
    }
    if p.iter().chain(&q).all(|c| c.abs() <= 2.0) {
        let d = [q[0] - p[0], q[1] - p[1]];
        let middle = [p[0] + d[0] / 2.0, p[1] + d[1] / 2.0];
        clip_half_plane(polygon, spare, None, |x| {
            (x[0] - middle[0]) * d[0] + (x[1] - middle[1]) * d[1]
        });
    } else if let Some([a, b, c, ..]) = outer_bisector(p, q) {
        clip_half_plane(polygon, spare, None, |x| x[0] * a + x[1] * b + c);
    }
}

/// A polygon's corner: a bare point, or a point
/// that also keeps what made the edge leaving it.
trait Vertex: Copy {
    /// Where the corner lies.
    fn at(self) -> [f64; 2];
    /// What made the edge that leaves this corner, if it keeps that.
    fn by(self) -> Option<usize>;
    /// The corner at `at` whose leaving edge `by` made.
    fn on(at: [f64; 2], by: Option<usize>) -> Self;
}

impl Vertex for [f64; 2] {
    fn at(self) -> [f64; 2] {
        self
    }
    fn by(self) -> Option<usize> {
        None
    }
    fn on(at: [f64; 2], _: Option<usize>) -> Self {
        at
    }
}

/// Keep the part of `polygon` where `past` is not positive. The edge the
/// cut makes is `by`'s.
#[cfg(test)]
#[inline]
fn clip_half_plane<V: Vertex>(
    polygon: &mut Vec<V>,
    spare: &mut Vec<V>,
    by: Option<usize>,
    past: impl Fn([f64; 2]) -> f64,
) {
    clip_with_crossing(polygon, spare, by, past, between);
}

/// The point a share `t` of the way along the edge from `a` to `b`.
#[cfg(test)]
fn between<V: Vertex>(a: V, b: V, t: f64) -> [f64; 2] {
    let (from, to) = (a.at(), b.at());
    [0, 1].map(|i| from[i] + t * (to[i] - from[i]))
}

/// As `clip_half_plane`, with a crossing computed from the supporting
/// lines when interpolation of distant endpoints would cancel.
#[inline]
fn clip_with_crossing<V: Vertex>(
    polygon: &mut Vec<V>,
    spare: &mut Vec<V>,
    by: Option<usize>,
    past: impl Fn([f64; 2]) -> f64,
    crossing: impl Fn(V, V, f64) -> [f64; 2],
) {
    if !polygon.iter().any(|&x| past(x.at()) > 0.0) {
        return;
    }
    spare.clear();
    let mut a = polygon[polygon.len() - 1];
    let mut fa = past(a.at());
    for &b in polygon.iter() {
        let fb = past(b.at());
        if (fa > 0.0) != (fb > 0.0) {
            let t = fa / (fa - fb);
            let at = crossing(a, b, t);
            // Leaving the kept side starts the cut's own edge; coming back
            // takes up the rest of the edge crossed.
            spare.push(V::on(at, if fb > 0.0 { by } else { a.by() }));
        }
        if fb <= 0.0 {
            spare.push(b);
        }
        (a, fa) = (b, fb);
    }
    core::mem::swap(polygon, spare);
}

/// A direction's place in one round, read without an angle: the eighth of
/// the round it lies in, then how far through that. Directions compare as
/// they turn from the first axis toward the second. No tiny angle is added
/// to pi: distant sites can subtend arcs only 1e-308 radians wide.
#[derive(Clone, Copy, PartialEq, PartialOrd)]
struct Turn(u8, f64);

impl Turn {
    /// The turn of the direction `[x, y]`; of no direction, the first.
    fn of([x, y]: [f64; 2]) -> Self {
        let (q, u, v) = match (x >= 0.0, y >= 0.0) {
            (true, true) => (0, x, y),
            (false, true) => (2, y, -x),
            (false, false) => (4, -x, -y),
            (true, false) => (6, -y, x),
        };
        if u >= v {
            Self(q, if u > 0.0 { v / u } else { 0.0 })
        } else {
            Self(q + 1, -u / v)
        }
    }

    /// The order of two turns, every pair ordered.
    fn order(self, other: Self) -> Ordering {
        self.0.cmp(&other.0).then(self.1.total_cmp(&other.1))
    }

    /// How many quarters of the round it has passed.
    fn quarters(self) -> u8 {
        self.0 / 2
    }

    /// Lists in `order` the place of each of `cuts` by the turn of its
    /// two coordinates `across`.
    fn sort<const D: usize>(order: &mut Vec<(Self, usize)>, cuts: &[[f64; D]], across: [usize; 2]) {
        order.clear();
        order.extend(
            (cuts.iter().enumerate()).map(|(at, cut)| (Self::of(across.map(|k| cut[k])), at)),
        );
        order.sort_unstable_by(|a, b| a.0.order(b.0).then_with(|| listed(&cuts[a.1], &cuts[b.1])));
    }
}

/// The order of two cuts of one turn, by their own numbers: cuts sorted by
/// turn and then by it come in one order however they were listed.
fn listed(a: &[f64], b: &[f64]) -> Ordering {
    (a.iter().zip(b))
        .map(|(a, b)| a.total_cmp(b))
        .find(|order| order.is_ne())
        .unwrap_or(Ordering::Equal)
}

/// A convex polygon cut by half planes that come in the order of their
/// turns. Its edges then lie in that order too, so the corner farthest
/// along a cut's direction is the next one round from the last cut's: a
/// cut that leaves it leaves every corner, and one that takes it takes
/// only the corners beside it. A cell of any number of edges is so cut in
/// time that grows with their number, where meeting every corner at every
/// cut grows with its square.
struct Round<V> {
    /// Each corner, anticlockwise from the one at `first`, with the side
    /// of the rectangle that leaves it while the cuts have yet to turn
    /// past that side: the upper side is 1, and so on round. Those before
    /// `first` are spent.
    corners: Vec<(V, u8)>,
    first: usize,
}

/// No side of the rectangle still to turn past.
const TURNED: u8 = u8::MAX;

impl<V> Default for Round<V> {
    fn default() -> Self {
        Self {
            corners: Vec::new(),
            first: 0,
        }
    }
}

impl<V: Vertex> Round<V> {
    /// Begins again as the upright rectangle `corners`, given
    /// anticlockwise from the lower left.
    fn start(&mut self, corners: [[f64; 2]; 4]) {
        let side = |k: usize, side: u8| (V::on(corners[k], None), side);
        self.corners.clear();
        // The right side ends the round it began: no cut turns past it.
        self.corners
            .extend([side(2, 1), side(3, 2), side(0, 3), side(1, 4)]);
        self.first = 0;
    }

    /// The corners, anticlockwise.
    fn corners(&self) -> impl DoubleEndedIterator<Item = V> + ExactSizeIterator + Clone + '_ {
        self.corners[self.first..].iter().map(|&(corner, _)| corner)
    }

    /// Keep the part where `past` is not positive: a half plane whose
    /// outward direction has the turn `turn`, no less than the last cut's.
    /// `past` weighs a corner, given after the corner before it, whose
    /// edge arrives there. The edge the cut makes is `by`'s, and
    /// `crossing` places a corner on the edge between a corner kept and
    /// one cut away, as `clip_with_crossing` has it.
    #[inline]
    fn clip(
        &mut self,
        turn: Turn,
        by: Option<usize>,
        past: impl Fn(V, V) -> f64,
        crossing: impl Fn(V, V, f64) -> [f64; 2],
    ) {
        let Self { corners, first } = self;
        // The corner farthest along the cut's direction: the first whose
        // side the cut has not turned past.
        let (far, far_side) = loop {
            let Some(&(far, side)) = corners.get(*first) else {
                return;
            };
            if side > turn.quarters() {
                break (far, side);
            }
            corners.push((far, TURNED));
            *first += 1;
        };
        // The corner before it is the last: the round closes there.
        let reach = past(corners[corners.len() - 1].0, far);
        if reach.is_nan() || reach <= 0.0 {
            return;
        }
        // The last corner cut away going on round, and the edge it leaves.
        let (mut gone, mut gone_past, mut gone_side) = (far, reach, far_side);
        let (next, next_past) = loop {
            *first += 1;
            let Some(&(next, next_side)) = corners.get(*first) else {
                return;
            };
            let next_past = past(gone, next);
            if next_past.is_nan() || next_past <= 0.0 {
                break (next, next_past);
            }
            (gone, gone_past, gone_side) = (next, next_past, next_side);
        };
        // The last corner cut away going back round.
        let (mut lost, mut lost_past) = (far, reach);
        let (kept, kept_past) = loop {
            let live = &corners[*first..];
            let Some(&(back, _)) = live.last() else {
                return;
            };
            // Before the last corner left comes the last one cut away.
            let before = live.len().checked_sub(2).map_or(gone, |at| live[at].0);
            let back_past = past(before, back);
            if back_past.is_nan() || back_past <= 0.0 {
                break (back, back_past);
            }
            (lost, lost_past) = (back, back_past);
            corners.pop();
        };
        // Leaving the kept side starts the cut's own edge; coming back
        // takes up the rest of the edge crossed.
        let leave = crossing(kept, lost, kept_past / (kept_past - lost_past));
        let back = crossing(gone, next, gone_past / (gone_past - next_past));
        corners.push((V::on(leave, by), TURNED));
        // The corner cut away first left its place before `first`.
        *first -= 1;
        corners[*first] = (V::on(back, gone.by()), gone_side);
    }
}

/// The distance from `p` to the farthest point of the anticlockwise convex
/// `polygon` that lies in the closed unit disk; zero if none does.
#[cfg(test)]
fn farthest(polygon: &[[f64; 2]], p: [f64; 2]) -> f64 {
    let square = |x: [f64; 2]| x[0] * x[0] + x[1] * x[1];
    // Keep candidate distances squared until the maximum is known, but
    // measure a distant site's distances in units that can be squared.
    let scale = p[0].abs().max(p[1].abs()).max(1.0);
    let center = p.map(|v| v / scale);
    let from = |x: [f64; 2]| {
        if scale == 1.0 {
            square([x[0] - p[0], x[1] - p[1]])
        } else {
            square([x[0] / scale - center[0], x[1] / scale - center[1]])
        }
    };
    // The rim point opposite `p` is the farthest of the whole disk. On an
    // arc of the rim without it the farthest point is an end of the arc, and
    // on a straight edge it is an end of the edge.
    let length = square(center).sqrt();
    let opposite = if length > 0.0 {
        [-center[0] / length, -center[1] / length]
    } else {
        [1.0, 0.0]
    };
    let mut best = 0.0_f64;
    disk_candidates(polygon, opposite, |x| best = best.max(from(x)));
    best.sqrt() * scale
}

// Vertices and arc endpoints of the clipped polygon, plus the opposite
// point on the unit circle if it survives.
#[cfg(test)]
#[inline]
fn disk_candidates(polygon: &[[f64; 2]], opposite: [f64; 2], mut offer: impl FnMut([f64; 2])) {
    let Some(&last) = polygon.last() else { return };
    let square = |x: [f64; 2]| x[0] * x[0] + x[1] * x[1];
    let (mut holds, mut a) = (polygon.len() > 2, last);
    let mut left_of_an_edge = false;
    for &b in polygon {
        if square(b) <= 1.0 {
            offer(b);
        }
        // Where the edge from `a` to `b` crosses the rim.
        let d = [b[0] - a[0], b[1] - a[1]];
        let (qa, qb, qc) = (square(d), a[0] * d[0] + a[1] * d[1], square(a) - 1.0);
        let root = (qb * qb - qa * qc).sqrt();
        if qa > 0.0 && root >= 0.0 {
            for t in [(-qb - root) / qa, (root - qb) / qa] {
                if (0.0..=1.0).contains(&t) {
                    offer([a[0] + t * d[0], a[1] + t * d[1]]);
                }
            }
        }
        let side = d[0] * (opposite[1] - a[1]) - d[1] * (opposite[0] - a[0]);
        holds &= side >= 0.0;
        left_of_an_edge |= side > 0.0;
        a = b;
    }
    // A cell clipped to a point or segment has no interior. Its vertices
    // and rim intersections already account for its whole extent.
    if holds && left_of_an_edge {
        offer(opposite);
    }
}

/// Recover a witness for a winning cell in a test: clip by every dot and
/// visit its vertices and arc ends, independently of the neighbour search.
#[cfg(test)]
pub(super) fn cell_witness(dots: &[[f64; 2]], owner: usize) -> [f64; 2] {
    let site = dots[owner];
    let (mut cell, mut spare) = (SQUARE.to_vec(), Vec::new());
    for &q in dots {
        cut(&mut cell, &mut spare, site, q);
    }
    let r = site[0].hypot(site[1]);
    let opposite = if r == 0.0 {
        [1., 0.]
    } else {
        site.map(|v| -v / r)
    };
    let mut best = None;
    disk_candidates(&cell, opposite, |p| {
        let d = (p[0] - site[0]).hypot(p[1] - site[1]);
        if best.is_none_or(|(previous, _)| d > previous) {
            best = Some((d, p));
        }
    });
    best.unwrap().1
}

#[cfg(test)]
mod tests;
