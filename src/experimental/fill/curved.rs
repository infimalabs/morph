#[cfg(test)]
mod area;
#[cfg(test)]
mod vectors;
#[cfg(test)]
pub(super) use vectors::{met_by_every_cut, vector_radii};

use super::hull::{Neighbours, face, less2, product2, rim, rim::Rim, stationary, sum2};
use std::vec::Vec;

/// Returns one radius per site, in input order, on the unit disk bent to
/// curvature `k`. Each radius measures a chord, not an arc along the surface.
/// In exact geometry it reaches the farthest point of the site's nearest-site
/// cell. The returned radii are rounded estimates, **not upper bounds**:
/// drawing them does not certify coverage. Which candidates a cell has is
/// decided for the dots as given; the subsequent chord arithmetic rounds.
/// See the shared
/// [numerical contract](crate::experimental::fill#numerical-contract).
///
/// Coincident sites share a cell. At `k = 4` the rim closes to a single
/// pole. Empty input at a valid curvature gives `Some(Vec::new())`.
/// A site just outside the disk by rounding is divided by its computed
/// length if its computed square exceeds one. Those binary coordinates
/// can still lie outside. As in [`radii`](super::radii), a site whose
/// cell misses the disk gets zero.
/// `None` means a nonfinite curvature or coordinate, `k > 4`, a site
/// outside the disk by more than rounding, or a cell whose reach was lost.
/// No partial vector is returned. Use [`CurvedRadii`] to read the prefix
/// and [`CurvedRadii::refused`] to distinguish loss from normal exhaustion.
///
/// ```
/// use morph::experimental::fill::{curved_radii, radii};
///
/// // Flat, two dots halve the disk as `radii` has it.
/// let dots = [[-0.5, 0.0], [0.5, 0.0]];
/// let (flat, disk) = (curved_radii(0.0, &dots).unwrap(), radii(&dots).unwrap());
/// assert!((flat[0] - disk[0]).abs() <= 1e-12 && (flat[1] - disk[1]).abs() <= 1e-12);
///
/// // A lone dot at the centre reaches the rim, at chord 1 in every
/// // curvature: closed, that is the sphere's opposite point.
/// for k in [-3.0, 0.0, 2.0, 4.0] {
///     let alone = curved_radii(k, &[[0.0, 0.0]]).unwrap();
///     assert!((alone[0] - 1.0).abs() <= 1e-12);
/// }
/// ```
///
/// # Geometry and numerical evidence
///
/// **Proved:** the disk of chart radius `p` encloses area `π p²` at
/// every supported curvature. Write `ρ` for distance to the axis. Along
/// the meridian `ρ dρ = (1 − k y) dy`, and
/// `(1 − k y)² + k ρ² = (1 − k y)² + k (2y − k y²) = 1`.
/// Thus `ρ ds = dy` in the metric `ds² = dρ² + k dy²` moving up the
/// profile, including past the equator (at the poles, by continuity).
/// The ring sweeps `2π ρ ds = 2π dy`; from zero to height `p²/2` its
/// integral is `π p²`. This is the chart's area, not a claim that polygonal
/// cell outlines integrate it exactly.
///
/// The disk is flat at `k = 0`, a cap of the sphere of radius `1 / sqrt(k)` above that, the
/// whole of that sphere at `k = 4`, and a piece of the hyperbolic plane
/// below zero. Distance runs along the surface. The chord between two
/// points is the length `c` for which the round patch of the surface about
/// one that just reaches the other has area `pi c²`: on a sphere that is
/// the straight line through space, and flat it is the distance itself.
///
/// One rule reads every `k`. A dot lifts to height `y = p² / 2` at distance
/// `p sqrt(1 - k p² / 4)` from the axis, on the surface
/// `|x|² + k y² = 2y`. Between two points of that surface the squared chord
/// is `|dx|² + k dy²`. So the points nearer one dot than another lie to one
/// side of a plane, a cell is the surface cut by planes, and the rim is the
/// plane `y = 1/2`. See `docs/math/identities/measures.md#measure-between-two-points-of-a-disk-at-any-curvature-by-one-chord`.
///
/// At `k = 0` these are [`radii`](super::radii) and at `k = 4` half of
/// [`sphere_radii`](super::sphere_radii) for the lifted dots: the tests
/// hold both within 1e-9 on golden dots, and hold `k = -1` and `k = 2`
/// within 0.02 of a reading that samples the surface.
///
/// A cell's neighbours are the dots whose lifts share an edge of the
/// convex hull of the lifts with its own: on average six, however the dots
/// gather. That hull is found from each dot's address
/// `p / sqrt(1 - k |p|² / 4)`, its place as seen from the far pole, where
/// the circles of the surface are circles of the plane. An address is
/// rounded, to twice a float's width. The finder reads a sign from the
/// addresses only where that rounding cannot change it and from the dots
/// themselves otherwise. The bound includes gradual underflow. Near
/// the far pole the sign of the squared stretch is taken from the dots
/// in whole numbers before a site is identified with the pole.
///
/// A reading is the largest of its candidates, each one closed form of
/// the dots that define it:
///
/// - A corner for each face the hull has about the dot. The face's three
///   dots lie on a circle whose squared radius `R²` is the product of
///   their three squared chords over sixteen times the face's squared
///   area, both in the form `|dx|² + k dy²`. The corner's squared reach
///   `c` satisfies `R² = c (1 - k c / 4)`, the chart's own law: flat,
///   `c = R²`, which is the flat reader's figure, and on the sphere the
///   circle has two centres, of which the face's side of the dot chooses
///   one. Below flat a face of no positive area lies on no circle and
///   gives no corner.
/// - The farthest point of the rim that the cell holds, as [`rim_radii`]
///   reads it.
/// - Past the hemisphere, `k > 2`, the farthest point of an edge where
///   that lies inside the edge, and the point opposite the dot where that
///   lies in the disk and in the cell.
///
/// Which root a corner takes, whether it lies within the rim and which
/// of the other candidates exist are signs. Floats settle one where its
/// figure clears its rounding, and it is taken exactly otherwise, from
/// the dots in whole numbers and their square roots. No corner is made
/// by crossing two rounded cuts, and no sign is taken at a point the
/// reader built.
///
/// Proved, and needing no reference: a cell lies inside
/// the round patch of its own radius, whose area is `π` times the radius
/// squared at every curvature, and the cells cover the disk, of area `π`.
/// For a nonempty layout the squared geometric radii therefore sum to at
/// least 1, with equality for a lone dot at the centre. A computed sum
/// below 1 is a reason to check the reading: the radii, their squares and
/// the sum are all rounded. The empty layout has no cells to cover the disk.
/// The sum of the golden dots the crate deals swings with their count, so
/// sums at one count do not rank surfaces: to first order the dots'
/// pattern returns when the count grows by `φ²` (**Swing** in
/// `docs/math/bend-motions.md#from-chords-to-cell-radii`). Measured at 17 counts from
/// 100,000 to 261,803, each `φ^(1/8)` times the last: the sum runs from
/// 1.4278 to 1.4919 at `k = -100`, 1.3647 to 1.4042 at -1, 1.3586 to
/// 1.4020 at 0 and from [`radii`](super::radii), 1.3560 to 1.4042 at 1,
/// 1.3390 to 1.4223 at 2 and 1.3347 to 1.4218 at 4, where
/// [`sphere_radii`](super::sphere_radii) gives four times as much at
/// every count, on a sphere of four times the area. Cited, as a yardstick
/// and not a floor: regular hexagons would give `2π / (3√3) = 1.2092`,
/// the least for a covering of the plane by equal circles (Kershner 1939).
/// Replay:
/// `cargo test --release --features experimental --lib dealt_dots_sum_this_far_past_the_floor -- --ignored --nocapture`.
#[must_use]
pub fn curved_radii(k: f64, points: &[[f64; 2]]) -> Option<Vec<f64>> {
    let mut cells = CurvedRadii::new(k, points)?;
    let mut found = Vec::with_capacity(points.len());
    found.extend(cells.by_ref().map(|(_, reach)| reach));
    (!cells.refused()).then_some(found)
}

#[cfg(test)]
std::thread_local! {
    pub(super) static BOUNDARIES: std::cell::RefCell<Option<Vec<rim::Boundary>>> = const {
        std::cell::RefCell::new(None)
    };
}

/// For each of `points` of the unit disk bent to curvature `k`, in the
/// order given, the chord from the dot to the farthest point of the disk's
/// rim that its cell holds. An inner `None` means the cell holds no rim
/// point, or the disk is closed (`k = 4`). The outer `None` is only for
/// inputs rejected by [`CurvedRadii::new`]. This reader does not compute
/// the full cell reach that [`curved_radii`] can lose. See the shared
/// [numerical contract](crate::experimental::fill#numerical-contract).
///
/// The rim is the circle a chord of one from the pole. What a cell holds
/// of it ends where a neighbour's bisector crosses it, so the farthest
/// point held is the rim's point opposite the dot wherever the cell holds
/// that, and otherwise one of those crossings. Which bisectors cross the
/// rim, which crossings the cell holds and whether it holds the opposite
/// point are decided for the dots as given, in whole numbers and their
/// square roots wherever floats cannot tell, with no crossing rounded
/// first; a bisector that touches the rim gives its one point. No cell is
/// clipped and no corner is placed. Only the chord is rounded, and with
/// no two rounded lengths subtracted. At closure, `k = 4`, the rim is the
/// far pole and no cell holds an arc of it.
///
/// ```
/// use morph::experimental::fill::rim_radii;
///
/// // A lone dot holds the whole rim, and its far side is farthest.
/// assert_eq!(rim_radii(0.0, &[[0.25, 0.0]]).unwrap(), [Some(1.25)]);
/// // Between two dots the rim is shared where their bisector crosses it.
/// let pair = rim_radii(-1.0, &[[-0.5, 0.0], [0.5, 0.0]]).unwrap();
/// assert_eq!(pair[0], pair[1]);
/// assert!(pair[0].unwrap() > 1.0);
/// // The closed sphere has no rim.
/// assert_eq!(rim_radii(4.0, &[[0.25, 0.0]]).unwrap(), [None]);
/// ```
#[must_use]
pub fn rim_radii(k: f64, points: &[[f64; 2]]) -> Option<Vec<Option<f64>>> {
    let sites = lift(k, points)?;
    let Some(rim) = Rim::new(k) else {
        return Some(sites.iter().map(|_| None).collect());
    };
    let dots = sites.iter().map(|site| site.p).collect::<Vec<_>>();
    let near = Neighbours::bent(k, &dots, |at| sites[at].mu);
    let dot = |at: usize| {
        let site = &sites[at];
        rim.dot(site.p, site.mu, site.gap, site.c, site.r, site.out)
    };
    let marks: Vec<_> = (0..sites.len()).map(dot).collect();
    let mut cuts = Vec::new();
    Some(
        (marks.iter().enumerate())
            .map(|(at, own)| {
                let others = near.get(at).iter().map(|&other| marks[other]);
                let reach = rim.reach(own, others, &mut cuts);
                #[cfg(test)]
                BOUNDARIES.with_borrow_mut(|log| {
                    if let Some(log) = log {
                        log.push(rim.boundary(own, &cuts, near.get(at)));
                    }
                });
                reach
            })
            .collect(),
    )
}

/// [`curved_radii`] read a cell at a time. Each step gives one dot's place
/// among the dots and its reach, in the order given, so a reader can stop
/// between cells. [`CurvedRadii::new`] builds the convex hull that names
/// every cell's neighbours, in one call, before the first step.
///
/// A cell that misses the disk contributes zero. A nonempty cell whose
/// reach was lost ends the reading, with [`CurvedRadii::refused`] true:
/// [`curved_radii`] then gives `None`.
///
/// ```
/// use morph::experimental::fill::{CurvedRadii, curved_radii};
///
/// let dots = [[-0.5, 0.0], [0.5, 0.0], [0.0, 0.25]];
/// let all = curved_radii(2.0, &dots).unwrap();
/// let mut cells = CurvedRadii::new(2.0, &dots).unwrap();
/// assert_eq!(cells.next(), Some((0, all[0])));
/// assert_eq!(cells.unread(), 2);
/// assert!(cells.eq([(1, all[1]), (2, all[2])]));
/// ```
pub struct CurvedRadii {
    k: f64,
    /// The cosine at the rim, and the rim's distance from the axis.
    edge: [f64; 2],
    sites: Vec<Site>,
    /// Each site's hull neighbours: the bisector planes of the lifts are
    /// the planes their hull edges lie across.
    near: Neighbours,
    /// How many of `sites` have been read.
    done: usize,
    /// Whether a cell was lost, which ends the reading.
    lost: bool,
    /// Whether the finder read the dots' own depths and not addresses.
    deep: bool,
    /// The rim below closure, and room for a cell's neighbours.
    rim: Option<(Rim, Vec<rim::Cut>)>,
    legs: Vec<Leg>,
}

impl CurvedRadii {
    /// The cells of `points` on the disk of curvature `k`, none read yet;
    /// `None` for a curvature or a dot [`curved_radii`] refuses.
    pub fn new(k: f64, points: &[[f64; 2]]) -> Option<Self> {
        let sites = lift(k, points)?;
        let dots = sites.iter().map(|site| site.p).collect::<Vec<_>>();
        let near = Neighbours::bent(k, &dots, |at| sites[at].mu);

        let deep = near.deep();
        drop(dots);
        Some(Self {
            k,
            edge: edge(k),
            sites,
            near,
            done: 0,
            lost: false,
            deep,
            rim: Rim::new(k).map(|rim| (rim, Vec::new())),
            legs: Vec::new(),
        })
    }

    #[cfg(test)]
    pub(super) fn admitted(&self, at: usize) -> [f64; 2] {
        self.sites[at].p
    }

    /// Number of sites not yet given a radius, including any lost cell.
    /// This counts sites, not guaranteed iterator results.
    #[must_use]
    pub fn unread(&self) -> usize {
        self.sites.len() - self.done
    }

    /// Whether the reading ended at a lost cell, with cells not read.
    #[must_use]
    pub fn refused(&self) -> bool {
        self.lost
    }

    /// The step for the cell at `at` read as `reach`: given on, or the end
    /// of the reading where the cell is lost.
    pub(super) fn keep(&mut self, at: usize, reach: Option<f64>) -> Option<(usize, f64)> {
        if let Some(reach) = reach {
            self.done += 1;
            Some((at, reach))
        } else {
            self.lost = true;
            None
        }
    }
}

impl Iterator for CurvedRadii {
    /// A dot's place among the dots given, and its reach.
    type Item = (usize, f64);

    fn next(&mut self) -> Option<Self::Item> {
        if self.lost {
            return None;
        }
        let at = self.done;
        let site = self.sites.get(at)?;
        let (rim, legs) = (&mut self.rim, &mut self.legs);
        let reach = read(
            self.k,
            self.edge[1],
            self.deep,
            &self.sites,
            &self.near,
            rim,
            legs,
            at,
            site,
        );
        self.keep(at, reach)
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        (0, Some(if self.lost { 0 } else { self.unread() }))
    }
}

impl core::iter::FusedIterator for CurvedRadii {}

/// The lifts of `points`, or `None` where [`curved_radii`] refuses.
fn lift(k: f64, points: &[[f64; 2]]) -> Option<Vec<Site>> {
    if !k.is_finite() || k > 4.0 {
        return None;
    }
    points.iter().map(|&p| Site::lift(k, p)).collect()
}

/// The cosine at the rim, and the rim's distance from the axis. A short
/// step on the surface casts a shadow on the plane below it as long as
/// itself when it runs around the axis, and the cosine of its distance from
/// the pole times as long when it runs outward. That cosine is one at the
/// pole and the first of these at the rim.
fn edge(k: f64) -> [f64; 2] {
    [1.0 - 0.5 * k, (1.0 - 0.25 * k).sqrt()]
}

/// The curvature at which the disk is half its sphere. Up to it the disk
/// holds the shortest path between any two of its points. Past it the
/// point opposite a dot on the rim lies in the disk.
const HEMISPHERE: f64 = 2.0;

/// How far past its border rounding may put a point of a cell: in height
/// past the rim, and in chord past the plane midway to a neighbour.
const SLACK: f64 = 1.0 / (1_u64 << 40) as f64;

/// A neighbour as a cell's dot reads it: its lift less the dot's, over
/// the plane and in height, and their squared chord.
#[derive(Clone, Copy)]
struct Leg {
    x: [f64; 2],
    y: f64,
    square: f64,
}

/// What floats settle of one face of the finder's hull about a dot.
enum Corner {
    /// Squared reach, far branch, and whether this ray excludes the rim
    /// even in positive combinations with other such rays.
    At(f64, bool, bool),
    /// Its corner is past the rim or on no sheet of the surface; whether
    /// it would be the far root.
    Out(bool),
    /// A sign is within their rounding: the dots themselves decide.
    Doubt,
}

/// The least squared chord whose products with two more stay normal.
const FINE: f64 = f64::from_bits((1023 - 300) << 52);

/// The corner of the face that `site` closes with the neighbours `first`
/// and `second`, which follow each other round it, `third` the squared
/// chord between those two.
///
/// With `u` and `v` the two lifts' differences from the dot's and `n`
/// their cross product, four times the face's squared area is
/// `d = n_z² + k (n_x² + n_y²)`, and its circle's squared radius is the
/// three squared chords' product over four of that: at zero, the flat
/// reader's own figures. A negative curvature may take most of `d` away,
/// and there it is read from the three squared chords alone,
/// `4 a b - (a + b - c)²` over four with the longest as `c`, which a
/// short side beside two long ones would lose in turn. The reach of
/// an admitted corner is [`face::square`] of the circle. It enters no sign.
///
/// In the coordinates (X,1−ky) the corner lies on the ray (−n,b),
/// b = level. Write w = 1−k/2. Comparing b with w√d, signs first,
/// leaves Q = (1−k/4)b²−w²|n|² after cancelling k. Below flat, b>0
/// and Q>0 imply d>0 as well. At zero this is the disk test itself.
/// See docs/research/phase/vector-cells.md for the absolute bounds.
fn corner(k: f64, site: &Site, first: &Leg, second: &Leg, third: f64, delta: f64) -> Corner {
    let (a, b) = (first.square, second.square);
    let (u, v) = (second.x, first.x);
    let level = u[0] * v[1] - u[1] * v[0];
    let n = [
        u[1] * first.y - second.y * v[1],
        second.y * v[0] - u[0] * first.y,
    ];
    let flat = level * level;
    let side = n[0] * n[0] + n[1] * n[1];
    let tilt = k * side;
    // Propagate the absolute error of a leg through each minor. Keep
    // the mixed terms small for the short steps on the dealt covers.
    let size = u[0].abs() + u[1].abs() + second.y.abs() + v[0].abs() + v[1].abs() + first.y.abs();
    let error = (size + delta) * delta;
    if k < 4.0 && level.abs() <= error {
        return Corner::Doubt;
    }
    let h = if k > 0.0 {
        site.c * level - k * site.mu * (site.p[0] * n[0] + site.p[1] * n[1])
    } else {
        level
    };
    if h.abs() <= 16.0 * error {
        return Corner::Doubt;
    }
    let far = k > 0.0 && h < 0.0;
    let w = 1.0 - 0.5 * k;
    if k < 4.0 {
        if level < 0.0 && w >= 0.0 {
            return Corner::Out(far);
        }
        if w != 0.0 && (level < 0.0) == (w < 0.0) {
            let rim = 1.0 - 0.25 * k;
            let q = rim * flat - w * w * side;
            let scale = rim * (level.abs() + error) + w * w * (n[0].abs() + n[1].abs() + error);
            if q.abs() <= 4.0 * error * scale {
                return Corner::Doubt;
            }
            if (q < 0.0) == (w >= 0.0) {
                return Corner::Out(far);
            }
        }
    }
    let d = if tilt >= -0.25 * flat {
        flat + tilt
    } else {
        let [x, y, z] = if third >= a && third >= b {
            [a, b, third]
        } else if b >= a {
            [a, third, b]
        } else {
            [b, third, a]
        };
        if 16.0 * x.min(y) < z {
            return Corner::Doubt;
        }
        let slack = x + y - z;
        x * y - 0.25 * slack * slack
    };
    // A thin face's area is the small difference of large numbers.
    if !(a.min(b).min(third) >= FINE && a.max(b).max(third) <= 1.0 / FINE && d > 0.0625 * a * b) {
        return Corner::Doubt;
    }
    let circle = (a * b) * third / (4.0 * d);
    let turn = 1.0 - k * circle;
    // A circle near a great one has two corners a rounding apart in `turn`.
    if k > 0.0 && turn < 0.25 {
        return Corner::Doubt;
    }
    let root = turn.sqrt();
    // Above a hemisphere the disk is not convex. For near corners h
    // is positive. If b > w h on every ray then also on any positive
    // sum, where h is at most the sum vector's length. Since w < 0
    // the entire spherical polygon is strictly inside the rim.
    let clear = k <= HEMISPHERE || (!far && level - w * h > 32.0 * error);
    let reach = face::square(k, circle, if far { -root } else { root });
    Corner::At(reach, far, clear)
}

#[cfg(test)]
type Faces = Vec<Vec<[usize; 2]>>;

#[cfg(test)]
std::thread_local! {
    pub(super) static CORNERS: core::cell::RefCell<Option<Faces>> =
        const { core::cell::RefCell::new(None) };
}

#[cfg(test)]
fn record(at: usize, first: usize, second: usize) {
    CORNERS.with_borrow_mut(|cells| {
        if let Some(cells) = cells {
            cells[at].push([first, second]);
        }
    });
}

/// The reach of the cell of site `at`: the largest of its candidates.
///
/// A corner for each face the finder's hull has about the dot, where the
/// face has one within the rim; the farthest point of the rim the cell
/// holds; and past the hemisphere the far point of an edge and the point
/// opposite the dot. The faces about a dot with three neighbours or more,
/// in their turn, are every side of its cell on the whole surface, which
/// is the polygon of their corners. Up to a hemisphere, strict admission
/// of every corner excludes the rim. Above one every ray must also pass
/// the cone test in [`corner`]. If every corner is the near one of its
/// circle's two, the polygon is within a quarter turn of the dot,
/// where no edge has a far point and the point opposite does not lie.
#[allow(clippy::too_many_arguments)]
fn read(
    k: f64,
    rho: f64,
    deep: bool,
    sites: &[Site],
    near: &Neighbours,
    rim: &mut Option<(Rim, Vec<rim::Cut>)>,
    legs: &mut Vec<Leg>,
    at: usize,
    site: &Site,
) -> Option<f64> {
    let ring = near.get(at);
    let count = ring.len();
    let of = |other: usize| (sites[other].p, sites[other].mu);
    let exact = |first: usize, second: usize| {
        let reach = face::reach(k, [(site.p, site.mu), of(first), of(second)], deep);
        #[cfg(test)]
        if reach.is_some() {
            record(at, first, second);
        }
        reach
    };
    // The largest corner, as a reach and as a squared reach; whether every
    // face has its corner within the rim, and whether each is the near one.
    let (mut best, mut square) = (0.0_f64, 0.0_f64);
    let (mut closed, mut within) = (false, false);
    const MIN_STRETCH: f64 = 1.0 / 1024.0;
    if count >= 3 && near.turned() && !deep && k >= -4294967296.0 && site.mu >= MIN_STRETCH {
        let delta = (rho * 0.125).max(1.0) * (2048.0 * f64::EPSILON);
        legs.clear();
        legs.extend(ring.iter().map(|&other| site.leg(k, &sites[other])));
        (closed, within) = (true, true);
        let mut before = count - 1;
        for next in 0..count {
            let (first, second) = (ring[before], ring[next]);
            let mut read = Corner::Doubt;
            if sites[first].mu >= MIN_STRETCH && sites[second].mu >= MIN_STRETCH {
                let third = sites[first].leg(k, &sites[second]).square;
                read = corner(k, site, &legs[before], &legs[next], third, delta);
            }
            match read {
                Corner::At(reach, far, clear) => {
                    #[cfg(test)]
                    record(at, first, second);
                    closed &= clear;
                    square = square.max(reach);
                    within &= !far;
                }
                Corner::Out(far) => {
                    closed = false;
                    within &= !far;
                }
                Corner::Doubt => {
                    best = best.max(exact(first, second).unwrap_or(0.0));
                    (closed, within) = (false, false);
                }
            }
            before = next;
        }
    } else if count >= 3 && near.turned() {
        for (next, &second) in ring.iter().enumerate() {
            let first = ring[if next == 0 { count } else { next } - 1];
            best = best.max(exact(first, second).unwrap_or(0.0));
        }
    } else if let &[first, second, ..] = ring {
        // Dots of one plane: its one face, read from either side.
        for [first, second] in [[first, second], [second, first]] {
            best = best.max(exact(first, second).unwrap_or(0.0));
        }
    }
    if !closed && let Some((rim, cuts)) = rim {
        let dot = |site: &Site| rim.dot(site.p, site.mu, site.gap, site.c, site.r, site.out);
        let own = dot(site);
        let others = ring.iter().map(|&other| dot(&sites[other]));
        if let Some(reach) = rim.reach(&own, others, cuts) {
            best = best.max(reach);
        } else if best == 0.0 && square == 0.0 && super::hull::outside_disk(site.p) {
            // An exterior owner's unclipped cell contains a shortest
            // path from any point it owns back to the owner (triangle
            // inequality). To own any of the disk it must own a rim
            // point. Absence of one, not a small chord, proves emptiness.
            return Some(0.0);
        }
    }
    if !within {
        square = square.max(stationary::square(
            k,
            (site.p, site.mu),
            ring.iter().map(|&other| of(other)),
        ));
    }
    let reach = best.max(square.sqrt());
    (reach > 0.0).then_some(reach)
}

/// A dot lifted to the surface `|x|² + k y² = 2y`, with the frame it reads
/// its cell in. About the surface's centre, the frame's first axis runs
/// around the axis of the surface, the second along the surface away from
/// the pole, and the third to the dot itself. A point `h` in that frame
/// stands for the surface's point on the ray along it, which lies at the
/// distance from the dot whose cosine is `h[2] / sqrt(h[2]² + k (h[0]² +
/// h[1]²))`. The points no farther from the dot than from another fill a
/// half space through the centre.
#[derive(Clone, Copy)]
struct Site {
    /// The dot on the unit disk.
    p: [f64; 2],
    /// Its length, and the square of that to twice a float's width.
    r: f64,
    square: [f64; 2],
    /// `sqrt(1 - k |p|² / 4)`: the lift moves the dot to `mu p` over the
    /// plane.
    mu: f64,
    /// Its height, `|p|² / 2`.
    #[cfg(test)]
    y: f64,
    /// Twice the height remaining to the rim; not reconstructed from `y`.
    gap: f64,
    /// Its distance from the axis: the sine of its distance from the pole.
    #[cfg(test)]
    s: f64,
    /// The cosine of its distance from the pole, `1 - k y`.
    c: f64,
    /// The unit vector from the axis toward it.
    out: [f64; 2],
}

impl Site {
    /// The lift of the disk's point `p`, if it is one. A dot that rounding
    /// put past the rim, as far as a point of a cell may go, stands there.
    fn lift(k: f64, p: [f64; 2]) -> Option<Self> {
        let square = p[0] * p[0] + p[1] * p[1];
        (0.5 * square <= 0.5 + SLACK).then(|| {
            let (length, out) = rim::direction(p, square);
            // The rim's direction measures its own height, so that every
            // site's height is half the square of its address.
            let (p, length, square) = if square > 1.0 {
                let square = out[0] * out[0] + out[1] * out[1];
                (out, square.sqrt(), square)
            } else {
                (p, length, square)
            };
            // A rounded unit length can hide a signed clearance. Its sign
            // still enters the bisector even though the *cell* stops at the
            // rim. At closure a site beyond the pole denotes the pole.
            let gap = rim::gap(p);
            let gap = if k == 4.0 { gap.max(0.0) } else { gap };
            let quarter = 0.25 * k;
            let factor = 1.0 - quarter * square;
            // mu² = (1−k/4) + (k/4)(1−|p|²). Near closure the two
            // terms add instead of cancelling, even if square rounded to 1.
            // Within eight roundings of zero even the sign matters:
            // only a nonpositive depth collapses onto the pole.
            let mu = if factor <= 4.0 * f64::EPSILON {
                super::hull::squared_stretch(k, p).max(0.0)
            } else if factor < 0.5 {
                quarter.mul_add(gap, 1.0 - quarter)
            } else {
                factor
            }
            .sqrt();
            let part = |v: f64| product2([v, 0.0], [v, 0.0]);
            Self {
                p,
                r: length,
                square: sum2(part(p[0]), part(p[1])),
                mu,
                #[cfg(test)]
                y: 0.5 * square,
                gap,
                #[cfg(test)]
                s: length * mu,
                c: if (1.0 - 0.5 * k * square).abs() < 0.5 {
                    (0.5 * k).mul_add(gap, 1.0 - 0.5 * k)
                } else {
                    1.0 - 0.5 * k * square
                },
                out,
            }
        })
    }

    /// The neighbour `to` as this dot's cell reads it. Its height above
    /// the dot is half the squared address's difference, which toward
    /// closure is divided by a `mu` near nothing and so is kept to a
    /// rounding of itself. Its squared chord is `|x|² + k y²`, a sum of
    /// two squares at zero and above; where a negative curvature takes
    /// most of it away, [`span`](Self::span) reads it.
    fn leg(&self, k: f64, to: &Self) -> Leg {
        let d = [to.p[0] - self.p[0], to.p[1] - self.p[1]];
        let [head, tail] = less2(to.square, self.square);
        let y = 0.5 * (head + tail);
        // `mu` of the neighbour less this dot's: their squares differ by
        // `-k y / 2`.
        let bend = -0.5 * k * y / (self.mu + to.mu);
        let x = [0, 1].map(|i| to.mu * d[i] + bend * self.p[i]);
        let level = x[0] * x[0] + x[1] * x[1];
        let tilt = k * y * y;
        let square = if tilt >= -0.25 * level {
            level + tilt
        } else {
            self.span(to, d, y)
        };
        Leg { x, y, square }
    }

    /// The squared chord to `to`, whose address differs by `d` and whose
    /// lift stands `rise` higher: the square of the part along the
    /// meridians, `(|q|² - |p|²) / (|q| mu_p + |p| mu_q)`, and the part
    /// around the axis, `4 |p| |q| mu_p mu_q` times the squared sine of
    /// half the angle between the two. Neither subtracts two lifts, so
    /// the chord keeps its digits however far the surface spreads.
    fn span(&self, to: &Self, d: [f64; 2], rise: f64) -> f64 {
        let along = 2.0 * rise / (to.r * self.mu + self.r * to.mu);
        let across = self.out[0] * d[1] - self.out[1] * d[0];
        // The neighbour's part along this dot's own direction.
        let part = self.r + (d[0] * self.out[0] + d[1] * self.out[1]);
        let swing = if part > 0.0 {
            across * across / (to.r + part)
        } else {
            to.r - part
        };
        along * along + 2.0 * self.r * (self.mu * to.mu) * swing
    }
}
