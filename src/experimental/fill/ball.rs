use super::largest::Search;
use cell::{Cell, in_cube};

mod cell;
use std::{vec, vec::Vec};

type Point = [f64; 3];
pub(super) fn dot(a: Point, b: Point) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
pub(super) fn cross(a: Point, b: Point) -> Point {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}
pub(super) fn sub(a: Point, b: Point) -> Point {
    [0, 1, 2].map(|i| a[i] - b[i])
}
fn norm(x: Point) -> f64 {
    x[0].hypot(x[1]).hypot(x[2])
}

/// Convert a site's unit-sphere chord reach (as read by
/// [`sphere_radii`](super::sphere_radii)) to its reach in the closed unit
/// ball when **all** sites have the stated `distance` from the center.
/// Apply this to each returned chord; no further cell search is needed.
/// See [`ball_radii`] for the cone identity. A chord is a straight-line
/// length in `[0, 2]`, not an angle. Refuses a negative or nonfinite
/// distance or an invalid chord. At distance zero every cell is the ball.
#[must_use]
pub fn ball_radius_from_chord(distance: f64, chord: f64) -> Option<f64> {
    if !distance.is_finite() || distance < 0.0 || !(0.0..=2.0).contains(&chord) {
        return None;
    }
    Some(distance.max((1.0 - distance).hypot(distance.sqrt() * chord)))
}

/// For each site, its farthest distance to its Voronoi cell clipped to the
/// closed unit ball. Like [`super::radii`], coincident sites share a cell,
/// a cell missing the ball has radius zero, and an empty input gives an empty
/// vector. Returns `None` for nonfinite coordinates. Distances are rounded,
/// not certified upper bounds; a distance beyond binary64 range is infinity.
/// A rigid motion about the centre preserves the geometric radius, but even
/// swapping or negating coordinates need not preserve its returned bits.
/// A rounded edge crossing on the sphere can outscore the farthest point
/// on the same arc; changing axes changes the arithmetic used to locate it.
/// To carry a reading through a known symmetry, carry the radius with its
/// site rather than expecting a second reading to reproduce it bit for bit.
///
/// Each bisector cuts a disk out of the ball. Clip that disk by the other
/// bisectors and check its vertices, rim crossings and surviving opposite arc
/// point. Only the ball's own antipode can maximize away from all bisectors.
///
/// A site farther than twice a cell's radius cannot cut it, so each cell is
/// cut by its near sites alone. The sites in the ball leave no point of it
/// farther from them than their own largest radius; a site farther outside
/// than that owns none of the ball and cuts no cell in it.
///
/// The near sites are few while sites fill the ball. A cell that reaches
/// farther, as between dots on lines or sheets, is first held in a polytope
/// cut by the bisectors that reach it: a site within twice the cell's
/// radius then costs one look at the polytope's corners, and only the sites
/// that bound the polytope cut the cell. Where sites leave the centre far
/// from every site, all on one sphere about it, in a shell, or all outside
/// the ball, the cells reach across the hollow and every site lies within
/// twice their radius: the time still grows about with the square of the
/// count.
///
/// If the sites are known to be `R·u` at one distance `R > 0`, use
/// [`sphere_radii`](super::sphere_radii) on the directions, then
/// [`ball_radius_from_chord`] on each chord reach `c`. Equal squared norms
/// cancel in each bisector, so a ball cell is a cone over its sphere cell.
/// Along a ray `s·v` the squared distance `s² − 2sR(u·v) + R²` is convex
/// in `s`: the farthest point is at the center or on the sphere. Thus the
/// ball reach is `max(R, sqrt((1−R)² + R·c²))`. This function never infers
/// a common radius from rounded coordinates; a merely thin shell still
/// uses its actual sites.
pub fn ball_radii(points: &[Point]) -> Option<Vec<f64>> {
    let mut radii = vec![0.; points.len()];
    for (at, radius) in BallRadii::new(points)? {
        radii[at] = radius;
    }
    Some(radii)
}

/// [`ball_radii`] read a cell at a time. Each step gives one site's place
/// among the points and its radius, box by box rather than in the order
/// given, so a reader can stop between cells, or keep only what it wants of
/// them. A site it never gives owns none of the ball: its radius is zero.
/// The largest alone is [`BallRadii::largest`].
///
/// Where a site lies far enough outside the ball that it may own none of
/// it, the sites in the ball are read before the first step, to find how far
/// outside a site can still cut them.
pub struct BallRadii {
    /// The sites in the ball, read at the start with no site outside near
    /// enough to cut them.
    read: vec::IntoIter<(usize, f64)>,
    /// The largest radius among `read` as it began.
    alone: f64,
    near: Near,
    /// The search for the largest radius among `near`, once begun.
    search: Option<Search<3>>,
}

impl BallRadii {
    /// The cells of `points`, none read yet; `None` for nonfinite
    /// coordinates.
    pub fn new(points: &[Point]) -> Option<Self> {
        if points.iter().flatten().any(|v| !v.is_finite()) {
            return None;
        }
        let outside = |p: &Point| norm(*p) - 1.;
        let inside = points.iter().filter(|p| outside(p) <= 0.).count();
        // Balls round n sites hold the unit ball's volume only at a radius of
        // n^(-1/3) or more, so no site this near the ball can be set aside.
        let least = (inside as f64).cbrt().recip();
        if points.iter().all(|p| outside(p) <= least) {
            return Some(Self {
                read: Vec::new().into_iter(),
                alone: 0.,
                near: Near::new(points),
                search: None,
            });
        }
        // The sites no farther outside than `most`, and where each lay.
        let within = |most: f64| -> (Vec<Point>, Vec<usize>) {
            (points.iter().enumerate())
                .filter(|(_, p)| outside(p) <= most)
                .map(|(at, &p)| (p, at))
                .unzip()
        };
        let (inner, places) = within(0.);
        let alone: Vec<(usize, f64)> = Near::new(&inner).collect();
        let cover = alone.iter().map(|found| found.1).fold(least, f64::max);
        let (sites, kept) = within(cover);
        // Every site in the ball is kept, so equal counts are the same sites.
        let (mut read, places, sites) = if sites.len() == inner.len() {
            (alone, places, Vec::new())
        } else {
            (Vec::new(), kept, sites)
        };
        let mut near = Near::new(&sites);
        let place = |at: &mut usize| *at = places[*at];
        near.boxes.source.iter_mut().for_each(place);
        read.iter_mut().for_each(|found| place(&mut found.0));
        Some(Self {
            alone: read.iter().map(|found| found.1).fold(0., f64::max),
            read: read.into_iter(),
            near,
            search: None,
        })
    }

    /// The largest radius of all the cells, read from few of them: the
    /// greatest of [`ball_radii`], bit for bit while the reading of a cell
    /// rounds within a billionth of its radius. No sites give zero.
    ///
    /// It bounds the farthest any place in the ball lies from its nearest
    /// site over boxes of the ball, and reads only the cells that can hold
    /// that place. Sites on a sheet or a line, whose every cell takes a time
    /// that grows with the count, cost a few cells. Sites that share the
    /// largest radius to within the rounding are all read, and so are sites
    /// that leave the hole as large all round the rim: on a sphere about
    /// the centre every cell is read, and the time still grows with the
    /// square of the count.
    ///
    /// `pause` is asked between cells and between runs of boxes; when it
    /// says to stop this returns `None`, and the next call goes on from
    /// there. The cells [`Iterator::next`] still has to give are untouched.
    ///
    /// ```
    /// use morph::experimental::fill::{BallRadii, ball_radii};
    ///
    /// let sites = [[0.5, 0.0, 0.0], [-0.5, 0.0, 0.0], [0.0, 0.25, 0.5]];
    /// let all = ball_radii(&sites).unwrap();
    /// let largest = BallRadii::new(&sites).unwrap().largest(|| false);
    /// assert_eq!(largest, all.into_iter().reduce(f64::max));
    /// ```
    pub fn largest(&mut self, pause: impl FnMut() -> bool) -> Option<f64> {
        let Near {
            boxes,
            cell,
            hull,
            neighbors,
            first,
            ..
        } = &mut self.near;
        let search = (self.search).get_or_insert_with(|| Search::new(boxes.sorted.len()));
        let read = |slot| near_radius(boxes, cell, hull, neighbors, *first, slot);
        let largest = search.run(&boxes.sorted, read, pause)?;
        Some(largest.max(self.alone))
    }
}

impl Iterator for BallRadii {
    type Item = (usize, f64);

    fn next(&mut self) -> Option<Self::Item> {
        self.read.next().or_else(|| self.near.next())
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        let left = self.read.len() + self.near.len();
        (left, Some(left))
    }
}

impl ExactSizeIterator for BallRadii {}

/// Finite sites in boxes of the cube round the ball; a site outside the
/// cube lies in the box nearest it.
struct Boxes {
    side: usize,
    start: Vec<usize>,
    sorted: Vec<Point>,
    /// Where each of `sorted` lay among the points given.
    source: Vec<usize>,
}

impl Boxes {
    fn new(points: &[Point]) -> Self {
        let side = (points.len() as f64).cbrt().ceil().max(1.) as usize;
        let mut boxes = Self {
            side,
            start: vec![0; side.pow(3) + 2],
            sorted: vec![[0.; 3]; points.len()],
            source: vec![0; points.len()],
        };
        for &p in points {
            let s = boxes.index(p) + 2;
            boxes.start[s] += 1;
        }
        for i in 2..boxes.start.len() {
            boxes.start[i] += boxes.start[i - 1];
        }
        for (i, &p) in points.iter().enumerate() {
            let s = boxes.index(p) + 1;
            boxes.sorted[boxes.start[s]] = p;
            boxes.source[boxes.start[s]] = i;
            boxes.start[s] += 1;
        }
        boxes
    }

    /// Saturating keeps the order of boxes along an axis, so the boxes from
    /// `bin(x - t)` to `bin(x + t)` hold every site within `t` of `x`.
    fn bin(&self, x: f64) -> usize {
        (((x + 1.) * (self.side as f64 / 2.)) as usize).min(self.side - 1)
    }

    fn index(&self, p: Point) -> usize {
        let [x, y, z] = p.map(|v| self.bin(v));
        (z * self.side + y) * self.side + x
    }

    /// Where `sorted` holds the sites of the boxes `lo..=hi` along the row
    /// at `y` and `z`.
    fn row(&self, lo: usize, hi: usize, y: usize, z: usize) -> core::ops::Range<usize> {
        let row = (z * self.side + y) * self.side;
        self.start[row + lo]..self.start[row + hi + 1]
    }
}

/// How near a bisector may pass a [`Hull`] and still be kept as a cut.
const SLACK: f64 = 1e-12;

/// What a plane did to a [`Hull`].
enum Cut {
    /// It cut the polytope and owns the face it left.
    Faced,
    /// Nothing lay past it, or it could not be cut cleanly: no change.
    Missed,
    /// Everything lay past it: no change.
    Emptied,
}

/// A face of a [`Hull`]: its first place in the rings, and the site whose
/// bisector it is; a face of the cube has none.
type Face = (usize, Option<usize>);

/// A convex polytope that holds a site's cell in the ball: the cube round
/// the ball, cut by bisectors. A site whose bisector misses it cannot cut
/// the cell. Corners are held from the site. Every failure leaves it too
/// large, never too small.
#[derive(Default)]
struct Hull {
    corners: Vec<Point>,
    faces: Vec<Face>,
    /// Corners in order round each face, anticlockwise from outside.
    rings: Vec<usize>,
    /// The square of twice the farthest corner's distance, rounded up: no
    /// site farther off cuts.
    far: f64,
    /// Sites kept without a face of their own.
    /// The rings describe the search polytope, not certified adjacencies
    /// of the final cell. For instance `|q-p|²/2` in `take` can round to
    /// zero for distinct sites; the final reader scales those bisectors.
    loose: Vec<usize>,
    /// Sites gathered but not yet met, each with the square of its distance.
    queue: Vec<(f64, usize)>,
    /// The polytope after a cut, built here and swapped in.
    next: (Vec<Point>, Vec<Face>, Vec<usize>),
    past: Vec<f64>,
    moved: Vec<usize>,
    crossed: Vec<([usize; 2], usize)>,
    seam: Vec<usize>,
}

impl Hull {
    /// The cube round the ball, seen from `p`.
    fn start(&mut self, p: Point) {
        self.corners.clear();
        self.corners
            .extend((0..8u8).map(|i| [0, 1, 2].map(|k| f64::from(i >> k & 1) * 2. - 1. - p[k])));
        self.faces.clear();
        self.faces.extend((0..6).map(|f| (4 * f, None)));
        self.rings.clear();
        self.rings.extend([
            0, 4, 6, 2, 1, 3, 7, 5, 0, 1, 5, 4, 2, 6, 7, 3, 0, 2, 3, 1, 4, 5, 7, 6,
        ]);
        self.loose.clear();
        self.reach();
    }

    /// Set `far` from the corners.
    fn reach(&mut self) {
        let most = self.corners.iter().map(|&c| dot(c, c)).fold(0., f64::max);
        self.far = 4. * most * (1. + SLACK);
    }

    /// Keep the part where `n · x <= h`. The face this leaves is site `by`'s.
    fn cut(&mut self, n: Point, h: f64, by: usize) -> Cut {
        let Self {
            corners,
            faces,
            rings,
            next: (next, next_faces, next_rings),
            past,
            moved,
            crossed,
            seam,
            ..
        } = self;
        past.clear();
        past.extend(corners.iter().map(|&c| dot(c, n) - h));
        let out = past.iter().filter(|&&v| v > 0.).count();
        if out == 0 {
            return Cut::Missed;
        }
        if out == corners.len() {
            return Cut::Emptied;
        }
        next.clear();
        moved.clear();
        for (&c, &v) in corners.iter().zip(&*past) {
            moved.push(next.len());
            if v <= 0. {
                next.push(c);
            }
        }
        let kept = next.len();
        crossed.clear();
        seam.clear();
        next_faces.clear();
        next_rings.clear();
        for (f, &(first, owner)) in faces.iter().enumerate() {
            let end = faces.get(f + 1).map_or(rings.len(), |g| g.0);
            let ring = &rings[first..end];
            let begin = next_rings.len();
            let (mut leave, mut enter, mut turns) = (0, 0, 0);
            let mut a = ring[ring.len() - 1];
            for &b in ring {
                if (past[a] > 0.) != (past[b] > 0.) {
                    // Both faces of an edge take the one corner made on it.
                    let edge = [a.min(b), a.max(b)];
                    let at = match crossed.iter().find(|x| x.0 == edge) {
                        Some(x) => x.1,
                        None => {
                            let t = past[a] / (past[a] - past[b]);
                            let (from, to) = (corners[a], corners[b]);
                            next.push([0, 1, 2].map(|k| from[k] + t * (to[k] - from[k])));
                            crossed.push((edge, next.len() - 1));
                            seam.push(usize::MAX);
                            next.len() - 1
                        }
                    };
                    if past[b] > 0. {
                        leave = at;
                    } else {
                        enter = at;
                    }
                    turns += 1;
                    next_rings.push(at);
                }
                if past[b] <= 0. {
                    next_rings.push(moved[b]);
                }
                a = b;
            }
            match turns {
                0 => {}
                // The new face runs the other way along the edge they share.
                2 => seam[enter - kept] = leave,
                _ => return Cut::Missed,
            }
            if next_rings.len() > begin {
                next_faces.push((begin, owner));
            }
        }
        let begin = next_rings.len();
        let mut at = kept;
        for step in 0..seam.len() {
            if at == usize::MAX || (step > 0 && at == kept) {
                return Cut::Missed;
            }
            next_rings.push(at);
            at = seam[at - kept];
        }
        if at != kept || seam.len() < 3 {
            return Cut::Missed;
        }
        next_faces.push((begin, Some(by)));
        core::mem::swap(corners, next);
        core::mem::swap(faces, next_faces);
        core::mem::swap(rings, next_rings);
        Cut::Faced
    }

    /// Whether the bisector of a site at `d` from this one reaches the
    /// polytope.
    fn reaches(&self, d: Point, d2: f64) -> bool {
        let most = 0.5 * d2 - SLACK;
        self.corners.iter().any(|&c| dot(c, d) > most)
    }

    /// Cut by the bisector of site `i`, at `d` from this one. Whether that
    /// leaves nothing: the cell misses the cube, and no other site matters.
    fn take(&mut self, d: Point, d2: f64, i: usize) -> bool {
        match self.cut(d, 0.5 * d2, i) {
            Cut::Faced => self.reach(),
            Cut::Missed => self.loose.push(i),
            Cut::Emptied => {
                self.loose.push(i);
                return true;
            }
        }
        false
    }

    /// The radius of `p`'s cell among the sites in `boxes`: of those sites
    /// alone, whichever cell was read before.
    ///
    /// The sites are met in rings of boxes outward from `p`'s own, each
    /// once no site still unmet can be nearer. A site whose bisector
    /// reaches the polytope cuts it. The cell is read from the sites that
    /// still own a face; once no site left unmet is within twice the radius
    /// read, none can cut the cell.
    fn radius(&mut self, boxes: &Boxes, cell: &mut Cell, p: Point) -> f64 {
        self.start(p);
        let side = boxes.side;
        let width = 2. / side as f64;
        let b = p.map(|x| boxes.bin(x));
        let mut queue = core::mem::take(&mut self.queue);
        // The radius read from the planes, the square of twice it, and
        // whether the planes have changed since.
        let (mut r, mut twice, mut stale) = (f64::INFINITY, f64::INFINITY, true);
        let mut empty = false;
        queue.clear();
        for k in 0..side {
            let far = self.far.min(twice);
            let mut gather = |run: core::ops::Range<usize>| {
                for i in run {
                    let d = sub(boxes.sorted[i], p);
                    let d2 = dot(d, d);
                    if d2 <= far && boxes.sorted[i] != p {
                        queue.push((d2, i));
                    }
                }
            };
            let span = |i: usize| b[i].saturating_sub(k)..=(b[i] + k).min(side - 1);
            let x = span(0);
            for z in span(2) {
                for y in span(1) {
                    // The ring's rows at either end of `y` or `z` are whole;
                    // the rows between hold only its two end boxes.
                    if z.abs_diff(b[2]) == k || y.abs_diff(b[1]) == k {
                        gather(boxes.row(*x.start(), *x.end(), y, z));
                    } else {
                        for end in [b[0].checked_sub(k), Some(b[0] + k).filter(|&e| e < side)]
                            .into_iter()
                            .flatten()
                        {
                            gather(boxes.row(end, end, y, z));
                        }
                    }
                }
            }
            // An unmet site lies in a box past the ring along some axis.
            let mut covered = f64::INFINITY;
            for i in 0..3 {
                if b[i] + k + 1 < side {
                    covered = covered.min((b[i] + k + 1) as f64 * width - 1. - p[i]);
                }
                if b[i] > k {
                    covered = covered.min(p[i] + 1. - (b[i] - k) as f64 * width);
                }
            }
            let covered = (covered - SLACK).max(0.).powi(2);
            // Sites past the covered distance wait: one unmet may be nearer.
            let mut wait = 0;
            for j in 0..queue.len() {
                if queue[j].0 > covered {
                    queue.swap(wait, j);
                    wait += 1;
                }
            }
            for &(d2, i) in &queue[wait..] {
                if empty || d2 > self.far.min(twice) {
                    continue;
                }
                let d = sub(boxes.sorted[i], p);
                if self.reaches(d, d2) {
                    stale = true;
                    empty = self.take(d, d2, i);
                }
            }
            queue.truncate(wait);
            // The radius is at least as far as any corner in the ball, so
            // it is not worth reading until twice that is covered.
            let inside = |c: &&Point| {
                let from = [0, 1, 2].map(|k| c[k] + p[k]);
                dot(from, from) <= 1.
            };
            let least = (self.corners.iter().filter(inside))
                .map(|&c| dot(c, c))
                .fold(0., f64::max);
            if empty || covered >= 4. * least {
                if stale {
                    let sites = self
                        .faces
                        .iter()
                        .filter_map(|f| f.1)
                        .chain(self.loose.iter().copied())
                        .map(|i| boxes.sorted[i]);
                    r = cell.radius(p, sites);
                    twice = 4. * r * r * (1. + SLACK);
                    stale = false;
                }
                if empty || covered >= twice {
                    break;
                }
            }
        }
        self.queue = queue;
        r
    }
}

/// [`ball_radii`] of finite sites, each cell cut by the sites its radius
/// lets reach it: a cell a step, box by box.
struct Near {
    boxes: Boxes,
    cell: Cell,
    hull: Hull,
    neighbors: Vec<(f64, Point)>,
    /// The reach first tried for a cell in the ball.
    first: f64,
    /// How many of the boxes' sites have been read.
    done: usize,
}

impl Near {
    fn new(points: &[Point]) -> Self {
        Self {
            boxes: Boxes::new(points),
            cell: Cell::default(),
            hull: Hull::default(),
            neighbors: Vec::new(),
            first: 1.05 * (core::f64::consts::TAU * 2. / (3. * points.len().max(1) as f64)).cbrt(),
            done: 0,
        }
    }
}

impl Iterator for Near {
    /// A site's place among the points given, and its radius.
    type Item = (usize, f64);

    fn next(&mut self) -> Option<Self::Item> {
        let Self {
            boxes,
            cell,
            hull,
            neighbors,
            first,
            done,
        } = self;
        let at = *boxes.source.get(*done)?;
        let radius = near_radius(boxes, cell, hull, neighbors, *first, *done);
        *done += 1;
        Some((at, radius))
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        let left = self.boxes.sorted.len() - self.done;
        (left, Some(left))
    }
}

/// The radius of the cell of the site `boxes` holds at `slot`: from the
/// sites within twice the `first` reach where the cell fits it, else from
/// the polytope for a nearby cell, else from twice the reach again.
fn near_radius(
    boxes: &Boxes,
    cell: &mut Cell,
    hull: &mut Hull,
    neighbors: &mut Vec<(f64, Point)>,
    first: f64,
    slot: usize,
) -> f64 {
    let p = boxes.sorted[slot];
    // No point of the ball is nearer than this to a site outside.
    let outside = (norm(p) - 1.).max(0.);
    let mut reach = first + outside;
    loop {
        // A site farther than 2R cannot cut within R of p. If the cell
        // from the near sites fits, it is the whole cell; otherwise
        // look wider, never past the radius found: the cell lies
        // within it.
        neighbors.clear();
        let twice = 2. * reach;
        let lo = p.map(|x| boxes.bin(x - twice));
        let hi = p.map(|x| boxes.bin(x + twice));
        for z in lo[2]..=hi[2] {
            for y in lo[1]..=hi[1] {
                for &q in &boxes.sorted[boxes.row(lo[0], hi[0], y, z)] {
                    let d = sub(q, p);
                    let d2 = dot(d, d);
                    if d2 <= twice * twice && q != p {
                        neighbors.push((d2, q));
                    }
                }
            }
        }
        neighbors.sort_unstable_by(|a, b| a.0.total_cmp(&b.0));
        let r = cell.radius(p, neighbors.iter().map(|&(_, q)| q));
        if r <= reach {
            break r;
        }
        // The hull holds cube corners relative to p. If |pᵢ| ≤ 2 their
        // lengths are ≤ 3√3. A bisector meeting the cube has |q−p| ≤ 6√3:
        // its distance from p is |q−p|/2. Hull::reach pads the squared
        // cutoff by 1 + SLACK, independently of sites in other boxes.
        // Far from the cube, distinct bisectors can round to the same
        // difference q−p, losing a cut before Plane::between sees it.
        if in_cube(p) {
            break hull.radius(boxes, cell, p);
        }
        reach = (reach * 2.).min(r);
    }
}

impl ExactSizeIterator for Near {}

#[cfg(test)]
mod tests;
