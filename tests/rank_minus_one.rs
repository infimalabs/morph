//! Shell counts of even unimodular lattices modulo the rank minus one. At
//! rank 8 a turn of order 7 fixes a plane of discriminant −7, and at rank 32
//! a turn of order 31 fixes one of the two planes of discriminant −31, the
//! discriminant of supergolden's law `x³ = x² + 1`. Every other vector lies
//! in an orbit of the turn's length, so the shell counts read the plane.
//! The math sheet is `docs/math/leech/shell.md`.

use std::collections::HashSet;

use morph::experimental::cartan::Cartan;
use morph::experimental::rank32;

#[path = "residues/arithmetic.rs"]
mod arithmetic;
#[path = "residues/residue_planes.rs"]
mod residue_planes;

use arithmetic::{is_prime, theta};

fn divisors(n: usize) -> impl Iterator<Item = usize> + Clone {
    (1..=n).filter(move |d| n.is_multiple_of(*d))
}

/// Coefficients below `q^len` of the cusp form `Δ·E₄` of weight 16.
fn delta_e4(len: usize) -> Vec<i128> {
    let sigma =
        |n: usize, power: u32| -> i128 { divisors(n).map(|d| (d as i128).pow(power)).sum() };
    let mut tau = vec![0_i128; len];
    tau[1] = 1;
    for n in 2..len {
        // q Δ'/Δ = 1 − 24 Σ σ₁(k) q^k, from the product for Δ.
        let sum: i128 = (1..n).map(|k| sigma(k, 1) * tau[n - k]).sum();
        assert_eq!((24 * sum) % (n as i128 - 1), 0);
        tau[n] = -24 * sum / (n as i128 - 1);
    }
    (0..len)
        .map(|n| {
            (1..=n)
                .map(|k| tau[k] * if k == n { 1 } else { 240 * sigma(n - k, 3) })
                .sum()
        })
        .collect()
}

#[test]
fn e8_shells_read_the_form_of_discriminant_minus_7_modulo_7() {
    const LAST: usize = 400;
    let reps = theta([1, 1, 2], LAST + 1);
    let character = |d: usize| -> i64 {
        match d % 7 {
            0 => 0,
            1 | 2 | 4 => 1,
            _ => -1,
        }
    };
    // Euler's criterion at 7: d³ is the quadratic character of d.
    assert!((0..7).all(|d| (d as i64).pow(3).rem_euclid(7) == character(d).rem_euclid(7)));
    for (n, &count) in reps.iter().enumerate().skip(1) {
        // One class of forms at discriminant −7, with two units.
        assert_eq!(count, 2 * divisors(n).map(character).sum::<i64>());
        let shell: i128 = 240 * divisors(n).map(|d| (d as i128).pow(3)).sum::<i128>();
        assert_eq!(
            (shell - i128::from(count)).rem_euclid(7),
            0,
            "norm {}",
            2 * n
        );
        // 4(x² + xy + 2y²) ≡ (2x + y)² and 4 is a square, so the form takes
        // no non-residue modulo 7.
        if character(n) == -1 {
            assert_eq!(count, 0, "non-residue {n}");
        }
        if is_prime(n) && n != 7 {
            // The plane asks whether n is a square modulo 7. The two-clock
            // law x³ + x² = 2x + 1 asks whether n is ±1 modulo 7.
            let roots = (0..n)
                .filter(|x| (x * x * x + x * x) % n == (2 * x + 1) % n)
                .count();
            assert_eq!(count, if character(n) == 1 { 4 } else { 0 }, "prime {n}");
            assert_eq!(
                roots,
                if [1, 6].contains(&(n % 7)) { 3 } else { 0 },
                "prime {n}"
            );
        }
    }
    assert_eq!(reps[1..5], [2, 4, 0, 6]);
}

type Root = [i64; 8];

fn pairing(e8: &Cartan, a: &Root, b: &Root) -> i64 {
    let against = |row: &Vec<i64>| row.iter().zip(b).map(|(c, y)| c * y).sum::<i64>();
    e8.rows()
        .iter()
        .zip(a)
        .map(|(row, x)| x * against(row))
        .sum()
}

/// Everything the eight reflections reach from `seed`.
fn orbit(e8: &Cartan, seed: Root) -> HashSet<Root> {
    let mut seen = HashSet::from([seed]);
    let mut frontier = vec![seed];
    while let Some(w) = frontier.pop() {
        for node in 0..8 {
            let mut next = w;
            e8.reflect(&mut next, node).unwrap();
            if seen.insert(next) {
                frontier.push(next);
            }
        }
    }
    seen
}

/// The turn: reflect in nodes 1 to 6, a chain of six.
fn turned(e8: &Cartan, mut w: Root) -> Root {
    for node in 1..=6 {
        e8.reflect(&mut w, node).unwrap();
    }
    w
}

#[test]
fn a_turn_of_order_7_on_e8_fixes_a_plane_and_moves_the_rest_in_sevens() {
    let e8 = Cartan::e_series(8).unwrap();
    let sum = |nodes: &[usize]| {
        let mut w = [0; 8];
        for &node in nodes {
            w[node] += 1;
        }
        w
    };
    // Nodes 1 to 6 are a chain, so their reflections generate the
    // permutations of seven things and the product is a cycle of seven.
    for i in 1..=6 {
        for j in i + 1..=6 {
            assert_eq!(e8.rows()[i][j], if j == i + 1 { -1 } else { 0 });
        }
    }
    assert_ne!(turned(&e8, sum(&[1])), sum(&[1]));
    for node in 0..8 {
        let w = (0..7).fold(sum(&[node]), |w, _| turned(&e8, w));
        assert_eq!(w, sum(&[node]));
    }

    // Shells by squared length 2n. Nodes 0, 2, 4 and 6 are pairwise
    // unjoined, so a sum of n of them has squared length 2n.
    let seeds: [&[&[usize]]; 4] = [
        &[&[0]],
        &[&[0, 2]],
        &[&[0, 2, 4]],
        &[&[0, 0], &[0, 2, 4, 6]],
    ];
    let sizes = [240, 2_160, 6_720, 17_520];
    let reps = theta([1, 1, 2], 5);
    let mut fixed = Vec::new();
    for (n, (seeds, size)) in (1..).zip(seeds.into_iter().zip(sizes)) {
        let mut shell = HashSet::new();
        for nodes in seeds {
            let seed = sum(nodes);
            assert_eq!(pairing(&e8, &seed, &seed), 2 * n as i64);
            shell.extend(orbit(&e8, seed));
        }
        // 240 σ₃(n) vectors, so the orbits are the whole shell.
        let sigma3: usize = divisors(n).map(|d| d.pow(3)).sum();
        assert_eq!((shell.len(), size), (240 * sigma3, 240 * sigma3));
        let (mut still, mut orbits) = (0, 0);
        for &w in &shell {
            let mut moved = turned(&e8, w);
            if moved == w {
                fixed.push(w);
                still += 1;
                continue;
            }
            // Six turns each land elsewhere and the seventh returns. Count
            // the orbit at its least member.
            let mut least = true;
            for _ in 1..7 {
                assert_ne!(moved, w);
                assert!(shell.contains(&moved));
                least &= w < moved;
                moved = turned(&e8, moved);
            }
            assert_eq!(moved, w);
            orbits += usize::from(least);
        }
        assert_eq!(still, reps[n] as usize, "norm {}", 2 * n);
        assert_eq!(still + 7 * orbits, size);
    }

    // The fixed vectors are the whole-number combinations of a fixed u of
    // squared length 2 and a fixed v of squared length 4 with u·v = 1.
    let norm = |w: &Root| pairing(&e8, w, w);
    let u = *fixed.iter().find(|w| norm(w) == 2).unwrap();
    let v = *fixed
        .iter()
        .find(|w| norm(w) == 4 && pairing(&e8, &u, w) == 1)
        .unwrap();
    for f in &fixed {
        let (fu, fv) = (pairing(&e8, f, &u), pairing(&e8, f, &v));
        assert_eq!(((4 * fu - fv) % 7, (2 * fv - fu) % 7), (0, 0));
        let (x, y) = ((4 * fu - fv) / 7, (2 * fv - fu) / 7);
        assert_eq!(*f, core::array::from_fn(|i| x * u[i] + y * v[i]));
        assert_eq!(norm(f), 2 * (x * x + x * y + 2 * y * y));
    }
    // A fixed vector is one orthogonal to the six chain roots, and such a
    // vector is named by its pairings with roots 0 and 7. On u and v those
    // pairings have determinant ±1, so u and v span every fixed vector.
    let name = |w: &Root| [pairing(&e8, w, &sum(&[0])), pairing(&e8, w, &sum(&[7]))];
    for w in [u, v] {
        assert!((1..=6).all(|node| pairing(&e8, &w, &sum(&[node])) == 0));
    }
    let ([a, b], [c, d]) = (name(&u), name(&v));
    assert_eq!((a * d - b * c).abs(), 1);
}

const LOW_31: u32 = (1 << 31) - 1;

/// Ways to fill 32 places, `weight` of them from `on` and the rest from
/// `off`, by sum of squares at most 64 and by sum modulo 8.
fn fillings(weight: usize, on: &[i32], off: &[i32]) -> Vec<[u128; 8]> {
    let mut ways = vec![[0_u128; 8]; 65];
    ways[0][0] = 1;
    for place in 0..32 {
        let mut next = vec![[0_u128; 8]; 65];
        for (squares, row) in ways.iter().enumerate() {
            for (sum, &count) in row.iter().enumerate().filter(|(_, count)| **count > 0) {
                for &v in if place < weight { on } else { off } {
                    if let Some(row) = next.get_mut(squares + (v * v) as usize) {
                        row[(sum as i32 + v).rem_euclid(8) as usize] += count;
                    }
                }
            }
        }
        ways = next;
    }
    ways
}

/// The count at squared length `2n` of the even unimodular lattice of rank
/// 32 with `roots` roots: its theta series is `E₁₆ + (roots − 16320/3617)·ΔE₄`.
fn rank_32_shell(roots: i128, n: usize, cusp: &[i128]) -> i128 {
    let sigma15: i128 = divisors(n).map(|d| (d as i128).pow(15)).sum();
    let numerator = 16_320 * sigma15 + (3_617 * roots - 16_320) * cusp[n];
    assert_eq!(numerator % 3_617, 0);
    numerator / 3_617
}

#[test]
fn one_code_of_length_32_carries_both_planes_of_discriminant_minus_31() {
    let mut weights = [0_u128; 33];
    for word in rank32::words() {
        weights[word.count_ones() as usize] += 1;
        // The turn of the first 31 places keeps the code.
        let low = word & LOW_31;
        assert!(rank32::contains_word(
            (((low << 1) | (low >> 30)) & LOW_31) | (word & (1 << 31))
        ));
    }
    let present: Vec<(usize, u128)> = (0..33)
        .filter(|&w| weights[w] > 0)
        .map(|w| (w, weights[w]))
        .collect();
    assert_eq!(
        present,
        [
            (0, 1),
            (8, 620),
            (12, 13_888),
            (16, 36_518),
            (20, 13_888),
            (24, 620),
            (32, 1)
        ]
    );

    // Fixed vectors (a, …, a, b) by squared length 2n = (31a² + b²)/8, so
    // n ≤ 300 needs |a| ≤ 12 and |b| ≤ 69.
    const LAST: usize = 300;
    let mut with_roots = vec![0_i64; LAST + 1];
    let mut without_roots = vec![0_i64; LAST + 1];
    for a in -13_i32..=13 {
        for b in -70_i32..=70 {
            let mut x = [a; 32];
            x[31] = b;
            let sum = (31 * a * a + b * b) as usize;
            // With roots: a and b even with halves of one parity, and then
            // the squared length is 2(k² + ks + 8s²) at a = 2s, b = 2s + 4k.
            let principal = a % 2 == 0 && (a - b) % 4 == 0;
            assert_eq!(rank32::contains_with_roots(&x), principal, "{a}, {b}");
            if principal {
                let (s, k) = (a / 2, (b - a) / 4);
                assert_eq!(sum, (16 * (k * k + k * s + 8 * s * s)) as usize);
                if let Some(count) = with_roots.get_mut(sum / 16) {
                    *count += 1;
                }
            }
            // Without roots: b ≡ a modulo 8, and then the squared length is
            // 2(2s² + st + 4t²) at a = s, b = s + 8t.
            let other = (a - b) % 8 == 0;
            assert_eq!(rank32::contains_without_roots(&x), other, "{a}, {b}");
            if other {
                let (s, t) = (a, (b - a) / 8);
                assert_eq!(sum, (16 * (2 * s * s + s * t + 4 * t * t)) as usize);
                if let Some(count) = without_roots.get_mut(sum / 16) {
                    *count += 1;
                }
            }
        }
    }
    assert_eq!(with_roots, theta([1, 1, 8], LAST + 1));
    assert_eq!(without_roots, theta([2, 1, 4], LAST + 1));

    // Whole shells of both lattices, counted from the weights of the code:
    // entries are 2 modulo 4 on a word and 0 off it, or 3 and 1 modulo 4.
    let cusp = delta_e4(5);
    assert_eq!(cusp[1..], [1, 216, -3_348, 13_888]);
    let mut shells = [[0_u128; 5]; 2];
    for &(weight, words) in &present {
        let even = fillings(weight, &[2, -2, 6, -6], &[0, 4, -4, 8, -8]);
        let odd = fillings(weight, &[-1, 3, -5, 7], &[1, -3, 5, -7]);
        for n in 1..=4 {
            shells[0][n] += words * even[16 * n].iter().sum::<u128>();
            shells[1][n] += words * (even[16 * n][0] + odd[16 * n][0]);
        }
    }
    assert_eq!(shells[0][1..4], [64, 160_704, 64_543_488]);
    assert_eq!(shells[1][1..4], [0, 146_880, 64_757_760]);
    let planes = [theta([1, 1, 8], 5), theta([2, 1, 4], 5)];
    for (lattice, roots) in [(0, 64), (1, 0)] {
        for n in 1..=4 {
            // The cited theta series, from the root count alone.
            assert_eq!(
                shells[lattice][n] as i128,
                rank_32_shell(roots, n, &cusp),
                "norm {}",
                2 * n
            );
            // Fixed vectors lie on the plane and the rest in orbits of 31.
            let fixed = planes[lattice][n] as u128;
            assert_eq!((shells[lattice][n] - fixed) % 31, 0, "norm {}", 2 * n);
        }
    }
}

#[test]
fn rank_32_shells_follow_the_root_count_and_supergoldens_law_modulo_31() {
    const LAST: usize = 400;
    // Work modulo 3617·31: the division by 3617 is then exact modulo 31.
    const MODULUS: i128 = 3_617 * 31;
    let principal = theta([1, 1, 8], LAST + 1);
    let other = theta([2, 1, 4], LAST + 1);
    let cusp = delta_e4(LAST + 1);
    let character = |d: usize| -> i64 {
        match d % 31 {
            0 => 0,
            d if (1..31).any(|r| r * r % 31 == d) => 1,
            _ => -1,
        }
    };
    let mut primes = [0; 4];
    for n in 1..=LAST {
        let (a, b) = (principal[n], other[n]);
        // The cusp half: ΔE₄ is half the difference of the two planes.
        assert_eq!((a - b) % 2, 0);
        assert_eq!(
            (cusp[n] - i128::from((a - b) / 2)).rem_euclid(31),
            0,
            "q^{n}"
        );
        // The Eisenstein half: three classes with two units, and Euler's
        // criterion d¹⁵ ≡ (d/31).
        let class_sum: i64 = divisors(n).map(character).sum();
        assert_eq!(a + 2 * b, 2 * class_sum);
        let sigma15 = divisors(n).fold(0_i128, |sum, d| {
            (sum + (0..15).fold(1_i128, |power, _| power * d as i128 % MODULUS)) % MODULUS
        });
        assert_eq!((sigma15 - i128::from(class_sum)).rem_euclid(31), 0);
        // Both forms are a square times a square modulo 31, so neither
        // takes a non-residue and 31 divides every lattice's count there.
        if character(n) == -1 {
            assert_eq!((a, b), (0, 0), "non-residue {n}");
        }
        // Every root count: no roots, the code lattice, E₈⁴ and D₃₂⁺.
        for roots in [0, 64, 960, 1_984] {
            let numerator = (16_320 * sigma15 + (3_617 * roots - 16_320) * (cusp[n] % MODULUS))
                .rem_euclid(MODULUS);
            assert_eq!(numerator % 3_617, 0);
            let expected = i128::from(b) + roots / 2 * i128::from(a - b);
            assert_eq!(
                (numerator / 3_617 - expected).rem_euclid(31),
                0,
                "{roots} roots, norm {}",
                2 * n
            );
        }
        if is_prime(n) {
            // Distinct roots of x³ = x² + 1 modulo n, less one.
            let roots = (0..n)
                .filter(|x| (x * x * x) % n == (x * x + 1) % n)
                .count() as i64;
            assert_eq!((a - b) / 2, roots - 1, "prime {n}");
            assert_eq!(
                (a, b),
                [(0, 2), (0, 0), (2, 0), (4, 0)][roots as usize],
                "prime {n}"
            );
            primes[roots as usize] += 1;
        }
    }
    // Two distinct roots only at 31, where the law has a double root.
    assert_eq!(primes, [27, 40, 1, 10]);
}
