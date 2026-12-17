use super::{FAINT, ROUND};
use core::cell::Cell;
use core::cmp::Ordering;
use std::{vec, vec::Vec};

/// What a side test is summed in.
pub(super) trait Number: Sized {
    /// What its sums are written in.
    type Room: Copy;
    /// The exact sum of `a` and `b`.
    fn pair(a: f64, b: f64, room: Self::Room) -> Self;
    /// The same, for a figure that may stand `by` from the one meant. Only
    /// a sum that keeps how far it has strayed can take that in.
    fn blurred(self, _by: f64) -> Self {
        self
    }
    fn plus(&self, other: &Self) -> Self;
    fn minus(&self, other: &Self) -> Self;
    fn times(&self, other: &Self) -> Self;
    /// The sign, where the sum is certain of it.
    fn sign(&self) -> Option<f64>;
    /// The answer to `ask`, which holds no sum: what `ask` wrote in
    /// `room` is cleared away behind it.
    fn within<T: 'static>(_: Self::Room, ask: impl FnOnce() -> T) -> T {
        ask()
    }
}

pub(super) fn differences<N: Number>(a: [f64; 2], b: [f64; 2], room: N::Room) -> [N; 2] {
    [0, 1].map(|i| N::pair(a[i], -b[i], room))
}

fn area<N: Number>(u: &[N; 2], v: &[N; 2]) -> N {
    u[0].times(&v[1]).minus(&u[1].times(&v[0]))
}

pub(super) fn inner<N: Number>(u: &[N; 2], v: &[N; 2]) -> N {
    u[0].times(&v[0]).plus(&u[1].times(&v[1]))
}

/// Only the orientation, never a denominator. Both differences include
/// their tails; Wide bounds the two products and the subtraction.
pub(in crate::experimental::fill) fn bounded_flat_turn([p, q, r]: [[f64; 2]; 3]) -> Option<f64> {
    area::<Wide>(&differences(q, p, ()), &differences(r, p, ())).sign()
}

#[cfg(test)]
pub(in crate::experimental::fill) fn whole_flat_turn([p, q, r]: [[f64; 2]; 3]) -> f64 {
    asked(|room| area::<Whole>(&differences(q, p, room), &differences(r, p, room)).signum())
}

/// A sum of twice a float's width: a head, a tail too small to change it,
/// and how far the two may stand from the sum they are kept for.
#[derive(Clone, Copy)]
pub(super) struct Wide {
    pub(super) head: f64,
    pub(super) tail: f64,
    pub(super) off: f64,
}

/// Rounds a bound up past the rounding of its own sums.
pub(super) const UP: f64 = 1.0 + 8.0 * f64::EPSILON;

/// A sum of twice a float's width: a head and a tail too small to change
/// it. Each of these rounds by about `ROUND²` of the sizes it is given.
pub(super) type Two = [f64; 2];

pub(in crate::experimental::fill) fn sum2(a: Two, b: Two) -> Two {
    let [sum, error] = two_sum(a[0], b[0]);
    two_sum(sum, error + (a[1] + b[1]))
}

pub(in crate::experimental::fill) fn less2(a: Two, b: Two) -> Two {
    sum2(a, [-b[0], -b[1]])
}

pub(in crate::experimental::fill) fn product2(a: Two, b: Two) -> Two {
    let (product, error) = two_product(a[0], b[0]);
    two_sum(product, error + (a[0] * b[1] + a[1] * b[0]))
}

pub(in crate::experimental::fill) fn quotient2(a: Two, b: Two) -> Two {
    let head = a[0] / b[0];
    let (product, error) = two_product(head, b[0]);
    let rest = ((a[0] - product) - error) + (a[1] - head * b[1]);
    two_sum(head, rest / b[0])
}

/// The square root of a positive sum.
pub(super) fn root2(a: Two) -> Two {
    let head = a[0].sqrt();
    let (square, error) = two_product(head, head);
    let rest = ((a[0] - square) - error) + a[1];
    two_sum(head, rest / (2.0 * head))
}

/// The order dots numbered in space order are added in: rounds that each
/// hold about as many as all before them, a dot's round drawn by a fixed
/// scramble of its number, and within a round the space order. A dot then
/// sees few faces on average however the dots lie, where space order alone
/// lets each dot along a smooth curve see every face before it; and it
/// still follows a dot near it.
pub(super) fn in_rounds(count: usize) -> Vec<usize> {
    let round = |i: usize| {
        let mut z = (i as u64).wrapping_add(0x9e37_79b9_7f4a_7c15);
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        (z ^ (z >> 31)).trailing_zeros() as usize
    };
    // Where each round starts: the later a round, the more it holds.
    let mut starts = [0_usize; 66];
    for i in 0..count {
        starts[round(i)] += 1;
    }
    let mut before = 0;
    for start in starts.iter_mut().rev() {
        (*start, before) = (before, before + *start);
    }
    let mut order = vec![0; count];
    for i in 0..count {
        let start = &mut starts[round(i)];
        order[*start] = i;
        *start += 1;
    }
    order
}

impl Number for Wide {
    type Room = ();

    fn pair(a: f64, b: f64, (): ()) -> Self {
        let [head, tail] = two_sum(a, b);
        Self {
            head,
            tail,
            off: 0.0,
        }
    }

    fn blurred(mut self, by: f64) -> Self {
        self.off += by;
        self
    }

    /// The tails' sum and its sum with the heads' error each round by
    /// `ROUND` of a size within twice `ROUND` of the heads.
    fn plus(&self, other: &Self) -> Self {
        let [sum, error] = two_sum(self.head, other.head);
        let [head, tail] = two_sum(sum, error + (self.tail + other.tail));
        let rounding = 4.0 * ROUND * ROUND * (self.head.abs() + other.head.abs());
        Self {
            head,
            tail,
            off: (self.off + other.off + rounding) * UP,
        }
    }

    fn minus(&self, other: &Self) -> Self {
        self.plus(&Self {
            head: -other.head,
            tail: -other.tail,
            off: other.off,
        })
    }

    /// The cross products, their sum, its sum with the heads' error and
    /// the tails' product left out come to under ten times `ROUND²` of
    /// the heads' product.
    fn times(&self, other: &Self) -> Self {
        let (product, error) = two_product(self.head, other.head);
        let cross = self.head * other.tail + self.tail * other.head;
        let [head, tail] = two_sum(product, error + cross);
        let mut off = 10.0 * ROUND * ROUND * product.abs()
            + (self.head.abs() * other.off + other.head.abs() * self.off) * UP
            + self.off * other.off;
        // A zero head with a nonzero uncertainty is not an exact zero.
        // Its propagated uncertainty can itself underflow in this product.
        if product.abs() < FAINT
            && (self.head != 0.0 || self.off != 0.0)
            && (other.head != 0.0 || other.off != 0.0)
        {
            off += 4.0 * FAINT;
        }
        Self {
            head,
            tail,
            off: off * UP,
        }
    }

    fn sign(&self) -> Option<f64> {
        if self.head.abs() - self.tail.abs() > self.off {
            Some(self.head.signum())
        } else if self.head == 0.0 && self.off == 0.0 {
            Some(0.0)
        } else {
            None
        }
    }
}

/// An exact sum: floating terms that do not overlap, least first, with no
/// zeros, as Shewchuk's expansions. With them, whether a product on the
/// way fell below `FAINT`: its low half may then be lost, and the terms
/// are no longer certain of the sum.
pub(super) struct Exact(Vec<f64>, bool);

impl Exact {
    /// The sum of two expansions, the second times `sign`, in one pass
    /// over both in order of size.
    fn merged(&self, other: &Self, sign: f64) -> Self {
        let (e, f) = (&self.0, &other.0);
        let mut out = Vec::with_capacity(e.len() + f.len());
        let (mut i, mut j) = (0, 0);
        let mut next = || {
            let first = match (e.get(i), f.get(j)) {
                (Some(a), Some(b)) => a.abs() <= b.abs(),
                (Some(_), None) => true,
                (None, Some(_)) => false,
                (None, None) => return None,
            };
            if first {
                i += 1;
                Some(e[i - 1])
            } else {
                j += 1;
                Some(sign * f[j - 1])
            }
        };
        if let Some(mut sum) = next() {
            while let Some(term) = next() {
                let [more, error] = two_sum(sum, term);
                sum = more;
                if error != 0.0 {
                    out.push(error);
                }
            }
            if sum != 0.0 {
                out.push(sum);
            }
        }
        Self(out, self.1 || other.1)
    }

    /// The expansion times the float `b`, which is not zero.
    fn scaled(&self, b: f64) -> Self {
        let mut out = Vec::with_capacity(2 * self.0.len());
        let mut lost = self.1;
        let mut product = |term: f64| {
            let (product, error) = two_product(term, b);
            lost |= product.abs() < FAINT;
            (product, error)
        };
        if let Some((&first, rest)) = self.0.split_first() {
            let (mut sum, error) = product(first);
            if error != 0.0 {
                out.push(error);
            }
            for &term in rest {
                let (product, error) = product(term);
                let [more, low] = two_sum(sum, error);
                if low != 0.0 {
                    out.push(low);
                }
                let [more, low] = two_sum(product, more);
                if low != 0.0 {
                    out.push(low);
                }
                sum = more;
            }
            if sum != 0.0 {
                out.push(sum);
            }
        }
        Self(out, lost)
    }
}

impl Number for Exact {
    type Room = ();

    fn pair(a: f64, b: f64, (): ()) -> Self {
        let [sum, error] = two_sum(a, b);
        Self(
            [error, sum].into_iter().filter(|&v| v != 0.0).collect(),
            false,
        )
    }

    fn plus(&self, other: &Self) -> Self {
        self.merged(other, 1.0)
    }

    fn minus(&self, other: &Self) -> Self {
        self.merged(other, -1.0)
    }

    fn times(&self, other: &Self) -> Self {
        let (few, many) = if self.0.len() <= other.0.len() {
            (self, other)
        } else {
            (other, self)
        };
        let none = Self(Vec::new(), self.1 || other.1);
        (few.0.iter()).fold(none, |total, &b| total.merged(&many.scaled(b), 1.0))
    }

    fn sign(&self) -> Option<f64> {
        (!self.1).then(|| self.0.last().map_or(0.0, |v| v.signum()))
    }
}

/// Limbs lent to one question for its whole numbers. Each result takes
/// its limbs from the top, and none is given back before the question
/// ends. A slab that runs out says so and hands out zeros from then on:
/// the question still runs to its end, and nothing read of it is an
/// answer.
pub(super) struct Slab<'s> {
    limbs: &'s [Cell<u64>],
    used: Cell<usize>,
    spent: Cell<bool>,
}

impl<'s> Slab<'s> {
    fn new(limbs: &'s mut [u64]) -> Self {
        Self {
            limbs: Cell::from_mut(limbs).as_slice_of_cells(),
            used: Cell::new(0),
            spent: Cell::new(false),
        }
    }

    /// Limbs for a result of at most `most`, cleared: `fill` writes them
    /// and says how many, from the least, the result keeps.
    fn write(&self, most: usize, fill: impl FnOnce(&[Cell<u64>]) -> usize) -> &'s [Cell<u64>] {
        let (all, from) = (self.limbs, self.used.get());
        let room = all.get(from..from + most);
        let Some(limbs) = room.filter(|_| !self.spent.get()) else {
            self.spent.set(true);
            return &all[..0];
        };
        limbs.iter().for_each(|limb| limb.set(0));
        let kept = fill(limbs);
        self.used.set(from + kept);
        &limbs[..kept]
    }

    /// The answer to `ask`, which holds no whole number: the limbs `ask`
    /// took are free again behind it.
    pub(super) fn within<T: 'static>(&self, ask: impl FnOnce() -> T) -> T {
        let from = self.used.get();
        let answer = ask();
        self.used.set(from);
        answer
    }
}

/// The limbs of the slab a question is first asked on.
pub(super) const FIRST: usize = 4096;

/// `ask` answered in whole numbers that take their limbs from `limbs`,
/// or None where those run out.
pub(super) fn held<T>(limbs: &mut [u64], ask: &impl for<'s> Fn(&'s Slab<'s>) -> T) -> Option<T> {
    let room = Slab::new(limbs);
    let answer = ask(&room);
    (!room.spent.get()).then_some(answer)
}

#[cfg(test)]
std::thread_local! {
    pub(in crate::experimental::fill) static QUESTIONS: Cell<usize> = const { Cell::new(0) };
}

/// `ask` answered in whole numbers: on a slab of this call's own, and
/// where that runs out on ever larger ones from the allocator. Its slab
/// stays out of the frame of the float tier that falls back on it.
#[inline(never)]
pub(super) fn asked<T>(ask: impl for<'s> Fn(&'s Slab<'s>) -> T) -> T {
    #[cfg(test)]
    QUESTIONS.with(|n| n.set(n.get() + 1));
    if let Some(answer) = held(&mut [0; FIRST], &ask) {
        return answer;
    }
    let mut limbs = vec![0; 4 * FIRST];
    loop {
        if let Some(answer) = held(&mut limbs, &ask) {
            return answer;
        }
        limbs.resize(2 * limbs.len(), 0);
    }
}

/// An exact sum of any reach: a whole number, least limb first and the
/// last not zero, times a power of two. A float is read as an odd whole
/// number, its power taking every factor of two, so a product carries
/// only the digits its factors hold. Its limbs are a slab's, so it is
/// copied as a handle. It is slow, and stands by for the sums an
/// expansion cannot hold, whose least term would fall below every
/// float: those of dots a few hundred orders of size closer to each other
/// than to another.
#[derive(Clone, Copy)]
pub(super) struct Whole<'s> {
    pub(super) room: &'s Slab<'s>,
    limbs: &'s [Cell<u64>],
    negative: bool,
    pub(super) power: i64,
}

impl<'s> Whole<'s> {
    pub(super) fn of(v: f64, room: &'s Slab<'s>) -> Self {
        let bits = v.to_bits();
        let (part, exponent) = (bits & ((1 << 52) - 1), (bits >> 52 & 0x7ff) as i64);
        // Below the least normal float the leading bit is not implied.
        let (whole, power) = if exponent == 0 {
            (part, -1074)
        } else {
            (part | 1 << 52, exponent - 1075)
        };
        let low = if whole == 0 {
            0
        } else {
            whole.trailing_zeros()
        };
        Self {
            room,
            limbs: room.write(usize::from(whole != 0), |limbs| {
                limbs.iter().for_each(|limb| limb.set(whole >> low));
                limbs.len()
            }),
            negative: v.is_sign_negative(),
            power: power + i64::from(low),
        }
    }

    pub(super) fn zero(room: &'s Slab<'s>) -> Self {
        Self::of(0.0, room)
    }

    /// How many limbs it has counted in a power `by` bits below its own.
    /// It is not zero.
    fn places(&self, by: usize) -> usize {
        let top = self.limbs[self.limbs.len() - 1].get();
        let over = top.checked_shr(64 - (by % 64) as u32).unwrap_or(0) != 0;
        by / 64 + self.limbs.len() + usize::from(over)
    }

    /// Its limb at `place`, counted in a power `by` bits below its own.
    fn limb(&self, by: usize, place: usize) -> u64 {
        let part = |back: usize| {
            (place.checked_sub(by / 64 + back))
                .and_then(|at| self.limbs.get(at))
                .map_or(0, Cell::get)
        };
        match by % 64 {
            0 => part(0),
            bits => part(0) << bits | part(1) >> (64 - bits),
        }
    }

    /// The sum with `other`, or with `less` the difference.
    pub(super) fn sum(&self, other: &Self, less: bool) -> Self {
        // Zero has no significant exponent. Aligning a nonzero number to
        // the exponent of a stored zero fills its low limbs with padding.
        if self.limbs.is_empty() {
            return Self {
                negative: other.negative != less,
                ..*other
            };
        }
        if other.limbs.is_empty() {
            return *self;
        }
        let power = self.power.min(other.power);
        let raised = |n: &Self| {
            let by = (n.power - power) as usize;
            (*n, by, n.places(by))
        };
        let (mut a, mut b) = (raised(self), raised(other));
        let mut negative = [self.negative, other.negative != less];
        // The greater comes first: the longer, or of two as long the one
        // with the greater limb where they first differ from the top.
        let order = a.2.cmp(&b.2).then_with(|| {
            ((0..a.2).rev())
                .map(|place| a.0.limb(a.1, place).cmp(&b.0.limb(b.1, place)))
                .find(|order| order.is_ne())
                .unwrap_or(Ordering::Equal)
        });
        if order == Ordering::Less {
            core::mem::swap(&mut a, &mut b);
            negative.swap(0, 1);
        }
        let add = negative[0] == negative[1];
        // Nothing is borrowed past the top of the greater, and a sum
        // carries one limb past it at most.
        let limbs = self.room.write(a.2 + 1, |out| {
            let mut carry = false;
            for (place, limb) in out.iter().enumerate() {
                let (x, y, one) = (a.0.limb(a.1, place), b.0.limb(b.1, place), u64::from(carry));
                let (sum, first) = if add {
                    x.overflowing_add(y)
                } else {
                    x.overflowing_sub(y)
                };
                let (sum, second) = if add {
                    sum.overflowing_add(one)
                } else {
                    sum.overflowing_sub(one)
                };
                limb.set(sum);
                carry = first || second;
            }
            (out.iter().rposition(|limb| limb.get() != 0)).map_or(0, |top| top + 1)
        });
        Self {
            room: self.room,
            limbs,
            negative: negative[0],
            power,
        }
    }

    pub(super) fn signum(&self) -> f64 {
        if self.limbs.is_empty() {
            0.0
        } else if self.negative {
            -1.0
        } else {
            1.0
        }
    }

    /// The sum as a float from its three highest limbs, which hold more
    /// than a float's width, and the power of two it is taken times.
    pub(super) fn lead(&self) -> (f64, i64) {
        let Some(top) = self.limbs.len().checked_sub(1) else {
            return (0.0, 0);
        };
        let lead = (top.saturating_sub(2)..=top).fold(0.0, |sum, i| {
            sum + self.limbs[i].get() as f64 * 2.0_f64.powi(64 * (i as i32 - top as i32))
        });
        let value = if self.negative { -lead } else { lead };
        (value, self.power + 64 * top as i64)
    }
}

/// `value` times two to the `power`, in steps no float overflows on the
/// way.
pub(super) fn raised(mut value: f64, mut power: i64) -> f64 {
    while power.abs() > 960 {
        let step = 960 * power.signum();
        value *= 2.0_f64.powi(step as i32);
        power -= step;
    }
    value * 2.0_f64.powi(power as i32)
}

/// What [`circle`] gives: twice the cross product, the two offsets, and
/// the centre times the first.
type Circle<'s> = (Whole<'s>, [[Whole<'s>; 2]; 2], [Whole<'s>; 2]);

/// The circle through `p`, `q` and `r` in whole numbers: twice the cross
/// product of the offsets `q − p` and `r − p`, those offsets, and its
/// centre times the first. None for three on one line.
pub(super) fn circle<'s>(
    p: [f64; 2],
    q: [f64; 2],
    r: [f64; 2],
    room: &'s Slab<'s>,
) -> Option<Circle<'s>> {
    let p = p.map(|part| Whole::of(part, room));
    let u = [0, 1].map(|i| Whole::of(q[i], room).minus(&p[i]));
    let v = [0, 1].map(|i| Whole::of(r[i], room).minus(&p[i]));
    let across = u[0].times(&v[1]).minus(&u[1].times(&v[0]));
    if across.limbs.is_empty() {
        return None;
    }
    let (uu, vv) = (inner(&u, &u), inner(&v, &v));
    let twice = across.plus(&across);
    // The centre's offset from `p` is these over twice the cross product.
    let offset = [
        uu.times(&v[1]).minus(&vv.times(&u[1])),
        vv.times(&u[0]).minus(&uu.times(&v[0])),
    ];
    let centre = [0, 1].map(|i| twice.times(&p[i]).plus(&offset[i]));
    Some((twice, [u, v], centre))
}

/// How the centre of the circle through `p`, `q` and `r` stands to the
/// unit disk, with nothing rounded: the sign of one less its squared
/// length, positive inside and zero on the circle, and the signs of its
/// places along the bisectors of `p` with `q` and with `r`, each measured
/// from the foot of the disk's centre toward the neighbour's offset from
/// `p` turned a quarter anticlockwise. None for three on one line.
pub(in crate::experimental::fill) fn corner_signs(
    p: [f64; 2],
    q: [f64; 2],
    r: [f64; 2],
) -> Option<(f64, [f64; 2])> {
    asked(|room| {
        let (twice, offsets, centre) = circle(p, q, r, room)?;
        let inside = (twice.times(&twice))
            .minus(&centre[0].times(&centre[0]))
            .minus(&centre[1].times(&centre[1]))
            .signum();
        let place = |d: &[Whole; 2]| {
            twice.signum()
                * centre[1]
                    .times(&d[0])
                    .minus(&centre[0].times(&d[1]))
                    .signum()
        };
        Some((inside, [place(&offsets[0]), place(&offsets[1])]))
    })
}

/// Whether the unit circle's point opposite `p` is no farther from `p`
/// than from `q`, with nothing rounded. With `d = q − p` that is
/// `−2 p·d ≤ |p| d·(p + q)`, whose right side is negative only for a
/// `q` nearer the centre than `p`, which takes the point; otherwise it
/// is read from the left side's sign and the difference of the two
/// sides' squares. For `p` the disk's centre the point is the one on the
/// first axis.
pub(in crate::experimental::fill) fn keeps_opposite(p: [f64; 2], q: [f64; 2]) -> bool {
    asked(|room| {
        let d = [0, 1].map(|i| Whole::pair(q[i], -p[i], room));
        let grown = inner(&d, &[0, 1].map(|i| Whole::pair(q[i], p[i], room)));
        if p == [0.0; 2] {
            return Whole::pair(q[0], q[0], room).minus(&grown).signum() <= 0.0;
        }
        let p = p.map(|part| Whole::of(part, room));
        let lean = inner(&p, &d);
        let lean = lean.plus(&lean);
        let squares = (lean.times(&lean))
            .minus(&grown.times(&grown).times(&inner(&p, &p)))
            .signum();
        grown.signum() >= 0.0 && (lean.signum() >= 0.0 || squares <= 0.0)
    })
}

impl<'s> Number for Whole<'s> {
    type Room = &'s Slab<'s>;

    fn pair(a: f64, b: f64, room: Self::Room) -> Self {
        if b == 0. {
            return Self::of(a, room);
        }
        Self::of(a, room).sum(&Self::of(b, room), false)
    }

    fn plus(&self, other: &Self) -> Self {
        self.sum(other, false)
    }

    fn minus(&self, other: &Self) -> Self {
        self.sum(other, true)
    }

    fn times(&self, other: &Self) -> Self {
        if self.limbs.is_empty() || other.limbs.is_empty() {
            return Self::zero(self.room);
        }
        let limbs = (self.room).write(self.limbs.len() + other.limbs.len(), |out| {
            for (i, a) in self.limbs.iter().enumerate() {
                let (a, mut carry) = (u128::from(a.get()), 0);
                for (j, b) in other.limbs.iter().enumerate() {
                    let sum = a * u128::from(b.get()) + u128::from(out[i + j].get()) + carry;
                    out[i + j].set(sum as u64);
                    carry = sum >> 64;
                }
                out[i + other.limbs.len()].set(carry as u64);
            }
            out.len() - usize::from(out[out.len() - 1].get() == 0)
        });
        Self {
            room: self.room,
            limbs,
            negative: self.negative != other.negative,
            power: self.power + other.power,
        }
    }

    fn sign(&self) -> Option<f64> {
        Some(self.signum())
    }

    fn within<T: 'static>(room: Self::Room, ask: impl FnOnce() -> T) -> T {
        room.within(ask)
    }
}

/// Four times the squared separation and that figure less the squared
/// offset: their ratio is the squared half-chord of the bisector in the disk.
pub(super) fn disk_support<N: Number>(p: [f64; 2], q: [f64; 2], room: N::Room) -> (N, N) {
    let d = [0, 1].map(|i| N::pair(p[i], -q[i], room));
    let offset = |i: usize| d[i].times(&N::pair(p[i], q[i], room));
    let c = offset(0).plus(&offset(1));
    let norm = d[0].times(&d[0]).plus(&d[1].times(&d[1]));
    let twice = norm.plus(&norm);
    let four = twice.plus(&twice);
    let margin = four.minus(&c.times(&c));
    (four, margin)
}

/// Start with the sites, not the normalised line: even its two-part
/// offset can have lost the deciding square.
pub(in crate::experimental::fill) fn misses_disk(p: [f64; 2], q: [f64; 2]) -> bool {
    disk_support::<Wide>(p, q, ())
        .1
        .sign()
        .unwrap_or_else(|| asked(|room| disk_support::<Whole>(p, q, room).1.signum()))
        < 0.
}

pub(super) fn two_sum(a: f64, b: f64) -> [f64; 2] {
    let sum = a + b;
    let b_virtual = sum - a;
    let a_virtual = sum - b_virtual;
    [sum, (a - a_virtual) + (b - b_virtual)]
}

pub(in crate::experimental::fill) fn two_difference(a: f64, b: f64) -> [f64; 2] {
    let difference = a - b;
    let b_virtual = a - difference;
    let a_virtual = difference + b_virtual;
    [difference, (a - a_virtual) + (b_virtual - b)]
}

pub(super) fn two_product(a: f64, b: f64) -> (f64, f64) {
    let product = a * b;
    (product, a.mul_add(b, -product))
}
