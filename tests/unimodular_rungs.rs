//! Which rungs of the plastic ladder can act on an even unimodular lattice.
//! A rung is named here by its rank `n`, as `E_n` is: the star
//! `T(1, 2, n − 4)`, rung `n − 4` of `StarLadder::new(1, 2)`. A rung's
//! characteristic polynomial is a product of cyclotomic laws and one
//! Salem factor. The factor's degree and its values at 1 and −1 follow from
//! the rank, and the classical criterion reads nothing else. Beside
//! that verdict three lattices are built: the Salem part of a rung's own root
//! lattice, which is glued to the cyclotomic part; an even unimodular lattice
//! for rung twelve's stretch; and one for the whole lap at rung nine plus an
//! odd square. The glue is then measured at rung twelve, and at rung eighteen
//! the Salem part is read inside the whole lap's unimodular lattice.

use morph::experimental::{
    cartan::{Cartan, determinant},
    star::{
        StarLadder,
        plastic::{SalemFactor, lap_acts_on_even_unimodular},
    },
};

type Law = Vec<i64>;

/// The cyclotomic laws a rung can carry, lowest power first: Φ₂, Φ₃, Φ₅, Φ₈,
/// Φ₁₂, Φ₁₈ and Φ₃₀. Which ranks carry them is [`SalemFactor::of_rank`]'s
/// reading; here they are only tried by exact division.
const TURNS: [&[i64]; 7] = [
    &[1, 1],
    &[1, 1, 1],
    &[1, 1, 1, 1, 1],
    &[1, 0, 0, 0, 1],
    &[1, 0, -1, 0, 1],
    &[1, 0, 0, -1, 0, 0, 1],
    &[1, 1, 0, -1, -1, -1, 0, 1, 1],
];

fn value(law: &[i64], x: i64) -> i64 {
    law.iter().rev().fold(0, |sum, c| sum * x + c)
}

fn times(a: &[i64], b: &[i64]) -> Law {
    let mut product = vec![0; a.len() + b.len() - 1];
    for (i, x) in a.iter().enumerate() {
        for (j, y) in b.iter().enumerate() {
            product[i + j] += x * y;
        }
    }
    product
}

/// Quotient and remainder of `a` by a monic law.
fn division(a: &[i64], monic: &[i64]) -> (Law, Law) {
    let degree = monic.len() - 1;
    let mut rest = a.to_vec();
    let mut quotient = vec![0; rest.len().saturating_sub(degree)];
    for k in (0..quotient.len()).rev() {
        quotient[k] = rest[k + degree];
        for (i, m) in monic.iter().enumerate() {
            rest[k + i] -= quotient[k] * m;
        }
    }
    rest.truncate(degree);
    (quotient, rest)
}

/// The rung's law `(x^(n−2)·(x³ − x − 1) + x³ + x² − 1)/(x − 1)` as its
/// cyclotomic part and its Salem factor, by exact division.
fn split(n: usize) -> [Law; 2] {
    let mut numerator = vec![0; n + 2];
    for (i, (forward, reciprocal)) in [(-1, -1), (-1, 0), (0, 1), (1, 1)].into_iter().enumerate() {
        numerator[n - 2 + i] += forward;
        numerator[i] += reciprocal;
    }
    let (mut salem, _) = division(&numerator, &[-1, 1]);
    let mut turning = vec![1];
    for turn in TURNS {
        let (quotient, rest) = division(&salem, turn);
        if rest.iter().all(|&r| r == 0) {
            salem = quotient;
            turning = times(&turning, turn);
        }
    }
    [turning, salem]
}

fn is_square(value: i64) -> bool {
    value.unsigned_abs().isqrt().pow(2) == value.unsigned_abs()
}

/// One lap `s₀ s₁ ⋯ s_(n−1)` of the rung's reflections, the last applied
/// first.
fn lap(cartan: &Cartan, w: &mut [i64]) {
    for node in (0..cartan.rank()).rev() {
        cartan.reflect(w, node).unwrap();
    }
}

/// `law(C)·w` for the lap `C`.
fn applied(cartan: &Cartan, law: &[i64], w: &[i64]) -> Vec<i64> {
    let mut sum = vec![0; w.len()];
    for coefficient in law.iter().rev() {
        lap(cartan, &mut sum);
        for (s, x) in sum.iter_mut().zip(w) {
            *s += coefficient * x;
        }
    }
    sum
}

fn pairing(cartan: &Cartan, a: &[i64], b: &[i64]) -> i64 {
    let across = |row: &Vec<i64>| row.iter().zip(b).map(|(r, y)| r * y).sum::<i64>();
    cartan
        .rows()
        .iter()
        .zip(a)
        .map(|(row, x)| x * across(row))
        .sum()
}

/// The pairings of `w` with its first `count` laps. The lap keeps the form,
/// so these fill the Gram matrix of those laps along its diagonals.
fn lags(cartan: &Cartan, w: &[i64], count: usize) -> Vec<i64> {
    let mut moved = w.to_vec();
    (0..count)
        .map(|_| {
            let lag = pairing(cartan, w, &moved);
            lap(cartan, &mut moved);
            lag
        })
        .collect()
}

/// `w` and its next laps, `count` vectors in all.
fn laps(cartan: &Cartan, w: &[i64], count: usize) -> Vec<Vec<i64>> {
    let mut moved = w.to_vec();
    (0..count)
        .map(|_| {
            let now = moved.clone();
            lap(cartan, &mut moved);
            now
        })
        .collect()
}

/// The affine rung's marks 2, 4, 6, 5, 4, … continued down the long arm
/// past zero, with 3 on the branch leaf.
fn marks(n: usize) -> Vec<i64> {
    let mut marks: Vec<i64> = (0..n as i64 - 1)
        .map(|i| if i < 3 { 2 * i + 2 } else { 8 - i })
        .collect();
    marks.push(3);
    marks
}

/// Twice the half-vector of rung twelve, in root coordinates with the
/// branch leaf last.
const DOUBLED: [i64; 12] = [0, 1, 2, 2, 1, 2, 2, 1, 0, 0, 1, 0];

/// The determinant of the Gram matrix holding `lags[|i − j|]`.
fn gram_determinant(lags: &[i64]) -> i64 {
    let size = lags.len();
    let gram: Vec<Vec<i64>> = (0..size)
        .map(|i| (0..size).map(|j| lags[i.abs_diff(j)]).collect())
        .collect();
    determinant(&gram).unwrap()
}

/// The resultant of a law with a monic one, up to sign: the determinant of
/// multiplying by the law on polynomials modulo the monic one.
fn resultant(law: &[i64], monic: &[i64]) -> i64 {
    let degree = monic.len() - 1;
    let mut power = law.to_vec();
    let rows: Vec<Vec<i64>> = (0..degree)
        .map(|_| {
            let (_, mut rest) = division(&power, monic);
            rest.resize(degree, 0);
            power = [&[0][..], &rest].concat();
            rest
        })
        .collect();
    determinant(&rows).unwrap()
}

#[test]
fn two_values_of_the_salem_factor_decide_twenty_one_rungs_through_400() {
    assert_eq!((0..10).find_map(SalemFactor::of_rank), None);
    #[cfg(target_pointer_width = "64")]
    {
        let n = 1usize << 63;
        let read = SalemFactor::of_rank(n).unwrap(); // Φ₃₀ only
        assert_eq!(
            (read.degree, read.at_one, read.at_minus_one),
            (n - 8, i64::MIN + 9, 1)
        );
        let read = SalemFactor::of_rank(usize::MAX).unwrap(); // Φ₂ and Φ₃
        assert_eq!(
            (read.degree, read.at_one, read.at_minus_one),
            (usize::MAX - 3, -3_074_457_345_618_258_601, i64::MAX)
        );
        assert_eq!(SalemFactor::of_rank(n + 12), None); // 9 − (n + 12) < i64::MIN, no divisor at 1
    }
    let mut passing = Vec::new();
    let mut unramified = Vec::new();
    let ladder = StarLadder::new(1, 2).unwrap();
    for n in 10..=400 {
        let read = SalemFactor::of_rank(n).unwrap();
        let values = [read.at_one, read.at_minus_one];
        let [turning, salem] = split(n);
        let law = ladder.rung((n - 4) as u32).unwrap();
        assert_eq!(law, times(&turning, &salem), "rank {n}");
        assert_eq!(
            (salem.len() - 1, [value(&salem, 1), value(&salem, -1)]),
            (read.degree, values),
            "rung {n}"
        );
        // A Salem law is negative at 1 and positive at −1, so the signed
        // product is a square only when half the degree is odd.
        assert!(values[0] < 0 && values[1] > 0, "rung {n}");
        let squares = values.into_iter().all(is_square);
        assert_eq!(
            read.acts_on_even_unimodular(),
            squares && read.degree % 4 == 2
        );
        // On an even rung two square values force that degree.
        assert!(n % 2 == 1 || !squares || read.degree % 4 == 2, "rung {n}");
        if read.acts_on_even_unimodular() {
            passing.push(n);
            if values == [-1, 1] {
                unramified.push(n);
            }
        }
    }
    assert_eq!(
        passing,
        [
            10, 12, 14, 19, 24, 33, 36, 58, 129, 130, 134, 144, 156, 178, 252, 254, 298, 370, 372,
            384, 393
        ]
    );
    assert_eq!(unramified, [10, 12, 14, 24]);
}

#[test]
fn odd_pell_rungs_match_the_endpoint_screen() {
    let limit = 1_000_000;
    let mut predicted = Vec::new();
    for (s, mut u, mut next, period, residues, degree) in [
        (2, 2, 4, 3, 0b110, 2),
        (9, 2, 18, 2, 0b10, 0),
        (9, 3, 47, 2, 0b01, 2),
        (9, 7, 123, 2, 0b10, 2),
        (4, 2, 8, 1, 0b1, 2),
    ] {
        for j in 0.. {
            let n = 1 + 2 * u * u;
            if n > limit {
                break;
            }
            if n > 9 && residues & (1 << (j % period)) != 0 {
                predicted.push((n, degree));
            }
            (u, next) = (next, 2 * s * next - u);
        }
    }
    predicted.sort_unstable();
    let actual: Vec<_> = (11..=limit)
        .step_by(2)
        .filter_map(|n| {
            let read = SalemFactor::of_rank(n).unwrap();
            [read.at_one, read.at_minus_one]
                .into_iter()
                .all(is_square)
                .then_some((n, read.degree % 4))
        })
        .collect();
    assert_eq!(predicted, actual);
    assert_eq!(actual.iter().filter(|(_, degree)| *degree == 2).count(), 8);
    assert_eq!(
        actual
            .iter()
            .filter(|(_, degree)| *degree == 0)
            .copied()
            .collect::<Vec<_>>(),
        [(649, 0)]
    );
}

#[test]
fn rung_649_is_the_first_with_two_square_values_and_the_wrong_degree() {
    // One unit value is not enough: rung eleven reads −1 and 5.
    let eleven = SalemFactor::of_rank(11).unwrap();
    assert_eq!(
        (eleven.degree, eleven.at_one, eleven.at_minus_one),
        (10, -1, 5)
    );
    assert!(!eleven.acts_on_even_unimodular());
    let wrong = |n: &usize| {
        let read = SalemFactor::of_rank(*n).unwrap();
        is_square(read.at_one) && is_square(read.at_minus_one) && read.degree.is_multiple_of(4)
    };
    assert_eq!((10..=1000).find(wrong), Some(649));
    assert!(!SalemFactor::of_rank(649).unwrap().acts_on_even_unimodular());
    let [_, salem] = split(649);
    assert_eq!(
        (salem.len() - 1, [value(&salem, 1), value(&salem, -1)]),
        (644, [-64, 324])
    );
}

#[test]
fn inside_its_own_root_lattice_the_salem_part_is_glued_to_the_cyclotomic_part() {
    let mut unramified = Vec::new();
    for n in 11..=24 {
        let cartan = Cartan::e_series(n).unwrap();
        let [turning, salem] = split(n);
        // The laps of the long arm's tip are a basis of the root lattice:
        // their Gram determinant is the lattice's own. So the lattice is the
        // polynomials modulo the rung's law, and the vectors the Salem factor
        // kills are exactly the cyclotomic part applied to the lattice.
        let mut tip = vec![0; n];
        tip[n - 2] = 1;
        assert_eq!(gram_determinant(&lags(&cartan, &tip, n)), 9 - n as i64);
        let part = applied(&cartan, &turning, &tip);
        assert!(applied(&cartan, &salem, &part).iter().all(|&x| x == 0));
        let found = gram_determinant(&lags(&cartan, &part, salem.len() - 1));
        let read = SalemFactor::of_rank(n).unwrap();
        let [at_one, at_minus_one] = [read.at_one, read.at_minus_one];
        let glue = resultant(&turning, &salem);
        assert_eq!(found.abs(), (at_one * glue).abs(), "rung {n}");
        if [at_one, at_minus_one] == [-1, 1] {
            unramified.push((n, found));
        }
    }
    assert_eq!(unramified, [(12, -16), (14, -121), (24, -53824)]);
}

#[test]
fn ten_laps_of_one_half_vector_span_an_even_unimodular_lattice_for_rung_twelves_stretch() {
    let cartan = Cartan::e_series(12).unwrap();
    let [_, salem] = split(12);
    // The Salem factor kills the half-vector and is monic, so its laps beyond
    // the tenth are whole combinations of the first ten: the lap keeps their
    // span.
    assert!(applied(&cartan, &salem, &DOUBLED).iter().all(|&x| x == 0));
    let doubled_lags = lags(&cartan, &DOUBLED, 10);
    assert!(doubled_lags.iter().all(|lag| lag % 4 == 0));
    let quartered: Vec<i64> = doubled_lags.iter().map(|lag| lag / 4).collect();
    // Whole pairings and an even square: an even lattice. Determinant −1.
    assert_eq!(quartered, [2, -1, 0, -1, 1, 0, -1, 0, 0, 1]);
    assert_eq!(gram_determinant(&quartered), -1);
}

#[test]
fn at_rung_nine_plus_an_odd_square_the_whole_lap_keeps_an_even_unimodular_lattice() {
    for (step, even) in [(3, true), (5, true), (7, true), (2, false), (4, false)] {
        let square = step * step;
        let n = 9 + square as usize;
        let cartan = Cartan::e_series(n).unwrap();
        let marks = marks(n);
        // They pair to zero with every simple root but the tip, and to
        // `9 − n` there. So the marks over `step` pair wholly with the root
        // lattice; one mark is 1, so no smaller multiple of that vector is
        // in the lattice, and adjoining it divides the determinant by
        // `step²`, to −1.
        for node in 0..n {
            let mut root = vec![0; n];
            root[node] = 1;
            let expected = if node == n - 2 { -square } else { 0 };
            assert_eq!(pairing(&cartan, &root, &marks), expected, "rung {n}");
        }
        assert!(marks.contains(&1));
        // Its square is `step² − 1`: even exactly for an odd step.
        assert_eq!(pairing(&cartan, &marks, &marks), square * (square - 1));
        assert_eq!((square - 1) % 2 == 0, even);
        assert_eq!(lap_acts_on_even_unimodular(n), even, "rung {n}");
        // The lap moves it by a vector of the root lattice.
        let mut moved = marks.clone();
        lap(&cartan, &mut moved);
        assert!(moved.iter().zip(&marks).all(|(a, b)| (a - b) % step == 0));
    }
    // From the rung number alone: rung eight is its own lattice, then nine
    // plus the odd squares. Rungs 12 and 18 are opposite controls.
    let kept: Vec<usize> = (0..=130)
        .filter(|&n| lap_acts_on_even_unimodular(n))
        .collect();
    assert_eq!(kept, [8, 10, 18, 34, 58, 90, 130]);
    let factor = |n| SalemFactor::of_rank(n).unwrap().acts_on_even_unimodular();
    assert!(factor(12) && !lap_acts_on_even_unimodular(12));
    assert!(!factor(18) && lap_acts_on_even_unimodular(18));
}

#[test]
fn at_rung_twelve_the_two_parts_are_glued_by_two_cyclic_groups_of_order_four() {
    let n = 12;
    let cartan = Cartan::e_series(n).unwrap();
    let [turning, salem] = split(n);
    assert_eq!(turning, [1, 1, 1]);
    let mut tip = vec![0; n];
    tip[n - 2] = 1;
    // Each part is the other factor applied to the lattice, and the laps of
    // the tip's image are its basis.
    let turning_part = laps(&cartan, &applied(&cartan, &salem, &tip), 2);
    let salem_part = laps(&cartan, &applied(&cartan, &turning, &tip), 10);
    // The index of their sum, in root coordinates and again from the forms:
    // 48 · (−16) = (−3) · 16².
    let together = [turning_part.clone(), salem_part.clone()].concat();
    assert_eq!(determinant(&together).unwrap().abs(), 16);
    let forms = [(&turning_part, 2), (&salem_part, 10)]
        .map(|(part, rank)| gram_determinant(&lags(&cartan, &part[0], rank)));
    assert_eq!(forms, [48, -16]);
    assert_eq!(forms[0] * forms[1], (9 - n as i64) * 16 * 16);
    // Four times the tip splits: −x·S + b·Φ₃ = 4 with a whole b. The tip and
    // its lap generate the quotient, because Φ₃ of the lap sends the tip
    // into the Salem part. Two generators of order dividing four and
    // sixteen classes: two cyclic groups of order four.
    let (b, rest) = division(&[&[4][..], &salem].concat(), &turning);
    assert_eq!(rest, [0, 0]);
    let mut split_tip: Vec<i64> = turning_part[1].iter().map(|x| -x).collect();
    for (coefficient, vector) in b.iter().zip(&salem_part) {
        for (sum, x) in split_tip.iter_mut().zip(vector) {
            *sum += coefficient * x;
        }
    }
    assert_eq!(split_tip, tip.iter().map(|x| 4 * x).collect::<Vec<_>>());
    // The sum is the ideal (Φ₃, S) = (Φ₃, 4): S leaves 4·(1 + x) modulo Φ₃,
    // where 1 + x is a unit. The lap multiplies the class a + b·x by x. It
    // has order three because Φ₃ divides x³ − 1, and it fixes only zero.
    assert_eq!(division(&salem, &turning).1, [4, 4]);
    let fixed = (0..16_i64).filter(|class| {
        let moved = times(&[-1, 1], &[class % 4, class / 4]);
        division(&moved, &turning).1.iter().all(|r| r % 4 == 0)
    });
    assert_eq!(fixed.collect::<Vec<_>>(), [0]);
    // The half-vector's lattice holds the Salem part with index four:
    // Φ₃(C)·tip = h − C²h + C⁶h − C⁸h.
    let halves = laps(&cartan, &DOUBLED, 10);
    let sum: Vec<i64> = (0..n)
        .map(|i| halves[0][i] - halves[2][i] + halves[6][i] - halves[8][i])
        .collect();
    assert_eq!(sum, salem_part[0].iter().map(|x| 2 * x).collect::<Vec<_>>());
}

#[test]
fn inside_rung_eighteens_unimodular_lattice_the_salem_part_keeps_the_factor_three() {
    let n = 18;
    let cartan = Cartan::e_series(n).unwrap();
    let [turning, salem] = split(n);
    let read = SalemFactor::of_rank(n).unwrap();
    assert_eq!([read.at_one, read.at_minus_one], [-3, 1]);
    // In the root lattice: −3 · 39².
    let mut tip = vec![0; n];
    tip[n - 2] = 1;
    let part = applied(&cartan, &turning, &tip);
    assert_eq!(gram_determinant(&lags(&cartan, &part, 12)), -3 * 39 * 39);
    // In the lattice with a third of the marks adjoined, the cyclotomic part
    // applied to the marks is nine times a lattice vector: it differs from
    // three times the marks by nine times a root-lattice vector.
    let marks = marks(n);
    let ninefold = applied(&cartan, &turning, &marks);
    assert!(
        ninefold
            .iter()
            .zip(&marks)
            .all(|(y, w)| (y - 3 * w) % 9 == 0)
    );
    // The Salem factor kills that vector. Its twelve laps pair wholly, with
    // an even square and determinant −3 · 13²: the class −3 modulo squares
    // is the same for every lattice in this space, so none is unimodular.
    assert!(applied(&cartan, &salem, &ninefold).iter().all(|&x| x == 0));
    let scaled = lags(&cartan, &ninefold, 12);
    assert!(scaled.iter().all(|lag| lag % 81 == 0));
    let whole: Vec<i64> = scaled.iter().map(|lag| lag / 81).collect();
    assert_eq!(whole, [4, 1, -3, -3, 0, 1, 0, -1, -1, -1, -2, -4]);
    assert_eq!(gram_determinant(&whole), -3 * 13 * 13);
}
