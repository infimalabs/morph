use super::polynomial::{evaluate, irreducible, root_ceiling};
use super::splits::{UNREACHED, either_split, quartic_candidates, quartic_law};
use morph::experimental::star::BranchTree;
use std::collections::BTreeSet;

/// Hub classes whose class graph is a tree. On weights constant on each
/// class, squared adjacency has this diagonal and, across each link, this
/// product of its two entries.
pub(super) struct Classes {
    pub(super) diagonal: Vec<i128>,
    pub(super) links: Vec<(usize, usize, i128)>,
}

/// One connector type under a hub: its copies on that hub, the equal hubs
/// each copy joins, the leaves on each of those, and what hangs from them.
#[derive(Clone)]
struct Layer {
    copies: i128,
    hubs: i128,
    leaves: i128,
    below: Vec<Layer>,
}

impl Classes {
    /// The most links at one class: two on a path, one fewer than the
    /// classes on a star.
    fn widest(&self) -> usize {
        let ends = |v: usize| self.links.iter().filter(|l| l.0 == v || l.1 == v).count();
        (0..self.diagonal.len()).map(ends).max().unwrap()
    }

    pub(super) fn is_path(&self) -> bool {
        self.widest() <= 2
    }

    /// The certified trees over every class taken as the root.
    pub(super) fn trees<'a>(&'a self, h: &'a [i128]) -> impl Iterator<Item = BranchTree> + 'a {
        (0..self.diagonal.len()).filter_map(move |root| self.tree(root, h))
    }

    /// The connector types under one hub of class `at` entered from class
    /// `from`, and the diagonal they leave it. A hub's diagonal entry is its
    /// leaves, its connectors below and the hubs on its own connector, so
    /// hubs of one class may sit in groups of different sizes.
    fn below(&self, at: usize, from: usize) -> Option<(Vec<Layer>, i128)> {
        let mut room = self.diagonal[at];
        let mut layers = Vec::new();
        for &(a, b, product) in &self.links {
            let next = match (a == at, b == at) {
                (true, _) => b,
                (_, true) => a,
                _ => continue,
            };
            if next == from {
                continue;
            }
            let (below, free) = self.below(next, at)?;
            if free == 0 {
                return None;
            }
            // Full groups first: the fewest connectors on this hub.
            let (full, rest) = (product / free, product % free);
            room -= full + i128::from(rest > 0);
            for (copies, hubs) in [(full, free), (1, rest)] {
                if copies > 0 && hubs > 0 {
                    layers.push(Layer {
                        copies,
                        hubs,
                        leaves: free - hubs,
                        below: below.clone(),
                    });
                }
            }
        }
        (room >= 0).then_some((layers, room))
    }

    /// The tree rooted at one hub of class `root`, every connector joining
    /// its parent to hubs of one class, if the diagonal has room for it.
    fn tree(&self, root: usize, h: &[i128]) -> Option<BranchTree> {
        fn hang(parents: &mut Vec<usize>, parent: usize, layers: &[Layer]) {
            for layer in layers {
                for _ in 0..layer.copies {
                    parents.push(parent);
                    let connector = parents.len();
                    for _ in 0..layer.hubs {
                        parents.push(connector);
                        let hub = parents.len();
                        parents.extend(std::iter::repeat_n(hub, layer.leaves as usize));
                        hang(parents, hub, &layer.below);
                    }
                }
            }
        }
        let (layers, leaves) = self.below(root, usize::MAX)?;
        let mut parents = vec![0; leaves as usize];
        hang(&mut parents, 0, &layers);
        let edges = parents.into_iter().enumerate();
        let tree = BranchTree::from_edges(edges.map(|(i, parent)| (parent, i + 1))).unwrap();
        assert_eq!(tree.carries(h), Ok(true), "{h:?}");
        Some(tree)
    }
}

/// Every tree-shaped class matrix with characteristic polynomial `h`: the
/// paths 0-1-2-3, each in one direction, then the stars around class 1.
pub(super) fn four_classes(h: &[i128]) -> Vec<Classes> {
    let trace = -h[3];
    let h1 = evaluate(h, 1);
    let mut found = Vec::new();
    for u in 5..=trace - 15 {
        let hu = evaluate(h, u);
        for v in 5..=trace - u - 10 {
            for w in 5..=trace - u - v - 5 {
                let z = trace - u - v - w;
                let sum = u * v + (u + v) * (w + z) + w * z - h[2];
                for p in 1..((u - 4) * (v - 4)).min(sum - 1) {
                    if hu % p != 0 {
                        continue;
                    }
                    let q = (u - w) * (u - z) + hu / p;
                    let r = sum - p - q;
                    let law = |y| {
                        ((y - u) * (y - v) - p) * ((y - w) * (y - z) - q) - r * (y - u) * (y - z)
                    };
                    // Trace and sum fix the three highest coefficients.
                    if q > 0 && r > 0 && law(0) == h[0] && law(1) == h1 && (u, v, p) <= (z, w, q) {
                        found.push(Classes {
                            diagonal: vec![u, v, w, z],
                            links: vec![(0, 1, p), (1, 2, r), (2, 3, q)],
                        });
                    }
                }
            }
        }
    }
    // Around a middle class the law is the product of the four diagonal
    // factors less each product times the two other outer factors. Its
    // values at the outer entries give the products; the trace gives the
    // middle entry, and nothing is left to check.
    for u in 5..=trace - 18 {
        for w in u + 1..=trace - u - 11 {
            for z in w + 1..=trace - u - w - 5 {
                let outer = [u, w, z];
                let product = |i: usize| {
                    let rest: i128 = (0..3)
                        .filter(|&j| j != i)
                        .map(|j| outer[i] - outer[j])
                        .product();
                    let value = -evaluate(h, outer[i]);
                    (value % rest == 0 && value / rest > 0).then(|| value / rest)
                };
                if let (Some(p), Some(r), Some(q)) = (product(0), product(1), product(2)) {
                    found.push(Classes {
                        diagonal: vec![u, trace - u - w - z, w, z],
                        links: vec![(1, 0, p), (1, 2, r), (1, 3, q)],
                    });
                }
            }
        }
    }
    found
}

/// The polynomial det(Y - B) of a class matrix at `y`, for classes linked
/// without a cycle: each matching of links contributes the product of minus
/// its link products and of `y` minus the diagonal over the classes it
/// leaves. `gone` masks the classes already matched or removed.
fn class_polynomial(diagonal: &[i128], links: &[(usize, usize, i128)], gone: u32, y: i128) -> i128 {
    let Some((&(i, j, product), rest)) = links.split_first() else {
        let left = diagonal
            .iter()
            .enumerate()
            .filter(|(v, _)| gone >> v & 1 == 0);
        return left.map(|(_, d)| y - d).product();
    };
    let unmatched = class_polynomial(diagonal, rest, gone, y);
    if gone >> i & 1 == 1 || gone >> j & 1 == 1 {
        return unmatched;
    }
    unmatched - product * class_polynomial(diagonal, rest, gone | 1 << i | 1 << j, y)
}

/// Five classes linked without a cycle: a path, a fork and a star. Each
/// lists two links at leaf classes, leaf first, then two links that meet,
/// so that no matching holds both.
const FIVE_SHAPES: [[(usize, usize); 4]; 3] = [
    [(0, 1), (4, 3), (1, 2), (2, 3)],
    [(0, 1), (4, 3), (2, 1), (1, 3)],
    [(1, 0), (2, 0), (3, 0), (4, 0)],
];

/// A shape, a diagonal and the products on the shape's links in its order.
pub(super) type FiveClasses = (usize, ([i128; 5], [i128; 4]));

pub(super) fn five((shape, (diagonal, products)): FiveClasses) -> Classes {
    let links = FIVE_SHAPES[shape].iter().zip(products);
    Classes {
        diagonal: diagonal.to_vec(),
        links: links.map(|(l, p)| (l.0, l.1, p)).collect(),
    }
}

fn canonical_five(shape: usize, d: [i128; 5], products: [i128; 4]) -> FiveClasses {
    let [p, t, x, z] = products;
    let mirror = match shape {
        0 => ([d[4], d[3], d[2], d[1], d[0]], [t, p, z, x]),
        1 => ([d[2], d[1], d[0], d[3], d[4]], [x, t, p, z]),
        _ => {
            let mut leaves = [(d[1], p), (d[2], t), (d[3], x), (d[4], z)];
            leaves.sort();
            let [a, b, c, e] = leaves;
            ([d[0], a.0, b.0, c.0, e.0], [a.1, b.1, c.1, e.1])
        }
    };
    (shape, (d, products).min(mirror))
}

const FIVE_POINTS: [i128; 4] = [0, -1, -2, -3];

fn last_product_choices(
    target: &dyn Fn(i128) -> i128,
    d: &[i128; 5],
    base: &[(usize, usize, i128); 2],
    [s1, s2]: [(usize, usize); 2],
    rest: i128,
) -> std::ops::Range<i128> {
    let at = |gone: u32, y: i128| class_polynomial(d, base, gone, y);
    let (m1, m2) = (1 << s1.0 | 1 << s1.1, 1 << s2.0 | 1 << s2.1);
    let mut choices = 1..rest;
    for y in FIVE_POINTS {
        let (b, c) = (at(m1, y), at(m2, y));
        let need = target(y) - at(0, y) + rest * c;
        if c != b {
            let x = if need % (c - b) == 0 {
                need / (c - b)
            } else {
                0
            };
            choices = x.max(1)..(x + 1).min(choices.end);
            break;
        }
        if need != 0 {
            choices = 0..0;
            break;
        }
    }
    choices
}

fn solve_five_diagonal(
    target: &dyn Fn(i128) -> i128,
    (total, cubic): (i128, i128),
    low: i128,
    d: [i128; 5],
    allowed: &[Vec<i128>],
    found: &mut BTreeSet<FiveClasses>,
) -> u64 {
    let mut tried = 0;
    // The cubic coefficient fixes the sum of the four products.
    let squares: i128 = d.iter().map(|x| x * x).sum();
    let sum = (total * total - squares) / 2 - cubic;
    for (shape, links) in FIVE_SHAPES.iter().enumerate() {
        let ordered = match shape {
            0 => d[0] <= d[4],
            1 => d[0] <= d[2],
            _ => d[1] <= d[2] && d[2] <= d[3] && d[3] <= d[4],
        };
        if !ordered {
            continue;
        }
        let [(l1, n1), (l2, n2), s1, s2] = *links;
        let bound = |a: usize, b: usize| (d[a] - low) * (d[b] - low);
        let (first, second) = (&allowed[d[l1] as usize], &allowed[d[l2] as usize]);
        for &p in first.iter().take_while(|&&p| p <= bound(l1, n1)) {
            for &t in second.iter().take_while(|&&t| t <= bound(l2, n2)) {
                let rest = sum - p - t;
                if rest < 2 {
                    break;
                }
                tried += 1;
                // The polynomial is A - x B - (rest - x) C in the
                // product x of the third link.
                let base = [(l1, n1, p), (l2, n2, t)];
                let choices = last_product_choices(target, &d, &base, [s1, s2], rest);
                for x in choices {
                    let products = [p, t, x, rest - x];
                    let all = five((shape, (d, products))).links;
                    if FIVE_POINTS
                        .iter()
                        .any(|&y| class_polynomial(&d, &all, 0, y) != target(y))
                    {
                        continue;
                    }
                    found.insert(canonical_five(shape, d, products));
                }
            }
        }
    }
    tried
}

/// Adds every five-class matrix whose polynomial is the monic quintic with
/// the values of `target`, trace `total` and cubic coefficient `cubic`, in
/// one form for each under its shape's symmetries. Diagonal entries run
/// from `low + 1` to `high`, and linked entries a and b have a product of
/// at most (a - low)(b - low). Returns the number of candidates tried.
fn solve_five(
    target: &dyn Fn(i128) -> i128,
    coefficients: (i128, i128),
    (low, high): (i128, i128),
    found: &mut BTreeSet<FiveClasses>,
) -> u64 {
    let reach = (high - low) * (high - low);
    // At a leaf class the link product divides the target there.
    let allowed = |d: i128| {
        (1..=reach)
            .filter(|k| target(d) % k == 0)
            .collect::<Vec<_>>()
    };
    let allowed: Vec<_> = (0..=high).map(allowed).collect();
    let range = low + 1..=high;
    let mut tried = 0;
    for d0 in range.clone() {
        for d1 in range.clone() {
            for d2 in range.clone() {
                for d3 in range.clone() {
                    let last = coefficients.0 - d0 - d1 - d2 - d3;
                    if range.contains(&last) {
                        tried += solve_five_diagonal(
                            target,
                            coefficients,
                            low,
                            [d0, d1, d2, d3, last],
                            &allowed,
                            found,
                        );
                    }
                }
            }
        }
    }
    tried
}

/// Every class matrix on five classes linked without a cycle whose
/// polynomial is h(Y)(Y - r) for an integer r from 0 up to the top root,
/// and the number of candidates tried.
pub(super) fn five_classes(h: &[i128]) -> (Vec<Classes>, u64) {
    let high = root_ceiling(h) - 1;
    let mut found = BTreeSet::new();
    let mut tried = 0;
    for r in 0..=high {
        // Every eigenvalue is r or a root of h, and those exceed 4. Diagonal
        // entries and the eigenvalues of a linked pair lie between the least
        // and the greatest eigenvalue.
        let target = |y: i128| evaluate(h, y) * (y - r);
        let coefficients = (r - h[3], h[2] - r * h[3]);
        tried += solve_five(&target, coefficients, (r.min(4), high), &mut found);
    }
    (found.into_iter().map(five).collect(), tried)
}

#[test]
#[ignore = "45 five-class enumerations; run in release on one thread"]
fn direct_quartic_census_at_traces_seventeen_and_eighteen() {
    let mut counts = [[0; 3]; 2];
    let mut missed = Vec::new();
    for law @ (a, b, c) in quartic_candidates(18) {
        if a < 17 {
            continue;
        }
        let row = &mut counts[(a - 17) as usize];
        if either_split(a, b, c).is_some() {
            row[0] += 1;
            continue;
        }
        let h = quartic_law(a, b, c);
        // Count a constructed and certified tree, not merely a matrix.
        let carries = |classes: &[Classes]| classes.iter().any(|cl| cl.trees(&h).next().is_some());
        if carries(&four_classes(&h)) {
            row[1] += 1;
        } else if carries(&five_classes(&h).0) {
            row[2] += 1;
        } else {
            missed.push(law);
        }
    }
    assert_eq!(counts, [[83, 23, 15], [105, 30, 25]]);
    assert_eq!(
        missed,
        [
            (17, 24, 10),
            (17, 49, 15),
            (17, 62, 16),
            (18, 46, 17),
            (18, 52, 17)
        ]
    );
    // UNREACHED is checked by the independent small-menu replay.
    assert!(
        missed
            .into_iter()
            .filter(|law| !UNREACHED.contains(law))
            .eq([(17, 62, 16)])
    );
}

#[test]
fn the_five_class_solver_recovers_planted_matrices() {
    // A path, a fork and a star, each in the one form the solver keeps.
    let planted: [FiveClasses; 3] = [
        (0, ([3, 6, 4, 7, 5], [2, 3, 1, 4])),
        (1, ([2, 7, 3, 6, 4], [1, 2, 3, 2])),
        (2, ([9, 2, 3, 5, 6], [1, 2, 3, 4])),
    ];
    for (shape, (d, products)) in planted {
        let links = five((shape, (d, products))).links;
        let target = |y: i128| class_polynomial(&d, &links, 0, y);
        let total: i128 = d.iter().sum();
        let squares: i128 = d.iter().map(|x| x * x).sum();
        let cubic = (total * total - squares) / 2 - products.iter().sum::<i128>();
        let mut found = BTreeSet::new();
        solve_five(&target, (total, cubic), (0, 9), &mut found);
        assert!(found.contains(&(shape, (d, products))), "{shape} {found:?}");
    }
}

/// A law, a class matrix, a root class and the nodes of the tree it roots.
type ClassTree = ((i128, i128, i128), FiveClasses, usize, usize);

/// For each law, the smallest tree the constructor builds over every
/// five-class matrix and root.
pub(super) const FIVE_CLASS_TREES: [ClassTree; 6] = [
    (
        (17, 48, 16),
        (1, ([5, 11, 6, 10, 10], [29, 21, 13, 1])),
        1,
        103,
    ),
    (
        (17, 53, 16),
        (0, ([6, 10, 5, 11, 10], [1, 18, 33, 2])),
        2,
        376,
    ),
    (
        (18, 44, 15),
        (1, ([13, 9, 14, 12, 6], [9, 7, 19, 1])),
        1,
        143,
    ),
    (
        (18, 50, 17),
        (0, ([11, 8, 15, 9, 13], [13, 26, 3, 1])),
        2,
        162,
    ),
    (
        (18, 62, 17),
        (0, ([9, 13, 14, 9, 11], [12, 11, 1, 1])),
        1,
        78,
    ),
    ((18, 66, 17), (1, ([4, 5, 13, 14, 8], [11, 7, 3, 1])), 1, 81),
];

#[test]
fn five_classes_carry_six_more_unreached_quartics() {
    for (law, matrix, root, nodes) in FIVE_CLASS_TREES {
        let h = quartic_law(law.0, law.1, law.2);
        let class = five(matrix);
        // The class polynomial is h(Y)(Y - r), with r the diagonal sum less
        // the trace of h; six values fix a monic quintic.
        let r = class.diagonal.iter().sum::<i128>() + h[3];
        let value = |y: i128| class_polynomial(&class.diagonal, &class.links, 0, y);
        assert!(
            (-3..3).all(|y| value(y) == evaluate(&h, y) * (y - r)),
            "{law:?}"
        );
        // `tree` certifies the stretch by the exact branch certificate.
        let tree = class.tree(root, &h).unwrap();
        assert_eq!(tree.edges().count() + 1, nodes, "{law:?}");
    }
}

#[test]
#[ignore = "lists every five-class matrix of ten laws; run in release on one thread"]
fn five_classes_settle_six_of_the_ten_unreached_quartics() {
    let mut rows = Vec::new();
    for (a, b, c) in UNREACHED {
        let h = quartic_law(a, b, c);
        if !four_classes(&h).is_empty() {
            continue;
        }
        assert!(irreducible(&h));
        let (classes, _) = five_classes(&h);
        // Paths, forks and stars.
        let mut shapes = [0; 3];
        for class in &classes {
            shapes[class.widest() - 2] += 1;
        }
        let trees = classes.iter().flat_map(|class| class.trees(&h));
        let smallest = trees.map(|tree| tree.edges().count() + 1).min();
        rows.push(((a, b, c), shapes, smallest));
    }
    // With the law irreducible, a row of zeros says no tree whose hubs fall
    // into five classes linked without a cycle has this stretch, whatever
    // its size.
    let expected = [
        ((17, 24, 10), [0, 0, 0], None),
        ((17, 49, 15), [0, 0, 0], None),
        ((17, 48, 16), [0, 1, 0], Some(103)),
        ((17, 53, 16), [1, 0, 0], Some(376)),
        ((18, 44, 15), [0, 1, 0], Some(143)),
        ((18, 46, 17), [0, 0, 0], None),
        ((18, 50, 17), [7, 0, 0], Some(162)),
        ((18, 52, 17), [0, 0, 0], None),
        ((18, 62, 17), [1, 0, 0], Some(78)),
        ((18, 66, 17), [0, 1, 0], Some(81)),
    ];
    assert_eq!(rows, expected);
    let pinned = FIVE_CLASS_TREES.map(|(law, _, _, nodes)| (law, Some(nodes)));
    let built = expected.iter().filter(|row| row.2.is_some());
    assert!(built.map(|row| (row.0, row.2)).eq(pinned));
}

#[test]
fn class_trees_carry_quartics_through_trace_eighteen() {
    let mut counts = [[0; 2]; 11];
    for (a, b, c) in quartic_candidates(18) {
        let h = quartic_law(a, b, c);
        let classes = four_classes(&h);
        // No class matrix on this range fails to build from some root.
        let built = classes.iter().all(|class| class.trees(&h).next().is_some());
        assert!(built, "{:?}", (a, b, c));
        if !classes.is_empty() {
            let row = &mut counts[(a - 8) as usize];
            row[0] += 1;
            row[1] += usize::from(either_split(a, b, c).is_none());
        }
    }
    assert_eq!(
        counts,
        [
            [1, 0],
            [1, 0],
            [4, 0],
            [8, 3],
            [14, 4],
            [20, 6],
            [33, 10],
            [39, 10],
            [57, 15],
            [69, 23],
            [96, 30],
        ]
    );
}

#[test]
fn four_classes_settle_the_unreached_quartics() {
    let (mut carried, mut bare) = (Vec::new(), Vec::new());
    for (a, b, c) in UNREACHED {
        let h = quartic_law(a, b, c);
        let classes = four_classes(&h);
        let smallest = |class: &Classes| class.trees(&h).map(|tree| tree.edges().count() + 1).min();
        let sizes: Vec<_> = classes.iter().map(smallest).collect();
        if classes.is_empty() {
            // With the law irreducible and no class matrix, no tree whose
            // hubs fall into four classes linked without a cycle has this
            // stretch, whatever its size.
            assert!(irreducible(&h), "{:?}", (a, b, c));
            bare.push((a, b, c));
        } else {
            assert!(classes.iter().all(|class| class.is_path()));
            let products = |class: &Classes| class.links.iter().map(|l| l.2).collect::<Vec<_>>();
            let matrices = classes
                .iter()
                .map(|class| (class.diagonal.clone(), products(class)));
            carried.push(((a, b, c), matrices.zip(sizes).collect::<Vec<_>>()));
        }
    }
    // Law, then for each class path its diagonal, its link products in
    // order and the nodes of its smallest tree over the four roots.
    let expected = [
        (
            (17, 42, 16),
            vec![((vec![5, 15, 8, 13], vec![1, 1, 23]), Some(82))],
        ),
        (
            (17, 54, 16),
            vec![
                ((vec![7, 13, 10, 11], vec![5, 1, 17]), Some(86)),
                ((vec![7, 14, 9, 11], vec![5, 1, 13]), Some(70)),
            ],
        ),
    ];
    assert_eq!(carried, expected);
    assert_eq!(bare.len(), 10);
    assert_eq!(bare.iter().filter(|law| law.0 - law.2 == 1).count(), 7);
}
