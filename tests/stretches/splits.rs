use super::certificates::{
    assert_squared_factor, carried, divides, grow, shape, squared_divides, tree_of,
};
use super::hypertrees::{fewest, shape_lists};
use super::levels::has_level_tree;
use super::polynomial::{
    Poly, above, characteristic, divide, evaluate, multiply, real_rooted, root_ceiling,
    top_root_is, unfolded,
};
use morph::experimental::star::BranchTree;
use std::collections::BTreeSet;

/// p = x⁴ − a·x³ + b·x² − c·x + 1 and its monic reversal.
fn quartic(a: i128, b: i128, c: i128) -> ([i128; 5], [i128; 5]) {
    ([1, -c, b, -a, 1], [1, -a, b, -c, 1])
}

/// The quartic h whose roots are λ + 1/λ + 2 over the roots λ of p. With
/// i = p(1) and d = a − c it is X·Y − d²·(y − 4), where
/// X = (y − 4)(y − a) + i and Y = (y − 4)(y − c) + i.
pub(super) fn quartic_law(a: i128, b: i128, c: i128) -> Poly {
    let (i, d) = (2 - a + b - c, a - c);
    let factor = |k: i128| [4 * k + i, -4 - k, 1];
    let mut h = multiply(&factor(a), &factor(c));
    h[0] += 4 * d * d;
    h[1] -= d * d;
    let (p, reversed) = quartic(a, b, c);
    assert_eq!(unfolded(&h), multiply(&p, &reversed), "{a} {b} {c}");
    h
}

/// The triples (a, b, c) with c < a ≤ a_max whose quartic is irreducible with
/// four real roots, positive by the alternating signs.
pub(super) fn quartic_candidates(a_max: i128) -> Vec<(i128, i128, i128)> {
    let mut out = Vec::new();
    for a in 1..=a_max {
        for c in 1..a {
            for b in 1..=3 * a * a / 8 {
                let (p, _) = quartic(a, b, c);
                if evaluate(&p, 1) != 0 && real_rooted(&p) {
                    out.push((a, b, c));
                }
            }
        }
    }
    out
}

/// The triple the family's tree carries for i ≥ 1, d ≥ 1 and
/// j ≥ max(0, d² − d − 1): p(1) = i and a − c = d.
fn family_triple(i: i128, j: i128, d: i128) -> (i128, i128, i128) {
    let c = i + j + 6;
    (c + d, 2 * c + d - 2 + i, c)
}

/// The split tree for (q, r), certified by [`carried`],
/// or `None` where there is no such split. Write s = d²/r, m = i/(q − 4),
/// n = c − q − r − m, e = a + 4 − q and k = (q − 4)(a − q) − i − s. Kind 0 is
/// the center, of degree q + r. Kinds 1 and 2 are the m hubs of degree 5 and
/// the n hubs of degree q + 1 on each of r connectors with it. Kind 3 is the
/// s hubs of level e, ⌈s/q⌉ to a connector with the center. Kind 4 is the k
/// hubs of level q below each of those, up to q to a connector. A hub of
/// level l on a connector with n hubs of its kind has degree l − n + 1. The
/// first family is (q, r) = (5, 1).
fn certified_quartic_split(a: i128, b: i128, c: i128, q: i128, r: i128) -> Option<Vec<Vec<usize>>> {
    let (i, square) = (b - a - c + 2, (a - c).pow(2));
    if q <= 4 || r < 1 || i <= 0 || i % (q - 4) != 0 || square % r != 0 {
        return None;
    }
    let (m, high) = (i / (q - 4), square / r);
    let (n, e, k) = (c - q - r - m, a + 4 - q, (q - 4) * (a - q) - i - high);
    let per = (high + q - 1) / q;
    if n < 0 || k < 0 || e < per + (k + q - 1) / q {
        return None;
    }
    let mut adjacency = vec![Vec::new()];
    let mut hubs = vec![(0, q + r)];
    for _ in 0..r {
        let shared = grow(&mut adjacency, 0);
        for (count, degree) in [(m, 5), (n, q + 1)] {
            for _ in 0..count {
                hubs.push((grow(&mut adjacency, shared), degree));
            }
        }
    }
    let mut left = high;
    while left > 0 {
        let group = left.min(per);
        left -= group;
        let connector = grow(&mut adjacency, 0);
        for _ in 0..group {
            let high = grow(&mut adjacency, connector);
            hubs.push((high, e - group + 1));
            let mut below = k;
            while below > 0 {
                let n = below.min(q);
                below -= n;
                let lower = grow(&mut adjacency, high);
                for _ in 0..n {
                    hubs.push((grow(&mut adjacency, lower), q + 1 - n));
                }
            }
        }
    }
    for &(hub, degree) in &hubs {
        assert!(
            adjacency[hub].len() as i128 <= degree,
            "{a} {b} {c} {q} {r}"
        );
        while (adjacency[hub].len() as i128) < degree {
            grow(&mut adjacency, hub);
        }
    }
    let h = quartic_law(a, b, c);
    assert!(carried(&adjacency, &h), "{a} {b} {c} {q} {r}");
    Some(adjacency)
}

/// The split tree of the first feasible (q, r) in lexicographic order.
fn first_split(a: i128, b: i128, c: i128) -> Option<Vec<Vec<usize>>> {
    (5..c).find_map(|q| (1..=c - q).find_map(|r| certified_quartic_split(a, b, c, q, r)))
}

/// Minimum tree sizes under the independent seven-hub bound, not sizes
/// returned by the branch search. None means no tree within that bound.
const QUARTIC_MINIMA: &[(i128, i128, i128, Option<usize>)] = &[
    (8, 14, 7, Some(24)),
    (9, 16, 8, Some(34)),
    (9, 17, 8, Some(30)),
    (9, 18, 8, Some(26)),
    (10, 17, 8, Some(30)),
    (10, 18, 8, Some(35)),
    (10, 18, 9, None),
    (10, 19, 9, Some(38)),
    (10, 20, 9, Some(36)),
    (10, 21, 9, Some(32)),
    (10, 22, 9, Some(36)),
    (11, 18, 8, None),
    (11, 19, 9, None),
    (11, 20, 9, Some(46)),
    (11, 21, 9, Some(43)),
    (11, 22, 9, Some(29)),
    (11, 20, 10, None),
    (11, 21, 10, None),
    (11, 22, 10, None),
    (11, 23, 10, Some(42)),
    (11, 24, 10, None),
    (11, 25, 10, Some(40)),
    (11, 26, 10, Some(42)),
    (11, 27, 10, Some(30)),
    (12, 20, 9, None),
    (13, 18, 8, None),
    (13, 21, 9, None),
    (13, 23, 9, None),
    (13, 26, 10, Some(44)),
    (13, 29, 11, Some(45)),
    (13, 32, 11, Some(49)),
    (13, 30, 12, None),
    (13, 34, 12, None),
    (13, 36, 12, Some(51)),
    (13, 37, 12, Some(44)),
    (13, 38, 12, Some(44)),
    (14, 30, 11, Some(59)),
    (14, 37, 12, Some(44)),
    (14, 38, 12, Some(47)),
    (14, 43, 13, Some(48)),
    (14, 44, 13, Some(52)),
    (15, 44, 13, Some(45)),
    (15, 49, 14, Some(44)),
    (15, 50, 14, Some(44)),
    (15, 51, 14, Some(46)),
    (16, 49, 14, Some(62)),
    (16, 51, 14, Some(60)),
    (16, 55, 15, Some(46)),
    (16, 56, 15, Some(58)),
    (16, 57, 15, Some(55)),
    (16, 58, 15, Some(61)),
];

/// The family's members through trace eleven as (i, j, d), with the node
/// counts of their trees.
const FAMILY: [(i128, i128, i128, usize); 13] = [
    (1, 0, 1, 24),
    (2, 0, 1, 30),
    (3, 0, 1, 36),
    (4, 0, 1, 42),
    (1, 1, 1, 34),
    (2, 1, 1, 40),
    (3, 1, 1, 46),
    (1, 2, 1, 42),
    (2, 2, 1, 48),
    (1, 3, 1, 48),
    (1, 1, 2, 54),
    (2, 1, 2, 63),
    (1, 2, 2, 84),
];

/// The one candidate through trace 16 that no center with at most two branch
/// types carries here.
const THREE_TYPES: (i128, i128, i128) = (14, 36, 13);

/// Its tree on 106 nodes: a center with three leaves and one branch each of
/// three types. Two are simple, connectors to hubs with these leaf counts.
/// The third is a connector to one hub with three leaves and two connectors
/// of seven two-leaf hubs.
pub(super) fn three_type_tree() -> Vec<Vec<usize>> {
    fn hub(tree: &mut Vec<Vec<usize>>, connector: usize, leaves: usize) -> usize {
        let hub = grow(tree, connector);
        for _ in 0..leaves {
            grow(tree, hub);
        }
        hub
    }
    let mut tree = vec![Vec::new()];
    for hubs in [&[0, 0, 0, 0, 0, 5, 6, 6][..], &[2, 2, 9, 9]] {
        let connector = grow(&mut tree, 0);
        for &leaves in hubs {
            hub(&mut tree, connector, leaves);
        }
    }
    let connector = grow(&mut tree, 0);
    let high = hub(&mut tree, connector, 3);
    for _ in 0..2 {
        let below = grow(&mut tree, high);
        for _ in 0..7 {
            hub(&mut tree, below, 2);
        }
    }
    for _ in 0..3 {
        grow(&mut tree, 0);
    }
    tree
}

#[test]
fn the_quartics_through_trace_sixteen_meet_the_necessary_conditions() {
    let list = quartic_candidates(16);
    let by_trace: Vec<usize> = (8..=16)
        .map(|trace| list.iter().filter(|row| row.0 == trace).count())
        .collect();
    assert_eq!(by_trace, [1, 3, 7, 13, 22, 35, 50, 71, 96]);
    for (a, b, c) in list {
        let (p, reversed) = quartic(a, b, c);
        // Four real roots, and four sign changes above 0 put them all there.
        assert_eq!(above(&p, 0, 0), 4, "{a} {b} {c}");
        // With a > c the top root of p exceeds every root of the reversal,
        // the inverses of its conjugates.
        let both = multiply(&p, &reversed);
        assert!(top_root_is(&both, &p), "{a} {b} {c}");
        assert!(!top_root_is(&both, &reversed), "{a} {b} {c}");
        let h = quartic_law(a, b, c);
        assert_eq!(above(&h, 4, 0), 4, "{a} {b} {c}");
        let at_one = evaluate(&p, 1);
        assert_eq!(evaluate(&h, 4), at_one * at_one, "{a} {b} {c}");
    }
    // The law's coefficients and those of p·p̃ have degree at most two in each
    // of a, b and c, so agreement on three values of each is the identity.
    for a in 0..3 {
        for b in 0..3 {
            for c in 0..3 {
                quartic_law(a, b, c);
            }
        }
    }
    // The 15-gon's quartic is a candidate with p(1) = −5.
    let (p, _) = quartic(24, 26, 9);
    assert!(real_rooted(&p) && evaluate(&p, 1) == -5);
    assert_eq!(quartic_law(24, 26, 9), [3721, -2276, 486, -41, 1]);
}

/// Whether some two adjacent roots of the law have no integer between them.
/// An integer lies between two adjacent roots exactly when it has one, two
/// or three roots above it.
pub(super) fn lacks_a_separating_integer(a: i128, b: i128, c: i128) -> bool {
    let h = quartic_law(a, b, c);
    (1..=3).any(|n| {
        (4..)
            .take_while(|&e| above(&h, e, 0) >= n)
            .all(|e| above(&h, e, 0) != n)
    })
}

#[test]
fn quartic_rays_through_trace_eighteen() {
    for (a, b, c) in quartic_candidates(18) {
        let (p, _) = quartic(a, b, c);
        let (d, i) = (a - c, evaluate(&p, 1));
        // x(x−1)² times the claimed radius correction has residual p(x).
        let mut residual = multiply(&[1, 2 - a, 1], &[1, -2, 1]);
        residual[1] += d;
        residual[2] -= d - i;
        assert_eq!(residual, p, "{a} {b} {c}");

        if i > 0 {
            let (next, _) = quartic(a + 1, b + 2, c + 1);
            assert_eq!(evaluate(&next, 1), i);
            assert!(real_rooted(&next) && above(&next, 0, 0) == 4);
            assert!(top_root_is(&multiply(&p, &next), &next), "{a} {b} {c}");
            if c >= i + 6 + (d * d - d - 1).max(0) {
                // Fixed family parameters; this builds and certifies, never searches.
                assert!(certified_quartic_split(a, b, c, 5, 1).is_some());
            }
        } else {
            let h = quartic_law(a, b, c);
            assert_eq!(above(&h, 4, 0), 4);
            let linear = h[1] + 8 * h[2] + 48 * h[3] + 256 * h[4];
            assert_eq!(linear, i * (8 - a - c) - d * d);
            assert!(i.abs() * (a + c - 8) < d * d, "{a} {b} {c}");
        }
    }
}

#[test]
fn a_quartic_level_tree_needs_an_integer_between_the_roots() {
    // The first candidate has two roots between 4 and 5.
    let h = quartic_law(8, 14, 7);
    assert_eq!((above(&h, 4, 0), above(&h, 5, 0)), (4, 2));
    let list = quartic_candidates(16);
    let lacking = |&&(a, b, c): &&(i128, i128, i128)| lacks_a_separating_integer(a, b, c);
    assert_eq!(list.iter().filter(lacking).count(), 145);
}

/// The candidates at traces 17 and 18 that neither the split nor the small
/// menus reach.
pub(super) const UNREACHED: [(i128, i128, i128); 12] = [
    (17, 24, 10),
    (17, 49, 15),
    (17, 42, 16),
    (17, 48, 16),
    (17, 53, 16),
    (17, 54, 16),
    (18, 44, 15),
    (18, 46, 17),
    (18, 50, 17),
    (18, 52, 17),
    (18, 62, 17),
    (18, 66, 17),
];

#[test]
fn the_quartic_family_carries_its_stretches() {
    let list = quartic_candidates(16);
    let mut members = 0;
    let mut expanded = 0;
    let mut small = Vec::new();
    for d in 1..=4_i128 {
        for j in (d * d - d - 1).max(0)..=10 - d {
            for i in 1..=10 - d - j {
                let (a, b, c) = family_triple(i, j, d);
                assert!(list.contains(&(a, b, c)), "{i} {j} {d}");
                let adjacency = certified_quartic_split(a, b, c, 5, 1).unwrap();
                assert_squared_factor(&adjacency, &quartic_law(a, b, c));
                // The crate's Coxeter polynomial, wherever its 64-bit
                // coefficients hold it.
                let (p, reversed) = quartic(a, b, c);
                let held = divides(&adjacency, &p, &reversed);
                assert_ne!(held, Some(false), "{i} {j} {d}");
                expanded += usize::from(held.is_some());
                members += 1;
                if a <= 11 {
                    small.push((i, j, d, adjacency.len()));
                }
            }
        }
    }
    assert_eq!((members, expanded), (76, 48));
    assert_eq!(small, FAMILY);
    // (12, 20, 9) is a candidate the family misses: i = 1, d = 3 and j = 2,
    // below d² − d − 1 = 5.
    assert!(list.contains(&(12, 20, 9)) && family_triple(1, 2, 3) == (12, 20, 9));
}

#[test]
fn the_quartic_split_at_trace_twelve() {
    let mut outside = Vec::new();
    let mut divided = 0;
    for (a, b, c) in quartic_candidates(12).into_iter().filter(|t| t.0 == 12) {
        if let Some(adjacency) = first_split(a, b, c) {
            // The crate's Coxeter polynomial, wherever its 64-bit
            // coefficients hold it.
            let (p, reversed) = quartic(a, b, c);
            let held = divides(&adjacency, &p, &reversed);
            assert_ne!(held, Some(false), "{b} {c}");
            divided += usize::from(held.is_some());
            if (b, c) == (20, 9) {
                assert_eq!((adjacency.len(), held), (84, Some(true)));
            }
        } else {
            outside.push((b, c));
        }
    }
    assert_eq!(
        outside,
        [(19, 8), (25, 10), (27, 10), (28, 11), (31, 11), (32, 11)]
    );
    assert_eq!(divided, 10);
}

#[test]
fn the_split_carries_two_thirds_of_the_quartics_through_trace_sixteen() {
    let mut carried = [0; 9];
    let (mut squared, mut expanded) = (0, 0);
    for (a, b, c) in quartic_candidates(16) {
        let Some(adjacency) = first_split(a, b, c) else {
            continue;
        };
        // The crate's laws, wherever their coefficients fit: the squared law
        // in 128 bits and the expanded Coxeter polynomial in 64.
        let held = squared_divides(&adjacency, &quartic_law(a, b, c));
        assert_ne!(held, Some(false), "{a} {b} {c}");
        squared += usize::from(held.is_some());
        let (p, reversed) = quartic(a, b, c);
        let held = divides(&adjacency, &p, &reversed);
        assert_ne!(held, Some(false), "{a} {b} {c}");
        expanded += usize::from(held.is_some());
        carried[(a - 8) as usize] += 1;
    }
    // Of 1, 3, 7, 13, 22, 35, 50, 71 and 96 candidates: 203 of 298.
    assert_eq!(carried, [1, 2, 6, 9, 16, 24, 35, 46, 64]);
    assert_eq!((squared, expanded), (192, 83));
}

#[test]
fn simple_branches_carry_the_quartic_on_forty_nodes() {
    let (a, b, c) = (16, 51, 15);
    let h = quartic_law(a, b, c);
    let found = BranchTree::search(&h, 0).unwrap();
    let tree = &found.trees[0];
    assert_eq!(tree.node_count(), 40);
    let adjacency = tree_of(tree.edges());
    let (p, reversed) = quartic(a, b, c);
    assert!(carried(&adjacency, &h));
    assert_eq!(divides(&adjacency, &p, &reversed), Some(true));
}

#[test]
fn three_branch_types_carry_the_quartic_that_two_miss() {
    let (a, b, c) = THREE_TYPES;
    let h = quartic_law(a, b, c);
    let tree = three_type_tree();
    assert_eq!(tree.len(), 106);
    assert!(carried(&tree, &h));
    assert_eq!(squared_divides(&tree, &h), Some(true));
}

/// Center leaves, then two kinds of center connector. All counts describe
/// edges; the independent squared-law check reads the neighbors back.
fn tree_17_49_15() -> (Vec<Vec<usize>>, [Vec<usize>; 7]) {
    let mut tree = vec![vec![]];
    let mut cells = std::array::from_fn(|_| Vec::new());
    cells[0].push(0);
    for (copies, hubs, leaves, links, children, first) in [
        (1, 1, 7, 4, &[6, 7][..], 1),
        (2, 6, 1, 1, &[6, 8, 8, 8, 8][..], 4),
    ] {
        for _ in 0..copies {
            let connector = grow(&mut tree, 0);
            for _ in 0..hubs {
                let hub = grow(&mut tree, connector);
                cells[first].push(hub);
                for _ in 0..leaves {
                    grow(&mut tree, hub);
                }
                for _ in 0..links {
                    let link = grow(&mut tree, hub);
                    for &n in children {
                        let child = grow(&mut tree, link);
                        cells[first + 1 + usize::from(n != children[0])].push(child);
                        for _ in 0..n {
                            grow(&mut tree, child);
                        }
                    }
                }
            }
        }
    }
    for _ in 0..10 {
        grow(&mut tree, 0);
    }
    (tree, cells)
}

#[test]
fn pinned_638_node_quartic_tree() {
    let h = quartic_law(17, 49, 15);
    let (tree, cells) = tree_17_49_15();
    assert_eq!(tree.len(), 638);
    assert!(carried(&tree, &h));

    // Count every two-edge walk, including returns. Equal rows within each
    // cell make this restriction of A² invariant, so its monic law divides
    // the squared law without expanding the latter's large coefficients.
    let mut class = vec![None; tree.len()];
    for (i, cell) in cells.iter().enumerate() {
        for &v in cell {
            class[v] = Some(i);
        }
    }
    let size = cells.len();
    let row = |v: usize| {
        let mut counts = vec![0; size];
        for &connector in &tree[v] {
            for &w in &tree[connector] {
                counts[class[w].unwrap()] += 1;
            }
        }
        counts
    };
    let quotient = cells.map(|cell| {
        let counts = row(cell[0]);
        assert!(cell.iter().skip(1).all(|&v| row(v) == counts));
        counts
    });
    assert!(divide(&characteristic(&quotient), &h).is_some());
}

#[test]
#[ignore = "cap 7 needs more than a gibibyte; run in release on one thread"]
fn search_for_the_638_node_quartic_tree() {
    let h = quartic_law(17, 49, 15);
    let found = BranchTree::search(&h, 7).unwrap();
    let tree = &found.trees[0];
    assert_eq!(found.types, 10_252_044);
    assert_eq!(tree_of(tree.edges()), tree_17_49_15().0);
}

#[test]
fn inverse_rebuilds_each_branch_of_the_106_node_tree() {
    let full = three_type_tree();
    let expected = shape(&full, 0, usize::MAX);
    let (a, b, c) = THREE_TYPES;
    let h = quartic_law(a, b, c);
    for &missing in full[0].iter().filter(|&&v| full[v].len() > 1) {
        // Copy every other subtree, relabeling vertices from the center.
        let mut edges = Vec::new();
        let mut todo = vec![(0, usize::MAX, 0)];
        while let Some((node, parent, label)) = todo.pop() {
            for &child in &full[node] {
                if child != parent && child != missing {
                    let next = edges.len() + 1;
                    edges.push((label, next));
                    todo.push((child, node, next));
                }
            }
        }
        let partial = BranchTree::from_edges(edges).unwrap();
        let found = partial.complete_branch(&h, 7).unwrap();
        assert!(found.exhaustive(), "missing {missing}: {found:?}");
        assert!(
            found
                .trees
                .iter()
                .any(|t| shape(&tree_of(t.edges()), 0, usize::MAX) == expected)
        );
    }
}

/// Caps on the hubs of a connector at the center and on the hubs of a child
/// type, smallest menus first.
const SMALL_MENUS: [(usize, usize); 6] = [(4, 0), (4, 1), (6, 0), (6, 1), (5, 2), (6, 3)];

/// The split tree from either anchor: (a, b, c) and (c, b, a) share a law.
pub(super) fn either_split(a: i128, b: i128, c: i128) -> Option<Vec<Vec<usize>>> {
    first_split(a, b, c).or_else(|| first_split(c, b, a))
}

#[test]
fn the_split_carries_most_quartics_at_traces_seventeen_and_eighteen() {
    let (mut laws, mut forward, mut reversed) = ([0; 2], [0; 2], [0; 2]);
    for (a, b, c) in quartic_candidates(18) {
        if a < 17 {
            continue;
        }
        let at = (a - 17) as usize;
        laws[at] += 1;
        if first_split(a, b, c).is_some() {
            forward[at] += 1;
        } else if first_split(c, b, a).is_some() {
            reversed[at] += 1;
        }
    }
    // The reversed anchor adds laws the first anchor has no room for.
    assert_eq!(laws, [124, 162]);
    assert_eq!((forward, reversed), ([82, 101], [1, 4]));
}

#[test]
#[ignore = "small-menu searches of the laws no split carries; run in release"]
fn small_menus_reach_most_unsplit_quartics_at_traces_seventeen_and_eighteen() {
    let (mut unsplit, mut reached) = ([0; 2], [0; 2]);
    let mut missed = Vec::new();
    for (a, b, c) in quartic_candidates(18) {
        if a < 17 || either_split(a, b, c).is_some() {
            continue;
        }
        let at = (a - 17) as usize;
        unsplit[at] += 1;
        let h = quartic_law(a, b, c);
        // Each tree a search returns is certified by `carries`.
        let hit = SMALL_MENUS.iter().any(|&(hubs, child)| {
            let found = BranchTree::search_within(&h, hubs, child).unwrap();
            !found.trees.is_empty()
        });
        match hit {
            true => reached[at] += 1,
            false => missed.push((a, b, c)),
        }
    }
    assert_eq!((unsplit, reached), ([41, 57], [35, 51]));
    // Not reached by the split or these menus, which excludes nothing.
    assert_eq!(missed, UNREACHED);
    assert_eq!(UNREACHED.iter().filter(|law| law.0 - law.2 == 1).count(), 9);
}

/// Two center connectors, each to equal hubs with their own leaves and
/// copies of one simple child connector. The other center neighbors are leaves.
fn deep_pair(leaves: usize, branches: [(usize, usize, usize, &[usize]); 2]) -> BranchTree {
    let mut parents = vec![0; leaves];
    for (hubs, leaves, copies, child) in branches {
        parents.push(0);
        let connector = parents.len();
        for _ in 0..hubs {
            parents.push(connector);
            let hub = parents.len();
            parents.extend(std::iter::repeat_n(hub, leaves));
            for _ in 0..copies {
                parents.push(hub);
                let below = parents.len();
                for &count in child {
                    parents.push(below);
                    let tip = parents.len();
                    parents.extend(std::iter::repeat_n(tip, count));
                }
            }
        }
    }
    BranchTree::from_edges(parents.into_iter().enumerate().map(|(i, p)| (p, i + 1))).unwrap()
}

#[test]
#[ignore = "298 laws including an exhaustive three-type search; run in release on one thread"]
fn quartic_branch_census() {
    let mut reached = [0; 9];
    let mut missed = Vec::new();
    for (a, b, c) in quartic_candidates(16) {
        let h = quartic_law(a, b, c);
        // Pin only the two witnesses that would need the large child menu.
        // Both have two deeper types at a center of degree fourteen.
        let pinned = match (a, b, c) {
            (16, 40, 15) => Some(deep_pair(
                12,
                [(1, 4, 3, &[5, 6, 6, 6, 6, 6]), (2, 3, 1, &[9; 5])],
            )),
            (16, 46, 15) => Some(deep_pair(
                12,
                [(1, 5, 1, &[5, 5, 5, 5, 5, 5, 6]), (1, 4, 2, &[8; 4])],
            )),
            _ => None,
        };
        let tree = if let Some(tree) = pinned {
            assert_eq!(tree.carries(&h), Ok(true), "({a},{b},{c})");
            Some(tree)
        } else {
            SMALL_MENUS
                .into_iter()
                .chain([(8, 1), (8, 2), (6, 4)])
                .find_map(|(hubs, child)| {
                    BranchTree::search_within(&h, hubs, child)
                        .unwrap()
                        .trees
                        .into_iter()
                        .next()
                })
        };
        if let Some(tree) = tree {
            reached[(a - 8) as usize] += 1;
            println!("({a},{b},{c}): {tree:?}");
        } else {
            missed.push((a, b, c)); // A bounded miss is not an exclusion.
        }
    }
    assert_eq!(reached, [1, 3, 7, 13, 22, 35, 49, 71, 96]);
    assert_eq!(reached.iter().sum::<usize>(), 297);
    assert_eq!(missed, [THREE_TYPES]);
    // This uncapped search includes all one- and two-type trees. Showing
    // that EVERY result uses three types proves the sole exclusion.
    let (a, b, c) = THREE_TYPES;
    let found = BranchTree::search_three(&quartic_law(a, b, c), usize::MAX).unwrap();
    assert!(found.exhaustive() && found.types == 1_022_422);
    let sizes: Vec<usize> = found.trees.iter().map(BranchTree::node_count).collect();
    assert_eq!(sizes, [106, 114, 114, 120, 208, 216, 248]);
    let trees = found.trees.iter().map(|tree| tree_of(tree.edges()));
    for (at, tree) in trees.enumerate() {
        let whole = shape(&tree, 0, usize::MAX);
        if at == 0 {
            assert_eq!(whole, shape(&three_type_tree(), 0, usize::MAX));
        }
        let branches = tree[0].iter().map(|&v| shape(&tree, v, 0));
        let kinds: BTreeSet<String> = branches.filter(|kind| kind != "()").collect();
        // Center, connector, hub, connector, hub: five levels.
        let levels = whole.chars().scan(0, |level, bracket| {
            *level += if bracket == '(' { 1 } else { -1 };
            Some(*level)
        });
        assert!(kinds.len() == 3 && levels.max() >= Some(5), "{whole}");
    }
}

/// How the branch certificate answers each tree of a law's small menu, as
/// counts of trees carried and refuted; it refuses none. With n the least
/// integer above the top root, the center has leaves and one or two branch
/// types and degree below n; a type is a connector to at most three hubs,
/// hub i with eᵢ < n leaves and Σ 1/(n − eᵢ) < 1.
fn small_menu_answers(law: &[i128]) -> [usize; 2] {
    let n = root_ceiling(law) as usize;
    let mut types = Vec::new();
    for a in 0..n {
        types.push(vec![a]);
        for b in a..n {
            types.push(vec![a, b]);
            types.extend((b..n).map(|c| vec![a, b, c]));
        }
    }
    types.retain(|hubs| {
        let all: usize = hubs.iter().map(|e| n - e).product();
        hubs.iter().map(|e| all / (n - e)).sum::<usize>() < all
    });
    let mut answers = [0; 2];
    let mut answer = |leaves: usize, branches: &[(usize, &Vec<usize>)]| {
        let mut edges: Vec<(usize, usize)> = (1..=leaves).map(|leaf| (0, leaf)).collect();
        for &(copies, hubs) in branches {
            for _ in 0..copies {
                let connector = edges.len() + 1;
                edges.push((0, connector));
                for &e in hubs {
                    let hub = edges.len() + 1;
                    edges.push((connector, hub));
                    edges.extend((1..=e).map(|leaf| (hub, hub + leaf)));
                }
            }
        }
        answers[usize::from(!BranchTree::from_edges(edges).unwrap().carries(law).unwrap())] += 1;
    };
    for (i, first) in types.iter().enumerate() {
        for copies in 1..n {
            for leaves in 0..n - copies {
                answer(leaves, &[(copies, first)]);
            }
            for second in &types[i + 1..] {
                for more in 1..n - copies {
                    for leaves in 0..n - copies - more {
                        answer(leaves, &[(copies, first), (more, second)]);
                    }
                }
            }
        }
    }
    answers
}

#[test]
#[ignore = "certifies three million small trees on four quartic laws, about a minute in release"]
fn the_certificate_decides_every_small_tree_on_a_quartic_law() {
    for ((a, b, c), answers) in [
        ((8, 14, 7), [1, 308_699]),
        ((9, 16, 8), [0, 931_548]),
        ((9, 17, 8), [1, 931_547]),
        ((9, 18, 8), [1, 931_547]),
    ] {
        let law = quartic_law(a, b, c);
        assert_eq!(small_menu_answers(&law), answers, "{a} {b} {c}");
    }
}

#[test]
#[ignore = "exhaustive seven-hub quartic search; run in release"]
fn seven_hubs_find_the_smallest_quartic_witnesses() {
    let lists = shape_lists();
    for &(a, b, c, minimum) in QUARTIC_MINIMA {
        let found = fewest::<4>(&lists, &quartic_law(a, b, c));
        assert_eq!(found, minimum, "{a} {b} {c}");
    }
    // The candidate that needs three branch types has no such tree and no
    // level tree. Every level and r lies below the top root of h, so the
    // search runs to the least integer with no root of h above it.
    let h = quartic_law(16, 33, 11);
    assert!(has_level_tree(&h, root_ceiling(&h)));
    let (a, b, c) = THREE_TYPES;
    let h = quartic_law(a, b, c);
    assert_eq!(root_ceiling(&h), 13);
    assert_eq!(fewest::<4>(&lists, &h), None);
    assert!(!has_level_tree(&h, 13));
}
