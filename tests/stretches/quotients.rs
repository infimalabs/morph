use super::certificates::{shape, tree_of};
use super::classes::{Classes, four_classes};
use super::hypertrees::permutations;
use super::polynomial::{characteristic, evaluate, irreducible, multiply};
use super::splits::{quartic_law, three_type_tree};
use std::collections::BTreeSet;

/// The square root of a square.
fn exact_root(n: i128) -> Option<i128> {
    let root = (n as f64).sqrt().round() as i128;
    (root * root == n).then_some(root)
}

/// Four classes linked in any way: the diagonal of S - 4, increasing, and
/// the link products in the order 12, 13, 23, 14, 24, 34.
type LinkedFour = ([i128; 4], [i128; 6]);

/// The three lower elementary symmetric functions of the eigenvalues of a
/// symmetric 4 by 4 matrix with this diagonal and these squared entries, or
/// nothing when the entries around some cycle have an irrational product.
fn linked_coefficients(x: [i128; 4], p: [i128; 6]) -> Option<[i128; 3]> {
    let [x1, x2, x3, x4] = x;
    let [p12, p13, p23, p14, p24, p34] = p;
    let pairs = x1 * (x2 + x3 + x4) + x2 * (x3 + x4) + x3 * x4;
    let triangle = |i: i128, j: i128, k: i128, jk: i128, ik: i128, ij: i128| {
        Some(i * j * k - i * jk - j * ik - k * ij + 2 * exact_root(ij * ik * jk)?)
    };
    let (t123, t124) = (
        triangle(x1, x2, x3, p23, p13, p12)?,
        triangle(x1, x2, x4, p24, p14, p12)?,
    );
    let (t134, t234) = (
        triangle(x1, x3, x4, p34, p14, p13)?,
        triangle(x2, x3, x4, p34, p24, p23)?,
    );
    // Expand the determinant along the last class: the block of the first
    // three, less each link's cofactor, with the cross terms as cycles.
    let c123 = exact_root(p12 * p13 * p23)?;
    let squares = exact_root(p12 * p23 * p34 * p14)?
        + exact_root(p12 * p24 * p34 * p13)?
        + exact_root(p13 * p23 * p24 * p14)?;
    let (c124, c134, c234) = (
        exact_root(p12 * p14 * p24)?,
        exact_root(p13 * p14 * p34)?,
        exact_root(p23 * p24 * p34)?,
    );
    let determinant = x1 * x2 * x3 * x4
        - (p12 * x3 * x4
            + p13 * x2 * x4
            + p14 * x2 * x3
            + p23 * x1 * x4
            + p24 * x1 * x3
            + p34 * x1 * x2)
        + (p12 * p34 + p13 * p24 + p14 * p23)
        + 2 * (c123 * x4 + c124 * x3 + c134 * x2 + c234 * x1)
        - 2 * squares;
    Some([
        pairs - p.iter().sum::<i128>(),
        t123 + t124 + t134 + t234,
        determinant,
    ])
}

/// Every positive definite symmetric 4 by 4 matrix with a positive integer
/// diagonal summing to `e[0]`, non-negative integer squared entries,
/// integer products around each cycle, and the other elementary symmetric
/// functions `e[1..]`, in one form for each under renaming classes; and the
/// number of candidates tried.
fn linked_four(e: [i128; 4]) -> (BTreeSet<LinkedFour>, u64) {
    let most = (e[0] * e[0] / 4) as usize;
    // core[n] is n less its square factors; a b v is a square exactly when
    // v has the core of core[a] core[b].
    let mut core: Vec<usize> = (0..=most * most).collect();
    for k in 2..=most {
        for n in (k * k..=most * most).step_by(k * k) {
            while core[n].is_multiple_of(k * k) {
                core[n] /= k * k;
            }
        }
    }
    let mut with_core = vec![vec![0_i128]; most * most + 1];
    for v in 1..=most {
        with_core[core[v]].push(v as i128);
    }
    let free: Vec<i128> = (0..=most as i128).collect();
    let closing = |a: i128, b: i128| match a * b {
        0 => &free,
        _ => &with_core[core[core[a as usize] * core[b as usize]]],
    };
    let (mut found, mut tried) = (BTreeSet::new(), 0);
    for x1 in 1..=e[0] / 4 {
        for x2 in x1..=(e[0] - x1) / 3 {
            for x3 in x2..=(e[0] - x1 - x2) / 2 {
                let x = [x1, x2, x3, e[0] - x1 - x2 - x3];
                // A linked pair is positive definite, which caps its product.
                let cap = |i: usize, j: usize| x[i] * x[j] - 1;
                let total = x1 * (x[1] + x[2] + x[3]) + x2 * (x[2] + x[3]) + x3 * x[3] - e[1];
                for p12 in 0..=cap(0, 1).min(total) {
                    for p13 in 0..=cap(0, 2).min(total - p12) {
                        let top = cap(1, 2).min(total - p12 - p13);
                        for &p23 in closing(p12, p13).iter().take_while(|&&v| v <= top) {
                            let left = total - p12 - p13 - p23;
                            for p14 in 0..=cap(0, 3).min(left) {
                                let top = cap(1, 3).min(left - p14);
                                for &p24 in closing(p12, p14).iter().take_while(|&&v| v <= top) {
                                    let p = [p12, p13, p23, p14, p24, left - p14 - p24];
                                    if p[5] > cap(2, 3) {
                                        continue;
                                    }
                                    tried += 1;
                                    if linked_coefficients(x, p) != Some([e[1], e[2], e[3]]) {
                                        continue;
                                    }
                                    // Rename classes of equal diagonal to the least list of products.
                                    let at = |i: usize, j: usize| {
                                        p[i.max(j) * (i.max(j) - 1) / 2 + i.min(j)]
                                    };
                                    let mut least = p;
                                    for s in permutations(4) {
                                        if (0..4).all(|i| x[s[i]] == x[i]) {
                                            let q =
                                                [(0, 1), (0, 2), (1, 2), (0, 3), (1, 3), (2, 3)]
                                                    .map(|(i, j)| at(s[i], s[j]));
                                            least = least.min(q);
                                        }
                                    }
                                    found.insert((x, least));
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    (found, tried)
}

/// The elementary symmetric functions of the roots of `h` less 4 each.
fn above_four(h: &[i128]) -> [i128; 4] {
    let e2 = h[2] + 12 * h[3] + 96;
    let e3 = -(h[1] + 8 * h[2] + 48 * h[3] + 256);
    [-h[3] - 16, e2, e3, evaluate(h, 4)]
}

/// The only four-class matrices, classes linked in any way, of the four
/// laws that no class tree settles: one each for two of them, both around
/// a triangle of classes.
const TRIANGLE_FORMS: [((i128, i128, i128), LinkedFour); 2] = [
    ((18, 46, 17), ([4, 4, 7, 12], [9, 17, 17, 0, 1, 0])),
    ((18, 52, 17), ([4, 6, 7, 10], [1, 1, 25, 17, 0, 0])),
];

#[test]
fn linked_classes_match_a_determinant() {
    // Entries 1, 1, 2, 1, 1, 2 off the diagonal 3, 4, 5, 6 link every two
    // classes, so each triangle and each four-cycle enters the determinant.
    let (x, t) = ([3, 4, 5, 6], [1, 1, 2, 1, 1, 2]);
    let entry = |i: usize, j: usize| t[i.max(j) * (i.max(j) - 1) / 2 + i.min(j)];
    let cell = |i: usize, j: usize| if i == j { x[i] } else { entry(i, j) };
    let matrix: Vec<Vec<i128>> = (0..4)
        .map(|i| (0..4).map(|j| cell(i, j)).collect())
        .collect();
    let law = characteristic(&matrix);
    let e = [-law[3], law[2], -law[1], law[0]];
    let p = t.map(|v| v * v);
    assert_eq!(linked_coefficients(x, p), Some([e[1], e[2], e[3]]));
    assert!(linked_four(e).0.contains(&(x, p)));
    for ((a, b, c), (x, p)) in TRIANGLE_FORMS {
        let e = above_four(&quartic_law(a, b, c));
        assert_eq!(x.iter().sum::<i128>(), e[0]);
        assert_eq!(linked_coefficients(x, p), Some([e[1], e[2], e[3]]));
    }
}

/// The four-class matrices of a law, classes linked in any way.
fn linked_forms((a, b, c): (i128, i128, i128)) -> BTreeSet<LinkedFour> {
    linked_four(above_four(&quartic_law(a, b, c))).0
}

/// The class paths and stars of a law in the form `linked_four` lists.
fn tree_forms((a, b, c): (i128, i128, i128)) -> BTreeSet<LinkedFour> {
    let form = |class: &Classes| {
        let mut order = [0, 1, 2, 3];
        order.sort_by_key(|&i| class.diagonal[i]);
        let rank = |v: usize| order.iter().position(|&i| i == v).unwrap();
        let mut p = [0; 6];
        for &(i, j, product) in &class.links {
            let (lo, hi) = (rank(i).min(rank(j)), rank(i).max(rank(j)));
            p[hi * (hi - 1) / 2 + lo] = product;
        }
        (order.map(|i| class.diagonal[i] - 4), p)
    };
    four_classes(&quartic_law(a, b, c))
        .iter()
        .map(form)
        .collect()
}

#[test]
fn two_unsettled_quartics_have_no_four_class_matrix() {
    assert!(linked_forms((17, 24, 10)).is_empty());
    assert!(linked_forms((17, 49, 15)).is_empty());
    // A law with class paths has those two matrices and no other.
    assert_eq!(linked_forms((17, 54, 16)), tree_forms((17, 54, 16)));
    assert_eq!(tree_forms((17, 54, 16)).len(), 2);
}

/// If h is irreducible of degree four, a proper factor of h(x²) must
/// pick one square root of each conjugate and have degree four (tower
/// law). The other factor is its reflection. Try their coefficients in
/// a small field: failure there rules out monic integer factors.
fn reflection_pair_mod(h: &[i128], p: i128) -> bool {
    let target = [h[0], h[1], h[2], h[3]].map(|c| c.rem_euclid(p));
    (0..p).any(|d| {
        d * d % p == target[0]
            && (0..p).any(|a| {
                (0..p).any(|b| {
                    (2 * b - a * a).rem_euclid(p) == target[3]
                        && (0..p).any(|c| {
                            (2 * b * d - c * c).rem_euclid(p) == target[1]
                                && (b * b + 2 * d - 2 * a * c).rem_euclid(p) == target[2]
                        })
                })
            })
    })
}

/// The characteristic polynomial is F - G when the root diagonal is 1:
/// F is the loop-free polynomial, G its root-deleted minor. Opposite
/// parity separates the two. Their first edge sums differ by the total
/// incident link weight, necessarily positive on a nonsingleton support.
fn folded_incident_weight(poly: &[i128]) -> i128 {
    let n = poly.len() - 1;
    -poly[n - 2] - poly[n - 3]
}

#[test]
fn nine_class_folded_root_cannot_be_attached() {
    let control = characteristic(&[vec![1, 2, 0], vec![1, 0, 3], vec![0, 1, 0]]);
    assert_eq!(folded_incident_weight(&control), 2);
    for (a, b, c, p) in [(17, 24, 10, 11), (18, 46, 17, 13), (18, 52, 17, 5)] {
        let h = quartic_law(a, b, c);
        assert!(irreducible(&h));
        assert!(!reflection_pair_mod(&h, p));
        let mut even = vec![0; 9];
        even.iter_mut().step_by(2).zip(h).for_each(|(u, v)| *u = v);
        assert_eq!(folded_incident_weight(&multiply(&[-1, 1], &even)), 0);
    }
}

/// The smaller color has four classes since the off-diagonal block has
/// rank four. On a class support tree a triangle in its square must use
/// one common connector. Thus its three link products are xy,xz,yz for
/// positive integer edge products x,y,z.
#[test]
#[ignore = "exhausts squared four-class forms; run with --release"]
fn nine_class_unfolded_quotients_have_no_connector_factorization() {
    let possible = |a: i128, b: i128, c: i128| {
        [(a, b, c), (a, c, b), (b, c, a)]
            .into_iter()
            .all(|(a, b, c)| a * b % c == 0 && exact_root(a * b / c).is_some())
    };
    assert!(possible(6, 10, 15)); // one connector with edge products 2,3,5
    for (law, expected) in [((17, 24, 10), 0), ((18, 46, 17), 1), ((18, 52, 17), 1)] {
        let forms = linked_forms(law);
        assert_eq!(forms.len(), expected);
        for (_, [a, b, c, ..]) in forms {
            assert!(a > 0 && b > 0 && c > 0 && !possible(a, b, c));
        }
    }
}

#[test]
#[ignore = "lists the four-class matrices of three laws; run in release on one thread"]
fn two_unsettled_quartics_have_one_triangle_matrix_each() {
    for (law, form) in TRIANGLE_FORMS {
        assert_eq!(linked_forms(law), BTreeSet::from([form]));
    }
    assert_eq!(linked_forms((17, 42, 16)), tree_forms((17, 42, 16)));
    assert_eq!(tree_forms((17, 42, 16)).len(), 1);
}

/// I - uB + u²(D - I) at the integer `u`, with D the row sums of `b`: the
/// degrees for an adjacency matrix, and for a class matrix on all nodes the
/// degree of a node of each class.
fn zeta_matrix(b: &[Vec<i128>], u: i128) -> Vec<Vec<i128>> {
    let row = |i: usize| {
        let degree: i128 = b[i].iter().sum();
        let cell = |j: usize| i128::from(i == j) * (1 + u * u * (degree - 1)) - u * b[i][j];
        (0..b.len()).map(cell).collect()
    };
    (0..b.len()).map(row).collect()
}

/// The determinant by fraction-free elimination. A row already clear under
/// a pivot equal to the one before is left alone, which keeps a tree
/// eliminated leaves first in small numbers.
fn exact_determinant(mut m: Vec<Vec<i128>>) -> i128 {
    let n = m.len();
    let (mut sign, mut last) = (1, 1);
    for k in 0..n.saturating_sub(1) {
        if m[k][k] == 0 {
            let Some(swap) = (k + 1..n).find(|&r| m[r][k] != 0) else {
                return 0;
            };
            m.swap(k, swap);
            sign = -sign;
        }
        for i in k + 1..n {
            if m[i][k] == 0 && m[k][k] == last {
                continue;
            }
            for j in k + 1..n {
                m[i][j] = (m[i][j] * m[k][k] - m[i][k] * m[k][j]) / last;
            }
        }
        last = m[k][k];
    }
    m.last().map_or(1, |row| sign * row[n - 1])
}

/// Which tree determinant a class matrix has: `Some(false)` when
/// det(I - uB + u²(D - I)) is 1 - u², `Some(true)` when it is 1 - u, as for
/// a tree folded across its central edge, and `None` otherwise. Its degree
/// is at most twice the number of classes, so one more point than that
/// decides.
fn tree_determinant(b: &[Vec<i128>]) -> Option<bool> {
    let k = b.len() as i128;
    let agrees =
        |f: fn(i128) -> i128| (-k..=k).all(|u| exact_determinant(zeta_matrix(b, u)) == f(u));
    if agrees(|u| 1 - u * u) {
        Some(false)
    } else {
        agrees(|u| 1 - u).then_some(true)
    }
}

/// The coarsest split of a graph's nodes into classes whose nodes each have
/// the same number of neighbors in every class, numbered in sorted order.
fn coarsest_classes(adjacency: &[Vec<usize>]) -> Vec<usize> {
    let mut class = vec![0; adjacency.len()];
    let mut count = 1;
    loop {
        let key = |v: usize| {
            let mut near: Vec<usize> = adjacency[v].iter().map(|&w| class[w]).collect();
            near.sort_unstable();
            (class[v], near)
        };
        let keys: Vec<_> = (0..adjacency.len()).map(key).collect();
        let order: Vec<_> = keys.iter().collect::<BTreeSet<_>>().into_iter().collect();
        let next = keys
            .iter()
            .map(|key| order.binary_search(&key).unwrap())
            .collect();
        if order.len() == count {
            return next;
        }
        (class, count) = (next, order.len());
    }
}

/// The class matrix of such a split: row x counts the neighbors of one
/// class-x node by class.
fn quotient_matrix(adjacency: &[Vec<usize>], class: &[usize]) -> Vec<Vec<i128>> {
    let k = class.iter().max().map_or(0, |most| most + 1);
    let mut b = vec![vec![0; k]; k];
    for (x, row) in b.iter_mut().enumerate() {
        let v = class.iter().position(|&c| c == x).unwrap();
        for &w in &adjacency[v] {
            row[class[w]] += 1;
        }
    }
    b
}

/// The tree a class matrix unfolds into from one node of class `root`, with
/// the class of each node, or nothing past `most` nodes. A class-y node
/// under a class-x parent gets `b[y][z]` children of class z, one fewer for
/// z = x.
fn class_unfolding(
    b: &[Vec<i128>],
    root: usize,
    most: usize,
) -> Option<(Vec<Vec<usize>>, Vec<usize>)> {
    let (mut adjacency, mut class) = (vec![Vec::new()], vec![root]);
    let mut at = 0;
    while at < adjacency.len() {
        let above = adjacency[at].first().map(|&parent| class[parent]);
        for (z, &count) in b[class[at]].iter().enumerate() {
            for _ in 0..count - i128::from(above == Some(z)) {
                if adjacency.len() == most {
                    return None;
                }
                let child = adjacency.len();
                adjacency[at].push(child);
                adjacency.push(vec![at]);
                class.push(z);
            }
        }
        at += 1;
    }
    Some((adjacency, class))
}

/// N on the directed links (x, y) of a class matrix: its entry from (x, y)
/// to (y, z) counts the class-z children of a class-y node whose parent has
/// class x. The unfolding is finite exactly when N is nilpotent.
fn turning_matrix(b: &[Vec<i128>]) -> Vec<Vec<i128>> {
    let k = b.len();
    let links: Vec<(usize, usize)> = (0..k)
        .flat_map(|x| (0..k).map(move |y| (x, y)))
        .filter(|&(x, y)| b[x][y] > 0)
        .collect();
    let entry = |(x, y): (usize, usize), (from, z): (usize, usize)| {
        i128::from(from == y) * (b[y][z] - i128::from(z == x))
    };
    let row = |&first: &(usize, usize)| links.iter().map(|&next| entry(first, next)).collect();
    links.iter().map(row).collect()
}

#[test]
fn every_small_tree_has_the_tree_determinant() {
    // Every tree on at most eight nodes, as every way to give each node
    // after the first an earlier parent: (n - 1)! lists on n nodes.
    let (mut trees, mut folded) = (0, 0);
    for n in 1..=8 {
        let mut parents = vec![0; n];
        loop {
            let tree = tree_of((1..n).map(|child| (parents[child], child)));
            let entry = |v: usize, w: usize| i128::from(tree[v].contains(&w));
            let whole: Vec<Vec<i128>> = (0..n)
                .map(|v| (0..n).map(|w| entry(v, w)).collect())
                .collect();
            assert_eq!(tree_determinant(&whole), Some(false), "{parents:?}");
            // Its coarsest classes give 1 - u² as well, or 1 - u when one
            // class holds both ends of an edge, and unfold back into it.
            let class = coarsest_classes(&tree);
            let b = quotient_matrix(&tree, &class);
            let fold = (0..b.len()).any(|x| b[x][x] > 0);
            assert_eq!(tree_determinant(&b), Some(fold), "{parents:?}");
            let (again, _) = class_unfolding(&b, class[0], n + 1).unwrap();
            assert_eq!(shape(&again, 0, usize::MAX), shape(&tree, 0, usize::MAX));
            trees += 1;
            folded += usize::from(fold);
            let Some(i) = (1..n).rev().find(|&i| parents[i] + 1 < i) else {
                break;
            };
            parents[i] += 1;
            parents[i + 1..].fill(0);
        }
    }
    assert_eq!((trees, folded), (5914, 691));
}

#[test]
fn the_three_type_tree_has_the_tree_determinant() {
    let tree = three_type_tree();
    let n = tree.len();
    // Leaves first, since every child follows its parent in the tree's
    // order. The determinant has degree at most 2n, so 2n + 1 points decide.
    let entry = |v: usize, w: usize| i128::from(tree[n - 1 - v].contains(&(n - 1 - w)));
    let whole: Vec<Vec<i128>> = (0..n)
        .map(|v| (0..n).map(|w| entry(v, w)).collect())
        .collect();
    let reach = n as i128;
    assert!((-reach..=reach).all(|u| exact_determinant(zeta_matrix(&whole, u)) == 1 - u * u));
    // Its nineteen classes have the same determinant and unfold back into it.
    let class = coarsest_classes(&tree);
    let b = quotient_matrix(&tree, &class);
    assert_eq!((n, b.len()), (106, 19));
    assert_eq!(tree_determinant(&b), Some(false));
    let (again, _) = class_unfolding(&b, class[0], n + 1).unwrap();
    assert_eq!(shape(&again, 0, usize::MAX), shape(&tree, 0, usize::MAX));
}

#[test]
fn the_tree_determinant_decides_small_class_matrices() {
    // Every matrix on one or two classes with entries up to 3, and on three
    // classes with entries up to 2, whose links run both ways and join all
    // its classes.
    let (mut matrices, mut plain, mut folded) = (0, 0, 0);
    for (k, top) in [(1, 3), (2, 3), (3, 2)] {
        let mut flat = vec![0_i128; k * k];
        loop {
            let b: Vec<Vec<i128>> = flat.chunks(k).map(<[i128]>::to_vec).collect();
            let both_ways = (0..k).all(|x| (0..k).all(|y| (b[x][y] > 0) == (b[y][x] > 0)));
            let mut joined = vec![0];
            let mut at = 0;
            while at < joined.len() {
                let fresh = |&y: &usize| b[joined[at]][y] > 0 && !joined.contains(&y);
                let fresh: Vec<usize> = (0..k).filter(fresh).collect();
                joined.extend(fresh);
                at += 1;
            }
            if both_ways && joined.len() == k {
                matrices += 1;
                // det(I - uN)(1 - u²)^k is (1 - u²)^links (1 + u)^loops
                // times det(I - uB + u²(D - I)). Both sides have degree at
                // most the directed links plus 2k, so one more point decides.
                let turning = turning_matrix(&b);
                let links: usize = (0..k)
                    .map(|x| (0..x).filter(|&y| b[x][y] > 0).count())
                    .sum();
                let loops = (0..k).filter(|&x| b[x][x] > 0).count();
                let reach = (turning.len() + 2 * k + 1) as i128 / 2;
                for u in -reach..=reach {
                    let cell = |i: usize, j: usize| i128::from(i == j) - u * turning[i][j];
                    let walk = |i: usize| (0..turning.len()).map(|j| cell(i, j)).collect();
                    let walks: Vec<Vec<i128>> = (0..turning.len()).map(walk).collect();
                    let left = exact_determinant(walks) * (1 - u * u).pow(k as u32);
                    let right = (1 - u * u).pow(links as u32)
                        * (1 + u).pow(loops as u32)
                        * exact_determinant(zeta_matrix(&b, u));
                    assert_eq!(left, right, "{b:?}");
                }
                // No finite unfolding in this range passes 14 nodes.
                let tree = class_unfolding(&b, 0, 64);
                let kind = tree_determinant(&b);
                assert_eq!(tree.is_some(), kind.is_some(), "{b:?}");
                if let (Some((tree, class)), Some(fold)) = (tree, kind) {
                    // The unfolding has the matrix it came from.
                    for (v, near) in tree.iter().enumerate() {
                        for z in 0..k {
                            let seen = near.iter().filter(|&&w| class[w] == z).count();
                            assert_eq!(seen as i128, b[class[v]][z], "{b:?}");
                        }
                    }
                    assert_eq!(fold, loops == 1, "{b:?}");
                    plain += usize::from(!fold);
                    folded += usize::from(fold);
                }
            }
            let Some(i) = flat.iter().rposition(|&entry| entry < top) else {
                break;
            };
            flat[i] += 1;
            flat[i + 1..].fill(0);
        }
    }
    assert_eq!((matrices, plain, folded), (3172, 30, 43));
}

#[test]
fn the_tree_determinant_bars_both_triangles_once_connectors_have_classes() {
    // With the connectors in classes too, a triangle of hub classes passes
    // through one connector class, so its link products are xy, xz and yz
    // for positive integers x, y, z: two of them over the third is a square.
    let through_one = |[xy, xz, yz]: [i128; 3]| {
        let square = |top: i128, under: i128| top % under == 0 && exact_root(top / under).is_some();
        square(xy * xz, yz) && square(xy * yz, xz) && square(xz * yz, xy)
    };
    assert!(through_one([4, 6, 6]));
    for (_, (_, [xy, xz, yz, ..])) in TRIANGLE_FORMS {
        assert!(!through_one([xy, xz, yz]));
    }
}
