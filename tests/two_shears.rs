//! What two shears about different null lines make, how the tenth reflection
//! pairs the affine rung's one null line with a second, and where a pushed
//! tick rests on either side of that rung.

use core::f64::consts::TAU;
use morph::experimental::cartan::{Cartan, characteristic};
use morph::experimental::rank::Residues;
use morph::experimental::rational_turn::mobius_order;

type Pair = [[i64; 2]; 2];

const ONE: Pair = [[1, 0], [0, 1]];
const MINUS_ONE: Pair = [[-1, 0], [0, -1]];

/// Lehmer's polynomial, the law of the tenth rung, lowest power first.
const LEHMER: [i64; 11] = [1, 1, 0, -1, -1, -1, -1, -1, 0, 1, 1];

fn times(a: Pair, b: Pair) -> Pair {
    core::array::from_fn(|i| core::array::from_fn(|j| a[i][0] * b[0][j] + a[i][1] * b[1][j]))
}

#[test]
fn boost_loop_returns_to_rest_with_the_velocity_triangles_angular_defect() {
    type Matrix = [[i64; 3]; 3];
    let prod = |a: Matrix, b: Matrix| -> Matrix {
        core::array::from_fn(|i| core::array::from_fn(|j| (0..3).map(|k| a[i][k] * b[k][j]).sum()))
    };
    // (cosh,sinh) = (g/d,s/d). Each whole matrix below carries one denominator.
    for ([g, s, d], [h, t, e], [cos, sin, unit]) in [
        ([5, 4, 3], [5, 4, 3], [15, 8, 17]),
        ([5, 4, 3], [13, 12, 5], [4, 3, 5]),
        ([5, 4, 3], [13, -12, 5], [4, -3, 5]),
    ] {
        let bx = [[g, s, 0], [s, g, 0], [0, 0, d]];
        let by = [[h, 0, t], [0, e, 0], [t, 0, h]];
        let m = prod(by, bx);
        let [big_g, x, y] = m.map(|row| row[0]);
        let den = d * e;
        assert_eq!(big_g * big_g - x * x - y * y, den * den);
        let k = big_g + den;
        let back = [
            [big_g * k, -x * k, -y * k],
            [-x * k, den * k + x * x, x * y],
            [-y * k, x * y, den * k + y * y],
        ];
        let turn = prod(back, m);
        let expected = [[unit, 0, 0], [0, cos, -sin], [0, sin, cos]];
        assert_eq!(
            turn.map(|r| r.map(|v| v * unit)),
            expected.map(|r| r.map(|v| v * den * den * k))
        );

        // Opposite acute angles of a hyperbolic right triangle:
        // tan A = tanh a / sinh b, tan B = tanh b / sinh a.
        let angle_a = ((s * e) as f64 / (g * t.abs()) as f64).atan();
        let angle_b = ((t.abs() * d) as f64 / (h * s) as f64).atan();
        let defect = core::f64::consts::FRAC_PI_2 - angle_a - angle_b;
        assert!((defect - (sin.abs() as f64).atan2(cos as f64)).abs() < 1e-12);
    }
    // x=(3+4i)/5: certify c=(x−1)/(x+1)=i/2 by cross multiplication.
    let (re, im, den) = (3, 4, 5);
    assert_eq!((2 * (re - den), 2 * im), (-im, re + den));
    assert_eq!(4 * (den - re), den + re); // u=c²=−1/4=−(1−cos θ)/(1+cos θ)
}

#[test]
fn reversed_boost_reveals_an_address_without_splitting_it() {
    type Mark = (&'static str, i64, [i64; 3]);
    let move_mark = |(id, mass, [x, y, z]): Mark, sign: i64| {
        (id, mass, [2 * x + sign * 3 * z, y, sign * x + 2 * z])
    };
    let observe = |state: &[Mark]| {
        state
            .iter()
            .filter_map(|&(id, mass, [x, y, z])| (z <= x).then_some((id, mass, [x, y])))
            .collect::<Vec<_>>()
    };
    let material = [
        ("A", 1, [0, 0, 0]),
        ("B", 1, [0, 1, 0]),
        ("C", 2, [0, 0, 3]),
    ];
    let boosted = material.map(|p| move_mark(p, 1));
    assert_eq!(boosted.map(|p| move_mark(p, -1)), material);
    let old_read = observe(&material);
    let new_read = observe(&boosted);
    assert_eq!(old_read, [("A", 1, [0, 0]), ("B", 1, [0, 1])]);
    assert_eq!(new_read, [old_read[0], old_read[1], ("C", 2, [9, 0])]);
    // Same retained movie, including labels, weights and reverse trip.
    let other = [material[0], material[1], ("C", 2, [-3, 0, 5])];
    let other_boost = other.map(|p| move_mark(p, 1));
    assert_ne!(other_boost[2], boosted[2]);
    assert_eq!(observe(&other), old_read);
    assert_eq!(observe(&other_boost), new_read);
    assert_eq!(observe(&other_boost.map(|p| move_mark(p, -1))), old_read);

    // A real refinement with the SAME count increase (+1), this time with
    // two declared descendants and no increase in visible or material mass.
    let children = [("C/0", 1, [6, 0, 4]), ("C/1", 1, [12, 0, 8])];
    let split = [boosted[0], boosted[1], children[0], children[1]];
    assert_eq!(observe(&split).len(), new_read.len() + 1);
    assert!(
        children
            .iter()
            .all(|c| c.0.rsplit_once('/').unwrap().0 == boosted[2].0)
    );
    let mass: i64 = children.iter().map(|c| c.1).sum();
    assert_eq!(mass, boosted[2].1);
    for j in 0..3 {
        assert_eq!(
            children.iter().map(|c| c.1 * c.2[j]).sum::<i64>(),
            mass * boosted[2].2[j]
        );
    }
    // The inverse moves both children. Only coarsening the recorded family
    // restores the parent, not boosting backwards or assigning a nearest dot.
    assert_eq!(
        children.map(|p| move_mark(p, -1)),
        [("C/0", 1, [0, 0, 2]), ("C/1", 1, [0, 0, 4])]
    );
}

/// The shear by `b` about zero, then the shear by `a` about infinity.
fn shears(a: i64, b: i64) -> Pair {
    times([[1, a], [0, 1]], [[1, 0], [b, 1]])
}

#[test]
fn two_whole_shears_turn_only_at_products_minus_one_two_and_three() {
    for a in -8..=8 {
        for b in -8..=8 {
            let (p, pair) = (a * b, shears(a, b));
            assert_eq!(pair[0][0] + pair[1][1], 2 + p);
            assert_eq!(pair[0][0] * pair[1][1] - pair[0][1] * pair[1][0], 1);
            let (square, order) = (times(pair, pair), mobius_order(pair));
            match p {
                // Laws Φ6, Φ4 and Φ3: a sixth, a quarter and a third turn of
                // the plane, so a third, a half and a third turn of the line.
                -1 => assert_eq!((times(pair, square), order), (MINUS_ONE, Some(3))),
                -2 => assert_eq!((square, order), (MINUS_ONE, Some(2))),
                -3 => assert_eq!((times(pair, square), order), (ONE, Some(3))),
                // One fixed line again: the pair, or minus the pair, differs
                // from the identity by a part whose square is zero.
                0 | -4 => {
                    let sign = if p == 0 { 1 } else { -1 };
                    let rest = [
                        [pair[0][0] - sign, pair[0][1]],
                        [pair[1][0], pair[1][1] - sign],
                    ];
                    assert_eq!(times(rest, rest), [[0; 2]; 2]);
                    assert_eq!(order, (a == 0 && b == 0).then_some(1));
                }
                // Two real fixed lines and an irrational stretch: the
                // discriminant p(p + 4) is positive and never a square. The
                // first boosts, with discriminant 5, stretch by golden squared.
                _ => {
                    let discriminant = p * (p + 4);
                    assert!(discriminant > 0 && discriminant.isqrt().pow(2) != discriminant);
                    assert_eq!(discriminant == 5, p == 1 || p == -5);
                    assert_eq!(order, None);
                }
            }
        }
    }
}

#[test]
fn exceptional_trace_squares_distinguish_scalar_and_jordan_cases() {
    let quarter = [[0, -1], [1, 0]];
    assert_eq!(mobius_order(quarter), Some(2));
    assert_eq!(times(quarter, quarter), MINUS_ONE);
    assert_eq!(shears(0, 0), ONE);
    assert_eq!(mobius_order(shears(1, 0)), None);
    assert_eq!(mobius_order(shears(0, 1)), None);

    // Both traces ±2 prescribe ab=−4. A scalar squares to identity;
    // a nontrivial Jordan block squares to this shear up to sign and basis.
    let pair = shears(2, -2);
    let basis = [[1, 1], [1, 0]]; // determinant −1
    assert_eq!(mobius_order(pair), None);
    for sign in [-1, 1] {
        let scalar = [[sign, 0], [0, sign]];
        assert_eq!(times(scalar, scalar), ONE);
        let jordan = [[sign, sign], [0, sign]];
        let minus_square = times(MINUS_ONE, times(jordan, jordan));
        assert_eq!(times(pair, basis), times(basis, minus_square));
    }
}

type Complex = [f64; 2];

fn product(a: Complex, b: Complex) -> Complex {
    [a[0] * b[0] - a[1] * b[1], a[0] * b[1] + a[1] * b[0]]
}

fn modulus(z: Complex) -> f64 {
    z[0].hypot(z[1])
}

/// The square root in the closed right half plane.
fn root(z: Complex) -> Complex {
    let r = modulus(z);
    [
        ((r + z[0]) / 2.0).max(0.0).sqrt(),
        ((r - z[0]) / 2.0).max(0.0).sqrt().copysign(z[1]),
    ]
}

/// The eigenvalues of a determinant-one pair with trace `t`, the larger first.
fn eigenvalues(t: Complex) -> [Complex; 2] {
    let square = product(t, t);
    let r = root([square[0] - 4.0, square[1]]);
    let plus = [(t[0] + r[0]) / 2.0, (t[1] + r[1]) / 2.0];
    let minus = [(t[0] - r[0]) / 2.0, (t[1] - r[1]) / 2.0];
    if modulus(plus) >= modulus(minus) {
        [plus, minus]
    } else {
        [minus, plus]
    }
}

/// How far the larger eigenvalue of the two-shear pair with shear product
/// `−t²` is from minus the square of the larger eigenvalue for trace `t`.
fn gap_from_the_square(t: Complex) -> f64 {
    let p = product([-t[0], -t[1]], t);
    let [outer, _] = eigenvalues([2.0 + p[0], p[1]]);
    let [grow, _] = eigenvalues(t);
    let twice = product(grow, grow);
    modulus([outer[0] + twice[0], outer[1] + twice[1]])
}

#[test]
fn a_root_of_unity_shear_product_is_a_unit_spin_trace_screw_applied_twice() {
    // The order of the shear product, then the screw it squares: the middle
    // coefficient of its Salem quartic x⁴ − x³ − b x² − x + 1, its stretch
    // and its turn in degrees.
    let screws = [
        (3.0, 1.0, 1.722_083_8, 130.646),
        (4.0, 2.0, 2.081_019_0, 141.332),
        (6.0, 3.0, 2.369_205_4, 153.591_f64),
    ];
    for (order, b, stretch, turn) in screws {
        for sense in [1.0, -1.0] {
            let p = [(TAU / order).cos(), sense * (TAU / order).sin()];
            let [outer, inner] = eigenvalues([2.0 + p[0], p[1]]);
            assert!((modulus(outer) - stretch).abs() < 1e-7);
            assert!((modulus(outer) * modulus(inner) - 1.0).abs() < 1e-12);
            assert!(gap_from_the_square(root([-p[0], -p[1]])) < 1e-12);

            // The quartic's real root above one is the pair's eigenvalue
            // modulus, and its unit roots turn by minus its argument.
            let quartic = |x: f64| ((x - 1.0) * x - b) * x * x - x + 1.0;
            let (mut low, mut high) = (1.0, 3.0);
            for _ in 0..60 {
                let middle = (low + high) / 2.0;
                if quartic(middle) < 0.0 {
                    low = middle;
                } else {
                    high = middle;
                }
            }
            assert!((modulus(outer) - low).abs() < 1e-12);
            let cosine: f64 = (1.0 - low - 1.0 / low) / 2.0;
            assert!((cosine.acos().to_degrees() - turn).abs() < 1e-3);
            let argument = (-outer[1]).atan2(-outer[0]).abs().to_degrees();
            assert!((argument - turn).abs() < 1e-3);
        }
    }

    // A fifth root of unity gives none of the three stretches.
    let p = [(TAU / 5.0).cos(), (TAU / 5.0).sin()];
    let [outer, _] = eigenvalues([2.0 + p[0], p[1]]);
    assert!(
        screws
            .iter()
            .all(|screw| (modulus(outer) - screw.2).abs() > 0.1)
    );

    // The square is two shears for any trace whose square is not 0 or 4, not
    // only for a unit one.
    for t in [[0.3, 0.4], [1.5, -0.7], [2.5, 0.0], [-0.2, 1.9]] {
        assert!(gap_from_the_square(t) < 1e-12);
    }
}

fn dot(a: &[i64], b: &[i64]) -> i64 {
    a.iter().zip(b).map(|(a, b)| a * b).sum()
}

/// The product of integer polynomials, lowest power first.
fn expand(factors: &[&[i64]]) -> Vec<i64> {
    factors.iter().fold(vec![1], |total, factor| {
        let mut next = vec![0; total.len() + factor.len() - 1];
        for (i, a) in total.iter().enumerate() {
            for (j, b) in factor.iter().enumerate() {
                next[i + j] += a * b;
            }
        }
        next
    })
}

#[test]
fn the_tenth_reflection_pairs_the_null_line_and_opens_the_double_root() {
    // Hub first, then the arms outward, so the ninth rung is the leading
    // block of the tenth and the tenth root is the last node.
    let nine = Cartan::star([1, 2, 5]).unwrap();
    let ten = Cartan::star([1, 2, 6]).unwrap();
    for (short, long) in nine.rows().iter().zip(ten.rows()) {
        assert_eq!(short[..], long[..9]);
    }

    // At rank nine δ pairs to zero with every root, so the form cannot see
    // it, and the tick keeps it.
    let delta = [6, 3, 4, 2, 5, 4, 3, 2, 1];
    assert!(nine.rows().iter().all(|row| dot(row, &delta) == 0));
    let mut kept = delta;
    nine.lap(&mut kept).unwrap();
    assert_eq!(kept, delta);
    let affine = expand(&[&[-1, 1], &[-1, 1], &[1, 1], &[1, 1, 1], &[1, 1, 1, 1, 1]]);
    assert_eq!(nine.coxeter_law().unwrap(), affine);

    // In rank ten the first nine reflections are the rank-nine tick on the
    // old roots and move the tenth root only by old roots.
    let image = |k: usize| {
        let mut w = [0; 10];
        w[k] = 1;
        for node in (0..9).rev() {
            ten.reflect(&mut w, node).unwrap();
        }
        w
    };
    let lifted: Vec<Vec<i64>> = (0..10)
        .map(|i| (0..10).map(|k| image(k)[i]).collect())
        .collect();
    for (new, old) in lifted.iter().zip(nine.coxeter_element().unwrap()) {
        assert_eq!(new[..9], old[..]);
    }
    assert_eq!(lifted[9], [0, 0, 0, 0, 0, 0, 0, 0, 0, 1]);
    assert_eq!(
        characteristic(&lifted).unwrap(),
        expand(&[&[-1, 1], &affine])
    );

    // The tenth reflection and then those nine is the rank-ten tick, and the
    // law becomes Lehmer's.
    let tenth = &ten.rows()[9];
    let tick: Vec<Vec<i64>> = lifted
        .iter()
        .map(|row| row.iter().zip(tenth).map(|(x, a)| x - a * row[9]).collect())
        .collect();
    assert_eq!(tick, ten.coxeter_element().unwrap());
    assert_eq!(characteristic(&tick).unwrap(), LEHMER);

    // δ is still null there, but it pairs to −1 with the tenth root. δ and δ
    // plus that root are two null vectors spanning a Lorentz plane, and the
    // form is no longer degenerate.
    let form = |u: &[i64], v: &[i64]| -> i64 {
        ten.rows()
            .iter()
            .zip(u)
            .map(|(row, x)| x * dot(row, v))
            .sum()
    };
    let null = [6, 3, 4, 2, 5, 4, 3, 2, 1, 0];
    let partner = [6, 3, 4, 2, 5, 4, 3, 2, 1, 1];
    assert_eq!(
        [
            form(&null, &null),
            form(&null, &partner),
            form(&partner, &partner)
        ],
        [0, -1, 0]
    );
    assert_eq!((nine.determinant(), ten.determinant()), (Some(0), Some(-1)));

    // The affine law and its slope vanish at one: a double root. Lehmer's law
    // reads −1 there, and its root has moved just above.
    assert_eq!(affine.iter().sum::<i64>(), 0);
    assert_eq!(affine.iter().zip(0..).map(|(c, k)| c * k).sum::<i64>(), 0);
    assert_eq!(LEHMER.iter().sum::<i64>(), -1);
    let lehmer = |x: f64| {
        LEHMER
            .iter()
            .rev()
            .fold(0.0, |total, &c| total * x + c as f64)
    };
    let (mut low, mut high) = (1.0, 2.0);
    for _ in 0..60 {
        let middle = (low + high) / 2.0;
        if lehmer(middle) < 0.0 {
            low = middle;
        } else {
            high = middle;
        }
    }
    assert!((low - 1.176_280_818_26).abs() < 1e-9);
}

/// One tick of `rung` followed by the constant `push`.
fn pushed(rung: &Cartan, state: &mut [i64], push: &[i64]) {
    rung.lap(state).unwrap();
    for (s, g) in state.iter_mut().zip(push) {
        *s += g;
    }
}

/// What `push` must be so that `center` rests: the center less its tick.
fn push_resting_at(rung: &Cartan, center: &[i64]) -> Vec<i64> {
    let mut moved = center.to_vec();
    rung.lap(&mut moved).unwrap();
    center.iter().zip(moved).map(|(c, m)| c - m).collect()
}

#[test]
fn a_pushed_tick_circles_a_center_below_nine_drifts_at_nine_and_flees_above() {
    // Rank eight. The pushed orbit from zero returns after thirty ticks, and
    // its mean is the one rest point, which solves A c = U g for the upper
    // unitriangular half U of the Cartan matrix A.
    let eight = Cartan::e_series(8).unwrap();
    let push = [1, 0, 0, 0, 0, 0, 0, 0];
    let (mut state, mut total) = ([0; 8], [0; 8]);
    for _ in 0..30 {
        for (t, s) in total.iter_mut().zip(state) {
            *t += s;
        }
        pushed(&eight, &mut state, &push);
    }
    assert_eq!(state, [0; 8]);
    assert!(total.iter().all(|t| t % 30 == 0));
    let center = total.map(|t| t / 30);
    assert_eq!(center, [4, 7, 10, 8, 6, 4, 2, 5]);
    let mut rest = center;
    pushed(&eight, &mut rest, &push);
    assert_eq!(rest, center);
    for (i, row) in eight.rows().iter().enumerate() {
        assert_eq!(
            dot(row, &center),
            push[i] + dot(&row[i + 1..], &push[i + 1..])
        );
    }

    // Rank nine. The reading (v, w) of a state is δᵀU, the one combination of
    // U g the Cartan matrix cannot reach, and the tick keeps it.
    let nine = Cartan::e_series(9).unwrap();
    let delta = [2, 4, 6, 5, 4, 3, 2, 1, 3];
    let w = [3, 4, 3, 0, -2, -3, -3, -2, 0];
    let reading: Vec<i64> = nine.rows().iter().map(|row| dot(row, &w)).collect();
    assert_eq!(reading, [2, 2, 2, -1, -1, -1, -1, -1, -3]);
    for (j, &read) in reading.iter().enumerate() {
        let above: i64 = (0..j).map(|i| delta[i] * nine.rows()[i][j]).sum();
        assert_eq!(read, delta[j] + above);
        let mut root = [0; 9];
        root[j] = 1;
        nine.lap(&mut root).unwrap();
        assert_eq!(dot(&reading, &root), read);
    }

    // A push that reads 2 adds 2 to the state's reading every tick, so no
    // state rests. After 30m ticks the state is m times its place after
    // thirty, moved along δ by 0, 1, 3 and 6 times the reading it had then.
    let push = [1, 0, 0, 0, 0, 0, 0, 0, 0];
    let mut state = [0; 9];
    let mut marks = Vec::new();
    for tick in 1..=120 {
        pushed(&nine, &mut state, &push);
        assert_eq!(dot(&reading, &state), 2 * tick);
        if tick % 30 == 0 {
            marks.push(state);
        }
    }
    let step = dot(&reading, &marks[0]);
    assert_eq!(step, 60);
    for (m, mark) in (1..).zip(&marks) {
        for ((x, first), d) in mark.iter().zip(marks[0]).zip(delta) {
            assert_eq!(x - m * first, m * (m - 1) / 2 * step * d);
        }
    }

    // A push that reads zero rests anywhere on a line along δ. Such pushes
    // are all of the zero readings, because the Cartan matrix holds an E8
    // block of determinant 1 and so has rank eight.
    let center = [1, -2, 0, 3, 1, 0, 2, -1, 4];
    let push = push_resting_at(&nine, &center);
    assert_eq!(dot(&reading, &push), 0);
    for m in -2..=2 {
        let start: Vec<i64> = center.iter().zip(delta).map(|(c, d)| c + m * d).collect();
        let mut rest = start.clone();
        pushed(&nine, &mut rest, &push);
        assert_eq!(rest, start);
    }
    let block = [0, 1, 2, 3, 4, 5, 6, 8];
    for (row, &i) in eight.rows().iter().zip(&block) {
        for (entry, &j) in row.iter().zip(&block) {
            assert_eq!(*entry, nine.rows()[i][j]);
        }
    }
    assert_eq!(eight.determinant(), Some(1));

    // Rank ten. The determinant is −1, so every push has one rest point, but
    // a state one step off it leaves at Lehmer's rate: a hundred more ticks
    // multiply its distance by about eleven million.
    let ten = Cartan::e_series(10).unwrap();
    assert_eq!(ten.determinant(), Some(-1));
    let center = [3, -1, 4, 1, -5, 9, 2, -6, 5, 3];
    let push = push_resting_at(&ten, &center);
    let mut state = center;
    pushed(&ten, &mut state, &push);
    assert_eq!(state, center);
    state[0] += 1;
    let mut distance = [0; 2];
    for far in &mut distance {
        for _ in 0..100 {
            pushed(&ten, &mut state, &push);
        }
        *far = state
            .iter()
            .zip(center)
            .map(|(s, c)| (s - c).abs())
            .max()
            .unwrap();
    }
    assert!(distance[1] > 10_000_000 * distance[0]);
    assert!(distance[1] < 12_000_000 * distance[0]);
}

#[test]
fn marked_hub_detects_the_grown_tip_on_the_twelfth_step() {
    fn returns<const N: usize>(tip_weight: i64) -> [i64; 21] {
        let form = Cartan::e_series(N).unwrap();
        let mut state = [0_i64; N];
        state[2] = 1;
        std::array::from_fn(|_| {
            let at_hub = state[2];
            state = std::array::from_fn(|i| {
                form.rows()[i]
                    .iter()
                    .enumerate()
                    .filter(|&(j, _)| i != j)
                    .map(|(j, &entry)| {
                        let scale = if N == 10 && (i == 8 || j == 8) {
                            tip_weight
                        } else {
                            1
                        };
                        -entry * scale * state[j]
                    })
                    .sum()
            });
            at_hub
        })
    }
    let old = returns::<9>(1);
    assert_eq!(returns::<10>(0), old);
    for w in [1, 2] {
        let new = returns::<10>(w);
        assert_eq!(new[..12], old[..12]);
        assert_eq!(new[12] - old[12], w * w);
    }
}

#[test]
fn a_pushed_tick_is_what_a_held_tip_gives_and_drifts_by_one_law() {
    // Rank ten with its newest mirror left out. In this labelling the chain
    // runs 0 to 8 and node 9 hangs off node 2, so the new tip is node 8, its
    // one neighbour is the old tip 7, and rank nine sits on the other nodes.
    const TIP: usize = 8;
    const ONTO: [usize; 9] = [0, 1, 2, 3, 4, 5, 6, 7, 9];
    let ten = Cartan::e_series(10).unwrap();
    let nine = Cartan::e_series(9).unwrap();
    for (row, &i) in nine.rows().iter().zip(&ONTO) {
        for (entry, &j) in row.iter().zip(&ONTO) {
            assert_eq!(*entry, ten.rows()[i][j]);
        }
        assert_eq!(ten.rows()[i][TIP], -i64::from(i == 7));
    }
    let held_lap = |state: &mut [i64; 10]| {
        for node in (0..10).rev().filter(|&node| node != TIP) {
            ten.reflect(state, node).unwrap();
        }
    };

    // From zero with the tip held at 1, one lap leaves the push g. It solves
    // U g = f, where f marks the tip's one neighbour.
    let mut state = [0; 10];
    state[TIP] = 1;
    held_lap(&mut state);
    let push = ONTO.map(|i| state[i]);
    for (i, row) in nine.rows().iter().enumerate() {
        assert_eq!(
            push[i] + dot(&row[i + 1..], &push[i + 1..]),
            i64::from(i == 7)
        );
    }

    // The held lap is the rank-nine tick with that push: both are affine,
    // they agree at zero by the choice of g, and they agree on every root.
    for (j, &up) in ONTO.iter().enumerate() {
        let mut low = [0; 9];
        low[j] = 1;
        let mut high = [0; 10];
        high[up] = 1;
        high[TIP] = 1;
        held_lap(&mut high);
        pushed(&nine, &mut low, &push);
        assert_eq!(ONTO.map(|i| high[i]), low);
        assert_eq!(high[TIP], 1);
    }

    // One law gives the drift of both pushes: the second difference over
    // periods of thirty ticks is thirty times the push's reading δᵀU g,
    // along the null root δ.
    let delta = [2, 4, 6, 5, 4, 3, 2, 1, 3];
    assert!(nine.rows().iter().all(|row| dot(row, &delta) == 0));
    let reading: Vec<i64> = (0..9)
        .map(|j| delta[j] + (0..j).map(|i| delta[i] * nine.rows()[i][j]).sum::<i64>())
        .collect();
    let root_zero = [1, 0, 0, 0, 0, 0, 0, 0, 0];
    for (push, read) in [(push, 1), (root_zero, 2)] {
        assert_eq!(dot(&reading, &push), read);
        // Start off zero, since the law holds from any start.
        let mut state = [3, -1, 4, 1, -5, 9, 2, -6, 5];
        let mut marks = vec![state];
        for _ in 0..3 {
            for _ in 0..30 {
                pushed(&nine, &mut state, &push);
            }
            marks.push(state);
        }
        for three in marks.windows(3) {
            for (i, d) in delta.iter().enumerate() {
                assert_eq!(three[2][i] - 2 * three[1][i] + three[0][i], 30 * read * d);
            }
        }
    }
}

#[test]
fn a_pushed_tick_reveals_its_modular_center_when_the_tip_is_released() {
    // Rank, modulus, centers per attainable hold, distinct hub readings.
    for (n, m, centers, hubs) in [
        (9, 6, 6, 1),
        (10, 6, 1, 1),
        (13, 8, 4, 2),
        (20, 11, 11, 11),
        (13, 23, 1, 1),
        (20, 23, 1, 1),
        (32, 23, 23, 23),
    ] {
        let upper = Cartan::e_series(n + 1).unwrap();
        let tip = n - 1;
        let mut state = vec![0_i64; n + 1];
        for k in 0..m {
            let mut at_hub = 0_u32;
            let mut released = 0_u32;
            for t in 0..m {
                // Enumerate from the ninth rung, not by dividing by 9−n.
                state[..4].copy_from_slice(&[2 * t, 4 * t, 6 * t, 5 * t]);
                for i in 4..tip {
                    state[i] = 2 * state[i - 1] - state[i - 2];
                }
                state[tip] = k;
                state[n] = 3 * t;
                // Only this mirror ever writes its coordinate.
                let rests = (0..=n).rev().filter(|&i| i != tip).all(|i| {
                    let before = state[i];
                    upper.reflect(&mut state, i).unwrap();
                    (state[i] - before) % m == 0
                });
                assert_eq!(rests, ((9 - n as i64) * t - k) % m == 0);
                if rests {
                    at_hub |= 1 << state[2].rem_euclid(m);
                    upper.lap(&mut state).unwrap();
                    let read = state[tip].rem_euclid(m);
                    assert_eq!(read, t);
                    released |= 1 << read;
                }
            }
            let attainable = k % centers == 0;
            let distinct = i64::from(released.count_ones());
            assert_eq!(distinct, if attainable { centers } else { 0 });
            assert_eq!(at_hub.count_ones(), if attainable { hubs } else { 0 });
            // Predict both sets without visiting any state, then compare to the mirrors.
            let fits = Residues::all(m).unwrap().observe(9 - n as i64, k);
            let mask = |set: Option<Residues>| {
                set.into_iter()
                    .flat_map(Residues::values)
                    .fold(0_u32, |bits, x| bits | 1 << x)
            };
            assert_eq!(mask(fits), released);
            assert_eq!(mask(fits.map(|s| s.affine(6, 0))), at_hub);
            if (n, m, k) == (13, 8, 4) {
                assert_eq!((at_hub, released), (0b0100_0100, 0b1010_1010));
                let after_hub = fits.unwrap().observe(6, 2).unwrap();
                assert!(after_hub.values().eq([3, 7]));
                assert_eq!(after_hub.affine(2, 0).unique(), Some(6));
                // The hub buys exactly what the simpler half / quarter / eighth
                // schedule would have bought by exporting 4t, then 2t, then t.
                let half = Residues::all(8).unwrap().observe(4, 4).unwrap();
                assert_eq!(half, fits.unwrap());
                assert_eq!(half.observe(2, 6), Some(after_hub));
                assert_eq!(
                    after_hub.observe(1, 3).unwrap().affine(3, 0).unique(),
                    Some(1)
                );
            }
        }
    }
}

#[test]
fn a_pushed_tick_needs_the_last_sample_to_certify_rest() {
    // Hold the outside tip at four modulo eight. Each perturbation below
    // agrees with the center on twelve samples, then gives a different word.
    let upper = Cartan::e_series(14).unwrap();
    let lower = Cartan::e_series(13).unwrap();
    let push = [4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 0];
    for shift in 0..8 {
        let mut clock = [2, 4 + shift, 6, 5, 4, 3, 2, 1, 0, -1, -2, -3, 3 + shift];
        let mut probe = [0; 14];
        probe[..12].copy_from_slice(&clock[..12]);
        probe[12] = 4;
        probe[13] = clock[12];
        for lap in 0..13 {
            upper.reflect(&mut probe, 12).unwrap();
            let read = probe[12].rem_euclid(8);
            upper.reflect(&mut probe, 12).unwrap();
            assert_eq!(probe[12], 4);
            assert_eq!(&probe[..12], &clock[..12]);
            assert_eq!(probe[13], clock[12]);
            if lap == 12 {
                assert_eq!(read, (1 - shift).rem_euclid(8));
            } else {
                assert_eq!(read, 1);
                pushed(&lower, &mut clock, &push);
                for node in (0..14).rev().filter(|&i| i != 12) {
                    upper.reflect(&mut probe, node).unwrap();
                }
            }
        }
    }
}

#[test]
fn two_lower_states_recover_the_held_tip_without_a_center() {
    for n in 4..=12 {
        let lower = Cartan::e_series(n).unwrap();
        let upper = Cartan::e_series(n + 1).unwrap();
        let tip = n - 1; // Insert the new chain tip before the branch label.
        let project = |v: &[i64]| [&v[..tip], &v[tip + 1..]].concat();
        let f = project(&upper.rows()[tip]);
        let neighbour = f.iter().position(|&entry| entry == -1).unwrap();
        let mut zero_successor = None;
        for k in -3..=3 {
            for start in 0..3 {
                let mut high: Vec<_> = (0..n)
                    .map(|i| match start {
                        0 => 0,
                        1 => i64::from(i == neighbour),
                        _ => i as i64 % 5 - 2,
                    })
                    .collect();
                high.insert(tip, k);
                for t in 0..4 {
                    let before = high.clone();
                    for j in (0..=n).rev().filter(|&j| j != tip) {
                        upper.reflect(&mut high, j).unwrap();
                    }
                    let low = project(&before);
                    let next = project(&high);
                    let mut predicted = low.clone();
                    lower.lap(&mut predicted).unwrap();
                    let g: Vec<_> = next.iter().zip(predicted).map(|(v, w)| v - w).collect();
                    let ug = |i: usize| g[i] + dot(&lower.rows()[i][i + 1..], &g[i + 1..]);
                    let recovered = ug(neighbour);
                    assert!((0..n).all(|i| ug(i) == -f[i] * recovered));
                    if start == 0 && t == 0 {
                        assert!(low.iter().all(|&x| x == 0));
                        match k {
                            0 => zero_successor = Some(next),
                            1 => assert_ne!(zero_successor.as_ref().unwrap(), &next),
                            _ => {}
                        }
                    }
                    let mut reconstructed = low;
                    reconstructed.insert(tip, recovered);
                    assert_eq!(reconstructed, before);
                }
            }
        }
    }
}

// Join the long tips of the marked stars to a single mirror, numbered last.
fn shared_tip<const N: usize>(
    ranks: [usize; N],
    modulus: i64,
    hold: i64,
) -> impl FnMut([i64; N]) -> (i64, [i64; N]) {
    let joint = ranks.iter().sum::<usize>();
    let mut rows = vec![vec![0; joint + 1]; joint + 1];
    rows[joint][joint] = 2;
    let mut start = 0;
    let tips = ranks.map(|n| {
        let star = Cartan::star([1, 2, n - 4]).unwrap();
        let end = start + n;
        for (row, local) in rows[start..end].iter_mut().zip(star.rows()) {
            row[start..end].copy_from_slice(local);
        }
        rows[end - 1][joint] = -1;
        rows[joint][end - 1] = -1;
        start = end;
        end - 1
    });
    let graph = Cartan::new(rows).unwrap();
    let mut state = vec![hold; joint + 1];
    move |centers| {
        let mut start = 0;
        for (tip, t) in tips.into_iter().zip(centers) {
            let star = &mut state[start..=tip];
            star[..4].copy_from_slice(&[6 * t, 3 * t, 4 * t, 2 * t]);
            for (i, x) in star[4..].iter_mut().enumerate() {
                *x = (5 - i as i64) * t;
            }
            start = tip + 1;
        }
        for i in (0..joint).rev() {
            let before = state[i];
            graph.reflect(&mut state, i).unwrap();
            assert_eq!((state[i] - before) % modulus, 0);
        }
        graph.reflect(&mut state, joint).unwrap();
        let read = state[joint].rem_euclid(modulus);
        graph.reflect(&mut state, joint).unwrap();
        assert_eq!(state[joint], hold);
        (read, tips.map(|i| state[i].rem_euclid(modulus)))
    }
}

#[test]
fn one_shared_tip_separates_three_centers_until_rank_nine_joins() {
    let mut three = shared_tip([13, 20, 32], 1012, 0);
    let mut four = shared_tip([13, 20, 32, 9], 1012, 0);
    for i in 0..4 {
        for j in 0..11 {
            for k in 0..23 {
                let [a, b, c] = [253 * i, 92 * j, 44 * k];
                let (s, _) = three([a, b, c]);
                // Invert each step modulo its own order.
                assert_eq!([s % 4, 3 * s % 11, 11 * s % 23], [i, j, k]);
                let (silent, [_, _, _, ninth]) = four([a, b, c, -s]);
                assert_eq!(silent, 0);
                assert_eq!((silent - ninth).rem_euclid(1012), s);
            }
        }
    }
    let mut pair = shared_tip([13, 13], 8, 4);
    assert_eq!(pair([1, 3]), (0, [5, 7]));
    assert_eq!(pair([3, 1]), (0, [7, 5]));
}

#[test]
fn a_difference_repairs_the_shared_tip_where_no_single_tip_can() {
    let mut read = shared_tip([15, 19, 24], 30, 0);
    let mut counts = [0; 30];
    let mut hidden_from = [false; 3];
    for u in (0..30).step_by(5) {
        for v in (0..30).step_by(3) {
            for w in (0..30).step_by(2) {
                let (s, tips) = read([u, v, w]);
                counts[s as usize] += 1;
                assert_eq!((3 * u + 5 * v) % 30, 15 * s % 30);
                if s == 0 && [u, v, w] != [0; 3] {
                    for i in 0..3 {
                        hidden_from[i] |= tips[i] == 0;
                    }
                }
                let q = tips[2] - tips[0];
                let a = (-5 * (2 * s + q)).rem_euclid(30);
                let c = (a + q).rem_euclid(30);
                assert_eq!([a, (s - a - c).rem_euclid(30), c], [u, v, w]);
            }
        }
    }
    assert_eq!(counts, [30; 30]);
    assert_eq!(hidden_from, [true; 3]);
}
