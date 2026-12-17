use super::certificates::{assert_squared_factor, assert_tree, carried, carries, certify, tree_of};
use super::hypertrees::{fewest, shape_lists};
use super::polynomial::{above, candidates, characteristic, cubic, evaluate, multiply, radius_law};
use morph::experimental::cartan::Cartan;
use morph::experimental::star::StretchTree;

/// Hubs of degree t, 5 and t, the first sharing a neighbor with each of the
/// others, and t − 6 hubs of degree 6 sharing one neighbor with the hub of
/// degree 5: a tree on 8t − 30 nodes.
fn family(t: i128) -> (Vec<u32>, Vec<i128>) {
    let k = usize::try_from(t - 3).unwrap();
    let mut connectors = vec![0b011, 0b101];
    if k > 3 {
        connectors.push(0b010 | (((1_u32 << k) - 1) & !0b111));
    }
    let mut degrees = vec![t, 5, t];
    degrees.resize(k, 6);
    (connectors, degrees)
}

/// The level tree's numbers for the pair (t, s): the level e, the largest
/// integer up to s where g is positive; the center's degree; and the numbers
/// of hubs at levels e and e + 1.
fn levels(t: i128, s: i128) -> (i128, i128, i128, i128) {
    let g = radius_law(t, s);
    let e = (5..=s).rev().find(|&e| evaluate(&g, e) > 0).unwrap();
    (e, t + s + 5 - 2 * e, evaluate(&g, e), -evaluate(&g, e + 1))
}

/// Certify the level tree of (t, s) by [`carried`] and return it.
pub(super) fn certify_levels(t: i128, s: i128) -> Vec<Vec<usize>> {
    let (e, center, low, high) = levels(t, s);
    assert!(low > 0 && high > 0 && e <= s, "{t} {s}");
    let tree = StretchTree::cubic(t.try_into().unwrap(), s.try_into().unwrap()).unwrap();
    let adjacency = tree_of(tree.edges());
    assert_eq!(adjacency[0].len() as i128, center);
    assert!(carried(&adjacency, &radius_law(t, s)), "{t} {s}");
    adjacency
}

/// The pairs through trace twenty with 2s < t + 4, where the level e falls
/// below s: the level, the center's degree, the numbers of hubs at levels e
/// and e + 1, and the level tree's node count.
const BELOW: [(i128, i128, i128, i128, i128, i128, usize); 19] = [
    (9, 6, 5, 10, 1, 1, 22),
    (11, 7, 6, 11, 8, 1, 35),
    (12, 7, 6, 12, 3, 7, 32),
    (13, 8, 7, 12, 17, 1, 50),
    (14, 8, 7, 13, 12, 8, 44),
    (15, 8, 7, 14, 5, 17, 54),
    (15, 9, 8, 13, 28, 1, 67),
    (16, 8, 6, 17, 2, 4, 44),
    (16, 9, 8, 14, 23, 9, 54),
    (17, 9, 8, 15, 16, 19, 59),
    (17, 10, 9, 14, 41, 1, 86),
    (18, 9, 8, 16, 7, 31, 82),
    (18, 10, 9, 15, 36, 10, 62),
    (19, 9, 7, 19, 17, 4, 69),
    (19, 10, 9, 16, 29, 21, 90),
    (19, 11, 10, 15, 56, 1, 107),
    (20, 9, 7, 20, 5, 17, 60),
    (20, 10, 9, 17, 20, 34, 110),
    (20, 11, 10, 16, 51, 11, 88),
];

#[test]
fn reciprocal_quartic_stretches_from_one_level() {
    let level = |a: i128, b: i128| {
        let (t, d, disc) = (a + 4, 2 * a + b + 2, a * a - 4 * b + 8);
        if disc <= 0 || disc.isqrt().pow(2) == disc || t <= 0 || d <= 0 {
            return None;
        }
        if t < 8 && disc <= (8 - t).pow(2) {
            return None;
        }
        Some(if 16 - 4 * t + d < 0 { 4 } else { t / 2 })
    };
    assert_eq!(level(1, -1), Some(4)); // Salem
    assert_eq!(level(7, 13), Some(5)); // two positive reciprocal pairs
    assert_eq!(level(3, -9), None); // negative squared adjacency conjugate
    assert_eq!(level(0, -1), None); // both pairs on the unit circle
    for a in 0..=16 {
        for b in -2 * a - 2..=a * a / 4 + 2 {
            let Some(l) = level(a, b) else { continue };
            let (t, d) = (a + 4, 2 * a + b + 2);
            let c = t - l;
            let m = c * l - d;
            assert!(0 < m && m < c * l);
            let tree = StretchTree::from_levels(&[d, -t, 1], &[l]).unwrap();
            assert_eq!(tree.center_degree() as i128, c);
            assert_eq!(tree.groups(), [(l as usize, m as usize)]);
            let adj = tree_of(tree.edges());
            assert_tree(&adj);
            let hubs: Vec<usize> = adj[0]
                .iter()
                .flat_map(|&u| adj[u].iter().copied().filter(|&w| w != 0))
                .collect();
            assert_eq!(hubs.len() as i128, m);
            // Read the two quotient rows from walks on the actual tree.
            for v in std::iter::once(0).chain(hubs) {
                let mut row = [0; 2];
                for &u in &adj[v] {
                    for &w in &adj[u] {
                        row[usize::from(w != 0)] += 1;
                    }
                }
                assert_eq!(row, if v == 0 { [c, m] } else { [1, l] });
            }
            // x² g((x+1)²/x) from the quotient determinant.
            let sum = c + l;
            let product = c * l - m;
            assert_eq!(
                [1, 4 - sum, 6 - 2 * sum + product, 4 - sum, 1],
                [1, -a, b, -a, 1]
            );
        }
    }
}

/// One tree with a color class of at most seven nodes, as its node count,
/// connectors and hub degrees.
pub(super) type Witness = (usize, &'static [u32], &'static [i128]);

/// Every pair through trace twelve, with the fewest nodes of a tree with a
/// color class of at most seven nodes whose stretch is the cubic's top root,
/// and one such tree; `None` where no such tree exists.
const SMALLEST: [(i128, i128, Option<Witness>); 19] = [
    (6, 5, Some((18, &[3, 5], &[6, 5, 6]))),
    (7, 6, Some((26, &[3, 5, 10], &[5, 7, 6, 7]))),
    (8, 6, Some((21, &[3, 5], &[6, 5, 9]))),
    (8, 7, Some((30, &[3, 125], &[6, 8, 3, 3, 3, 3, 3]))),
    (9, 6, Some((22, &[3, 5], &[10, 5, 6]))),
    (9, 7, Some((29, &[3, 29], &[6, 10, 4, 4, 4]))),
    (9, 8, Some((42, &[3, 5, 58], &[9, 5, 9, 6, 6, 6]))),
    (10, 7, Some((33, &[7, 57], &[5, 4, 11, 4, 4, 4]))),
    (10, 8, Some((25, &[3, 125], &[10, 9, 1, 1, 1, 1, 1]))),
    (10, 9, Some((50, &[3, 5, 122], &[10, 5, 10, 6, 6, 6, 6]))),
    (11, 7, Some((33, &[3, 5, 26], &[6, 12, 6, 4, 4]))),
    (11, 8, Some((42, &[3, 125], &[6, 8, 4, 4, 4, 4, 11]))),
    (11, 9, Some((39, &[3, 61], &[9, 9, 3, 3, 3, 11]))),
    (11, 10, None),
    (12, 7, Some((52, &[3, 125], &[6, 5, 5, 5, 10, 10, 10]))),
    (12, 8, Some((38, &[7, 25], &[6, 5, 5, 8, 13]))),
    (
        12,
        9,
        Some((59, &[3, 12, 21, 97], &[6, 7, 7, 9, 5, 12, 12])),
    ),
    (12, 10, Some((55, &[3, 12, 21, 48], &[5, 6, 7, 13, 11, 12]))),
    (12, 11, None),
];

#[test]
fn nineteen_cubics_up_to_trace_twelve_meet_the_necessary_conditions() {
    let list = candidates(12);
    assert_eq!(list, SMALLEST.map(|(t, s, _)| (t, s)));
    for &(t, s) in &list {
        let (p, reversed) = cubic(t, s);
        // A positive discriminant gives three real roots; three sign changes
        // above 0 put all of them there.
        assert_eq!(above(&p, 0, 0), 3, "{t} {s}");
        // One root above 1: the middle root is below 1, so the top root
        // exceeds the inverse of each other root, and p̃'s roots stay lower.
        assert_eq!(above(&p, 1, 0), 1, "{t} {s}");
        assert_eq!(above(&reversed, 1, 0), 2, "{t} {s}");
        let g = radius_law(t, s);
        let (e1, e2) = (t + s + 6, t * s + 5 * t + 5 * s + 9);
        assert_eq!(g, [-(t + s + 2) * (t + s + 2), e2, -e1, 1], "{t} {s}");
        assert_eq!(above(&g, 4, 0), 3, "{t} {s}");
    }
}

#[test]
fn the_smallest_witnesses_carry_their_cubic_stretches() {
    for (t, s, witness) in SMALLEST {
        if let Some((nodes, connectors, degrees)) = witness {
            assert_eq!(certify(t, s, connectors, degrees), nodes, "{t} {s}");
        }
    }
}

#[test]
fn every_cubic_with_s_one_below_t_from_six_is_a_stretch() {
    // On the t − 6 hubs of degree 6, vectors summing to zero are eigenvectors
    // for 5. The rest of the hub matrix acts on the hubs of degree t, 5 and t
    // and the sum of the others; scaling that sum by √(t − 6) keeps it
    // integral. Each coefficient of its characteristic polynomial, less g·(y −
    // t + 1), is a polynomial in t of degree at most four, so agreement at
    // more than four values of t is agreement at every t.
    for t in 7..=40 {
        let m = t - 6;
        let reduced = characteristic(&[
            vec![t, 1, 1, 0],
            vec![1, 5, 0, m],
            vec![1, 0, t, 0],
            vec![0, 1, 0, m + 5],
        ]);
        assert_eq!(reduced, multiply(&radius_law(t, t - 1), &[1 - t, 1]));
        // p(t − 1) < 0 < p(t) puts the stretch λ above t − 1, so g's top
        // root λ + 1/λ + 2 exceeds t + 1, above the eigenvalues t − 1 and 5.
        let (p, _) = cubic(t, t - 1);
        assert_eq!((evaluate(&p, t - 1), evaluate(&p, t)), (-1, t * t - t - 1));
    }
    for t in 6..=12 {
        let (connectors, degrees) = family(t);
        let nodes = usize::try_from(8 * t - 30).unwrap();
        assert_eq!(certify(t, t - 1, &connectors, &degrees), nodes, "{t}");
    }
}

#[test]
fn three_positive_roots_mean_s_squared_at_least_four_t() {
    let mut expected = Vec::new();
    for t in 1..=100_i128 {
        for s in 1..t {
            let discriminant = morph::cubic::discriminant([-1, s, -t]).unwrap();
            let (r, c) = (s * s - 4 * t, t - s);
            assert_eq!(discriminant, r * (t * t - 4 * s) + 2 * t * s - 27);
            assert!(t * t >= 4 * s);
            if r >= 0 {
                expected.push((t, s));
            } else {
                // With r ≤ −1 the discriminant is at most (s + 2)² − c² − 31,
                // positive only for t ≤ 2s + 1, so s² < 8s + 4 and t ≤ 17:
                // this loop covers every such pair.
                assert!(discriminant <= (s + 2) * (s + 2) - c * c - 31);
            }
        }
    }
    assert_eq!(candidates(100), expected);
}

#[test]
fn every_pair_has_a_level_tree() {
    for t in 1..=100_i128 {
        for s in 5..t {
            let g = radius_law(t, s);
            let c = t - s;
            let mut product = multiply(&multiply(&[-4, 1], &[-s - 1, 1]), &[-t - 1, 1]);
            product[0] -= c * c;
            assert_eq!(g, product, "{t} {s}");
            // The middle integer between 4 and s + 1 decides it: there g is
            // k²(k + c) − c² for s = 2k + 3 and k(k + 1)(k + 1 + c) − c² for
            // s = 2k + 4.
            let reaches = s * s >= 4 * t;
            let k = (s - 3) / 2;
            let lift = if s % 2 == 1 {
                k * k * (k + c)
            } else {
                k * (k + 1) * (k + 1 + c)
            };
            assert_eq!(evaluate(&g, k + 4), lift - c * c, "{t} {s}");
            assert_eq!(lift > c * c, reaches, "{t} {s}");
            assert_eq!((5..=s).any(|e| evaluate(&g, e) > 0), reaches, "{t} {s}");
            if !reaches {
                continue;
            }
            let (e, center, low, high) = levels(t, s);
            assert!(low > 0 && high > 0, "{t} {s}");
            // The center's row: a monic cubic agreeing with g at e, at e + 1
            // and in its second coefficient, so g itself.
            let mut row = multiply(&multiply(&[-center, 1], &[-e, 1]), &[-e - 1, 1]);
            row[0] += low * (e + 1) + high * e;
            row[1] -= low + high;
            assert_eq!(row, g, "{t} {s}");
            // The library's cubic tree is the two-level case of its general call.
            let tree = StretchTree::from_levels(&g, &[e, e + 1]).unwrap();
            assert_eq!(tree.center_degree() as i128, center, "{t} {s}");
            assert_eq!(
                tree.groups(),
                [(e as usize, low as usize), (e as usize + 1, high as usize)],
                "{t} {s}"
            );
            assert_eq!(
                StretchTree::cubic(t as u32, s as u32),
                Some(tree),
                "{t} {s}"
            );
            // One root above t + 1 > e + 1 keeps the weights positive there.
            assert_eq!(above(&g, t + 1, 0), 1, "{t} {s}");
            // The connectors fit, with three leaves to spare at the center.
            let connectors = (low + e - 1) / e + (high + e) / (e + 1);
            assert!(connectors + 3 <= center, "{t} {s}");
            if 2 * s >= t + 4 {
                let closed = (s, c + 5, (c + 1) * s - (c + 2) * (c + 2), c * c);
                assert_eq!((e, center, low, high), closed, "{t} {s}");
            } else {
                assert!(e < s, "{t} {s}");
            }
        }
    }
}

#[test]
fn drawable_stretch_witnesses_have_checked_orders_and_exact_laws() {
    assert!(StretchTree::quadratic(2).is_none());
    for (t, s) in [(0, 0), (6, 0), (6, 6), (7, 5)] {
        assert!(StretchTree::cubic(t, s).is_none());
    }
    let tree = tree_of(StretchTree::quadratic(3).unwrap().edges());
    assert_tree(&tree);
    assert_eq!(tree.len(), 6);
    let mut form = vec![vec![0; 6]; 6];
    for (v, neighbors) in tree.iter().enumerate() {
        form[v][v] = 2;
        for &w in neighbors {
            form[v][w] = -1;
        }
    }
    let mut law = vec![1, -3, 1];
    for _ in 0..4 {
        law = multiply(&law, &[1, 1]);
    }
    assert!(
        Cartan::new(form)
            .unwrap()
            .coxeter_law()
            .unwrap()
            .into_iter()
            .map(i128::from)
            .eq(law)
    );
    let cubic = certify_levels(6, 5);
    assert_eq!(cubic.len(), 18);
    assert_eq!(carries(&cubic, 6, 5), Some(true));

    // Large valid inputs need no proportional allocation just to read a prefix.
    let t = u32::MAX;
    let s = t - 1;
    for (witness, order) in [
        (StretchTree::quadratic(t), u64::from(t) + 3),
        (StretchTree::cubic(t, s), 12 * u64::from(s) - 82),
    ] {
        assert_eq!(
            witness.as_ref().map(StretchTree::node_count),
            usize::try_from(order).ok()
        );
        if let Some(witness) = witness {
            assert!(witness.edges().take(2).eq([(0, 1), (0, 2)]));
        }
    }
}

#[test]
fn the_level_trees_through_trace_twenty_carry_their_stretches() {
    let list = candidates(20);
    assert_eq!(list.len(), 83);
    let mut below = Vec::new();
    let mut smaller = Vec::new();
    let mut divided = 0;
    for &(t, s) in &list {
        let adjacency = certify_levels(t, s);
        let n = adjacency.len();
        // Independent small-tree check in the expanded Coxeter variable.
        if n <= 50 {
            assert_eq!(carries(&adjacency, t, s), Some(true), "{t} {s}");
            divided += 1;
        }
        if 2 * s < t + 4 {
            let (e, center, low, high) = levels(t, s);
            below.push((t, s, e, center, low, high, n));
        }
        let searched = SMALLEST.iter().find(|row| (row.0, row.1) == (t, s));
        if searched.is_some_and(|row| row.2.is_none_or(|witness| n < witness.0)) {
            smaller.push((t, s, n));
        }
    }
    assert_eq!(divided, 18);
    assert_eq!(below, BELOW);
    // Where the level tree has fewer nodes than every tree with a color class
    // of at most seven nodes.
    assert_eq!(
        smaller,
        [
            (9, 8, 30),
            (10, 9, 26),
            (11, 8, 32),
            (11, 10, 38),
            (12, 7, 32),
            (12, 9, 52),
            (12, 11, 50)
        ]
    );
}

#[test]
fn the_squared_law_divides_on_every_cubic_level_tree() {
    let list = candidates(20);
    assert_eq!(list.len(), 83);
    for (t, s) in list {
        assert_squared_factor(&certify_levels(t, s), &radius_law(t, s));
    }
}

#[test]
#[ignore = "exhaustive seven-hub cubic search; run in release"]
fn seven_hubs_find_the_smallest_witnesses() {
    let lists = shape_lists();
    for (t, s, witness) in SMALLEST {
        let found = fewest::<3>(&lists, &radius_law(t, s));
        assert_eq!(found, witness.map(|w| w.0), "{t} {s}");
    }
}
