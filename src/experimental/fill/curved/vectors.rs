//! The tests' comparison for [`super::curved_radii`]: intersect the
//! bisectors in the lift itself. Not a reader of the library: its crossings
//! round, so it is no referee for a cell that two dots a float step from
//! its own both cut. With every cut met it reads 1.2475525093224367 for
//! 1.1851078628778142 on three dots one step apart on a line at curvature
//! 2, where two such cuts cross; a pair of dots a step apart has one cut
//! and no such crossing. Derivation and measured limits:
//! `docs/research/phase/vector-cells.md`.

mod fan;

use super::super::ball::{cross, dot};
use super::super::hull::Neighbours;
use super::{CurvedRadii, Site};
use std::vec::Vec;

type Point = [f64; 3];

/// Uses the hull of [`super::curved_radii`], but no tangent chart, cube
/// faces or circle search: every point is a vector of the lift, held as
/// its offset from the cell's own dot. Returns `None` for invalid input, a
/// lost cell, or a negative curvature at which the rim and its asymptotic
/// cone coincide in the precision of the lift.
#[must_use]
pub fn vector_radii(k: f64, points: &[[f64; 2]]) -> Option<Vec<f64>> {
    radii(k, points, true)
}

/// [`vector_radii`] trusting no turn of the hull's faces, so that every
/// point of a cell meets every one of its cuts: what the reading in turn
/// is checked against.
#[must_use]
pub(in crate::experimental::fill) fn met_by_every_cut(
    k: f64,
    points: &[[f64; 2]],
) -> Option<Vec<f64>> {
    radii(k, points, false)
}

fn radii(k: f64, points: &[[f64; 2]], in_turn: bool) -> Option<Vec<f64>> {
    if !points.is_empty() && k < 0. {
        // wide² - (-k) rim² = 1. If subtracting the exact gap from
        // wide does not change it, the common frame has lost the sheet
        // at the rim. Do not report a finite radius from that frame.
        let [wide, rim] = super::edge(k);
        if wide - 1. / (wide + (-k).sqrt() * rim) == wide {
            return None;
        }
    }
    let cells = CurvedRadii::new(k, points)?;
    let turned = in_turn && cells.near.turned();
    // At zero curvature the addresses are the sites themselves; the
    // hull rescales the unit disk by an exact power of two, never down.
    let lifts = (turned && k != 0.).then(|| {
        cells
            .sites
            .iter()
            .map(|s| fan::Lift::new(k, s.p))
            .collect::<Vec<_>>()
    });
    let mut cuts = Vec::new();
    cells
        .sites
        .iter()
        .enumerate()
        .map(|(at, site)| {
            let turned = turned
                && lifts
                    .as_ref()
                    .is_none_or(|lifts| fan::certified(lifts, at, cells.near.get(at)));
            let neighbours = bordering(&cells.sites, &cells.near, at);
            read(&mut cuts, k, cells.edge, site, neighbours, turned)
        })
        .collect()
}

/// The points no farther from the owner than from `other`: those whose
/// offset `d` from the owner has `n · d <= reach`.
#[derive(Clone, Copy)]
struct Cut<'a> {
    other: &'a Site,
    /// Largest component of the lift difference before dividing out the
    /// address separation. Distant disk addresses can lift to one pole.
    span: f64,
    n: Point,
    /// Half the squared chord to `other`, in the units of `n`.
    reach: f64,
    /// The offset of `other` itself.
    to: Point,
}

impl Cut<'_> {
    fn span([x, y, z]: Point, scale: f64) -> f64 {
        x.abs().max(y.abs()).max(z.abs()) * scale
    }

    fn keeps(self, d: Point) -> bool {
        let size = |v: Point| v.iter().map(|x| x.abs()).sum::<f64>();
        dot(self.n, d) - self.reach <= 64. * f64::EPSILON * (size(self.n) * size(d) + self.reach)
    }

    /// The cut against `flank`'s dot for points of this cut's plane.
    ///
    /// There the owner and this cut's dot are equally far, so a point is
    /// nearer the owner than `flank`'s dot just when it is nearer this
    /// cut's dot than `flank`'s. Of those two planes the one between the
    /// closer pair is taken: two close dots cut the owner's cell almost
    /// alike, and only the plane between the two of them tells on which
    /// side of one a point of the other lies. Measured from the owner, its
    /// reach is half that pair's squared chord and its vector's product
    /// with this cut's dot.
    fn beside(self, flank: Self, k: f64) -> Self {
        if let Some((delta @ [x, y, z], square, apart, _)) = self.other.offset(k, flank.other) {
            let span = Self::span(delta, apart);
            if span < flank.span {
                let n = [x, y, -z];
                return Self {
                    span,
                    n,
                    reach: 0.5 * square * apart + dot(n, self.to),
                    ..flank
                };
            }
        }
        flank
    }

    /// The edge this cut shares with `next`, which follows it about the
    /// owner, and the surface's points on that edge's line.
    ///
    /// The line is where the owner and the two other dots are equally
    /// far: it lies on the three planes that part the three pairs, and any
    /// two give it. Before scaling, the three lift differences sum to
    /// zero. Keep the two shortest in that frame: inferring a tiny
    /// difference from two long planes would lose their relative angle.
    /// The line passes through the lift's origin, and the edge is its
    /// half along `next.n × n`.
    fn planes(self, next: Self, k: f64) -> (Self, Self, Point, bool) {
        let forward = next.span < self.span;
        let near = if forward { next } else { self };
        let far = near.beside(if forward { self } else { next }, k);
        // The point of both planes nearest the owner, and the line's ray.
        let ray = cross(near.n, far.n);
        (near, far, ray, forward)
    }

    fn edge(self, next: Self, k: f64) -> Point {
        let (_, _, ray, forward) = self.planes(next, k);
        if forward { ray } else { ray.map(|v| -v) }
    }

    fn corners(self, next: Self, k: f64, owner: Point) -> [Option<Point>; 2] {
        let (near, far, ray, _) = self.planes(next, k);
        let (a, b) = (cross(far.n, ray), cross(ray, near.n));
        let foot = [0, 1, 2].map(|i| (near.reach * a[i] + far.reach * b[i]) / dot(ray, ray));
        let form = |u: Point, v: Point| u[2] * v[2] + k * (u[0] * v[0] + u[1] * v[1]);
        // C² + k |X|² = 1 holds at the owner, so along the line it is
        // a quadratic with a small constant term for a nearby corner.
        roots(
            form(ray, ray),
            form(owner, ray) + form(foot, ray),
            2. * form(owner, foot) + form(foot, foot),
        )
        .map(|t| t.map(|t| [0, 1, 2].map(|i| foot[i] + t * ray[i])))
    }
}

/// The finite roots of `a t² + 2 b t + c`, neither from a difference of
/// nearly equal terms.
fn roots(a: f64, b: f64, c: f64) -> [Option<f64>; 2] {
    let square = b * b - a * c;
    if square.is_nan() || square < 0. {
        return [None; 2];
    }
    let q = -(b + square.sqrt().copysign(b));
    [c / q, q / a].map(|t| t.is_finite().then_some(t))
}

fn lift(site: &Site) -> Point {
    [site.p[0] * site.mu, site.p[1] * site.mu, site.c]
}

/// The farthest point of the cell of `site` among `others`.
///
/// Three or more `others` in the turn of the hull's faces about the dot,
/// if `turned`, are the sides of the cell's cone in order. Each shares an
/// edge with the next, whose half is known from the turn alone, and a
/// point of one cut is in the cell if the cuts before and after keep it
/// and it lies along one of that cut's two edges: a side between two
/// edges that coincide is only their ray, not its whole line. Otherwise
/// no order is used: every pair of cuts offers its corners, and a point is
/// offered only if every cut keeps it.
fn read<'a>(
    cuts: &mut Vec<Cut<'a>>,
    k: f64,
    [wide, rim]: [f64; 2],
    site: &Site,
    others: impl Iterator<Item = &'a Site>,
    turned: bool,
) -> Option<f64> {
    let owner = lift(site);
    prepare_cuts(cuts, k, site, others);
    let cuts = &cuts[..];
    let mut best = 0.0_f64;
    let mut offer = |d: Point, among: &[Cut], edges: &[Point]| {
        if let Some(reach) = candidate(site, k, owner, d, among, edges) {
            best = best.max(reach);
        }
    };
    let from_owner = |h: Point| [0, 1, 2].map(|i| h[i] - owner[i]);
    offer_ends(site, k, [wide, rim], owner, cuts, &mut offer);
    // The rim is the circle |X| = rim at C = wide: above the owner by
    // -k gap / 2, and beyond its own |X|² by gap (2 - k (1/2 + y)) / 2.
    let up = -0.5 * k * site.gap;
    let beyond = 0.5 * site.gap * (2. - k * (0.5 + site.y));
    let count = cuts.len();
    let turned = turned && count > 2;
    let mut face_reach = 0.0_f64;
    let mut edges = [[0.; 3]; 2];
    if turned {
        edges[1] = cuts[count - 1].edge(cuts[0], k);
    }
    for (at, &cut) in cuts.iter().enumerate() {
        let flanks;
        let (among, between) = if turned {
            let [before, next] = [count - 1, 1].map(|by| cuts[(at + by) % count]);
            edges = [edges[1], cut.edge(next, k)];
            // This reader refuses the deep regime before building cuts.
            // Among a certified turn these are the defining sites of
            // the outward face; neither its corner nor its two roots
            // need be reconstructed in the comparison reader's frame.
            let face = [site, cut.other, next.other].map(|s| (s.p, s.mu));
            if let Some(reach) = super::super::hull::face::reach(k, face, false) {
                face_reach = face_reach.max(reach);
            }
            flanks = [cut.beside(before, k), cut.beside(next, k)];
            (&flanks[..], &edges[..])
        } else {
            for &next in &cuts[at + 1..] {
                for d in cut.corners(next, k, owner).into_iter().flatten() {
                    offer(d, cuts, &[]);
                }
            }
            (cuts, &edges[..0])
        };
        for d in rim_crossings(cut, owner, up, beyond) {
            offer(d, among, between);
        }
        if k > 0. {
            let far = stationary(cut.n, k, owner)?;
            if far[2] >= wide {
                offer(from_owner(far), among, between);
            }
        }
    }
    let reach = best.sqrt().max(face_reach);
    (reach > 0. && reach.is_finite()).then_some(reach)
}

fn prepare_cuts<'a>(
    cuts: &mut Vec<Cut<'a>>,
    k: f64,
    site: &Site,
    others: impl Iterator<Item = &'a Site>,
) {
    cuts.clear();
    cuts.extend(others.filter_map(|other| {
        let (delta, square, scale, _) = site.offset(k, other)?;
        Some(Cut {
            other,
            span: Cut::span(delta, scale),
            n: [delta[0], delta[1], -delta[2]],
            reach: 0.5 * square * scale,
            to: [delta[0], delta[1], -k * delta[2]].map(|v| v * scale),
        })
    }));
}

// `d` is the offset of (X, 1-k*y) from the owner's. The height y rises by
// (2 X·dX + |dX|² - y dC) / (1 + C) on the upper branch, and by -dC/k
// on the lower, where k>0. A point is taken if it lies along one of
// `edges`, or there are none, inside the rim, and `among` keep it.
fn candidate(
    site: &Site,
    k: f64,
    owner: Point,
    d: Point,
    among: &[Cut<'_>],
    edges: &[Point],
) -> Option<f64> {
    let h = [0, 1, 2].map(|i| owner[i] + d[i]);
    let c = h[2];
    if k <= 0. && c <= 0. {
        return None; // The other sheet.
    }
    let across = d[0] * d[0] + d[1] * d[1];
    let rise = if c >= 0. {
        (2. * (owner[0] * d[0] + owner[1] * d[1]) + across - site.y * d[2]) / (1. + c)
    } else {
        -d[2] / k
    };
    ((edges.is_empty() || edges.iter().any(|&edge| dot(h, edge) > 0.))
        && rise <= 0.5 * site.gap + 128. * f64::EPSILON
        && among.iter().all(|cut| cut.keeps(d)))
    .then(|| k.mul_add(rise * rise, across))
}

fn offer_ends(
    site: &Site,
    k: f64,
    [wide, rim]: [f64; 2],
    owner: Point,
    cuts: &[Cut<'_>],
    mut offer: impl FnMut(Point, &[Cut<'_>], &[Point]),
) {
    let far = [-site.out[0] * rim, -site.out[1] * rim, wide];
    // At the far rim point the absolute lift is known. Test its plane
    // without subtracting the owner: a nearly vertical normal can have
    // a tiny but decisive horizontal component on the equator.
    if cuts.iter().all(|cut| {
        let terms = [0, 1, 2].map(|i| cut.n[i] * far[i]);
        terms.iter().sum::<f64>() <= 8. * f64::EPSILON * terms.map(f64::abs).iter().sum::<f64>()
    }) {
        offer([0, 1, 2].map(|i| far[i] - owner[i]), &[], &[]);
    }
    // Every distinct site is closer to the owner's antipode than the owner.
    if k > 0. && cuts.is_empty() && -owner[2] >= wide {
        offer(owner.map(|v| -2. * v), cuts, &[]);
    }
}

fn rim_crossings(cut: Cut<'_>, owner: Point, up: f64, beyond: f64) -> impl Iterator<Item = Point> {
    let n = cut.n;
    // The cut's plane meets the rim's on a line, and that the circle.
    let square = n[0] * n[0] + n[1] * n[1];
    let level = (cut.reach - n[2] * up) / square;
    let foot = [n[0] * level, n[1] * level];
    let crossings = roots(
        square,
        owner[1] * n[0] - owner[0] * n[1],
        foot[0] * foot[0] + foot[1] * foot[1] + 2. * (owner[0] * foot[0] + owner[1] * foot[1])
            - beyond,
    );
    crossings
        .into_iter()
        .flatten()
        .map(move |t| [foot[0] - t * n[1], foot[1] + t * n[0], up])
}

fn stationary(n: Point, k: f64, owner: Point) -> Option<Point> {
    // In spherical units the far stationary direction on an edge
    // is the negative projection of its owner into that plane.
    let root = k.sqrt();
    let u = [root * owner[0], root * owner[1], owner[2]];
    let e = [n[0], n[1], root * n[2]];
    let mut ray = cross(e, cross(e, u));
    if ray == [0.; 3] {
        let thin = (0..3).min_by(|&a, &b| e[a].abs().total_cmp(&e[b].abs()))?;
        let mut axis = [0.; 3];
        axis[thin] = 1.;
        ray = cross(e, axis);
    }
    let length = ray[0].hypot(ray[1]).hypot(ray[2]);
    Some([
        ray[0] / length / root,
        ray[1] / length / root,
        ray[2] / length,
    ])
}

/// The sites whose bisectors may border the cell of site `at`.
fn bordering<'a>(
    sites: &'a [Site],
    near: &'a Neighbours,
    at: usize,
) -> impl Iterator<Item = &'a Site> + Clone {
    near.get(at).iter().map(|&other| &sites[other])
}

impl Site {
    /// Lift difference (dx, dy), squared chord, address separation and
    /// sideways lift difference. The differences are per separation and
    /// the squared chord per squared separation.
    fn offset(&self, k: f64, other: &Self) -> Option<(Point, f64, f64, f64)> {
        let sum = self.mu + other.mu;
        if sum == 0.0 {
            return None; // Both at the closed pole.
        }
        let raw = [0, 1].map(|i| other.p[i] - self.p[i]);
        let scale = raw[0].abs().max(raw[1].abs());
        if scale == 0.0 {
            return None;
        }
        // Divide the whole bisector by the separation *before* squaring.
        // Its linear coefficients then remain of order one, and its
        // offset is of order separation rather than separation squared.
        let dp = raw.map(|v| v / scale);
        let mid = [0, 1].map(|i| 0.5 * (other.p[i] + self.p[i]));
        let (a, b) = (mid[0] * dp[0], mid[1] * dp[1]);
        // Use the nearer height origin when a subtraction of the rim gaps
        // has smaller operands than the terms of the midpoint dot product.
        let dy = if self.gap.max(other.gap) < scale * (a.abs() + b.abs()) {
            0.5 * ((self.gap - other.gap) / scale)
        } else {
            a + b
        };
        // Difference of the squares mu² = 1 - ky/2.
        let dm = -0.5 * k * dy / sum;
        let chord = [0, 1].map(|i| 0.5 * sum * dp[i] - mid[i] * dm);
        let square = chord[0] * chord[0] + chord[1] * chord[1];
        let (dx, around) = if self.c.abs() < 0.5 {
            // Around the equator both horizontal components can be much
            // smaller than the meridional separation. X_i · dX - C_i dy
            // = -D²/2 fixes the radial component; p × (q-p) fixes the
            // sideways component before normalising either vector.
            let radial = self.c.mul_add(dy, -0.5 * square * scale) / self.s;
            let v = if scale < other.p[0].abs().max(other.p[1].abs()) {
                raw
            } else {
                other.p
            };
            let b = self.p[1] * v[0];
            let det = self.p[0].mul_add(v[1], -b) - self.p[1].mul_add(v[0], -b);
            let around = (det / scale) * (other.mu * self.mu / self.s);
            (
                [
                    self.out[0].mul_add(radial, -self.out[1] * around),
                    self.out[1].mul_add(radial, self.out[0] * around),
                ],
                around,
            )
        } else {
            // Across p the lift difference is just mu_q times the address
            // difference. Do not recover that small lean from a rounded
            // lift dominated by the radial part near the closing pole.
            // The addresses are in the unit disk. This exact common shift
            // makes even a one-step displacement normal without rounding
            // each component to a unit direction before the subtraction.
            const SHIFT: f64 = f64::from_bits((1023 + 512) << 52);
            let [x, y] = raw.map(|v| v * SHIFT);
            let across = self.out[0] * y - self.out[1] * x;
            (
                [0, 1].map(|i| 0.5 * sum * dp[i] + mid[i] * dm),
                other.mu * (across / (scale * SHIFT)),
            )
        };
        Some(([dx[0], dx[1], dy], square, scale, around))
    }
}
