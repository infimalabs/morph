//! Plastic in ordered Cartan diagrams with cycles: small-rank exclusions,
//! a five-node nonsymmetrizable example and closed symmetric lifts.
use super::{Poly, mul};
use morph::{experimental::cartan, ring::Plastic};

#[path = "plastic/closed.rs"]
mod closed;
#[path = "plastic_screen.rs"]
mod screen;

const MAX: usize = 7;
type Cartan = [[i64; MAX]; MAX];

/// A prime where x³ − x − 1 splits, and one of its roots there.
const PRIME: i64 = 1_000_033;
const ROOT: i64 = 472_233;

/// Visit every Cartan matrix on `n` labelled nodes whose off-diagonal pairs
/// are both zero or both drawn from `entries`. Relabelling the nodes runs
/// every product order; in the fixed product s₀⋯sₙ₋₁ the last label acts first.
fn for_each_cartan(n: usize, entries: &[i64], visit: impl FnMut(&Cartan)) {
    for_each_sparse_cartan(n, entries, n * (n - 1) / 2, visit);
}

/// The same, restricted to diagrams with at most `max_edges` edges.
fn for_each_sparse_cartan(
    n: usize,
    entries: &[i64],
    max_edges: usize,
    mut visit: impl FnMut(&Cartan),
) {
    let pairs: Vec<(usize, usize)> = (0..n)
        .flat_map(|i| (i + 1..n).map(move |j| (i, j)))
        .collect();
    let options: Vec<(i64, i64)> = entries
        .iter()
        .flat_map(|&a| entries.iter().map(move |&b| (a, b)))
        .collect();
    for mask in 0_u32..1 << pairs.len() {
        if mask.count_ones() as usize > max_edges {
            continue;
        }
        let edges: Vec<_> = (0..pairs.len())
            .filter(|t| mask >> t & 1 == 1)
            .map(|t| pairs[t])
            .collect();
        let mut a = [[0; MAX]; MAX];
        for (i, row) in a.iter_mut().enumerate().take(n) {
            row[i] = 2;
        }
        let mut digits = vec![0; edges.len()];
        loop {
            for (&(i, j), &d) in edges.iter().zip(&digits) {
                (a[i][j], a[j][i]) = options[d];
            }
            visit(&a);
            let Some(k) = digits.iter().position(|&d| d + 1 < options.len()) else {
                break;
            };
            digits[k] += 1;
            digits[..k].fill(0);
        }
    }
}

fn exact(n: usize, a: &Cartan) -> Poly {
    let rows = a[..n].iter().map(|row| row[..n].to_vec()).collect();
    let law = cartan::Cartan::new(rows).unwrap().coxeter_law().unwrap();
    law.into_iter().map(i128::from).collect()
}

/// Whether x³ − x − 1 or its reflection x³ − x + 1 divides p.
fn plastic_divides(p: &[i128]) -> bool {
    let reflected: Poly = p
        .iter()
        .enumerate()
        .map(|(i, &c)| if i % 2 == 0 { c } else { -c })
        .collect();
    [p, &reflected]
        .into_iter()
        .any(|p| Plastic::from_polynomial(p).unwrap() == Plastic([0; 3]))
}

/// det(xU + L) modulo the prime, splitting A = U + L into unitriangular
/// halves. This is the Coxeter polynomial evaluated at x.
fn split_determinant(n: usize, a: &Cartan, x: i64) -> i64 {
    let mut m = [[0; MAX]; MAX];
    for i in 0..n {
        for j in 0..n {
            let entry = match i.cmp(&j) {
                std::cmp::Ordering::Less => x * a[i][j],
                std::cmp::Ordering::Equal => x + 1,
                std::cmp::Ordering::Greater => a[i][j],
            };
            m[i][j] = entry.rem_euclid(PRIME);
        }
    }
    let power = |mut b: i64, mut e: i64| {
        let mut r = 1;
        while e > 0 {
            if e & 1 == 1 {
                r = r * b % PRIME;
            }
            b = b * b % PRIME;
            e >>= 1;
        }
        r
    };
    let mut det = 1;
    for c in 0..n {
        let Some(p) = (c..n).find(|&r| m[r][c] != 0) else {
            return 0;
        };
        if p != c {
            m.swap(p, c);
            det = PRIME - det;
        }
        det = det * m[c][c] % PRIME;
        let inverse = power(m[c][c], PRIME - 2);
        let pivot = m[c];
        for row in &mut m[c + 1..n] {
            let f = row[c] * inverse % PRIME;
            for (cell, &above) in row[c..n].iter_mut().zip(&pivot[c..n]) {
                *cell = (*cell - f * above).rem_euclid(PRIME);
            }
        }
    }
    det % PRIME
}

/// Exact verdict; the modular evaluation at plastic's two signed roots only
/// skips the exact polynomial when it already certifies a nonzero value.
fn carries_plastic(n: usize, a: &Cartan) -> bool {
    [ROOT, PRIME - ROOT]
        .iter()
        .any(|&x| split_determinant(n, a, x) == 0)
        && plastic_divides(&exact(n, a))
}

/// The sum S of edge products, and the cycle products |Π| over directed
/// cycles of length at least three that step to a higher index at all but
/// one step (`top`) or at exactly one step (`bottom`).
fn end_sums(n: usize, a: &Cartan) -> (i128, i128, i128) {
    fn walk(a: &Cartan, n: usize, path: &mut Vec<usize>, sums: &mut (i128, i128)) {
        let (start, last) = (path[0], path[path.len() - 1]);
        if path.len() >= 3 && a[last][start] != 0 {
            let closed = path.iter().zip(path.iter().skip(1).chain([&start]));
            let product: i128 = closed.clone().map(|(&i, &j)| i128::from(a[i][j])).product();
            let up = closed.filter(|(i, j)| i < j).count();
            if up == path.len() - 1 {
                sums.0 += product.abs();
            }
            if up == 1 {
                sums.1 += product.abs();
            }
        }
        for next in start + 1..n {
            if a[last][next] != 0 && !path.contains(&next) {
                path.push(next);
                walk(a, n, path, sums);
                path.pop();
            }
        }
    }
    let edges = (0..n)
        .flat_map(|i| (i + 1..n).map(move |j| i128::from(a[i][j] * a[j][i])))
        .sum();
    let mut sums = (0, 0);
    for start in 0..n {
        walk(a, n, &mut vec![start], &mut sums);
    }
    (edges, sums.0, sums.1)
}

#[test]
fn every_coxeter_polynomial_ends_in_one_and_three_nodes_never_carry_plastic() {
    assert_eq!((ROOT.pow(3) - ROOT - 1) % PRIME, 0);
    for_each_cartan(3, &[-1, -2, -3, -4, -5], |a| {
        let p = exact(3, a);
        // Both unitriangular halves have determinant one.
        assert_eq!((p[0], p[3]), (1, 1), "{a:?}");
        // The middle coefficients are 3 − M − t, where M sums the edge
        // products and t is the triangle product read in each direction.
        let a = a.map(|row| row.map(i128::from));
        let edges = a[0][1] * a[1][0] + a[0][2] * a[2][0] + a[1][2] * a[2][1];
        let up = -a[0][1] * a[1][2] * a[2][0];
        let down = -a[0][2] * a[2][1] * a[1][0];
        assert_eq!((p[2], p[1]), (3 - edges - up, 3 - edges - down), "{a:?}");
        assert!(!plastic_divides(&p), "{a:?}");
    });
}

#[test]
fn the_split_determinant_is_the_coxeter_polynomial() {
    for (n, entries) in [(3, &[-1, -3][..]), (4, &[-1, -2][..]), (5, &[-1][..])] {
        for_each_cartan(n, entries, |a| {
            let p = exact(n, a);
            for x in [ROOT, 12_345] {
                let value = p
                    .iter()
                    .rev()
                    .fold(0, |v, &c| (v * i128::from(x) + c).rem_euclid(PRIME.into()));
                assert_eq!(i128::from(split_determinant(n, a, x)), value, "{a:?}");
            }
        });
    }
}

#[test]
fn the_end_coefficients_read_edges_and_extreme_cycles() {
    let check = |n: usize, a: &Cartan| {
        let p = exact(n, a);
        let (edges, top, bottom) = end_sums(n, a);
        let n = n as i128;
        assert_eq!(p[p.len() - 2], n - edges - top, "{a:?}");
        assert_eq!(p[1], n - edges - bottom, "{a:?}");
    };
    for_each_cartan(4, &[-1, -3], |a| check(4, a));
    // A fixed pseudorandom sample of five-node matrices, entries 0 to −3.
    let mut state = 1_u64;
    let mut draw = || {
        state = state
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1);
        (state >> 33) as i64 % 4
    };
    for _ in 0..3000 {
        let mut a = [[0; MAX]; MAX];
        for (i, row) in a.iter_mut().enumerate().take(5) {
            row[i] = 2;
        }
        for (i, j) in (0..5).flat_map(|i| (i + 1..5).map(move |j| (i, j))) {
            if draw() != 0 {
                (a[i][j], a[j][i]) = (-1 - draw() % 3, -1 - draw() % 3);
            }
        }
        check(5, &a);
    }
}

#[test]
fn symmetrizable_rank_six_plastic_candidates_have_too_little_edge_weight() {
    // Reciprocity forces the whole law at rank six. Each end coefficient
    // c₅ = 6 − S − T gives an upper bound on S, since T ≥ 0.
    for (cubic, reciprocal, expected, edge_cap) in [
        ([-1, -1, 0, 1], [-1, 0, 1, 1], [1, 1, -1, -3, -1, 1, 1], 5),
        ([1, -1, 0, 1], [1, 0, -1, 1], [1, -1, -1, 3, -1, -1, 1], 7),
    ] {
        let law = mul(&cubic, &reciprocal);
        assert_eq!(law, expected);
        assert_eq!(6 - law[5], edge_cap);
        // Three eigenvalues above 2 have sum > 6. The other three sum to
        // its negative, so the two Cauchy–Schwarz bounds both exceed 12.
        assert!(2 * edge_cap <= 2 * 6 * 6 / 3);
    }
}

#[test]
fn a_five_node_nonsymmetrizable_diagram_carries_minus_plastic() {
    let mut a = [[0; MAX]; MAX];
    for (row, entries) in a.iter_mut().zip([
        [2, -1, -3, 0, -3],
        [-1, 2, 0, -1, -2],
        [-1, 0, 2, -3, 0],
        [0, -1, -3, 2, 0],
        [-1, -1, 0, 0, 2],
    ]) {
        row[..5].copy_from_slice(&entries);
    }
    // (x³ − x + 1)(x² − 16x + 1): eigenvalues −ρ, −β, −β̄ and 8 ± 3√7.
    assert_eq!(exact(5, &a), mul(&[1, -1, 0, 1], &[1, -16, 1]));
    assert!(carries_plastic(5, &a));
    // A diagonal symmetrizer would force equal products around this triangle.
    assert_eq!(
        (a[0][1] * a[1][4] * a[4][0], a[0][4] * a[4][1] * a[1][0]),
        (-2, -3)
    );
}

// Number nodes by lap order, not by cyclic order around the support.
fn six_node_cycle(
    cycle: &[usize],
    forward: &[i64],
    reverse: &[i64],
    extra: &[(usize, usize, i64)],
) -> Cartan {
    let mut a = [[0; MAX]; MAX];
    for (i, row) in a[..6].iter_mut().enumerate() {
        row[i] = 2;
    }
    for (i, &u) in cycle.iter().enumerate() {
        let v = cycle[(i + 1) % cycle.len()];
        a[u][v] = -forward[i];
        a[v][u] = -reverse[i];
    }
    for &(u, v, w) in extra {
        a[u][v] = -w;
        a[v][u] = -1;
    }
    a
}

#[test]
fn six_node_reversal_reads_only_the_cycle_and_its_exterior() {
    let tail3 = &[(0, 3, 17), (3, 4, 3), (4, 5, 1)][..];
    let tail2 = &[(0, 4, 17), (4, 5, 3)][..];
    // Expected (c5-c1,c4-c2) per unit of low minus high cycle product.
    for (cycle, extra, d, e) in [
        (&[0, 1, 2][..], tail3, 1, -2),
        (&[0, 1, 2], &[(0, 3, 17), (1, 4, 3), (2, 5, 1)], 1, 2),
        (&[0, 1, 2, 3], tail2, 1, -1),
        (&[0, 2, 1, 3], tail2, 0, 0),
        (&[0, 1, 2, 3, 4], &[(0, 5, 17)], 1, 1),
        (&[0, 1, 3, 2, 4], &[(0, 5, 17)], 0, 1),
        (&[0, 1, 2, 3, 4, 5], &[], 1, 0),
        (&[0, 1, 3, 2, 4, 5], &[], 0, 1),
        (&[0, 3, 1, 4, 2, 5], &[], 0, 0),
    ] {
        for (a, b) in [(11, 2), (2, 11), (3, 3)] {
            let mut fwd = [1; 6];
            fwd[0] = a;
            let mut rev = [1; 6];
            rev[0] = b;
            let p = exact(6, &six_node_cycle(cycle, &fwd, &rev, extra));
            let skew = i128::from(b - a);
            assert_eq!((p[5] - p[1], p[4] - p[2]), (d * skew, e * skew));
            assert_ne!(Plastic::from_polynomial(&p).unwrap(), Plastic([0; 3]));
        }
    }
}

#[test]
fn six_node_reversal_survivors_still_fail_the_half_turn() {
    for k in [1, 2, 17, 103] {
        let a = six_node_cycle(
            &[0, 1, 3, 2, 4, 5],
            &[1, k, 1, 1, 1, 1],
            &[2, 1, 2 * k, 1, 1, 1],
            &[],
        );
        let p = exact(6, &a);
        let s = 5 + 3 * i128::from(k);
        assert_eq!((p[1], p[5], p[4] - p[2]), (6 - s, 6 - s, s - 5));
        assert_eq!(p[4] - p[2], p[5] - 2 * p[1] + 1);
        assert_eq!(p.iter().rev().fold(0, |acc, c| c - acc), 0);
        assert!(3 - p[1] - p[5] >= 3);
        assert_ne!(Plastic::from_polynomial(&p).unwrap(), Plastic([0; 3]));
    }
    // K2,4: there is no spanning cover, even with a large asymmetric entry.
    let a = six_node_cycle(
        &[0, 2, 1, 3],
        &[17, 1, 1, 1],
        &[1; 4],
        &[(0, 4, 1), (0, 5, 1), (1, 4, 1), (1, 5, 1)],
    );
    let p = exact(6, &a);
    assert_eq!(p.iter().rev().fold(0, |acc, c| c - acc), 0);
    assert!(3 - p[1] - p[5] >= 3);
}

#[test]
fn no_small_cartan_matrix_carries_plastic() {
    let searched = [(4, &[-1, -2, -3][..]), (5, &[-1][..]), (6, &[-1][..])];
    for (n, entries) in searched {
        for_each_cartan(n, entries, |a| assert!(!carries_plastic(n, a), "{a:?}"));
    }
    // Weighted six-node diagrams with at most four edges.
    for_each_sparse_cartan(6, &[-1, -2], 4, |a| {
        assert!(!carries_plastic(6, a), "{a:?}");
    });
}
