//! Up or down the ladder: rung n is a principal block of rung n + 1, the new
//! node's part perpendicular to rung n has squared length (8 − n)/(9 − n), and
//! one tick of rung n + 1 moves a rung-n state off rung n by its tip coordinate.
use super::{DUAL, NULL_ROOT, Poly, cartan, characteristic, coxeter, coxeter_element, det, mul};

/// Rung n's node `i` inside rung n + 1: the chain keeps its indices, the branch
/// moves from n − 1 to n, and the new long-arm tip takes index n − 1.
fn embed(n: usize, i: usize) -> usize {
    if i == n - 1 { n } else { i }
}

/// `m` without row `r` and column `c`.
fn minor(m: &[Poly], r: usize, c: usize) -> Vec<Poly> {
    m.iter()
        .enumerate()
        .filter(|&(i, _)| i != r)
        .map(|(_, row)| {
            row.iter()
                .enumerate()
                .filter(|&(j, _)| j != c)
                .map(|(_, &x)| x)
                .collect()
        })
        .collect()
}

/// `uᵀ A v`.
fn gram(a: &[Poly], u: &[i128], v: &[i128]) -> i128 {
    a.iter()
        .zip(u)
        .map(|(row, &x)| x * row.iter().zip(v).map(|(y, z)| y * z).sum::<i128>())
        .sum()
}

/// `det(A) · A⁻¹ eₜ` by cofactors.
fn adjugate_column(a: &[Poly], t: usize) -> Poly {
    (0..a.len())
        .map(|i| {
            let sign = if (i + t).is_multiple_of(2) { 1 } else { -1 };
            sign * det(minor(a, t, i))
        })
        .collect()
}

/// The perpendicular `W = det(Aₙ)·(α_new − u)` on rung n + 1's simple roots,
/// where `u` in rung n has the new root's pairings with rung n.
fn perpendicular(n: usize) -> Poly {
    let small = cartan(n);
    let column = adjugate_column(&small, n - 2);
    let mut w = vec![0; n + 1];
    w[n - 1] = det(small);
    for (i, c) in column.into_iter().enumerate() {
        w[embed(n, i)] += c;
    }
    w
}

#[test]
fn each_rung_adds_one_direction_whose_square_changes_kind_at_unity() {
    for n in 4..=13 {
        let (small, big) = (cartan(n), cartan(n + 1));
        for i in 0..n {
            for j in 0..n {
                assert_eq!(big[embed(n, i)][embed(n, j)], small[i][j], "E_{n}");
            }
        }
        let (d, up) = (det(small.clone()), det(big.clone()));
        assert_eq!((d, up), (9 - n as i128, 8 - n as i128));
        // E_(n+1) = x·E_n − R.
        let mut step = coxeter(n + 1);
        for (i, c) in coxeter(n).into_iter().enumerate() {
            step[i + 1] -= c;
        }
        let mut minus_r = vec![0; n + 2];
        for (i, r) in DUAL.into_iter().enumerate() {
            minus_r[i] = -r;
        }
        assert_eq!(step, minus_r, "E_{n}");
        if n == 9 {
            // Rung nine is degenerate: no perpendicular complement.
            continue;
        }
        // The Schur complement 2 − (Aₙ⁻¹)ₜₜ, from an independent minor.
        let tip = n - 2;
        assert_eq!(2 * d - det(minor(&small, tip, tip)), up, "E_{n}");
        // W pairs to zero with every rung-n root and has square d²·up/d.
        let w = perpendicular(n);
        for j in 0..n {
            let e = (0..=n)
                .map(|k| i128::from(k == embed(n, j)))
                .collect::<Poly>();
            assert_eq!(gram(&big, &w, &e), 0, "E_{n}");
        }
        assert_eq!(gram(&big, &w, &w), d * up, "E_{n}");
        // Squared length (8 − n)/(9 − n): positive, then zero at the unity
        // lock, then (past the undefined step 9 → 10) positive again.
        assert_eq!(up.signum() * d.signum(), if n == 8 { 0 } else { 1 });
    }
    // At 8 → 9 the perpendicular is the affine E₈ null root itself.
    let delta: Poly = [&NULL_ROOT[..8], &NULL_ROOT[9..]].concat();
    assert_eq!(perpendicular(8), delta);
}

#[test]
fn one_tick_up_leaks_a_rung_state_by_its_tip_coordinate() {
    for n in 4..=13 {
        let c = coxeter_element(&cartan(n + 1));
        for j in 0..n {
            assert_eq!(c[n - 1][embed(n, j)], i128::from(j == n - 2), "E_{n}");
        }
    }
    // At 9 → 10 adding the old radical changes the tip reading but not the square.
    let big = cartan(10);
    let lap = coxeter_element(&big);
    for m in [-5, 0, 7] {
        let mut lifted = NULL_ROOT.map(|x| m * x);
        lifted[0] += 1;
        assert_eq!(lifted[8], 0);
        assert_eq!(gram(&big, &lifted, &lifted), 2);
        let next = super::apply(&lap, &lifted);
        assert_eq!(next[8], m);
    }
    // On a definite rung, sup ℓ(v)²/(v, v) = (Aₙ⁻¹)ₜₜ = (10 − n)/(9 − n),
    // attained at the tip weight; the leaked part ℓ(v)·w has squared length
    // ℓ(v)²·(8 − n)/(9 − n).
    for (n, sup, leaked) in [(7, (3, 2), (3, 4)), (8, (2, 1), (0, 1))] {
        let small = cartan(n);
        let (d, up) = (det(small.clone()), det(cartan(n + 1)));
        let weight = adjugate_column(&small, n - 2);
        let (top, norm) = (weight[n - 2], gram(&small, &weight, &weight));
        assert_eq!(top * top * sup.1, norm * sup.0, "E_{n}");
        assert_eq!(top * top * up * leaked.1, norm * d * leaked.0, "E_{n}");
    }
    // On the Lorentzian rung ten the tip weight u is null and no bound holds:
    // with z = δ + α₈ null and ℓ(z) = 1, v = t²z + u has (v, v) = 2t² and
    // ℓ(v) = t², so the leaked square 2t⁴ outgrows (v, v).
    let (small, c) = (cartan(10), coxeter_element(&cartan(11)));
    let u: Poly = adjugate_column(&small, 8).iter().map(|x| -x).collect();
    assert_eq!((det(small.clone()), gram(&small, &u, &u)), (-1, 0));
    let mut z = NULL_ROOT.to_vec();
    z[8] += 1;
    assert_eq!((gram(&small, &z, &z), z[8]), (0, 1));
    for t in 1..=4_i128 {
        let v: Poly = z.iter().zip(&u).map(|(z, u)| t * t * z + u).collect();
        assert_eq!(gram(&small, &v, &v), 2 * t * t);
        let lifted: Poly = (0..11)
            .map(|k| match k {
                9 => 0,
                10 => v[9],
                _ => v[k],
            })
            .collect();
        let leak: i128 = c[9].iter().zip(&lifted).map(|(a, b)| a * b).sum();
        assert_eq!(leak, t * t);
    }
}

#[test]
fn one_end_reflection_recovers_the_lower_tick() {
    for n in [8, 9, 10] {
        let (small, big) = (cartan(n), cartan(n + 1));
        let (lower, upper) = (coxeter_element(&small), coxeter_element(&big));
        let beta: Poly = (0..=n).map(|i| i128::from(i < n)).collect();
        assert_eq!(gram(&big, &beta, &beta), 2);
        for j in 0..n {
            let seed: Poly = (0..n).map(|i| i128::from(i == j)).collect();
            let lifted: Poly = (0..=n).map(|i| i128::from(i == embed(n, j))).collect();
            let mut received = super::apply(&upper, &lifted);
            let expected = super::apply(&lower, &seed);
            let h = received[n - 1];
            assert_eq!(h, seed[n - 2]);
            assert_eq!(gram(&big, &received, &beta), h);
            assert_eq!(gram(&big, &received, &received), gram(&small, &seed, &seed));
            // Simply deleting the raw tip gets the wrong old-chain coordinates
            // when the tip fired; a quiet old tip needs no correction.
            assert_eq!((0..n).any(|i| received[embed(n, i)] != expected[i]), h != 0);
            for (x, b) in received.iter_mut().zip(&beta) {
                *x -= h * b;
            }
            assert_eq!(received[n - 1], 0);
            let mut back: Poly = (0..n).map(|i| received[embed(n, i)]).collect();
            assert_eq!(back, expected);
            // Invert the lower tick by applying its simple reflections in reverse order.
            for (i, row) in small.iter().enumerate() {
                let pairing: i128 = row.iter().zip(&back).map(|(a, b)| a * b).sum();
                back[i] -= pairing;
            }
            assert_eq!(back, seed);
        }
    }
}

/// One lap of rung n + 1 with the new tip's mirror switched off: the other
/// reflections act branch first, as in `coxeter_element`, and node n − 1
/// keeps whatever value it holds.
fn frozen_lap(big: &[Poly], x: &mut [i128]) {
    let frozen = big.len() - 2;
    for i in (0..big.len()).rev().filter(|&i| i != frozen) {
        let pairing: i128 = big[i].iter().zip(x.iter()).map(|(a, b)| a * b).sum();
        x[i] -= pairing;
    }
}

/// Rung n's state `v` with `k` held in the frozen node, in rung n + 1's coordinates.
fn lift(v: &[i128], k: i128) -> Poly {
    let n = v.len();
    let mut x = vec![0; n + 1];
    for (i, &c) in v.iter().enumerate() {
        x[embed(n, i)] = c;
    }
    x[n - 1] = k;
    x
}

/// Run the switched-off lap from `v` with `k` frozen and return rung n's part.
fn frozen_run(big: &[Poly], v: &[i128], k: i128) -> Poly {
    let n = v.len();
    let mut x = lift(v, k);
    frozen_lap(big, &mut x);
    assert_eq!(
        x[n - 1],
        k,
        "E_{n}: the switched-off mirror's node keeps its value"
    );
    (0..n).map(|i| x[embed(n, i)]).collect()
}

#[test]
fn a_frozen_tip_runs_the_lower_lap_around_its_framing_weight() {
    for n in 3..=13 {
        let (small, big) = (cartan(n), cartan(n + 1));
        let lap = coxeter_element(&small);
        let drive = frozen_run(&big, &vec![0; n], 1);
        for j in 0..n {
            let seed: Poly = (0..n).map(|i| i128::from(i == j)).collect();
            for k in [-2, 0, 3] {
                let expected: Poly = super::apply(&lap, &seed)
                    .iter()
                    .zip(&drive)
                    .map(|(c, b)| c + k * b)
                    .collect();
                assert_eq!(frozen_run(&big, &seed, k), expected, "E_{n}");
            }
        }
        // The frozen node frames its rung-n neighbours: the old tip, and at
        // n = 3, where the frozen node is rung four's hub, the branch as well.
        let framing: Poly = (0..n).map(|i| -big[n - 1][embed(n, i)]).collect();
        let expected_framing: Poly = (0..n)
            .map(|i| i128::from(i == n - 2 || (n == 3 && i == n - 1)))
            .collect();
        assert_eq!(framing, expected_framing, "E_{n}");
        let d = det(small.clone());
        if n == 9 {
            // No center: the framing pairs to one with the null root, and the
            // drive from zero grows quadratically along it, 30δ per period squared.
            let delta: Poly = (0..n).map(|i| NULL_ROOT[embed(n, i)]).collect();
            assert_eq!(super::apply(&small, &delta), vec![0; n]);
            assert_eq!(super::dot(&delta, &framing), 1);
            // Lift the same nine mirrors to the rank-ten Lorentz lattice.
            // Check N=(C^30-I) on a basis, not just on one driven orbit.
            let displacement = |v: &[i128]| {
                let mut moved = v.to_vec();
                for _ in 0..30 {
                    frozen_lap(&big, &mut moved);
                }
                moved.iter().zip(v).map(|(a, b)| a - b).collect::<Poly>()
            };
            for j in 0..10 {
                let e: Poly = (0..10).map(|i| i128::from(i == j)).collect();
                let second = displacement(&displacement(&e));
                assert_eq!(second, NULL_ROOT.map(|d| 30 * e[8] * d));
                assert_eq!(displacement(&second), [0; 10]);
            }
            continue;
        }
        // det(Aₙ)·Aₙ⁻¹f, the framing weight scaled to integers: with the value
        // det(Aₙ) frozen, every remaining mirror fixes it, so the switched-off
        // lap is rung n's lap translated to the center k·Aₙ⁻¹f.
        let columns: Vec<Poly> = (0..n).map(|t| adjugate_column(&small, t)).collect();
        let center: Poly = (0..n)
            .map(|i| (0..n).map(|t| framing[t] * columns[t][i]).sum())
            .collect();
        let framed = lift(&center, d);
        for i in (0..=n).filter(|&i| i != n - 1) {
            let pairing: i128 = big[i].iter().zip(&framed).map(|(a, b)| a * b).sum();
            assert_eq!(pairing, 0, "E_{n}: mirror {i} moves the center");
        }
        assert_eq!(frozen_run(&big, &center, d), center, "E_{n}");
        // The smallest frozen value with a lattice-point center is |9 − n|, the
        // order of the discriminant group: every value at E₈ and E₁₀.
        let order = (1..=d.abs())
            .find(|k| center.iter().all(|c| (k * c) % d == 0))
            .unwrap();
        assert_eq!(order, (9 - n as i128).abs(), "E_{n}");
    }
}

#[test]
fn a_frozen_hub_splits_a_five_tick_clock_into_a_two_and_a_three() {
    let (small, big) = (cartan(3), cartan(4));
    // A₄ ticks with law Φ₅; with its hub frozen, A₂ (nodes 0, 1) and A₁ (node 2)
    // tick independently with laws Φ₃ and Φ₂.
    assert_eq!(characteristic(&coxeter_element(&big)), vec![1, 1, 1, 1, 1]);
    assert_eq!(
        characteristic(&coxeter_element(&small)),
        mul(&[1, 1], &[1, 1, 1])
    );
    for j in 0..3 {
        let seed: Poly = (0..3).map(|i| i128::from(i == j)).collect();
        let next = frozen_run(&big, &seed, 0);
        let (mut piece, mut other) = if j < 2 { (0..2, 2..3) } else { (2..3, 0..2) };
        assert!(
            other.all(|i| next[i] == 0),
            "node {j} leaks into the other piece"
        );
        assert!(piece.any(|i| next[i] != 0));
    }
    // The frozen hub's charge splits by piece: the A₁ part of the center is a
    // lattice point exactly for even values, the A₂ part for multiples of three.
    let d = det(small.clone());
    assert_eq!(d, 6);
    let center: Poly = (0..3)
        .map(|i| adjugate_column(&small, 1)[i] + adjugate_column(&small, 2)[i])
        .collect();
    for k in 1..=12_i128 {
        let whole = |mut range: std::ops::Range<usize>| range.all(|i| (k * center[i]) % d == 0);
        assert_eq!(whole(0..2), k % 3 == 0, "k = {k}");
        assert_eq!(whole(2..3), k % 2 == 0, "k = {k}");
    }
}

#[test]
fn a_history_steps_up_from_eight_to_nine_and_back_keeping_its_square() {
    let (small, big) = (cartan(8), cartan(9));
    let (down, up) = (coxeter_element(&small), coxeter_element(&big));
    let (tip, new) = (6, 7);
    let mut v: Poly = (0..8).map(|i| i128::from(i == 0)).collect();
    for _ in 0..3 {
        v = super::apply(&down, &v);
    }
    let mut x = vec![0; 9];
    for (i, &c) in v.iter().enumerate() {
        x[embed(8, i)] = c;
    }
    // Each rung-9 tick sets the new coordinate to the old tip reading minus
    // itself; the first nonzero value is the step-up alarm.
    let mut readings = Vec::new();
    while readings.len() < 30 {
        let next = super::apply(&up, &x);
        assert_eq!(next[new], x[tip] - x[new]);
        assert_eq!(gram(&big, &next, &next), gram(&big, &x, &x));
        x = next;
        readings.push(x[new]);
        if x[new] == 0 && readings.iter().any(|&r| r != 0) {
            break;
        }
    }
    assert_eq!(readings, [0, 0, 0, 1, 0]);
    // Back down where the new coordinate is zero: deleting it keeps the
    // square, but not the state that five rung-8 ticks give.
    let back: Poly = (0..8).map(|i| x[embed(8, i)]).collect();
    let mut stay = v;
    for _ in 0..5 {
        stay = super::apply(&down, &stay);
    }
    assert_eq!(gram(&small, &back, &back), 2);
    assert_eq!(gram(&small, &stay, &stay), 2);
    assert_ne!(back, stay);
}

/// Rank-ten launches and the tick at which each first re-enters rank nine.
const LAUNCHES: [(usize, [i128; 10]); 4] = [
    (1, [1, 0, 0, 0, 0, 0, 0, 0, 0, 0]),
    (2, [0, 0, 0, 0, 0, 0, 1, 1, 0, 0]),
    (5, [0, 0, 0, 0, 0, 1, 0, 1, 0, 0]),
    (12, [-1, 0, 1, 0, -1, 0, -1, -2, 0, 2]),
];

#[test]
fn rung_detector_rank_nine_first_reentry() {
    let big = cartan(10);
    let tick = coxeter_element(&big);
    for (k, seed) in LAUNCHES {
        let square = gram(&big, &seed, &seed);
        assert!(square > 0);
        let mut state = seed.to_vec();
        for t in 0..=k {
            assert_eq!(gram(&big, &state, &state), square);
            assert_eq!(gram(&big, &NULL_ROOT, &state), -state[8]);
            assert_eq!(state[8] == 0, t == 0 || t == k, "gate at {t} of {k}");
            if t != k {
                state = super::apply(&tick, &state);
            }
        }
        assert_ne!(state, seed);
    }
    let mut state = NULL_ROOT.to_vec();
    for _ in 1..=12 {
        state = super::apply(&tick, &state);
        assert_eq!(gram(&big, &state, &state), 0);
        assert_eq!(gram(&big, &NULL_ROOT, &state), -state[8]);
        assert_ne!(state[8], 0);
    }
}

/// `C⁻¹`: the reflections of [`coxeter_element`] in the opposite order.
fn inverse_tick(a: &[Poly]) -> Vec<Poly> {
    let n = a.len();
    let mut inverse = vec![vec![0; n]; n];
    for k in 0..n {
        let mut w: Poly = (0..n).map(|i| i128::from(i == k)).collect();
        for i in 0..n {
            w[i] -= super::dot(&a[i], &w);
        }
        for (row, value) in inverse.iter_mut().zip(w) {
            row[k] = value;
        }
    }
    inverse
}

fn advance(step: &[Poly], x: &[i128; 10]) -> [i128; 10] {
    std::array::from_fn(|i| super::dot(&step[i], x))
}

#[test]
fn the_old_cusp_dates_a_salem_tick_but_not_its_orbit() {
    let big = cartan(10);
    let tick = coxeter_element(&big);
    let back = inverse_tick(&big);
    let orbit = |step: &[Poly], n| (0..n).fold(NULL_ROOT, |x, _| advance(step, &x));
    let mut origin = NULL_ROOT;
    origin[8] = 1;
    let mut fixed = NULL_ROOT;
    frozen_lap(&big, &mut fixed);
    assert_eq!(fixed, NULL_ROOT);

    // Normalize both points to tip one. The difference has Cartan square
    // equal to the flat E8 distance squared. Clear denominators first.
    let distance = |x: &[i128; 10], y: &[i128; 10]| {
        let d: [i128; 10] = std::array::from_fn(|i| x[i] * y[8] - y[i] * x[8]);
        (gram(&big, &d, &d) as f64).sqrt() / (x[8] * y[8]) as f64
    };
    let outer = orbit(&tick, 200);
    let inner = orbit(&back, 200);
    let lambda = 1.176_280_818_259_917_f64;
    assert!((distance(&origin, &outer).powi(2) - 2.0 * lambda).abs() < 1e-10);
    assert!((distance(&origin, &inner).powi(2) - 2.0 / lambda).abs() < 1e-10);
    let ratio = |x: &[i128; 10]| distance(x, &outer) / distance(x, &inner);

    let mut v = orbit(&back, 12);
    for t in -12..=12 {
        assert_eq!(gram(&big, &v, &v), 0);
        assert_eq!(v == origin, t == -1);
        if t == 0 {
            assert_eq!(v, NULL_ROOT);
        } else {
            assert!((ratio(&v) * lambda.powi(t) - 1.0).abs() < 1e-10);
        }
        let next = advance(&tick, &v);
        // Swap coefficients of δ and m, even at zero and infinity.
        v[8] = v[7] - v[8];
        frozen_lap(&big, &mut v);
        assert_eq!(v, next);
    }

    let image = advance(&tick, &NULL_ROOT);
    let other = std::array::from_fn(|i| 2 * (image[i] + origin[i]) - NULL_ROOT[i]);
    assert_eq!(gram(&big, &other, &other), 0);
    assert!(other[8] > 0);
    assert!((ratio(&other) - 1.0).abs() < 1e-10);
}

// A positive tip on the first block stays positive: every block adds
// a time-like vector pointing to the same side of δ⊥.
fn tail_reference(big: &[Poly], step: &[Poly]) -> Poly {
    const BLOCK: usize = 32;
    let mut reference = NULL_ROOT.to_vec();
    for _ in 0..BLOCK {
        reference = super::apply(step, &reference);
    }
    for (x, d) in reference.iter_mut().zip(NULL_ROOT) {
        *x -= d;
    }
    let mut next = reference.clone();
    for _ in 0..BLOCK {
        assert!(next[8] > 0);
        next = super::apply(step, &next);
    }
    for (x, r) in next.iter_mut().zip(&reference) {
        *x -= r;
    }
    assert!(gram(big, &next, &next) < 0 && next[8] > 0);
    reference
}

#[cfg(test)]
fn dominance_bounds<'a>(
    big: &'a [Poly],
    tick: &[Poly],
    back: &[Poly],
) -> impl Fn(&[i128]) -> (i32, i32) + 'a {
    let real = |m: &[Poly], x: &[f64]| -> Vec<f64> {
        m.iter()
            .map(|row| row.iter().zip(x).map(|(&a, &b)| a as f64 * b).sum())
            .collect()
    };
    let form = move |u: &[f64], v: &[f64]| -> f64 {
        let image = real(big, v);
        u.iter().zip(image).map(|(x, y)| x * y).sum()
    };
    // Power iteration: the unit-circle modes fall behind by λ per tick.
    let line = |m: &[Poly]| {
        let mut x = vec![1.0; 10];
        for _ in 0..600 {
            x = real(m, &x);
            let size = x.iter().map(|t| t * t).sum::<f64>().sqrt();
            x.iter_mut().for_each(|t| *t /= size);
        }
        x
    };
    let (up, down) = (line(tick), line(back));
    let stretch = real(tick, &up)[0] / up[0];
    assert!((stretch - 1.176_280_818_259_917).abs() < 1e-12);
    let pair = form(&up, &down);
    let null: Vec<f64> = NULL_ROOT.iter().map(|&x| x as f64).collect();
    // Estimate when the expanding term outweighs the bounded rest.
    // The integer cone certificate below does not depend on these estimates.
    move |v: &[i128]| {
        // The positive definite rest after removing the Salem plane.
        let rest = |x: &[f64]| form(x, x) - 2.0 * form(x, &up) * form(x, &down) / pair;
        let v: Vec<f64> = v.iter().map(|&x| x as f64).collect();
        let grow = (form(&null, &up) * form(&v, &down) / pair).abs();
        let shrink = (form(&null, &down) * form(&v, &up) / pair).abs();
        let bounded = (rest(&null) * rest(&v)).sqrt();
        let first = |a: f64, b: f64| {
            (0..=400)
                .find(|&t| a * stretch.powi(t) - b * stretch.powi(-t) > bounded * (1.0 + 1e-9))
                .unwrap()
        };
        (first(shrink, grow), first(grow, shrink))
    }
}

#[cfg(test)]
type ReentryRay<'a> = (i32, &'a [Poly], i128, Poly);
#[cfg(test)]
type Reentries = (Vec<i32>, [(i32, i128); 2]);

#[cfg(test)]
fn scan_reentries(
    big: &[Poly],
    directions: &[ReentryRay<'_>; 2],
    seed: [i128; 10],
) -> Option<Reentries> {
    if seed == [0; 10] {
        return None;
    }
    let square = gram(big, &seed, &seed);
    let mut found = Vec::new();
    let mut tails = [(0, 0); 2];
    for (&(d, step, h, ref row), tail) in directions.iter().zip(&mut tails) {
        let mut x = seed;
        for t in 0.. {
            let tip = x[8];
            // sign(tip) x - r is time-like with positive tip. Expand
            // its square instead of squaring the growing coordinates.
            if tip.abs() > h && 2 * tip.signum() * super::dot(row, &x) > square + 2 * h {
                *tail = (t, tip.signum());
                break;
            }
            if tip == 0 && (d > 0 || t != 0) {
                found.push(d * t);
            }
            x = advance(step, &x);
        }
        if d < 0 {
            found.reverse();
        }
    }
    Some((found, tails))
}

#[test]
fn rung_detector_lists_every_reentry_before_its_dominance_bound() {
    let big = cartan(10);
    let tick = coxeter_element(&big);
    let back = inverse_tick(&big);
    let bounds = dominance_bounds(&big, &tick, &back);
    let directions = [(-1, back.as_slice()), (1, tick.as_slice())].map(|(d, step)| {
        let r = tail_reference(&big, step);
        assert_eq!(gram(&big, &r, &r), 2 * r[8]);
        (d, step, r[8], super::apply(&big, &r))
    });
    // None means every tick, distinct from a finite empty list. The scan
    // uses only the current packet, the initial square and two fixed rows.
    let zeros = |seed| scan_reentries(&big, &directions, seed);
    let verify = |seed, listed: &[i32]| {
        let (found, tails) = zeros(seed).unwrap();
        assert_eq!(found, listed);
        // Independent sweep: neither its horizon nor the spectral estimate
        // enters the stopping decision.
        for ((d, step, _, _), (stop, sign)) in directions.iter().zip(tails) {
            let mut x = seed;
            for t in 0..=400 {
                assert_eq!(x[8] == 0, listed.contains(&(d * t)));
                if t >= stop {
                    assert_eq!(x[8].signum(), sign);
                }
                if t < 400 {
                    x = advance(step, &x);
                }
            }
        }
    };
    let expected: [(i32, i32, &[i32]); 4] = [
        (10, 17, &[-5, -3, -2, 0, 1, 2, 3, 4, 5, 6, 7, 9, 10, 12]),
        (
            12,
            16,
            &[-8, -7, -4, -3, -2, -1, 0, 2, 4, 5, 6, 7, 8, 11, 12],
        ),
        (14, 19, &[-9, -7, -5, -3, -2, -1, 0, 5, 6, 7, 8, 10, 12, 14]),
        (13, 24, &[-9, -6, -3, -2, 0, 12, 13, 15]),
    ];
    for ((k, seed), (before, after, listed)) in LAUNCHES.iter().zip(expected) {
        assert_eq!(bounds(seed), (before, after), "launch {k}");
        verify(*seed, listed);
        assert!(listed.iter().all(|&t| -before < t && t < after));
    }
    assert_eq!(bounds(&NULL_ROOT), (6, 6));
    verify(NULL_ROOT, &[0]);
    assert_eq!(zeros([0; 10]), None);
    let mut timelike = NULL_ROOT.map(|x| 2 * x);
    timelike[8] += 1;
    assert!(gram(&big, &timelike, &timelike) < 0);
    assert!(zeros(timelike).unwrap().0.is_empty());

    // Changing the time origin translates every zero, not just the first.
    for (shift, step) in [(101, &back), (-101, &tick)] {
        let late = (0..101).fold(LAUNCHES[0].1, |x, _| advance(step, &x));
        let (found, tails) = zeros(late).unwrap();
        let translated = expected[0].2.iter().map(|t| t + shift);
        assert!(found.iter().copied().eq(translated));
        let opposite = zeros(late.map(|x| -x)).unwrap();
        assert_eq!(opposite, (found, tails.map(|(t, sign)| (t, -sign))));
    }
}

#[test]
fn the_old_tip_reading_tells_a_lower_rung_within_its_rank() {
    // Rows eₜᵀCᵏ for k < n: the old-tip readings of a rung-n history.
    for n in 3..=16 {
        let lap = coxeter_element(&cartan(n));
        let mut row: Poly = (0..n).map(|i| i128::from(i == n - 2)).collect();
        let mut rows = Vec::new();
        for _ in 0..n {
            let next = (0..n)
                .map(|j| (0..n).map(|i| row[i] * lap[i][j]).sum())
                .collect();
            rows.push(std::mem::replace(&mut row, next));
        }
        // An integer inverse from rung 4 on; at rung 3 the A₁ node never leaks.
        let expected = if n == 3 { 0 } else { 1 };
        assert_eq!(det(rows).abs(), expected, "E_{n}");
    }
}

#[test]
fn nested_ladder_metric_does_not_intertwine_native_laps() {
    for n in [8, 9] {
        let (small, big) = (cartan(n), cartan(n + 1));
        let (old_lap, new_lap) = (coxeter_element(&small), coxeter_element(&big));
        let lift = |old: &[i128]| {
            let mut lifted = vec![0; n + 1];
            for (i, &x) in old.iter().enumerate() {
                lifted[embed(n, i)] = x;
            }
            lifted
        };
        let tip = n - 1;
        // Omit only the new reflection, not its coordinate. This is the old
        // ordered word acting on the actual larger Cartan lattice.
        let old_word = |mut x: Poly| {
            for i in (0..=n).rev().filter(|&i| i != tip) {
                x[i] -= super::dot(&big[i], &x);
            }
            x
        };
        let mut new_root = vec![0; n + 1];
        new_root[tip] = 1;
        let carried_root = old_word(new_root);
        assert_eq!(carried_root[n], 0);
        assert!(carried_root[..n].iter().all(|&x| x == 1));
        for (i, row) in small.iter().enumerate() {
            let e: Poly = (0..n).map(|j| i128::from(i == j)).collect();
            for (j, &entry) in row.iter().enumerate() {
                assert_eq!(big[embed(n, i)][embed(n, j)], entry);
            }
            let marked = lift(&e);
            let control = old_word(marked.clone());
            assert_eq!(control, lift(&super::apply(&old_lap, &e)));
            let native = super::apply(&new_lap, &marked);
            let residual: Poly = native.iter().zip(control).map(|(x, y)| x - y).collect();
            let leak = i128::from(i == n - 2);
            assert_eq!(native[tip], leak);
            assert_eq!(
                residual,
                carried_root.iter().map(|x| leak * x).collect::<Poly>()
            );
        }
        println!(
            "E{n}→E{}: Gram pulls back; old word agrees; native lap residual is x[{}]·{carried_root:?}",
            n + 1,
            n - 2
        );
    }
}

/// Score independently of the old sensor: embed at zero new tip and apply
/// one actual Coxeter lap of the larger lattice, not the old lap.
fn next_tip(v: &[i128], larger_lap: &[Poly]) -> i128 {
    let n = v.len();
    let mut lifted = vec![0; n + 1];
    for (i, &x) in v.iter().enumerate() {
        lifted[embed(n, i)] = x;
    }
    super::apply(larger_lap, &lifted)[n - 1]
}

#[test]
fn pre_lift_quadrature_predicts_the_tip_only_with_a_calibrated_port() {
    let g = cartan(8);
    let lap = coxeter_element(&g);
    let larger = coxeter_element(&cartan(9));
    // det G = 1: the dual tip weight is an integral calibrated probe.
    let weight = adjugate_column(&g, 6);
    let k = |x: &[i128]| -> Poly {
        let third = (0..10).fold(x.to_vec(), |v, _| super::apply(&lap, &v));
        third.iter().zip(x).map(|(j, v)| 2 * j + v).collect()
    };
    // K = sqrt(3) I_c. Store sqrt(3) Im H as an integer alongside Re H.
    let r = k(&weight);
    let kr = k(&r);
    assert_eq!(kr, weight.iter().map(|v| -3 * v).collect::<Poly>());
    let observe = |x: &[i128]| [gram(&g, &r, x), gram(&g, &kr, x)];
    for i in 0..8 {
        let e: Poly = (0..8).map(|j| i128::from(j == i)).collect();
        let [_, im] = observe(&e);
        assert_eq!(im, -3 * next_tip(&e, &larger));
    }
    let a = observe(&[0; 8]);
    let b = observe(&weight);
    assert_eq!(a[0], b[0]);
    assert_ne!(a[1], b[1]);
    for (reads, x) in [(a, &[0; 8][..]), (b, weight.as_slice())] {
        let target = next_tip(x, &larger);
        assert_eq!(-reads[1], 3 * target);
        assert_eq!(x[6], target);
        println!(
            "8→9 real-only={} (ambiguous); paired real or complex (2 scalars)={reads:?}, prediction={}; direct tip (1 scalar)={}, next={target}",
            reads[0],
            -reads[1] / 3,
            x[6]
        );
    }
}

#[test]
fn pre_lift_radical_defeats_every_old_cartan_pairing() {
    let g = cartan(9);
    let lap = coxeter_element(&cartan(10));
    let delta: Poly = (0..8).chain([9]).map(|i| NULL_ROOT[i]).collect();
    let mut a = vec![0; 9];
    a[0] = 1;
    let b: Poly = a.iter().zip(delta).map(|(x, d)| x + d).collect();
    // Equal on the entire basis, hence also any complex pair of these reads.
    assert_eq!(super::apply(&g, &a), super::apply(&g, &b));
    let targets = [next_tip(&a, &lap), next_tip(&b, &lap)];
    assert_eq!(targets, [0, 1]);
    assert_eq!([a[7], b[7]], targets);
    println!(
        "9→10 all 9 old Cartan readings agree; any real or complex pair must abstain. Direct coordinate (1 scalar per state) predicts both targets {targets:?}."
    );
}
