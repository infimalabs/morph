//! The dots each dot's cell can meet, on a flat, bent or closed surface.
//!
//! Every dot has an address in a plane in which the circles of its surface
//! are circles: flat, the dot itself; on a disk bent to curvature `k`, the
//! dot `p` over `sqrt(1 - k |p|² / 4)`; on a sphere, its shadow on a plane
//! cast from one of the dots, which itself lies at no address and is held
//! apart as the far dot. Lifted to `z = |q|²`, addresses on one circle lie
//! in one plane, with those inside the circle below it. So three dots bound
//! a face of the convex hull of the lifts exactly when their circle holds
//! no other dot, or all of them, and two cells meet only if an edge of the
//! hull joins their dots. This is the hull of the dots on the surface
//! `|x|² + k y² = 2y`, seen from a point of that surface, a view that keeps
//! planes planes. A dot's cell is therefore cut by its hull neighbours
//! alone, however the dots gather.
//!
//! The lift is never rounded. A side test is the sign of a polynomial in
//! the addresses, and it is exact for the addresses as given: read from
//! rounded sums where their error bound tells the sign, from sums of twice
//! the width where it does not, from exact expansions where neither can,
//! and from whole numbers of any length where an expansion would need a
//! term smaller than any float. Distinct addresses are then corners of the
//! hull whatever their spacing and however far apart they lie, and
//! addresses on one circle tie exactly. A bent disk's addresses are
//! themselves rounded from its dots, so there the rounded sums also clear
//! what that rounding can move, and a sign they cannot tell is read from
//! the dots, so the hull is the dots' own at every curvature. [`BLUR`]
//! and [`SLACK`] give the bounds, including gradual underflow.
//!
//! The hull is grown from a tetrahedron one address at a time, in an order
//! that keeps each address near the last at every scale. Walking toward
//! the nearest address suffices to meet a visible face: the nearest is
//! joined to the new corner. Stop at the first visible face on that walk.

mod arithmetic;
mod neighbours;

use arithmetic::{
    Exact, Number, Slab, Two, UP, Whole, Wide, asked, in_rounds, inner, raised, root2, two_product,
    two_sum,
};
#[cfg(test)]
use arithmetic::{FIRST, circle, disk_support, held};
#[cfg(test)]
pub(super) use arithmetic::{QUESTIONS, whole_flat_turn};
pub(super) use arithmetic::{
    bounded_flat_turn, corner_signs, keeps_opposite, less2, misses_disk, product2, quotient2, sum2,
    two_difference,
};
use core::cmp::Ordering;
use std::{vec, vec::Vec};

mod dealt;
mod depth;
pub(super) mod face;
pub(super) mod rim;
pub(super) mod stationary;
pub(super) mod turn;
use depth::Depth;
#[cfg(test)]
mod split;
type Point = [f64; 3];

/// No face or dot.
const NONE: usize = usize::MAX;

/// The most a rounded sum or product strays, as a share of itself.
const ROUND: f64 = f64::EPSILON / 2.0;

/// A product below this may have lost a part of its low half: 2⁻⁹⁶⁰.
const FAINT: f64 = f64::MIN_POSITIVE * (1_u64 << 62) as f64;

// Face queries during incremental hull construction, isolated per test thread.
#[cfg(test)]
std::thread_local! {
    pub(super) static FACE_QUERIES: core::cell::Cell<u64> = const { core::cell::Cell::new(0) };
    // Exercise the readers with each dot's neighbours begun one later in their turn.
    pub(super) static LATER_START: core::cell::Cell<bool> = const { core::cell::Cell::new(false) };
}

/// For each dot, a superset of the dots whose cells meet its own, in the
/// order the hull's faces turn about the dot: anticlockwise seen from
/// outside the hull, begun anywhere. A dot with one or two neighbours has
/// no turn to keep. Dots at distinct places of one address, off a bent
/// disk, are joined after the hull is grown, and no list is then in that
/// order.
///
/// On a hull with no far dot each listed neighbour also says whether it,
/// the next round the list and the dot are the corners of a lower face:
/// three dots whose circle holds no other, turning clockwise seen from
/// above. The centres of those circles are the corners of the dot's
/// cell, decided by the hull's exact signs.
pub(super) struct Neighbours {
    /// Each dot's run of `list`; dots at one place share one.
    spans: Vec<[usize; 2]>,
    list: Vec<usize>,
    /// Beside `list`, or empty where no face has a below.
    lower: Vec<bool>,
    turned: bool,
    deep: bool,
}

/// Whether a bent layout is read from the dots' own depths and not their
/// addresses from the start: some dot's squared stretch has lost its
/// additive one.
fn deep(k: f64, points: &[[f64; 2]]) -> bool {
    let quarter = -0.25 * k;
    quarter + 1.0 == quarter
        && points.iter().any(|&[x, y]| {
            let stretch = quarter * (x * x + y * y);
            stretch + 1.0 == stretch
        })
}

/// Near the far pole only a positive squared stretch gives the dot
/// an address. Test positivity before taking the square root.
#[cold]
pub(super) fn squared_stretch(k: f64, p: [f64; 2]) -> f64 {
    asked(|room| Depth::new(k, p, room).stretch())
}

/// A rounded unit length does not distinguish the rim from a point
/// just beyond it. Asked only when no rim point or corner was found.
#[cold]
pub(super) fn outside_disk(p: [f64; 2]) -> bool {
    asked(|room| {
        let p = p.map(|x| Whole::of(x, room));
        inner(&p, &p).minus(&Whole::of(1., room)).signum() > 0.
    })
}

/// A dot's address: each coordinate the exact sum of a head and a tail too
/// small to change the head, so that no two spots of one value differ.
#[derive(Clone, Copy, PartialEq)]
struct Spot {
    at: [f64; 2],
    tail: [f64; 2],
}

impl Spot {
    /// The finite two-component address used by every bent predicate, or
    /// the homogeneous far pole. The deep hull keeps its original depths.
    fn bent(k: f64, p: [f64; 2], mu: f64) -> Option<Self> {
        let part = |v: f64| {
            let (product, error) = two_product(-0.25 * k, v);
            product2([product, error], [v, 0.0])
        };
        let square = sum2(sum2([1.0, 0.0], part(p[0])), part(p[1]));
        if square[0] <= BLUR {
            // Site::lift took this stretch from the exact depth. Zero
            // alone names the pole. A positive one here gives an infinite
            // floor (see BLUR), so the address serves only to sort.
            return (mu > 0.0).then(|| Self {
                at: [p[0] / mu, p[1] / mu],
                tail: [0.0; 2],
            });
        }
        let root = root2(square);
        // quotient2 already ends with TwoSum.
        Some(Self::normalized(
            quotient2([p[0], 0.0], root),
            quotient2([p[1], 0.0], root),
        ))
    }

    /// The address whose coordinates are the sums of `x` and of `y`.
    fn new(x: [f64; 2], y: [f64; 2]) -> Self {
        Self::normalized(two_sum(x[0], x[1]), two_sum(y[0], y[1]))
    }

    fn normalized([x, low]: Two, [y, lower]: Two) -> Self {
        Self {
            at: [x + 0.0, y + 0.0],
            tail: [low + 0.0, lower + 0.0],
        }
    }

    /// Left to right, then upward.
    fn order(&self, other: &Self) -> Ordering {
        (0..2).fold(Ordering::Equal, |so, x| {
            so.then(self.at[x].total_cmp(&other.at[x]))
                .then(self.tail[x].total_cmp(&other.tail[x]))
        })
    }
}

pub(super) fn address_scale(points: impl Iterator<Item = [f64; 2]>) -> f64 {
    unit(points.flatten().fold(0.0_f64, |most, v| most.max(v.abs())))
}

/// The power of two that brings `most` near one; one for zero.
fn unit(most: f64) -> f64 {
    if most > 0.0 {
        2.0_f64.powi(-(most.log2().floor() as i32).clamp(-1020, 1020))
    } else {
        1.0
    }
}

/// Sorts the dots `order` names along a curve through their box that keeps
/// near addresses near in turn: each coordinate cut to 32 bits, the bits
/// interleaved. Dots that fall in one cell of the box are sorted again in
/// their own box, so the order holds at every scale; a few, and dots with
/// one head, go by `tie`, which also brings equal addresses together.
fn in_space_order(
    spots: &[Spot],
    order: &mut [usize],
    keyed: &mut Vec<(u64, usize)>,
    tie: &impl Fn(usize, usize) -> Ordering,
) {
    let (mut low, mut high) = ([f64::INFINITY; 2], [f64::NEG_INFINITY; 2]);
    for &i in order.iter() {
        for d in 0..2 {
            low[d] = low[d].min(spots[i].at[d]);
            high[d] = high[d].max(spots[i].at[d]);
        }
    }
    if order.len() <= 8 || low == high {
        order.sort_unstable_by(|&i, &j| tie(i, j));
        return;
    }
    // A dot's share of the way across the box's longer side, counted in
    // cells, the same cells on both sides: a thin box then sorts along
    // its length, where cells as many across its width as along it would
    // order dots by the noise of their width. The width is first brought
    // near one, so that no box is too narrow to divide.
    let cells = f64::from(u32::MAX);
    let wide = (high[0] - low[0]).max(high[1] - low[1]);
    let scale = [unit(wide), cells / (wide * unit(wide))];
    keyed.clear();
    keyed.extend(order.iter().map(|&i| {
        let at = [0, 1].map(|d| {
            let cell = (spots[i].at[d] - low[d]) * scale[0] * scale[1];
            crate::experimental::spread_bits(cell as u64)
        });
        (at[0] | at[1] << 1, i)
    }));
    keyed.sort_unstable();
    let mut runs = Vec::new();
    let mut start = 0;
    for (at, &(key, i)) in keyed.iter().enumerate() {
        order[at] = i;
        if key != keyed[start].0 {
            if at - start > 1 {
                runs.push([start, at]);
            }
            start = at;
        }
    }
    if order.len() - start > 1 {
        runs.push([start, order.len()]);
    }
    for [start, end] in runs {
        in_space_order(spots, &mut order[start..end], keyed, tie);
    }
}

/// An oriented edge: its face and the corner it leaves (0, 1 or 2).
/// Crossing it gives the reverse edge, not just the neighbouring face.
#[derive(Clone, Copy, PartialEq, Eq)]
struct Edge(usize);

impl Edge {
    fn new(face: usize, corner: usize) -> Self {
        Self(face * 4 + corner)
    }

    fn face(self) -> usize {
        self.0 >> 2
    }

    fn corner(self) -> usize {
        self.0 & 3
    }
}

/// A face of the hull, its corners anticlockwise seen from outside.
#[derive(Clone, Copy)]
struct Face {
    corners: [usize; 3],
    /// The reverse of each directed edge.
    across: [Edge; 3],
    /// The corner its side tests measure from.
    base: usize,
    /// For the lifts `u` and `v` of its other corners above `base`,
    /// `u × v`, and for each of its parts the sum of its two products'
    /// sizes: the parts of every side test against the face that do not
    /// change with the dot. A face with the far dot keeps the level turn
    /// across its one edge.
    normal: Point,
    bound: Point,
    /// The last dot the face was met for while finding the faces it sees,
    /// and whether it sees it.
    met: (usize, bool),
    /// The last dot the face was searched for.
    searched: usize,
}

/// A hull being grown over `points`. The far dot, if there is one, is the
/// corner numbered after the last of them: the lifts' upward direction.
struct Hull<'a> {
    points: &'a [Spot],
    /// On a bent disk, its curvature and the dots the addresses round.
    chart: Option<(f64, &'a [[f64; 2]])>,
    /// Whether the addresses have lost the dots' depths, and no sign is
    /// read from them.
    deep: bool,
    /// Whether no sign is read from the address of the dot being placed:
    /// on a deep hull, and for a dot [`untamed`](Self::untamed).
    wild: bool,
    /// Beside each rounded address, [`SLACK`] times how far either of its
    /// coordinates may stand from the dot's own; empty where the
    /// addresses are the dots'.
    floor: &'a [f64],
    /// At least the difference of any two tails and, on rounded
    /// addresses, at least the sum of any two tame floors.
    near: f64,
    /// The largest of `floor` a tame dot may have, if any dot has more.
    tame: f64,
    distant: bool,
    /// Whether a side test must include tails or address rounding.
    tails: bool,
    faces: Vec<Face>,
    /// An edge leaving each corner.
    at: Vec<Edge>,
    first: [usize; 4],
}

/// The share of itself a bent disk's address may stand from its dot's at
/// and below zero, where `1 - k |p|² / 4` is a sum of two squares and a
/// one and each step to the address rounds by a few of `ROUND²`. Above
/// zero the squares are taken from the one, and the share is this over
/// what is left, `1 / (1 + k |A|² / 4)` for the address `A`.
///
/// Write u = ROUND, e = 2⁻¹⁰⁷⁴, M = 1 − k|p|²/4 and H for the exact
/// sum of the two stored parts of `square`. TwoSum is exact even at the
/// bottom of the range. In `part` the product residuals come from FMA;
/// only the low product and its addition to a residual cost relative
/// error, below 4u² times the term. Each sum2 costs at most 4u² times
/// the sum of its heads' magnitudes. Allow another e per inexact product,
/// including k/4 and the FMA residuals: each is multiplied at most once
/// more by a component of p (at most one). Thus
/// |H−M| ≤ 16u²(1 + |k||p|²/4) + 32e.
///
/// If H's head is at most BLUR, M is at most 97u². The ordinary factor
/// in Site::lift differs from M by less than 8u there, so that lift
/// takes the sign from the whole numbers. A positive M that small is
/// normal: k/4 is in [1/2,1], and either the larger component has size
/// one and k = 4 (then M ≤ 0), or its term leaves at least 2⁻⁵³.
/// The smaller component must then exceed 2⁻²⁷. Both components are
/// multiples of 2⁻⁷⁹, so M is a multiple of 2⁻²¹¹. The finite address
/// fits, and BLUR/M > 1/4 even after rounding. A true pole contributes
/// just the vertical row: the remaining determinant is the planar turn.
///
/// Otherwise |H−M|/H ≤ 1/2 up to roundoff. The relative error replacing
/// 1/√M by 1/√H is at most 0.84 times this ratio. In root2 the first
/// subtraction is exact (Sterbenz); the residual correction costs <6u²
/// of the root and the Newton remainder <2u². In quotient2 subtracting
/// the rounded product, its residual and the low product costs <5u² of
/// the numerator, division and using the high divisor <5u² more. Thus
/// <48u²/H above flat and <36u² otherwise. Substituting the stored address
/// for A in the floor is safe: H + k|p|²/4 = 1 + (H−M).
///
/// Gradual losses in H are already inside that slack. The root and its
/// square cannot underflow here. For a quotient with divisor d ≥ 2⁻⁵¹,
/// a lost e in the head costs at most ed in the residual, then e after
/// division; the other product and division losses cost at most 16e
/// times (1 + 1/d). This is <2⁻¹⁰¹⁸. Scaling the two parts by a power
/// of two loses at most another 2e. The total is below 2⁻⁵⁷ times
/// `FAINT * max(scale, 1)`. With the relative error using at most
/// 48/64 of its allowance, the larger allowance covers both errors.
const BLUR: f64 = 64.0 * ROUND * ROUND;

/// A difference of two addresses this many times their own rounding has
/// lost to it a sixty-fourth of what a float's rounding takes. Proved:
/// the addresses' rounding then adds under a fifteenth of one rounding
/// of the side test's sum of sizes, inside the sixteen its float tier
/// already allows. Indeed `near` covers both tails and twice the tame
/// floor. Four horizontal factors (the height counts twice) add at most
/// (1 + u/64)⁴ − 1 < u/15 of the sum of absolute monomials. A face
/// through the pole has only two factors. For the scaled heads (size
/// below four), expanding the six products gives twelve degree-four
/// terms: even 128 gradual losses of 2⁻¹⁰⁷⁴ each magnified by 16³ fit
/// inside FAINT. The same holds for the bound when `near` ≤ 1; above
/// one its nonnegative sizes cannot underflow. Wide carries the floor
/// on sums as well as differences and charges four FAINT per faint
/// product; an undecided sign goes directly to the original depths.
const SLACK: f64 = 64.0 / ROUND;

/// How many times [`BLUR`] of the largest address a tame address's own
/// rounding may be. The few past it, close to where the disk closes, are
/// judged by their depths, so that they set no floor for the rest.
const TAME: f64 = 1024.0;

impl<'a> Hull<'a> {
    /// No faces yet over `points`, which are distinct, and the far dot if
    /// `distant`.
    fn new(points: &'a [Spot], distant: bool) -> Self {
        let tail =
            (points.iter().flat_map(|p| p.tail)).fold(0.0_f64, |most, tail| most.max(tail.abs()));
        Self::with_tail_bound(points, distant, tail)
    }

    fn with_tail_bound(points: &'a [Spot], distant: bool, tail: f64) -> Self {
        Self {
            points,
            chart: None,
            deep: false,
            wild: false,
            floor: &[],
            near: 2.0 * tail,
            tame: f64::INFINITY,
            distant,
            tails: tail != 0.0,
            faces: Vec::with_capacity(2 * points.len()),
            at: vec![Edge(NONE); points.len() + 1],
            first: [NONE; 4],
        }
    }

    /// Gives `pairs` each corner's edges, both ways. A hull with faces and
    /// no far dot gives `lower` beside them whether each edge, the next
    /// about its corner and the corner close a lower face.
    fn join(mut self, pairs: &mut Vec<[usize; 2]>, lower: &mut Vec<bool>) {
        match self.begin() {
            Ok(first) => {
                self.first = first;
                self.grow(pairs, lower);
            }
            Err(line) => self.around(line, pairs),
        }
    }

    /// The lift above the tangent plane at `a`: `d = p - a`, `z = |d|²`.
    /// Subtracting `2a·d` from every height is a shear: it preserves the
    /// side of each face and fixes the vertical direction at infinity.
    /// Component error scales with twice `ROUND` in the plane and six
    /// times `ROUND` in height, relative to the returned sizes.
    #[inline(always)]
    fn rise(&self, p: usize, a: usize) -> (Point, Point) {
        let (at, base) = (&self.points[p], &self.points[a]);
        if self.tails {
            // No difference of two tails is larger than `near`, and a
            // difference of rounded addresses no larger than their own
            // rounding is taken to be that large, certain of no sign.
            let (mut d, mut size, mut high, mut most) = ([0.0; 2], [0.0; 2], 0.0, 0.0);
            for x in 0..2 {
                let (head, tail) = (at.at[x] - base.at[x], at.tail[x] - base.tail[x]);
                (d[x], size[x]) = (head + tail, head.abs() + self.near);
                high += d[x] * d[x];
                most += size[x] * size[x];
            }
            ([d[0], d[1], high], [size[0], size[1], most])
        } else {
            let d = [at.at[0] - base.at[0], at.at[1] - base.at[1]];
            let high = d[0] * d[0] + d[1] * d[1];
            ([d[0], d[1], high], [d[0].abs(), d[1].abs(), high])
        }
    }

    /// Whether the corner `i` is a dot whose address rounds by more than
    /// the floor allows.
    fn untamed(&self, i: usize) -> bool {
        self.tame < f64::INFINITY && self.floor.get(i).is_some_and(|&floor| floor > self.tame)
    }

    /// The corners turned so that the far dot, if one of them, is last.
    fn turned(&self, corners: [usize; 3]) -> [usize; 3] {
        let far = self.points.len();
        let turn = corners.iter().position(|&c| c == far).map_or(0, |i| i + 1);
        [0, 1, 2].map(|i| corners[(turn + i) % 3])
    }

    /// The sign of the side of the plane through the lifts of `corners`
    /// that the lift of `p` lies on: positive on the side from which the
    /// corners turn anticlockwise. Exact for the dots: where the addresses
    /// are rounded, a sign their rounding could change is read from the
    /// dots' own depths.
    fn side(&self, corners: [usize; 3], p: usize) -> f64 {
        let far = self.points.len();
        let [a, b, c] = self.turned(corners);
        if let Some((k, at)) = self.chart {
            return self.dots_side(k, at, [a, b, c], p);
        }
        if !self.tails && (p == far || c == far) {
            // One direction is vertical: only the planar orientation
            // survives. A sign is enough; no exact denominator is needed.
            let indices = if p == far { [a, b, c] } else { [a, p, b] };
            let sites = indices.map(|i| self.points[i].at);
            return bounded_flat_turn(sites).unwrap_or_else(|| {
                let [p, q, r] = sites;
                turn::as_given(p, q, r).0 as i8 as f64
            });
        }
        self.scaled_side([a, b, c], p)
    }

    /// [`side`](Self::side) of corners already turned, for rounded
    /// addresses of the dots `at` on the disk bent to `k`.
    #[cold]
    #[inline(never)]
    fn dots_side(&self, k: f64, at: &[[f64; 2]], [a, b, c]: [usize; 3], p: usize) -> f64 {
        let far = self.points.len();
        if !self.deep
            && let Some(sign) =
                (self.lifted::<Wide>([a, b, c], p, self.scale([a, b, c], p), ())).sign()
        {
            return sign;
        }
        asked(|room| {
            let site = |i: usize| Depth::new(k, at[i], room);
            if p == far {
                Depth::turn([a, b, c].map(site))
            } else if c == far {
                Depth::turn([a, p, b].map(site))
            } else {
                Depth::side([a, b, c, p].map(site))
            }
        })
    }

    /// [`side`](Self::side) of corners already turned, for addresses that
    /// are the dots' own.
    fn scaled_side(&self, corners: [usize; 3], p: usize) -> f64 {
        let scale = self.scale(corners, p);
        (self.lifted::<Wide>(corners, p, scale, ()).sign())
            .or_else(|| self.lifted::<Exact>(corners, p, scale, ()).sign())
            .unwrap_or_else(|| asked(|room| self.lifted::<Whole>(corners, p, scale, room).signum()))
    }

    /// A power of two on each row of [`lifted`](Self::lifted) and one on
    /// the sums the heights are taken with, which keep the sign and bring
    /// each row's largest difference and the largest sum near one, where
    /// the sums that round lose the fewest products.
    fn scale(&self, [a, b, c]: [usize; 3], p: usize) -> [f64; 4] {
        let far = self.points.len();
        let base = &self.points[a];
        let mut sums = 0.0_f64;
        let rows = [b, c, p].map(|i| {
            if i == far {
                return 1.0;
            }
            let q = &self.points[i];
            let mut most = 0.0_f64;
            for x in 0..2 {
                most = most.max((q.at[x] - base.at[x]).abs());
                most = most.max((q.tail[x] - base.tail[x]).abs());
                sums = sums.max((q.at[x] + base.at[x]).abs());
            }
            unit(most).max(1.0)
        });
        [rows[0], rows[1], rows[2], unit(sums).max(1.0)]
    }

    /// The determinant [`side`](Self::side) is the sign of, summed in `N`:
    /// for the lifts `u`, `v`, `w` of the second and third corners and of
    /// `p` above the first, `w · (u × v)`. The differences of each of the
    /// three are taken times its own one of `scale`, and the sums their
    /// heights are taken with times the fourth. The far dot stands
    /// straight up, which leaves the level turn of the other two rows.
    fn lifted<N: Number>(
        &self,
        [a, b, c]: [usize; 3],
        p: usize,
        scale: [f64; 4],
        room: N::Room,
    ) -> N {
        let far = self.points.len();
        let part = |i: usize, x: usize, to: fn(f64, f64) -> [f64; 2], scale: f64| {
            let (q, base) = (&self.points[i], &self.points[a]);
            let [head, low] = to(q.at[x], base.at[x]);
            let head = N::pair(head * scale, low * scale, room);
            if self.tails {
                let [tail, low] = to(q.tail[x], base.tail[x]);
                let sum = head.plus(&N::pair(tail * scale, low * scale, room));
                match self.floor {
                    [] => sum,
                    floor => sum.blurred((floor[i] + floor[a]) * (scale / SLACK)),
                }
            } else {
                head
            }
        };
        let level = |i: usize, by: f64| [0, 1].map(|x| part(i, x, two_difference, by));
        let row = |i: usize, by: f64| {
            let [x, y] = level(i, by);
            let high = (x.times(&part(i, 0, two_sum, scale[3])))
                .plus(&y.times(&part(i, 1, two_sum, scale[3])));
            [x, y, high]
        };
        let turn =
            |u: &[N], v: &[N], i: usize, j: usize| (u[i].times(&v[j])).minus(&u[j].times(&v[i]));
        if p == far {
            return turn(&level(b, scale[0]), &level(c, scale[1]), 0, 1);
        }
        if c == far {
            return turn(&level(p, scale[2]), &level(b, scale[0]), 0, 1);
        }
        let (u, v, w) = (row(b, scale[0]), row(c, scale[1]), row(p, scale[2]));
        (w[0].times(&turn(&u, &v, 1, 2)))
            .plus(&w[1].times(&turn(&u, &v, 2, 0)))
            .plus(&w[2].times(&turn(&u, &v, 0, 1)))
    }

    /// Four corners not in one plane, the first three anticlockwise seen
    /// from the fourth's far side. Otherwise whether the addresses lie on
    /// one line, as they do on one circle when not.
    fn begin(&self) -> Result<[usize; 4], bool> {
        let far = self.points.len();
        let a = 0;
        let most = |score: &dyn Fn(usize) -> f64| {
            (1..far).max_by(|&i, &j| score(i).abs().total_cmp(&score(j).abs()))
        };
        let b = most(&|i| {
            let (d, _) = self.rise(i, a);
            d[0].abs().max(d[1].abs())
        })
        .ok_or(true)?;
        let (u, _) = self.rise(b, a);
        let c = most(&|i| cross(u, self.rise(i, a).0)[2])
            .filter(|&c| self.side([a, b, c], far) != 0.0)
            .or_else(|| (1..far).find(|&c| self.side([a, b, c], far) != 0.0))
            .ok_or(true)?;
        let d = if self.distant {
            far
        } else {
            let normal = cross(u, self.rise(c, a).0);
            most(&|i| dot(self.rise(i, a).0, normal))
                .filter(|&d| self.side([a, b, c], d) != 0.0)
                .or_else(|| (1..far).find(|&d| self.side([a, b, c], d) != 0.0))
                .ok_or(false)?
        };
        Ok(if self.side([a, b, c], d) > 0.0 {
            [a, c, b, d]
        } else {
            [a, b, c, d]
        })
    }

    /// Addresses in one plane of the lift, whose hull is a polygon. On one
    /// line, each joins those next to it along the line, and the ends join
    /// the far dot or, without one, each other: a line is a circle through
    /// the far pole. On one circle, each joins those next to it round it.
    fn around(&self, line: bool, pairs: &mut Vec<[usize; 2]>) {
        let far = self.points.len();
        let mut order = (0..far).collect::<Vec<_>>();
        order.sort_unstable_by(|&i, &j| match self.chart {
            Some((k, at)) => {
                asked(|room| Depth::new(k, at[i], room).order(&Depth::new(k, at[j], room)))
            }
            None => self.points[i].order(&self.points[j]),
        });
        let mut join = |a: usize, b: usize| pairs.extend([[a, b], [b, a]]);
        if line {
            for pair in order.windows(2) {
                join(pair[0], pair[1]);
            }
            let ends = [order[0], order[far - 1]];
            if self.distant {
                join(far, ends[0]);
                join(far, ends[1]);
            } else {
                join(ends[0], ends[1]);
            }
            return;
        }
        // Andrew's monotone chain: the lower side left to right, then the
        // upper side back. Every address on a circle is a corner.
        let mut ring: Vec<usize> = Vec::with_capacity(far + 1);
        let add = |ring: &mut Vec<usize>, at: usize, floor: usize| {
            while ring.len() >= floor
                && self.side([ring[ring.len() - 2], ring[ring.len() - 1], at], far) <= 0.0
            {
                ring.pop();
            }
            ring.push(at);
        };
        for &at in &order {
            add(&mut ring, at, 2);
        }
        let floor = ring.len() + 1;
        for &at in order.iter().rev().skip(1) {
            add(&mut ring, at, floor);
        }
        ring.pop();
        for k in 0..ring.len() {
            join(ring[k], ring[(k + 1) % ring.len()]);
        }
    }

    /// The tetrahedron on the four first corners.
    fn start(&mut self) {
        let [a, b, c, d] = self.first;
        // Each face's edges are met by its neighbours in the opposite turn.
        for corners in [[a, b, c], [a, d, b], [b, d, c], [c, d, a]] {
            let f = self.add(corners, None);
            for (i, corner) in corners.into_iter().enumerate() {
                self.at[corner] = Edge::new(f, i);
            }
        }
        for f in 0..4 {
            for i in 0..3 {
                let (from, to) = (self.faces[f].corners[i], self.faces[f].corners[(i + 1) % 3]);
                self.faces[f].across[i] = (0..4)
                    .find_map(|g| {
                        (0..3)
                            .find(|&j| {
                                self.faces[g].corners[j] == to
                                    && self.faces[g].corners[(j + 1) % 3] == from
                            })
                            .map(|j| Edge::new(g, j))
                    })
                    .expect("tetrahedron edge");
            }
        }
    }

    fn add(&mut self, corners: [usize; 3], slot: Option<usize>) -> usize {
        let [a, b, c] = self.turned(corners);
        let (u, most) = self.rise(b, a);
        let (normal, bound) = if c == self.points.len() {
            ([u[1], -u[0], 0.0], [most[1], most[0], 0.0])
        } else {
            let (v, more) = self.rise(c, a);
            (
                cross(u, v),
                [
                    most[1] * more[2] + most[2] * more[1],
                    most[2] * more[0] + most[0] * more[2],
                    most[0] * more[1] + most[1] * more[0],
                ],
            )
        };
        // No sign is read from a face with an untamed corner.
        let bound = if corners.into_iter().any(|i| self.untamed(i)) {
            [f64::INFINITY; 3]
        } else {
            bound
        };
        let face = Face {
            corners,
            across: [Edge(NONE); 3],
            base: a,
            normal,
            bound,
            met: (NONE, false),
            searched: NONE,
        };
        if let Some(f) = slot {
            self.faces[f] = face;
            f
        } else {
            self.faces.push(face);
            self.faces.len() - 1
        }
    }

    /// Whether the dot `p` lies strictly above face `f`:
    /// [`side`](Self::side), read from the face's kept parts where the
    /// rounded sum is certain of its sign. Each part of the sum strays by at
    /// most fifteen times `ROUND` of the product of its sizes.
    #[inline(always)]
    fn sees(&self, f: usize, p: usize) -> bool {
        #[cfg(test)]
        FACE_QUERIES.set(FACE_QUERIES.get() + 1);
        let face = &self.faces[f];
        if self.wild {
            return self.side(face.corners, p) > 0.;
        }
        let (w, size) = self.rise(p, face.base);
        let sum = dot(w, face.normal);
        if sum.abs() > 16.0 * ROUND * dot(size, face.bound) + FAINT {
            sum > 0.0
        } else {
            self.side(face.corners, p) > 0.0
        }
    }

    /// The next corner along this edge and the next edge about its start.
    fn round(&self, edge: Edge) -> (usize, Edge) {
        let face = &self.faces[edge.face()];
        let i = edge.corner();
        (face.corners[(i + 1) % 3], face.across[(i + 2) % 3])
    }

    /// Whether face `f` faces down: its corners turn clockwise seen from
    /// above. The level turn of [`side`](Self::side), read from the face's
    /// kept upright part where the rounded sum is certain of its sign.
    fn lower(&self, f: usize) -> bool {
        let face = &self.faces[f];
        if self.deep {
            return self.side(face.corners, self.points.len()) < 0.;
        }
        let turn = face.normal[2];
        if certain_turn(turn, face.bound[2]) {
            turn < 0.0
        } else {
            self.side(face.corners, self.points.len()) < 0.0
        }
    }

    /// Any visible face starts the new cap. Walk toward `p`, stopping as
    /// soon as a face sees it, without first finding its nearest corner.
    /// If rounding stops the descent early, search outward from there.
    fn locate(&mut self, p: usize, from: usize, queue: &mut Vec<usize>) -> Option<usize> {
        let far = self.points.len();
        let apart = |v: usize| {
            let (q, a) = (&self.points[p], &self.points[v]);
            let d = [0, 1].map(|x| (q.at[x] - a.at[x]) + (q.tail[x] - a.tail[x]));
            d[0] * d[0] + d[1] * d[1]
        };
        let (mut v, mut least) = (from, apart(from));
        'walk: loop {
            let mut edge = self.at[v];
            loop {
                let f = edge.face();
                if self.sees(f, p) {
                    return Some(f);
                }
                let (corner, next) = self.round(edge);
                if corner != far {
                    let gap = apart(corner);
                    if gap < least {
                        (least, v) = (gap, corner);
                        continue 'walk;
                    }
                }
                edge = next;
                if edge == self.at[v] {
                    break 'walk;
                }
            }
        }
        let f = self.at[v].face();
        queue.clear();
        queue.push(f);
        self.faces[f].searched = p;
        let mut at = 0;
        while at < queue.len() {
            let g = queue[at];
            at += 1;
            if self.sees(g, p) {
                return Some(g);
            }
            for edge in self.faces[g].across {
                let h = edge.face();
                if self.faces[h].searched != p {
                    self.faces[h].searched = p;
                    queue.push(h);
                }
            }
        }
        None
    }

    /// Adds each dot in turn, then gives each corner's edges to `pairs`.
    /// With exact side tests the faces a dot sees form one cap, whose rim
    /// is a single loop of edges that passes each of its corners once.
    /// The new faces, two more than the seen, take the seen faces' places
    /// first, so the faces never outgrow the room [`Hull::new`] took.
    fn grow(mut self, pairs: &mut Vec<[usize; 2]>, lower: &mut Vec<bool>) {
        self.start();
        let far = self.points.len();
        let (mut seen, mut horizon, mut queue) = (Vec::new(), Vec::new(), Vec::new());
        let mut last = self.first[0];
        for p in in_rounds(far) {
            if self.first.contains(&p) {
                continue;
            }
            self.wild = self.deep || self.untamed(p);
            let Some(f) = self.locate(p, last, &mut queue) else {
                continue;
            };
            // The faces `p` sees form a cap; the edges round it, the horizon.
            seen.clear();
            horizon.clear();
            seen.push(f);
            self.faces[f].met = (p, true);
            let mut at = 0;
            while at < seen.len() {
                let g = seen[at];
                at += 1;
                for i in 0..3 {
                    let back = self.faces[g].across[i];
                    let h = back.face();
                    if self.faces[h].met.0 != p {
                        let visible = self.sees(h, p);
                        self.faces[h].met = (p, visible);
                        if visible {
                            seen.push(h);
                        }
                    }
                    if !self.faces[h].met.1 {
                        let corners = self.faces[g].corners;
                        horizon.push((corners[i], corners[(i + 1) % 3], back));
                    }
                }
            }
            // A cap has no interior corner: every distinct lifted site
            // stays extreme. Its triangulated rim has two more edges than
            // faces. Reuse those slots and append just two faces.
            debug_assert_eq!(horizon.len(), seen.len() + 2);
            for &(from, to, back) in &horizon {
                let new = self.add([from, to, p], seen.pop());
                self.faces[back.face()].across[back.corner()] = Edge::new(new, 0);
                self.faces[new].across[0] = back;
                self.at[from] = Edge::new(new, 0);
            }
            self.at[p] = Edge::new(self.at[horizon[0].0].face(), 2);
            for &(from, to, _) in &horizon {
                let new = self.at[from].face();
                let then = self.at[to].face();
                self.faces[new].across[1] = Edge::new(then, 2);
                self.faces[then].across[2] = Edge::new(new, 1);
            }
            last = p;
        }
        pairs.reserve_exact(3 * self.faces.len());
        let faced = !self.distant;
        if faced {
            lower.reserve_exact(3 * self.faces.len());
        }
        for (corner, &first) in self.at.iter().enumerate() {
            let mut edge = first;
            while edge.0 != NONE {
                let (next, then) = self.round(edge);
                pairs.push([corner, next]);
                if faced {
                    lower.push(self.lower(edge.face()));
                }
                edge = if then == first { Edge(NONE) } else { then };
            }
        }
    }
}

fn dot(p: Point, q: Point) -> f64 {
    p[0] * q[0] + p[1] * q[1] + p[2] * q[2]
}

fn certain_turn(turn: f64, bound: f64) -> bool {
    turn.abs() > 16.0 * ROUND * bound + FAINT
}

fn cross(p: Point, q: Point) -> Point {
    [
        p[1] * q[2] - p[2] * q[1],
        p[2] * q[0] - p[0] * q[2],
        p[0] * q[1] - p[1] * q[0],
    ]
}

#[cfg(test)]
mod tests;
