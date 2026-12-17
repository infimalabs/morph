use super::super::{SQUARE, Vertex, cells::Flat, clip_with_crossing, outer_offset};
use super::{Point, cross, dot, sub};
use std::vec::Vec;

fn max_abs(x: Point) -> f64 {
    x[0].abs().max(x[1].abs()).max(x[2].abs())
}

/// Whether a site's cell is read about the site: it lies in the cube of
/// half-width 2. A site outside is read about the ball's centre.
pub(super) fn in_cube(p: Point) -> bool {
    max_abs(p) <= 2.
}

/// One less the squared length of `p`, to its own last digit however near
/// the sphere `p` lies: each square is taken with what its rounding drops,
/// and the sum with what its additions drop.
fn gap(p: Point) -> f64 {
    let (mut sum, mut low) = (1.0_f64, 0.0_f64);
    for x in p {
        let square = x * x;
        let next = sum - square;
        let back = next - sum;
        low += (sum - (next - back)) - (square + back) - x.mul_add(x, -square);
        sum = next;
    }
    sum + low
}

/// A neighbour nearer than this has a squared distance outside binary64:
/// its cell is read with every length about the site `ZOOM` times larger.
const FINE: f64 = 1e-150;
const ZOOM: i32 = 600;

/// The bisector between a site and a neighbour.
#[derive(Clone, Copy)]
struct Plane {
    /// The unit direction from the site to the neighbour.
    n: Point,
    /// Where the plane lies along `n`. For a site [`in_cube`], the largest
    /// coordinate of the offset to the neighbour: the plane is
    /// `at * len / 2` from the site, and the two are kept apart because
    /// the least spacings cannot be multiplied before they are scaled up.
    /// For a site outside, [`outer_offset`]: the plane is `at / len` from
    /// the ball's centre.
    at: f64,
    /// The offset's length in units of its largest coordinate.
    len: f64,
}
impl Plane {
    fn between(p: Point, q: Point) -> Option<Self> {
        if p == q {
            return None;
        }
        let mut d = sub(q, p);
        let half = !max_abs(d).is_finite();
        if half {
            d = [0, 1, 2].map(|i| q[i] * 0.5 - p[i] * 0.5);
        }
        let scale = max_abs(d);
        let d = d.map(|v| v / scale);
        let len = dot(d, d).sqrt();
        let n = d.map(|v| v / len);
        let at = if in_cube(p) {
            scale
        } else {
            outer_offset(p, q, scale, half)[0]
        };
        Some(Self { n, at, len })
    }
}

/// Two unit directions across `n` and each other. Duff et al., "Building
/// an Orthonormal Basis, Revisited", JCGT 6 (2017).
fn basis(n: Point) -> [Point; 2] {
    let sign = 1.0_f64.copysign(n[2]);
    let a = -1. / (sign + n[2]);
    let b = n[0] * n[1] * a;
    [
        [1. + sign * n[0] * n[0] * a, sign * b, -sign * n[0]],
        [b, sign + n[1] * n[1] * a, -n[1]],
    ]
}

/// `p × d / |d|`. Subtract the products *before* rounding `d` to a
/// unit normal: when the site lies nearly along `d`, the whole cap can
/// be smaller than the error of that normalization relative to the site.
fn transverse(p: Point, d: Point, scale: f64, len: f64) -> Point {
    // Rescaling by a power of two keeps the determinant products in
    // range without independently rounding the components of `d`.
    let binade = f64::from_bits(scale.to_bits() & 0x7ff0_0000_0000_0000).max(f64::MIN_POSITIVE);
    let d = d.map(|x| x / binade);
    let length = (scale / binade) * len;
    [0, 1, 2].map(|i| {
        let (j, k) = ((i + 1) % 3, (i + 2) % 3);
        let product = p[k] * d[j];
        (p[j].mul_add(d[k], -product) - p[k].mul_add(d[j], -product)) / length
    })
}

/// A plane as its cell is read.
#[derive(Clone, Copy)]
struct Side {
    n: Point,
    /// The plane's distance along `n` from where the cell is read about,
    /// in the cell's unit of length.
    off: f64,
    /// The squared radius of the disk the sphere cuts from the plane;
    /// negative where the plane misses the ball.
    rim: f64,
    /// The squared distance from the ball's centre, less one, of the foot
    /// of the perpendicular to the plane from where the cell is read about.
    foot: f64,
    /// Projection of the site in the two face directions.
    across: [f64; 2],
}

#[derive(Default)]
pub(super) struct Cell {
    sides: Vec<Side>,
    /// The lines that have cut the face being read.
    lines: Vec<Point>,
    polygon: Vec<Flat>,
    spare: Vec<Flat>,
}
impl Cell {
    /// The farthest distance from `p` to the part of the closed unit ball on
    /// `p`'s side of every plane.
    ///
    /// A site [`in_cube`] is read about itself. Each plane is held by its
    /// distance from the site, which is half the distance to the neighbour
    /// and loses nothing however close the two are. The sphere is held by
    /// how far inside it the site lies, from [`gap`]. So a cell far smaller
    /// than the ball, and a site nearer the sphere than its coordinates
    /// round, keep every digit of their size: read about the ball's centre,
    /// both would round away. A site outside the cube is read about the
    /// centre, where the part of the ball it owns is of the ball's size.
    ///
    /// On each plane the sphere cuts a disk. The other planes cut the disk
    /// to a polygon whose corners are each the crossing of two of their
    /// lines, not a point carried along an edge from corners far off. The
    /// cell reaches farthest at a corner, where an edge crosses the rim, at
    /// the rim's point farthest from the site, or at the ball's far end.
    pub(super) fn radius(&mut self, p: Point, sites: impl Iterator<Item = Point>) -> f64 {
        let sides = &mut self.sides;
        let scale = max_abs(p).max(1.);
        let site = p.map(|v| v / scale);
        let len = dot(site, site).sqrt();
        let size = scale * len;
        // The ball's far end from the site, from the ball's centre.
        let away = if len > 0. {
            site.map(|v| -v / len)
        } else {
            [1., 0., 0.]
        };
        let near = in_cube(p);
        let mut zoom = 1.;
        let gap = if near { gap(p) } else { 0. };
        // How far inside the sphere the site lies.
        let depth = gap / (1. + size);
        sides.clear();
        // Whether the ball's far end is the site's.
        let mut whole = true;
        for q in sites {
            let Some(Plane { n, at, len }) = Plane::between(p, q) else {
                continue;
            };
            if !near {
                let h = at / len;
                if h < -1. {
                    return 0.;
                }
                whole &= dot(n, away) <= h;
                let rim = (1. - h) * (1. + h);
                sides.push(Side {
                    n,
                    off: h,
                    rim,
                    foot: -rim,
                    across: basis(n).map(|e| dot(site, e)),
                });
                continue;
            }
            if at < FINE && zoom == 1. {
                zoom = 2.0_f64.powi(ZOOM);
                for side in &mut *sides {
                    side.off *= zoom;
                }
            }
            let t = at * len * 0.5;
            let along = dot(p, n);
            // The plane lies at `h` from the ball's centre. One more and
            // one less than that say what the sphere leaves of it.
            let h = along + t;
            let about_site = t * (t + 2. * along) - gap;
            let axes = basis(n);
            let (low, high, foot, projected) = if h.abs() <= 0.75 {
                (1. + h, 1. - h, about_site, axes.map(|e| dot(p, e)))
            } else {
                // Near the sphere each is taken from its small parts: the
                // site's length less its part along `n` is its squared part
                // across `n` over their sum.
                let tangent = transverse(p, sub(q, p), at, len);
                let across = dot(tangent, tangent);
                let (low, high) = if along < 0. {
                    (depth + across / (size - along) + t, 1. - h)
                } else if size > 0. {
                    (1. + h, depth + across / (size + along) - t)
                } else {
                    (1. + h, 1. - h)
                };
                // The foot's squared length less one, by whichever sum has
                // the smaller terms: about the site, or about the disk's
                // centre.
                let rim = low * high;
                let foot = if across + rim.abs() < t * t + 2. * t * along.abs() + gap.abs() {
                    across - rim
                } else {
                    about_site
                };
                // p × n = (p·v)u − (p·u)v. Project this small vector
                // rather than subtracting nearly equal terms of p again.
                (
                    low,
                    high,
                    foot,
                    [-dot(tangent, axes[1]), dot(tangent, axes[0])],
                )
            };
            if low < 0. {
                return 0.;
            }
            // The ball lies wholly on the site's side.
            if high < 0. {
                continue;
            }
            whole &= dot(n, away) - along <= t;
            let rim = low * high;
            sides.push(Side {
                n,
                off: zoom * at * (0.5 * len),
                rim,
                foot,
                across: projected,
            });
        }
        if whole {
            return size + 1.;
        }
        self.cut_faces(site, scale, near, zoom)
    }

    fn cut_faces(&mut self, site: Point, scale: f64, near: bool, zoom: f64) -> f64 {
        let view = View {
            site,
            scale,
            near,
            zoom,
        };
        let mut best = 0.0_f64;
        for i in 0..self.sides.len() {
            let side = self.sides[i];
            if side.rim < 0. {
                continue;
            }
            let rim = side.rim.sqrt();
            let axes = basis(side.n);
            // The face is read from the site's foot or, for an outside
            // site, from the centre of the disk.
            let from = if near { side.across } else { [0.; 2] };
            if self.clip_face(i, axes, from, rim, zoom) {
                best = best.max(side.reach(&self.polygon, axes, from, rim, &view));
            }
        }
        if !near {
            scale * best.sqrt()
        } else if zoom != 1. {
            best / zoom
        } else {
            best.sqrt()
        }
    }

    fn clip_face(
        &mut self,
        i: usize,
        [u, v]: [Point; 2],
        from: [f64; 2],
        rim: f64,
        zoom: f64,
    ) -> bool {
        let Side { n, off, .. } = self.sides[i];
        let Self {
            sides,
            lines,
            polygon,
            spare,
        } = self;
        polygon.clear();
        polygon
            .extend(SQUARE.map(|c| Flat::on([0, 1].map(|k| zoom * (rim * c[k] - from[k])), None)));
        lines.clear();
        for (j, s) in sides.iter().enumerate() {
            if i == j {
                continue;
            }
            // Exactly parallel, equally oriented planes need no projection.
            // The tightest offset owns the face; ties go to its first copy.
            // Do not merge nearly parallel normals across a thin cell.
            if s.n == n {
                if s.off < off || (s.off == off && j < i) {
                    return false;
                }
                continue;
            }
            let line = [dot(s.n, u), dot(s.n, v), off * dot(s.n, n) - s.off];
            clip_with_crossing(
                polygon,
                spare,
                Some(lines.len()),
                |x| line[0] * x[0] + line[1] * x[1] + line[2],
                |a, b, t| crossing(lines, line, a, b, t),
            );
            lines.push(line);
            if polygon.is_empty() {
                return false;
            }
        }
        true
    }
}

fn crossing(lines: &[Point], line: Point, a: Flat, b: Flat, t: f64) -> [f64; 2] {
    let (edge, a, b) = (a.by(), a.at(), b.at());
    // Where the edge's own line meets the cut: a side
    // of the square the face began as, or an earlier
    // cut.
    let x = match edge {
        None if a[0] == b[0] => [a[0], -(line[0] * a[0] + line[2]) / line[1]],
        None => [-(line[1] * a[1] + line[2]) / line[0], a[1]],
        Some(k) => {
            let h = cross(lines[k], line);
            [h[0] / h[2], h[1] / h[2]]
        }
    };
    // Lines too nearly parallel to meet between the
    // edge's ends leave the corner carried along it.
    [0, 1].map(|k| {
        if a[k].min(b[k]) <= x[k] && x[k] <= a[k].max(b[k]) {
            x[k]
        } else {
            a[k] + t * (b[k] - a[k])
        }
    })
}

struct View {
    site: Point,
    scale: f64,
    near: bool,
    zoom: f64,
}

impl Side {
    fn reach(
        self,
        polygon: &[Flat],
        [u, v]: [Point; 2],
        from: [f64; 2],
        rim: f64,
        view: &View,
    ) -> f64 {
        let Self {
            n,
            off,
            foot,
            across,
            ..
        } = self;
        let View {
            site,
            scale,
            near,
            zoom,
        } = *view;
        let fine = zoom != 1.;
        let fold = 1. / zoom;
        let mut best = 0.0_f64;
        let last = polygon.last().unwrap();
        // A point's squared distance from the ball's centre, less one.
        let sphere =
            |x: [f64; 2]| x[0] * x[0] + x[1] * x[1] + 2. * (from[0] * x[0] + from[1] * x[1]) + foot;
        // A disk containing all corners contains their convex hull.
        // On that face a farthest corner suffices: no rim to intersect.
        if near && !fine {
            let mut corners = polygon.iter().map(|b| b.at());
            if let Some(r2) = corners.try_fold(0.0_f64, |r2, x| {
                (sphere(x) <= 0.).then(|| r2.max(off * off + x[0] * x[0] + x[1] * x[1]))
            }) {
                return r2;
            }
        }
        let reach = (across[0] * across[0] + across[1] * across[1]).sqrt();
        // The rim's point farthest from the site.
        let far = if reach > 0. {
            [0, 1].map(|k| -from[k] - rim * across[k] / reach)
        } else {
            [rim - from[0], -from[1]]
        };
        let c = n.map(|x| off * x);
        let mut offer = |x: [f64; 2]| {
            best = best.max(if !near {
                let e = [0, 1, 2].map(|k| (c[k] + u[k] * x[0] + v[k] * x[1]) / scale - site[k]);
                dot(e, e)
            } else if fine {
                off.hypot(x[0]).hypot(x[1])
            } else {
                off * off + x[0] * x[0] + x[1] * x[1]
            });
        };
        let (mut holds, mut a) = (polygon.len() > 2, last.at());
        let mut left_of_an_edge = false;
        // The sphere is met in the ball's own unit.
        let mut xa = a.map(|x| fold * x);
        let mut out_a = sphere(xa);
        for b in polygon.iter().map(|b| b.at()) {
            let xb = b.map(|x| fold * x);
            let out_b = sphere(xb);
            if out_b <= 0. {
                offer(b);
            }
            // Where the edge from `a` to `b` crosses the rim: nowhere
            // new when both ends lie in the disk.
            if out_a > 0. || out_b > 0. {
                let d = [xb[0] - xa[0], xb[1] - xa[1]];
                let qa = d[0] * d[0] + d[1] * d[1];
                let qb = xa[0] * d[0] + xa[1] * d[1] + from[0] * d[0] + from[1] * d[1];
                let root = (qb * qb - qa * out_a).sqrt();
                if qa > 0. && root >= 0. {
                    for t in [(-qb - root) / qa, (root - qb) / qa] {
                        if (0.0..=1.0).contains(&t) {
                            offer([0, 1].map(|k| a[k] + t * (b[k] - a[k])));
                        }
                    }
                }
            }
            let side = (b[0] - a[0]) * (far[1] - xa[1]) - (b[1] - a[1]) * (far[0] - xa[0]);
            holds &= side >= 0.;
            left_of_an_edge |= side > 0.;
            (a, xa, out_a) = (b, xb, out_b);
        }
        // A cell clipped to a point or segment has no interior. Its
        // corners and rim crossings already account for its whole extent.
        if holds && left_of_an_edge {
            offer(far.map(|x| zoom * x));
        }
        best
    }
}
