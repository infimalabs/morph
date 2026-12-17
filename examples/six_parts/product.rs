//! Switch between mixed coefficients and powers of θ = φρ. The six power
//! coefficients share a fixed denominator; not every integer sextuple is a valid numerator.

use super::{Golden, ONE, Part, Plastic, Six, Ungolden, Unplastic, small};
use std::array;

type Row = [Part; 6];
type Matrix = [Row; 6];

// Seven times the inverse of the matrix with columns 1,…,θ⁵. Its last row
// measures the missing class. Check both the generated columns and their determinant below.
const INTO_POWERS: Matrix = [
    [7, 1, 2, -4, 0, -2],
    [0, -12, -3, -1, 7, 3],
    [0, -2, 17, 1, 0, -10],
    [0, 5, 10, 1, 0, -10],
    [0, 4, 1, -2, 0, -1],
    [0, -2, -4, 1, 0, 4],
];

fn parts(x: Six) -> Row {
    array::from_fn(|j| x.part(j))
}

fn columns(cols: [Six; 6]) -> Matrix {
    array::from_fn(|i| array::from_fn(|j| cols[j].part(i)))
}

fn apply(matrix: &Matrix, x: Row) -> Option<Row> {
    let mut result = [0_i128; 6];
    for (out, row) in result.iter_mut().zip(matrix) {
        for (&m, v) in row.iter().zip(x) {
            if m != 0 {
                *out = out.checked_add(m.checked_mul(v)?)?;
            }
        }
    }
    Some(result)
}

// Minor expansion on the fixed small matrix of powers, independent of INTO_POWERS.
fn determinant(rows: &[Row], remaining: u8) -> Part {
    let Some((row, rest)) = rows.split_first() else {
        return 1;
    };
    let mut det = 0;
    let mut sign = 1;
    for (j, &entry) in row.iter().enumerate() {
        let bit = 1 << j;
        if remaining & bit != 0 {
            if entry != 0 {
                det += sign * entry * determinant(rest, remaining ^ bit);
            }
            sign = -sign;
        }
    }
    det
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Powers(Row);

impl Powers {
    fn of(x: Six) -> Option<Self> {
        apply(&INTO_POWERS, parts(x)).map(Self)
    }

    fn mixed(self, basis: &Matrix) -> Option<Six> {
        let row = apply(basis, self.0)?;
        if row.iter().any(|&n| n % 7 != 0) {
            return None;
        }
        Some(Six(array::from_fn(|i| {
            array::from_fn(|j| row[3 * i + j] / 7)
        })))
    }

    fn class(self) -> usize {
        self.0[5].rem_euclid(7) as usize
    }

    // θ⁶ = 1 − θ − θ² + 4θ³ + 3θ⁴. The numerator steps; the denominator stays seven.
    fn next(self) -> Option<Self> {
        let [a, b, c, d, e, f] = self.0;
        Some(Self([
            f,
            a.checked_sub(f)?,
            b.checked_sub(f)?,
            c.checked_add(f.checked_mul(4)?)?,
            d.checked_add(f.checked_mul(3)?)?,
            e,
        ]))
    }

    fn previous(self) -> Option<Self> {
        let [a, b, c, d, e, f] = self.0;
        Some(Self([
            b.checked_add(a)?,
            c.checked_add(a)?,
            d.checked_sub(a.checked_mul(4)?)?,
            e.checked_sub(a.checked_mul(3)?)?,
            f,
            a,
        ]))
    }
}

pub(super) fn print() {
    let mut power = ONE;
    let basis = columns(array::from_fn(|_| {
        let old = power;
        power = old.step(Golden).step(Plastic);
        old
    }));
    let index = determinant(&basis, 0b11_1111).abs();
    assert_eq!(index, 7);
    // A generic matrix assembled by ring multiplication, not by the power recurrence.
    let action = |factor: Six| columns(array::from_fn(|j| Six::unit(j).mul(factor)));
    let forward = action(ONE.step(Golden).step(Plastic));
    let reverse = action(ONE.step(Unplastic).step(Ungolden));
    let mut counts = [0; 7];
    for i in 0..729 {
        let x = small(i);
        let p = Powers::of(x).unwrap();
        assert_eq!(p.mixed(&basis), Some(x));
        counts[p.class()] += 1;
        assert_eq!(p.0.iter().all(|n| n % 7 == 0), p.class() == 0);
        let next = p.next().unwrap();
        let previous = p.previous().unwrap();
        assert_eq!(next.class(), 5 * p.class() % 7);
        for (actual, direct, matrix) in [
            (next, x.step(Golden).step(Plastic), &forward),
            (previous, x.step(Unplastic).step(Ungolden), &reverse),
        ] {
            assert_eq!(actual.mixed(&basis), Some(direct));
            assert_eq!(apply(matrix, parts(x)), Some(parts(direct)));
        }
        assert_eq!(next.previous(), Some(p));
        assert_eq!(previous.next(), Some(p));
    }
    assert!(!counts.contains(&0));
    let phi = Powers::of(super::GOLDEN).unwrap();
    assert_eq!(phi.class(), 1);
    println!(
        "Index of the integral θ powers: {index}. φ has numerators {:?} / 7.",
        phi.0
    );
    println!(
        "729 signed entries by residue: {counts:?}; both steps and inverses agree with the mixed and matrix controls."
    );
    // A valid integral multiple of θ⁵ fits on entry, but 4f cannot fit on the step.
    let large = Powers([0, 0, 0, 0, 0, Part::MAX / 7 * 7]);
    assert_eq!(large.next(), None);
    assert_eq!(Powers::of(Six::whole(Part::MAX)), None);
    println!(
        "Width limits: refused a too-wide switch and a too-wide product step; inputs unchanged."
    );
}

// Quadratics in ρ, sampled over the golden integers. The caller supplies
// i32 slots: even the largest sample has fewer than 36 bits per coordinate.
fn samples(x: Six) -> [Six; 5] {
    let [a, b, c] = array::from_fn(|j| Six(x.0.map(|row| [row[j], 0, 0])));
    let g = |v: Six| v.step(Golden);
    let h = |v| g(g(v));
    [
        a,
        a.add(b).add(c),
        a.add(g(b.add(g(c)))),
        a.add(h(b.add(h(c)))),
        c,
    ]
}

pub(super) fn multiply(x: Six, y: Six) -> Six {
    let left = samples(x);
    let right = samples(y);
    let [a, b, c, d, top] = array::from_fn(|i| {
        let [[u, ..], [v, ..]] = left[i].0;
        let [[s, ..], [t, ..]] = right[i].0;
        let low = u * s;
        let high = v * t;
        let cross = (u + v) * (s + t);
        Six([[low + high, 0, 0], [cross - low, 0, 0]])
    });
    // Evaluate the five interpolation polynomials at ρ. Finite denominators
    // are −φ³, 1, −1, φ³; the monic vanishing polynomial takes the top term.
    let r = |v: Six| v.step(Plastic);
    let r1 = |v| r(v).sub(v);
    let rg = |v| r(v).sub(v.step(Golden));
    let rh = |v| r(v).sub(v.step(Golden).step(Golden));
    let scale = |v: Six| v.step(Ungolden).step(Ungolden).step(Ungolden);
    let outer = scale(r1(rg(r(d).sub(rh(a)))));
    let inner = r(rh(rg(b).sub(r1(c))));
    outer.add(inner).add(r(r1(rg(rh(top)))))
}

#[cfg(all(test, feature = "experimental"))]
mod tests {
    use super::{Part, Powers, Six};
    use morph::determinant_in_place;
    use morph::experimental::bridge::smith;
    use morph::experimental::integer_lift::{IntegerImage, LiftError};
    use morph::experimental::joining::{long_next, park};

    #[test]
    fn cubic_probe_sees_a_null_move_but_not_its_golden_conjugate() {
        use super::{ONE, array, columns, determinant};
        use morph::experimental::frame::SixRegister;

        // Seven determinant samples fix the sextic. Use small integer
        // fixtures, so even the unreduced minor expansions fit i128.
        let norm = |x: Six| determinant(&columns(array::from_fn(|i| x.mul(Six::unit(i)))), 63);
        let probe = |s: Six, d: Six| {
            let base = norm(s);
            let pairs = [1, 2, 3].map(|t| {
                let delta = d.mul(Six::whole(t));
                let plus = norm(s.add(delta));
                let minus = norm(s.sub(delta));
                (plus, minus)
            });
            (base, pairs)
        };
        let x = SixRegister([[-2, -2, 3], [0, 2, 0]]);
        let conjugate = SixRegister([[-2, 0, 3], [0, -2, 0]]);
        let wide = |v: SixRegister| Six(v.0.map(|row| row.map(Part::from)));
        let (base, pairs) = probe(ONE, wide(x));
        assert_eq!(base, 1);
        assert_eq!(probe(ONE, wide(conjugate)), (base, pairs));
        for sign in [1, -1] {
            let (_, samples) = probe(ONE, wide(x).mul(Six::whole(sign)));
            // Odd and even quotients are quadratics in t² with the
            // linear and quadratic responses as their constant terms.
            let [[a, u], [b, v], [c, w]] = array::from_fn(|i| {
                let t = i as Part + 1;
                let (p, m) = samples[i];
                let exact = |n: Part, d: Part| {
                    assert_eq!(n % d, 0);
                    n / d
                };
                [exact(p - m, 2 * t), exact(p + m - 2, 2 * t * t)]
            });
            assert_eq!(15 * a - 6 * b + c, 0);
            assert_eq!(15 * u - 6 * v + w, 0);
            assert_eq!(-13 * a + 16 * b - 3 * c, 24 * 24 * sign);
            assert_ne!(a, 24 * sign);
        }
        let square = x.checked_mul(x).unwrap();
        let cube = square.checked_mul(x).unwrap();
        assert_eq!([x, square, cube].map(SixRegister::total_trace), [0, 0, 72]);

        let unit = SixRegister([[1, 0, 0], [0; 3]]);
        let gains = [
            (unit.golden_step().unwrap(), -1),
            (unit.plastic_step().unwrap(), 1),
        ];
        for (gain, sign) in gains {
            let moved = probe(wide(gain), wide(gain.checked_mul(x).unwrap()));
            assert_eq!(moved, (sign, pairs.map(|(p, m)| (sign * p, sign * m))));
        }
        let slopes = |d: SixRegister| {
            let a = d.golden_step().unwrap();
            let b = a.plastic_step().unwrap();
            [a, b, b.plastic_step().unwrap()].map(SixRegister::total_trace)
        };
        assert_eq!(slopes(x)[1] - slopes(conjugate)[1], 20);

        // The first two fixed slopes can both miss the orientation.
        let row = [4, 9, -6];
        let y = SixRegister([[0; 3], row]);
        let other = SixRegister([row, row.map(|v| -v)]);
        assert_eq!(probe(ONE, wide(y)), probe(ONE, wide(other)));
        let [l, r] = [y, other].map(slopes);
        assert_eq!(array::from_fn(|i| l[i] - r[i]), [0, 0, 115]);
    }

    // Evaluate at 0..=10. Clear the two input denominators and the ten
    // linear factors' common denominator before returning to the lattice.
    fn rational_product(x: Six, y: Six) -> Six {
        let [a, b] = [x, y].map(|v| Powers::of(v).unwrap().0);
        let mut sum = crate::ZERO;
        let factorial = (1..=10).product::<Part>();
        for i in 0..=10 {
            let eval = |p: super::Row| p.into_iter().rev().fold(0, |s, c| i * s + c);
            let mut term = Six::whole(eval(a) * eval(b));
            let mut denominator = 1;
            for j in (0..=10).filter(|&j| j != i) {
                let shifted = term.step(super::Golden).step(super::Plastic);
                term = shifted.sub(term.mul(Six::whole(j)));
                denominator *= i - j;
            }
            sum = sum.add(term.mul(Six::whole(factorial / denominator)));
        }
        crate::exact(sum, 49 * factorial).unwrap()
    }

    fn split(x: Six) -> [Part; 6] {
        std::array::from_fn(|i| {
            let g = [26, 34][i / 3];
            let r = [4, 13, 42][i % 3];
            let [a, b] = x.0.map(|[u, v, w]| u + r * (v + r * w));
            (a + g * b).rem_euclid(59)
        })
    }

    #[test]
    fn mixed_products_price_the_same_answer_but_not_the_same_checkpoint() {
        use super::{multiply, samples};
        use crate::{GOLDEN, ONE, PLASTIC, ZERO};
        use morph::experimental::frame::SixRegister;

        let native = |x: Six| SixRegister(x.0.map(|r| r.map(|v| i64::try_from(v).unwrap())));
        let check = |x: Six, y: Six| {
            let z = multiply(x, y);
            assert_eq!(native(z), native(x).checked_mul(native(y)).unwrap());
            assert_eq!(rational_product(x, y), z);
            let [a, b] = [x, y].map(split);
            assert_eq!(split(z), std::array::from_fn(|i| a[i] * b[i] % 59));
            z
        };
        for i in 0..6 {
            for j in 0..6 {
                check(Six::unit(i), Six::unit(j));
            }
        }
        let x = PLASTIC.mul(PLASTIC.sub(ONE));
        let y = PLASTIC.sub(GOLDEN).mul(PLASTIC.sub(GOLDEN.add(ONE)));
        let z = check(check(x, y), ONE);
        assert_ne!(z, ZERO);
        // Retaining just the five samples through all three factors loses z.
        let [a, b, c] = [x, y, ONE].map(samples);
        for i in 0..5 {
            assert_eq!(a[i].mul(b[i]).mul(c[i]), ZERO);
        }
        let edge = Six([[i32::MIN.into(); 3], [i32::MAX.into(); 3]]);
        assert_eq!(multiply(edge, edge), edge.mul(edge));
    }

    #[test]
    fn quarter_sums_recover_a_basis_before_but_not_after_wrapping() {
        use super::{Golden, ONE, Plastic, apply, array, columns, determinant};
        use morph::experimental::frame::SixRegister;

        let position = |g, p| {
            let x = (0..g).fold(ONE, |v, _| v.step(Golden));
            (0..p).fold(x, |v, _| v.step(Plastic))
        };
        let raw = array::from_fn(|i| position(3 * (i / 3), [0, 1, 7][i % 3]));
        let [_, _, p, g, _, gp] = raw;
        let basis = array::from_fn(|i| position(1 + i / 3, 4 + i % 3));
        for (i, x) in basis.into_iter().enumerate() {
            // Build the quarter sums independently from the four original corners.
            let combine = |a: Six, b| if i < 3 { a.sub(b) } else { a.add(b) };
            let a = combine(gp, p);
            let b = combine(g, ONE);
            let four = match i % 3 {
                0 => a.sub(b),
                1 => a.add(b),
                _ => a.add(b).step(Plastic),
            };
            assert_eq!(four, x.add(x).add(x.add(x)));
        }
        assert_eq!(determinant(&columns(basis), 63).abs(), 1);
        assert_eq!(determinant(&columns(raw), 63).abs(), 32);

        let tap = |grid: [Six; 6]| grid.map(|u| array::from_fn(|i| u.mul(Six::unit(i)).part(0)));
        let tapes = [tap(basis), tap(raw)];
        for j in 0..6 {
            let x = Six::unit(j);
            let [a, c, b, d, f, e] = tapes[0].map(|row| i64::try_from(row[j]).unwrap());
            let mut register = SixRegister([[a, b, c], [d, e, f]]);
            for _ in 0..4 {
                register = register.undo_plastic().unwrap();
            }
            let back = register.undo_golden().unwrap();
            assert_eq!(back.0.map(|row| row.map(Part::from)), x.0);
        }
        // Even at a joint stride that returns modulo two, the half-gap
        // cannot reach a register with nonzero tag at (φ,ρ) = (3,2) mod 5.
        let joint = position(21, 21).sub(ONE);
        let tag = [1, 2, 4, 3, 6, 12];
        for j in 0..6 {
            let gap = super::parts(joint.mul(Six::unit(j)));
            assert!(gap.iter().all(|x| x % 2 == 0));
            let value: Part = gap.into_iter().zip(tag).map(|(x, w)| x / 2 * w).sum();
            assert_eq!(value % 5, 0);
        }
        // Count the states tied with zero under each scalar tape.
        for (m, lost) in [(2_i128, 16), (4, 32)] {
            let mut ties = [0; 2];
            for n in 0..m.pow(6) {
                let x = array::from_fn(|i| n / m.pow(i as u32) % m);
                for (k, grid) in tapes.iter().enumerate() {
                    if apply(grid, x).unwrap().iter().all(|v| v % m == 0) {
                        ties[k] += 1;
                    }
                }
            }
            assert_eq!(ties, [1, lost]);
        }
    }

    fn in_image<const M: usize, const N: usize>(image: &IntegerImage<M, N>, x: [Part; M]) -> bool {
        match image.lift(x) {
            Ok(_) => true,
            Err(LiftError::NotInImage) => false,
            Err(LiftError::Overflow) => panic!("integer lift overflow"),
        }
    }

    // Keep both rows of n coefficients, even when a law factors.
    fn check<const D: usize>(m: Part, sign: Part, q: Part) {
        const { assert!(D >= 4 && D.is_multiple_of(2)) };
        let n = D / 2;
        let tick = |state: &mut [Part; D]| {
            let (a, b) = state.split_at_mut(n);
            for i in 0..n {
                (a[i], b[i]) = (sign * b[i], a[i] + m * b[i]);
            }
            for row in [a, b] {
                row.rotate_right(1);
                row[1] += q * row[0];
            }
        };
        let mut power = [0; D];
        power[0] = 1;
        let mut rows = [[0; D]; D];
        for j in 0..D {
            for (row, &x) in rows.iter_mut().zip(&power) {
                row[j] = x;
            }
            tick(&mut power);
        }

        let (mut l, mut k) = (1, m);
        for _ in 2..n {
            (l, k) = (k, m * k + sign * l);
        }
        let degree = n as u32;
        let index = (k.pow(degree) - q.pow(degree) * (sign * l).pow(degree - 1)).abs();
        let volume = determinant_in_place(&mut { rows }).unwrap().abs();
        assert_eq!(volume, index);

        // Cramer's rule keeps the intermediates to minors instead of growing
        // a change of basis. At rank loss a determinant cannot decide a lift.
        let singular = (volume == 0).then(|| IntegerImage::new(rows).unwrap());
        let in_span = |x: [Part; D]| {
            if let Some(image) = &singular {
                return in_image(image, x);
            }
            (0..D).all(|i| {
                let mut replaced = rows;
                for (row, y) in replaced.iter_mut().zip(x) {
                    row[i] = y;
                }
                determinant_in_place(&mut replaced).unwrap() % volume == 0
            })
        };
        let mut negates = true;
        let mut fixes = [true; 6];
        for j in 0..D {
            let mut state = [0; D];
            state[j] = 1;
            for (i, fixed) in fixes.iter_mut().enumerate() {
                tick(&mut state);
                if i + 1 == n {
                    let mut relation = state.map(|x| l * x);
                    relation[j] += (-sign).pow(degree - 1);
                    assert!(in_span(relation));
                    if n == 3 {
                        state[j] += 1;
                        negates &= in_span(state);
                        state[j] -= 1;
                    }
                }
                state[j] -= 1;
                *fixed = *fixed && in_span(state);
                state[j] += 1;
            }
        }
        let period = fixes.iter().position(|&fixed| fixed).map(|i| i + 1);
        if q == 1 {
            assert_eq!(period == Some(6), (m, sign, n) == (1, 1, 3));
            if n == 3 {
                assert_eq!(index != 1 && negates, (m, sign) == (1, 1));
            }
            if (m, sign, n) == (-1, 1, 3) {
                assert_eq!(period, Some(3));
            }
        }
        if (m, sign, n) == (1, 1, 3) {
            let basis = smith(D, &rows).unwrap();
            let e = if q % 2 == 0 { 2 } else { 1 };
            let mut diagonal = [0; 6];
            diagonal[..basis.rank()].copy_from_slice(basis.factors());
            assert_eq!(diagonal, [1, 1, 1, e, e, index / (e * e)]);
            assert!(negates);
            // Filter both turn seeds by x^3 - qx - 1, independently of the product.
            let split = smith(2, &[[-2, -q], [q, -2 - q]]).unwrap();
            assert_eq!(split.factors(), &[e, (q * q + 2 * q + 4) / e]);
            assert_eq!(period, Some(if q == 0 { 3 } else { 6 }));
        }
    }

    #[test]
    fn changing_the_laws_changes_the_clock_on_missing_classes() {
        for m in -3..=3 {
            for sign in [-1, 1] {
                check::<4>(m, sign, 1);
                check::<6>(m, sign, 1);
                check::<8>(m, sign, 1);
                check::<10>(m, sign, 1);
                check::<12>(m, sign, 1);
            }
        }
        for q in [-2, -1, 0, 2, 3] {
            check::<6>(1, 1, q);
        }
    }

    #[test]
    fn the_product_class_tracks_the_long_window_and_its_six_tick_change() {
        for h in 0..7 {
            for k in 0..7 {
                let mut window = [0, 0, 0, h, k];
                let mixed = Six([[0, h.into(), 0], [(k - h).into(), h.into(), 0]]);
                let start = Powers::of(mixed).unwrap();
                let mut powers = start;
                for _ in 0..6 {
                    let [a, b] = park(window).unwrap().1;
                    assert_eq!(powers.class(), (b - 3 * a).rem_euclid(7) as usize);
                    window = long_next(window).unwrap();
                    powers = powers.next().unwrap();
                }
                // The initial first three words were zero.
                let [x, y, z, ..] = window;
                let change = (5 * (x + 4 * y + 5 * z)).rem_euclid(7);
                assert_eq!(start.class(), change as usize);
                assert_eq!(powers.class(), start.class());
            }
        }
    }

    #[test]
    fn two_digits_of_the_product_displacement_recover_the_starting_class() {
        use super::{Golden, Plastic, Row, small};

        let tick = |x: Six| x.step(Golden).step(Plastic);
        // Convert the actual mixed steps, then remove the shared denominator.
        let coefficients = |x: Six, ticks: usize, add: Part| -> Row {
            let y = (0..ticks).fold(x, |y, _| tick(y));
            let a = Powers::of(x).unwrap().0;
            let b = Powers::of(y).unwrap().0;
            std::array::from_fn(|i| {
                let n = b[i] + add * a[i];
                assert_eq!(n % 7, 0);
                n / 7
            })
        };
        let recover = |row: Row, z: Part| {
            let value = row.iter().rev().fold(0, |v, c| (z * v + c).rem_euclid(49));
            assert_eq!(value % 7, 0);
            (-value / 7).rem_euclid(7) as usize
        };
        let phi = Six::unit(3);
        assert_eq!(coefficients(phi, 6, -1), [2, -1, -2, 6, 5, 0]);
        assert_eq!(coefficients(phi, 1, 2), [-1, -1, 0, 1, 0, 0]);

        let collision = Six([[0, 8, 4], [5, 13, 7]]);
        let delta = coefficients(collision, 6, -1);
        assert_eq!(delta, [4, -1, -5, 11, 20, 11].map(|v| 7 * v));
        assert_eq!(delta.map(|v| v % 7), coefficients(Six::whole(0), 6, -1));
        assert_eq!(recover(delta, 19), 1);

        for x in (0..729).map(small).chain([collision]) {
            let class = Powers::of(x).unwrap().class();
            for (ticks, add, z) in [(6, -1, 19), (1, 2, -2)] {
                assert_eq!(recover(coefficients(x, ticks, add), z), class);
                assert_eq!(recover(coefficients(tick(x), ticks, add), z), 5 * class % 7);
            }
        }
    }

    // In both quotients use coefficients on 1,t,t² and t³ = -1.
    type Poly = [Part; 3];

    fn turn([a, b, c]: Poly) -> Poly {
        [-c, a, b]
    }

    fn same<const N: usize>(relations: &IntegerImage<3, N>, x: Poly, y: Poly) -> bool {
        in_image(relations, std::array::from_fn(|i| x[i] - y[i]))
    }

    // Close under +1 and a tick, testing equality by integer combinations
    // of relation columns, not by evaluation at -1 or by Smith coordinates.
    fn finite<const N: usize>(relations: &IntegerImage<3, N>, fixed: [Part; 4]) -> Vec<Poly> {
        let mut reps = Vec::with_capacity(fixed[3] as usize);
        reps.push([0; 3]);
        let mut counts = [0; 4];
        let mut i = 0;
        while i < reps.len() {
            let x @ [a, b, c] = reps[i];
            i += 1;
            for y in [[a + 1, b, c], turn(x)] {
                if !reps.iter().any(|&z| same(relations, y, z)) {
                    assert!(reps.len() < fixed[3] as usize);
                    reps.push(y);
                }
            }
            let mut y = x;
            for (count, steps) in counts.iter_mut().zip([1, 1, 1, 3]) {
                for _ in 0..steps {
                    y = turn(y);
                }
                *count += Part::from(same(relations, x, y));
            }
        }
        assert_eq!(counts, fixed);
        reps
    }

    #[test]
    fn a_turn_class_can_lose_its_period_in_the_product() {
        for q in -4_i128..=4 {
            // Columns are 2+qt and its two shifts; projection kills H as well.
            let product = IntegerImage::new([[2, 0, -q], [q, 2, 0], [0, q, 2]]).unwrap();
            let split = IntegerImage::new([[2, 0, -q, 1], [q, 2, 0, -1], [0, q, 2, 1]]).unwrap();
            let k = (2 - q).abs();
            let e = if q % 2 == 0 { 2 } else { 1 };
            let two_ticks = if k % 3 == 0 { 3 } else { 1 };
            let turns = finite(&split, [1, two_ticks, e * e, q * q + 2 * q + 4]);
            if k != 0 {
                let classes = finite(&product, [e, k, e * e * e, (8 - q.pow(3)).abs()]);
                if two_ticks == 3 {
                    // Every two-tick return projects to zero, missing both
                    // nonzero two-tick returns counted on the turn side.
                    for x in classes {
                        assert_eq!(same(&product, x, turn(turn(x))), same(&split, x, [0; 3]));
                    }
                    continue;
                }
            }
            let lift = |[a, b, c]: Poly| {
                let value = a - b + c;
                let r = if k == 0 {
                    (value + 1).div_euclid(3)
                } else {
                    (0..k).find(|r| (3 * r - value) % k == 0).unwrap()
                };
                [a - r, b + r, c - r]
            };
            for &x in &turns {
                let [a, b, c] = x;
                let y = lift(x);
                assert!(same(&split, x, y));
                assert!(same(&product, y, lift([a + 1, b - 1, c + 1])));
                let &next = turns.iter().find(|&&z| same(&split, z, turn(x))).unwrap();
                assert!(same(&product, turn(y), lift(next)));
            }
            if q == 2 {
                assert!(!same(&product, [2, 0, 0], lift([2, 0, 0])));
            }
        }
    }
}
