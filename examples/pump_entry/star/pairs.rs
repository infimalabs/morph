//! Antipodal pairs at every root of every table return. Along a row of the
//! identity table, or along a unit short arm, the twelve unit terms of the
//! balance become Laurent monomials in x, T₁ = x^t₁ and T₂ = x^t₂. The balance
//! is then a sign times binomials, and wherever one binomial vanishes the
//! terms cancel in pairs w − w, whatever t₁ and t₂ are. Where two binomials
//! share a root, or one is squared, the law repeats it, so the binomials also
//! decide which returns turn and which drift.
use super::{backward_star, balance, gcd, identity_row, unity_factors, unity_screen};
use std::collections::{BTreeMap, BTreeSet};

/// The exponents (e₀, e₁, e₂) of x^e₀ T₁^e₁ T₂^e₂.
type Exp = [i64; 3];
type Laurent = BTreeMap<Exp, i128>;
/// c·m + c′·m′ with unit coefficients.
type Binomial = [(i128, Exp); 2];

const ONE: Exp = [0, 0, 0];
const X: Exp = [1, 0, 0];
const T1: Exp = [0, 1, 0];
const T2: Exp = [0, 0, 1];

fn add(a: Exp, b: Exp) -> Exp {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}

fn times(p: &Laurent, q: &Laurent) -> Laurent {
    let mut out = Laurent::new();
    for (&a, &c) in p {
        for (&b, &d) in q {
            *out.entry(add(a, b)).or_default() += c * d;
        }
    }
    out.retain(|_, c| *c != 0);
    out
}

/// A family of triples: (p₁, p₂, p) as affine maps [constant, t₁, t₂], with
/// the balance along it as a sign times binomials.
struct Row {
    map: [Exp; 3],
    sign: i128,
    factors: Vec<Binomial>,
}

/// The ten signed monomials of the balance along a row. Each exponent is
/// affine in (p₁, p₂, p), so the origin and the unit vectors determine it.
fn terms(map: &[Exp; 3]) -> Vec<(i128, Exp)> {
    let origin = balance(0, 0, 0);
    let units = [balance(1, 0, 0), balance(0, 1, 0), balance(0, 0, 1)];
    (0..origin.len())
        .map(|k| {
            let (e, c) = origin[k];
            let mut exp = [e as i64, 0, 0];
            for (unit, image) in units.iter().zip(map) {
                let slope = unit[k].0 as i64 - e as i64;
                exp = add(exp, image.map(|v| slope * v));
            }
            (c, exp)
        })
        .collect()
}

/// Where c·m + c′·m′ vanishes, m/m′ = ε with ε = −c′/c, so two terms whose
/// exponents differ by k(m − m′) differ in value by εᵏ. Grouping the terms by
/// cosets of m − m′ and finding every group's signed count zero pairs each
/// term with its negative.
fn pairs_off(terms: &[(i128, Exp)], [(c, m), (c2, m2)]: Binomial) -> bool {
    let mut r = [m[0] - m2[0], m[1] - m2[1], m[2] - m2[2]];
    let epsilon = -c * c2;
    let i = r.iter().position(|&v| v != 0).unwrap();
    if r[i] < 0 {
        r = r.map(|v| -v);
    }
    let mut groups = Laurent::new();
    for &(w, e) in terms {
        let k = e[i].div_euclid(r[i]);
        let rep = [e[0] - k * r[0], e[1] - k * r[1], e[2] - k * r[2]];
        let flip = if k.rem_euclid(2) == 0 { 1 } else { epsilon };
        *groups.entry(rep).or_default() += w * flip;
    }
    groups.values().all(|&g| g == 0)
}

fn return_rows() -> [Row; 7] {
    let b = |c: i128, m: Exp, c2: i128, m2: Exp| -> Binomial { [(c, m), (c2, m2)] };
    let x_t1 = add(X, T1);
    [
        // p₁ = 1: (x^p − x^p₂)(x − 1)².
        Row {
            map: [[1, 0, 0], T1, T2],
            sign: 1,
            factors: vec![b(1, T2, -1, T1), b(1, X, -1, ONE), b(1, X, -1, ONE)],
        },
        // p = p₁: (x − x^p₂)(x^p₁ − 1)².
        Row {
            map: [T1, T2, T1],
            sign: 1,
            factors: vec![b(1, X, -1, T2), b(1, T1, -1, ONE), b(1, T1, -1, ONE)],
        },
        // p = p₁ + p₂ − 1: (x^(p₁+p₂) − 1)(x^p₁ − x)(1 − x^(p₂−1)).
        Row {
            map: [T1, T2, [-1, 1, 1]],
            sign: 1,
            factors: vec![
                b(1, add(T1, T2), -1, ONE),
                b(1, T1, -1, X),
                b(1, ONE, -1, [-1, 0, 1]),
            ],
        },
        // p₁ = 2, p = 2p₂: (1 − x)(x^p₂ − 1)(x^(p₂+1) + 1)(x^p₂ − x).
        Row {
            map: [[2, 0, 0], T1, [0, 2, 0]],
            sign: 1,
            factors: vec![
                b(1, ONE, -1, X),
                b(1, T1, -1, ONE),
                b(1, x_t1, 1, ONE),
                b(1, T1, -1, X),
            ],
        },
        // p₁ = 2, p₂ = 2p: (1 − x)(x^p − 1)(x^(p+1) − 1)(x^p + x).
        Row {
            map: [[2, 0, 0], [0, 2, 0], T1],
            sign: 1,
            factors: vec![
                b(1, ONE, -1, X),
                b(1, T1, -1, ONE),
                b(1, x_t1, -1, ONE),
                b(1, T1, 1, X),
            ],
        },
        // p₁ = p₂ = 2p: −(x + x^p)(x^p − 1)³(x^p + 1).
        Row {
            map: [[0, 2, 0], [0, 2, 0], T1],
            sign: -1,
            factors: vec![
                b(1, X, 1, T1),
                b(1, T1, -1, ONE),
                b(1, T1, -1, ONE),
                b(1, T1, -1, ONE),
                b(1, T1, 1, ONE),
            ],
        },
        // p₁ = p₂ = 2: −(x^p + x)(x − 1)³(x + 1).
        Row {
            map: [[2, 0, 0], [2, 0, 0], T1],
            sign: -1,
            factors: vec![
                b(1, T1, 1, X),
                b(1, X, -1, ONE),
                b(1, X, -1, ONE),
                b(1, X, -1, ONE),
                b(1, X, 1, ONE),
            ],
        },
    ]
}

/// Every table row and every unit short arm factors the balance into binomials,
/// and at a root of any binomial other than x = ±1 the twelve unit terms
/// cancel in antipodal pairs, for every value of the free parameters. At
/// x = ±1 every term is ±1, so a vanishing sum pairs off as well. The rows
/// are checked against the table predicate: every triple of a row satisfies it,
/// and every triple satisfying it lies on a row, up to swapping p₁ and p₂.
#[test]
fn every_table_return_cancels_in_antipodal_pairs_at_every_root_for_all_parameters() {
    let rows = return_rows();
    for (index, row) in rows.iter().enumerate() {
        let terms = terms(&row.map);
        let mut collected = Laurent::new();
        for &(c, e) in &terms {
            *collected.entry(e).or_default() += c;
        }
        collected.retain(|_, c| *c != 0);
        let product = row.factors.iter().fold(
            Laurent::from([(ONE, row.sign)]),
            |acc, &[(c, m), (c2, m2)]| times(&acc, &Laurent::from([(m, c), (m2, c2)])),
        );
        assert_eq!(product, collected, "row {index}");
        for &factor in &row.factors {
            let [(_, m), (_, m2)] = factor;
            let r = [m[0] - m2[0], m[1] - m2[1], m[2] - m2[2]];
            if r[1] == 0 && r[2] == 0 && r[0].abs() == 1 {
                continue;
            }
            assert!(pairs_off(&terms, factor), "row {index}, factor {factor:?}");
        }
    }

    // The six table rows, with short arms sorted, against the table predicate.
    let (short, long) = (30_i64, 60_i64);
    let mut images = BTreeSet::new();
    for row in &rows[1..] {
        for t1 in 0..=long {
            for t2 in 0..=long {
                let [p1, p2, p] = row.map.map(|f| f[0] + f[1] * t1 + f[2] * t2);
                let (p1, p2) = (p1.min(p2), p1.max(p2));
                if p1 >= 2 && p2 <= short && (2..=long).contains(&p) {
                    images.insert([p1, p2, p]);
                }
            }
        }
    }
    for p1 in 2..=short {
        for p2 in p1..=short {
            for p in 2..=long {
                let [a, b, c] = [p1, p2, p].map(|v| v as usize);
                assert_eq!(
                    identity_row(a, b, c),
                    images.contains(&[p1, p2, p]),
                    "{p1} {p2} {p}"
                );
            }
        }
    }
}

/// The least period h with D^h − 1 nilpotent, and the least k with
/// (D^h − 1)^k = 0, for a return with p₁ ≤ p₂. A root's multiplicity is the
/// number of its family's binomials it is a root of, a squared one counted
/// twice; the lap turns exactly when k = 1.
fn lap(p1: usize, p2: usize, p: usize) -> (usize, usize) {
    let shared = |a: usize, b: usize| gcd(a as i128, b as i128) > 1;
    let lcm = |a: usize, b: usize| a / gcd(a as i128, b as i128) as usize * b;
    let period = |n: usize, halved: bool| n * (n * n - 1) / if halved { 2 } else { 1 };
    if p1 == 1 {
        return (p2.abs_diff(p), 1);
    }
    if [p1, p2] == [2, 3] && [9, 14].contains(&p) {
        return (if p == 9 { 60 } else { 360 }, 1);
    }
    if let Some((i, j)) = [(p1, p2), (p2, p1)].into_iter().find(|&(i, _)| i == p) {
        (lcm(i, j - 1), 2 + usize::from(shared(i, j - 1)))
    } else if p1 == p2 && p1 == 2 * p {
        (2 * p * (p - 1), 3 + usize::from(p.is_multiple_of(2)))
    } else if p == p1 + p2 - 1 {
        let depth = if p1 % 2 == 1 && p2 % 2 == 1 {
            3
        } else if shared(p1 - 1, p2 - 1) || shared(p1 - 1, p2 + 1) || shared(p2 - 1, p1 + 1) {
            2
        } else {
            1
        };
        (lcm(lcm(p1 + p2, p1 - 1), p2 - 1), depth)
    } else if p1 == 2 && p == 2 * p2 {
        (period(p2, p2 % 4 == 1), 1 + usize::from(p2 % 4 != 3))
    } else if p1 == 2 && p2 == 2 * p {
        (period(p, p % 4 == 3), 1 + usize::from(p % 4 != 1))
    } else {
        assert!(p1 == 2 && p2 == 2, "({p1}, {p2}, {p}) does not return");
        (2 * p - 2, 1 + usize::from(p.is_multiple_of(2)))
    }
}

/// A shift closed by its law has the law as minimal polynomial and one
/// Jordan block per root, so D^h − 1 is nilpotent exactly when h is a
/// multiple of the lcm of the root orders, with index the largest
/// multiplicity. Every return with short arms through 30 and long arm through
/// 60 is factored into cyclotomics with multiplicity and matched against the
/// period and depth of its family. Where three families meet at p = 1, the
/// law 2(x + 1) is not monic and does not return.
#[test]
fn every_backward_star_return_has_the_period_and_jordan_depth_its_family_says() {
    let screen = unity_screen(120);
    assert!(unity_factors(&backward_star(2, 2, 1), &screen).is_none());
    let mut depths = BTreeMap::new();
    for p1 in 1..=30 {
        for p2 in p1..=30 {
            for p in 1..=60 {
                let law = backward_star(p1, p2, p);
                let Some(factors) = unity_factors(&law, &screen) else {
                    continue;
                };
                let mut multiplicity = BTreeMap::new();
                for m in factors {
                    *multiplicity.entry(m).or_insert(0) += 1;
                }
                let period = multiplicity
                    .keys()
                    .fold(1, |l, &m| l / gcd(l as i128, m as i128) as usize * m);
                // A law without roots closes the one-step lap of the simple root 1.
                let depth = multiplicity.values().copied().max().unwrap_or(1);
                assert_eq!((period, depth), lap(p1, p2, p), "({p1}, {p2}, {p})");
                *depths.entry(depth).or_insert(0) += 1;
            }
        }
    }
    eprintln!("returns by Jordan depth: {depths:?}");
}
