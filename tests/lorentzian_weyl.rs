//! The Weyl vectors of the even unimodular Lorentzian lattices II₉,₁, II₁₇,₁
//! and II₂₅,₁. Vinberg's algorithm, started from the time axis, finds the
//! simple roots of the first two, and his criterion stops it at a polytope of
//! finite volume. In each of the three lattices, a set of roots on which the
//! Weyl vector reads −1 contains an orthogonal union of E₈ and E₁₀ diagrams
//! that spans the lattice. The Weyl vector is therefore the sum of the
//! diagrams' Weyl vectors, and its norm is 620 per E₈ minus 1240: −1240, −620,
//! and 0. In II₂₅,₁ those roots are Conway's Leech roots, the r with
//! r·w = −1 for w = (0, 1, …, 24 | 70).

use morph::experimental::cartan::{Cartan, determinant};

/// A vector of II_(n,1) in doubled coordinates (2x₁, …, 2xₙ | 2t). In the
/// lattice all entries are even or all are odd, and Σxᵢ − t is even.
type Doubled = Vec<i64>;

/// The Lorentz product Σxᵢyᵢ − ts, an integer on the lattice.
fn lorentz(a: &[i64], b: &[i64]) -> i64 {
    let n = a.len() - 1;
    let four = a[..n].iter().zip(&b[..n]).map(|(x, y)| x * y).sum::<i64>() - a[n] * b[n];
    assert_eq!(four % 4, 0, "{a:?} and {b:?} do not pair integrally");
    four / 4
}

fn in_lattice(v: &[i64]) -> bool {
    let n = v.len() - 1;
    let parity = v[0].rem_euclid(2);
    v.iter().all(|x| x.rem_euclid(2) == parity)
        && (v[..n].iter().sum::<i64>() - v[n]).rem_euclid(4) == 0
}

fn gram(roots: &[Doubled], nodes: &[usize]) -> Vec<Vec<i64>> {
    nodes
        .iter()
        .map(|&i| {
            nodes
                .iter()
                .map(|&j| lorentz(&roots[i], &roots[j]))
                .collect()
        })
        .collect()
}

/// The leading principal minors by fraction-free elimination, stopping after
/// the first zero.
fn leading_minors(m: &[Vec<i64>]) -> Vec<i128> {
    let n = m.len();
    let mut a: Vec<Vec<i128>> = m
        .iter()
        .map(|row| row.iter().map(|&x| i128::from(x)).collect())
        .collect();
    let mut minors = Vec::with_capacity(n);
    let mut previous = 1;
    for k in 0..n {
        let pivot = a[k][k];
        minors.push(pivot);
        if pivot == 0 {
            break;
        }
        for i in k + 1..n {
            for j in k + 1..n {
                a[i][j] = (a[i][j] * pivot - a[i][k] * a[k][j]) / previous;
            }
        }
        previous = pivot;
    }
    minors
}

fn positive_definite(m: &[Vec<i64>]) -> bool {
    let minors = leading_minors(m);
    minors.len() == m.len() && minors.iter().all(|&d| d > 0)
}

/// A connected diagram is affine exactly when it is singular and dropping its
/// last node leaves a positive definite matrix: the form is then positive
/// semidefinite with a one-dimensional radical.
fn affine(m: &[Vec<i64>]) -> bool {
    let minors = leading_minors(m);
    minors.len() == m.len()
        && minors[..m.len() - 1].iter().all(|&d| d > 0)
        && minors[m.len() - 1] == 0
}

fn components(roots: &[Doubled], nodes: &[usize]) -> Vec<Vec<usize>> {
    let mut left = nodes.to_vec();
    let mut parts = Vec::new();
    while let Some(seed) = left.pop() {
        let mut part = vec![seed];
        let mut k = 0;
        while k < part.len() {
            let u = part[k];
            let (joined, rest): (Vec<usize>, Vec<usize>) = left
                .iter()
                .partition(|&&v| lorentz(&roots[u], &roots[v]) != 0);
            part.extend(joined);
            left = rest;
            k += 1;
        }
        parts.push(part);
    }
    parts
}

fn elliptic(roots: &[Doubled], nodes: &[usize]) -> bool {
    positive_definite(&gram(roots, nodes))
}

fn parabolic(roots: &[Doubled], nodes: &[usize]) -> bool {
    components(roots, nodes)
        .iter()
        .all(|part| affine(&gram(roots, part)))
}

fn subsets(n: usize, size: usize) -> Vec<Vec<usize>> {
    if size == 0 {
        return vec![Vec::new()];
    }
    (size - 1..n)
        .flat_map(|last| {
            subsets(last, size - 1).into_iter().map(move |mut s| {
                s.push(last);
                s
            })
        })
        .collect()
}

/// Vinberg's criterion for a Coxeter polytope in hyperbolic `dimension`-space
/// whose roots pair to 0 or −1: it has finite volume when it has an edge and
/// every edge, an elliptic subdiagram of rank `dimension − 1`, has exactly two
/// ends. An end is one more node keeping the diagram elliptic (a vertex) or a
/// parabolic diagram of rank `dimension − 1` containing the edge (an ideal
/// vertex).
fn finite_volume(roots: &[Doubled], dimension: usize) -> bool {
    let mut edges = 0;
    for edge in subsets(roots.len(), dimension - 1) {
        if !elliptic(roots, &edge) {
            continue;
        }
        edges += 1;
        let rest: Vec<usize> = (0..roots.len()).filter(|i| !edge.contains(i)).collect();
        let mut ends = 0;
        for mask in 1..1u32 << rest.len() {
            let mut nodes = edge.clone();
            nodes.extend(
                (0..rest.len())
                    .filter(|&k| mask >> k & 1 == 1)
                    .map(|k| rest[k]),
            );
            let vertex = nodes.len() == edge.len() + 1 && elliptic(roots, &nodes);
            let ideal = nodes.len() - components(roots, &nodes).len() == dimension - 1
                && parabolic(roots, &nodes);
            ends += usize::from(vertex || ideal);
        }
        if ends != 2 {
            return false;
        }
    }
    edges > 0
}

/// The roots at doubled time `time` that pair nonpositively with the Dₙ simple
/// roots below: x₁ ≤ ⋯ ≤ xₙ₋₁ ≤ −|xₙ|.
fn candidates(n: usize, time: i64) -> Vec<Doubled> {
    let mut found = Vec::new();
    let budget = time * time + 8;
    descend(
        n,
        time,
        budget,
        budget,
        &mut Vec::with_capacity(n),
        &mut found,
    );
    found
}

fn descend(
    n: usize,
    time: i64,
    budget: i64,
    cap: i64,
    sizes: &mut Vec<i64>,
    found: &mut Vec<Doubled>,
) {
    let parity = time % 2;
    if sizes.len() == n - 1 {
        for last in (parity..=cap).step_by(2).filter(|s| s * s == budget) {
            for sign in if last == 0 { vec![1] } else { vec![1, -1] } {
                let mut root: Doubled = sizes.iter().map(|y| -y).collect();
                root.extend([sign * last, time]);
                if in_lattice(&root) {
                    found.push(root);
                }
            }
        }
        return;
    }
    let after = (n - 1 - sizes.len()) as i64;
    for size in (parity..=cap).step_by(2) {
        let left = budget - size * size;
        if left < after * parity {
            break;
        }
        if left <= after * size * size {
            sizes.push(size);
            descend(n, time, left, size, sizes, found);
            sizes.pop();
        }
    }
}

/// Vinberg's algorithm for II_(n,1) from the controlling vector (0 | 1). The
/// roots orthogonal to it form Dₙ; candidates follow in increasing time, each
/// kept if it pairs nonpositively with every root kept before. It stops at the
/// first finite-volume polytope, or `None` after `levels` doubled times.
fn vinberg(n: usize, levels: i64) -> Option<Vec<Doubled>> {
    let mut roots: Vec<Doubled> = (0..n - 1)
        .map(|i| {
            let mut r = vec![0; n + 1];
            (r[i], r[i + 1]) = (2, -2);
            r
        })
        .collect();
    let mut fork = vec![0; n + 1];
    (fork[n - 2], fork[n - 1]) = (2, 2);
    roots.push(fork);
    for time in 1..=levels {
        let before = roots.len();
        for root in candidates(n, time) {
            if roots.iter().all(|s| lorentz(&root, s) <= 0) {
                roots.push(root);
            }
        }
        if roots.len() > before && finite_volume(&roots, n) {
            return Some(roots);
        }
    }
    None
}

/// For an invertible Gram matrix A, solve Ay = 1 by Cramer's rule. Then
/// ρ = −Σyᵢαᵢ pairs to −1 with every simple root, and ρ² = yᵀAy = Σyᵢ.
fn weyl_norm(a: &[Vec<i64>]) -> i64 {
    let det = determinant(a).unwrap();
    let total: i64 = (0..a.len())
        .map(|i| {
            let replaced: Vec<Vec<i64>> = a
                .iter()
                .map(|row| {
                    row.iter()
                        .enumerate()
                        .map(|(j, &x)| if j == i { 1 } else { x })
                        .collect()
                })
                .collect();
            determinant(&replaced).unwrap()
        })
        .sum();
    assert_eq!(total % det, 0);
    total / det
}

fn e8() -> Cartan {
    Cartan::star([1, 2, 4]).unwrap()
}

fn e10() -> Cartan {
    Cartan::star([1, 2, 6]).unwrap()
}

/// (−2(n−1), …, −2, 0 | 2t): the Weyl vector found below for II_(n,1).
fn staircase(n: usize, time: i64) -> Doubled {
    (0..n as i64)
        .rev()
        .map(|k| -2 * k)
        .chain([2 * time])
        .collect()
}

/// Every root pairs to −1 with ρ, and the roots of `blocks` pair to zero
/// across blocks, have the given star Gram matrices, and span the lattice.
/// Then ρ is the sum of the blocks' Weyl vectors, and its norm is the sum of
/// theirs.
fn splits(roots: &[Doubled], rho: &[i64], blocks: &[(&[usize], Cartan)]) -> i64 {
    assert!(in_lattice(rho));
    for root in roots {
        assert!(in_lattice(root) && lorentz(root, root) == 2, "{root:?}");
        assert_eq!(lorentz(rho, root), -1, "{root:?}");
    }
    let all: Vec<usize> = blocks
        .iter()
        .flat_map(|(nodes, _)| nodes.iter().copied())
        .collect();
    assert_eq!(all.len(), rho.len());
    assert_eq!(determinant(&gram(roots, &all)).map(i64::abs), Some(1));
    for (k, (nodes, cartan)) in blocks.iter().enumerate() {
        assert_eq!(gram(roots, nodes), cartan.rows());
        for (other, _) in &blocks[k + 1..] {
            assert!(
                nodes
                    .iter()
                    .all(|&i| other.iter().all(|&j| lorentz(&roots[i], &roots[j]) == 0))
            );
        }
    }
    blocks
        .iter()
        .map(|(_, cartan)| weyl_norm(cartan.rows()))
        .sum()
}

#[test]
fn e8_and_e10_have_weyl_norms_620_and_minus_1240() {
    // Freudenthal–de Vries: ρ² = h(h + 1)n/12 with Coxeter number h = 30.
    assert_eq!(weyl_norm(e8().rows()), 30 * 31 * 8 / 12);
    assert_eq!(weyl_norm(e8().rows()), 620);
    assert_eq!(weyl_norm(e10().rows()), -1240);
    assert_eq!(e10().determinant(), Some(-1));
}

#[test]
fn vinberg_stops_at_e10_for_ii_9_1() {
    let roots = vinberg(9, 8).unwrap();
    assert_eq!(roots.len(), 10);
    assert_eq!(roots[9], [-1, -1, -1, -1, -1, -1, -1, -1, 1, 1]);
    let norm = splits(
        &roots,
        &staircase(9, 38),
        &[(&[6, 8, 7, 9, 5, 4, 3, 2, 1, 0], e10())],
    );
    assert_eq!(norm, -1240);
    assert_eq!(lorentz(&staircase(9, 38), &staircase(9, 38)), -1240);
}

#[test]
fn ii_17_1_has_nineteen_simple_roots_and_its_weyl_vector_is_e8_plus_e10() {
    let roots = vinberg(17, 8).unwrap();
    assert_eq!(roots.len(), 19);
    let rho = staircase(17, 46);
    let norm = splits(
        &roots,
        &rho,
        &[
            (&[2, 17, 1, 0, 3, 4, 5, 6], e8()),
            (&[14, 15, 16, 18, 13, 12, 11, 10, 9, 8], e10()),
        ],
    );
    assert_eq!(norm, 620 - 1240);
    assert_eq!(lorentz(&rho, &rho), -620);
}

/// 2(x₀, …, x₂₄ | t) with x read from `entry`.
fn leech(entry: impl Fn(usize) -> i64, time: i64) -> Doubled {
    (0..25).map(entry).chain([time]).collect()
}

#[test]
fn leech_roots_split_as_e8_e8_e10_so_conways_vector_is_null() {
    let w = leech(|i| 2 * i as i64, 140);
    assert!(in_lattice(&w));
    assert_eq!(lorentz(&w, &w), 0);
    // w pairs to one with e₁ − e₀, so it is primitive.
    assert_eq!(lorentz(&w, &leech(|i| [-2, 2, 0][i.min(2)], 0)), 1);

    // The chain eᵢ − eᵢ₊₁ cut at 8 and 16, plus four roots off the chain.
    let chain = |k: usize| {
        leech(
            |i| {
                if i == k {
                    2
                } else if i == k + 1 {
                    -2
                } else {
                    0
                }
            },
            0,
        )
    };
    let mut roots: Vec<Doubled> = (0..24).map(chain).collect();
    let fork = 24;
    roots.push(leech(|i| if i < 2 { -2 } else { 0 }, 0));
    let short = 25;
    roots.push(leech(|i| if i >= 22 { 2 } else { 0 }, 2));
    let long = 26;
    roots.push(leech(|i| if i >= 14 { 2 } else { 0 }, 6));
    let half = 27;
    roots.push(leech(|i| if i < 17 { 1 } else { 3 }, 9));

    let norm = splits(
        &roots,
        &w,
        &[
            (&[1, 0, fork, half, 2, 3, 4, 5, 6, 7], e10()),
            (&[13, long, 14, 15, 12, 11, 10, 9], e8()),
            (&[21, short, 22, 23, 20, 19, 18, 17], e8()),
        ],
    );
    assert_eq!(norm, 620 + 620 - 1240);
}
