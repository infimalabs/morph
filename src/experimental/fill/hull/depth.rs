//! A finite site can round onto the ideal circle before its affine address
//! is even handed to the hull. Keep p and M = 1 − K |p|² / 4 instead:
//! the address is p/√M, but no predicate here divides or takes a root.

use super::{Number, Slab, Whole, raised};
use core::cmp::Ordering;

#[derive(Clone, Copy)]
pub(super) struct Depth<'s> {
    p: [Whole<'s>; 2],
    s: Whole<'s>,
    m: Whole<'s>,
}

impl<'s> Depth<'s> {
    pub(super) fn new(k: f64, p: [f64; 2], room: &'s Slab<'s>) -> Self {
        let p = p.map(|part| Whole::of(part, room));
        let s = p[0].times(&p[0]).plus(&p[1].times(&p[1]));
        // A nonzero curvature can be smaller than four float steps.
        let mut quarter = Whole::of(k, room);
        quarter.power -= 2;
        let m = Whole::of(1., room).minus(&s.times(&quarter));
        Self { p, s, m }
    }

    /// Positivity survives rounding near the pole (see `BLUR`). A tiny
    /// negative depth may round to −0; both denote the pole.
    pub(super) fn stretch(&self) -> f64 {
        let (value, power) = self.m.lead();
        raised(value, power)
    }

    /// Lexicographic order of the actual addresses, also when two heads tie.
    pub(super) fn order(&self, b: &Self) -> Ordering {
        (0..2)
            .map(|i| {
                let (x, y) = (&self.p[i], &b.p[i]);
                let sign = if x.signum() == y.signum() {
                    x.signum()
                        * x.times(x)
                            .times(&b.m)
                            .minus(&y.times(y).times(&self.m))
                            .signum()
                } else {
                    x.signum() - y.signum()
                };
                sign.partial_cmp(&0.).unwrap()
            })
            .find(|o| *o != Ordering::Equal)
            .unwrap_or(Ordering::Equal)
    }

    fn cross(&self, b: &Self) -> Whole<'s> {
        self.p[0].times(&b.p[1]).minus(&self.p[1].times(&b.p[0]))
    }

    /// Multiply each level-turn row by √M: the last column holds √M.
    pub(super) fn turn(p: [Self; 3]) -> f64 {
        let mut parts = [Whole::zero(p[0].m.room); 8];
        for i in 0..3 {
            parts[1 << i] = p[(i + 1) % 3].cross(&p[(i + 2) % 3]);
        }
        sign(&parts, &p.map(|a| a.m))
    }

    /// Multiply each (1,x,y,z) row by M. Adding K/4 times the last
    /// column to the first leaves (1, p_x √M, p_y √M, s). Expand by the
    /// two middle columns; each coefficient multiplies just two roots.
    pub(super) fn side(p: [Self; 4]) -> f64 {
        let mut parts = [Whole::zero(p[0].m.room); 16];
        for (i, j, a, b) in [
            (0, 1, 2, 3),
            (0, 2, 3, 1),
            (0, 3, 1, 2),
            (1, 2, 0, 3),
            (1, 3, 2, 0),
            (2, 3, 0, 1),
        ] {
            parts[(1 << i) | (1 << j)] = p[i].cross(&p[j]).times(&p[b].s.minus(&p[a].s));
        }
        sign(&parts, &p.map(|a| a.m))
    }
}

/// A coefficient at mask i multiplies the product of the square roots
/// selected by its bits. Split once on the last root. For opposite signs,
/// sign(A+B√M) = sign(A) sign(A²−M B²). The recursion loses a root
/// each time, even at an exact tie or when roots are algebraically related.
pub(super) fn sign(parts: &[Whole], roots: &[Whole]) -> f64 {
    let Some((last, rest)) = roots.split_last() else {
        return parts[0].signum();
    };
    let (a, b) = parts.split_at(parts.len() / 2);
    let (sa, sb) = (sign(a, rest), sign(b, rest));
    if sa == 0. || sa == sb {
        return sb;
    }
    if sb == 0. {
        return sa;
    }
    sa * sign(&conjugate(a, b, last, rest)[..a.len()], rest)
}

/// `A² − M B²` for the halves `a` and `b` of a sum split on its last root,
/// the square root of `last`, as a sum over the roots left: as many parts
/// as a half has, of the eight a sum over four roots can leave.
fn conjugate<'s>(
    a: &[Whole<'s>],
    b: &[Whole<'s>],
    last: &Whole<'s>,
    rest: &[Whole<'s>],
) -> [Whole<'s>; 8] {
    let mut delta = [Whole::zero(last.room); 8];
    for (terms, factor) in [(a, None), (b, Some(last))] {
        for (i, x) in terms.iter().enumerate().filter(|(_, v)| v.signum() != 0.) {
            for (j, y) in terms[..=i]
                .iter()
                .enumerate()
                .filter(|(_, v)| v.signum() != 0.)
            {
                let mut t = x.times(y);
                if i != j {
                    t = t.plus(&t);
                }
                for (bit, m) in rest.iter().enumerate() {
                    if i & j & (1 << bit) != 0 {
                        t = t.times(m);
                    }
                }
                let d = &mut delta[i ^ j];
                *d = match factor {
                    Some(m) => d.minus(&t.times(m)),
                    None => d.plus(&t),
                };
            }
        }
    }
    delta
}

/// The sum as a float and the power of two it is taken times. Where the
/// halves split on the last root pull apart it is
/// `(A² − M B²) / (A − B√M)`, so that no two rounded figures are
/// subtracted and a sum near zero keeps its leading digits.
pub(super) fn value(parts: &[Whole], roots: &[Whole]) -> (f64, i64) {
    let Some((last, rest)) = roots.split_last() else {
        return parts[0].lead();
    };
    let (a, b) = parts.split_at(parts.len() / 2);
    let (whole, (rooted, power)) = (value(a, rest), value(b, rest));
    let (under, odd) = last.lead();
    let rooted = (
        rooted * (under * (1 + odd.rem_euclid(2)) as f64).sqrt(),
        power + odd.div_euclid(2),
    );
    // Either at the greater power: what the lesser loses is past rounding.
    let level = if whole.0 == 0. {
        rooted.1
    } else if rooted.0 == 0. {
        whole.1
    } else {
        whole.1.max(rooted.1)
    };
    let (whole, rooted) = (
        raised(whole.0, whole.1 - level),
        raised(rooted.0, rooted.1 - level),
    );
    if whole * rooted >= 0. {
        (whole + rooted, level)
    } else {
        let (over, power) = value(&conjugate(a, b, last, rest)[..a.len()], rest);
        (over / (whole - rooted), power - level)
    }
}
