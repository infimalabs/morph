//! Generated observations only: no runtime surface, input files, or fitted rate.
use std::ops::{Add, Div, Mul, Neg, Sub};

#[cfg(test)]
#[path = "oriented_tube/strain.rs"]
mod strain;

// Integer endpoints on a shared grid; round each operation outwards.
const GRID: i128 = 10i128.pow(16);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Bounds(i128, i128);

fn ceil(n: i128, d: i128) -> i128 {
    -(-n).div_euclid(d)
}

impl Bounds {
    const ZERO: Self = Self(0, 0);
    const ONE: Self = Self(GRID, GRID);

    fn ratio(n: i128, d: i128) -> Self {
        Self((n * GRID).div_euclid(d), ceil(n * GRID, d))
    }

    fn integer(n: u32) -> Self {
        Self::ratio(i128::from(n), 1)
    }

    fn sqrt(n: i128) -> Self {
        let lo = (n * GRID * GRID).isqrt();
        Self(lo, lo + 1)
    }

    fn min(self, rhs: Self) -> Self {
        Self(self.0.min(rhs.0), self.1.min(rhs.1))
    }

    fn positive_part(self) -> Self {
        Self(self.0.max(0), self.1.max(0))
    }

    fn overlaps(self, rhs: Self) -> bool {
        self.0 <= rhs.1 && rhs.0 <= self.1
    }

    fn scale_1e8(self) -> [i128; 2] {
        [
            self.0.div_euclid(GRID / 10i128.pow(8)),
            ceil(self.1, GRID / 10i128.pow(8)),
        ]
    }
}

impl Add for Bounds {
    type Output = Self;
    fn add(self, rhs: Self) -> Self {
        Self(self.0 + rhs.0, self.1 + rhs.1)
    }
}

impl Neg for Bounds {
    type Output = Self;
    fn neg(self) -> Self {
        Self(-self.1, -self.0)
    }
}

impl Sub for Bounds {
    type Output = Self;
    fn sub(self, rhs: Self) -> Self {
        self + -rhs
    }
}

impl Mul for Bounds {
    type Output = Self;
    fn mul(self, rhs: Self) -> Self {
        let [a, b, c, d] = [
            self.0 * rhs.0,
            self.0 * rhs.1,
            self.1 * rhs.0,
            self.1 * rhs.1,
        ];
        Self(
            a.min(b).min(c).min(d).div_euclid(GRID),
            ceil(a.max(b).max(c).max(d), GRID),
        )
    }
}

impl Div for Bounds {
    type Output = Self;
    fn div(self, rhs: Self) -> Self {
        if rhs.1 < 0 {
            return -self / -rhs;
        }
        assert!(rhs.0 > 0);
        self * Self(GRID * GRID / rhs.1, ceil(GRID * GRID, rhs.0))
    }
}

// e^(-x), x >= 0: reduce to [0,1], sum through degree 20, then reciprocate
// and square. The positive Taylor tail is < 3/21! < one grid unit.
fn decay(mut x: Bounds) -> Bounds {
    assert!(x.0 >= 0);
    let mut squares = 0;
    while x.1 > GRID {
        x = x * Bounds::ratio(1, 2);
        squares += 1;
    }
    let (mut sum, mut term) = (Bounds::ONE, Bounds::ONE);
    for k in 1..=20 {
        term = term * x / Bounds::integer(k);
        sum = sum + term;
    }
    let mut value = Bounds::ONE / Bounds(sum.0, sum.1 + 1);
    for _ in 0..squares {
        value = value * value;
    }
    value
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Lead {
    Left,
    Right,
    Equal,
    Unresolved,
}

fn lead(contrast: Bounds) -> Lead {
    match contrast {
        Bounds(0, 0) => Lead::Equal,
        Bounds(lo, _) if lo > 0 => Lead::Left,
        Bounds(_, hi) if hi < 0 => Lead::Right,
        _ => Lead::Unresolved,
    }
}

#[derive(Clone, Copy)]
struct StringRead {
    widths: [Bounds; 2],
    gap: Bounds,
    weights: [Bounds; 2],
}

#[derive(Clone, Copy)]
struct Read {
    volume: Bounds,
    // Left and right derivatives in the ruler diameter: counts of >= and >.
    slopes: Option<[u32; 2]>,
}

impl StringRead {
    fn new(widths: [Bounds; 2], weights: [Bounds; 2]) -> Self {
        Self {
            widths,
            gap: Bounds::ONE - widths[0] - widths[1],
            weights,
        }
    }

    // Positive sum: below the ruler, all descendant lengths contribute in full.
    fn inside(self, width: Bounds, ruler: Bounds) -> Read {
        let gap = self.gap * width;
        if gap.1 < ruler.0 {
            return Read {
                volume: width,
                slopes: Some([0, 0]),
            };
        }
        if gap.0 == gap.1 && gap == ruler {
            return Read {
                volume: width,
                slopes: Some([1, 0]),
            };
        }
        let [a, b] = self.widths.map(|r| self.inside(width * r, ruler));
        Read {
            volume: gap.min(ruler) + a.volume + b.volume,
            slopes: if gap.0 > ruler.1 {
                a.slopes
                    .zip(b.slopes)
                    .map(|([al, ar], [bl, br])| [1 + al + bl, 1 + ar + br])
            } else {
                None
            },
        }
    }

    // Independent complement: remove only excess over the ruler. No slopes or
    // sub-ruler tail evaluation from the positive sum are used here.
    fn excess(self, width: Bounds, ruler: Bounds) -> Bounds {
        let excess = (self.gap * width - ruler).positive_part();
        if excess == Bounds::ZERO {
            return excess;
        }
        excess
            + self.excess(width * self.widths[0], ruler)
            + self.excess(width * self.widths[1], ruler)
    }

    fn compare(self, [left, right]: [Bounds; 2]) -> Bounds {
        left / self.weights[0] - right / self.weights[1]
    }

    fn read(self, ruler: Bounds) -> (Bounds, Option<[u32; 2]>) {
        let [l, r] = self.widths.map(|w| self.inside(w, ruler));
        let counts = l
            .slopes
            .zip(r.slopes)
            .and_then(|([ll, lr], [rl, rr])| (ll == lr && rl == rr).then_some([ll, rl]));
        (self.compare([l.volume, r.volume]), counts)
    }

    fn checked_lead(self, ruler: Bounds, expected: Lead) -> Bounds {
        let (direct, _) = self.read(ruler);
        let complement = self.compare(self.widths.map(|w| w - self.excess(w, ruler)));
        assert!(direct.overlaps(complement));
        assert_eq!(lead(direct), expected);
        assert_eq!(lead(complement), expected);
        direct
    }
}

// Gaps at depth one and two, in units of 1/4096. Keep the branches
// separate: sorting the whole list would erase which side led.
fn finite_escape() {
    use morph::clip::Lengths;

    for (width, strict) in [(1024, 220), (256, 231)] {
        let gap = width * 11 / 16;
        let gaps = [gap / 16, gap / 4, gap];
        let mut sums = [0; 3];
        let view = Lengths::prepare(&gaps, &mut sums).unwrap();
        for z in [704, 352] {
            let read = view.read(z);
            let mut mass = [0_u128; 2];
            for length in gaps {
                if length < z {
                    mass[0] += u128::from(length);
                }
                if length <= z {
                    mass[1] += u128::from(length);
                }
            }
            assert_eq!([read.sum_below(), read.sum_at_most()], mass);
            assert_eq!(mass[0], strict);
            assert_eq!(mass[1] - strict, if gap == z { 704 } else { 0 });
        }
    }
}

fn lattice() {
    finite_escape();
    let p = (Bounds::sqrt(5) - Bounds::ONE) * Bounds::ratio(1, 2);
    let normal = StringRead::new(
        [Bounds::ratio(1, 4), Bounds::ratio(1, 16)],
        [p, Bounds::ONE - p],
    );
    let mirror = StringRead::new([normal.widths[1], normal.widths[0]], [normal.weights[1], p]);
    let event = Bounds::ratio(11, 64);
    // 1.5 elapsed units puts the ruler between the time-one and time-two gaps.
    let non_event = Bounds::ratio(11, 128);
    for (ruler, ticks) in [(event, 2), (non_event, 3)] {
        let whole = |s: StringRead| s.inside(Bounds::ONE, ruler).volume;
        assert_eq!(whole(normal), whole(mirror));
        let direct = |s: StringRead| {
            s.widths.map(|w| {
                let read = s.inside(w, ruler);
                read.slopes
                    .unwrap()
                    .map(|slope| read.volume - ruler * Bounds::integer(slope))
            })
        };
        let escape = |inclusive| {
            normal.widths.map(|w| {
                let duration = if w == normal.widths[0] { 2 } else { 4 };
                w * survive(normal.widths, ticks - duration, inclusive)
            })
        };
        let [strict, inclusive] = [escape(false), escape(true)];
        assert_eq!(
            direct(normal),
            [[strict[0], inclusive[0]], [strict[1], inclusive[1]]]
        );
        assert_eq!(
            direct(mirror),
            [[strict[1], inclusive[1]], [strict[0], inclusive[0]]]
        );
        assert_eq!(strict, [Bounds::ratio(5, 64), Bounds::ratio(4, 64)]);
        assert_eq!(
            inclusive,
            if ticks == 2 {
                [Bounds::ratio(1, 4), Bounds::ratio(1, 16)]
            } else {
                strict
            }
        );
        assert_eq!(lead(normal.compare(strict)), Lead::Right);
        assert_eq!(lead(mirror.compare([strict[1], strict[0]])), Lead::Left);
        assert_eq!(
            lead(normal.compare(inclusive)),
            if ticks == 2 { Lead::Left } else { Lead::Right }
        );
        assert_eq!(
            lead(mirror.compare([inclusive[1], inclusive[0]])),
            if ticks == 2 { Lead::Right } else { Lead::Left }
        );
    }
    // Pool the two possible oriented contrasts after the whole reading
    // identifies neither orientation. A sign is usable only if both agree.
    let normal_lead = normal.checked_lead(event, Lead::Left);
    let mirror_lead = mirror.checked_lead(event, Lead::Right);
    let whole_only = Bounds(
        normal_lead.0.min(mirror_lead.0),
        normal_lead.1.max(mirror_lead.1),
    );
    assert_eq!(lead(whole_only), Lead::Unresolved);
    let equal = StringRead::new([Bounds::ratio(1, 4); 2], [Bounds::ratio(1, 2); 2]);
    equal.checked_lead(event, Lead::Equal);
    for depth in 1..=4 {
        let mut mass = [Bounds::ZERO; 2];
        for word in 0..1usize << depth {
            let width = (0..depth).fold(Bounds::ONE, |w, bit| w * normal.widths[(word >> bit) & 1]);
            mass[word & 1] = mass[word & 1] + width;
        }
        assert_eq!(
            mass[0] * Bounds::integer(5),
            (mass[0] + mass[1]) * Bounds::integer(4)
        );
    }
    println!(
        "time one: strict left share 5/9 (right leads); inclusive 4/5 (left leads); mirror reverses both"
    );
}

// Independent initial-area oracle: count completed baker passages in half ticks.
fn survive(widths: [Bounds; 2], ticks: i32, inclusive: bool) -> Bounds {
    if ticks < 0 || inclusive && ticks == 0 {
        Bounds::ONE
    } else {
        widths[0] * survive(widths, ticks - 2, inclusive)
            + widths[1] * survive(widths, ticks - 4, inclusive)
    }
}

fn piece_crossing(a: Bounds, b: Bounds, slope: Bounds, intercept: Bounds) -> Option<Bounds> {
    // Strictly interior roots only. A corner needs signs from its two sides;
    // a flat piece is either a tie throughout or has no zero at all.
    if slope.0 <= 0 && slope.1 >= 0 {
        return None;
    }
    let root = -intercept / slope;
    (a.1 < root.0 && root.1 < b.0).then_some(root)
}

fn crossing(s: StringRead, mut a: Bounds, mut b: Bounds) -> Bounds {
    for _ in 0..20 {
        let [(av, ac), (bv, bc)] = [a, b].map(|z| s.read(z));
        assert!(matches!(
            (lead(av), lead(bv)),
            (Lead::Left, Lead::Right) | (Lead::Right, Lead::Left)
        ));
        if let Some([l, r]) = ac.filter(|_| ac == bc) {
            // Equal branch counts at both ends certify no intervening corner.
            let slope = s.compare([Bounds::integer(l), Bounds::integer(r)]);
            let root = piece_crossing(a, b, slope, av - a * slope).unwrap();
            assert_eq!(lead(s.read(root).0), Lead::Unresolved);
            return root;
        }
        let m = (a.1 + b.0) / 2;
        let m = Bounds(m, m);
        if lead(s.read(m).0) == lead(av) {
            a = m;
        } else {
            b = m;
        }
    }
    panic!("no certified affine crossing in the bounded replay");
}

fn nonlattice() {
    let cost = [Bounds::sqrt(2), Bounds::integer(2)];
    let weights = |d| cost.map(|c| decay(d * c));
    let (mut lo, mut hi) = (0, GRID);
    // The sum is strictly decreasing in D. Keep only certified comparisons.
    while hi - lo > 1 {
        let mid = (lo + hi) / 2;
        let [a, b] = weights(Bounds(mid, mid));
        match lead(a + b - Bounds::ONE) {
            Lead::Left => lo = mid,
            Lead::Right => hi = mid,
            _ => break,
        }
    }
    let s = StringRead::new(cost.map(decay), weights(Bounds(lo, hi)));
    let time = [42, 44, 46].map(|t| Bounds::ratio(t, 10));
    let rulers = time.map(|t| s.gap * decay(Bounds::integer(2) * t));
    for (i, expected) in [Lead::Left, Lead::Right, Lead::Left]
        .into_iter()
        .enumerate()
    {
        let read = s.checked_lead(rulers[i], expected);
        let pullback = decay(Bounds::ratio(2 * i as i128, 5));
        assert!(read.overlaps(s.checked_lead(rulers[0] * pullback, expected)));
        s.checked_lead((rulers[0] / pullback) * pullback, Lead::Left);
        println!(
            "zoom 4.{}: {expected:?}; contrast × 10^8 in {:?}",
            2 + 2 * i,
            read.scale_1e8()
        );
    }
    let first = crossing(s, rulers[1], rulers[0]);
    let second = crossing(s, rulers[2], rulers[1]);
    println!(
        "crossing diameters × 10^8 in {:?} and {:?}",
        first.scale_1e8(),
        second.scale_1e8()
    );
}

fn main() {
    lattice();
    nonlattice();
}

#[test]
fn oriented_tube_observations() {
    main();
    // The contrast min(z,3) − 2 min(z,2) + 2 min(z,1) touches zero at
    // the shared corner z=2. Each affine extension alone has that root.
    let [a, b, c] = [1, 2, 3].map(Bounds::integer);
    assert_eq!(piece_crossing(a, b, -a, b), None);
    assert_eq!(piece_crossing(b, c, a, -b), None);
    assert_eq!(piece_crossing(a, c, Bounds::ZERO, Bounds::ZERO), None);
    let touch = |z: Bounds| z.min(c) - b * z.min(b) + b * z.min(a);
    assert_eq!(
        [a, b, c].map(|z| lead(touch(z))),
        [Lead::Left, Lead::Equal, Lead::Left]
    );
}
