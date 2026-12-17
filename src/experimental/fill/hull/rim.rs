//! What one dot's cell holds of the rim of the bent disk.
//!
//! On the bent disk `|x|² + k y² = 2 y` the points as near one dot as
//! another lie on a plane through the surface's centre, and the rim is the
//! circle of radius `sqrt(1 - k/4)` in the plane `y = 1/2`. In that plane
//! each neighbour leaves the dot a half plane `n · x <= c`, so what a cell
//! holds of the rim is a circle inside a convex polygon: the flat picture,
//! at every curvature.
//!
//! A dot `p` of the chart lifts to `x = m p`, `2 y = S`, with
//! `m = sqrt(1 - k |p|² / 4)` and `S = |p|²`. The line of a neighbour `q`
//! of the dot `p` is then
//!
//! ```text
//! n = m_q q - m_p p,    c = (R - 1/2) (S_q - S_p),
//! ```
//!
//! with `R = 1 - k/4` the rim's squared radius.
//!
//! Every decision is the sign of a polynomial in these lines, with no
//! point rounded on the way. A line crosses the rim twice, touches it or
//! misses it by the sign of `D = R |n|² - c²`. The lines may be levelled
//! at any point `A` of the plane, `n · (x - A) <= e` with `e = c - n · A`
//! and `o = |A|² - R`: the crossing of one on one side is kept by another
//! line `j` by the sign of `W - s X sqrt(D)`,
//! `W = e_j |n|² - e (n · n_j) + (n × A) X`, `X = n × n_j`; where the two
//! parts pull apart that is the sign of `|w|² + 2 (A · w) X + o X²`,
//! `w = e_j n⊥ - e n_j⊥`, which says whether the two lines' corner lies
//! outside the rim. The rim's point opposite the dot is kept by the sign
//! of `c |u| + (n · u) sqrt(R)`, `u` the dot's direction from the axis.
//!
//! Each sign is first read from floats with a bound on what they lost.
//! Far below zero every line all but touches the rim, and floats levelled
//! at the axis could tell none of them apart: they are levelled at the
//! dot's nearest point of the rim, where the opposite point is kept by
//! the sign of `e + 2 n · A`, and where, in rim radii,
//! `D = s_p t - h (h + 2 (s_q - s_p))`: `s` is a dot's distance from the
//! axis, `t = 4 s_q sin²(psi / 2)` for the angle `psi` between the two
//! meridians, and `h` is half of what the two dots' squared chords, each
//! to its own nearest point of the rim, differ by. The squares that
//! cancel in `R |n|² - c²` are not there. Half way to closure every line
//! passes through the axis, which floats levelled anywhere else cannot
//! tell: a sign the first levelling leaves open is asked of floats
//! levelled at the axis. Where neither bound can tell a sign, it is read
//! from the dots in whole numbers and the square roots `m`, levelled at
//! the axis: exact for the dots as given, a float's step apart or far
//! below zero alike.
//!
//! The reach uses the two roots for the squared chord, not a rounded
//! crossing or angle. The larger root is a sum and the smaller comes
//! from their product. See `Rim::kept_chord`.

use super::{Number, ROUND, Whole, asked, depth, raised};
use std::vec::Vec;

/// What the polynomials are summed in.
trait Ring: Clone {
    fn plus(&self, other: &Self) -> Self;
    fn minus(&self, other: &Self) -> Self;
    fn times(&self, other: &Self) -> Self;
    /// The sign, where the sum is certain of it.
    fn sign(&self) -> Option<f64>;
}

/// The point of the rim's plane the lines are levelled at, and its
/// squared distance from the axis less the rim's.
struct Anchor<N> {
    at: [N; 2],
    off: N,
}

/// A neighbour's line in the rim's plane: the dot's side is
/// `n · (x - A) <= e` about the anchor `A`.
struct Line<N> {
    n: [N; 2],
    e: N,
}

fn inner<N: Ring>(a: &[N; 2], b: &[N; 2]) -> N {
    a[0].times(&b[0]).plus(&a[1].times(&b[1]))
}

fn outer<N: Ring>(a: &[N; 2], b: &[N; 2]) -> N {
    a[0].times(&b[1]).minus(&a[1].times(&b[0]))
}

/// `D` for a line levelled at the axis of the rim of squared radius
/// `rim`: positive where the line crosses the rim twice, zero where it
/// touches it.
fn span<N: Ring>(rim: &N, line: &Line<N>) -> N {
    rim.times(&inner(&line.n, &line.n))
        .minus(&line.e.times(&line.e))
}

/// Whether `other` keeps the point where `line` crosses the rim: the one a
/// quarter turn left of the line's normal for a `side` of one, right of it
/// for minus one, and the point where the line touches for zero.
fn keeps<N: Ring>(anchor: &Anchor<N>, line: &Line<N>, side: f64, other: &Line<N>) -> Option<bool> {
    let turn = outer(&line.n, &other.n);
    let whole = (other.e.times(&inner(&line.n, &line.n)))
        .minus(&line.e.times(&inner(&line.n, &other.n)))
        .plus(&outer(&line.n, &anchor.at).times(&turn))
        .sign()?;
    let root = -side * turn.sign()?;
    if whole * root >= 0.0 {
        return Some(whole + root >= 0.0);
    }
    // The parts pull apart: the greater square has it.
    let apart = [
        line.e.times(&other.n[1]).minus(&other.e.times(&line.n[1])),
        other.e.times(&line.n[0]).minus(&line.e.times(&other.n[0])),
    ];
    let lean = inner(&anchor.at, &apart).times(&turn);
    let corner = inner(&apart, &apart)
        .plus(&lean)
        .plus(&lean)
        .plus(&anchor.off.times(&turn.times(&turn)));
    Some(whole * corner.sign()? >= 0.0)
}

/// Whether `line`, levelled at the axis, keeps the point of the rim of
/// squared radius `rim` opposite the direction `aim`.
fn far<N: Ring>(rim: &N, aim: &[N; 2], line: &Line<N>) -> Option<bool> {
    let along = inner(&line.n, aim);
    let (level, lean) = (line.e.sign()?, along.sign()?);
    if level * lean >= 0.0 {
        return Some(level + lean >= 0.0);
    }
    let apart =
        (line.e.times(&line.e).times(&inner(aim, aim))).minus(&rim.times(&along.times(&along)));
    Some(level * apart.sign()? >= 0.0)
}

/// A float and a size no less than the sum of its terms' sizes. Each leaf,
/// a line's level or a part of its normal, is within forty roundings of
/// its size from the figure it stands for, no product has more than four
/// leaves, and no sum is more than eight operations deep: a figure
/// farther from zero than `DOUBT` of its size has its sign.
#[derive(Clone, Copy)]
struct Rough {
    value: f64,
    most: f64,
}

const DOUBT: f64 = 256.0 * ROUND;

/// A size below this may have been rounded by more than its share, and
/// counts as this.
const FAINT: f64 = f64::MIN_POSITIVE / f64::EPSILON;

impl Rough {
    /// A size of zero only for a figure that is zero.
    fn of(value: f64, most: f64) -> Self {
        Self {
            value,
            most: if most == 0.0 { 0.0 } else { most.max(FAINT) },
        }
    }
}

impl Ring for Rough {
    fn plus(&self, other: &Self) -> Self {
        Self {
            value: self.value + other.value,
            most: self.most + other.most,
        }
    }

    fn minus(&self, other: &Self) -> Self {
        Self {
            value: self.value - other.value,
            most: self.most + other.most,
        }
    }

    fn times(&self, other: &Self) -> Self {
        Self {
            value: self.value * other.value,
            most: if self.most == 0.0 || other.most == 0.0 {
                0.0
            } else {
                (self.most * other.most).max(FAINT)
            },
        }
    }

    fn sign(&self) -> Option<f64> {
        if self.value.abs() > DOUBT * self.most {
            Some(self.value.signum())
        } else {
            (self.most == 0.0).then_some(0.0)
        }
    }
}

/// A whole-number sum for each product of the square roots of `under`,
/// three at most: the part at index `i` multiplies the roots its bits
/// select.
#[derive(Clone)]
struct Many<'a, 's> {
    parts: [Whole<'s>; 8],
    under: &'a [Whole<'s>],
}

impl<'a, 's> Many<'a, 's> {
    fn of(value: Whole<'s>, under: &'a [Whole<'s>]) -> Self {
        let mut parts = [Whole::zero(value.room); 8];
        parts[0] = value;
        Self { parts, under }
    }

    /// The square root of `under[slot]`.
    fn root(slot: usize, under: &'a [Whole<'s>]) -> Self {
        let room = under[slot].room;
        let mut parts = [Whole::zero(room); 8];
        parts[1 << slot] = Whole::of(1.0, room);
        Self { parts, under }
    }

    fn each(&self, other: &Self, with: impl Fn(&Whole<'s>, &Whole<'s>) -> Whole<'s>) -> Self {
        Self {
            parts: core::array::from_fn(|i| with(&self.parts[i], &other.parts[i])),
            under: self.under,
        }
    }

    /// The parts in use: one for each product of the roots.
    fn held(&self) -> &[Whole<'s>] {
        &self.parts[..1 << self.under.len()]
    }

    /// The square root of the sum over `other`, as a float: neither is
    /// below zero, and `other` is not zero.
    fn root_over(&self, other: &Self) -> f64 {
        let (a, high) = depth::value(self.held(), self.under);
        let (b, low) = depth::value(other.held(), self.under);
        let power = high - low;
        raised(
            (a / b * (1 + power.rem_euclid(2)) as f64).sqrt(),
            power.div_euclid(2),
        )
    }
}

impl Ring for Many<'_, '_> {
    fn plus(&self, other: &Self) -> Self {
        self.each(other, Whole::plus)
    }

    fn minus(&self, other: &Self) -> Self {
        self.each(other, Whole::minus)
    }

    fn times(&self, other: &Self) -> Self {
        let mut parts = [Whole::zero(self.parts[0].room); 8];
        let held = |part: &(usize, &Whole)| part.1.signum() != 0.0;
        for (i, a) in self.parts.iter().enumerate().filter(held) {
            for (j, b) in other.parts.iter().enumerate().filter(held) {
                // A root both carry is squared away.
                let term = (self.under.iter().enumerate())
                    .filter(|(bit, _)| i & j & (1 << bit) != 0)
                    .fold(a.times(b), |term, (_, under)| term.times(under));
                parts[i ^ j] = parts[i ^ j].plus(&term);
            }
        }
        Self {
            parts,
            under: self.under,
        }
    }

    fn sign(&self) -> Option<f64> {
        Some(depth::sign(self.held(), self.under))
    }
}

/// A dot, its `m` and `S`, and its direction from the axis.
struct Seat<N> {
    p: [N; 2],
    m: N,
    s: N,
    aim: [N; 2],
}

/// The line `other` leaves `own`, levelled at the axis, with `half` for
/// `R - 1/2`.
fn line<N: Ring>(half: &N, own: &Seat<N>, other: &Seat<N>) -> Line<N> {
    Line {
        n: [0, 1].map(|i| other.m.times(&other.p[i]).minus(&own.m.times(&own.p[i]))),
        e: half.times(&other.s.minus(&own.s)),
    }
}

/// The rim and some dots in whole numbers, levelled at the axis. The
/// first dot is the one asked of.
struct Exact<'a, 's> {
    /// The rim's squared radius.
    rim: Many<'a, 's>,
    axis: Anchor<Many<'a, 's>>,
    /// `R - 1/2`.
    half: Many<'a, 's>,
    seats: &'a [Seat<Many<'a, 's>>],
}

impl<'a, 's> Exact<'a, 's> {
    /// The line the dot at `other` leaves the first.
    fn line(&self, other: usize) -> Line<Many<'a, 's>> {
        line(&self.half, &self.seats[0], &self.seats[other])
    }

    /// On the line n·x=e the two squared chords are (A ± B√D)/|n|²,
    /// by substituting x=(e n ± √D n⊥)/|n|² in the chord. Divide before
    /// rounding the square root: neither the line nor its square need fit
    /// in a float. For the smaller chord use the product of the two roots.
    fn chord(&self, [right, left]: [bool; 2]) -> f64 {
        let p = &self.seats[0];
        let line = &self.line(1);
        let norm = inner(&line.n, &line.n);
        let twice = p.m.plus(&p.m);
        let a =
            p.m.times(&p.m)
                .plus(&self.rim.times(&p.s))
                .times(&norm)
                .minus(&twice.times(&line.e).times(&inner(&p.p, &line.n)));
        let b = twice.times(&outer(&p.p, &line.n));
        let sign = b.sign().unwrap();
        if sign == 0.0 || a.sign() == Some(0.0) {
            return a.root_over(&norm);
        }
        let square = a.times(&a);
        let swing = b.times(&b).times(&span(&self.rim, line));
        let factor = (1.0 + swing.root_over(&square)).sqrt();
        let far = if sign < 0.0 { right } else { left };
        if far {
            a.root_over(&norm) * factor
        } else {
            square.minus(&swing).root_over(&norm.times(&a)) / factor
        }
    }
}

/// A dot of the chart as the rim reads it.
#[derive(Clone, Copy)]
pub(in crate::experimental::fill) struct Dot {
    p: [f64; 2],
    /// Its distance from the chart's centre.
    r: f64,
    /// The unit vector from the axis toward it.
    out: [f64; 2],
    mu: f64,
    /// `mu` in rim radii.
    nu: f64,
    /// `1 - |p|²`.
    gap: f64,
    /// `1 - k |p|² / 2`.
    turn: f64,
    /// Its chord to the rim's nearest point, in rim radii.
    low: f64,
}

pub(in crate::experimental::fill) struct Cut {
    dot: Dot,
    measured: Option<Met>,
}

/// A neighbour's line over the rim's radius, along the dot's meridian and
/// across it, so that the rim is the unit circle, and levelled at the
/// dot's nearest point of it, `(1, 0)`; its level at the axis and its `D`.
struct Met {
    line: Line<Rough>,
    level: Rough,
    span: Rough,
}

impl Met {
    /// The line levelled at the axis.
    fn axial(&self) -> Line<Rough> {
        Line {
            n: self.line.n,
            e: self.level,
        }
    }
}

/// The axis, which is the rim's radius inside it.
const AXIS: Anchor<Rough> = Anchor {
    at: [ZERO, ZERO],
    off: Rough {
        value: -1.0,
        most: 1.0,
    },
};

/// The dot's nearest point of the rim, which is on it.
const NEAR: Anchor<Rough> = Anchor {
    at: [ONE, ZERO],
    off: ZERO,
};

/// One entry per held end of a cut, before reducing to a distance.
/// At a touch the two ends denote the same point.
#[cfg(test)]
#[derive(Debug, Default)]
pub(in crate::experimental::fill) struct Boundary {
    pub opposite: bool,
    pub ends: Vec<(usize, bool)>,
}

#[cfg(test)]
impl Boundary {
    pub fn add(&mut self, label: usize, kept: [bool; 2]) {
        for (left, keep) in [false, true].into_iter().zip(kept) {
            if keep {
                self.ends.push((label, left));
            }
        }
    }
}

/// The rim of the disk bent to one curvature below closure.
pub(in crate::experimental::fill) struct Rim {
    k: f64,
    /// The rim's squared distance from the axis, and that distance.
    square: f64,
    rho: f64,
    /// `k / 4` and `1/2 - k/4`, each over `R`.
    bend: f64,
    tilt: f64,
}

const NONE: &[f64] = &[];
const BOTH: &[f64] = &[1.0, -1.0];
const ONCE: &[f64] = &[0.0];

/// A rounded subnormal length cannot normalize a direction: hypot(s,s)
/// rounds to s for the least positive step s. Scale first in that range.
pub(in crate::experimental::fill) fn direction(p: [f64; 2], square: f64) -> (f64, [f64; 2]) {
    if square >= f64::MIN_POSITIVE {
        let length = square.sqrt();
        return (length, p.map(|v| v / length));
    }
    let scale = p[0].abs().max(p[1].abs());
    if scale == 0.0 {
        return (0.0, [1.0, 0.0]);
    }
    let [x, y] = p.map(|v| v / scale);
    let n = x.hypot(y);
    (scale * n, [x / n, y / n])
}

/// Twice the remaining height to the rim, retaining the low parts of
/// 1−x²−y² even if the squared radius itself rounded to one.
pub(in crate::experimental::fill) fn gap([a, b]: [f64; 2]) -> f64 {
    let (x, y) = if a.abs() >= b.abs() { (a, b) } else { (b, a) };
    let xx = x * x;
    let left = 1.0 - xx;
    ((-y).mul_add(y, left) - x.mul_add(x, -xx)) + ((1.0 - left) - xx)
}

impl Rim {
    /// The rim at curvature `k`; none at closure, where the rim is the far
    /// pole and has no arc.
    pub(in crate::experimental::fill) fn new(k: f64) -> Option<Self> {
        let rim = 1.0 - 0.25 * k;
        (k.is_finite() && rim > 0.0).then(|| Self {
            k,
            square: rim,
            rho: rim.sqrt(),
            bend: 0.25 * k / rim,
            tilt: (0.5 - 0.25 * k) / rim,
        })
    }

    /// The chart's point `p`, with its own `mu = sqrt(1 - k |p|² / 4)`,
    /// `gap = 1 - |p|²`, `turn = 1 - k |p|² / 2`, length `r` and unit
    /// vector `out` toward it, which is arbitrary at the centre.
    pub(in crate::experimental::fill) fn dot(
        &self,
        p: [f64; 2],
        mu: f64,
        gap: f64,
        turn: f64,
        r: f64,
        out: [f64; 2],
    ) -> Dot {
        let nu = mu / self.rho;
        Dot {
            p,
            r,
            out,
            mu,
            nu,
            gap,
            turn,
            // `mu` less the rim's radius times `r`, as the gap has it.
            low: gap / (self.square * (nu + r)),
        }
    }

    pub(in crate::experimental::fill) fn opposite(&self, own: &Dot) -> f64 {
        own.mu + self.rho * own.r
    }

    /// The chord from `own` to the farthest point of the rim that its cell
    /// holds, cut by `others`: every dot whose cell may border it, best in
    /// turn about it. None where the cell holds no point of the rim.
    pub(in crate::experimental::fill) fn reach(
        &self,
        own: &Dot,
        others: impl Iterator<Item = Dot>,
        met: &mut Vec<Cut>,
    ) -> Option<f64> {
        met.clear();
        met.extend(others.map(|other| self.meet(own, other)));
        // Opposite the dot is the rim's farthest point from it.
        if met.iter().all(|other| self.far(own, other)) {
            Some(self.opposite(own))
        } else {
            self.crossings(own, met)
                .filter(|&(.., kept)| kept)
                .map(|(at, side, _)| self.kept_chord(own, &met[at].dot, [side <= 0., side >= 0.]))
                .reduce(f64::max)
        }
    }

    /// Each point where a neighbour's line meets the rim: the neighbour,
    /// the side, and whether the cell holds the point.
    fn crossings<'a>(
        &'a self,
        own: &'a Dot,
        met: &'a [Cut],
    ) -> impl Iterator<Item = (usize, f64, bool)> + 'a {
        let count = met.len();
        met.iter().enumerate().flat_map(move |(at, line)| {
            self.meets(own, line).iter().map(move |&side| {
                // The neighbours next in turn cut it first.
                let kept = (1..count).all(|step| {
                    let round = if step % 2 == 1 {
                        step.div_ceil(2)
                    } else {
                        count - step / 2
                    };
                    self.keeps(own, line, side, &met[(at + round) % count])
                });
                (at, side, kept)
            })
        })
    }

    // `reach` has already filled `met`. Ask about crossings even when
    // the opposite point alone was sufficient for the maximum.
    #[cfg(test)]
    pub(in crate::experimental::fill) fn boundary(
        &self,
        own: &Dot,
        met: &[Cut],
        labels: &[usize],
    ) -> Boundary {
        let mut result = Boundary {
            opposite: met.iter().all(|other| self.far(own, other)),
            ..Boundary::default()
        };
        for (at, side, kept) in self.crossings(own, met) {
            if kept {
                result.add(labels[at], [side <= 0., side >= 0.]);
            }
        }
        result
    }

    /// How many points each of `others`' lines shares with the rim and how
    /// many of them the cell of `own` holds, and whether it holds the
    /// rim's point opposite `own`.
    #[cfg(test)]
    pub(in crate::experimental::fill) fn held(
        &self,
        own: &Dot,
        others: &[Dot],
    ) -> (Vec<[usize; 2]>, bool) {
        let met: Vec<_> = others.iter().map(|&other| self.meet(own, other)).collect();
        let mut counts = std::vec![[0; 2]; met.len()];
        for (at, .., kept) in self.crossings(own, &met) {
            counts[at][0] += 1;
            counts[at][1] += usize::from(kept);
        }
        (counts, met.iter().all(|other| self.far(own, other)))
    }

    /// The line `other` leaves `own`.
    fn meet(&self, own: &Dot, other: Dot) -> Cut {
        let apart = [0, 1].map(|i| other.p[i] - own.p[i]);
        let wide = apart.map(f64::abs);
        // Both the separation and the meridian enter squared products.
        // Below the normal square range a float leaf can lose its scale
        // before its error bound is formed. The centre uses a fixed axis.
        let least = f64::MIN_POSITIVE.sqrt();
        let measured = (wide[0].max(wide[1]) >= least && (own.r == 0.0 || own.r >= least))
            .then(|| self.measure(own, other, apart, wide));
        Cut {
            dot: other,
            measured,
        }
    }

    fn measure(&self, own: &Dot, other: Dot, apart: [f64; 2], wide: [f64; 2]) -> Met {
        // Near the rim the input steps can be nearly tangent. Read the
        // rise from the compensated gaps when their combined size is
        // smaller than the step. Their scale includes u for the O(u²)
        // absolute error a compensated gap may retain near zero.
        let gaps = own.gap.abs() + other.gap.abs();
        let (rise, rise_most) = if gaps < wide[0].max(wide[1]) {
            (own.gap - other.gap, gaps + f64::EPSILON)
        } else {
            let sum = [0, 1].map(|i| other.p[i] + own.p[i]);
            (
                apart[0] * sum[0] + apart[1] * sum[1],
                wide[0] * sum[0].abs() + wide[1] * sum[1].abs(),
            )
        };
        let lean = -self.bend * rise / (own.nu + other.nu);
        let lean_most = self.bend.abs() * rise_most / (own.nu + other.nu);
        let out = own.out;
        let along = apart[0] * out[0] + apart[1] * out[1];
        let along_most = wide[0] * out[0].abs() + wide[1] * out[1].abs();
        // Across from the two dots themselves where this one has a
        // direction of its own, the two products' roundings taken back:
        // the unit vector toward it is rounded, and a crossing may stand
        // nearer the meridian than that rounding.
        let (across, across_most) = if own.r == 0.0 {
            (
                out[0] * other.p[1] - out[1] * other.p[0],
                (out[0] * other.p[1]).abs() + (out[1] * other.p[0]).abs(),
            )
        } else {
            let back = own.p[1] * other.p[0];
            let across =
                (own.p[0].mul_add(other.p[1], -back) - own.p[1].mul_add(other.p[0], -back)) / own.r;
            (across, across.abs().max(FAINT / own.r))
        };
        // The squared chord between the two, over the rim's squared
        // radius: it subtracts nothing but the two dots.
        let sag = [lean * own.r - own.nu * along, own.nu * across];
        let chord = sag[0] * sag[0] + sag[1] * sag[1];
        let (a, a_most) = if own.turn.abs() < 0.5 {
            // By the equator a step outward hardly moves the lift from
            // the axis, and the two terms of that move cancel; the chord
            // and the rise fix it instead.
            let sag = [
                lean_most * own.r + own.nu * along_most,
                own.nu * across_most,
            ];
            let (level, scale) = (0.5 * own.turn / (1.0 - 0.25 * self.k), own.r * own.nu);
            (
                (level * rise - 0.5 * chord) / scale,
                (level.abs() * rise_most + 0.5 * (sag[0] * sag[0] + sag[1] * sag[1])) / scale,
            )
        } else {
            (
                other.nu * along + lean * own.r,
                other.nu * along_most + lean_most * own.r,
            )
        };
        // The two chords to the rim's nearest point differ by what the
        // gaps and the two `nu` differ by; the neighbour's swings off the
        // dot's meridian besides.
        let both = own.r + other.r;
        let spread = if both > 0.0 {
            [rise / both, rise_most / both]
        } else {
            [0.0; 2]
        };
        let under = self.square * (own.nu + own.r) * (other.nu + other.r);
        let drop = Rough::of(
            -(rise * (own.nu + own.r) + own.gap * (lean + spread[0])) / under,
            (rise_most * (own.nu + own.r) + own.gap.abs() * (lean_most + spread[1])) / under,
        );
        let toward = other.p[0] * out[0] + other.p[1] * out[1];
        let across = Rough::of(across, across_most);
        let swing = if other.r == 0.0 {
            ZERO
        } else if toward >= 0.0 {
            let twice = 2.0 * other.nu / (other.r + toward);
            across.times(&across).times(&Rough::of(twice, twice))
        } else {
            let swing = other.nu * (2.0 * (other.r - toward));
            Rough::of(swing, swing)
        };
        let lows = Rough::of(other.low + own.low, other.low.abs() + own.low.abs());
        // Half the difference of the two squared chords, and of the two
        // distances from the axis.
        let half = drop.times(&lows).times(&HALF);
        let grade = Rough::of(
            other.nu * spread[0] + lean * own.r,
            other.nu * spread[1] + lean_most * own.r,
        );
        let reach = own.r * own.nu;
        let e = half.plus(&swing.times(&HALF));
        Met {
            line: Line {
                n: [
                    Rough::of(a, a_most),
                    across.times(&Rough::of(other.nu, other.nu)),
                ],
                e,
            },
            level: Rough::of(self.tilt * rise, self.tilt.abs() * rise_most),
            span: Rough::of(reach, reach)
                .times(&swing)
                .minus(&half.times(&half.plus(&grade).plus(&grade))),
        }
    }

    /// The sides on which `met`'s line crosses the rim.
    fn meets(&self, own: &Dot, met: &Cut) -> &'static [f64] {
        match met.measured.as_ref().and_then(|m| m.span.sign()) {
            Some(sign) if sign > 0.0 => BOTH,
            Some(_) => NONE,
            None => self.exactly([own, &met.dot], |exact| {
                let line = exact.line(1);
                match span(&exact.rim, &line).sign() {
                    Some(sign) if sign > 0.0 => BOTH,
                    // A dot straight above or below this one leaves no
                    // line.
                    Some(sign) if sign == 0.0 && inner(&line.n, &line.n).sign() != Some(0.0) => {
                        ONCE
                    }
                    _ => NONE,
                }
            }),
        }
    }

    /// Write `t = |mu_p q - mu_q p|²` for the squared chord between
    /// the sites, `z = mu_p mu_q (p × q)`, `g,h` for their gaps, and
    /// `N = |n|² = t - k (g-h)²/4`. At either crossing
    /// `x = (c n ± sqrt(D) n⊥)/N`, substitute `x` into the squared chord
    /// `mu_p² + R |p|² - 2 mu_p p·x`. The larger value has numerator
    /// `w = (|z| + sqrt(D))² + t (t + k g h)/4` over `N`. The product
    /// of the two values is `t (D + (g+h)²/4)/N`, so the smaller needs
    /// no subtraction. Positive `z` puts the larger to the left.
    pub(in crate::experimental::fill) fn kept_chord(
        &self,
        own: &Dot,
        other: &Dot,
        [right, left]: [bool; 2],
    ) -> f64 {
        // Both defining dots have the same chord here. For either, it
        // lies between |mu-rho*r| and mu+rho*r, and |mu-1| is at most
        // |(rho*r)^2-r^2| since mu² = 1 + (rho*r)^2 - r². If both r
        // and rho*r are <= 2^-55, even with their rounding, the whole
        // interval is strictly inside the rounding bin of 1 (halfway
        // below at 1-2^-54).
        if own.r.min(other.r) * self.rho.max(1.0) <= f64::EPSILON / 8.0 {
            return 1.0;
        }
        let ([x, y], [u, v]) = (own.p, other.p);
        // Take the two tails together before adding them back. Almost
        // coincident dots can lose the whole turn in the high parts.
        let (a, b) = (x * v, y * u);
        let cross = (a - b) + (x.mul_add(v, -a) - y.mul_add(u, -b));
        let z = own.mu * other.mu * cross;
        let far = if cross < 0.0 { right } else { left };
        let exact = || self.exactly([own, other], |e| e.chord([right, left]));
        let (g, h) = (own.gap, other.gap);
        let (dx, dy) = (u - x, v - y);
        let gaps = g.abs() + h.abs();
        let rise = if gaps < dx.abs().max(dy.abs()) {
            g - h
        } else {
            dx.mul_add(x + u, dy * (y + v))
        };
        let quarter = 0.25 * self.k;
        let norm = |x: f64, y: f64| x.mul_add(x, y * y);
        // Under a large negative bend the radial subtraction may lose
        // most of the chord. Multiply by the conjugate squared length:
        // their product is the squared rise plus four times z².
        let t = if quarter < -1.0 {
            if x * u + y * v > 0.0 {
                norm(rise, 2.0 * z) / norm(own.mu * u + other.mu * x, own.mu * v + other.mu * y)
            } else {
                norm(own.mu * u - other.mu * x, own.mu * v - other.mu * y)
            }
        } else {
            let lean = quarter * rise / (own.mu + other.mu);
            norm(own.mu * dx + lean * x, own.mu * dy + lean * y)
        };
        let n = t - quarter * rise * rise;
        let offset = 0.25 * t + quarter * g * h;
        // D = R t - (g-h)²/4. Expand around the two gaps instead,
        // so even a radial step beside the rim retains its small span.
        let slope = 0.5 - quarter;
        let span = t.mul_add(slope * (g + h) + offset, z * z);
        let size = z * z + t * (slope.abs() * gaps + 0.25 * t + (quarter * g * h).abs());
        // Ask the defining sites again if the line is close to tangent,
        // the horizontal normal is lost, or the products lose scale.
        let resolved = n > 0.125 * t && n.is_finite() && span > 0.125 * size;
        if !resolved || t <= f64::MIN_POSITIVE.sqrt() {
            return exact();
        }
        let sum = z.abs() + span.sqrt();
        let w = sum.mul_add(sum, t * offset);
        if !(w > 0.125 * sum * sum && w.is_normal()) {
            return exact();
        }
        if far {
            (w / n).sqrt()
        } else if span < -g * h {
            // The gaps straddle the rim. In the near root, span plus
            // (g+h)²/4 is then smaller than (|g|+|h|)²/4: rounding each
            // gap before they cancel can dominate the whole numerator.
            exact()
        } else {
            let mean = 0.5 * (g + h);
            (t * (mean.mul_add(mean, span) / w)).sqrt()
        }
    }

    fn keeps(&self, own: &Dot, met: &Cut, side: f64, other: &Cut) -> bool {
        met.measured
            .as_ref()
            .zip(other.measured.as_ref())
            .and_then(|(m, o)| {
                keeps(&NEAR, &m.line, side, &o.line)
                    .or_else(|| keeps(&AXIS, &m.axial(), side, &o.axial()))
            })
            .unwrap_or_else(|| {
                self.exactly([own, &met.dot, &other.dot], |exact| {
                    keeps(&exact.axis, &exact.line(1), side, &exact.line(2)) == Some(true)
                })
            })
    }

    fn far(&self, own: &Dot, met: &Cut) -> bool {
        match met.measured.as_ref().and_then(|m| {
            let lean = &m.line.n[0];
            m.line.e.plus(lean).plus(lean).sign()
        }) {
            Some(sign) => sign >= 0.0,
            None => self.exactly([own, &met.dot], |exact| {
                far(&exact.rim, &exact.seats[0].aim, &exact.line(1)) == Some(true)
            }),
        }
    }

    /// Asks of `dots` in whole numbers: of the rim, the first dot, and
    /// the lines the others leave it.
    fn exactly<const N: usize, T>(
        &self,
        dots: [&Dot; N],
        ask: impl for<'a, 's> Fn(&Exact<'a, 's>) -> T,
    ) -> T {
        asked(|room| {
            let whole = |value: f64| Whole::of(value, room);
            let quarter = whole(self.k).times(&whole(0.25));
            let under = dots.map(|dot| {
                let p = dot.p.map(whole);
                let square = p[0].times(&p[0]).plus(&p[1].times(&p[1]));
                whole(1.0).minus(&quarter.times(&square))
            });
            let many = |value| Many::of(value, &under);
            let seats: [_; N] = core::array::from_fn(|slot| {
                let dot = dots[slot];
                let p = dot.p.map(|part| many(whole(part)));
                let s = inner(&p, &p);
                Seat {
                    // The centre has the direction it was given.
                    aim: if s.sign() == Some(0.0) {
                        dot.out.map(|part| many(whole(part)))
                    } else {
                        p.clone()
                    },
                    m: Many::root(slot, &under),
                    p,
                    s,
                }
            });
            let (rim, zero) = (many(whole(1.0).minus(&quarter)), many(whole(0.0)));
            ask(&Exact {
                axis: Anchor {
                    off: zero.minus(&rim),
                    at: [zero.clone(), zero],
                },
                rim,
                half: many(whole(0.5).minus(&quarter)),
                seats: &seats,
            })
        })
    }
}

const ZERO: Rough = Rough {
    value: 0.0,
    most: 0.0,
};
const ONE: Rough = Rough {
    value: 1.0,
    most: 1.0,
};
const HALF: Rough = Rough {
    value: 0.5,
    most: 0.5,
};
