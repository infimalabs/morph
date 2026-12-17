//! Reversible golden coordinates and signed folds of the delayed move.

use super::multiplication_matrix;
use crate::ring::{Golden, Heptagon, Plastic};
use core::array::from_fn;
use std::vec::Vec;

type Address = [i128; 3];

fn addresses(radius: i128, height: i128) -> impl Iterator<Item = Address> {
    (-radius..=radius).flat_map(move |a| {
        (-radius..=radius).flat_map(move |b| (-height..=height).map(move |c| [a, b, c]))
    })
}

fn plastic(x: Address, steps: usize) -> Address {
    (0..steps).fold(x, |x, _| {
        Plastic(x).checked_mul(Plastic([0, 1, 0])).unwrap().0
    })
}

fn swapped(x: Address, steps: usize) -> Address {
    let [p, q, r] = plastic(x, steps);
    [p, r, q]
}

/// One exchange of the last two outputs after one, two and three plastic
/// steps: a golden step with the middle register kept, the heptagon step
/// with every sign turned in the basis `(a + c, -b, c)`, and a silver step
/// on `(a + b) + c√2` with `a - b` kept.
#[test]
fn one_output_swap_gives_golden_seven_and_silver() {
    let unit = |k: usize| -> Address { from_fn(|i| i128::from(i == k)) };
    for steps in 1..=6 {
        let columns: [Address; 3] = from_fn(|k| swapped(unit(k), steps));
        assert!((0..3).all(|i| (0..3).all(|j| columns[i][j] == columns[j][i])));
    }

    let basis = |[a, b, c]: Address| [a + c, -b, c];
    // A silver number `m + c√2` and the kept `h`: a whole address exactly
    // when `m` and `h` are alike in parity.
    let split = |[a, b, c]: Address| [a + b, c, a - b];
    let join = |[m, c, h]: Address| ((m - h) % 2 == 0).then(|| [(m + h) / 2, (m - h) / 2, c]);
    let silver = |[m, c, h]: Address| [m + 2 * c, m + c, h];
    let back = |[m, c, h]: Address| [2 * c - m, m - c, h];
    for x @ [a, b, c] in addresses(2, 2) {
        let [first, last, kept] = golden([a, c, b], 1);
        assert_eq!(swapped(x, 1), [first, kept, last]);

        let seven = Heptagon(x).checked_mul(Heptagon([0, 1, 0])).unwrap().0;
        assert_eq!(swapped(basis(x), 2).map(|v| -v), basis(seven));

        let [p, q, r] = swapped(x, 3);
        assert_eq!([p, q, r], [a + c, b + c, a + b + c]);
        assert_eq!(split([p, q, r]), silver(split(x)));
        assert_eq!([r - q, r - p, p + q - r], x);
        assert_eq!(join(split(x)), Some(x));
        // Folding twice is three transposed steps after three plain ones.
        let transposed = (0..3).fold(plastic(x, 3), |[a, b, c], _| [b, c, a + b]);
        assert_eq!(swapped([p, q, r], 3), transposed);

        // The same three numbers read as `(m, c, h)`, of either parity.
        assert_eq!(back(silver(x)), x);
        for moved in [silver(x), back(x)] {
            assert_eq!(join(moved).is_some(), join(x).is_some());
        }
        if let Some(address) = join(x) {
            assert_eq!(split(address), x);
            assert_eq!(join(silver(x)), Some(swapped(address, 3)));
        }
    }
    // Six plain steps are not two folded triples.
    assert_eq!(swapped(swapped(unit(0), 3), 3), [2, 1, 2]);
    assert_eq!(swapped(unit(0), 6), [1, 1, 2]);
}

fn right([a, b, c]: Address) -> i128 {
    a * a + b * b - c * c
}

fn triangular([a, b, c]: Address) -> i128 {
    2 * (a * a - a * b + b * b) - c * c
}

#[test]
fn two_silver_folds_take_the_middle_child_with_its_legs_exchanged() {
    let twice = |x, run| swapped(swapped(x, run), run);
    let other = |[a, b, c]: Address| c * c - 2 * a * b;
    let norm = |[a, _, c]: Address| a * a + a * c - c * c;
    let middle = |[a, b, c]: Address| [a + 2 * b + 2 * c, 2 * a + b + 2 * c, 2 * a + 2 * b + 3 * c];
    let euclid = |u: i128, v: i128| [u * u - v * v, 2 * u * v, u * u + v * v];
    // The largest absolute row sum is seven, so two folds take the
    // box to at most 28. Euclid's parameters after a step are at most 12.
    for x @ [a, b, c] in addresses(4, 4) {
        if c == 0 {
            assert_eq!(middle(euclid(a, b)), euclid(2 * a + b, a));
        }
        let g = twice(x, 1);
        assert_eq!((norm(g), g[1]), (norm(x), b));
        let y = swapped(x, 3);
        assert_eq!((right(y), other(y)), (other(x), right(x)));
        let z = swapped(y, 3);
        let [odd, even, long] = middle(x);
        assert_eq!(z, [even, odd, long]);
        assert_eq!(right(z), right(x));
        assert_eq!(triangular(z), triangular(x));
    }
    let mut x = [1, 0, 1];
    for next in [[4, 3, 5], [21, 20, 29], [120, 119, 169]] {
        x = twice(x, 3);
        assert_eq!(x, next);
        assert_eq!(right(x), 0);
    }
}

#[test]
fn changing_the_silver_fold_height_weight_removes_all_whole_triples() {
    // Each quadratic expression is bounded by 6·40² + 80².
    let mut counts = [0, 0];
    for x in addresses(40, 80).filter(|&x| x != [0; 3]) {
        counts[0] += i32::from(right(x) == 0);
        counts[1] += i32::from(triangular(x) == 0);
    }
    assert_eq!(counts, [624, 0]);
}

#[test]
fn only_the_repeated_golden_fold_lines_up_three_ticks() {
    let difference = |a: Address, b: Address| -> Address { from_fn(|i| a[i] - b[i]) };
    for run in 1..=6 {
        assert_eq!(swapped([0; 3], run), [0; 3]);
    }
    for seed in [[1, 0, 0], [0, 1, 0], [1, -1, 0], [-2, 3, -5]] {
        // A single exchange of the entire picture keeps plastic's midpoint.
        let [a, b, c] = [0, 5, 7].map(|n| swapped(seed, n));
        assert_eq!(difference(b, a), difference(c, b));

        for run in 1..=6 {
            let mut orbit = [seed; 15];
            for i in 1..orbit.len() {
                orbit[i] = swapped(orbit[i - 1], run);
            }
            if matches!((run, seed), (1, [0, 1, 0]) | (3, [1, -1, 0])) {
                assert!(orbit.iter().all(|&p| p == seed));
                continue;
            }
            for (n, &end) in orbit.iter().enumerate().skip(2) {
                let chord = difference(end, seed);
                for (m, &inside) in orbit[..n].iter().enumerate().skip(1) {
                    let part = difference(inside, seed);
                    let on_line = (0..3).all(|i| {
                        let j = (i + 1) % 3;
                        part[i] * chord[j] == part[j] * chord[i]
                    });
                    assert_eq!(on_line, (run, m, n) == (1, 2, 3));
                    if on_line {
                        assert_ne!(inside, seed);
                        assert_eq!(part, difference(end, inside));
                    }
                }
            }
        }
    }
}

#[test]
fn the_plastic_quarter_step_splits_sevens_axis_into_29_offsets() {
    let one = [1, 0, 0];
    let u = plastic(one, 9);
    assert_eq!(u, [2, 4, 3]);
    assert_eq!(Plastic(u).norm(), Some(1));
    assert_eq!(Heptagon(u).norm(), Some(43));

    let height = |[a, b, c]: Address| 2 * a + 4 * b + 3 * c;
    let plane = |x: Address| -> Address { from_fn(|i| 29 * x[i] - height(x) * u[i]) };
    let turn = |[a, b, c]: Address| {
        // Numerator of seven's orthogonal factor, not the full step.
        [
            -10 * a + 5 * b + 10 * c,
            11 * a + 2 * b + 10 * c,
            2 * a + 14 * b - 5 * c,
        ]
    };
    for seed in [one, [0, 1, 0], [0, 0, 1], [-2, 0, 0], [-2, 3, -5]] {
        let q = plastic(seed, 9);
        for (j, tick) in [(3, 13), (4, 14)] {
            assert_eq!(plastic(seed, tick), from_fn(|i| seed[i] + j * q[i]));
        }
        let aligned = seed[1..] == [0, 0];
        assert_eq!(turn(q) == q.map(|v| 15 * v), aligned);
        for j in 1..=4 {
            let x = from_fn(|i| seed[i] + j * q[i]);
            assert_eq!(plane(x) == plane(seed), aligned);
        }
    }

    // (-1,0,1) has height one. Include a nonzero whole plane translation.
    for h in -14..=14 {
        let x = [2 - h, -1, h];
        let w = plane(x);
        assert_eq!(height(x), h);
        assert_eq!(height(w), 0);
        for k in -14..=14 {
            let numerator: Address = from_fn(|i| w[i] + k * u[i]);
            assert_eq!(numerator.iter().all(|v| v % 29 == 0), k == h);
            if k == h {
                assert_eq!(numerator.map(|v| v / 29), x);
            }
        }
    }
}

const SEVEN: [i128; 4] = [-1, -2, 1, 1];
const TWENTY_ONE: [i128; 7] = [1, -8, 8, 6, -6, -1, 1];

fn folded(v: [i128; 10]) -> [i128; 10] {
    let mut out = v;
    for i in 1..10 {
        out[i] += v[i - 1];
    }
    out.reverse();
    out.map(|x| -x)
}

#[test]
fn nine_delays_give_all_three_factors_of_twenty_one() {
    // Multiply by t^9 and reverse the outputs for cyclically ordered inputs.
    let mut law = [0; 11];
    law[0] = -1;
    law[1] = -1;
    law[10] = 1;
    let mut power = [0; 10];
    power[9] = 1;
    let rows = multiplication_matrix(&law, &power).unwrap();
    for j in 0..10 {
        let unit = from_fn(|k| i128::from(k == j));
        assert_eq!(folded(unit), from_fn(|i| -rows[9 - i][(j + 1) % 10]));
    }

    // The signed fold is tridiagonal in path order; the last diagonal is −1.
    // Evaluate the three factors on its endpoint, a cyclic vector.
    let factor = |v: [i128; 10], f: &[i128]| {
        f.iter().rev().fold([0; 10], |acc, &c| {
            let next = folded(acc);
            from_fn(|i| next[i] + c * v[i])
        })
    };
    let mut v = [0; 10];
    v[9] = 1;
    let three = [1, 1];
    let primitive = factor(factor(v, &three), &SEVEN);
    assert_ne!(primitive, [0; 10]);
    assert_eq!(factor(primitive, &TWENTY_ONE), [0; 10]);
    let others = factor(v, &TWENTY_ONE);
    assert_ne!(factor(others, &three), [0; 10]);
    assert_ne!(factor(others, &SEVEN), [0; 10]);
}

fn at_minus_one(p: &[i128]) -> i128 {
    p.iter().rev().fold(0, |n, c| c - n)
}

fn primitive_part(p: &[i128]) -> [i128; 6] {
    let (_, r) = super::div_rem(p, &TWENTY_ONE).unwrap();
    let mut out = [0; 6];
    out[..r.len()].copy_from_slice(&r);
    out
}

// The small signed replay inputs fit i128. Only incompatible residues refuse.
fn join(a: i128, b: Heptagon, r: [i128; 6]) -> Option<[i128; 10]> {
    let diff = a - at_minus_one(&r);
    let delta = b
        .checked_sub(Heptagon::from_polynomial(&r).unwrap())
        .unwrap();
    if diff % 7 != 0 || delta.0.iter().any(|x| x % 3 != 0) {
        return None;
    }
    let d = Heptagon(delta.0.map(|v| v / 3))
        .checked_mul(Heptagon([1, 1, 0]))
        .unwrap();
    let k = diff / 7 - at_minus_one(&d.0);
    let correction: [i128; 4] = from_fn(|i| k * SEVEN[i] + d.0.get(i).copied().unwrap_or(0));
    let mut p = [0; 10];
    p[..6].copy_from_slice(&r);
    for (i, v) in super::product(&TWENTY_ONE, &correction)
        .unwrap()
        .into_iter()
        .enumerate()
    {
        p[i] += v;
    }
    Some(p)
}

#[test]
fn split_and_rejoin_commute_with_the_signed_fold() {
    // Endpoint and its nine images form a whole basis in path order.
    let mut endpoint = [0; 10];
    endpoint[9] = 1;
    let mut columns: [[i128; 10]; 10] = from_fn(|_| {
        let v = endpoint;
        endpoint = folded(v);
        v
    });
    let place =
        |p: [i128; 10]| -> [i128; 10] { from_fn(|j| (0..10).map(|i| p[i] * columns[i][j]).sum()) };
    let signed = [2, -3, 0, 4, -7, 1, -4, 9, -1, 2];
    for p in (0..10)
        .map(|i| from_fn(|j| i128::from(i == j)))
        .chain([signed])
    {
        let a = at_minus_one(&p);
        let b = Heptagon::from_polynomial(&p).unwrap();
        let r = primitive_part(&p);
        assert_eq!(join(a, b, r), Some(p));
        let mut shifted = [0; 7];
        shifted[1..].copy_from_slice(&r);
        let moved = join(
            -a,
            b.checked_mul(Heptagon([0, 1, 0])).unwrap(),
            primitive_part(&shifted),
        );
        assert_eq!(place(moved.unwrap()), folded(place(p)));
    }
    assert_eq!(crate::determinant_in_place(&mut columns).unwrap().abs(), 1);
}

#[test]
fn only_one_of_the_189_offsets_lifts_to_whole_registers() {
    let r = [3, -5, 2, 0, -1, 4];
    let a = at_minus_one(&r);
    let b = Heptagon::from_polynomial(&r).unwrap();
    for i in -3..=3 {
        for j in 0..27 {
            let offset = Heptagon([j % 3, j / 3 % 3, j / 9]);
            let result = join(a + i, b.checked_add(offset).unwrap(), r);
            assert_eq!(result.is_some(), i == 0 && j == 0);
        }
    }
    for m in 1..=21 {
        let pure = join(0, Heptagon::default(), [m, 0, 0, 0, 0, 0]);
        assert_eq!(pure.is_some(), m == 21);
    }
}

// Read the forward step both from the law and as golden with delayed feedback.
fn feedback<const D: usize>(law: &[i128], ring: impl Fn([i128; D]) -> [i128; D]) {
    let matrix = multiplication_matrix(law, &[0, 1]).unwrap();
    assert_eq!(matrix.len(), D);
    for i in 0..D {
        let x: [i128; D] = from_fn(|j| i128::from(i == j));
        let [carry, sum] = Golden([x[0], x[D - 1]])
            .checked_mul(Golden([0, 1]))
            .unwrap()
            .0;
        let mut y: [i128; D] = from_fn(|j| match j {
            0 => -law[0] * carry,
            1 => sum - (law[1] + 1) * carry,
            _ => x[j - 1] - law[j] * carry,
        });
        for (row, value) in matrix.iter().zip(y) {
            assert_eq!(value, row[i]);
        }
        assert_eq!(y, ring(x));
        let last = -law[0] * y[0];
        for j in 1..D {
            y[j - 1] = y[j] + law[j] * last;
        }
        y[D - 1] = last;
        assert_eq!(y, x);
    }
}

#[test]
fn delayed_feedback_runs_both_ways() {
    feedback(&[-1, -1, 1], |x| {
        Golden(x).checked_mul(Golden([0, 1])).unwrap().0
    });
    feedback(&[-1, -1, 0, 1], |x| {
        Plastic(x).checked_mul(Plastic([0, 1, 0])).unwrap().0
    });
    feedback(&[-1, -2, 1, 1], |x| {
        Heptagon(x).checked_mul(Heptagon([0, 1, 0])).unwrap().0
    });
    feedback(&[1, -2, -1, 1], |[a, b, c]| {
        let [x, y, z] = Heptagon([a, -b, c])
            .checked_mul(Heptagon([0, -1, 0]))
            .unwrap()
            .0;
        [x, -y, z]
    });
    feedback(&[-1, -1, 0, 0, 1], |[a, b, c, d]| [d, a + d, b, c]);
    feedback(&[1, -1, -1, -1, 1], |[a, b, c, d]| {
        [-d, a + d, b + d, c + d]
    });
    feedback(&[1, -3, 3, -3, 1], |[a, b, c, d]| {
        [-d, a + 3 * d, b - 3 * d, c + 3 * d]
    });
}

#[test]
fn delay_fold_squared_volumes_before_the_return() {
    // Five registers include idle directions in the two-step balance and
    // are the first to show the extra area at four steps. Five positive
    // arguments and zero determine the whole degree-five Gram polynomial.
    let check = |law: [i128; 6], steps: usize, [edges, faces, thirds, fourths]: [i128; 4]| {
        let mut power = [0; 5];
        power[steps] = 1;
        let rows = multiplication_matrix(&law, &power).unwrap();
        for z in 1i128..=5 {
            let mut gram: [[i128; 5]; 5] = from_fn(|i| {
                from_fn(|j| {
                    let dot: i128 = rows.iter().map(|row| row[i] * row[j]).sum();
                    i128::from(i == j) + z * dot
                })
            });
            let excess = crate::determinant_in_place(&mut gram).unwrap() - (1 + z).pow(5);
            let expected = z * (edges + z * (faces + z * (thirds + z * fourths)));
            assert_eq!(excess, expected);
        }
    };
    let delay = [-1, -1, 0, 0, 0, 1];
    check(delay, 1, [1, 3, 3, 1]);
    check(delay, 2, [2, 7, 8, 3]);
    check(delay, 3, [3, 12, 15, 6]);
    check(delay, 4, [4, 18, 25, 10]); // With its reversal: 14, 43, 43, 14.
    check([-1, -2, 1, 0, 0, 1], 1, [5, 15, 15, 5]);
    check([1, -2, -1, 0, 0, 1], 1, [5, 15, 15, 5]);
}

#[test]
fn delay_fold_paired_totals_stop_fitting_one_real_move_at_five_ticks() {
    let choose = |n: usize, k: usize| {
        (1..=k.min(n - k)).fold(1i128, |b, i| b * (n + 1 - i) as i128 / i as i128)
    };
    // n active slots for n-1 ticks. Remove z^i (1+z)^(n-2i) from the
    // path polynomial plus its reversal, counting the identity just once.
    for n in 5..=63 {
        let mut gamma = [0; 32];
        for j in 0..=n / 2 {
            let tail: i128 = gamma[..j]
                .iter()
                .enumerate()
                .map(|(i, &c)| c * choose(n - 2 * i, j - i))
                .sum();
            gamma[j] = choose(2 * n - j, j) + choose(n + j, 2 * j) - choose(n, j) - tail;
        }
        match n {
            5 => assert_eq!(&gamma[..3], &[1, 14, 1]),
            6 => assert_eq!(&gamma[..4], &[1, 20, 5, -2]),
            _ => assert!(gamma.iter().any(|&c| c < 0), "{n} slots"),
        }
    }
}

#[test]
fn delay_fold_reads_the_plastic_history() {
    // w = 1 at tick 0, then w = 3t² − 1 at tick −2. The latter history
    // reads the sums of root powers from exponent −1 through 3.
    for (history, factor, volume) in [
        ([0, 1, 0, 1, 1], [0, 0, 1], -1),
        ([-1, 3, 0, 2, 3], [-1, 0, 3], -23),
    ] {
        let mut rows = multiplication_matrix(&[-1, -1, 0, 1], &factor).unwrap();
        rows[1..].reverse();
        for (i, row) in rows.iter().enumerate() {
            assert_eq!(row, &history[i..i + 3]);
        }
        assert_eq!(crate::determinant_in_place(&mut rows), Some(volume));
    }
}

fn alternating(matrix: &[Vec<i128>], x: Address) -> Address {
    let transpose: Address = from_fn(|j| (0..3).map(|i| matrix[i][j] * x[i]).sum());
    from_fn(|i| (0..3).map(|j| matrix[i][j] * transpose[j]).sum())
}

fn golden([x, y, z]: Address, steps: usize) -> Address {
    let [a, b] = (0..steps)
        .fold(Golden([x, y]), |v, _| {
            v.checked_mul(Golden([0, 1])).unwrap()
        })
        .0;
    [a, b, z]
}

// Keep fifteenths. The three fractional parts depend on a single label.
fn encode(s: i128, [a, b, c]: Address) -> Address {
    let u = 2 * b + s * c;
    [u - 5 * s * a, 3 * u, 3 * (2 * c - s * b)]
}

fn decode(s: i128, [x, y, z]: Address) -> Address {
    [-s * (3 * x - y), 2 * y - s * z, s * y + 2 * z]
}

#[test]
fn alternating_preserves_the_golden_split_on_all_fifteen_classes() {
    let plastic = multiplication_matrix(&[-1, -1, 0, 1], &[0, 1]).unwrap();
    for s in [-1, 1] {
        let matrix = multiplication_matrix(&[s, -2, -s, 1], &[0, 1]).unwrap();
        let mut seen = [false; 15];
        for p in addresses(1, 7) {
            assert_eq!(alternating(&plastic, p), golden(p, 2));
            let q = encode(s, p);
            let r = q[0].rem_euclid(15);
            seen[r as usize] = true;
            let offsets = [r, 3 * r, 6 * s * r];
            let restored = from_fn(|i| 15 * q[i].div_euclid(15) + offsets[i].rem_euclid(15));
            assert_eq!(decode(s, restored), p.map(|v| 15 * v));
            let moved = encode(s, alternating(&matrix, p));
            assert_eq!(moved, golden(q, 4));
            assert_eq!(moved[0].rem_euclid(15), (11 * r) % 15);
            let stretch = decode(s, golden(q, 2));
            assert_eq!(stretch.iter().all(|v| v % 15 == 0), r == 0);
        }
        assert!(seen.into_iter().all(|hit| hit));
        for m in [&matrix, &plastic] {
            // On the constant address the inverse pair is identity and two
            // forward steps land at t². Neither equals the alternating pair.
            let p = [1, 0, 0];
            let moved = alternating(m, p);
            assert_ne!(moved, p);
            assert_ne!(moved, [0, 0, 1]);
        }
    }
}
