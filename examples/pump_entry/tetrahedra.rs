//! Steinberg growth laws of mirror triangles and compact mirror tetrahedra.
//!
//! A Coxeter diagram is a symmetric label matrix: `m[i][j]` is the order of
//! the product of mirrors `i` and `j`, 2 when they commute and 0 when it never
//! closes. Steinberg's formula
//! `1/W(z) = Σ_{T finite} (−1)^|T| z^(N_T) / W_T(z)`
//! sums over the subsets whose mirrors generate a finite group, with
//! `W_T = Π [d]` over that group's degrees and `N_T = Σ (d − 1)`.
use morph::experimental::star::Star;
use morph::experimental::unit_law::{Growth, Reading, read};
use morph::polynomial::exact_quotient;

type Poly = Vec<i128>;

fn product(a: &[i128], b: &[i128]) -> Poly {
    let mut out = vec![0; a.len() + b.len() - 1];
    for (i, &x) in a.iter().enumerate() {
        for (j, &y) in b.iter().enumerate() {
            out[i + j] += x * y;
        }
    }
    out
}

fn trim(mut p: Poly) -> Poly {
    while p.len() > 1 && p.last() == Some(&0) {
        p.pop();
    }
    p
}

fn bracket(d: usize) -> Poly {
    vec![1; d]
}

/// `Φ_n` as `(x^n − 1)` divided by every `Φ_k` with `k | n`, `k < n`.
fn cyclotomic(n: usize) -> Poly {
    let mut p = vec![0; n + 1];
    (p[0], p[n]) = (-1, 1);
    for k in (1..n).filter(|k| n.is_multiple_of(*k)) {
        p = exact_quotient(&p, &cyclotomic(k)).unwrap().unwrap();
    }
    p
}

/// The degrees of the finite group on `nodes`, or `None` if it is infinite.
/// Components of up to three mirrors are classified (`A`, `B`, `H`, `I₂`);
/// a larger component is reported infinite and must be the whole diagram.
fn degrees(m: &[Vec<usize>], nodes: &[usize]) -> Option<Vec<usize>> {
    let mut seen = vec![false; m.len()];
    let mut out = Vec::new();
    for &start in nodes {
        if seen[start] {
            continue;
        }
        let mut component = vec![start];
        seen[start] = true;
        let mut next = 0;
        while next < component.len() {
            let u = component[next];
            next += 1;
            for &v in nodes {
                if !seen[v] && m[u][v] != 2 {
                    seen[v] = true;
                    component.push(v);
                }
            }
        }
        let edges: Vec<usize> = component
            .iter()
            .enumerate()
            .flat_map(|(i, &u)| component[i + 1..].iter().map(move |&v| m[u][v]))
            .filter(|&label| label != 2)
            .collect();
        if edges.contains(&0) {
            return None;
        }
        match (component.len(), edges.as_slice()) {
            (1, []) => out.push(2),
            (2, &[label]) => out.extend([2, label]),
            (3, &[a, b]) => out.extend(match (a.min(b), a.max(b)) {
                (3, 3) => [2, 3, 4],
                (3, 4) => [2, 4, 6],
                (3, 5) => [2, 6, 10],
                _ => return None,
            }),
            _ => return None,
        }
    }
    Some(out)
}

/// Cyclotomic exponents of `Π [d]`, indexed by order.
fn orders(degrees: &[usize], size: usize) -> Vec<usize> {
    let mut count = vec![0; size];
    for &d in degrees {
        for k in (2..=d).filter(|k| d.is_multiple_of(*k)) {
            count[k] += 1;
        }
    }
    count
}

fn from_orders(count: &[usize]) -> Poly {
    let mut p = vec![1];
    for (k, &c) in count.iter().enumerate() {
        for _ in 0..c {
            p = product(&p, &cyclotomic(k));
        }
    }
    p
}

/// `W = numerator / law`, unreduced over the least common multiple of the
/// finite `W_T`. Every proper subset must be finite and the whole diagram
/// infinite, as for a compact polygon or polyhedron.
struct Steinberg {
    numerator: Poly,
    law: Poly,
}

fn steinberg(m: &[Vec<usize>], compact: bool) -> Steinberg {
    let n = m.len();
    let finite: Vec<(Vec<usize>, Vec<usize>)> = (0..1usize << n)
        .filter_map(|mask| {
            let nodes: Vec<usize> = (0..n).filter(|i| mask >> i & 1 == 1).collect();
            let found = degrees(m, &nodes);
            assert!(!compact || (found.is_some() == (nodes.len() < n)));
            found.map(|d| (nodes, d))
        })
        .collect();
    let size = 1 + finite
        .iter()
        .flat_map(|(_, d)| d)
        .copied()
        .max()
        .unwrap_or(2);
    let mut common = vec![0; size];
    for (_, d) in &finite {
        for (c, t) in common.iter_mut().zip(orders(d, size)) {
            *c = (*c).max(t);
        }
    }
    let numerator = from_orders(&common);
    let mut law = vec![0; 1];
    for (nodes, d) in &finite {
        let rest: Vec<usize> = common
            .iter()
            .zip(orders(d, size))
            .map(|(c, t)| c - t)
            .collect();
        let term = from_orders(&rest);
        let shift: usize = d.iter().map(|e| e - 1).sum();
        let sign = if nodes.len() % 2 == 0 { 1 } else { -1 };
        if law.len() < shift + term.len() {
            law.resize(shift + term.len(), 0);
        }
        for (i, &c) in term.iter().enumerate() {
            law[shift + i] += sign * c;
        }
    }
    Steinberg {
        numerator,
        law: trim(law),
    }
}

fn labels<const N: usize>(edges: &[(usize, usize, usize)]) -> Vec<Vec<usize>> {
    let mut m = vec![vec![2; N]; N];
    for &(i, j, label) in edges {
        (m[i][j], m[j][i]) = (label, label);
    }
    m
}

/// The nine compact hyperbolic Coxeter tetrahedra (Lannér).
fn tetrahedra() -> [(&'static str, Vec<Vec<usize>>); 9] {
    let path = |a, b, c| labels::<4>(&[(0, 1, a), (1, 2, b), (2, 3, c)]);
    let cycle = |a, b, c, d| labels::<4>(&[(0, 1, a), (1, 2, b), (2, 3, c), (3, 0, d)]);
    [
        ("[3,5,3]", path(3, 5, 3)),
        ("[5,3,5]", path(5, 3, 5)),
        ("[4,3,5]", path(4, 3, 5)),
        (
            "[5,3^(1,1)]",
            labels::<4>(&[(0, 1, 5), (1, 2, 3), (1, 3, 3)]),
        ),
        ("[(3^3,4)]", cycle(3, 3, 3, 4)),
        ("[(3^3,5)]", cycle(3, 3, 3, 5)),
        ("[(3,4,3,4)]", cycle(3, 4, 3, 4)),
        ("[(3,4,3,5)]", cycle(3, 4, 3, 5)),
        ("[(3,5,3,5)]", cycle(3, 5, 3, 5)),
    ]
}

/// The growth law read forward, `z^deg · law(1/z)` made monic, with every
/// cyclotomic factor removed, and its exact reading. The growth rate is the
/// largest root: the reciprocal of the law's smallest pole.
fn residual(law: &[i128]) -> (Poly, Reading) {
    let sign = law[0].signum();
    let forward: Poly = law.iter().rev().map(|c| c * sign).collect();
    let reading = read(&forward.iter().map(|&c| c as i64).collect::<Vec<_>>())
        .unwrap_or_else(|e| panic!("{e:?} on {forward:?}"));
    let mut rest = forward;
    for &(order, count) in &reading.turns {
        for _ in 0..count {
            rest = exact_quotient(&rest, &cyclotomic(order)).unwrap().unwrap();
        }
    }
    (rest, reading)
}

/// The numerator of `p(a/b)` over `b^degree`.
fn at(p: &[i128], a: i128, b: i128) -> i128 {
    let mut scale = 1;
    p.iter().rev().fold(0, |value, &c| {
        let next = value * a + c * scale;
        scale *= b;
        next
    })
}

/// The root of `p` in `(1, 2)`, by bisection where `p(1) < 0 < p(2)`. Float.
fn stretch(p: &[i128]) -> f64 {
    let at = |x: f64| p.iter().rev().fold(0.0, |v, &c| v * x + c as f64);
    assert!(at(1.0) < 0.0 && at(2.0) > 0.0);
    let (mut lo, mut hi) = (1.0, 2.0);
    for _ in 0..60 {
        let mid = (lo + hi) / 2.0;
        if at(mid) < 0.0 {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    lo
}

/// `a/b == c/d` for polynomials, by cross multiplication.
fn same_ratio(a: &[i128], b: &[i128], c: &[i128], d: &[i128]) -> bool {
    trim(product(a, d)) == trim(product(c, b))
}

/// The first `count` shell sizes `a_n` of `W = numerator / law`.
fn shells(s: &Steinberg, count: usize) -> Vec<i128> {
    let mut a: Vec<i128> = Vec::with_capacity(count);
    for n in 0..count {
        let previous: i128 = (1..s.law.len().min(n + 1))
            .map(|j| s.law[j] * a[n - j])
            .sum();
        a.push(s.numerator.get(n).copied().unwrap_or(0) - previous);
    }
    a
}

const LEHMER: &[i128] = &[1, 1, 0, -1, -1, -1, -1, -1, 0, 1, 1];

#[test]
fn triangles_reproduce_the_star_law_and_plastic_at_the_cusp() {
    for p in 2..=8 {
        for q in p..=8 {
            for r in q..=12 {
                if q * r + p * r + p * q >= p * q * r {
                    continue; // spherical or Euclidean
                }
                let s = steinberg(&labels::<3>(&[(0, 1, p), (1, 2, q), (2, 0, r)]), true);
                // The triangle (p, q, r) and the star with arms p−1, q−1, r−1.
                let star = Star::new(p as u32 - 1, q as u32 - 1, r as u32 - 1).unwrap();
                let star_law: Poly = star.coxeter_law().into_iter().map(i128::from).collect();
                let star_numerator = [bracket(2), bracket(p), bracket(q), bracket(r)]
                    .iter()
                    .fold(vec![1], |acc, b| product(&acc, b));
                assert!(same_ratio(&s.numerator, &s.law, &star_numerator, &star_law));
                if (p, q) == (2, 3) {
                    // The E_(r+3) rung: Salem, and Lehmer's number at r = 7.
                    let (rest, reading) = residual(&s.law);
                    assert_eq!(reading.residual, Growth::Salem);
                    if r == 7 {
                        assert_eq!(rest, LEHMER);
                        assert_eq!(&shells(&s, 4), &[1, 3, 5, 7]);
                    }
                }
            }
        }
    }
    // At the cusp the order-r pair never closes: W = [2]²[3]/(1 − z² − z³).
    let s = steinberg(&labels::<3>(&[(0, 1, 2), (1, 2, 3), (2, 0, 0)]), false);
    let plastic_numerator = product(&product(&bracket(2), &bracket(2)), &bracket(3));
    assert!(same_ratio(
        &s.numerator,
        &s.law,
        &plastic_numerator,
        &[1, 0, -1, -1]
    ));
    let (rest, reading) = residual(&s.law);
    assert_eq!(
        (rest, reading.residual),
        (vec![-1, -1, 0, 1], Growth::Pisot)
    );
}

#[test]
fn the_nine_compact_tetrahedra_grow_by_salem_numbers() {
    let expected: [(&[i128], f64); 9] = [
        (&[1, -1, 0, 0, -1, 1, -1, 0, 0, -1, 1], 1.3509803377),
        (&[1, -1, 0, 0, -1, 0, -1, 0, -1, 0, 0, -1, 1], 1.4967110756),
        (&[1, -1, 1, -2, 1, -2, 1, -1, 1], 1.3599997117),
        (&[1, -2, 2, -2, 1, -1, 1, -2, 2, -2, 1], 1.4484230402),
        (&[1, -1, -1, 1, -1, -1, 1], 1.5560301913),
        (&[1, -2, 1, 0, -2, 2, -2, 0, 1, -2, 1], 1.7133603607),
        (&[1, -1, -1, 0, -1, -1, 1], 1.7816435986),
        (&[1, -2, 1, -2, 1], 1.8832035059),
        (&[1, -2, -1, 3, -1, -2, 1], 1.9635530390),
    ];
    let mut least = (f64::INFINITY, "");
    for ((name, m), (salem, value)) in tetrahedra().into_iter().zip(expected) {
        let s = steinberg(&m, true);
        // Odd-dimensional compact: the law is anti-reciprocal, (1 − z) divides it.
        assert!(
            s.law.iter().rev().zip(&s.law).all(|(a, b)| *a == -b),
            "{name}"
        );
        assert_eq!(at(&s.law, 1, 1), 0, "{name}");
        assert_eq!(&shells(&s, 3)[1..], &[4, m_pairs(&m)], "{name}");
        let (rest, reading) = residual(&s.law);
        assert_eq!(
            (rest.as_slice(), reading.residual),
            (salem, Growth::Salem),
            "{name}"
        );
        // Every stretch exceeds 4/3, and Lehmer's number is below it.
        assert!(at(salem, 4, 3) < 0, "{name}");
        let found = stretch(salem);
        assert!((found - value).abs() < 1e-9, "{name}: {found}");
        if found < least.0 {
            least = (found, name);
        }
    }
    assert!(at(LEHMER, 4, 3) > 0);
    assert_eq!(least.1, "[3,5,3]");
    // Kellerhals and Kolpakov (2.8): [2,2,2,3]·Q / ((1 − x)·S).
    let s = steinberg(&tetrahedra()[0].1, true);
    let published = [bracket(2), bracket(2), bracket(2), bracket(3)]
        .iter()
        .fold(vec![1, -2, 3, -3, 3, -2, 1], |acc, b| product(&acc, b));
    let salem = expected[0].0;
    assert!(same_ratio(
        &s.numerator,
        &s.law,
        &published,
        &product(&[1, -1], salem)
    ));
}

/// Shell two: a commuting pair gives one tile, any other pair two.
fn m_pairs(m: &[Vec<usize>]) -> i128 {
    let n = m.len();
    (0..n)
        .flat_map(|i| (i + 1..n).map(move |j| (i, j)))
        .map(|(i, j)| if m[i][j] == 2 { 1 } else { 2 })
        .sum()
}
