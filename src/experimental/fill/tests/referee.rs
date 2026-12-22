//! A referee for one cell's radius that shares nothing with the readers.
//!
//! Every surface here has a plane of addresses in which its circles are
//! circles, and lifted to the bowl `z = |x|²` every circle is the bowl's
//! cut by a plane. The points as near one dot as another lie on such a
//! plane, the rim on another, and the squared chord from a dot is the
//! ratio of two heights above planes. So a cell is the part of the bowl
//! under its neighbours' planes and the rim's, and its farthest point is
//! one of finitely many: where two of those planes cross the bowl, where a
//! circle about the dot touches one plane's circle, or the point opposite
//! the dot. Each is a root of one quadratic. The curvature enters the
//! planes and the last ratio and nothing else, and flat is curvature zero.
//!
//! Exact: every decision. The addresses are taken as the numbers their
//! floats are, each coordinate one float or the sum of two, in whole steps
//! of the finest among them. A signed whole number is kept as two sums
//! that only grow, [`Sum`], and its sign is read by comparing them, so
//! nothing is subtracted and nothing cancels. A root is a whole part and a
//! whole multiple of one square root, and its sign is read by comparing
//! squares.
//!
//! Rounded once: each candidate radius is compared exactly to the half
//! steps beside its float estimate. An exact tie takes the even float,
//! including at zero and at changes of binade. Rounding is monotone: the
//! largest of these rounded candidates is the correctly rounded maximum.
//!
//! Not judged: an address that is not finite or lies off the surface, and
//! a curvature of four or more, where the surface closes and has no rim.

use super::curved::crowded;
use super::{centers, radii};
use core::cmp::Ordering::{self, Equal, Greater, Less};
use std::{println, vec, vec::Vec};

pub(super) mod clipping;
mod cover;
mod frames;
mod lift;
mod rim;
mod turn;

/// An unsigned whole number of any length, least limb first, with no zero
/// limb on top.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
struct Whole(Vec<u64>);

impl Whole {
    fn of(value: u64) -> Self {
        Self(if value == 0 { Vec::new() } else { vec![value] })
    }

    fn bits(&self) -> u64 {
        self.0.last().map_or(0, |top| {
            64 * self.0.len() as u64 - u64::from(top.leading_zeros())
        })
    }

    /// Times two to the `by`.
    fn raised(&self, by: u64) -> Self {
        if self.0.is_empty() {
            return Self::default();
        }
        let shift = by % 64;
        let mut limbs = vec![0; (by / 64) as usize];
        let mut carry = 0;
        for &limb in &self.0 {
            limbs.push(limb << shift | carry);
            carry = if shift == 0 { 0 } else { limb >> (64 - shift) };
        }
        if carry != 0 {
            limbs.push(carry);
        }
        Self(limbs)
    }

    fn plus(&self, other: &Self) -> Self {
        let (long, short) = if self.0.len() < other.0.len() {
            (other, self)
        } else {
            (self, other)
        };
        let mut limbs = Vec::with_capacity(long.0.len() + 1);
        let mut carry = false;
        for (at, &limb) in long.0.iter().enumerate() {
            let (sum, first) = limb.overflowing_add(short.0.get(at).copied().unwrap_or(0));
            let (sum, second) = sum.overflowing_add(u64::from(carry));
            limbs.push(sum);
            carry = first || second;
        }
        if carry {
            limbs.push(1);
        }
        Self(limbs)
    }

    /// The difference from a number no larger: used once, for a figure.
    fn less(&self, other: &Self) -> Self {
        let mut limbs = Vec::with_capacity(self.0.len());
        let mut borrow = false;
        for (at, &limb) in self.0.iter().enumerate() {
            let (rest, first) = limb.overflowing_sub(other.0.get(at).copied().unwrap_or(0));
            let (rest, second) = rest.overflowing_sub(u64::from(borrow));
            limbs.push(rest);
            borrow = first || second;
        }
        while limbs.last() == Some(&0) {
            limbs.pop();
        }
        Self(limbs)
    }

    fn times(&self, other: &Self) -> Self {
        if self.0.is_empty() || other.0.is_empty() {
            return Self::default();
        }
        let mut limbs = vec![0_u64; self.0.len() + other.0.len()];
        // A power-of-two scale leaves low zero limbs on either operand.
        // In each row, the right-hand prefix leaves the accumulator and carry unchanged.
        let start = other.0.iter().take_while(|&&limb| limb == 0).count();
        for (low, &a) in self.0.iter().enumerate() {
            // Widely separated exponents leave whole rows of zero products.
            if a == 0 {
                continue;
            }
            let mut carry = 0_u128;
            for (high, &b) in other.0.iter().enumerate().skip(start) {
                let sum = u128::from(a) * u128::from(b) + u128::from(limbs[low + high]) + carry;
                limbs[low + high] = sum as u64;
                carry = sum >> 64;
            }
            limbs[low + other.0.len()] = carry as u64;
        }
        while limbs.last() == Some(&0) {
            limbs.pop();
        }
        Self(limbs)
    }

    /// Rounded to the nearest float part, once.
    fn shown(&self) -> Shown {
        let bits = self.bits();
        if bits <= 64 {
            return Shown::settled(self.0.first().copied().unwrap_or(0) as f64, 0);
        }
        let (limb, shift) = (((bits - 64) / 64) as usize, (bits - 64) % 64);
        let mut top = self.0[limb] >> shift;
        let mut dropped = self.0[..limb].iter().any(|&low| low != 0);
        if shift > 0 {
            top |= self.0[limb + 1] << (64 - shift);
            dropped |= self.0[limb] << (64 - shift) != 0;
        }
        // Eleven bits lie below a float's last place here, so one bit
        // standing for all that was dropped keeps the rounding right.
        Shown::settled((top | u64::from(dropped)) as f64, (bits - 64) as i64)
    }
}

impl Ord for Whole {
    fn cmp(&self, other: &Self) -> Ordering {
        (self.0.len().cmp(&other.0.len()))
            .then_with(|| self.0.iter().rev().cmp(other.0.iter().rev()))
    }
}

impl PartialOrd for Whole {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

/// A signed whole number as two sums that only grow: all that was added
/// and all that was taken. Its sign is which is larger.
#[derive(Clone, Debug, Default)]
struct Sum {
    added: Whole,
    taken: Whole,
}

impl Sum {
    fn of(negative: bool, size: Whole) -> Self {
        if negative {
            Self {
                added: Whole::default(),
                taken: size,
            }
        } else {
            Self {
                added: size,
                taken: Whole::default(),
            }
        }
    }

    fn one() -> Self {
        Self::of(false, Whole::of(1))
    }

    fn sign(&self) -> Ordering {
        self.added.cmp(&self.taken)
    }

    fn against(&self, other: &Self) -> Ordering {
        (self.added.plus(&other.taken)).cmp(&self.taken.plus(&other.added))
    }

    fn turned(&self) -> Self {
        Self {
            added: self.taken.clone(),
            taken: self.added.clone(),
        }
    }

    fn plus(&self, other: &Self) -> Self {
        Self {
            added: self.added.plus(&other.added),
            taken: self.taken.plus(&other.taken),
        }
    }

    fn less(&self, other: &Self) -> Self {
        Self {
            added: self.added.plus(&other.taken),
            taken: self.taken.plus(&other.added),
        }
    }

    fn twice(&self) -> Self {
        self.plus(self)
    }

    fn times(&self, other: &Self) -> Self {
        Self {
            added: (self.added.times(&other.added)).plus(&self.taken.times(&other.taken)),
            taken: (self.added.times(&other.taken)).plus(&self.taken.times(&other.added)),
        }
    }

    /// Its size, rounded once: the one subtraction, made for a figure
    /// after every decision.
    fn shown(&self) -> Shown {
        if self.added < self.taken {
            self.taken.less(&self.added).shown()
        } else {
            self.added.less(&self.taken).shown()
        }
    }
}

/// A figure for showing: a float part in `[1, 2)`, or zero, times two to a
/// whole power, so no size is out of range before the last step.
#[derive(Clone, Copy)]
struct Shown {
    part: f64,
    power: i64,
}

impl Shown {
    fn settled(part: f64, power: i64) -> Self {
        if part == 0.0 {
            return Self { part, power: 0 };
        }
        let bits = part.to_bits();
        Self {
            part: f64::from_bits(bits & !(0x7ff << 52) | 1023 << 52),
            power: power + (bits >> 52 & 0x7ff) as i64 - 1023,
        }
    }

    fn times(self, other: Self) -> Self {
        Self::settled(self.part * other.part, self.power + other.power)
    }

    fn over(self, other: Self) -> Self {
        Self::settled(self.part / other.part, self.power - other.power)
    }

    fn plus(self, other: Self) -> Self {
        let (large, small) = if self.power < other.power {
            (other, self)
        } else {
            (self, other)
        };
        // A part more than sixty-four places down is under `2⁻⁶³` of the
        // sum, and a zero part adds nothing.
        if small.part == 0.0 || large.power - small.power > 64 {
            return large;
        }
        let down = 2.0_f64.powi((small.power - large.power) as i32);
        Self::settled(large.part + small.part * down, large.power)
    }

    fn root(self) -> Self {
        let odd = self.power.rem_euclid(2);
        Self::settled(
            (self.part * (1 + odd) as f64).sqrt(),
            (self.power - odd) / 2,
        )
    }

    /// The power is applied in two halves: a float holds neither two to
    /// the power a tiny radius needs nor its reciprocal.
    fn float(self) -> f64 {
        let power = self.power.clamp(-2200, 2200) as i32;
        self.part * 2.0_f64.powi(power / 2) * 2.0_f64.powi(power - power / 2)
    }
}

/// A plane over the address plane: the weights of `x`, `y`, `z` and one.
type Plane = [Sum; 4];

fn dot(a: &[Sum], b: &[Sum]) -> Sum {
    (a.iter().zip(b)).fold(Sum::default(), |sum, (a, b)| sum.plus(&a.times(b)))
}

fn cross(a: &[Sum], b: &[Sum]) -> [Sum; 3] {
    [
        a[1].times(&b[2]).less(&a[2].times(&b[1])),
        a[2].times(&b[0]).less(&a[0].times(&b[2])),
        a[0].times(&b[1]).less(&a[1].times(&b[0])),
    ]
}

/// The one point three planes share, as four weights; all zero when they
/// share a line.
fn shared(planes: [&Plane; 3]) -> Plane {
    core::array::from_fn(|skip| {
        let row = |plane: &Plane| -> Vec<Sum> {
            (0..4)
                .filter(|&at| at != skip)
                .map(|at| plane[at].clone())
                .collect()
        };
        let minor = dot(&row(planes[0]), &cross(&row(planes[1]), &row(planes[2])));
        if skip % 2 == 0 { minor } else { minor.turned() }
    })
}

/// The sign of `whole + root·√under`, with `under` not negative.
fn sign(whole: &Sum, root: &Sum, under: &Sum) -> Ordering {
    let rooted = if under.sign() == Equal {
        Equal
    } else {
        root.sign()
    };
    match (whole.sign(), rooted) {
        (side, Equal) | (Equal, side) => side,
        (whole_side, root_side) if whole_side == root_side => whole_side,
        (whole_side, root_side) => {
            match (whole.times(whole)).against(&root.times(root).times(under)) {
                Greater => whole_side,
                Less => root_side,
                Equal => Equal,
            }
        }
    }
}

/// `whole + root·√under`, known not to be negative, rounded with nothing
/// cancelling: where the two parts pull apart it is the exact difference
/// of their squares over their sum.
fn shown(whole: &Sum, root: &Sum, under: &Sum) -> Shown {
    let sum = whole.shown().plus(root.shown().times(under.shown().root()));
    let apart = under.sign() != Equal
        && matches!(
            (whole.sign(), root.sign()),
            (Less, Greater) | (Greater, Less)
        );
    if apart {
        let squares = (whole.times(whole)).less(&root.times(root).times(under));
        squares.shown().over(sum)
    } else {
        sum
    }
}

/// A point of the bowl on the line two planes share: `(base + t·along)`
/// over `scale`, with `t = (whole + root·√under) / over`, and `scale` and
/// `over` positive.
struct Point {
    base: [Sum; 3],
    along: [Sum; 3],
    scale: Sum,
    whole: Sum,
    root: Sum,
    over: Sum,
    under: Sum,
}

impl Point {
    /// Its height above a plane times the positive `scale·over`: a whole
    /// part and a multiple of `√under`.
    fn above(&self, plane: &Plane) -> (Sum, Sum) {
        let rate = dot(&plane[..3], &self.along);
        let level = dot(&plane[..3], &self.base).plus(&plane[3].times(&self.scale));
        (
            level.times(&self.over).plus(&rate.times(&self.whole)),
            rate.times(&self.root),
        )
    }

    fn side(&self, plane: &Plane) -> Ordering {
        let (whole, root) = self.above(plane);
        sign(&whole, &root, &self.under)
    }
}

/// Where two planes cross the bowl: two points, one where they touch it or
/// both stand upright, none where they miss it or never meet.
fn meet(first: &Plane, second: &Plane) -> Vec<Point> {
    let along = cross(&first[..3], &second[..3]);
    let scale = dot(&along, &along);
    if scale.sign() == Equal {
        return Vec::new();
    }
    let (a, b) = (cross(&second[..3], &along), cross(&along, &first[..3]));
    let base: [Sum; 3] = core::array::from_fn(|at| {
        (first[3].times(&a[at]))
            .plus(&second[3].times(&b[at]))
            .turned()
    });
    // On the bowl, `square·t² + linear·t + constant = 0`.
    let square = dot(&along[..2], &along[..2]);
    let linear = dot(&base[..2], &along[..2])
        .twice()
        .less(&scale.times(&along[2]));
    let constant = dot(&base[..2], &base[..2]).less(&scale.times(&base[2]));
    let point = |whole: Sum, root: Sum, over: Sum, under: Sum| Point {
        base: base.clone(),
        along: along.clone(),
        scale: scale.clone(),
        whole,
        root,
        over,
        under,
    };
    let none = Sum::default;
    if square.sign() == Equal {
        return match linear.sign() {
            Equal => Vec::new(),
            Less => vec![point(constant, none(), linear.turned(), none())],
            Greater => vec![point(constant.turned(), none(), linear, none())],
        };
    }
    let under = (linear.times(&linear)).less(&square.times(&constant).twice().twice());
    let (whole, over) = (linear.turned(), square.twice());
    match under.sign() {
        Less => Vec::new(),
        Equal => vec![point(whole, none(), over, none())],
        Greater => vec![
            point(whole.clone(), Sum::one(), over.clone(), under.clone()),
            point(whole, Sum::one().turned(), over, under),
        ],
    }
}

/// A float as a sign, a whole count and the power of two it counts in.
fn parts(value: f64) -> Option<(bool, u64, i64)> {
    if !value.is_finite() {
        return None;
    }
    let bits = value.to_bits();
    let (raw, low) = (bits >> 52 & 0x7ff, bits & ((1 << 52) - 1));
    let (count, power) = if raw == 0 {
        (low, -1074)
    } else {
        (low | 1 << 52, raw as i64 - 1075)
    };
    if count == 0 {
        return Some((false, 0, 0));
    }
    let spare = count.trailing_zeros();
    Some((bits >> 63 == 1, count >> spare, power + i64::from(spare)))
}

/// Show the radius whose square is `2^(2*power) * chord / (heavy * deep)`,
/// where chord and deep each have the form `a + b√under` and the denominator
/// is positive. The estimate locates the search; only exact signs end it.
fn radius_figure(chord: (Sum, Sum), deep: (Sum, Sum), under: &Sum, heavy: &Sum, power: i64) -> f64 {
    let below = heavy.shown().times(shown(&deep.0, &deep.1, under));
    let ratio = shown(&chord.0, &chord.1, under).over(below);
    let estimate = Shown {
        part: ratio.part,
        power: ratio.power + 2 * power,
    }
    .root()
    .float();
    let bottom = (deep.0.times(heavy), deep.1.times(heavy));
    // The boundary just above a finite nonnegative float n. If its
    // significand is m and its step is 2^e, that midpoint is exactly
    // (2m+1)·2^(e−1). This also holds below the least normal, and at
    // MAX where the next ideal binade rounds to infinity.
    let above = |bits: u64| {
        let bin = bits >> 52;
        let m = (bits & ((1 << 52) - 1)) | (u64::from(bin != 0) << 52);
        let midpoint = Whole::of(2 * m + 1);
        let shift = 2 * (bin.max(1) as i64 - 1076 - power);
        let square = Sum::of(false, midpoint.times(&midpoint).raised(shift.max(0) as u64));
        let difference = |a: &Sum, b: &Sum| {
            let by = (-shift).max(0) as u64;
            let b = b.times(&square);
            Sum {
                added: a.added.raised(by).plus(&b.taken),
                taken: a.taken.raised(by).plus(&b.added),
            }
        };
        match sign(
            &difference(&chord.0, &bottom.0),
            &difference(&chord.1, &bottom.1),
            under,
        ) {
            Equal => !bits.is_multiple_of(2),
            order => order == Greater,
        }
    };
    let mut n = estimate.min(f64::MAX).to_bits();
    if above(n) {
        n += 1;
        while n < f64::INFINITY.to_bits() && above(n) {
            n += 1;
        }
    } else {
        while n != 0 && !above(n - 1) {
            n -= 1;
        }
    }
    f64::from_bits(n)
}

/// The chord from the dot at address `sites[at]` to the farthest point of
/// its cell, on the disk of curvature `k` whose rim is a chord of one from
/// the pole at address zero; zero where its cell misses the disk. Sites at
/// the dot's own address share its cell. `None` where it does not judge.
pub(super) fn reach(k: f64, sites: &[[f64; 2]], at: usize) -> Option<f64> {
    let wide: Vec<Wide> = sites.iter().map(|site| site.map(|x| [x, 0.0])).collect();
    reach_wide(k, &wide, at)
}

/// Judge chart sites (not affine addresses); reuse the converted layout
/// and the cover replay's certified nearest-site subset for every cell.
pub(super) fn chart_cells(k: f64, dots: &[[f64; 2]]) -> impl FnMut(usize) -> f64 {
    let spots: Vec<_> = dots.iter().map(|&p| cover::address(k, p)).collect();
    let mut order = Vec::new();
    move |at| {
        if spots.len() <= 16 {
            reach_wide(k, &spots, at)
        } else {
            cover::nearest(k, &spots, at, &mut order).map(|(r, _)| r)
        }
        .unwrap_or_else(|| panic!("referee cannot judge site {at} at k={k}"))
    }
}

/// An address to twice a float's width: each coordinate the exact sum of
/// two floats.
type Wide = [[f64; 2]; 2];

/// A dot among addresses in whole numbers: the planes that bound its
/// cell, one for each site at another address in the order given and
/// last the rim's, and what measures a chord from it.
struct Stage {
    planes: Vec<Plane>,
    /// The squared chord from the dot is `gauge` over `depth`, to a factor.
    gauge: Plane,
    depth: Plane,
    /// A quarter of the curvature is `bend / unit`.
    bend: Sum,
    unit: Sum,
    own: [Sum; 2],
    /// The dot's squared address, and its weight.
    far: Sum,
    heavy: Sum,
    /// Lengths are in steps of two to the `step`, and the quarter was
    /// cleared by two to the `halved`.
    step: i64,
    halved: i64,
}

fn stage(k: f64, sites: &[Wide], at: usize) -> Option<Stage> {
    let (bent, count, lift) = parts(k)?;
    let mut step = 0;
    let mut split = Vec::with_capacity(sites.len());
    for [x, y] in sites {
        let terms = [parts(x[0])?, parts(x[1])?, parts(y[0])?, parts(y[1])?];
        for (_, count, power) in terms {
            if count != 0 {
                step = step.min(power);
            }
        }
        split.push(terms);
    }
    // Lengths in steps of two to the `step`: every address a whole number.
    let two = |power: i64| Whole::of(1).raised(power as u64);
    let whole = |(negative, count, power): (bool, u64, i64)| {
        Sum::of(negative, Whole::of(count).raised((power - step) as u64))
    };
    let sites: Vec<[Sum; 2]> = split
        .iter()
        .map(|&[x, low, y, lower]| [whole(x).plus(&whole(low)), whole(y).plus(&whole(lower))])
        .collect();

    // A quarter of the curvature, in those steps, is `bend / unit`.
    let quarter = lift - 2 + 2 * step;
    let (bend, unit, halved) = if count == 0 || quarter >= 0 {
        let size = Whole::of(count).raised(quarter.max(0) as u64);
        (Sum::of(bent, size), Sum::one(), 0)
    } else {
        (
            Sum::of(bent, Whole::of(count)),
            Sum::of(false, two(-quarter)),
            -quarter,
        )
    };
    // The rim, a chord of one from the pole: `(1 - k/4) z = 1`, times a
    // power of two that clears the quarter.
    let room = if count == 0 { 0 } else { (2 - lift).max(0) };
    let quarter = Whole::of(count).raised((lift - 2 + room).max(0) as u64);
    let open = Sum::of(false, two(room)).less(&Sum::of(bent, quarter));
    if open.sign() != Greater {
        return None;
    }
    let none = Sum::default;
    let rim: Plane = [none(), none(), open, Sum::of(true, two(room - 2 * step))];

    let square = |site: &[Sum; 2]| dot(site, site);
    let weight = |site: &[Sum; 2]| unit.plus(&bend.times(&square(site)));
    if sites.iter().any(|site| weight(site).sign() != Greater) {
        return None;
    }
    let own = &sites[at];
    let (far, heavy) = (square(own), weight(own));
    // The squared chord from the dot is `gauge` over `depth`, to a factor.
    let gauge: Plane = [
        own[0].twice().turned(),
        own[1].twice().turned(),
        Sum::one(),
        far.clone(),
    ];
    let depth: Plane = [none(), none(), bend.clone(), unit.clone()];

    let mut planes: Vec<Plane> = Vec::with_capacity(sites.len());
    for other in &sites {
        if other[0].against(&own[0]) == Equal && other[1].against(&own[1]) == Equal {
            continue;
        }
        let (size, load) = (square(other), weight(other));
        let lean = |axis: usize| {
            (own[axis].times(&load))
                .less(&other[axis].times(&heavy))
                .twice()
                .turned()
        };
        planes.push([
            lean(0),
            lean(1),
            load.less(&heavy),
            far.times(&load).less(&size.times(&heavy)),
        ]);
    }
    planes.push(rim);
    Some(Stage {
        planes,
        gauge,
        depth,
        own: own.clone(),
        far,
        heavy,
        bend,
        unit,
        step,
        halved,
    })
}

/// [`reach`] among addresses given to twice a float's width.
fn reach_wide(k: f64, sites: &[Wide], at: usize) -> Option<f64> {
    inspect(k, sites, at, |_, _, _| {})
}

fn inspect(
    k: f64,
    sites: &[Wide],
    at: usize,
    mut held: impl FnMut(&Point, &[Plane], &[Sum; 2]),
) -> Option<f64> {
    let Stage {
        planes,
        gauge,
        depth,
        bend,
        unit,
        own,
        far,
        heavy,
        step,
        halved,
    } = stage(k, sites, at)?;
    let none = Sum::default;

    let mut points = Vec::new();
    for (index, first) in planes.iter().enumerate() {
        for second in &planes[index + 1..] {
            points.extend(meet(first, second));
        }
        // Where a circle about the dot touches this plane's circle: on
        // the plane paired with the point the dot's circles all share.
        let pole = shared([&gauge, &depth, first]);
        let pair = if pole.iter().all(|part| part.sign() == Equal) {
            // Every point of this circle is equally far: any will do.
            [none(), Sum::one(), none(), none()]
        } else {
            [
                pole[0].twice(),
                pole[1].twice(),
                pole[3].turned(),
                pole[2].turned(),
            ]
        };
        points.extend(meet(first, &pair));
    }
    if bend.sign() == Greater && far.sign() == Greater {
        // The point opposite the dot, at `-a / (k/4 · |a|²)`.
        let over = bend.times(&far);
        let across = |axis: usize| own[axis].times(&unit).times(&over).turned();
        points.push(Point {
            base: [across(0), across(1), unit.times(&unit).times(&far)],
            along: [none(), none(), none()],
            scale: over.times(&over),
            whole: none(),
            root: none(),
            over: Sum::one(),
            under: none(),
        });
    }

    let mut radius = 0.0_f64;
    for point in &points {
        if planes.iter().all(|plane| point.side(plane) != Greater) {
            held(point, &planes, &own);
            let (chord, deep) = (point.above(&gauge), point.above(&depth));
            radius = radius.max(radius_figure(
                chord,
                deep,
                &point.under,
                &heavy,
                step + halved,
            ));
        }
    }
    Some(radius)
}

/// Whether two readings differ by no more than the stated calculation's
/// budget, in parts of 2⁻⁵³. A zero budget requires equality.
fn reads(judged: Option<f64>, stated: f64, roundings: f64) -> bool {
    let allowed = roundings * (f64::EPSILON / 2.0);
    judged.is_some_and(|radius| (radius - stated).abs() <= allowed * stated)
}

#[test]
fn a_lone_site_reaches_the_far_rim() {
    assert!(reads(reach(0.0, &[[0.25, 0.0]], 0), 1.25, 0.0));
    // From the pole every rim point is as far: a bowl's rim is a chord of
    // one away at any curvature.
    assert!(reads(reach(2.0, &[[0.0, 0.0]], 0), 1.0, 0.0));
}

#[test]
fn an_inner_cell_of_a_square_patch_reaches_half_a_diagonal() {
    let patch: Vec<[f64; 2]> = (-2..=2)
        .flat_map(|i| (-2..=2).map(move |j| [f64::from(i) / 8.0, f64::from(j) / 8.0]))
        .collect();
    assert!(reads(reach(0.0, &patch, 12), (1.0_f64 / 128.0).sqrt(), 1.0));
}

#[test]
fn the_published_origin_reaches_the_rim() {
    let step = 2.0_f64.powi(-56);
    let sites = [
        [0.0, 0.0],
        [0.0, step],
        [19.0 / 32.0, 21.0 / 32.0],
        [0.0, -step],
    ];
    assert!(reads(reach(0.0, &sites, 0), 1.0, 0.0));
}

#[test]
fn a_cell_touching_the_rim_at_one_point_reads_it_and_a_step_further_out_reads_nothing() {
    // The line halfway between the dot and the centre touches the rim.
    assert!(reads(reach(0.0, &[[2.0, 0.0], [0.0, 0.0]], 0), 1.0, 0.0));
    let further = f64::from_bits(2.0_f64.to_bits() + 1);
    assert_eq!(reach(0.0, &[[further, 0.0], [0.0, 0.0]], 0), Some(0.0));
}

#[test]
fn a_cell_meeting_the_disk_at_one_corner_reads_it_and_a_step_further_out_reads_nothing() {
    // The three sites' one corner is where the first axis leaves the disk,
    // and the first site's cell lies outward of it. The nearer site is read
    // about itself and the farther about the centre.
    for size in [0.5, 4.0] {
        for (out, want) in [(1.0, size), (1.0 + 2.0_f64.powi(-50), 0.0)] {
            let sites = [[out + size, 0.0], [out, size], [out, -size]];
            assert!(reads(reach(0.0, &sites, 0), want, 0.0));
            assert_eq!(radii(&sites).unwrap()[0], want, "{sites:?}");
        }
    }
}

#[test]
fn a_corner_a_float_step_off_the_rim_is_placed_by_the_sites() {
    // Each first site's cell meets the disk at its one corner or not at
    // all, the corner too near the rim for its rounded place to tell.
    for (sites, want) in [
        (
            [
                [-1.493599050965814, 0.1384264243344455],
                [-0.7867597921591318, -0.3619516949010184],
                [-0.7068392588066823, 0.5003781192354639],
            ],
            0.5,
        ),
        (
            [
                [0.32922205386958064, 1.4634250371118758],
                [-0.25784339262289946, 0.8267507392683199],
                [0.5870654464924802, 0.636674297843556],
            ],
            0.0,
        ),
        (
            [
                [5.0, 0.0],
                [-0.9999999999999996, 3.464101615137755],
                [-0.9999999999999996, -3.464101615137755],
            ],
            0.0,
        ),
    ] {
        assert!(reads(reach(0.0, &sites, 0), want, 0.0));
        assert!(
            reads(Some(radii(&sites).unwrap()[0]), want, 8.0),
            "{sites:?}"
        );
    }
}

#[test]
fn an_oblique_bisector_keeps_only_real_caps() {
    for (outer, inner, want) in [
        (
            [1.4804405000280996, 0.24144549255794903],
            [0.49348016667603317, 0.08048183085264968],
            0.,
        ),
        (
            [1.7365386566450305, -0.21603735947435818],
            [0.2481616397683722, -0.03087301579681735],
            0.,
        ),
        (
            [-0.36445492741755675, -1.9043532888093397],
            [-0.01148218201917584, -0.05999680466899795],
            0.9389143464108685,
        ),
    ] {
        let sites = [outer, inner];
        let actual = radii(&sites).unwrap()[0];
        assert_eq!(reach(0., &sites, 0), Some(want));
        assert!(
            actual.to_bits().abs_diff(want.to_bits()) <= 1,
            "got {actual}, expected {want} within one float step"
        );
    }
}

#[test]
fn opposing_gaps_keep_the_near_rim_crossing() {
    // The two horizontal neighbours bound a strip. The diagonal
    // neighbour cuts it just inside the rim, with nearly opposite gap.
    let (x, y) = (0.720882130478756_f64, 0.6930576844364471_f64);
    let sites = [
        [x, y],
        [x.next_down(), y],
        [x.next_down(), y.next_down()],
        [x.next_up(), y],
    ];
    let want = reach(0., &sites, 0).unwrap();
    for frame in 0..8 {
        let got = radii(&sites.map(|p| framed(frame, p))).unwrap()[0];
        assert!(reads(Some(got), want, 8.), "frame {frame}: {got} vs {want}");
    }
}

#[test]
fn the_value_of_a_near_tangent_crossing_survives_outside_the_sign_band() {
    // Vary the small difference itself, not the number of near-coincident
    // dots. The outer cell is a circular segment whose reach is a rim end.
    for dir in [[1., 0.], [3. / 5., 4. / 5.], [-5. / 13., 12. / 13.]] {
        for steps in 1..=10 {
            let gap = f64::from(steps) * 64. * f64::EPSILON;
            let half = gap.sqrt();
            for slide in [-half, 0., half] {
                let sites = [half, -half].map(|t| {
                    [
                        (1. - gap + t) * dir[0] - slide * dir[1],
                        (1. - gap + t) * dir[1] + slide * dir[0],
                    ]
                });
                let got = radii(&sites).unwrap()[0];
                let want = reach(0., &sites, 0).unwrap();
                assert!(
                    reads(Some(got), want, 8.),
                    "steps={steps}, {sites:?}: {got} vs {want}"
                );
            }
        }
    }
}

#[test]
#[ignore = "release replay of near-tangent bisectors against the independent exact referee"]
fn oblique_caps_beside_the_referee() {
    let mut beside = Beside::default();
    for unit in centers(256) {
        let length = unit[0].hypot(unit[1]);
        let direction = unit.map(|v| v / length);
        for hop in -4_i64..=4 {
            let foot = f64::from_bits((1.0_f64.to_bits() as i64 + hop) as u64);
            for half in [0.375, 2.0_f64.powi(-26)] {
                let sites = [foot + half, foot - half].map(|r| direction.map(|v| v * r));
                for (at, radius) in radii(&sites).unwrap().into_iter().enumerate() {
                    beside.cell(radius, reach(0., &sites, at).unwrap());
                }
            }
        }
    }
    beside.print("seeded golden angles, both sides of tangency");
    assert_eq!((beside.lost, beside.found), (0, 0));
}

#[test]
fn a_finite_corner_survives_an_area_below_the_float_range() {
    let tiny = f64::from_bits(1);
    for (sites, at, want) in [
        (
            [
                [-9.98711301793297e-161, 5.075170608302637e-162],
                [0.9904337224124852, 6.2230786123973115e-9],
                [-9.987113017932971e-161, 5.075170608302637e-162],
                [1., 0.],
            ],
            3,
            0.09780799909957853,
        ),
        (
            [
                [1e-300, 6.2831855e-317],
                [0.9999999999999999, 6.283185307179586e-17],
                [1., 6.283185307179586e-17],
                [0., -0.],
            ],
            2,
            1.053671219055536e-8,
        ),
        (
            [
                [1.000000000000496, -3.928681720289304e-13],
                [-tiny, -0.],
                [0.8556147564986125, 5.375986066638122e-17],
                [-0., -0.],
            ],
            0,
            0.37998058306010896,
        ),
        (
            [
                [0.1481706717330613, 0.25946536245740653],
                [0.6891911907214977, 0.],
                [0.7083704252135435, -0.4945162566049597],
                [0.6891911907214977, -tiny],
            ],
            2,
            1.2984364731083022,
        ),
        (
            [
                [-0.10226578140931787, -0.994757111034016],
                [0.5, 0.],
                [0.5, -tiny],
                [-0.10226578140980618, -0.9947571110343171],
            ],
            0,
            1.2742099869528898,
        ),
    ] {
        let judged = reach(0., &sites, at).unwrap();
        assert_eq!(judged, want, "{sites:?} cell {at}");
        let got = radii(&sites).unwrap()[at];
        assert!(
            reads(Some(got), judged, 8.),
            "{sites:?} cell {at}: {got}, referee {judged}"
        );
    }
}

#[test]
fn reflecting_a_crowded_diameter_preserves_its_cells() {
    let t = f64::from_bits(1);
    let sites = [
        [0.03841437842088487, -0.8690217760852856],
        [t, 0.],
        [t, t],
        [0.6959742656112196, 0.],
        [6.123234e-317, 1e-300],
        [0., 0.],
        [0.897289570207238, 0.],
    ];
    let expected: [_; 7] = core::array::from_fn(|i| reach(0., &sites, i).unwrap());
    let first = radii(&sites).unwrap();
    for frame in 0..8 {
        let moved = sites.map(|site| framed(frame, site));
        for (i, r) in radii(&moved).unwrap().into_iter().enumerate() {
            assert!(
                reads(Some(r), expected[i], 8.),
                "frame {frame} site {i}: {r} not {}",
                expected[i]
            );
            assert!(reads(Some(r), first[i], 8.));
        }
    }
}

/// A point in frame `frame` of the eight that exchange or negate the two
/// axes, frame zero the given one. Each is exact on floats, so a cell's
/// radius is one number in all eight and the referee judges it once.
pub(super) fn framed(frame: u8, [x, y]: [f64; 2]) -> [f64; 2] {
    let [x, y] = if frame & 4 == 0 { [x, y] } else { [y, x] };
    [
        if frame & 1 == 0 { x } else { -x },
        if frame & 2 == 0 { y } else { -y },
    ]
}

/// Seeded crowded layouts, each read in all eight frames. Prints how many
/// cells the reader has right in every frame, in some and in none, right
/// being within eight roundings of the referee's radius, names the first
/// cells that are not right in every frame, and fails on any.
#[test]
#[ignore = "measured: cargo test --release --features experimental --lib crowded_layouts_in_every_frame_beside_the_referee -- --ignored --nocapture"]
fn crowded_layouts_in_every_frame_beside_the_referee() {
    let layouts = 2_500;
    // Cells by the frames that read them right: all eight, some, none.
    let mut cells = [0_usize; 3];
    let (mut unjudged, mut refused) = (0_usize, 0_usize);
    let (mut moved, mut right) = (Vec::new(), Vec::new());
    crowded(layouts, |_, sites| {
        right.clear();
        right.resize(sites.len(), 0_u32);
        let judged: Vec<_> = (0..sites.len()).map(|at| reach(0.0, sites, at)).collect();
        for frame in 0..8 {
            moved.clear();
            moved.extend(sites.iter().map(|&site| framed(frame, site)));
            let Some(read) = radii(&moved) else {
                refused += 1;
                continue;
            };
            for ((frames, radius), judged) in right.iter_mut().zip(read).zip(&judged) {
                *frames += u32::from(judged.is_some_and(|judged| reads(Some(radius), judged, 8.0)));
            }
        }
        for (at, (&frames, judged)) in right.iter().zip(&judged).enumerate() {
            if judged.is_none() {
                unjudged += 1;
                continue;
            }
            let class = match frames {
                8 => 0,
                0 => 2,
                _ => 1,
            };
            cells[class] += 1;
            if class != 0 && cells[1] + cells[2] <= 8 {
                println!(
                    "  cell {at} of {sites:?}: right in {frames} of 8 frames, referee {judged:?}"
                );
            }
        }
    });
    println!(
        "{layouts} seeded crowded layouts of one to nine dots, each in eight frames: cells right in every frame {}, in some {}, in none {}; cells the referee does not judge {unjudged}; frame readings the reader refused {refused}",
        cells[0], cells[1], cells[2],
    );
    assert_eq!((cells[1], cells[2], unjudged, refused), (0, 0, 0, 0));
}

#[test]
#[ignore = "release replay of thin faces and adjacent sites against the independent referee"]
fn thin_faces_beside_the_referee() {
    let mut counts = [0; 2];
    let mut outside = [0; 2];
    let draws = centers(256);
    for (i, sites) in draws.chunks_exact(4).enumerate() {
        let scale = 2.0_f64.powi(-((i * 37 % 1074 + 1) as i32));
        let diameter: Vec<_> = sites.iter().map(|&[x, y]| [x, y * scale]).collect();
        let mut pair = sites.to_vec();
        pair.push([sites[0][0].next_up(), sites[0][1]]);
        for (kind, dots) in [diameter, pair].iter().enumerate() {
            for (i, r) in radii(dots).unwrap().into_iter().enumerate() {
                counts[kind] += 1;
                outside[kind] += usize::from(!reads(Some(r), reach(0., dots, i).unwrap(), 8.));
            }
        }
    }
    println!(
        "crowded diameter and adjacent-pair cells: {counts:?}, outside eight reader roundings: {outside:?}"
    );
    assert_eq!(outside, [0, 0]);
}

#[test]
fn two_sites_either_side_of_the_pole_reach_the_rim_crossing_at_every_curvature() {
    // At addresses `±t` the line between them runs through the pole and
    // crosses the rim at squared chord `(1 + t²(1 - k/4)) / (1 + t² k/4)`
    // from each: here `t` is a quarter.
    for (k, above, below) in [(-8.0, 19.0, 14.0_f64), (0.0, 17.0, 16.0), (3.0, 65.0, 67.0)] {
        let judged = reach(k, &[[0.25, 0.0], [-0.25, 0.0]], 0);
        assert!(reads(judged, (above / below).sqrt(), 2.0), "{k}");
    }
}

#[test]
fn above_flat_a_cell_can_reach_farthest_inside_an_edge() {
    // Curvature 3.75, a dot at the pole and one on the rim at address 4.
    // The pole's cell is a round patch that no other line or rim cuts, so
    // it has no corner; its farthest point is the point of its one edge
    // opposite the middle of the two dots, at squared chord two thirds.
    let judged = reach(3.75, &[[0.0, 0.0], [4.0, 0.0]], 0);
    assert!(reads(judged, (2.0_f64 / 3.0).sqrt(), 2.0));
    let sites = [[0., 0.], [1., 0.]];
    assert!(reads(
        super::super::curved_radii(3.75, &sites).map(|r| r[0]),
        judged.unwrap(),
        2.
    ));
}

#[test]
fn past_the_hemisphere_a_lone_site_reaches_the_point_opposite_it() {
    // Curvature 3: the surface's widest chord squared is four thirds, and
    // the point opposite address 1 lies at address -4/3, inside the rim
    // at 2.
    assert!(reads(
        reach(3.0, &[[1.0, 0.0]], 0),
        (4.0_f64 / 3.0).sqrt(),
        2.0
    ));
    let sites = [[1. / 1.75_f64.sqrt(), 0.]];
    assert!(reads(
        super::super::curved_radii(3., &sites).map(|r| r[0]),
        (4.0_f64 / 3.0).sqrt(),
        2.
    ));
}

#[test]
fn a_radius_below_the_normal_range_is_rounded_and_not_lost() {
    // A dot boxed in by four others `2⁻¹⁰⁷⁰` away reaches the corner of a
    // square of half that side: `√2 · 2⁻¹⁰⁷¹`, which is 11.3 of the
    // smallest float, so the nearest float is 11 of them.
    let near = f64::from_bits(16);
    let sites = [
        [0.0, 0.0],
        [near, 0.0],
        [-near, 0.0],
        [0.0, near],
        [0.0, -near],
    ];
    assert_eq!(reach(0.0, &sites, 0), Some(f64::from_bits(11)));
}

#[test]
fn corners_and_rim_crossings_round_to_the_many_digit_reading() {
    let t = 0.25;
    let patch = [[0., 0.], [t, 0.], [-t, 0.], [0., t], [0., -t]];
    let pair = [[t, 0.], [-t, 0.]];
    // At a corner (x,x) of the centre cell, x=t/(1+sqrt(1+2qt²)),
    // q=k/4. Its radius is sqrt(2x²/(1+2qx²)). At a rim end of
    // the pair's bisector it is sqrt((1+t²(1−q))/(1+qt²)).
    // Evaluate those expressions at 90 decimal digits, then round the
    // decimals to binary64 independently of the plane construction.
    for (sites, k, decimal) in [
        (
            &patch[..],
            0.,
            "0.176776695296636881100211090526212259821208984422118509147085",
        ),
        (
            &patch[..],
            1.,
            "0.174745942243807985517360695546446131490797063462743552745459",
        ),
        (
            &pair[..],
            0.,
            "1.030776406404415137455352463993519256286799806343405108599658",
        ),
        (
            &pair[..],
            -8.,
            "1.164964745021435034008983420549731256891908166256740343366434",
        ),
    ] {
        assert_eq!(reach(k, sites, 0), Some(decimal.parse().unwrap()), "{k}");
    }
}

#[test]
fn exact_midpoints_round_to_even_across_binades() {
    // A squared dyadic radius, formed without first rounding the radius.
    let mid = |count, power| {
        let n = Whole::of(count);
        radius_figure(
            (Sum::of(false, n.times(&n)), Sum::default()),
            (Sum::one(), Sum::default()),
            &Sum::default(),
            &Sum::one(),
            power,
        )
    };
    assert_eq!(mid((1 << 54) - 1, -54), 1.0); // boundary below one
    assert_eq!(mid((1 << 53) + 1, -53), 1.0); // boundary above one
    assert_eq!(mid((1 << 53) + 3, -53), 1.0_f64.next_up().next_up());
    assert_eq!(mid((1 << 53) - 1, -1075), f64::MIN_POSITIVE);
    assert_eq!(mid((1 << 54) - 1, 970), f64::INFINITY);
}

#[test]
fn subnormal_corners_use_the_exact_side_of_a_half_step() {
    // The rectangle reaches √(x²+y²)/2 in least-float steps. With the
    // long side n=2^40+1, √(n²+1) is strictly between n and n+1.
    // The corner is above a midpoint even when its float estimate ties.
    for (x, y, expected) in [
        ((1 << 40) + 1, 1, (1 << 39) + 1),
        (4, 2, 2),  // √20/2 < 2.5
        (3, 4, 2),  // 2.5 ties down
        (9, 12, 8), // 7.5 ties up
    ] {
        let (x, y) = (f64::from_bits(x), f64::from_bits(y));
        let sites = [[0., 0.], [x, 0.], [-x, 0.], [0., y], [0., -y]];
        assert_eq!(reach(0.0, &sites, 0), Some(f64::from_bits(expected)));
    }
}

#[test]
fn what_it_cannot_judge_it_says() {
    assert_eq!(reach(0.0, &[[f64::NAN, 0.0]], 0), None);
    assert_eq!(reach(4.0, &[[0.0, 0.0]], 0), None);
    assert_eq!(reach(-4.0, &[[1.0, 0.0]], 0), None);
}

#[test]
fn a_tail_too_small_for_a_float_to_hold_still_decides() {
    // The cell that touches the rim at one point, with its dot moved by
    // less than a float beside two can hold: outward it reads nothing, and
    // inward a sliver whose corners on the rim are as far from the dot as
    // from the centre, which is one.
    let tail = 2.0_f64.powi(-80);
    let centre = [[0.0; 2]; 2];
    let out = [[[2.0, tail], [0.0; 2]], centre];
    assert_eq!(reach_wide(0.0, &out, 0), Some(0.0));
    let back = [[[2.0, -tail], [0.0; 2]], centre];
    assert!(reads(reach_wide(0.0, &back, 0), 1.0, 0.0));
}

/// Distance in representable float steps between the reader's radius
/// and the referee's. Empty/nonempty mismatches are counted separately.
#[derive(Default)]
struct Beside {
    cells: usize,
    worst: u64,
    lost: usize,
    found: usize,
}

impl Beside {
    fn cell(&mut self, read: f64, judged: f64) {
        self.cells += 1;
        match (read == 0.0, judged == 0.0) {
            (true, false) => self.lost += 1,
            (false, true) => self.found += 1,
            (true, true) => {}
            (false, false) => {
                self.worst = self.worst.max(read.to_bits().abs_diff(judged.to_bits()));
            }
        }
    }

    fn print(&self, what: impl core::fmt::Display) {
        println!(
            "{what}: {} cells; reader zero where the referee is not {}; reader not zero where the referee is {}; elsewhere the largest difference is {} float steps",
            self.cells, self.lost, self.found, self.worst,
        );
    }
}

#[test]
#[ignore = "measured: cargo test --release --features experimental --lib the_flat_reader_beside_the_referee -- --ignored --nocapture"]
fn the_flat_reader_beside_the_referee() {
    let step = 2.0_f64.powi(-56);
    let published = [
        vec![
            [0.0, 0.0],
            [0.0, step],
            [19.0 / 32.0, 21.0 / 32.0],
            [0.0, -step],
        ],
        vec![
            [9.999999999999998e-101, 9.999999999999997e-201],
            [1.0000000000000005e-100, 1.0000000000000003e-200],
            [9.999999999999999e-101, 1.0000000000000006e-200],
            [0.5935682130739446, 0.6765181271985284],
        ],
    ];
    for sites in &published {
        let judged: Vec<Option<f64>> = (0..sites.len()).map(|at| reach(0.0, sites, at)).collect();
        println!(
            "published {sites:?}\n  reader  {:?}\n  referee {judged:?}",
            radii(sites)
        );
    }

    // Six dealt dots, and two more a few float steps either side of one of
    // the five that have no zero coordinate, squeezing its cell to a strip.
    let mut crowded = Beside::default();
    let hop = |value: f64, by: i64| f64::from_bits((value.to_bits() as i64 + by) as u64);
    for layout in 0..125_i64 {
        let mut sites = centers(6);
        let owner = sites[(1 + layout % 5) as usize];
        let (a, b) = (layout / 5 % 5 - 2, layout / 25 % 5 - 2);
        sites.push([hop(owner[0], a), hop(owner[1], b + 3)]);
        sites.push([hop(owner[0], -a), hop(owner[1], -b - 3)]);
        let read = radii(&sites).unwrap();
        for (at, &radius) in read.iter().enumerate() {
            crowded.cell(radius, reach(0.0, &sites, at).unwrap());
        }
    }
    crowded.print("125 layouts of six dealt dots and two a few float steps either side of one");
}

/// Three sites a third of a turn apart on a circle of size `reach` about a
/// point `out` from the disk's centre along `direction`, the first
/// straight out from it. That point is their cells' one corner, and the
/// first site's cell lies outward of it.
fn about_a_corner(direction: [f64; 2], out: f64, reach: f64) -> [[f64; 2]; 3] {
    let [x, y] = direction;
    [0.0, 1.0, -1.0].map(|third: f64| {
        let (s, c) = (third * core::f64::consts::TAU / 3.0).sin_cos();
        [
            out * x + reach * (c * x - s * y),
            out * y + reach * (s * x + c * y),
        ]
    })
}

/// The floats within two hundred steps each way of `p` turned by `turn` about
/// the rim point opposite it, in order of how much farther that point is
/// from each than from `p`, `p` being `length` from the centre exactly.
/// With `d = a − p` the figure is `|p| d·(a + p) + 2 p·d`, summed at
/// twice a float's width; first come those that leave the opposite point
/// outside `p`'s side, the last of them by the least.
fn beside_the_opposite_point(p: [f64; 2], length: f64, turn: f64) -> Vec<(f64, [f64; 2])> {
    use crate::experimental::fill::hull::{less2, product2, sum2};
    let (s, c) = turn.sin_cos();
    let opposite = p.map(|v| -v / length);
    let from = [p[0] - opposite[0], p[1] - opposite[1]];
    let turned = [
        opposite[0] + c * from[0] - s * from[1],
        opposite[1] + s * from[0] + c * from[1],
    ];
    let hop = |value: f64, by: i64| f64::from_bits((value.to_bits() as i64 + by) as u64);
    let mut found = Vec::new();
    for across in -200..=200 {
        for up in -200..=200 {
            let a = [hop(turned[0], across), hop(turned[1], up)];
            let d = [0, 1].map(|i| less2([a[i], 0.0], [p[i], 0.0]));
            let dot = |with: [[f64; 2]; 2]| sum2(product2(d[0], with[0]), product2(d[1], with[1]));
            let grown = dot([0, 1].map(|i| sum2([a[i], 0.0], [p[i], 0.0])));
            let lean = dot(p.map(|v| [v, 0.0]));
            let farther = sum2(product2(grown, [length, 0.0]), sum2(lean, lean))[0];
            found.push((farther, a));
        }
    }
    found.sort_by(|a, b| a.0.total_cmp(&b.0));
    found
}

#[test]
#[ignore = "measured: cargo test --release --features experimental --lib ties_at_the_rim_beside_the_referee -- --ignored --nocapture"]
fn ties_at_the_rim_beside_the_referee() {
    // Count the cells outside eight reader roundings.
    let beside = |sites: &[[f64; 2]], (tally, outside): &mut (Beside, usize)| {
        for (at, radius) in radii(sites).unwrap().into_iter().enumerate() {
            let judged = reach(0.0, sites, at).unwrap();
            tally.cell(radius, judged);
            *outside += usize::from(!reads(Some(radius), judged, 8.0));
        }
    };
    // A corner within four float steps of the rim, its cell's site read
    // about itself at the smaller reach and about the centre at the larger.
    let mut corner = <[(Beside, usize); 2]>::default();
    for unit in centers(64) {
        let length = unit[0].hypot(unit[1]);
        let direction = unit.map(|v| v / length);
        for hop in -4_i64..=4 {
            let out = f64::from_bits((1.0_f64.to_bits() as i64 + hop) as u64);
            for (kind, size) in [0.5, 4.0].into_iter().enumerate() {
                beside(&about_a_corner(direction, out, size), &mut corner[kind]);
            }
        }
    }
    // A site whose two neighbours' bisectors pass the rim point opposite
    // it closer than a float tells. Where both leave that point outside,
    // the site's cell ends at a corner short of it.
    let mut opposite = <[(Beside, usize); 2]>::default();
    for ([x, y], hypotenuse) in [
        ([3.0, 4.0], 5.0),
        ([5.0, 12.0], 13.0),
        ([8.0, 15.0], 17.0),
        ([7.0, 24.0], 25.0),
        ([20.0, 21.0], 29.0),
    ] {
        for scale in [0.03125, 0.125] {
            let p: [f64; 2] = [x * scale, y * scale];
            let kind = usize::from(p[0].max(p[1]) > 2.0);
            for power in [7, 10] {
                let turn = 2.0_f64.powi(-power);
                let [left, right] = [turn, -turn]
                    .map(|turn| beside_the_opposite_point(p, hypotenuse * scale, turn));
                let outside_of = |found: &[(f64, [f64; 2])]| {
                    found.iter().rposition(|&(farther, _)| farther < 0.0)
                };
                let (Some(a), Some(b)) = (outside_of(&left), outside_of(&right)) else {
                    continue;
                };
                // The four nearest ties that leave the point outside, and
                // the nearest that keeps it, either side.
                for back in 0..5 {
                    let pick = |found: &[(f64, [f64; 2])], last: usize| {
                        found[(last + 1).saturating_sub(back).min(found.len() - 1)].1
                    };
                    for sites in [
                        [p, pick(&left, a), pick(&right, b)],
                        [p, pick(&left, a), pick(&right, b + 1)],
                    ] {
                        beside(&sites, &mut opposite[kind]);
                    }
                }
            }
        }
    }
    let mut wrong = 0;
    for (what, (tally, outside)) in [
        "a corner within four float steps of the rim, site in the square",
        "the same, site outside the square",
        "bisectors by the opposite rim point, site in the square",
        "the same, site outside the square",
    ]
    .into_iter()
    .zip(corner.into_iter().chain(opposite))
    {
        tally.print(what);
        println!("  outside eight reader roundings: {outside}");
        wrong += outside;
    }
    assert_eq!(wrong, 0);
}
