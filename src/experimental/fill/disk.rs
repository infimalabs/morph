use super::hull::{
    corner_signs, face, keeps_opposite, less2, misses_disk, product2, rim, sum2, two_difference,
};
use super::outer_bisector;
use core::cmp::Ordering::{self, Equal, Greater, Less};
use std::vec::Vec;

/// The most a rounded figure strays where a decision is read from it: a
/// line's distance from the disk's centre, the opposite point's distance
/// past a line, one less a corner's squared length. With u = 2⁻⁵³ the
/// direction's rounded differences, norm and division perturb the site's
/// projection on it by < 10u |p|, and that projection over the site's
/// length by < 12u; the half-separation by < 6u t. Here |p| < 3 and
/// t < 6. Including the additions costs < 128u in all. A corner rounded
/// about twice in each coordinate moves its squared length by < 8u of
/// itself.
const ERROR: f64 = 64. * f64::EPSILON;

/// Sign of the homogeneous corner's disk gap and its two signed places.
/// Write `D=2(u×v)` and `C=D p + |u|²(v_y,-v_x) + |v|²(-u_y,u_x)`;
/// the centre is C/D. No rounded root or clipped endpoint enters a sign.
/// With s bounding the offset components and b=|p|∞+s, the sums of the
/// absolute monomials of D,C_i are ≤4s²,4s²b. For D²−C·C the sum is
/// ≤(4s²)²(1+2b²); for u×C or v×C it is ≤8s³b.
///
/// Count rounding factors on *each expanded monomial*, including repeats
/// when squaring: one for an offset subtraction, four through D or a
/// squared length, eight through C (multiply by an offset, subtract, add
/// Dp), nineteen through the disk gap, eleven through a place. Their
/// product differs from one by ≤(1+2⁻⁵³)^19−1. 32 epsilon covers that,
/// using rounded s rather than exact s and rounding the bounds themselves.
/// The scale guard also handles gradual underflow: an absolute rounding
/// below MIN_POSITIVE is amplified by at most five remaining input factors
/// of at most 2⁶⁵ and the fewer than 256 expanded terms, below 2⁻⁶⁸⁰;
/// the smallest nonzero bound used below exceeds 2⁻³²⁰.
fn filtered_corner(p: Point, q: Point, r: Point) -> Option<(f64, Point)> {
    let u = [0, 1].map(|i| q[i] - p[i]);
    let v = [0, 1].map(|i| r[i] - p[i]);
    let s = u[0].abs().max(u[1].abs()).max(v[0].abs()).max(v[1].abs());
    let origin = p[0].abs().max(p[1].abs());
    if !(2.0_f64.powi(-64)..=2.0_f64.powi(64)).contains(&s) || origin > 8. {
        return None;
    }
    let square = |a: Point| a[0] * a[0] + a[1] * a[1];
    let cross = |a: Point, b: Point| a[0] * b[1] - a[1] * b[0];
    let d = 2. * cross(u, v);
    let (uu, vv) = (square(u), square(v));
    let c = [
        d * p[0] + (uu * v[1] - vv * u[1]),
        d * p[1] + (vv * u[0] - uu * v[0]),
    ];
    let b = origin + s;
    let m = 4. * s * s;
    let band = 32. * f64::EPSILON * m;
    if d.abs() <= band {
        return None;
    }
    let inside = d * d - square(c);
    if inside.abs() <= band * m * (1. + 2. * b * b) {
        return None;
    }
    if inside > 0. {
        return Some((1., [0.; 2]));
    }
    let places = [u, v].map(|a| cross(a, c));
    let error = 2. * s * b * band;
    places
        .iter()
        .all(|t| t.abs() > error)
        .then(|| (-1., places.map(|t| t.signum() * d.signum())))
}

fn classify(p: Point, q: Point, r: Point) -> Option<(f64, Point)> {
    filtered_corner(p, q, r).or_else(|| corner_signs(p, q, r))
}

#[cfg(test)]
pub(super) fn admits(p: Point, q: Point, r: Point) -> bool {
    classify(p, q, r).is_some_and(|(sign, _)| sign >= 0.)
}

fn norm2([x, y]: Point) -> f64 {
    x * x + y * y
}

/// A triangle with sides a,b,c and twice-area determinant d has radius
/// abc/(2|d|). Use the shortcut only for well-conditioned normal products.
/// Relative to the true lengths, each rounded squared length costs <6u
/// (two rounded differences, squares and addition), u=2⁻⁵³. The guard
/// |d|² > a²b²/16 bounds cancellation by <5 since the sum of absolute
/// products is ≤ab. The determinant costs <25u relative, and its square,
/// three length squares, their products and the division cost <80u
/// together. The ranges keep these products normal; subnormal component
/// products are smaller than u times the least permitted squared length.
#[inline]
fn face_square(u: Point, uu: f64, v: Point, vv: f64, ww: f64) -> Option<f64> {
    let dd = (u[0] * v[1] - u[1] * v[0]).powi(2);
    // uu is already in range. The height bound forces ww >= uu/16
    // (and vv/16); the triangle inequality gives ww <= 4 max(uu,vv).
    // Thus even the smallest product is normal without another range test.
    ((2.0_f64.powi(-200)..=2.0_f64.powi(200)).contains(&vv) && dd > uu * vv / 16.)
        .then(|| face::square(0., (uu * vv) * ww / (4. * dd), 1.))
}

/// A closed ring strictly inside the disk needs no rim crossings.
fn interior(p: Point, points: &[Point], near: &[usize], lower: &[bool]) -> Option<f64> {
    if near.len() < 3 {
        return None;
    }
    // For |p|≤1, the rounded norm costs <4u absolute. Round the
    // clearance down by more than that and its final subtraction.
    let room = (1. - 8. * f64::EPSILON) - norm2(p).sqrt();
    if room <= 0. {
        return None;
    }
    let mut q = points[*near.last()?];
    let mut u = [0, 1].map(|i| q[i] - p[i]);
    let mut uu = norm2(u);
    if !(2.0_f64.powi(-200)..=2.0_f64.powi(200)).contains(&uu) {
        return None;
    }
    let mut most = 0.0_f64;
    // Check the fan is closed as we go, rather than walking it twice.
    debug_assert_eq!(near.len(), lower.len());
    for (&next, &present) in near.iter().zip(lower) {
        if !present {
            return None;
        }
        let r = points[next];
        let v = [0, 1].map(|i| r[i] - p[i]);
        let vv = norm2(v);
        let ww = norm2([0, 1].map(|i| r[i] - q[i]));
        most = most.max(face_square(u, uu, v, vv, ww)?);
        (q, u, uu) = (r, v, vv);
    }
    (most * (1. + 64. * f64::EPSILON) < room * room).then(|| most.sqrt())
}

/// Where a corner of a cell lies along one of its bisectors against a
/// crossing of that line with the circle, the farther along for `upper`,
/// from [`corner_signs`]' sign for the disk and for the place along the
/// line.
fn against(inside: f64, place: f64, upper: bool) -> Ordering {
    if inside > 0. {
        if upper { Less } else { Greater }
    } else if inside == 0. && if upper { place >= 0. } else { place <= 0. } {
        Equal
    } else if place > 0. {
        Greater
    } else {
        Less
    }
}

type Point = [f64; 2];

/// Sites in this square are read about themselves; farther out, the
/// bisectors are read about the centre of the disk.
fn in_square(p: Point) -> bool {
    p[0].abs().max(p[1].abs()) <= 2.
}

/// `a[0] b[1] − a[1] b[0]` within two units of its last digit: each
/// product is taken with what its rounding drops. With `b` turned a
/// quarter it is the dot product. Cited: Jeannerod, Louvet and Muller,
/// "Further analysis of Kahan's algorithm for the accurate computation of
/// 2×2 determinants", Mathematics of Computation 82 (2013).
fn kahan(a: Point, b: Point) -> f64 {
    let w = a[1] * b[0];
    let e = (-a[1]).mul_add(b[0], w);
    let f = a[0].mul_add(b[1], -w);
    f + e
}

/// `a[0] b[1] − a[1] b[0]` within a unit and a half of its last digit,
/// and the same to the last digit in every frame the axes' signs and order
/// give: both products are split exactly, and their heads and their
/// errors are each subtracted once, rounding a number and its negative
/// alike. Two products near each other subtract exactly.
#[cfg(test)]
fn turn(a: Point, b: Point) -> f64 {
    let (x, y) = (a[0] * b[1], a[1] * b[0]);
    (x - y) + (a[0].mul_add(b[1], -x) - a[1].mul_add(b[0], -y))
}

/// Measure local offsets in binary units small enough to halve even the
/// least subnormal site separation, but large enough that a cell's
/// offsets can be squared without overflow.
const ZOOM: f64 = f64::from_bits((1023 + 500) << 52);

/// The power of two whose binade holds the positive normal `x`.
fn binade(x: f64) -> f64 {
    f64::from_bits(x.to_bits() & (0x7ff << 52))
}

type Offset = [[f64; 2]; 2];

fn rise(p: Point, q: Point) -> (Offset, f64) {
    let diff = [0, 1].map(|i| two_difference(q[i], p[i]));
    (diff, diff[0][0].abs().max(diff[1][0].abs()))
}

fn scaled(diff: Offset, mag: f64) -> Offset {
    let unit = mag.recip();
    diff.map(|pair| pair.map(|v| (v * ZOOM) * unit))
}

#[cfg(test)]
fn cross(a: Offset, b: Offset) -> f64 {
    let [[ax, atx], [ay, aty]] = a;
    let [[bx, btx], [by, bty]] = b;
    turn([ax, ay], [bx, by]) + ((ax * bty + atx * by) - (ay * btx + aty * bx))
}

#[cfg(test)]
pub(super) fn reader_turn(p: Point, q: Point, r: Point) -> (Ordering, bool) {
    let offset = |q| {
        let (diff, most) = rise(p, q);
        scaled(diff, binade(ZOOM * most))
    };
    // Historical quotient filter, retained only for the turn pricing replay.
    let value = cross(offset(q), offset(r));
    (
        value.partial_cmp(&0.).unwrap_or(Ordering::Equal),
        value.abs() > 16. * 2.0_f64.powi(-40),
    )
}

/// In the basis `n=(a,b)`, `t=(-b,a)`, the line's rim crossings have
/// coordinates `n·x=-c`, `t·x=±sqrt(|n|²-c²)`. Keep both parts until
/// subtraction: rounding the line to a tangent changes an empty cell
/// into a singleton, or a thin cap into a point.
fn rim_square([a, b, c, da, db, dc]: [f64; 6]) -> f64 {
    let (major, minor) = if a.abs() >= b.abs() {
        ([a, da], [b, db])
    } else {
        ([b, db], [a, da])
    };
    let c = [c, dc];
    sum2(
        product2(less2(major, c), sum2(major, c)),
        product2(minor, minor),
    )[0]
}

/// Value only: the caller has certified that the corner is in the unit disk.
fn admitted_reach(p: Point, q: Point, r: Point) -> Option<f64> {
    let u = [0, 1].map(|i| q[i] - p[i]);
    let v = [0, 1].map(|i| r[i] - p[i]);
    let uu = norm2(u);
    if (2.0_f64.powi(-200)..=2.0_f64.powi(200)).contains(&uu)
        && let Some(square) = face_square(u, uu, v, norm2(v), norm2([0, 1].map(|i| r[i] - q[i])))
    {
        return Some(square.sqrt());
    }
    let sites = [p, q, r];
    if p[0].abs().max(p[1].abs()) <= f64::MAX / 2. {
        return face::reach(0., sites.map(|p| (p, 1.)), false);
    }
    // Halving brings every possible reach below MAX and keeps an admitted
    // corner inside the disk. If a component cannot be halved exactly,
    // that site's radius is within 1 + |component| of its other component:
    // far below half a step there. All three sites have the same radius.
    let half = sites.map(|p| p.map(|x| 0.5 * x));
    for (site, scaled) in sites.into_iter().zip(half) {
        for i in 0..2 {
            if 2. * scaled[i] != site[i] {
                return Some(site[1 - i].abs());
            }
        }
    }
    face::reach(0., half.map(|p| (p, 1.)), false).map(|r| 2. * r)
}

#[cfg(test)]
#[test]
fn an_admitted_exterior_corner_can_reach_the_last_binade() {
    let m = f64::MAX;
    for y in [0., f64::from_bits(1)] {
        assert_eq!(admitted_reach([m, y], [0., -m], [-m, y]), Some(m));
    }
    assert_eq!(
        admitted_reach([m, m], [m, -m], [-m, m]),
        Some(f64::INFINITY)
    );
}

/// Classify the ends of the incident edges and offer each admitted face once.
/// Missing sides do not create corners. `lower` supplies the winding required
/// by the oriented face reader.
fn faces(
    signs: &mut Vec<Option<(f64, Point)>>,
    p: Point,
    points: &[Point],
    near: &[usize],
    lower: &[bool],
    present: impl Fn(usize) -> bool,
) -> f64 {
    let mut best = 0.0_f64;
    signs.clear();
    signs.extend(lower.iter().enumerate().map(|(i, &lower)| {
        let j = if i + 1 == near.len() { 0 } else { i + 1 };
        if !lower || !present(i) || !present(j) {
            return None;
        }
        let (q, r) = (points[near[i]], points[near[j]]);
        let sign = classify(p, q, r)?;
        if sign.0 >= 0.
            && let Some(radius) = admitted_reach(p, q, r)
        {
            best = best.max(radius);
        }
        Some(sign)
    }));
    best
}

/// Which rim crossings lie on this edge, in increasing order along it.
fn crossings(
    k: usize,
    lower: &[bool],
    signs: &[Option<(f64, Point)>],
    alone: Option<[Option<usize>; 2]>,
) -> [bool; 2] {
    if let Some(kept) = alone {
        return [kept.contains(&Some(k)); 2];
    }
    let before = if k == 0 { lower.len() - 1 } else { k - 1 };
    [false, true].map(|upper| {
        (lower[before] || lower[k])
            && signs[k].is_none_or(|(inside, places)| against(inside, places[0], upper) != Greater)
            && signs[before]
                .is_none_or(|(inside, places)| against(inside, places[1], upper) != Less)
    })
}

/// The bisectors that bound the cell of a dot that closes no lower face:
/// its neighbours lie on one line through it, and only the nearest on each
/// side bounds it. Any varying coordinate orders the whole line, even
/// where two separations round to the same length or both overflow.
fn nearest(p: Point, lines: impl Iterator<Item = Option<Point>>) -> [Option<usize>; 2] {
    let mut nearest = [None::<(f64, usize)>; 2];
    let mut axis = None;
    for (k, line) in lines.enumerate() {
        let Some(q) = line else { continue };
        let i = *axis.get_or_insert(usize::from(q[0] == p[0]));
        let left = q[i] < p[i];
        let key = if left { -q[i] } else { q[i] };
        let slot = &mut nearest[usize::from(left)];
        if slot.is_none_or(|(best, _)| key < best) {
            *slot = Some((key, k));
        }
    }
    nearest.map(|kept| kept.map(|(_, k)| k))
}

/// The buffers that read one cell after another.
#[derive(Default)]
pub(super) struct Cell {
    /// Which bisectors meet the disk.
    sides: Vec<bool>,
    /// The bisectors that bound the cell of a site outside the square,
    /// which is read about the disk's centre: leading coefficients
    /// followed by their tails.
    lines: Vec<Option<[f64; 6]>>,
    signs: Vec<Option<(f64, Point)>>,
    #[cfg(test)]
    trace: Option<rim::Boundary>,
}

impl Cell {
    /// Probe the full boundary even if the maximum needs no crossings.
    #[cfg(test)]
    pub(super) fn rim_choices(
        &mut self,
        points: &[Point],
        fan: (&[usize], &[bool]),
        at: usize,
    ) -> rim::Boundary {
        assert!(in_square(points[at]));
        self.trace = Some(rim::Boundary::default());
        self.boundary(points, fan, points[at]);
        self.trace.take().unwrap()
    }

    /// The farthest distance from `p` to the part of the closed unit disk
    /// no farther from `p` than from any of `near`, the dot's neighbours in
    /// their clockwise turn with whether each closes a lower face with the
    /// next, as [`Neighbours::fan`](super::hull::Neighbours::fan) gives them.
    ///
    /// The cell's corners are the centres of those faces' circles; which
    /// faces there are is the finder's exact sign. A bisector whose disk
    /// lies wholly on the site's side bounds no part of the disk, so a
    /// corner on it lies outside and the edges beside it run on. The cell
    /// reaches farthest at a corner, where an edge crosses the circle, or
    /// at the circle's point opposite the site. Whether a corner lies in
    /// the closed disk, which end of its line's chord it lies beyond, and
    /// whether the site keeps the opposite point are read from rounded
    /// figures where their stated bounds settle them, and from the sites
    /// in whole numbers where they do not.
    ///
    /// A site in the square is read about itself. Each line is held by its
    /// distance from the site, which is half the distance to the neighbour
    /// and loses nothing however close the two are. The flat fan decides
    /// which crossings it holds; only those need the common rim reader's
    /// chord. An owner outside the square is read by
    /// [`exterior`](Self::exterior), which keeps both reaches of its own.
    #[inline]
    pub(super) fn radius(
        &mut self,
        points: &[Point],
        (near, lower): (&[usize], &[bool]),
        at: usize,
    ) -> f64 {
        let p = points[at];
        if let Some(reach) = interior(p, points, near, lower) {
            return reach;
        }
        self.boundary(points, (near, lower), p)
    }

    // Keep the rim workspace off the stack of the closed-ring path.
    #[inline(never)]
    fn boundary(&mut self, points: &[Point], (near, lower): (&[usize], &[bool]), p: Point) -> f64 {
        if !in_square(p) {
            return self.exterior(points, (near, lower), p);
        }
        let Self { sides, signs, .. } = self;
        let zoom = ZOOM;
        let fold = 1. / zoom;
        let site = p.map(|v| v * zoom);
        let site_len = site[0].hypot(site[1]);
        sides.clear();
        // Whether the circle's point opposite the site is the site's.
        let mut whole = true;
        for &q in near {
            let q = points[q];
            let (diff, most) = rise(p, q);
            // A repeat shares the cell; a cut over four units away misses
            // the disk, which lies within 1 + 2√2 of p.
            if most == 0. || most > 8. {
                sides.push(false);
                continue;
            }
            // Divide out the exponent before taking any products. The
            // direction retains the same angle, even when both the site
            // and its displacement are too small to multiply directly.
            let mag = binade(zoom * most);
            let offset = scaled(diff, mag);
            let dir = offset.map(|[v, _]| v);
            let len = (dir[0] * dir[0] + dir[1] * dir[1]).sqrt();
            let off = (0.5 * mag) * len;
            let t = off * fold;
            let projected = kahan(site, [-dir[1], dir[0]]) / len;
            let along = projected * fold;
            // A line a rounding away from tangency needs the exact
            // support sign, but not the length of the chord it cuts.
            let h = along + t;
            if h.abs() > 1. + ERROR || (h.abs() >= 1. - ERROR && misses_disk(p, q)) {
                if h < 0. {
                    return 0.;
                }
                sides.push(false);
                continue;
            }
            if whole {
                // How far past this line the opposite point lies.
                let past = if site_len > 0. {
                    -(along + projected / site_len)
                } else {
                    dir[0] / len
                } - t;
                whole = if past.abs() > ERROR {
                    past < 0.
                } else {
                    keeps_opposite(p, q)
                };
            }
            sides.push(true);
        }
        let rim = rim::Rim::new(0.).unwrap();
        let dot = |p| {
            let (r, out) = rim::direction(p, norm2(p));
            rim.dot(p, 1., rim::gap(p), 1., r, out)
        };
        let own = dot(p);
        #[cfg(test)]
        if let Some(trace) = &mut self.trace {
            trace.opposite = whole;
            whole = false;
        }
        if whole {
            return rim.opposite(&own);
        }
        let mut best = faces(signs, p, points, near, lower, |k| sides[k]);
        let alone = (!lower.contains(&true)).then(|| {
            nearest(
                p,
                sides
                    .iter()
                    .zip(near)
                    .map(|(&hit, &i)| hit.then(|| points[i])),
            )
        });
        for (k, &hit) in sides.iter().enumerate() {
            if !hit {
                continue;
            }
            let kept = crossings(k, lower, signs, alone);
            #[cfg(test)]
            if let Some(trace) = &mut self.trace {
                trace.add(near[k], kept);
            }
            if kept != [false; 2] {
                best = best.max(rim.kept_chord(&own, &dot(points[near[k]]), kept));
            }
        }
        best
    }

    /// [`radius`](Self::radius) for a site outside the square, read about
    /// the disk's centre. Each line is scaled by a binary unit, and the
    /// two squared lengths in its offset are subtracted in whole numbers
    /// before anything is rounded, so two huge and nearly equal squares
    /// cancel exactly. The crossings are found on these lines, and the
    /// opposite reach is the site's own length and one more; neither comes
    /// from the common rim reader. That reader takes a site's length from
    /// its squared length, which overflows past the square root of the
    /// largest float, about 1.34e154: a lone site at 1e200 would read an
    /// infinite reach where this frame reads 1e200. Its chord multiplies
    /// the two sites' coordinates as they are given.
    fn exterior(&mut self, points: &[Point], (near, lower): (&[usize], &[bool]), p: Point) -> f64 {
        let Self { lines, signs, .. } = self;
        lines.clear();
        for &i in near {
            let q = points[i];
            let line = outer_bisector(p, q).filter(|line| {
                // Offsets clamped outside the working square miss outright.
                !(line[2].abs() == 8. || misses_disk(p, q))
            });
            if line.is_none() && outer_bisector(p, q).is_some_and(|line| line[2] > 0.) {
                return 0.;
            }
            lines.push(line);
        }
        // Normalise before taking the length: even two finite coordinates
        // can be too long for a finite hypot.
        let scale = p[0].abs().max(p[1].abs());
        let u = p.map(|v| v / scale);
        let len = u[0].hypot(u[1]);
        let opp = u.map(|v| -v / len);
        // The rounded opposite point strays by under 4u a coordinate, and
        // a line's direction is under 2√2 long.
        if lines.iter().zip(near).all(|(line, &i)| {
            line.is_none_or(|[a, b, c, da, db, dc]| {
                let past = sum2(
                    sum2(
                        product2([a, da], [opp[0], 0.]),
                        product2([b, db], [opp[1], 0.]),
                    ),
                    [c, dc],
                )[0];
                if past.abs() > ERROR {
                    past < 0.
                } else {
                    keeps_opposite(p, points[i])
                }
            })
        }) {
            return p[0].hypot(p[1]) + 1.;
        }
        let mut best = faces(signs, p, points, near, lower, |k| lines[k].is_some());
        let mut offer = |[x, y]: Point| best = best.max((x - p[0]).hypot(y - p[1]));
        let alone = (!lower.contains(&true)).then(|| {
            nearest(
                p,
                lines
                    .iter()
                    .zip(near)
                    .map(|(line, &i)| line.map(|_| points[i])),
            )
        });
        for (k, line) in lines.iter().enumerate() {
            let Some(line) = *line else { continue };
            let kept = crossings(k, lower, signs, alone);
            if kept == [false; 2] {
                continue;
            }
            let [a, b, c, ..] = line;
            // The original-site support test already ruled out a miss.
            let chord = rim_square(line).max(0.).sqrt();
            let norm = a.mul_add(a, b * b);
            for (h, kept) in [-chord, chord].into_iter().zip(kept) {
                if kept {
                    offer([
                        (-a).mul_add(c, -b * h) / norm,
                        (-b).mul_add(c, a * h) / norm,
                    ]);
                }
            }
        }
        best
    }
}

#[cfg(test)]
mod decision_tests {
    use super::*;

    #[test]
    fn corners_at_both_edges_of_the_filter_match_whole_site_signs() {
        // The face centre crosses the rim at (1,0). The larger circle
        // puts the owner outside its working square. Find the first
        // certified input on either side, then check its neighbours too.
        for radius in [0.5, 4.] {
            for direction in [-1_i64, 1] {
                let sites = |steps: i64| {
                    let x = f64::from_bits((1.0_f64.to_bits() as i64 + direction * steps) as u64);
                    [[x + radius, 0.], [x, radius], [x, -radius]]
                };
                let filter = |steps| {
                    let [p, q, r] = sites(steps);
                    filtered_corner(p, q, r)
                };
                assert!(filter(0).is_none());
                let (mut lo, mut hi) = (0, 1);
                while filter(hi).is_none() {
                    hi *= 2;
                    assert!(hi < 1 << 24);
                }
                while hi - lo > 1 {
                    let mid = (lo + hi) / 2;
                    if filter(mid).is_some() {
                        hi = mid;
                    } else {
                        lo = mid;
                    }
                }
                for n in lo..=hi + 4 {
                    let [p, q, r] = sites(n);
                    let (inside, places) = corner_signs(p, q, r).unwrap();
                    let (side, along) = classify(p, q, r).unwrap();
                    assert_eq!(side, inside);
                    if inside <= 0. {
                        assert_eq!(along, places);
                    }
                }
            }
        }
    }
}
