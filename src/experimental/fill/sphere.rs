use super::ball::{cross, dot, sub};
use super::cells::{Flat, cut_square, cut_tangent, tangent};
use super::hull::Neighbours;
use super::{Round, Turn, Vertex};
use std::{vec, vec::Vec};

type Point = [f64; 3];

/// For each site on the unit sphere, the straight-line distance to the
/// farthest point of its share: the part of the sphere no farther from it
/// than from any other site. In exact geometry this is the least radius
/// about the site that covers its share. The rounded readings do not
/// certify coverage.
/// A site stands for the direction it gives, so every site owns at least its
/// own point and none gets zero. The reader groups neighbouring directions
/// within sixteen units in the last place of one; this convention does not
/// prove exact coincidence. Lengths are in unit-sphere lengths; see the
/// [numerical contract](crate::experimental::fill#numerical-contract). A site
/// at the centre or with a nonfinite coordinate gives `None`, and no sites
/// give an empty vector.
///
/// A rigid motion of sites and sphere preserves the geometric chord. Reading
/// it again need not preserve its bits, even for an exact axis swap: the
/// three squares in a direction's normalization are added in axis order.
///
/// Measured on 4,096 plastic sites (first share longitude, second share
/// height): swapping `y` and `z` changed owner 1965's chord by 17 ulp.
/// The corner did not change neighbours. Independently, at 85 decimal
/// digits, normalizing the input directions and intersecting the bisectors
/// to sites 3862 and 2581 gives chord `0.04784983739471025509`; the next
/// corner reaches only `0.04694586762613518`. The original reading rounds
/// 9 ulp above the reference rounded to binary64, the swapped one 8 below.
/// Swapping the already normalized directions in that corner calculation
/// preserves its bits. Renormalizing site 3862 in swapped order changes its
/// scaled length by one ulp and suffices to reproduce the entire difference.
/// These are measurements of one cell, not bounds on the reader.
///
/// A share inside the open half sphere about its site is the central
/// projection of the site's cell in the outline reading
/// [`cells`](super::cells()) on a sphere, so its reach is that cell's
/// farthest corner lifted back to the sphere. With few sites, or all to one
/// side, a share can reach past that half sphere and its cell is unbounded.
/// Each face of the cube about the sphere sees such a share as a bounded
/// polygon, and its reach is the farthest of those polygons' corners and of
/// the points along their edges farthest from the site: two for one site,
/// the square root of two for each of two opposite sites.
///
/// Measured: for site `i` of `n` at height `1 - (2i + 1) / n` and the
/// golden turn of `i`, the largest reach in spacings `sqrt(4 pi / n)` is
/// 0.7694, 0.7695 and 0.7696 at 1,000, 4,096 and 32,768 sites. Replay:
/// `cargo test --release --features experimental --lib the_largest_golden_reach -- --ignored`.
///
/// ```
/// use morph::experimental::fill::sphere_radii;
///
/// // Six sites at the ends of the axes: each share's farthest points lie
/// // toward the cube's corners.
/// let axes = [
///     [1.0, 0.0, 0.0],
///     [-1.0, 0.0, 0.0],
///     [0.0, 1.0, 0.0],
///     [0.0, -1.0, 0.0],
///     [0.0, 0.0, 1.0],
///     [0.0, 0.0, -1.0],
/// ];
/// let reach = (2.0 - 2.0 / 3.0_f64.sqrt()).sqrt();
/// let found = sphere_radii(&axes).unwrap();
/// assert!(found.iter().all(|r| (r - reach).abs() <= 1e-12));
/// ```
#[must_use]
pub fn sphere_radii(points: &[Point]) -> Option<Vec<f64>> {
    let mut found = vec![0.0; points.len()];
    for (at, reach) in SphereRadii::new(points)? {
        found[at] = reach;
    }
    Some(found)
}

/// [`sphere_radii`] with every share cut by every other site rather than
/// by its hull neighbours.
#[cfg(test)]
pub(super) fn met_by_every_site(points: &[Point]) -> Option<Vec<f64>> {
    let mut shares = SphereRadii::new(points)?;
    shares.near = Neighbours::every(points.len());
    let mut found = vec![0.0; points.len()];
    for (at, reach) in shares {
        found[at] = reach;
    }
    Some(found)
}

/// [`sphere_radii`] read a cell at a time. Each step gives one site's place
/// among the points and its reach, in the order given, so a reader can stop
/// between cells, or keep only what it wants of them, as the largest.
///
/// A share is cut by the sites that share an edge with its own on the
/// convex hull of the sites: the plane midway between two sites passes
/// through the centre, so the sites nearer one than the other are those on
/// one side of it, however the sites gather. The hull's side tests are
/// exact for the projected addresses computed from the first site. A
/// share inside the half sphere about its site is read in the site's
/// tangent plane; one reaching farther, on the faces of the cube about the
/// sphere.
pub struct SphereRadii {
    sites: Vec<Point>,
    near: Neighbours,
    /// How many of `sites` have been read.
    done: usize,
    /// The site a share last met each site for.
    met: Vec<usize>,
    /// The sites that border a share, each with its distance squared.
    by: Vec<(f64, usize)>,
    twins: Vec<usize>,
    /// The planes midway to them in the site's tangent plane, and their
    /// places in the order of their turns there.
    cuts: Vec<Point>,
    order: Vec<(Turn, usize)>,
    round: Round<Flat>,
}

/// A share whose polygon in its site's tangent plane reaches this far from
/// the site, in unit-sphere lengths, may reach past the half sphere.
const WIDE: f64 = 8.0;

impl SphereRadii {
    /// The shares of `points`, none read yet; `None` for a site at the
    /// centre or with a nonfinite coordinate.
    pub fn new(points: &[Point]) -> Option<Self> {
        let sites = (points.iter())
            .map(|&p| direction(p))
            .collect::<Option<Vec<_>>>()?;
        Some(Self {
            near: Neighbours::on_sphere(&sites, [0.0; 3]),
            met: vec![usize::MAX; sites.len()],
            sites,
            done: 0,
            by: Vec::new(),
            twins: Vec::new(),
            cuts: Vec::new(),
            order: Vec::new(),
            round: Round::default(),
        })
    }
}

impl Iterator for SphereRadii {
    /// A site's place among the points given, and its reach.
    type Item = (usize, f64);

    fn next(&mut self) -> Option<Self::Item> {
        let Self {
            sites,
            near,
            done,
            met,
            by,
            twins,
            cuts,
            order,
            round,
        } = self;
        let at = *done;
        let &p = sites.get(at)?;
        *done += 1;
        // Sites a rounding apart are one site: their share is bordered by
        // the neighbours of each of them.
        by.clear();
        twins.clear();
        twins.push(at);
        met[at] = at;
        while let Some(twin) = twins.pop() {
            for &q in near.get(twin) {
                if met[q] == at {
                    continue;
                }
                met[q] = at;
                let d = sub(sites[q], p);
                let square = dot(d, d);
                if square <= TWIN {
                    twins.push(q);
                } else {
                    by.push((square, q));
                }
            }
        }
        // A unit direction always has a tangent plane.
        let [e1, e2] = tangent(p)?;
        // The plane midway to `q` meets the tangent plane in a line.
        cuts.clear();
        cuts.extend(by.iter().map(|&(square, q)| {
            let d = sub(sites[q], p);
            [dot(d, e1), dot(d, e2), -square / 2.0]
        }));
        Turn::sort(order, cuts, [0, 1]);
        round.start(FACE.map(|p| p.map(|v| v * WIDE)));
        for &(turn, at) in order.iter() {
            cut_tangent(round, cuts, turn, at);
        }
        let open = round.corners().any(|c| {
            let [u, v] = c.at();
            u.abs().max(v.abs()) >= WIDE
        });
        let reach = if open {
            around(sites, by, p, [e1, e2], cuts)
        } else {
            lifted(
                (round.corners())
                    .map(|c| {
                        let [u, v] = c.at();
                        u * u + v * v
                    })
                    .fold(0.0, f64::max),
            )
        };
        Some((at, reach))
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        let left = self.sites.len() - self.done;
        (left, Some(left))
    }
}

impl ExactSizeIterator for SphereRadii {}

/// The square of the distance, in unit-sphere lengths, within which two
/// sites' directions differ by rounding alone: sixteen units in the last
/// place of one.
const TWIN: f64 = (16.0 * f64::EPSILON) * (16.0 * f64::EPSILON);

/// The unit vector along `p`, if it has a direction.
fn direction(p: Point) -> Option<Point> {
    if !p.iter().all(|v| v.is_finite()) {
        return None;
    }
    let scale = p.iter().fold(0.0_f64, |most, v| most.max(v.abs()));
    if scale == 0.0 {
        return None;
    }
    let p = p.map(|v| v / scale);
    let length = dot(p, p).sqrt();
    Some(p.map(|v| v / length))
}

/// The chord from a site to the sphere's point seen through the point of
/// its tangent plane whose distance from it, squared, is `squared`:
/// `2 - 2 / sqrt(1 + squared)` under the root, kept exact for small cells.
fn lifted(squared: f64) -> f64 {
    let root = (1.0 + squared).sqrt();
    (2.0 * squared / (root * (root + 1.0))).sqrt()
}

/// Corners of a cube face's polygon this near, in the face's own
/// coordinates, are one corner.
const SAME: f64 = 1.0 / (1_u64 << 48) as f64;

/// The chord from `p` to the farthest point of its share, read on the six
/// faces of the cube about the sphere. On each face the share is the face's
/// square cut by the plane midway to each of the sites `by`, which hold
/// every site that borders the share. Away from the point opposite `p`,
/// which only a lone site's share holds, the farthest point lies on the
/// share's border: a corner of some face's polygon, or the point of one of
/// its edges where the great circle through them leans farthest from `p`.
pub(super) fn around(
    sites: &[Point],
    by: &[(f64, usize)],
    p: Point,
    [e1, e2]: [Point; 2],
    cuts: &mut Vec<Point>,
) -> f64 {
    // Use cube axes e1, e2, p. The normal q - p to the bisector has
    // component (q - p)·p = -|q - p|²/2 for unit sites. Computing it from
    // the chord keeps the tilt even if their radial coordinates round equal.
    cuts.clear();
    cuts.extend(by.iter().filter_map(|&(square, q)| {
        let d = sub(sites[q], p);
        (square > TWIN).then(|| [dot(d, e1), dot(d, e2), -0.5 * square])
    }));
    if cuts.is_empty() {
        return 2.0;
    }
    // The greatest squared chord from `p` to a point of the share. To the
    // sphere's point along `y` it is `2 - 2 y_z / |y|`, kept exact near `p`.
    let mut most = 0.0_f64;
    let chord = |y: Point| {
        let length = dot(y, y).sqrt();
        if y[2] > 0.0 {
            2.0 * (y[0] * y[0] + y[1] * y[1]) / (length * (length + y[2]))
        } else {
            2.0 - 2.0 * y[2] / length
        }
    };
    Cube::default().walk(
        cuts,
        None,
        |_, _| None,
        |a, b| {
            most = most.max(chord(a));
            // The great circle through `a` and `b` leans farthest from
            // `p` opposite `p`'s shadow `s` on its plane, at the cosine
            // minus the shadow's length. Square to `p` the shadow is
            // rounding, its direction anywhere and its length nothing.
            let n = cross(a, b);
            let square = dot(n, n);
            let s = sub([0., 0., 1.], n.map(|v| v * (n[2] / square)));
            if square > 0.0 && dot(cross(s, a), n) >= 0.0 && dot(cross(b, s), n) >= 0.0 {
                most = most.max(2.0 + 2.0 * dot(s, s).sqrt());
            }
        },
    );
    most.sqrt()
}

/// A face of the cube with corners at plus and minus one, in its own two
/// coordinates, anticlockwise.
pub(super) const FACE: [[f64; 2]; 4] = [[-1.0, -1.0], [1.0, -1.0], [1.0, 1.0], [-1.0, 1.0]];

/// Room to walk a cone's border on the faces of the cube about it.
#[derive(Default)]
pub(super) struct Cube {
    face: Round<Flat>,
    /// The cuts in the order of their turns on a face.
    order: Vec<(Turn, usize)>,
    kept: Vec<[f64; 2]>,
}

impl Cube {
    /// Walks the border of a cone about the origin on the six faces of the
    /// cube about it. The cone holds the points whose product with each of
    /// `cuts` is not positive. On each face it is the face's square cut by
    /// each of them, in the order of their turns there, each corner placed
    /// where its two lines meet, and `edge` gets every edge of that
    /// polygon: its two ends in order. `rest(first, second)`, where it
    /// gives one, stands for cut `second` on the plane of cut `first`, as
    /// [`cut_square`] has it of lines. A caller that has already cut the
    /// `tangent` face (`z = 1`) has its corners walked as they stand
    /// rather than cut again.
    pub(super) fn walk(
        &mut self,
        cuts: &[Point],
        tangent: Option<&Round<Flat>>,
        rest: impl Fn(usize, usize) -> Option<Point>,
        mut edge: impl FnMut(Point, Point),
    ) {
        let Self { face, order, kept } = self;
        for axis in 0..3 {
            let across = [(axis + 1) % 3, (axis + 2) % 3];
            Turn::sort(order, cuts, across);
            for side in [-1.0, 1.0] {
                let lift = |[u, v]: [f64; 2]| {
                    let mut y = [0.0; 3];
                    y[axis] = side;
                    y[across[0]] = u;
                    y[across[1]] = v;
                    y
                };
                if axis == 2
                    && side == 1.0
                    && let Some(tangent) = tangent
                {
                    let corners = tangent.corners();
                    for (a, b) in corners.clone().zip(corners.cycle().skip(1)) {
                        edge(lift(a.at()), lift(b.at()));
                    }
                    continue;
                }
                face.start(FACE);
                // A cut's line on this face. Read from the cut itself, a
                // corner keeps a lean far smaller than the face.
                let on =
                    |toward: Point| [toward[across[0]], toward[across[1]], side * toward[axis]];
                for &(turn, index) in order.iter() {
                    cut_square(
                        face,
                        turn,
                        index,
                        |index| on(cuts[index]),
                        |first, second| rest(first, second).map(on),
                    );
                }
                // A cut through a corner takes it off and leaves two a
                // rounding apart. Sites on one great circle cut every
                // share through that circle's two poles. The first of
                // such corners stands for them all.
                let one =
                    |a: [f64; 2], b: [f64; 2]| (a[0] - b[0]).abs().max((a[1] - b[1]).abs()) <= SAME;
                kept.clear();
                for at in face.corners().map(Vertex::at) {
                    if !kept.last().is_some_and(|&last| one(last, at)) {
                        kept.push(at);
                    }
                }
                if kept.len() > 1 && one(kept[0], kept[kept.len() - 1]) {
                    kept.pop();
                }
                for (k, &a) in kept.iter().enumerate() {
                    edge(lift(a), lift(kept[(k + 1) % kept.len()]));
                }
            }
        }
    }
}
