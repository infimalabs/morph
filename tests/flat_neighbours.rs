//! Integer certificates for docs/research/phase/flat/neighbours.md, and
//! for the closest pairs' gaps of docs/research/phase/flat/turns.md.
use std::cmp::Ordering;
use std::collections::BTreeSet;
use std::ops::{Add, Mul, Neg, Sub};

// Endpoints in trillionths. Round out after every product and reciprocal;
// no comparison is decided by rounding an algebraic number to a float.
const D: i128 = 1_000_000_000_000;
#[derive(Clone, Copy)]
struct I(i128, i128);
fn n(x: i128) -> I {
    I(x * D, x * D)
}
fn frac(a: i128, b: i128) -> I {
    I((a * D).div_euclid(b), -(-a * D).div_euclid(b))
}
impl Add for I {
    type Output = I;
    fn add(self, b: I) -> I {
        I(self.0 + b.0, self.1 + b.1)
    }
}
impl Neg for I {
    type Output = I;
    fn neg(self) -> I {
        I(-self.1, -self.0)
    }
}
impl Sub for I {
    type Output = I;
    fn sub(self, b: I) -> I {
        self + -b
    }
}
impl Mul for I {
    type Output = I;
    fn mul(self, b: I) -> I {
        let p = [self.0 * b.0, self.0 * b.1, self.1 * b.0, self.1 * b.1];
        I(
            p.iter().min().unwrap().div_euclid(D),
            -(-p.iter().max().unwrap()).div_euclid(D),
        )
    }
}
impl I {
    fn abs(self) -> I {
        if self.0 >= 0 {
            self
        } else if self.1 <= 0 {
            -self
        } else {
            I(0, self.1.max(-self.0))
        }
    }
    fn sq(self) -> I {
        let a = self.abs();
        a * a
    }
    fn inv(self) -> I {
        assert!(self.0 > 0);
        I((D * D) / self.1, -(-D * D).div_euclid(self.0))
    }
    fn nearest(self) -> i128 {
        let m = (self.0 + D / 2).div_euclid(D);
        assert!(self.0 > m * D - D / 2 && self.1 < m * D + D / 2);
        m
    }
    fn above(self, b: I) -> bool {
        self.0 > b.1
    }
    fn max(self, b: I) -> I {
        I(self.0.max(b.0), self.1.max(b.1))
    }
    fn sqrt(self) -> I {
        assert!(self.0 >= 0);
        let up = |x: i128| {
            let root = x.isqrt();
            root + i128::from(root * root < x)
        };
        I((self.0 * D).isqrt(), up(self.1 * D))
    }
    /// Millionths rounded down, when both ends agree on them.
    fn millionths(self) -> i128 {
        let [low, high] = [self.0, self.1].map(|end| end.div_euclid(D / 1_000_000));
        assert_eq!(low, high);
        low
    }
}

type Poly = [i128; 3];
fn eval([a, b, c]: Poly, x: I) -> I {
    n(a) + x * (n(b) + x * n(c))
}
fn norm(v: Poly, law: Poly) -> i128 {
    let x = |[a, b, c]: Poly| [c * law[0], a + c * law[1], b + c * law[2]];
    det([v, x(v), x(x(v))])
}
fn det([[a, b, c], [d, e, f], [g, h, i]]: [Poly; 3]) -> i128 {
    a * (e * i - f * h) + b * (f * g - d * i) + c * (d * h - e * g)
}
fn root(k: i128, den: i128, [a, b, c]: Poly) -> I {
    // Signs at the two exact rational endpoints (before interval evaluation).
    let f = |m: i128| ((m - c * den) * m - b * den * den) * m - a * den.pow(3);
    assert_ne!(f(k).signum(), f(k + 1).signum());
    I(frac(k, den).0, frac(k + 1, den).1)
}
fn triples(k: i128) -> impl Iterator<Item = Poly> {
    (-k..=k).flat_map(move |a| (-k..=k).flat_map(move |b| (-k..=k).map(move |c| [a, b, c])))
}

::core::include!("flat_neighbours/plastic.rs");

fn wrapped(turns: [I; 2], gap: i128) -> [I; 2] {
    turns.map(|t| {
        let step = n(gap) * t;
        step - n(step.nearest())
    })
}

// Place the short step from dot 0 or 1 at count gap + from + 1.
// No other gap available then is as short, even across the edges.
fn closest_step(turns: [I; 2], gap: i128, from: i128) -> [I; 2] {
    let step = wrapped(turns, gap);
    for (turn, delta) in turns.into_iter().zip(step) {
        let end = n(from) * turn + delta;
        assert!(end.above(n(0)) && n(1).above(end));
    }
    let squared = |[u, v]: [I; 2]| u.sq() + v.sq();
    let length = squared(step);
    for other in 1..=gap + from {
        if other != gap {
            assert!(squared(wrapped(turns, other)).above(length));
        }
    }
    step
}

#[test]
fn square_beats_history_volumes_and_norm_chord() {
    // Record g_1, g_E (Perrin shifted by one) and g_W at the same ticks.
    let mut perrin = [0, 2, 3];
    let mut lists = unit_gaps(BY_POWERS).zip(unit_gaps(ROUNDER));
    let ticks: [_; 39] = std::array::from_fn(|_| {
        let ([q, p, r], entry) = lists.next().unwrap();
        let [a, b, c] = perrin;
        perrin = [b, c, a + b];
        assert_eq!(entry, [a - 3 * q, p, r + p - q]);
        [q, a, entry[0]]
    });
    for five in ticks.windows(5) {
        for (j, volume) in [1, 23, 23].into_iter().enumerate() {
            let hankel = std::array::from_fn(|i| std::array::from_fn(|k| five[i + k][j]));
            assert_eq!(det(hankel), -volume);
        }
    }

    // Three readings of g_w starting at k recover the coefficients of ρᵏw:
    // y, x+z, y+z in that order. The impulse column thus gives ρ¹⁶.
    let recover = |k: usize, j: usize| {
        let [a, b, c] = [k, k + 1, k + 2].map(|i| ticks[i][j]);
        [b - c + a, a, c - a]
    };
    let e = recover(0, 1);
    let u = recover(16, 0);
    assert_eq!(e, [-1, 0, 3]);
    assert_eq!(recover(0, 2), [-4, 0, 3]);
    assert_eq!(u, [16, 28, 21]);
    let chord = |t: i128| [0, 1, 2].map(|i| e[i] + t * u[i]);
    assert_eq!(recover(22, 1), chord(23));
    assert_eq!(recover(26, 2), chord(21));
    for t in [0, 1, 21, 23] {
        assert_eq!(norm(chord(t), [1, 1, 0]), 23 + t * (t - 21) * (t - 23));
    }
}

#[cfg(feature = "experimental")]
::core::include!("flat_neighbours/ports.rs");

#[test]
fn square_beats_below_one_in_forty_six() {
    let s = root(754877666246, D, [1, 0, -1]);
    let e = n(2) + n(3) * s;
    let d = e.inv();
    let floor = frac(1, 46);
    let decay = frac(87, 100);
    assert!(decay.sq().above(s) && e.above(n(4)) && n(5).above(e));
    assert!(floor.above((0..40).fold(n(4), |a, _| a * decay)));

    let mut exceptions = Vec::new();
    let lists = unit_gaps(BY_POWERS).zip(unit_gaps(ROUNDER));
    for (k, ([q, ..], entry)) in lists.take(39).enumerate() {
        for gap in [q, entry[0]] {
            if gap == 0 {
                continue;
            }
            let phase = n(gap) * d;
            let nearest = phase.nearest();
            let beat = (phase - n(nearest)).abs();
            if floor.above(beat) {
                assert_ne!(gap, q);
                exceptions.push((k, gap, nearest));
            } else {
                assert!(beat.above(floor));
            }
        }
    }
    assert_eq!(exceptions, [(17, 47, 11), (28, 1032, 242)]);
    let least = (n(1032) * d - n(242)).abs();
    assert!((n(47) * d - n(11)).abs().above(least));

    let [w, x, y] = ROUNDER.map(|row| eval(row, s));
    let turns = [x * w.inv(), y * w.inv()];
    closest_step(turns, 47, 0);
    let [u, v] = closest_step(turns, 1032, 1);
    assert!(n(0).above(v));
    assert!(frac(22, 1000).sq().above(u.sq() + v.sq()));
    let [x, y] = wrapped(turns, 1);
    assert!((x.sq() + y.sq()).above(frac(44, 1000).sq()));
}

#[test]
fn square_beats_first_common_multiple() {
    let s = root(754877666246, D, [1, 0, -1]);
    let d = (n(2) + n(3) * s).inv();
    let floor = frac(1, 46);
    let least = (n(11 * 1367) * d - n(3526)).abs();
    assert!(least.above(floor) && frac(23, 1000).above(least));

    // Multiplying by 11 preserves the nonzero residue modulo 23.
    let error = (0..61).fold(n(44), |a, _| a * frac(87, 100));
    assert!(frac(9, 1000).above(error));
    assert!((frac(1, 23) - error).above(least));
    for basis in [BY_POWERS, ROUNDER] {
        for [gap, ..] in unit_gaps(basis).take(60) {
            if gap == 0 || gap == 1367 {
                continue;
            }
            let phase = n(11 * gap) * d;
            assert!((phase - n(phase.nearest())).abs().above(least));
        }
    }

    let [w, x, y] = ROUNDER.map(|row| eval(row, s));
    let turns = [x * w.inv(), y * w.inv()];
    closest_step(turns, 1367, 1);
    // Each smaller multiplier fails on an actual closest pair.
    let gaps = [47, 1032, 27, 16, 3178, 27, 30140, 16, 27, 3178];
    for (m, gap) in (1..).zip(gaps) {
        let deal = if gap == 16 { [s, s.sq()] } else { turns };
        closest_step(deal, gap, 1);
        let phase = n(m * gap) * d;
        assert!(floor.above((phase - n(phase.nearest())).abs()));
    }

    // Transfer the bound on the whole lists, not the identity of the
    // winning gap. 23/E = -2 + 3s + 9s²; divide before reducing.
    let circle = 1_i128 << 64;
    let (a, b) = morph::turn::plastic(1);
    let numerator = 11 * (-2 * circle + 3 * i128::from(a) + 9 * i128::from(b));
    let beat = numerator.div_euclid(23).rem_euclid(circle) as u64;
    assert_eq!(beat, 0x9450_9257_E498_9D3E);
    // Each odd control word costs under one unit, the quotient one
    // more. The difference of two cuts loses less than one cut.
    let allowance = frac(11 * (3 + 9) + 23, 23 << 32) + frac(1, 1 << 53);
    let cost = frac(2, 1_000_000_000);
    assert!(cost.above(allowance) && least.above(floor + cost));

    // Cut each endpoint, not the gap. Here they differ by one grid unit.
    let grid = 1_u64 << 53;
    let phase = |i| morph::turn::rank(beat.wrapping_mul(i), grid);
    let apart = phase(1).abs_diff(phase(1368));
    assert_eq!(apart, 202_660_536_558_091);
    assert_eq!(grid - phase(1367), apart + 1);
    assert!(46 * apart.min(grid - apart) > grid);
}

// The edge can block several shortcuts below a limiting floor.
// See flat/turns.md, “When the edge changes the floor”.
#[test]
fn the_origin_blocks_the_shortcuts_below_the_limit() {
    let law = [1, 0, -1];
    let a = root(754877666246, D, law);
    // Each exceptional gap and the last count where it falls below F.
    // At 185 negate all rows for a positive denominator, then reverse X.
    let reversed = [[-1, 4, 6], [0, 1, 1], [0, -1, -2]];
    for (basis, volume, millionths, stop, exceptions) in [
        (ROUNDER, 23, 598603, 4, &[][..]),
        (NORM_37, 37, 610592, 7, &[(2, 3)]),
        (NORM_359, 359, 611503, 51, &[(4, 5)]),
        (reversed, 185, 610592, 33, &[(1, 2), (3, 5), (20, 21)]),
    ] {
        let [w, x, y] = basis;
        assert_eq!(norm(w, law), volume);
        // Columns of the inverse up to a common sign. Apply the lift
        // (q,p,r) ↦ (a+a²)q + (1+a)p + r to each column.
        let cross =
            |[i, j, k]: Poly, [l, m, s]: Poly| [j * s - k * m, k * l - i * s, i * m - j * l];
        let [i, j, k] = cross(x, y);
        assert_eq!((i * w[0] + j * w[1] + k * w[2]).abs(), 1);
        let lift = |[q, p, r]: Poly| [p + r, q + p, q];
        let scale = eval(w, a).inv();
        let d = (n(3) * a.sq() + n(2) * a) * scale;
        let [u, v] = [cross(y, w), cross(w, x)].map(lift);
        let size = |p| n(norm(p, law).abs()) * eval(p, a).abs().inv();
        let trace = d * (size(u) + size(v));
        // The scaled form has determinant 23/4. Its trace as a function
        // of F² is decreasing up to 2/√23.
        let at = |s: I| s.inv() + frac(23, 4) * s;
        let lo = frac(millionths, 1000000).sq();
        let hi = frac(millionths + 1, 1000000).sq();
        assert!(at(lo).above(trace) && trace.above(at(hi)));
        let lean = eval(u, a).sq() + eval(v, a).sq();
        assert!((n(stop) * d.sq()).above(hi * lean));

        let [x, y] = [x, y].map(|p| eval(p, a) * scale);
        for q in 1..stop - 1 {
            let [dx, dy] = wrapped([x, y], q);
            let wrapped = dx.sq() + dy.sq();
            if let Some(&(_, last)) = exceptions.iter().find(|&&(gap, _)| gap == q) {
                assert!(lo.above(n(last) * wrapped));
                assert!((n(last + 1) * wrapped).above(hi));
                if volume != 185 {
                    assert!(dx.1 < 0 && dy.0 > 0);
                }
                let place = |i| {
                    [x, y].map(|t| {
                        let v = n(i) * t;
                        let k = v.0.div_euclid(D);
                        assert_eq!(k, v.1.div_euclid(D));
                        v - n(k)
                    })
                };
                for i in 0..last - q {
                    let [a, b] = place(i);
                    let [c, d] = place(i + q);
                    assert!((n(i + q + 1) * ((a - c).sq() + (b - d).sq())).above(hi));
                }
            } else {
                assert!((n(q + 1) * wrapped).above(hi), "norm {volume}, gap {q}");
            }
        }
    }
}

::core::include!("flat_neighbours/lattices.rs");
::core::include!("flat_neighbours/heptagon.rs");
