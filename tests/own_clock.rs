//! A law's own second clock on its own gaps. Lay dots by the turn of a law's
//! root `θ` and size each by a second clock of rate `1/f′(θ)`. Across the
//! gaps where the turn nearly returns, the impulse sequence of the law, that
//! clock moves by a whole multiple of one over the law's discriminant, up to
//! an error that shrinks. For golden the multiples are the Lucas numbers
//! modulo 5; for plastic they run through all 22 nonzero classes modulo 23.
//! The math sheet is `docs/math/pump/unified.md`.

use morph::experimental::unified::{ExactTurn, UnifiedLaw};

/// A monic whole-number law with one root above one and the rest inside the
/// unit circle.
struct Law {
    name: &'static str,
    /// `x^n = lower[0] + lower[1]·x + … + lower[n − 1]·x^(n − 1)`.
    lower: &'static [i128],
    /// Whole coefficients of `c` with `f′·c = count` modulo the law.
    cofactor: &'static [i128],
    /// The size of the law's discriminant.
    count: i128,
    /// The root above one.
    root: f64,
}

/// The coefficients `[a, b]` of `x³ + a·x² + b·x − 1` for plastic,
/// supergolden and supersilver.
const CUBICS: [(&str, [i32; 2]); 3] = [
    ("plastic", [0, -1]),
    ("supergolden", [-1, 0]),
    ("supersilver", [-2, 0]),
];

fn rest(coefficients: [i32; 2]) -> f64 {
    let [a, b] = coefficients.map(f64::from);
    UnifiedLaw::new(a, b).unwrap().rest().unwrap().root
}

fn laws() -> [Law; 5] {
    let cubic = |index: usize, lower, cofactor, count| Law {
        name: CUBICS[index].0,
        lower,
        cofactor,
        count,
        root: rest(CUBICS[index].1),
    };
    [
        Law {
            name: "golden",
            lower: &[1, 1],
            cofactor: &[-1, 2],
            count: 5,
            root: f64::midpoint(1.0, 5.0_f64.sqrt()),
        },
        Law {
            name: "silver",
            lower: &[1, 2],
            cofactor: &[-2, 2],
            count: 8,
            root: 1.0 + 2.0_f64.sqrt(),
        },
        cubic(0, &[1, 1, 0], &[4, 9, -6], 23),
        cubic(1, &[1, 0, 1], &[-3, 11, -2], 31),
        cubic(2, &[1, 0, 2], &[-6, 25, -8], 59),
    ]
}

/// The product of two whole numbers of the law, each by its coefficients on
/// `1, x, …, x^(n − 1)`.
fn times(lower: &[i128], a: &[i128], b: &[i128]) -> Vec<i128> {
    let n = lower.len();
    let mut wide = vec![0; 2 * n - 1];
    for (i, x) in a.iter().enumerate() {
        for (j, y) in b.iter().enumerate() {
            wide[i + j] += x * y;
        }
    }
    for degree in (n..2 * n - 1).rev() {
        let top = wide[degree];
        wide[degree] = 0;
        for (k, c) in lower.iter().enumerate() {
            wide[degree - n + k] += top * c;
        }
    }
    wide.truncate(n);
    wide
}

/// `f′(x)` as a whole number of the law.
fn slope(lower: &[i128]) -> Vec<i128> {
    let n = lower.len();
    let mut slope = vec![0; n];
    slope[n - 1] = n as i128;
    for (i, c) in lower.iter().enumerate().skip(1) {
        slope[i - 1] -= i as i128 * c;
    }
    slope
}

/// A whole number of the law read at a real `x`.
fn read(element: &[i128], x: f64) -> f64 {
    element.iter().rev().fold(0.0, |sum, &c| sum * x + c as f64)
}

/// The law's impulse sequence: `0, …, 0, 1`, then the law.
fn gaps(lower: &[i128], len: usize) -> Vec<i128> {
    let n = lower.len();
    let mut gaps = vec![0; n];
    gaps[n - 1] = 1;
    for k in n..len {
        let next = (0..n).map(|i| lower[i] * gaps[k - n + i]).sum();
        gaps.push(next);
    }
    gaps
}

/// `count · Tr(θ^k / f′(θ)²)` for each `k`, in whole numbers: the cofactor
/// read along the gaps.
fn classes(cofactor: &[i128], gaps: &[i128]) -> Vec<i128> {
    gaps.windows(cofactor.len())
        .map(|window| window.iter().zip(cofactor).map(|(g, c)| g * c).sum())
        .collect()
}

/// Distance to the nearest whole number.
fn apart(x: f64) -> f64 {
    (x - x.round()).abs()
}

/// The size of the law's other roots: they multiply with `θ` to one in size.
fn other(law: &Law) -> f64 {
    match law.lower.len() {
        2 => 1.0 / law.root,
        _ => 1.0 / law.root.sqrt(),
    }
}

/// How far the clock of `rate` is from each class after each gap, while the
/// gaps stay small enough for the division to keep nine places.
fn misses(law: &Law, rate: f64, shift: usize) -> Vec<f64> {
    let gaps = gaps(law.lower, 90);
    let classes = classes(law.cofactor, &gaps);
    gaps.iter()
        .zip(classes.iter().skip(shift))
        .take_while(|(gap, _)| **gap < 10_000_000)
        .map(|(&gap, &class)| apart(gap as f64 * rate - class as f64 / law.count as f64))
        .collect()
}

#[test]
fn every_address_has_an_own_clock_label_and_signed_remainders() {
    for law in laws() {
        let rate = 1.0 / read(&slope(law.lower), law.root);
        for i in 0..20_000 {
            let mut label = 0_i128;
            let mut remainder = 0.0;
            for (j, &c) in law.cofactor.iter().enumerate() {
                let turn = f64::from(i) * law.root.powi(j as i32);
                let nearest = turn.round();
                label += c * nearest as i128;
                remainder += c as f64 * (turn - nearest);
            }
            let phase = (label.rem_euclid(law.count) as f64 + remainder) / law.count as f64;
            assert!(
                apart(f64::from(i) * rate - phase) < 1e-9,
                "{} {i}",
                law.name
            );
        }
    }
}

#[test]
fn a_laws_own_clock_steps_its_gaps_by_whole_classes_of_its_discriminant() {
    for law in laws() {
        let n = law.lower.len();
        let mut count = vec![0; n];
        count[0] = law.count;
        assert_eq!(
            times(law.lower, &slope(law.lower), law.cofactor),
            count,
            "{}",
            law.name
        );
        let rate = 1.0 / read(&slope(law.lower), law.root);
        let misses = misses(&law, rate, 0);
        assert!(misses.len() > 15, "{}", law.name);
        for (k, miss) in misses.iter().enumerate() {
            let bound = 0.5 * other(&law).powi(k as i32) + 1e-8;
            assert!(*miss <= bound, "{} at {k}: {miss}", law.name);
        }
        assert!(*misses.last().unwrap() < 1e-4, "{}", law.name);
    }
    // The cubic laws are the library's, the count its exact discriminant,
    // and the own rate one over the root of Laguerre's radicand at the rest.
    for (law, (_, [a, b])) in laws()[2..].iter().zip(CUBICS) {
        assert_eq!(
            ExactTurn::new(a, b).unwrap().discriminant(),
            -law.count,
            "{}",
            law.name
        );
        let [h2, h1, h0] = UnifiedLaw::new(f64::from(a), f64::from(b))
            .unwrap()
            .hessian();
        let radicand = (h2 * law.root + h1) * law.root + h0;
        let slope = read(&slope(law.lower), law.root);
        assert!((radicand - slope * slope).abs() < 1e-12, "{}", law.name);
    }
}

#[test]
fn at_a_prime_count_the_classes_are_powers_of_the_double_root_and_never_zero() {
    // The law's double root modulo its count, and the period of the classes.
    let double = [
        Some((3, 4)),
        None,
        Some((10, 22)),
        Some((11, 30)),
        Some((21, 29)),
    ];
    for (law, double) in laws().iter().zip(double) {
        let classes = classes(law.cofactor, &gaps(law.lower, 80));
        let residues: Vec<i128> = classes.iter().map(|s| s.rem_euclid(law.count)).collect();
        let Some((root, period)) = double else {
            assert!(residues.chunks_exact(4).all(|four| four == [2, 2, 6, 6]));
            continue;
        };
        let at = |element: &[i128]| {
            element
                .iter()
                .rev()
                .fold(0, |sum, c| (sum * root + c).rem_euclid(law.count))
        };
        let n = law.lower.len();
        assert_eq!(
            at(law.lower),
            root.pow(n as u32) % law.count,
            "{}",
            law.name
        );
        assert_eq!(at(&slope(law.lower)), 0, "{}", law.name);
        assert_ne!(residues[0], 0, "{}", law.name);
        for pair in residues.windows(2) {
            assert_eq!(pair[1], pair[0] * root % law.count, "{}", law.name);
            assert_ne!(pair[1], 0, "{}", law.name);
        }
        let first = (1..).find(|&p| residues[p] == residues[0]).unwrap();
        assert_eq!(first, period, "{}", law.name);
    }
}

#[test]
fn reversing_a_cubic_law_moves_its_own_clock_one_gap_along() {
    for (law, (_, [a, b])) in laws()[2..].iter().zip(CUBICS) {
        // The reversed law's positive root is `1/θ`.
        let back = UnifiedLaw::new(f64::from(a), f64::from(b))
            .unwrap()
            .reversed();
        let [a, b] = back.coefficients();
        let low = back.rest().unwrap().root;
        assert!((low * law.root - 1.0).abs() < 1e-14, "{}", law.name);
        let reversed = 1.0 / ((3.0 * low + 2.0 * a) * low + b);
        let own = 1.0 / read(&slope(law.lower), law.root);
        assert!((reversed - law.root * own).abs() < 1e-13, "{}", law.name);
        let misses = misses(law, reversed, 1);
        for (k, miss) in misses.iter().enumerate() {
            let bound = 0.7 * other(law).powi(k as i32) + 1e-8;
            assert!(*miss <= bound, "{} at {k}: {miss}", law.name);
        }
    }
}

#[test]
fn the_forward_line_counts_59_31_27_23_and_5_and_its_golden_station_keeps_a_flicker() {
    let counts: Vec<i128> = (-2..=2)
        .map(|drive| ExactTurn::new(0, -drive).unwrap().discriminant().abs())
        .collect();
    assert_eq!(counts, [59, 31, 27, 23, 5]);
    // At charge 2 the law is (x + 1)(x² − x − 1). Its classes are still the
    // Lucas numbers modulo 5. The -1 root leaves an alternating term;
    // the other conjugate contributes a decaying correction.
    let golden_cubic = Law {
        name: "golden cubic",
        lower: &[1, 2, 0],
        cofactor: &[-16, -9, 12],
        count: 5,
        root: f64::midpoint(1.0, 5.0_f64.sqrt()),
    };
    let lower = golden_cubic.lower;
    assert_eq!(
        times(lower, &slope(lower), golden_cubic.cofactor),
        [5, 0, 0]
    );
    let lucas = classes(golden_cubic.cofactor, &gaps(lower, 40));
    assert!(
        lucas
            .chunks_exact(4)
            .all(|four| four.iter().map(|s| s.rem_euclid(5)).eq([2, 1, 3, 4]))
    );
    let rate = 1.0 / read(&slope(lower), golden_cubic.root);
    let misses = misses(&golden_cubic, rate, 0);
    assert!(misses.len() > 25);
    // First positive gap: g₂=1, s₂=8. Its miss is not the limiting rate.
    assert_eq!(lucas[2], 8);
    assert!((misses[2] - (0.6 - rate)).abs() < 1e-14);
    for miss in &misses[12..] {
        assert!((miss - rate).abs() < 1e-2, "{miss}");
    }
    assert!((misses.last().unwrap() - rate).abs() < 1e-6);
    // The two-clock law x³ + x² − 2x − 1 has two roots outside the unit
    // circle. Its count is 49 and its classes are multiples of 7, zero among
    // them.
    let (lower, cofactor) = ([1, 2, -1], [-21, 7, 14]);
    assert_eq!(ExactTurn::new(1, -2).unwrap().discriminant(), 49);
    assert_eq!(times(&lower, &slope(&lower), &cofactor), [49, 0, 0]);
    let sevens = classes(&cofactor, &gaps(&lower, 40));
    assert!(sevens.iter().all(|s| s % 7 == 0));
    assert!(sevens.iter().any(|s| s % 49 == 0));
}
