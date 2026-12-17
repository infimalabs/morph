use super::{Cartan, Poly, cyclotomics, gcd, mul, quotient};
use std::collections::{BTreeMap, BTreeSet};

/// Every star T(a, b, c) runs backward by the same leaf recursion. With
/// p₁ = a + 1, p₂ = b + 1 and long arm −(p + 1), its law is, up to sign and a
/// power of x, [p₁][p₂][p + 1] + x([p₁ − 1][p₂] + [p₁][p₂ − 1])[p]
/// − (1 + x)[p₁][p₂][p], where [n] = 1 + x + ⋯ + x^(n−1). Off the cyclotomic
/// brackets, its roots x = e^(2it) on the circle solve
/// cot p₁t + cot p₂t = cot t + cot pt. For a ≤ b ≤ 8 and 2 ≤ p ≤ 40 a rung
/// has a cyclotomic law exactly at the listed identities and E's two extra
/// rungs p = 9 and 14 (m = 8 and 13). This does not test Jordan blocks.
#[test]
fn every_star_run_backward_returns_where_a_cotangent_identity_holds() {
    let law = |arms: [usize; 3]| -> Poly {
        let law = Cartan::star(arms).unwrap().coxeter_law().unwrap();
        law.into_iter().map(i128::from).collect()
    };
    let closed = backward_star;
    let cyclotomic = cyclotomics(64);
    let finite = |q: &Poly| {
        let mut rest = q.clone();
        for factor in cyclotomic.values() {
            while let Some(next) = quotient(&rest, factor) {
                rest = next;
            }
        }
        rest == [1]
    };

    for a in 1..=8 {
        for b in a..=8 {
            let (p1, p2) = (a + 1, b + 1);
            // The leaf recursion x·C(c − 1) = (x + 1)C(c) − C(c + 1) from the
            // laws at arms 1 and 0, kept as Laurent polynomials: the
            // coefficient of x^e sits at index e + 64.
            let place = |p: Poly| -> Poly {
                let mut l = vec![0; 64];
                l.extend(p);
                l.resize(160, 0);
                l
            };
            let step = |upper: &Poly, lower: &Poly| -> Poly {
                (0..159)
                    .map(|e| lower[e] + lower[e + 1] - upper[e + 1])
                    .chain([0])
                    .collect()
            };
            let (upper, lower) = (place(law([a, b, 1])), place(law([a, b, 0])));
            // Arm −1, then arm −(p + 1) for each p.
            let (mut upper, mut lower) = (lower.clone(), step(&upper, &lower));
            for p in 1..=40 {
                (upper, lower) = (lower.clone(), step(&upper, &lower));
                assert_eq!(
                    normal(lower.clone()),
                    closed(p1, p2, p),
                    "T({a}, {b}, −{})",
                    p + 1
                );
            }

            let identity = |p: usize| identity_row(p1, p2, p);
            let returning: Vec<usize> = (2..=40).filter(|&p| finite(&closed(p1, p2, p))).collect();
            let expected: Vec<usize> = (2..=40)
                .filter(|&p| identity(p) || ((a, b) == (1, 2) && [9, 14].contains(&p)))
                .collect();
            assert_eq!(returning, expected, "T({a}, {b}, ·)");
        }
    }
}

/// [n] = 1 + x + ⋯ + x^(n−1).
fn bracket(n: usize) -> Poly {
    if n == 0 { vec![0] } else { vec![1; n] }
}

/// Drop zero coefficients at both ends and make the top one positive.
fn normal(mut p: Poly) -> Poly {
    while p.last() == Some(&0) {
        p.pop();
    }
    let Some(low) = p.iter().position(|&c| c != 0) else {
        return vec![0];
    };
    let sign = p.last().unwrap().signum();
    p[low..].iter().map(|&c| sign * c).collect()
}

/// a + s·b.
fn sum(a: &[i128], b: &[i128], s: i128) -> Poly {
    (0..a.len().max(b.len()))
        .map(|i| a.get(i).copied().unwrap_or(0) + s * b.get(i).copied().unwrap_or(0))
        .collect()
}

/// The normalized law of the star with short arms of p₁ and p₂ nodes, counting
/// the hub, run backward to long arm −(p + 1).
pub(super) fn backward_star(p1: usize, p2: usize, p: usize) -> Poly {
    let both = mul(&bracket(p1), &bracket(p2));
    let shorter = sum(
        &mul(&bracket(p1 - 1), &bracket(p2)),
        &mul(&bracket(p1), &bracket(p2 - 1)),
        1,
    );
    let lifted = mul(&[0, 1], &mul(&shorter, &bracket(p)));
    let first = sum(&mul(&both, &bracket(p + 1)), &lifted, 1);
    normal(sum(&first, &mul(&[1, 1], &mul(&both, &bracket(p))), -1))
}

/// X³ times the backward law: two binomial triples with one sum,
/// (x^p₁ − 1)(x^p₂ − 1)(x^(p+1) − 1) − (x − 1)(x^p − 1)(x^(p₁+p₂) − 1).
pub(super) fn triples(p1: usize, p2: usize, p: usize) -> Poly {
    let binomial = |n: usize| {
        let mut b = vec![0; n + 1];
        (b[0], b[n]) = (-1, 1);
        b
    };
    let three = |a, b, c| mul(&mul(&binomial(a), &binomial(b)), &binomial(c));
    sum(&three(p1, p2, p + 1), &three(1, p, p1 + p2), -1)
}

#[test]
fn every_star_with_a_unit_parameter_has_an_exact_boundary_law() {
    for b in 1_usize..=32 {
        for p in 1_usize..=32 {
            let expected = bracket(b.abs_diff(p));
            assert_eq!(backward_star(1, b, p), expected);
            assert_eq!(backward_star(b, 1, p), expected);
        }
        for a in 2..=b {
            assert_eq!(backward_star(a, b, 1).last(), Some(&2));
        }
    }
}

#[test]
fn every_star_root_of_order_prime_to_the_arms_lies_on_a_diagonal_or_zeroes_both_triples() {
    let cube: Poly = vec![-1, 3, -3, 1];
    for p1 in 1..=12 {
        for p2 in 1..=12 {
            for p in 1..=12 {
                let law = mul(&cube, &backward_star(p1, p2, p));
                assert_eq!(
                    normal(triples(p1, p2, p)),
                    normal(law),
                    "T({p1}, {p2}, {p})"
                );
            }
        }
    }
    // Φₙ is prime to x − 1, so it divides the law exactly when it divides the
    // triples' difference, which depends only on the exponents modulo n.
    for (&n, phi) in cyclotomics(40).range(3..=40) {
        let units: Vec<usize> = (1..n).filter(|&r| gcd(r as i128, n as i128) == 1).collect();
        for (i, &r1) in units.iter().enumerate() {
            for &r2 in &units[i..] {
                for &r in &units {
                    let mut folded = vec![0; n];
                    for (e, c) in triples(r1, r2, r).into_iter().enumerate() {
                        folded[e % n] += c;
                    }
                    let mut diagonal = [1, r];
                    diagonal.sort_unstable();
                    let both = (r + 1) % n == 0 && (r1 + r2) % n == 0;
                    assert_eq!(
                        quotient(&folded, phi).is_some(),
                        both || diagonal == [r1, r2],
                        "Φ_{n} at residues ({r1}, {r2}, {r})"
                    );
                }
            }
        }
    }
}

/// Φₙ alone: xⁿ − 1 divided by Φ_d for each proper divisor d of n.
fn cyclotomic(n: usize) -> Poly {
    let mut found: BTreeMap<usize, Poly> = BTreeMap::new();
    for m in (1..=n).filter(|&m| n.is_multiple_of(m)) {
        let mut p: Poly = vec![0; m + 1];
        (p[0], p[m]) = (-1, 1);
        for (&d, factor) in &found {
            if m.is_multiple_of(d) {
                p = quotient(&p, factor).unwrap();
            }
        }
        found.insert(m, p);
    }
    found.remove(&n).unwrap()
}

/// Every partition of n elements, as one block label per element.
fn set_partitions(n: usize) -> Vec<Vec<usize>> {
    let mut all = vec![vec![]];
    for _ in 0..n {
        all = all
            .into_iter()
            .flat_map(|labels: Vec<usize>| {
                let blocks = labels.iter().max().map_or(0, |&m| m + 1);
                (0..=blocks).map(move |b| [labels.as_slice(), &[b]].concat())
            })
            .collect();
    }
    all
}

/// The gcd of all k × k minors of rows with four columns.
fn minor_gcd(rows: &[[i128; 4]], k: usize) -> i128 {
    // Expand along the first chosen row; `columns` marks the ones still free.
    fn minor(rows: &[[i128; 4]], chosen: u32, columns: u32) -> i128 {
        if chosen == 0 {
            return 1;
        }
        let (top, rest) = (chosen.trailing_zeros() as usize, chosen & (chosen - 1));
        let mut sign = 1;
        let mut total = 0;
        for j in (0..4).filter(|j| columns >> j & 1 == 1) {
            total += sign * rows[top][j] * minor(rows, rest, columns & !(1 << j));
            sign = -sign;
        }
        total
    }
    let mut g = 0;
    for r in (0_u32..1 << rows.len()).filter(|r| r.count_ones() as usize == k) {
        for c in (0_u32..16).filter(|c| c.count_ones() as usize == k) {
            g = gcd(g, minor(rows, r, c));
            if g == 1 {
                return 1;
            }
        }
    }
    g
}

/// Whether a sorted quadruple of nonzero residues modulo n splits into
/// antipodal pairs or doubles: {x, x + n/2, −2x, −2x}.
fn known_quadruple(n: usize, q: [usize; 4]) -> bool {
    let antipodal = |i: usize, j: usize| q[i] + q[j] == n;
    let paired = (antipodal(0, 1) && antipodal(2, 3))
        || (antipodal(0, 2) && antipodal(1, 3))
        || (antipodal(0, 3) && antipodal(1, 2));
    let doubled = n.is_multiple_of(2)
        && q.iter().any(|&x| {
            let twice = (2 * n - 2 * x) % n;
            let mut d = [x, (x + n / 2) % n, twice, twice];
            d.sort_unstable();
            d == q
        });
    paired || doubled
}

/// Whether the cotangents at πr/n sum to zero over a quadruple of nonzero
/// residues, exactly. With ζ = e^(2πi/n), i·cot(πr/n) = −(ζʳ + 1)/(ζʳ − 1);
/// clearing the four denominators leaves a polynomial to test against Φₙ.
fn cotangents_vanish(n: usize, q: [usize; 4], phi: &[i128]) -> bool {
    let mut folded = vec![0; n];
    for (i, &r) in q.iter().enumerate() {
        let mut terms = vec![(r, 1), (0, 1)];
        for (j, &s) in q.iter().enumerate() {
            if j != i {
                terms = terms
                    .iter()
                    .flat_map(|&(e, c)| [((e + s) % n, c), (e, -c)])
                    .collect();
            }
        }
        for (e, c) in terms {
            folded[e] += c;
        }
    }
    quotient(&folded, phi).is_some()
}

/// Image of (ζʳ + 1)/(ζʳ − 1) in a prime field, indexed by r−1.
/// A zero sum in Q(ζ) must still be zero here; the converse needs exact division.
fn cotangent_residues(n: usize) -> Vec<u64> {
    // All replay levels divide 25200. P < 2³² keeps residue products in u64.
    assert!((2..=COT_PRIME.isqrt()).all(|d| !COT_PRIME.is_multiple_of(d)));
    assert!(n >= 2 && 25_200_usize.is_multiple_of(n));
    let power = |mut a: u64, mut e: u64| {
        let mut result = 1;
        while e != 0 {
            if e & 1 != 0 {
                result = result * a % COT_PRIME;
            }
            a = a * a % COT_PRIME;
            e >>= 1;
        }
        result
    };
    let z = power(3_383_838_633, 25_200 / n as u64);
    let mut w = z;
    let values = (1..n)
        .map(|_| {
            // Verify the order, not just zⁿ=1: every denominator is a unit.
            assert_ne!(w, 1);
            let value = (w + 1) * power(w - 1, COT_PRIME - 2) % COT_PRIME;
            w = w * z % COT_PRIME;
            value
        })
        .collect();
    assert_eq!(w, 1);
    values
}

const COT_PRIME: u64 = 4_294_760_401;

/// Every four-cotangent relation other than antipodal pairs and doublings,
/// reduced to its own level. Match opposite pair sums in the finite field;
/// decide all remaining candidates in the cyclotomic field.
pub(super) fn sporadic_quadruples(n: usize) -> BTreeSet<(usize, [usize; 4])> {
    let cot = cotangent_residues(n);
    let cot = &cot;
    let mut pairs: Vec<_> = (1..n)
        .flat_map(|a| (a..n).map(move |b| ((cot[a - 1] + cot[b - 1]) % COT_PRIME, a, b)))
        .collect();
    pairs.sort_unstable_by_key(|p| p.0);
    let phi = cyclotomic(n);
    let (mut decided, mut found) = (BTreeSet::new(), BTreeSet::new());
    for &(s, a, b) in pairs.iter().take_while(|p| p.0 <= COT_PRIME / 2) {
        let opposite = if s == 0 { 0 } else { COT_PRIME - s };
        let low = pairs.partition_point(|p| p.0 < opposite);
        for &(_, c, d) in pairs[low..].iter().take_while(|p| p.0 == opposite) {
            let mut q = [a, b, c, d];
            q.sort_unstable();
            if known_quadruple(n, q) || !decided.insert(q) {
                continue;
            }
            if cotangents_vanish(n, q, &phi) {
                let g = q.iter().fold(n, |g, &r| gcd(g as i128, r as i128) as usize);
                found.insert((n / g, q.map(|r| r / g)));
            }
        }
    }
    found
}

#[test]
fn every_four_cotangent_relation_pairs_doubles_or_sits_at_level_12_18_24_or_30() {
    // Cleared, the balance 1/(a − 1) + 1/(b − 1) = 1/(c − 1) + 1/(d − 1) is
    // (a − 1)(b − 1)(cd − 1) − (c − 1)(d − 1)(ab − 1), with ten monomials.
    type Sparse = BTreeMap<[i128; 4], i128>;
    let times = |p: &Sparse, q: &Sparse| {
        let mut r = Sparse::new();
        for (e, c) in p {
            for (f, d) in q {
                *r.entry(std::array::from_fn(|i| e[i] + f[i])).or_default() += c * d;
            }
        }
        r
    };
    let less_one = |e: [i128; 4]| Sparse::from([(e, 1), ([0; 4], -1)]);
    let triple = |x, y, z| times(&times(&less_one(x), &less_one(y)), &less_one(z));
    let mut balance = triple([1, 0, 0, 0], [0, 1, 0, 0], [0, 0, 1, 1]);
    for (e, c) in triple([0, 0, 1, 0], [0, 0, 0, 1], [1, 1, 0, 0]) {
        *balance.entry(e).or_default() -= c;
    }
    let monomials: Vec<[i128; 4]> = balance
        .into_iter()
        .filter(|&(_, c)| c != 0)
        .map(|(e, _)| e)
        .collect();
    assert_eq!(monomials.len(), 10);
    // At a torsion point the ten terms split into minimal vanishing subsums,
    // inside which ratios have order dividing 2·3·5·7 = 210 by Mann. If the
    // differences inside blocks span rank 4 with exponent E, every coordinate
    // has order dividing 210E; E is the ratio of the last two determinantal
    // divisors.
    let (mut exponents, mut blocked, mut spanning) = (BTreeSet::new(), 0, 0);
    for labels in set_partitions(monomials.len()) {
        if labels
            .iter()
            .any(|b| labels.iter().filter(|&c| c == b).count() == 1)
        {
            continue;
        }
        blocked += 1;
        let mut first: BTreeMap<usize, usize> = BTreeMap::new();
        let mut rows: Vec<[i128; 4]> = vec![];
        for (i, &b) in labels.iter().enumerate() {
            match first.get(&b) {
                Some(&f) => rows.push(std::array::from_fn(|k| monomials[i][k] - monomials[f][k])),
                None => {
                    first.insert(b, i);
                }
            }
        }
        let full = minor_gcd(&rows, 4);
        if full != 0 {
            spanning += 1;
            exponents.insert(full / minor_gcd(&rows, 3));
        }
    }
    assert_eq!((blocked, spanning), (17_722, 16_901));
    assert_eq!(exponents, BTreeSet::from([1, 2, 3, 4, 5, 6, 8]));
    let levels: [usize; 3] = [1050, 1260, 1680];
    assert!(
        exponents
            .iter()
            .all(|&e| levels.iter().any(|&n| n as i128 % (210 * e) == 0))
    );
    // Positive-dimensional families only pair or double, so every other
    // relation has a level dividing one of these three.
    let small: BTreeSet<_> = [12, 18, 24, 30]
        .into_iter()
        .flat_map(sporadic_quadruples)
        .collect();
    let mut per_level = BTreeMap::new();
    for &(level, _) in &small {
        *per_level.entry(level).or_insert(0) += 1;
    }
    assert_eq!(
        per_level,
        BTreeMap::from([(12, 4), (18, 8), (24, 4), (30, 20)])
    );
    // Seven Galois orbits: multiplying every residue by a unit modulo the level
    // permutes the relations.
    let orbit = |n: usize, q: [usize; 4]| -> Vec<(usize, [usize; 4])> {
        (1..n)
            .filter(|&k| gcd(k as i128, n as i128) == 1)
            .map(|k| {
                let mut c = q.map(|r| r * k % n);
                c.sort_unstable();
                (n, c)
            })
            .collect()
    };
    let conjugates: BTreeSet<_> = [
        (12, [1, 9, 9, 10]),
        (18, [1, 14, 15, 16]),
        (18, [2, 8, 14, 15]),
        (24, [2, 9, 20, 21]),
        (30, [1, 25, 27, 28]),
        (30, [2, 14, 25, 27]),
        (30, [2, 21, 22, 27]),
    ]
    .into_iter()
    .flat_map(|(n, q)| orbit(n, q))
    .collect();
    assert_eq!(small, conjugates);
    let large: BTreeSet<_> = levels.into_iter().flat_map(sporadic_quadruples).collect();
    assert_eq!(large, small);
}

/// Whether Φₙ, n ≥ 2, divides the backward law with short arms p₁ and p₂ and
/// long arm −(p + 1), read off the four-cotangent classification.
pub(super) fn star_root(
    p1: usize,
    p2: usize,
    p: usize,
    n: usize,
    sporadic: &BTreeSet<(usize, [usize; 4])>,
) -> bool {
    let (p1, p2, p, m) = (p1 as i128, p2 as i128, p as i128, n as i128);
    let zero = |x: i128| x.rem_euclid(m) == 0;
    let shared = [p1, p2, p].into_iter().filter(|&x| zero(x)).count() >= 2;
    let paired = (zero(p + 1) && zero(p1 + p2))
        || (zero(p1 - 1) && zero(p2 - p))
        || (zero(p1 - p) && zero(p2 - 1));
    let h = m / 2;
    let doubled = m % 2 == 0
        && [[2, 2, h + 1], [2, h - 1, -2], [h - 1, 2, -2]]
            .iter()
            .any(|t| zero(p1 - t[0]) && zero(p2 - t[1]) && zero(p - t[2]));
    let mut q = [p1, p2, -1, -p].map(|x| x.rem_euclid(m) as usize);
    q.sort_unstable();
    shared || paired || doubled || sporadic.contains(&(n, q))
}

#[test]
fn every_star_root_shares_a_divisor_pairs_doubles_or_has_order_12_18_24_or_30() {
    let sporadic: BTreeSet<_> = [12, 18, 24, 30]
        .into_iter()
        .flat_map(sporadic_quadruples)
        .collect();
    // Divisibility by Φₙ depends only on the exponents modulo n, so these
    // residues cover every parameter at each order through 30.
    for n in 2..=30 {
        let phi = cyclotomic(n);
        for p1 in 1..=n {
            for p2 in 1..=n {
                for p in 1..=n {
                    let mut folded = vec![0; n];
                    for (sign, ends) in [(1, [p1, p2, p + 1]), (-1, [1, p, p1 + p2])] {
                        for mask in 0..8_u32 {
                            let e: usize =
                                (0..3).filter(|i| mask >> i & 1 == 1).map(|i| ends[i]).sum();
                            folded[e % n] += if mask.count_ones() % 2 == 1 {
                                sign
                            } else {
                                -sign
                            };
                        }
                    }
                    assert_eq!(
                        quotient(&folded, &phi).is_some(),
                        star_root(p1, p2, p, n, &sporadic),
                        "Φ_{n} at ({p1}, {p2}, {p})"
                    );
                }
            }
        }
    }
}

/// Whether a row of the cotangent identity table applies, for p₁ ≤ p₂.
pub(super) fn identity_row(p1: usize, p2: usize, p: usize) -> bool {
    p == p1
        || p == p2
        || p == p1 + p2 - 1
        || (p1 == 2 && (p == 2 * p2 || p2 == 2 * p))
        || (p1 == p2 && (p1 == 2 || p1 == 2 * p))
}

/// Reduce a polynomial of degree < 128 modulo 2, one coefficient per bit.
fn mod_two(p: &[i128]) -> u128 {
    assert!(p.len() <= 128);
    p.iter()
        .rev()
        .fold(0, |bits, c| (bits << 1) | (c & 1) as u128)
}

/// A nonzero remainder modulo 2 refutes divisibility over the integers.
/// A zero remainder only admits the candidate to exact integer division.
pub(super) fn unity_factors(law: &[i128], screen: &[(usize, Poly, u128)]) -> Option<Vec<usize>> {
    let bits = mod_two(law);
    let mut rest = law.to_vec();
    let mut factors = Vec::new();
    for (m, factor, divisor) in screen.iter().filter(|(_, f, _)| f.len() <= law.len()) {
        let top = divisor.leading_zeros();
        let mut rem = bits;
        while rem.leading_zeros() <= top {
            rem ^= divisor << (top - rem.leading_zeros());
        }
        if rem != 0 {
            continue;
        }
        while let Some(next) = quotient(&rest, factor) {
            rest = next;
            factors.push(*m);
        }
    }
    (rest == [1]).then_some(factors)
}

/// Every candidate Φₘ and its one-word modular image.
pub(super) fn unity_screen(degree: usize) -> Vec<(usize, Poly, u128)> {
    cyclotomics(degree)
        .into_iter()
        .map(|(m, factor)| {
            let divisor = mod_two(&factor);
            (m, factor, divisor)
        })
        .collect()
}

/// −(x − 1)³ times the backward law is P = x(x^(p−1)U − U*), with
/// U = −x^(p₁+p₂) + x^(p₁+1) + x^(p₂+1) − 2x + 1 and U* = x^(p₁+p₂)U(1/x):
/// ten signed monomials, twelve unit terms counting each 2 twice.
pub(super) fn balance(p1: usize, p2: usize, p: usize) -> [(usize, i128); 10] {
    [
        (p1 + p + 1, 1),
        (p2 + p + 1, 1),
        (p1 + p2 + p, -1),
        (p + 1, -2),
        (p, 1),
        (p1 + p2 + 1, -1),
        (p1 + p2, 2),
        (p1, -1),
        (p2, -1),
        (1, 1),
    ]
}

/// The unit terms ±ζₘ^e of the balance at ζₘ = e^(2πi/m), as powers of
/// e^(iπ/m), left after cancelling every antipodal pair w − w.
fn unpaired(p1: usize, p2: usize, p: usize, m: usize) -> Vec<usize> {
    let mut count = vec![0; 2 * m];
    for (e, c) in balance(p1, p2, p) {
        count[(2 * e + if c < 0 { m } else { 0 }) % (2 * m)] += c.unsigned_abs() as usize;
    }
    for k in 0..m {
        let pairs = count[k].min(count[k + m]);
        count[k] -= pairs;
        count[k + m] -= pairs;
    }
    (0..2 * m)
        .flat_map(|k| std::iter::repeat_n(k, count[k]))
        .collect()
}

#[test]
fn every_star_run_backward_through_twenty_returns_by_identity_or_on_e() {
    let screen = unity_screen(120);
    let cube: Poly = vec![-1, 3, -3, 1];
    let mut exceptions = Vec::new();
    let mut triangles = Vec::new();
    for a in 1..=20 {
        for b in a..=20 {
            let (p1, p2) = (a + 1, b + 1);
            for p in 2..=80 {
                let law = backward_star(p1, p2, p);
                assert!(law.len() <= 121);
                let mut twelve: Poly = vec![0; p1 + p2 + p + 2];
                for (e, c) in balance(p1, p2, p) {
                    twelve[e] += c;
                }
                assert_eq!(
                    normal(twelve),
                    normal(mul(&cube, &law)),
                    "T({a}, {b}, −{})",
                    p + 1
                );
                let factors = unity_factors(&law, &screen);
                if a <= 8 && b <= 8 && p <= 40 {
                    // Cross-check the screen by dividing out every Φₘ.
                    let mut rest = law.clone();
                    for (_, factor, _) in &screen {
                        while let Some(next) = quotient(&rest, factor) {
                            rest = next;
                        }
                    }
                    assert_eq!(factors.is_some(), rest == [1], "T({a}, {b}, −{})", p + 1);
                }
                for &m in factors.iter().flatten() {
                    let rest = unpaired(p1, p2, p, m);
                    if !rest.is_empty() && !triangles.contains(&(a, b, p, m, rest.clone())) {
                        triangles.push((a, b, p, m, rest));
                    }
                }
                if factors.is_some() != identity_row(p1, p2, p) {
                    exceptions.push((a, b, p, factors));
                }
            }
        }
    }
    // Only E's sporadic rungs m = 8 and 13 return without a row.
    assert_eq!(
        exceptions,
        [
            (1, 2, 9, Some(vec![3, 5, 12])),
            (1, 2, 14, Some(vec![2, 5, 8, 18]))
        ]
    );
    // Every other root of every return cancels in antipodal pairs. At ζ₁₂
    // (steps of 15°) m = 8 leaves 0°, 120°, 240° and 30°, 150°, 270°, each
    // twice; at ζ₁₈ (steps of 10°) m = 13 leaves 0°, 120°, 240° and 100°,
    // 220°, 340°: regular triangles.
    assert_eq!(
        triangles,
        [
            (1, 2, 9, 12, vec![0, 0, 2, 2, 8, 8, 10, 10, 16, 16, 18, 18]),
            (1, 2, 14, 18, vec![0, 10, 12, 22, 24, 34])
        ]
    );
}

type Complex = (f64, f64);

pub(super) fn times(a: Complex, b: Complex) -> Complex {
    (a.0 * b.0 - a.1 * b.1, a.0 * b.1 + a.1 * b.0)
}

fn at(p: &[f64], x: Complex) -> Complex {
    p.iter().rev().fold((0.0, 0.0), |acc, &c| {
        let next = times(acc, x);
        (next.0 + c, next.1)
    })
}
/// Floating candidates only; the Taylor disk below must pass integer inequalities.
fn approximate_roots(p: &[f64]) -> Vec<Complex> {
    let lead = p[p.len() - 1];
    let monic: Vec<f64> = p.iter().map(|c| c / lead).collect();
    let n = p.len() - 1;
    let mut z: Vec<Complex> =
        std::iter::successors(Some((1.0, 0.0)), |&w| Some(times(w, (0.4, 0.9))))
            .take(n)
            .collect();
    for _ in 0..1000 {
        let mut moved: f64 = 0.0;
        for i in 0..n {
            let den = (0..n).filter(|&j| j != i).fold((1.0, 0.0), |d, j| {
                times(d, (z[i].0 - z[j].0, z[i].1 - z[j].1))
            });
            let num = at(&monic, z[i]);
            let norm = den.0 * den.0 + den.1 * den.1;
            let step = (
                (num.0 * den.0 + num.1 * den.1) / norm,
                (num.1 * den.0 - num.0 * den.1) / norm,
            );
            z[i] = (z[i].0 - step.0, z[i].1 - step.1);
            moved = moved.max(step.0.hypot(step.1));
        }
        if moved < 1e-13 {
            break;
        }
    }
    z
}

/// Enclose P(z + rw) on |w|=1 by its constant and linear terms plus a
/// bounded tail. All lengths and complex components use the same fixed unit.
const UNIT: i128 = 1 << 30;

fn disk_bounds(p: &[i128], z: (i128, i128), r: i128) -> (i128, i128) {
    let ceil_scale = |v: i128| (v + UNIT - 1) / UNIT;
    let norm = |(x, y): (i128, i128)| (x * x + y * y).isqrt();
    let reach = norm(z) + 1;
    let (mut c, mut l) = ((0, 0), (0, 0));
    let (mut dc, mut dl, mut tail) = (0, 0, 0);
    for &a in p.iter().rev() {
        // Horner: (z+rw)(c+lw+tail) + a. Each rounded complex
        // coefficient costs less than two units in Euclidean distance.
        tail = ceil_scale((reach + r) * tail + r * (norm(l) + 1 + dl));
        (dc, dl) = (
            ceil_scale(reach * dc) + 2,
            ceil_scale(reach * dl + r * dc) + 2,
        );
        (c, l) = (
            (
                (z.0 * c.0 - z.1 * c.1) / UNIT + a * UNIT,
                (z.1 * c.0 + z.0 * c.1) / UNIT,
            ),
            (
                (z.0 * l.0 - z.1 * l.1 + r * c.0) / UNIT,
                (z.1 * l.0 + z.0 * l.1 + r * c.1) / UNIT,
            ),
        );
    }
    let other = norm(c) + 1 + dc + tail;
    (norm(l) - dl - other, norm(l) + 1 + dl + other)
}

fn rouche_onset(u: &[i128], star: &[i128], candidate: Complex, radius: f64) -> Option<usize> {
    let z = (
        (candidate.0 * UNIT as f64) as i128,
        (candidate.1 * UNIT as f64) as i128,
    );
    let r = (radius * UNIT as f64) as i128;
    let inner = (z.0 * z.0 + z.1 * z.1).isqrt() - r;
    let (mut low, _) = disk_bounds(u, z, r);
    if r <= 0 || inner <= UNIT || low <= 0 {
        return None;
    }
    // Linear dominance certifies one zero of U inside. Downward rounding
    // preserves the lower bound on |x^(p−1) U| at every subsequent step.
    let (_, high) = disk_bounds(star, z, r);
    for p in 1.. {
        if low > high {
            return Some(p);
        }
        let next = low * inner / UNIT;
        if next == low {
            return None;
        }
        low = next;
    }
    unreachable!()
}

/// Whether Graeffe squaring of a monic law of degree d settles, mod the
/// prime 2⁶¹ − 1, within ⌈log₂ 2d²⌉ + 1 steps. Every cyclotomic product does,
/// exactly and so mod the prime: a root of unity of order 2^v·o with o odd has
/// 2^v ≤ 2d², squaring lowers v, and at v = 0 it permutes the roots of Φₒ.
fn squares_settle(law: &[i128]) -> bool {
    const Q: u128 = (1 << 61) - 1;
    let d = law.len() - 1;
    let mut f: Vec<u128> = law
        .iter()
        .map(|&c| c.rem_euclid(Q as i128) as u128)
        .collect();
    for _ in 0..=(2 * d * d).next_power_of_two().trailing_zeros() {
        let mut g = vec![0; d + 1];
        for (i, &x) in f.iter().enumerate() {
            for (j, &y) in f.iter().enumerate().skip(i % 2).step_by(2) {
                let term = x * y % Q;
                let k = (i + j) / 2;
                g[k] = (g[k] + if j % 2 == 1 { Q - term } else { term }) % Q;
            }
        }
        if d % 2 == 1 {
            g.iter_mut().for_each(|c| *c = (Q - *c) % Q);
        }
        if g == f {
            return true;
        }
        f = g;
    }
    false
}

/// Past long arm −81 every star with 1 ≤ a ≤ b ≤ 20 stretches except the D
/// ladder, so the returns above hold at every long arm. Except at
/// p₁ = p₂ = 2, U has a root z off the unit circle. On a circle about it
/// x^(p−1)U outgrows U* from some p on, and Rouché leaves a root of the law
/// there. Below that p, a law whose Graeffe squares never settle is not
/// cyclotomic.
#[test]
fn every_star_through_twenty_stretches_past_arm_minus_eighty_one_except_d() {
    for p1 in 2..=21 {
        for p2 in p1..=21 {
            if (p1, p2) == (2, 2) {
                assert!((2..=200).all(|p| identity_row(p1, p2, p)));
                continue;
            }
            let mut u = vec![0; p1 + p2 + 1];
            u[p1 + p2] -= 1;
            u[p1 + 1] += 1;
            u[p2 + 1] += 1;
            u[1] -= 2;
            u[0] += 1;
            let star: Vec<_> = u.iter().rev().copied().collect();
            let numeric: Vec<_> = u.iter().map(|&c| c as f64).collect();
            let z = approximate_roots(&numeric)
                .into_iter()
                .max_by(|x, y| x.0.hypot(x.1).total_cmp(&y.0.hypot(y.1)))
                .unwrap();
            let gap = z.0.hypot(z.1) - 1.0;
            let onset = [0.0625, 0.125, 0.25, 0.5]
                .into_iter()
                .filter_map(|f| rouche_onset(&u, &star, z, f * gap))
                .min()
                .unwrap();
            for p in 81..onset {
                assert!(!identity_row(p1, p2, p));
                assert!(
                    !squares_settle(&backward_star(p1, p2, p)),
                    "({p1}, {p2}, {p})"
                );
            }
            assert!(onset <= 200, "({p1}, {p2}): onset {onset}");
        }
    }
}
