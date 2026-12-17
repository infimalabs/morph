//! Shell counts of even unimodular lattices modulo the rank minus one, past
//! rank 32. At rank 48 and 72 every form of weight 24 and 36 for the full
//! modular group reduces, modulo 47 and 71, to a combination of the plane
//! forms of discriminant −47 and −71. At rank 80 one cusp form of weight 40
//! is left over modulo 79. No lattice is built: the congruences are checked
//! to the bound that makes them hold at every power. The math sheet is
//! `docs/math/leech/shell.md`.

#[path = "residues/arithmetic.rs"]
mod arithmetic;

use arithmetic::{is_prime, theta};

fn residue(value: i64, p: i64) -> i128 {
    value.rem_euclid(p).into()
}

/// One reduced form `[a, b, c]` from each class of discriminant `−p` and
/// its inverse, by least value `a`. Only the first is its own inverse, so
/// the classes number twice the list less one.
fn reduced_forms(p: i64) -> Vec<[i64; 3]> {
    let mut forms = Vec::new();
    for a in (1..).take_while(|a| 3 * a * a <= p) {
        for b in (1..=a).step_by(2) {
            let c = (b * b + p) / (4 * a);
            if 4 * a * c == b * b + p && c >= a {
                forms.push([a, b, c]);
            }
        }
    }
    forms
}

/// The last power at which a congruence modulo `p` between forms of weight
/// `p + 1` on Γ₀(p) has to be checked: weight times index over twelve.
fn sturm(p: i64) -> usize {
    ((p + 1) * (p + 1) / 12) as usize
}

/// Product of two series, cut to the first's length, reduced when a modulus
/// is given.
fn times(a: &[i128], b: &[i128], modulus: Option<i128>) -> Vec<i128> {
    let mut out = vec![0; a.len()];
    for (i, &x) in a.iter().enumerate().filter(|(_, x)| **x != 0) {
        for (j, &y) in b[..a.len() - i].iter().enumerate() {
            let term = out[i + j] + x * y;
            out[i + j] = modulus.map_or(term, |m| term.rem_euclid(m));
        }
    }
    out
}

fn power(base: &[i128], exponent: usize, modulus: Option<i128>) -> Vec<i128> {
    let mut one = vec![0; base.len()];
    one[0] = 1;
    (0..exponent).fold(one, |product, _| times(&product, base, modulus))
}

/// `E₄ = 1 + 240 Σ σ₃(n) qⁿ` below `q^len`: the theta series of `E₈`.
fn e4(len: usize, modulus: Option<i128>) -> Vec<i128> {
    (0..len)
        .map(|n| {
            let cubes: i128 = (1..=n)
                .filter(|d| n.is_multiple_of(*d))
                .map(|d| (d as i128).pow(3))
                .sum();
            let value = if n == 0 { 1 } else { 240 * cubes };
            modulus.map_or(value, |m| value.rem_euclid(m))
        })
        .collect()
}

/// `Δ = q Π (1 − qⁿ)²⁴` below `q^len`.
fn delta(len: usize, modulus: Option<i128>) -> Vec<i128> {
    let mut series = vec![0_i128; len];
    series[1] = 1;
    for n in 1..len {
        for _ in 0..24 {
            for i in (n..len).rev() {
                let value = series[i] - series[i - n];
                series[i] = modulus.map_or(value, |m| value.rem_euclid(m));
            }
        }
    }
    series
}

/// The forms of weight `(p + 1)/2 = 4m` for the full modular group below
/// `q^len`, in echelon form. Row 0 is the one series with constant term one
/// and no term from `q` to `q^d`. Row `i`, for `1 ≤ i ≤ d`, is the cusp form
/// whose only term up to `q^d` is `q^i`. Here `d = ⌊m/3⌋` counts the cusp
/// forms, and the rows come from `Δ^j·E₄^(m − 3j)`, which starts `q^j`.
fn echelon(p: i64, len: usize, modulus: Option<i128>) -> Vec<Vec<i128>> {
    let m = (p as usize + 1) / 8;
    let (e4, delta) = (e4(len, modulus), delta(len, modulus));
    let mut rows: Vec<Vec<i128>> = (0..=m / 3)
        .map(|j| {
            times(
                &power(&delta, j, modulus),
                &power(&e4, m - 3 * j, modulus),
                modulus,
            )
        })
        .collect();
    for pivot in 1..rows.len() {
        let lead = rows[pivot].clone();
        let others = rows.iter_mut().enumerate().filter(|(row, _)| *row != pivot);
        for (_, row) in others {
            let factor = row[pivot];
            for (value, lead) in row.iter_mut().zip(&lead) {
                let reduced = *value - factor * lead;
                *value = modulus.map_or(reduced, |m| reduced.rem_euclid(m));
            }
        }
    }
    rows
}

fn planes(forms: &[[i64; 3]], len: usize) -> Vec<Vec<i64>> {
    forms.iter().map(|&form| theta(form, len)).collect()
}

#[test]
fn weight_24_and_36_forms_reduce_to_plane_forms_modulo_47_and_71() {
    let cases: [(i64, &[[i64; 3]], usize); 2] = [
        (47, &[[1, 1, 12], [2, 1, 6], [3, 1, 4]], 192),
        (71, &[[1, 1, 18], [2, 1, 9], [3, 1, 6], [4, 3, 5]], 432),
    ];
    for (p, expected, last) in cases {
        let forms = reduced_forms(p);
        assert_eq!(forms, expected);
        assert_eq!(sturm(p), last);
        let planes = planes(&forms, last + 1);
        let rows = echelon(p, last + 1, Some(p.into()));
        // As many cusp forms as forms besides the last.
        assert_eq!(rows.len(), forms.len());
        let far = &planes[forms.len() - 1];
        for n in 0..=last {
            // No term below the last form's least value: the last form.
            assert_eq!(rows[0][n], residue(far[n], p), "{p}: q^{n}");
            // Only q^i up to there: half of form i less the last form.
            for i in 1..rows.len() {
                let difference = planes[i - 1][n] - far[n];
                assert_eq!(difference % 2, 0);
                assert_eq!(
                    rows[i][n],
                    residue(difference / 2, p),
                    "{p}: row {i}, q^{n}"
                );
            }
        }
    }
}

#[test]
fn rank_48_and_72_shells_follow_their_first_counts_modulo_47_and_71() {
    const LAST: usize = 400;
    let cases: [(i64, &[i128], i128); 2] = [
        (47, &[1_440, 876_960], 52_416_000),
        (71, &[2_160, 2_093_040, 1_198_601_280], 6_218_175_600),
    ];
    for (p, counts, shortest) in cases {
        let forms = reduced_forms(p);
        let (m, d) = ((p as usize + 1) / 8, forms.len() - 1);
        // E₈ summed m times has the series E₄^m. Its first counts, exactly.
        assert_eq!(power(&e4(d + 1, None), m, None)[1..], *counts);
        // The one series with no term from q to q^d, exactly. Its first
        // count is 2 modulo p: the last form takes its least value twice.
        let mut extremal = vec![0; d + 2];
        (extremal[0], extremal[d + 1]) = (1, shortest);
        assert_eq!(echelon(p, d + 2, None)[0], extremal);
        assert_eq!(shortest % i128::from(p), 2);
        let planes = planes(&forms, LAST + 1);
        let mut low = vec![0; d + 2];
        (low[0], low[d + 1]) = (1, 2);
        assert_eq!(planes[d][..d + 2], low);

        let sum = power(&e4(LAST + 1, Some(p.into())), m, Some(p.into()));
        for n in 0..=LAST {
            let read = (0..d).fold(i128::from(planes[d][n]), |read, i| {
                read + counts[i] / 2 * i128::from(planes[i][n] - planes[d][n])
            });
            assert_eq!(sum[n], read.rem_euclid(p.into()), "{p}: norm {}", 2 * n);
        }
    }
}

#[test]
fn rank_80_reads_a_cusp_form_that_no_form_of_discriminant_minus_79_gives() {
    // Cusp forms of weight (p + 1)/2 against forms besides the last: equal
    // through rank 72, and the cusp forms ahead from rank 80.
    for (p, forms, cusp) in [
        (7, 1, 0),
        (23, 2, 1),
        (31, 2, 1),
        (47, 3, 2),
        (71, 4, 3),
        (79, 3, 3),
        (103, 3, 4),
        (127, 3, 5),
    ] {
        assert_eq!(reduced_forms(p).len(), forms, "{p}");
        assert_eq!((p + 1) / 24, cusp, "{p}");
    }

    const P: i64 = 79;
    let forms = reduced_forms(P);
    assert_eq!(forms, [[1, 1, 20], [2, 1, 10], [4, 1, 5]]);
    let last = sturm(P);
    assert_eq!(last, 533);
    let planes = planes(&forms, last + 1);
    let rows = echelon(P, last + 1, Some(P.into()));
    assert_eq!(rows.len(), 4);
    let half = |i: usize, n: usize| i128::from((planes[i][n] - planes[2][n]) / 2);
    // E₈ summed ten times, and its first three counts exactly.
    let counts = power(&e4(4, None), 10, None);
    assert_eq!(counts[1..], [2_400, 2_613_600, 1_705_603_200]);
    assert_ne!(counts[3] % i128::from(P), 0);
    let sum = power(&e4(last + 1, Some(P.into())), 10, Some(P.into()));
    for n in 0..=last {
        // The part that does reduce to plane forms, as at 47 and 71.
        assert_eq!(rows[0][n], residue(planes[2][n], P), "q^{n}");
        assert_eq!(rows[1][n], half(0, n).rem_euclid(P.into()), "q^{n}");
        assert_eq!(rows[2][n], half(1, n).rem_euclid(P.into()), "q^{n}");
        // The plane forms read the counts at squared length two and four.
        // The count at six rides on the third cusp form.
        let read = i128::from(planes[2][n]) + counts[1] * half(0, n) + counts[2] * half(1, n);
        assert_eq!(
            sum[n],
            (read + counts[3] * rows[3][n]).rem_euclid(P.into()),
            "norm {}",
            2 * n
        );
    }
    // That cusp form starts at q³. The two halved differences start at q
    // and q², so a combination of them with neither term is zero.
    assert_eq!(rows[3][..4], [0, 0, 0, 1]);
    assert_eq!(
        [half(0, 1), half(0, 2), half(1, 1), half(1, 2)],
        [1, 0, 0, 1]
    );
    // The series with no term below q⁴ still reduces to the last form.
    assert_eq!(echelon(P, 5, None)[0], [1, 0, 0, 0, 1_250_172_000]);
    assert_eq!(1_250_172_000 % P, 2);
}

/// A prime, its classes in the order 1, g, g², … for g the class of the
/// form with least value two, the law of a character sum at a prime taken
/// by a later class (highest power first), and the primes below 400 taken
/// by no form, by the first form, and by a later one.
type Characters<'a> = (usize, &'a [[i64; 3]], &'a [f64], [usize; 3]);

#[test]
fn class_characters_carry_golden_at_47_and_the_two_clock_roots_at_71() {
    const LEN: usize = 400;
    fn common(a: usize, b: usize) -> usize {
        if b == 0 { a } else { common(b, a % b) }
    }
    let cases: [Characters; 2] = [
        (
            47,
            &[[1, 1, 12], [2, 1, 6], [3, 1, 4]],
            &[1.0, 1.0, -1.0],
            [40, 4, 33],
        ),
        (
            71,
            &[[1, 1, 18], [2, 1, 9], [4, 3, 5], [3, 1, 6]],
            &[1.0, 1.0, -2.0, -1.0],
            [41, 2, 34],
        ),
    ];
    for (p, powers, law, tally) in cases {
        let classes = 2 * powers.len() - 1;
        let planes = planes(powers, LEN);
        for character in 1..powers.len() {
            let turn = std::f64::consts::TAU * character as f64 / classes as f64;
            // Half the count of each class times the character's value
            // there; a class and its inverse share a form.
            let sum: Vec<f64> = (0..LEN)
                .map(|n| {
                    planes.iter().enumerate().fold(0.0, |sum, (j, plane)| {
                        let weight = if j == 0 { 0.5 } else { (turn * j as f64).cos() };
                        sum + weight * plane[n] as f64
                    })
                })
                .collect();
            // The order of the classes is right exactly when the sums
            // multiply over coprime indices.
            assert!((sum[1] - 1.0).abs() < 1e-9);
            for r in 2..LEN {
                for s in (r + 1..LEN).take_while(|s| r * s < LEN) {
                    if common(r, s) == 1 {
                        assert!(
                            (sum[r * s] - sum[r] * sum[s]).abs() < 1e-9,
                            "{p}: character {character}, {r}·{s}"
                        );
                    }
                }
            }
            let mut kinds = [0; 3];
            for prime in (2..LEN).filter(|&n| is_prime(n) && n != p) {
                let value = sum[prime];
                let kind = if planes.iter().all(|plane| plane[prime] == 0) {
                    0
                } else if planes[0][prime] != 0 {
                    1
                } else {
                    2
                };
                kinds[kind] += 1;
                let miss = match kind {
                    0 => value,
                    1 => value - 2.0,
                    _ => law.iter().fold(0.0, |sum, term| sum * value + term),
                };
                assert!(miss.abs() < 1e-9, "{p}: character {character}, {prime}");
            }
            assert_eq!(kinds, tally, "{p}");
        }
    }
}

#[test]
fn extremal_residues_and_largest_plane_minima_below_200() {
    let mut columns = Vec::new();
    for p in (7_usize..200).step_by(8).filter(|&p| is_prime(p)) {
        let first = (p + 1) / 24 + 1;
        let p = p as i64;
        let largest = reduced_forms(p).into_iter().map(|f| f[0]).max().unwrap();
        let coefficient = echelon(p, first + 1, None)[0][first];
        match p {
            103 => assert_eq!(coefficient, 91_508_901_120),
            127 => assert_eq!(coefficient, 6_445_658_419_200),
            _ => {}
        }
        columns.push((p, first, largest, coefficient.rem_euclid(p.into())));
    }
    assert_eq!(
        columns,
        [
            (7, 1, 1, 2),
            (23, 2, 2, 2),
            (31, 2, 2, 2),
            (47, 3, 3, 2),
            (71, 4, 4, 2),
            (79, 4, 4, 2),
            (103, 5, 4, 21),
            (127, 6, 4, 27),
            (151, 7, 5, 1),
            (167, 8, 6, 24),
            (191, 9, 6, 63),
            (199, 9, 7, 198),
        ]
    );
}

#[test]
fn cited_symmetry_orders_hold_the_turn_only_where_stated() {
    let sl2 = |q: u64| q * (q * q - 1);

    // Rank 8: |B4|/8 * |B2|/4 * |B4|/8 * |B6|/12 with |B2|, |B4|, |B6| = 1/6, 1/30, 1/42.
    let e8 = 2_u64.pow(14) * 3_u64.pow(5) * 25 * 7;
    assert_eq!(e8, 696_729_600);
    assert_eq!((8 * 30) * (4 * 6) * (8 * 30) * (12 * 42), e8);

    // Rank, cited order, the same order from its group or its printed factors, turn.
    let rows = [
        (
            24,
            8_315_553_613_086_720_000,
            2_u64.pow(22) * 3_u64.pow(9) * 625 * 49 * 11 * 13 * 23,
            true,
        ),
        (
            32,
            48_126_558_103_142_400,
            2_u64.pow(31) * 243 * 25 * 7 * 17 * 31,
            true,
        ),
        (32, 1_509_949_440, 2_u64.pow(25) * 9 * 5, false),
        (48, 72_864, 32 * 9 * 11 * 23, false),
        (48, 103_776, sl2(47), true),
        (48, 524_160, sl2(13) * sl2(5) / 2 * 4, false),
        (48, 1_200, 16 * 3 * 25, false),
        (72, 5_241_600, sl2(25) * (sl2(7) / 2) * 2, false),
        (80, 4_470_681_600, 2_u64.pow(12) * 81 * 25 * 49 * 11, false),
        (80, 492_960, sl2(79), true),
    ];
    for (rank, cited, built, turn) in rows {
        assert_eq!(cited, built, "rank {rank}");
        assert_eq!(cited % (rank - 1) == 0, turn, "rank {rank}, order {cited}");
    }

    // The printed name of the first rank-48 group gives twice its printed order.
    let named = sl2(23) * 6 * 2;
    assert_eq!(named, 2 * 72_864);
    assert_ne!(named % 47, 0);
}
