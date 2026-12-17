use std::collections::HashSet;

// A point in dual simple-root coordinates. Each entry is a + b*t + c*t²,
// t = 2 cos(pi/7). Start strictly inside the fundamental chamber.
type Point = [[i64; 3]; 3];
const START: Point = [[1, 0, 0]; 3];
pub(super) const MAX_RADIUS: usize = 30;

fn reflect(mut point: Point, i: usize, first: i64, last: &impl Fn([i64; 3]) -> [i64; 3]) -> Point {
    let x = point[i];
    point[i] = x.map(|v| -v);
    for (j, y) in point.iter_mut().enumerate() {
        let delta = match (i, j) {
            (0, 1) | (1, 0) => x.map(|v| first * v),
            (1, 2) | (2, 1) => last(x),
            _ => continue,
        };
        for k in 0..3 {
            y[k] += delta[k];
        }
    }
    point
}

pub(super) fn shells(radius: usize) -> Vec<i64> {
    // Each reflection increases the largest absolute coefficient at most 4x.
    assert!(radius <= MAX_RADIUS);
    walk(radius, 1, |[a, b, c]| [-c, a + 2 * c, b + c])
}

fn walk(radius: usize, first: i64, last: impl Fn([i64; 3]) -> [i64; 3]) -> Vec<i64> {
    let mut before = HashSet::new();
    let mut layer = HashSet::from([START]);
    let mut next = HashSet::new();
    let mut counts = Vec::with_capacity(radius + 1);
    counts.push(1);
    for _ in 0..radius {
        for &point in &layer {
            for i in 0..3 {
                let neighbor = reflect(point, i, first, &last);
                // Adjacent chambers have opposite parity. Only the previous
                // sphere can be an already visited neighbor of this sphere.
                if !before.contains(&neighbor) {
                    next.insert(neighbor);
                }
            }
        }
        counts.push(next.len() as i64);
        std::mem::swap(&mut before, &mut layer);
        std::mem::swap(&mut layer, &mut next);
        next.clear();
    }
    counts
}

#[test]
fn the_half_angle_carries_crystal_addresses_but_not_the_rounded_steps() {
    use morph::{cover, ring::Heptagon};
    use std::num::Wrapping;

    let t = Heptagon([0, 1, 0]);
    let s = Heptagon([-1, 1, 1]); // the chamber multiplier, 2 cos(pi/7)
    let two = Heptagon([2, 0, 0]);
    let double = |x: Heptagon| x.checked_mul(x).unwrap().checked_sub(two).unwrap();
    assert_eq!(double(s), t);
    // Doubling twice takes 2π/7 to 8π/7, with the same cosine as 6π/7.
    assert_eq!(double(double(t)).checked_add(s), Some(Heptagon::default()));

    // t = s² − 2; t² = 3 + s − s². Check the other basis vector too:
    // by linearity this carries every crystal address, not just a sample.
    let s2 = s.checked_mul(s).unwrap();
    assert_eq!(
        Heptagon([3, 0, 0]).checked_add(s).unwrap().checked_sub(s2),
        t.checked_mul(t)
    );

    // The indexed powers clock rounds the two steps separately. The exact
    // change of basis on the reciprocal powers does not commute with that.
    let seven = cover::powers([-1, -2, 1]).unwrap();
    let fourteen = cover::powers([1, -2, -1]).unwrap();
    let a = Wrapping(seven.steps()[0]);
    let b = Wrapping(seven.steps()[1]);
    let carried = [(-a - b).0, (-a * Wrapping(3) - b * Wrapping(2)).0];
    assert_eq!(
        fourteen.steps(),
        [carried[0].wrapping_add(1), carried[1].wrapping_add(2)]
    );
}

#[test]
fn the_twenty_first_turn_adds_one_real_square_root() {
    use morph::ring::Heptagon;

    let c = |v| Heptagon([v, 0, 0]);
    let add = |a: Heptagon, b| a.checked_add(b).unwrap();
    let sub = |a: Heptagon, b| a.checked_sub(b).unwrap();
    let mul = |a: Heptagon, b| a.checked_mul(b).unwrap();
    let sq = |x| mul(x, x);
    let x = Heptagon([0, 1, 0]); // trace of ζ₇
    let x2 = sub(sq(x), c(2));
    let x4 = sub(sq(x2), c(2));

    // For ζ=ζ₂₁, the traces of ζ and ζ⁸ have sum −x2 and product
    // x4−1: in the product, the exponents are ±7 and ±9.
    // Thus 14 times either trace is A ± B√21. Both must triple back to
    // the seven-clock trace: t³−3t=x. Compare the coefficients separately.
    let a = mul(c(-7), x2);
    let b = Heptagon([-2, 2, 3]);
    assert_eq!(sub(sq(a), mul(c(21), sq(b))), mul(c(196), sub(x4, c(1))));
    assert_eq!(
        mul(a, sub(add(sq(a), mul(c(63), sq(b))), c(588))),
        mul(c(2744), x)
    );
    assert_eq!(add(mul(c(3), sq(a)), mul(c(21), sq(b))), c(588));
    // The squared relation alone cannot choose a conjugate. B times
    // the positive 2+x−x² equals 7x, so B is positive at 2cos(2π/7).
    assert_eq!(mul(b, sub(add(c(2), x), sq(x))), mul(c(7), x));
}

#[test]
fn closing_a_mirror_pair_removes_its_first_chamber_at_the_braid_length() {
    // Steinberg: ideal numerator [2]^2 or [2]^2[3]; a finite last pair
    // multiplies the plastic numerator by [r] and adds x^r [2][3] to its denominator times [r].
    fn times_bracket(poly: &[i64], k: usize) -> Vec<i64> {
        let mut out = vec![0; poly.len() + k - 1];
        for (i, a) in poly.iter().enumerate() {
            for b in &mut out[i..i + k] {
                *b += a;
            }
        }
        out
    }
    use super::coefficients;
    let two_squared = [1, 2, 1];
    let numerator = times_bracket(&two_squared, 3);
    let denominator = [1, 0, -1, -1];
    let ideal = |x: [i64; 3]| x.map(|v| 2 * v);
    let golden = walk(10, 2, ideal);
    let plastic = walk(10, 1, ideal);
    assert_eq!(golden, coefficients::<11>(&two_squared, &[1, -1, -1]));
    assert_eq!(plastic, coefficients::<11>(&numerator, &denominator));
    assert_eq!(&golden[..3], &plastic[..3]);
    assert_eq!(golden[3] - plastic[3], 1);

    // For r=9, t=2 cos(pi/9) satisfies t³−3t−1=0 (triple angle).
    // It has degree three by the rational-root test, so these keys are exact.
    let nine = walk(10, 1, |[a, b, c]| [c, a + 3 * c, b]);
    for (r, finite) in [(7, shells(10)), (9, nine)] {
        let mut den = times_bracket(&denominator, r);
        den.resize(r + 4, 0);
        for (a, b) in den[r..].iter_mut().zip([1, 2, 2, 1]) {
            *a += b;
        }
        assert_eq!(
            finite,
            coefficients::<11>(&times_bracket(&numerator, r), &den)
        );
        assert_eq!(finite[..r], plastic[..r]);
        assert_eq!(plastic[r] - finite[r], 1);
    }
}

#[test]
fn the_plastic_triangle_is_the_modular_group_and_its_lap_is_goldens_glide() {
    type Mobius = [[i64; 2]; 2];
    fn mul(p: Mobius, q: Mobius) -> Mobius {
        let entry = |i: usize, j: usize| p[i][0] * q[0][j] + p[i][1] * q[1][j];
        [[entry(0, 0), entry(0, 1)], [entry(1, 0), entry(1, 1)]]
    }
    let order = |m: Mobius| {
        let mut power = m;
        (1..=60).find(|_| {
            let identity = power == [[1, 0], [0, 1]] || power == [[-1, 0], [0, -1]];
            power = mul(power, m);
            identity
        })
    };
    let trace_and_det = |m: Mobius| (m[0][0] + m[1][1], m[0][0] * m[1][1] - m[0][1] * m[1][0]);
    // z ↦ −z̄, 1/z̄ and 1 − z̄: a and c commute, bcb = cbc, ab never closes.
    let (a, c, b): (Mobius, Mobius, Mobius) =
        ([[-1, 0], [0, 1]], [[0, 1], [1, 0]], [[-1, 1], [0, 1]]);
    assert_eq!(order(mul(a, c)), Some(2));
    assert_eq!(order(mul(c, b)), Some(3));
    assert_eq!(mul(a, b), [[1, -1], [0, 1]]);
    assert_eq!(order(mul(a, b)), None);
    // The lap x ↦ 1/(x − 1) has law x² − x − 1; twice, x² − 3x + 1.
    let lap = mul(mul(a, c), b);
    assert_eq!(trace_and_det(lap), (1, -1));
    assert_eq!(trace_and_det(mul(lap, lap)), (3, 1));

    // The same lap on the walk's mirrors c = 0, b = 1, a = 2: apply b, then c, then a.
    let ideal = |x: [i64; 3]| x.map(|v| 2 * v);
    let column = |j: usize| {
        let mut point = [[0; 3]; 3];
        point[j][0] = 1;
        let image = [1, 0, 2]
            .into_iter()
            .fold(point, |p, i| reflect(p, i, 1, &ideal));
        image.map(|x| x[0])
    };
    let m = [column(0), column(1), column(2)];
    let trace = m[0][0] + m[1][1] + m[2][2];
    let minors: i64 = [(0, 1), (0, 2), (1, 2)]
        .iter()
        .map(|&(i, j)| m[i][i] * m[j][j] - m[i][j] * m[j][i])
        .sum();
    let det = m[0][0] * (m[1][1] * m[2][2] - m[1][2] * m[2][1])
        - m[0][1] * (m[1][0] * m[2][2] - m[1][2] * m[2][0])
        + m[0][2] * (m[1][0] * m[2][1] - m[1][1] * m[2][0]);
    // x³ − 2x² − 2x + 1 = (x + 1)(x² − 3x + 1).
    assert_eq!((trace, minors, det), (2, -2, -1));
}
