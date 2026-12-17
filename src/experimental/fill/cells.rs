use super::ball::{cross, dot, sub};
use super::hull::Neighbours;
use super::{Round, Turn, Vertex};
use crate::experimental::bend::{CellBorder, Prepared};
use std::vec::Vec;

type Point = [f64; 3];

/// A corner of a cell's outline and the straight edge from it to the next.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Corner {
    /// Where the corner lies in space.
    pub at: Point,
    /// The dot across the edge that leaves this corner, or `None` where
    /// that edge follows the frame's border.
    pub across: Option<usize>,
}

/// The cells [`cells`] found, in the dots' order.
#[derive(Clone, Debug, PartialEq)]
pub struct Cells {
    corners: Vec<Corner>,
    /// Cell `i` ends before `corners[ends[i]]`.
    ends: Vec<usize>,
}

impl Cells {
    /// The outline of dot `i`'s cell, or `None` past the last dot. Corners
    /// follow the border in the winding of the first share's direction
    /// turning to the second's. Each edge runs to the next corner; the
    /// last runs back to the first. Repeated dots share an outline, and an
    /// edge names the first of them. A clipped-away cell has an empty outline.
    ///
    /// To fill a convex outline with corners `v`, draw `[v[0], v[k], v[k+1]]`
    /// for `k` from 1 through `v.len() - 2` (no triangles for fewer than
    /// three corners). Convexity keeps each diagonal inside the outline.
    /// A border chord can cut the dot itself off, so do not use it as the
    /// fan's anchor.
    #[must_use]
    pub fn get(&self, i: usize) -> Option<&[Corner]> {
        let end = *self.ends.get(i)?;
        let start = i.checked_sub(1).map_or(0, |before| self.ends[before]);
        self.corners.get(start..end)
    }

    /// Every outline, in the dots' order.
    pub fn iter(&self) -> impl ExactSizeIterator<Item = &[Corner]> {
        let mut start = 0;
        self.ends.iter().map(move |&end| {
            let cell = &self.corners[start..end];
            start = end;
            cell
        })
    }
}

/// A corner in a dot's own tangent plane.
#[derive(Clone, Copy)]
pub(super) struct Flat {
    at: [f64; 2],
    across: Option<usize>,
}

impl Vertex for Flat {
    fn at(self) -> [f64; 2] {
        self.at
    }
    fn by(self) -> Option<usize> {
        self.across
    }
    fn on(at: [f64; 2], across: Option<usize>) -> Self {
        Self { at, across }
    }
}

/// Cut a tangent-plane square by one more of the bisectors `cuts`, the one
/// at `at`, each coming in the order of its turn, with corners placed as
/// [`cut_square`] places them.
#[inline]
pub(super) fn cut_tangent(round: &mut Round<Flat>, cuts: &[Point], turn: Turn, at: usize) {
    cut_square(round, turn, at, |i| cuts[i], |_, _| None);
}

pub(super) trait SquareLine: Copy {
    fn from_head(line: Point) -> Self;
    fn head(self) -> Point;
    fn meet(self, other: Self) -> Point;
}

impl SquareLine for Point {
    fn from_head(line: Point) -> Self {
        line
    }
    fn head(self) -> Point {
        self
    }
    fn meet(self, other: Self) -> Point {
        cross(self, other)
    }
}

impl SquareLine for [f64; 6] {
    fn from_head([a, b, c]: Point) -> Self {
        [a, b, c, 0., 0., 0.]
    }
    fn head(self) -> Point {
        [self[0], self[1], self[2]]
    }
    fn meet(self, other: Self) -> Point {
        use super::hull::{less2, product2};
        let product =
            |i: usize, j: usize| product2([self[i], self[i + 3]], [other[j], other[j + 3]]);
        [0, 1, 2].map(|k| {
            let (i, j) = ((k + 1) % 3, (k + 2) % 3);
            less2(product(i, j), product(j, i))[0]
        })
    }
}

/// Cut a square by one more line, `line(at)`, each coming in the order of
/// its turn: the line `(a,b,c)` keeps the points where `a u + b v + c` is
/// not positive. A corner is the intersection of its two supporting lines,
/// not an interpolation from a far end of an edge. Their homogeneous cross
/// product gives `(u,v,w)` for the intersection `(u/w,v/w)`.
///
/// The corner lies on the edge the line crosses. Lines nearly parallel
/// can meet past its ends, where each coordinate is held to the nearer
/// end; lines parallel to rounding meet nowhere certain, and a point that
/// has left the edge's own line gives way to the one between its ends.
///
/// Two lines can run closer together than a corner's coordinates can
/// tell. Weighed by those coordinates, a corner of one against the other
/// is two products that cancel to their own rounding, which can put every
/// corner between the two outside and cut the square to nothing. Where
/// `rest(first, at)` gives a line, it stands for `line(at)` on line
/// `first`: what is left of `line(at)` there, written without the part
/// the two share. A corner or an edge on line `first` meets it instead.
#[inline]
pub(super) fn cut_square<L: SquareLine>(
    round: &mut Round<Flat>,
    turn: Turn,
    at: usize,
    line: impl Fn(usize) -> L,
    rest: impl Fn(usize, usize) -> Option<Point>,
) {
    let cut = line(at);
    let head = cut.head();
    // The cut as an edge on line `first` meets it.
    let on = |first: Option<usize>| first.and_then(|first| rest(first, at));
    round.clip(
        turn,
        Some(at),
        |before: Flat, x: Flat| {
            let cut = on(before.by()).or_else(|| on(x.by())).unwrap_or(head);
            let [u, v] = x.at();
            u * cut[0] + v * cut[1] + cut[2]
        },
        #[inline(always)]
        |a, b, t| {
            let (p, q) = (a.at(), b.at());
            let edge = a.by().map_or_else(
                || {
                    if p[0] == q[0] {
                        L::from_head([1.0, 0.0, -p[0]])
                    } else {
                        L::from_head([0.0, 1.0, -p[1]])
                    }
                },
                &line,
            );
            let along = || [p[0] + t * (q[0] - p[0]), p[1] + t * (q[1] - p[1])];
            let h = edge.meet(on(a.by()).map_or(cut, L::from_head));
            if h[2] == 0.0 {
                return along();
            }
            let held = |i: usize| (h[i] / h[2]).clamp(p[i].min(q[i]), p[i].max(q[i]));
            let at = [held(0), held(1)];
            let edge = edge.head();
            let terms = [edge[0] * at[0], edge[1] * at[1], edge[2]];
            let size = terms.iter().fold(0.0, |sum, term| sum + term.abs());
            let off = (terms[0] + terms[1] + terms[2]).abs();
            if off <= 8.0 * f64::EPSILON * size + f64::MIN_POSITIVE {
                at
            } else {
                along()
            }
        },
    );
}

/// The fewest chords along one edge of the share square.
const CHORDS: usize = 256;

/// One side of a convex rim, from its least to its greatest coordinate.
struct Chain {
    start: usize,
    forward: bool,
    values: Vec<f64>,
}

impl Chain {
    fn pair(rim: &[Point], axis: usize) -> [Self; 2] {
        let n = rim.len();
        let (lo, hi) = (1..n).fold((0, 0), |(lo, hi), k| {
            (
                if rim[k][axis] < rim[lo][axis] { k } else { lo },
                if rim[k][axis] > rim[hi][axis] { k } else { hi },
            )
        });
        [true, false].map(|forward| {
            let mut values = Vec::new();
            let mut k = lo;
            loop {
                values.push(rim[k][axis]);
                if k == hi {
                    break;
                }
                k = if forward {
                    (k + 1) % n
                } else {
                    (k + n - 1) % n
                };
            }
            Self {
                start: lo,
                forward,
                values,
            }
        })
    }

    /// The segments over the slab, including the end support on each side.
    /// Beyond an extremum the two end supports still bound the polygon.
    fn over(&self, low: f64, high: f64, n: usize) -> impl Iterator<Item = usize> + '_ {
        let last = self.values.len() - 1;
        let first = self
            .values
            .partition_point(|&v| v < low)
            .saturating_sub(2)
            .min(last - 1);
        let end = (self.values.partition_point(|&v| v <= high) + 1).min(last);
        (first..end).map(move |i| {
            if self.forward {
                (self.start + i) % n
            } else {
                (self.start + n - 1 - i) % n
            }
        })
    }
}

/// Each dot's cell on a frame that lays two shares: the dot's cell in
/// space among the dots as laid, sliced by the frame's tangent plane at the
/// dot and kept within the frame's border.
///
/// On a flat frame these are the plane's own cells. On a cap or the sphere
/// two dots' tangent planes meet inside the plane midway between them, so
/// the slices are the faces of the solid the tangent planes enclose and
/// neighbours share whole edges in exact geometry. Each cell is cut by
/// hull neighbours using the [computed addresses](crate::experimental::fill#numerical-contract),
/// not an exact construction of the surface. A sheet is bounded by its rectangle.
/// The rim of a disk or open cap is drawn as chords at evenly spaced
/// turns: at least 256, or eight times the square root of the count if
/// greater. Each cuts along the plane
/// through it that holds the frame's normal there; once a cap has closed
/// past the bowl its rim curves away from it, and every chord cuts along
/// the rim's own plane instead.
///
/// Proved in exact arithmetic: at most two sorted clipping passes suffice.
/// The first bounds the cell by its neighbours. In the rim plane the convex
/// border has two chains monotone in either horizontal coordinate. Over the
/// cell's coordinate interval only the segments of those chains above and
/// below that interval can supply a tighter cut than their end supports.
/// On a cap the chord planes pass through its centre: projection from there
/// onto the rim plane gives the same polygon test. If the cell reaches the
/// projection horizon the second pass uses all chords; past the bowl it
/// needs only the single level plane. Interior cells need no rim cuts.
///
/// Proved: flat, the cells tile the border's polygon, and on the sphere
/// they are the faces of the solid the tangent planes enclose, so from its
/// centre they fill the view once and their areas sum to more than the
/// sphere's. Measured: the faces of an open cap also sum to more than the
/// frame's area, more the further it closes, and on the sphere by 1.2% to
/// 1.7% at 256 dots and by 0.07% to 0.11% at 4,096, on golden, plastic and
/// two-clock covers. Replay:
/// `cargo test --release --features experimental --lib the_faces_of_a_cap_sum_to -- --ignored`.
///
/// `None` for a frame other than the flat sheet or the whole disk under
/// any cap, for a share the frame refuses, and for dots that leave a cell
/// open or reaching more than four times as far as the dots and the border
/// spread: on the sphere, fewer than four dots or dots all to one side.
///
/// Measured: 32,768 golden dots have 197,448 corners on the disk and
/// 196,596 on the sphere, six to a cell. To time their outlines on the
/// disk, under a cap and on the sphere against what
/// [`radii`](super::radii) takes for the same dots on the disk, replay
/// `cargo test --release --features experimental --lib golden_outlines_take -- --ignored --nocapture`.
///
/// Proved: a dot that arrives among dots that stay changes the neighbours
/// of the cells it comes to border and of no other. Measured, on the flat
/// disk, comparing the first 4,096 dots by index before and after adding
/// dots: at 4,097 dots, 5 of the original dots have different neighbour
/// sets on each cover. At 4,871 dots (a quarter of a doubling), 233 golden
/// dots change neighbours, all in the last eighth of the original 4,096; no
/// original golden dot moves a tenth of the disk's radius. On the plastic
/// cover, 3,580 change neighbours without any original dot moving. On the
/// two-clock cover, all 4,096 change neighbours and the largest
/// displacement exceeds 1.99 disk radii. Replay:
/// `cargo test --release --features experimental --lib more_dots_change_the_neighbours -- --ignored`.
#[must_use]
pub fn cells(frame: &Prepared, shares: &[[f64; 2]]) -> Option<Cells> {
    let mut found = Cells {
        corners: Vec::new(),
        ends: Vec::new(),
    };
    read(frame, shares, Output::Outlines(&mut found))?;
    Some(found)
}

/// Read just the first `count` cells. The other sites on the sheet are
/// repeats across the seam: they supply cuts but need no reading.
pub(super) fn sheet_radii(sheet: &Prepared, shares: &[[f64; 2]], count: usize) -> Option<Vec<f64>> {
    let mut radii = Vec::with_capacity(count);
    read(sheet, shares, Output::Radii(&mut radii, count))?;
    Some(radii)
}

enum Output<'a> {
    Outlines(&'a mut Cells),
    Radii(&'a mut Vec<f64>, usize),
}

fn read(frame: &Prepared, shares: &[[f64; 2]], mut output: Output<'_>) -> Option<()> {
    let (curve, border) = frame.cell_surface()?;
    let count = shares.len();
    if matches!(border, CellBorder::Closed) && count < 4 {
        return None;
    }
    if count == 0 {
        return Some(());
    }
    let (sites, near, chords) = place_sites(frame, shares, curve, border)?;
    // The frame's unit normal at one of its points, toward a cap's centre.
    let up = |at: Point| [-curve * at[0], 1.0 - curve * at[1], -curve * at[2]];
    // The rim is convex in its own horizontal plane. Its two chains for
    // each axis are shared by all cells; each chord belongs to one chain.
    let rim = Rim::new(&sites[count..], chords, curve);

    let (mut low, mut high) = ([f64::INFINITY; 3], [f64::NEG_INFINITY; 3]);
    for p in &sites {
        for k in 0..3 {
            low[k] = low[k].min(p[k]);
            high[k] = high[k].max(p[k]);
        }
    }
    let wide = 4.0 * (0..3).map(|k| high[k] - low[k]).fold(0.0, f64::max);
    let slack = match border {
        CellBorder::Sheet { height } => height,
        _ => wide,
    } / (1_u64 << 40) as f64;
    // Cells that meet three to a corner have at most six corners each on
    // average, and the border adds no more than one at each of its points:
    // room for all of them at once, where corners left to grow would take
    // twice it.
    let take = match &mut output {
        Output::Outlines(found) => {
            found.corners.reserve_exact(6 * count + rim.points.len());
            found.ends.reserve_exact(count);
            count
        }
        Output::Radii(_, take) => *take,
    };
    let mut scratch = Scratch::default();
    // On a flat frame every site has the same tangent plane.
    let common = (curve == 0.0).then(|| tangent([0.0, 1.0, 0.0]).unwrap());
    for (dot_index, &p) in sites[..take].iter().enumerate() {
        let surface = Tangent {
            p,
            axes: common.or_else(|| tangent(up(p)))?,
        };
        let neighbours = near.get(dot_index);
        scratch.clip(&surface, &sites, neighbours, border, wide, &rim);
        match &mut output {
            Output::Outlines(found) => {
                scratch.outline(found, &surface, neighbours, border, wide, slack)?
            }
            Output::Radii(radii, _) => radii.push(scratch.radius()?),
        }
    }
    Some(())
}

fn place_sites(
    frame: &Prepared,
    shares: &[[f64; 2]],
    curve: f64,
    border: CellBorder,
) -> Option<(Vec<Point>, Neighbours, usize)> {
    let count = shares.len();
    let lay = |share: [f64; 2]| Some(frame.lay(&share)?.0);
    // Each dot's place, then the frame's border points: the sites.
    let mut sites = Vec::with_capacity(count);
    for &share in shares {
        sites.push(lay(share)?);
    }
    // A cell meets only the cells of the dots its own shares an edge of
    // the hull with: a cap or the sphere is round about its centre, and
    // flat dots are their own addresses.
    let near = if curve == 0.0 {
        let flat = sites.iter().map(|p| [p[0], p[2]]).collect::<Vec<_>>();
        Neighbours::flat(&flat)
    } else {
        Neighbours::on_sphere(&sites, [0.0, 1.0 / curve, 0.0])
    };
    // Only the outer rim of the disk or an open cap needs chords.
    // A sphere has no boundary; a sheet starts from its exact rectangle.
    let chords = if matches!(border, CellBorder::Rim) {
        CHORDS.max(8 * (count as f64).sqrt().ceil() as usize)
    } else {
        0
    };
    if chords > 0 {
        sites.reserve_exact(chords + 1);
        for i in 0..=chords {
            sites.push(lay([i as f64 / chords as f64, 1.0])?);
        }
    }
    Some((sites, near, chords))
}

struct Tangent {
    p: Point,
    axes: [Point; 2],
}

impl Tangent {
    fn world(&self, corner: Flat) -> Point {
        let [u, v] = corner.at;
        let [e1, e2] = self.axes;
        [0, 1, 2].map(|i| self.p[i] + u * e1[i] + v * e2[i])
    }
}

struct Rim<'a> {
    points: &'a [Point],
    chords: usize,
    curve: f64,
    level: bool,
    chains: Option<[[Chain; 2]; 2]>,
    middle: f64,
    drop: f64,
}

impl<'a> Rim<'a> {
    fn new(rim: &'a [Point], chords: usize, curve: f64) -> Self {
        let level = chords > 0 && curve > 0.0 && (1.0 - curve * rim[0][1]) <= 0.0;
        let chains =
            (chords > 0 && !level).then(|| [0, 2].map(|axis| Chain::pair(&rim[..chords], axis)));
        // Corners nearer the frame's axis than any chord's middle lie inside
        // the rim. Flat, the chords cut square to the frame; on a cap their
        // planes meet at its centre, so nearness is the slope from there; past
        // the bowl they all cut along the rim's own plane.
        let middle = (rim.windows(2))
            .map(|w| (0.5 * (w[0][0] + w[1][0])).hypot(0.5 * (w[0][2] + w[1][2])))
            .fold(f64::INFINITY, f64::min)
            * (1.0 - 1e-9);
        let drop = rim.first().map_or(1.0, |p| 1.0 - curve * p[1]);
        Self {
            points: rim,
            chords,
            curve,
            level,
            chains,
            middle,
            drop,
        }
    }

    fn within(&self, at: Point) -> bool {
        let out = at[0] * at[0] + at[2] * at[2];
        let fall = 1.0 - self.curve * at[1];
        fall > 0.0 && out * self.drop * self.drop < self.middle * self.middle * fall * fall
    }

    fn projected_span(&self, polygon: &Round<Flat>, surface: &Tangent) -> ([f64; 2], [f64; 2]) {
        // A linear fraction with positive denominator on a
        // segment takes its extrema at the ends. Thus the
        // projected corners bound the entire uncut cell.
        let (mut lo, mut hi) = ([f64::INFINITY; 2], [f64::NEG_INFINITY; 2]);
        for corner in polygon.corners() {
            let at = surface.world(corner);
            let fall = 1.0 - self.curve * at[1];
            if fall <= 0.0 {
                lo = [f64::NEG_INFINITY; 2];
                hi = [f64::INFINITY; 2];
                break;
            }
            let scale = self.drop / fall;
            for (j, x) in [at[0], at[2]].into_iter().enumerate() {
                lo[j] = lo[j].min(x * scale);
                hi[j] = hi[j].max(x * scale);
            }
        }
        (lo, hi)
    }

    fn plane(&self, surface: &Tangent, k: usize) -> Point {
        let Tangent { p, axes: [e1, e2] } = *surface;
        let (a, b) = (self.points[k], self.points[k + 1]);
        let mut lean = [
            -self.curve * a[0],
            1.0 - self.curve * a[1],
            -self.curve * a[2],
        ];
        lean[1] = lean[1].max(0.0);
        let plane = cross(sub(b, a), lean);
        [dot(plane, e1), dot(plane, e2), dot(plane, sub(p, a))]
    }
}

#[derive(Default)]
struct Scratch {
    polygon: Round<Flat>,
    planes: Vec<Point>,
    order: Vec<(Turn, usize)>,
    kept: Vec<Flat>,
}

impl Scratch {
    fn clip(
        &mut self,
        surface: &Tangent,
        sites: &[Point],
        neighbours: &[usize],
        border: CellBorder,
        wide: f64,
        rim: &Rim<'_>,
    ) {
        // The tangent directions turn as the first share does.
        let Tangent { p, axes: [e1, e2] } = *surface;
        let corners = match border {
            CellBorder::Sheet { height } => {
                // In the sheet's tangent frame the axes are -z and x.
                // Round starts its rectangle at the local lower left.
                [[-1., height], [-1., -height], [1., -height], [1., height]].map(|[x, z]| {
                    let d = sub([x, 0., z], p);
                    [dot(d, e1), dot(d, e2)]
                })
            }
            _ => [[-wide, -wide], [wide, -wide], [wide, wide], [-wide, wide]],
        };
        self.planes.clear();
        self.planes.extend(neighbours.iter().map(|&other| {
            // The plane midway to the dot meets this tangent plane in a
            // line.
            let d = sub(sites[other], p);
            [dot(d, e1), dot(d, e2), -dot(d, d) / 2.0]
        }));
        self.clip_planes(corners);
        if let Some(chains) = &rim.chains {
            if self
                .polygon
                .corners()
                .any(|v| !rim.within(surface.world(v)))
            {
                let (lo, hi) = rim.projected_span(&self.polygon, surface);
                let j = usize::from(hi[1] - lo[1] < hi[0] - lo[0]);
                for chain in &chains[j] {
                    self.planes.extend(
                        chain
                            .over(lo[j], hi[j], rim.chords)
                            .map(|k| rim.plane(surface, k)),
                    );
                }
                self.clip_planes(corners);
            }
        } else if rim.level {
            let cut @ [a, b, c] = rim.plane(surface, 0);
            if self
                .polygon
                .corners()
                .any(|v| a * v.at[0] + b * v.at[1] + c > 0.0)
            {
                self.planes.push(cut);
                self.clip_planes(corners);
            }
        }
    }

    fn clip_planes(&mut self, corners: [[f64; 2]; 4]) {
        Turn::sort(&mut self.order, &self.planes, [0, 1]);
        self.polygon.start(corners);
        for &(turn, i) in &self.order {
            cut_tangent(&mut self.polygon, &self.planes, turn, i);
        }
    }

    fn radius(&self) -> Option<f64> {
        // A reach is the farthest corner of the clipped cell, by
        // its offsets in the dot's own plane. It is read before
        // corners are joined: joining is for outlines, and the
        // corner it drops can be the farthest. Only a sheet is
        // read this way, and it has no rim chords.
        self.polygon
            .corners()
            .map(|corner| {
                let [u, v] = corner.at;
                u * u + v * v
            })
            .reduce(f64::max)
            .map(f64::sqrt)
    }

    fn outline(
        &mut self,
        found: &mut Cells,
        surface: &Tangent,
        neighbours: &[usize],
        border: CellBorder,
        wide: f64,
        slack: f64,
    ) -> Option<()> {
        let Self {
            polygon,
            planes,
            kept,
            ..
        } = self;
        // Cuts through one point leave edges of no length: each point is
        // kept once, with the edge that leaves it.
        let same = |a: [f64; 2], b: [f64; 2]| (a[0] - b[0]).abs().max((a[1] - b[1]).abs()) <= slack;
        kept.clear();
        for corner in polygon.corners() {
            // Only the sheet starts from its real boundary.
            if !matches!(border, CellBorder::Sheet { .. })
                && corner.at[0].abs().max(corner.at[1].abs()) >= wide
            {
                return None;
            }
            match kept.last_mut() {
                Some(last) if same(last.at, corner.at) => last.across = corner.across,
                _ => kept.push(corner),
            }
        }
        while kept.len() > 1 && same(kept[0].at, kept[kept.len() - 1].at) {
            kept.pop();
        }
        // The dot across an edge: the neighbour whose plane made it, and
        // none where a chord of the rim or the frame's border did.
        let named = |by: Option<usize>| by.and_then(|i| neighbours.get(i).copied());
        // Chords along one line cut it more than once: a corner of the
        // border in line with its neighbours is none.
        let straight = |k: usize| {
            // A straight border can be split only where a rim chord cut.
            if planes.len() == neighbours.len() || named(kept[k].across).is_some() {
                return false;
            }
            let (a, b) = (kept[(k + kept.len() - 1) % kept.len()], kept[k]);
            let c = kept[(k + 1) % kept.len()].at;
            let (run, off) = (
                [c[0] - a.at[0], c[1] - a.at[1]],
                [b.at[0] - a.at[0], b.at[1] - a.at[1]],
            );
            let lean = run[0] * off[1] - run[1] * off[0];
            let length = run[0] * run[0] + run[1] * run[1];
            named(a.across).is_none() && lean * lean <= slack * slack * length
        };
        let first = found.corners.len();
        found
            .corners
            .extend((0..kept.len()).filter(|&k| !straight(k)).map(|k| Corner {
                at: surface.world(kept[k]),
                across: named(kept[k].across),
            }));
        if found.corners.len() < first + 3 {
            found.corners.truncate(first);
        }
        found.ends.push(found.corners.len());
        Some(())
    }
}

/// Two unit directions spanning the plane square to the unit vector `up`,
/// the first turning to the second clockwise seen from `up`'s tip.
pub(super) fn tangent(up: Point) -> Option<[Point; 2]> {
    let mut axis = [0.0; 3];
    axis[(0..3).min_by(|&a, &b| up[a].abs().total_cmp(&up[b].abs()))?] = 1.0;
    let across = unit(cross(up, axis))?;
    Some([across, cross(across, up)])
}

fn length(x: Point) -> f64 {
    dot(x, x).sqrt()
}

fn unit(x: Point) -> Option<Point> {
    let length = length(x);
    (length > 0.0 && length.is_finite()).then(|| x.map(|v| v / length))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cover;

    #[test]
    fn a_disk_of_cells_keeps_its_corners_in_the_room_first_taken() {
        use crate::experimental::bend::{Bend, Chart, Form};
        let count = 4096;
        let shares: Vec<_> = (0..count).map(|i| cover::golden(i, count)).collect();
        // The rim's chords: eight times the count's square root.
        let border = 8 * 64 + 1;
        for cap in [0.0, 0.5] {
            let frame = Form::of(Chart::Disk).bent(Bend::Cap, cap).prepare();
            let found = cells(&frame.unwrap(), &shares).unwrap();
            // More than six corners a cell, and no room taken twice.
            let room = 6 * shares.len() + border;
            assert!(found.corners.len() > 6 * shares.len());
            assert_eq!(found.corners.capacity(), room, "cap {cap}");
        }
    }
}
