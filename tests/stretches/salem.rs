use super::certificates::{
    assert_squared_factor, carried, certify_tree, divides, grow, tree_cartan, tree_of,
};
use super::cubic::Witness;
use super::hypertrees::{fewest, shape_lists};
use super::polynomial::{Poly, above, evaluate, multiply, top_root_is, unfolded};
use morph::experimental::star::{
    BranchTree, ConnectorRefusal, ConnectorTree, LevelRefusal, StretchTree,
};

/// The cubic g with x³·g(x + 1/x + 2) = x⁶ + a·x⁵ + b·x⁴ + c·x³ + b·x² + a·x + 1.
/// Dividing the sextic by x³ and writing z = x + 1/x gives
/// T(z) = z³ + a·z² + (b − 3)·z + c − 2a, and g(y) = T(y − 2).
pub(super) fn salem_law(a: i128, b: i128, c: i128) -> Poly {
    vec![c + 2 * a - 2 * b - 2, b - 4 * a + 9, a - 6, 1]
}

/// The sextic itself, its own reversal: a tree with its top root as stretch
/// has it once in its Coxeter polynomial, so [`divides`] takes 1 for the
/// reversal.
fn salem_sextic([a, b, c]: [i128; 3]) -> [i128; 7] {
    [1, a, b, c, b, a, 1]
}

/// Every sextic Salem number of trace at most `trace`, as (a, b, c). The hub
/// law g has three distinct real roots, all positive, exactly one above 4, and
/// no integer root, so the monic cubic is irreducible; its two roots below 4
/// give unit-circle pairs, not reals, so the sextic is irreducible too. The
/// trace −a = z₁ + z₂ + z₃ exceeds −2 with z₁, z₂ in (−2, 2), and z₃ < 4 − a
/// bounds |b − 3| by 4 + 4(4 − a) and |c − 2a| by 4(4 − a): the search is
/// finite and misses nothing.
fn sextic_salem(trace: i128) -> Vec<[i128; 3]> {
    let mut found = Vec::new();
    for a in -trace..=1 {
        let (bound_b, bound_c) = (4 + 4 * (4 - a), 4 * (4 - a));
        for b in 3 - bound_b..=3 + bound_b {
            for c in 2 * a - bound_c..=2 * a + bound_c {
                let g = salem_law(a, b, c);
                let r = g[0];
                let discriminant = morph::cubic::discriminant([r, g[1], g[2]]).unwrap();
                if discriminant <= 0 || above(&g, 0, 0) != 3 || above(&g, 4, 0) != 1 {
                    continue;
                }
                if (1..=-r).any(|v| r % v == 0 && evaluate(&g, v) == 0) {
                    continue;
                }
                found.push([a, b, c]);
            }
        }
    }
    found
}

/// How a sextic Salem number's hub law g is met, by the first construction
/// that reaches it, each choosing the tree with the fewest nodes.
#[derive(Debug)]
enum Route {
    /// The level tree on g at two levels.
    Levels([i128; 2], StretchTree),
    /// The level tree on g·(y − r) at three levels.
    Multiple(i128, [i128; 3], StretchTree),
    /// A mixed-connector tree built from the cubic hub law.
    Connectors(ConnectorTree),
    /// None of these: whether an integer separates g's two roots below 4,
    /// and whether a pair of separating levels then failed on room alone.
    Open { separated: bool, room: bool },
}

fn route(g: &[i128]) -> Route {
    let top = (0..).take_while(|&y| above(g, y, 0) > 0).last().unwrap();
    let mut room = false;
    let two = (1..=top)
        .flat_map(|l1| (l1 + 1..=top).map(move |l2| [l1, l2]))
        .filter_map(|levels| match StretchTree::from_levels(g, &levels) {
            Ok(tree) => Some((levels, tree)),
            Err(LevelRefusal::Room) => {
                room = true;
                None
            }
            Err(_) => None,
        })
        .min_by_key(|(_, tree)| tree.node_count());
    if let Some((levels, tree)) = two {
        return Route::Levels(levels, tree);
    }
    let three = (0..=top)
        .flat_map(|r| {
            let h = multiply(g, &[-r, 1]);
            (1..=top).flat_map(move |l1| {
                let h = h.clone();
                (l1 + 1..=top).flat_map(move |l2| {
                    let h = h.clone();
                    (l2 + 1..=top).filter_map(move |l3| {
                        let tree = StretchTree::from_levels(&h, &[l1, l2, l3]).ok()?;
                        Some((r, [l1, l2, l3], tree))
                    })
                })
            })
        })
        .min_by_key(|(_, _, tree)| tree.node_count());
    if let Some((r, levels, tree)) = three {
        return Route::Multiple(r, levels, tree);
    }
    match ConnectorTree::from_cubic(g) {
        Ok(tree) => return Route::Connectors(tree),
        Err(ConnectorRefusal::NoSolution) => (),
        Err(error) => panic!("{g:?}: {error:?}"),
    }
    let separated = (1..=3).any(|l| evaluate(g, l) > 0);
    Route::Open { separated, room }
}

/// Certify a route's tree by [`carried`] and return its node count. A
/// three-level tree's law is g·(y − r) with r below g's top root, so that
/// root is still the top of its squared spectrum.
fn certify_route(g: &[i128], route: &Route) -> Option<usize> {
    let adjacency = match route {
        Route::Levels(_, tree) | Route::Multiple(_, _, tree) => tree_of(tree.edges()),
        Route::Connectors(tree) => tree_of(tree.edges()),
        Route::Open { .. } => return None,
    };
    assert!(carried(&adjacency, g), "{g:?}");
    Some(adjacency.len())
}

/// Every sextic Salem number through `trace`, the route that meets it, and
/// the node count of its certified tree.
fn sextic_census(trace: i128) -> Vec<([i128; 3], Route, Option<usize>)> {
    sextic_salem(trace)
        .into_iter()
        .map(|abc| {
            let [a, b, c] = abc;
            let g = salem_law(a, b, c);
            assert_eq!(unfolded(&g), salem_sextic(abc));
            let route = route(&g);
            let nodes = certify_route(&g, &route);
            assert_eq!(nodes.is_none(), matches!(route, Route::Open { .. }));
            (abc, route, nodes)
        })
        .collect()
}

/// Per trace from −1, the census as [two levels, three levels, connectors,
/// open with the small roots in one unit interval, open with a separating
/// pair of levels that failed on room alone, open with every separating pair
/// failing on its counts].
fn tally(census: &[([i128; 3], Route, Option<usize>)], trace: i128) -> Vec<[usize; 6]> {
    let mut tally = vec![[0; 6]; (trace + 2) as usize];
    for ([a, ..], route, _) in census {
        let column = match route {
            Route::Levels(..) => 0,
            Route::Multiple(..) => 1,
            Route::Connectors(..) => 2,
            Route::Open {
                separated: false, ..
            } => 3,
            Route::Open { room: true, .. } => 4,
            Route::Open { .. } => 5,
        };
        tally[(1 - a) as usize][column] += 1;
    }
    tally
}

/// Cases left by the bounded census through trace 8 that a tree with a color
/// class of at most seven hubs reaches: the fewest nodes in that search, and
/// one witness.
const DEEPER: [([i128; 3], Witness); 22] = [
    (
        [-8, -23, -34],
        (26, &[3, 5, 9, 48, 81], &[12, 1, 1, 1, 8, 1, 1]),
    ),
    ([-8, 10, -17], (27, &[3, 13, 52], &[8, 3, 5, 6, 2, 2])),
    (
        [-7, -21, -31],
        (27, &[3, 5, 24, 41, 96], &[11, 1, 1, 3, 1, 8, 1]),
    ),
    (
        [-7, -4, -15],
        (26, &[3, 12, 21, 112], &[3, 2, 7, 2, 9, 1, 1]),
    ),
    (
        [-6, -6, -15],
        (25, &[3, 5, 10, 116], &[9, 2, 2, 3, 2, 3, 3]),
    ),
    (
        [-6, -4, -13],
        (26, &[3, 12, 21, 97], &[5, 2, 8, 2, 6, 1, 1]),
    ),
    ([-5, -17, -25], (25, &[3, 12, 117], &[7, 1, 8, 1, 1, 3, 3])),
    ([-5, -3, -11], (21, &[3, 13, 52], &[7, 2, 4, 5, 1, 1])),
    (
        [-5, -3, 1],
        (19, &[3, 5, 9, 48, 82], &[3, 7, 1, 1, 2, 1, 3]),
    ),
    ([-5, -3, 4], (21, &[3, 5, 24, 105], &[3, 1, 1, 2, 2, 5, 6])),
    (
        [-4, -15, -22],
        (21, &[3, 5, 24, 41, 96], &[8, 1, 1, 2, 1, 6, 1]),
    ),
    (
        [-4, -3, 2],
        (20, &[3, 5, 24, 42, 96], &[2, 2, 3, 2, 1, 6, 3]),
    ),
    ([-4, -1, 6], (15, &[7, 121], &[2, 1, 3, 2, 2, 2, 2])),
    (
        [-3, -13, -19],
        (21, &[3, 5, 9, 48, 81], &[4, 1, 1, 1, 7, 1, 5]),
    ),
    ([-3, -5, -3], (16, &[3, 5, 122], &[2, 2, 1, 2, 2, 2, 4])),
    (
        [-3, -1, 5],
        (14, &[3, 5, 9, 17, 98], &[4, 2, 1, 1, 1, 2, 2]),
    ),
    ([-2, -10, -15], (17, &[3, 5, 24, 41], &[3, 1, 1, 6, 1, 4])),
    ([-2, -4, -3], (14, &[3, 5, 58], &[2, 2, 1, 2, 2, 4])),
    ([-2, -2, 1], (12, &[3, 5, 9, 17, 34], &[4, 2, 1, 1, 1, 2])),
    ([-2, -1, 3], (12, &[3, 5, 9, 50], &[3, 2, 1, 1, 2, 2])),
    ([-2, 0, 1], (11, &[3, 5, 26], &[3, 2, 1, 2, 2])),
    ([-1, -1, 1], (10, &[3, 5, 9, 18], &[3, 2, 1, 1, 2])),
];

/// Cases left by the bounded census through trace 12 whose small hub roots
/// lie in one unit interval, in census order: no level tree exists.
#[rustfmt::skip]
const SHARED: [[i128; 3]; 130] = [
    [-12, -48, -71], [-12, -47, -69], [-12, -45, -66], [-12, -45, -65], [-12, -43, -62],
    [-12, -43, -61], [-12, -42, -61], [-12, -42, -59], [-12, -41, -58], [-12, -41, -57],
    [-12, -40, -56], [-12, -40, -55], [-12, -39, -54], [-12, -38, -55], [-12, -38, -53],
    [-12, -37, -53], [-12, -37, -52], [-12, -35, -50], [-12, -32, -47], [-12, -16, -31],
    [-12, -15, -30], [-12, -14, -29], [-12, -12, -27], [-12, -11, -26], [-12, -10, -27],
    [-12, -10, -26], [-12, -10, -25], [-12, -9, -25], [-12, -8, -25], [-12, -7, -26],
    [-12, 14, -25], [-12, 30, -41], [-12, 32, -43],
    [-11, -43, -63], [-11, -41, -60], [-11, -41, -59], [-11, -40, -57], [-11, -39, -55],
    [-11, -38, -54], [-11, -38, -53], [-11, -37, -52], [-11, -37, -51], [-11, -36, -52],
    [-11, -36, -51], [-11, -36, -50], [-11, -34, -48], [-11, -33, -47], [-11, -31, -45],
    [-11, -30, -44], [-11, -12, -26], [-11, -11, -25], [-11, -9, -25], [-11, -9, -23],
    [-11, -8, -23], [-11, -4, -23], [-11, 12, -23], [-11, 13, -23], [-11, 29, -39],
    [-10, -40, -59], [-10, -38, -55], [-10, -37, -54], [-10, -37, -53], [-10, -36, -52],
    [-10, -36, -51], [-10, -35, -49], [-10, -34, -48], [-10, -34, -47], [-10, -33, -46],
    [-10, -32, -46], [-10, -32, -45], [-10, -30, -43], [-10, -28, -41], [-10, -12, -25],
    [-10, -9, -22], [-10, -8, -21], [-10, -6, -21], [-10, -4, -21], [-10, 13, -22],
    [-9, -37, -55], [-9, -36, -53], [-9, -35, -51], [-9, -33, -47], [-9, -32, -45], [-9, -31, -45],
    [-9, -31, -44], [-9, -31, -43], [-9, -30, -42], [-9, -29, -41], [-9, -28, -41], [-9, -27, -39],
    [-9, -7, -19], [-9, 9, -19], [-9, 11, -19],
    [-8, -31, -45], [-8, -30, -43], [-8, -29, -41], [-8, -28, -41], [-8, -28, -39], [-8, -27, -38],
    [-8, -25, -36], [-8, -23, -34], [-8, -8, -19], [-8, -7, -18], [-8, -6, -17], [-8, -5, -17],
    [-8, 10, -17],
    [-7, -29, -43], [-7, -27, -39], [-7, -26, -37], [-7, -25, -36], [-7, -25, -35], [-7, -23, -33],
    [-7, -21, -31], [-7, -4, -15],
    [-6, -23, -33], [-6, -22, -31], [-6, -6, -15], [-6, -4, -13],
    [-5, -21, -31], [-5, -20, -29], [-5, -19, -27], [-5, -18, -26], [-5, -17, -25], [-5, -3, -11],
    [-4, -17, -25], [-4, -16, -23], [-4, -15, -22],
    [-3, -15, -23], [-3, -13, -19],
    [-2, -10, -15],
];

/// Other cases left by the bounded census through trace 12, in census order:
/// an integer separates their small hub roots, and a pair of separating
/// levels has whole positive counts but too few places at the center.
#[rustfmt::skip]
const ROOM: [[i128; 3]; 80] = [
    [-12, -22, -19], [-12, -16, -7], [-12, -10, 5], [-12, -8, 9], [-12, -7, 10], [-12, -5, 15],
    [-12, -2, 21], [-12, -1, 22], [-12, -1, 23],
    [-11, -19, -15], [-11, -17, -11], [-11, -13, -3], [-11, -10, 3], [-11, -9, 1], [-11, -9, 4],
    [-11, -7, 9], [-11, -5, 13], [-11, -3, 13], [-11, -2, 19],
    [-10, -20, -19], [-10, -16, -11], [-10, -14, -7], [-10, -10, 1], [-10, -9, 2], [-10, -7, 7],
    [-10, -6, 5], [-10, -4, 13], [-10, -3, 14], [-10, -2, 17], [-10, -1, 18],
    [-9, -13, -7], [-9, -11, -3], [-9, -8, 3], [-9, -7, 1], [-9, -7, 4], [-9, -7, 5], [-9, -4, 11],
    [-9, -1, 17],
    [-8, -16, -15], [-8, -14, -11], [-8, -10, -3], [-8, -8, 1], [-8, -6, 1], [-8, -5, 7],
    [-8, -4, 9], [-8, -3, 10], [-8, -1, 15],
    [-7, -13, -11], [-7, -11, -7], [-7, -7, 1], [-7, -5, 5], [-7, -3, 5], [-7, -2, 11],
    [-7, -1, 12], [-7, -1, 13],
    [-6, -10, -7], [-6, -8, -3], [-6, -4, 5], [-6, -2, 9], [-6, -1, 10],
    [-5, -7, -3], [-5, -5, 1], [-5, -4, 3], [-5, -3, 1], [-5, -3, 4], [-5, -1, 9],
    [-4, -8, -7], [-4, -4, 1], [-4, -3, 2], [-4, -2, 5], [-4, -1, 6], [-4, -1, 7],
    [-3, -5, -3], [-3, -2, 3], [-3, -1, 5],
    [-2, -4, -3], [-2, -2, 1], [-2, -1, 3], [-2, 0, 1],
    [-1, -1, 1],
];

/// A branch tree pinned as [`BranchTree`] stores it: the center's leaves,
/// then each branch type's copies and its nodes' parents, nodes numbered from
/// one in order and zero standing for the center.
type Pinned = (usize, &'static [(usize, &'static [usize])]);

/// For each case of [`SHARED`] and then [`ROOM`], in order, the tree the
/// branch search returns with branches of at most twelve nodes.
#[rustfmt::skip]
const BRANCH_TREES: [Pinned; 210] = [
    (4, &[(9, &[0, 1]), (3, &[0, 1, 1, 3, 1, 5, 1, 7])]),
    (3, &[(10, &[0, 1, 1]), (2, &[0, 1, 1, 3, 1, 5, 1, 7, 1, 9, 1, 11])]),
    (5, &[(7, &[0, 1]), (4, &[0, 1, 1, 1, 4, 4, 6])]),
    (2, &[(9, &[0, 1]), (5, &[0, 1, 2, 2, 2, 1, 6, 7, 7])]),
    (6, &[(7, &[0, 1, 1, 3, 3, 5]), (3, &[0, 1, 2, 3, 3, 5])]),
    (3, &[(6, &[0, 1, 1, 3, 4, 5, 4, 7]), (6, &[0, 1, 2, 1, 4, 1, 6, 7])]),
    (9, &[(5, &[0, 1, 1, 3]), (2, &[0, 1, 1, 3, 1, 5, 6, 6, 6, 6, 6])]),
    (7, &[(6, &[0, 1, 2, 1, 4, 5, 4, 7, 4, 9]), (3, &[0, 1, 2, 3, 4, 3, 6, 3, 8, 9])]),
    (2, &[(9, &[0, 1, 1, 1, 4, 1, 6]), (3, &[0, 1, 2, 3, 3, 3, 6])]),
    (3, &[(4, &[0, 1, 2, 3, 4, 5, 4, 7]), (8, &[0, 1, 1, 3, 4, 5, 1, 7, 8, 9])]),
    (13, &[(1, &[0, 1, 1, 1, 1, 1, 1, 1, 8]), (2, &[0, 1, 2, 2, 1, 5, 6, 7, 8, 8, 10, 10])]),
    (1, &[(1, &[0, 1, 1, 1, 4, 4, 6]), (12, &[0, 1, 1, 3, 1, 5, 5])]),
    (12, &[(2, &[0, 1, 1, 3, 3, 1, 6, 7, 8, 7, 10]), (2, &[0, 1, 2, 2, 1, 5, 6, 1, 8, 9, 10, 10])]),
    (10, &[(5, &[0, 1]), (1, &[0, 1, 1, 1, 1, 5, 1, 7, 1, 9])]),
    (12, &[(3, &[0, 1, 1, 3, 3, 5, 1, 7, 7, 9]), (1, &[0, 1, 2, 2, 2, 1, 6, 7, 6, 9])]),
    (11, &[(1, &[0, 1, 1, 3]), (3, &[0, 1, 1, 1, 1, 1, 1, 7])]),
    (6, &[(7, &[0, 1, 1]), (2, &[0, 1, 1, 1, 1, 1, 6, 6, 8, 8, 10])]),
    (12, &[(3, &[0, 1, 1, 3, 3, 3, 6]), (1, &[0, 1, 1, 3, 3, 1, 6, 6])]),
    (12, &[(3, &[0, 1]), (1, &[0, 1, 1, 1, 1, 5])]),
    (13, &[(1, &[0, 1, 1, 1, 4, 5]), (1, &[0, 1, 2, 2, 2, 2, 1, 7, 7, 7, 10, 10])]),
    (4, &[(7, &[0, 1, 2, 2]), (3, &[0, 1, 1, 1, 4, 5, 4, 7, 7, 4, 10, 10])]),
    (11, &[(2, &[0, 1, 2, 3, 3, 3, 3, 7, 7]), (2, &[0, 1, 2, 3, 4, 4, 6, 7, 7])]),
    (9, &[(3, &[0, 1, 1, 1, 4, 5, 4, 7, 7]), (2, &[0, 1, 2, 2, 2, 5, 1, 7, 8, 9, 9])]),
    (10, &[(2, &[0, 1, 1, 1, 1, 5, 5]), (2, &[0, 1, 1, 3, 4, 4, 4, 7, 8])]),
    (11, &[(2, &[0, 1, 1]), (1, &[0, 1, 1, 1, 1, 1, 6, 6, 1, 9, 10])]),
    (10, &[(1, &[0, 1, 1, 1, 1, 1, 6, 6]), (3, &[0, 1, 1, 3, 4, 4, 4, 4, 8, 9])]),
    (9, &[(1, &[0, 1, 1, 1, 4, 5, 4, 7, 7]), (4, &[0, 1, 2, 2, 2, 5, 1, 7, 8, 9, 9])]),
    (11, &[(2, &[0, 1, 1, 1, 1, 5, 5]), (1, &[0, 1, 1, 3, 4, 4, 4, 7, 8])]),
    (10, &[(1, &[0, 1, 2]), (3, &[0, 1, 1, 1, 4, 5])]),
    (4, &[(5, &[0, 1, 1, 1, 1, 1, 1, 1, 8, 9]), (1, &[0, 1, 2, 2, 1, 5, 5, 5, 5, 9, 10])]),
    (9, &[(1, &[0, 1, 1, 1, 1, 5, 6, 5, 8, 5, 10]), (2, &[0, 1, 2, 2, 1, 5, 5, 5, 5, 9, 10, 10])]),
    (6, &[(2, &[0, 1, 2, 2, 2, 1, 6, 6, 6, 6]), (2, &[0, 1, 2, 2, 2, 1, 6, 6, 8, 9, 9])]),
    (8, &[(1, &[0, 1, 2, 2, 2]), (1, &[0, 1, 1, 1, 1, 1, 6, 7, 7, 7])]),
    (6, &[(2, &[0, 1, 1, 3, 3, 5, 6, 7]), (7, &[0, 1, 2, 3, 1, 5, 5, 7])]),
    (4, &[(10, &[0, 1]), (1, &[0, 1, 1, 1, 1, 5, 1, 7, 1, 9])]),
    (3, &[(11, &[0, 1, 2, 3, 3, 5]), (1, &[0, 1, 2, 1, 4, 1, 6, 1, 8, 1, 10])]),
    (1, &[(8, &[0, 1]), (5, &[0, 1, 1, 1, 1, 5])]),
    (1, &[(6, &[0, 1]), (7, &[0, 1, 1, 3, 3, 1, 6, 7])]),
    (10, &[(1, &[0, 1, 2, 3, 3, 3, 3, 3, 3]), (4, &[0, 1, 2, 1, 4, 1, 6, 7, 7, 7, 10])]),
    (1, &[(8, &[0, 1, 1, 1, 1, 5, 5, 7]), (4, &[0, 1, 2, 3, 3, 5, 5, 5])]),
    (1, &[(10, &[0, 1, 1]), (2, &[0, 1, 1, 1, 1, 1, 1, 1, 8])]),
    (1, &[(1, &[0, 1, 1, 1, 4, 4, 6]), (11, &[0, 1, 1, 3, 1, 5, 5])]),
    (6, &[(6, &[0, 1]), (3, &[0, 1, 1, 3, 3, 3, 3, 3, 8])]),
    (9, &[(4, &[0, 1, 1, 3, 3, 5]), (2, &[0, 1, 2, 2, 1, 5, 6])]),
    (12, &[(1, &[0, 1, 1, 1, 1, 1, 1, 1, 8]), (2, &[0, 1, 2, 3, 4, 3, 6, 7, 7, 6, 10, 10])]),
    (12, &[(1, &[0, 1]), (2, &[0, 1, 1, 1, 4, 4, 6, 1, 8, 8, 10])]),
    (10, &[(3, &[0, 1, 2, 3, 3, 3, 6]), (2, &[0, 1, 1, 3, 3, 1, 6, 6])]),
    (0, &[(11, &[0, 1, 1, 3, 1, 5]), (1, &[0, 1, 1, 1, 1, 1, 6, 1, 8, 1, 10])]),
    (10, &[(4, &[0, 1]), (1, &[0, 1, 1, 3, 3, 3, 1, 7, 8, 7, 10])]),
    (8, &[(1, &[0, 1, 2, 2, 2, 5, 5]), (4, &[0, 1, 1, 1, 4, 5, 4, 7, 7])]),
    (6, &[(6, &[0, 1, 1]), (1, &[0, 1, 1, 3, 4, 4, 4, 3, 8, 8, 10, 11])]),
    (6, &[(3, &[0, 1, 2]), (3, &[0, 1, 1, 1, 1, 1, 6, 7, 6, 9, 9, 9])]),
    (9, &[(2, &[0, 1, 1, 1, 1, 5, 6, 7, 8, 8]), (2, &[0, 1, 2, 2, 4, 5, 5, 7, 8, 8, 10, 11])]),
    (10, &[(2, &[0, 1, 1, 1, 4, 4, 4, 4, 4, 4, 10, 10]), (1, &[0, 1, 1, 3, 4, 4, 4, 4, 4, 9, 10, 10])]),
    (9, &[(3, &[0, 1, 2]), (1, &[0, 1, 2, 1, 4, 4, 4, 1, 8, 8, 10, 11])]),
    (2, &[(7, &[0, 1, 2, 2, 4]), (2, &[0, 1, 2, 2, 2, 2, 2, 7, 7, 7])]),
    (5, &[(4, &[0, 1, 2, 2, 2, 5, 6, 7]), (2, &[0, 1, 2, 2, 1, 5, 6, 5, 8, 9, 10, 11])]),
    (6, &[(1, &[0, 1, 1, 1, 1]), (2, &[0, 1, 2, 2, 2, 5, 5, 5, 8, 9, 9, 9])]),
    (11, &[(3, &[0, 1, 2, 3, 3, 5, 6, 7, 7, 9]), (1, &[0, 1, 1, 3, 3, 3, 6, 3, 8, 3, 10])]),
    (3, &[(7, &[0, 1, 1]), (3, &[0, 1, 2, 1, 4, 4, 1, 7, 7, 1, 10, 11])]),
    (3, &[(5, &[0, 1]), (5, &[0, 1, 1, 1, 4, 1, 6])]),
    (1, &[(8, &[0, 1]), (3, &[0, 1, 1, 1, 1, 1, 1, 7, 1, 9])]),
    (4, &[(8, &[0, 1, 1, 1]), (1, &[0, 1, 1, 3, 3, 5, 3, 7])]),
    (1, &[(9, &[0, 1]), (3, &[0, 1, 1, 1, 1, 1, 6])]),
    (8, &[(3, &[0, 1, 2, 1, 4, 1, 6, 7, 6, 9]), (3, &[0, 1, 2, 3, 4, 3, 6, 7, 6, 9])]),
    (5, &[(6, &[0, 1, 1]), (2, &[0, 1, 1, 3, 1, 5, 1, 7, 1, 9])]),
    (8, &[(1, &[0, 1, 1, 3, 4, 3, 6, 7, 8, 9]), (5, &[0, 1, 2, 1, 4, 5, 6, 7, 6, 9])]),
    (8, &[(5, &[0, 1, 1, 3, 4, 4, 3, 7, 8]), (1, &[0, 1, 2, 3, 3, 5, 2, 7, 8, 9])]),
    (5, &[(8, &[0, 1]), (1, &[0, 1, 1, 3, 3, 3, 1, 7, 8, 7, 10])]),
    (9, &[(2, &[0, 1, 1, 3, 3, 5]), (3, &[0, 1, 2, 2, 1, 5, 6])]),
    (10, &[(3, &[0, 1, 1, 3, 3, 3, 6]), (1, &[0, 1, 2, 2, 2, 1, 6, 7, 7])]),
    (7, &[(5, &[0, 1, 1, 1, 4, 4]), (1, &[0, 1, 1, 3, 3, 3, 3, 7, 7, 3, 10, 11])]),
    (3, &[(6, &[0, 1, 1, 1, 4, 1, 6, 7, 6, 9, 9]), (1, &[0, 1, 2, 1, 4, 4, 1, 7, 7, 1, 10, 10])]),
    (9, &[(2, &[0, 1, 1, 1, 4, 4, 4, 4, 4, 9, 9]), (1, &[0, 1, 1, 3, 4, 1, 6, 7, 7, 7, 10, 10])]),
    (9, &[(2, &[0, 1, 1, 1, 4, 4, 4]), (1, &[0, 1, 1, 1, 4, 5, 4, 7, 7])]),
    (8, &[(1, &[0, 1, 1]), (3, &[0, 1, 2, 2, 4, 4, 1, 7, 8, 9, 9])]),
    (10, &[(1, &[0, 1, 1]), (1, &[0, 1, 1, 1, 1, 5, 6])]),
    (7, &[(1, &[0, 1, 1, 1]), (1, &[0, 1, 1, 1, 1, 1, 1, 7, 7, 7, 7])]),
    (8, &[(5, &[0, 1, 1, 3, 1, 5, 5, 7, 7, 9])]),
    (1, &[(10, &[0, 1, 1]), (1, &[0, 1, 1, 1, 1, 5, 1, 7, 1, 9])]),
    (3, &[(5, &[0, 1]), (5, &[0, 1, 2, 2, 1, 5, 6])]),
    (1, &[(6, &[0, 1, 1, 1, 1, 1, 1, 1]), (1, &[0, 1, 1, 3, 1, 5, 6, 7, 6, 9, 6, 11])]),
    (8, &[(4, &[0, 1, 1, 3, 3, 3, 3, 3, 8]), (1, &[0, 1, 2, 3, 4, 1, 6, 7, 6, 9])]),
    (11, &[(1, &[0, 1, 1, 3, 3, 3]), (1, &[0, 1, 1, 1, 1, 5, 1, 7, 1, 9, 9, 11])]),
    (6, &[(4, &[0, 1, 1, 3, 3, 5]), (3, &[0, 1, 2, 3, 2, 5])]),
    (1, &[(1, &[0, 1, 1, 1, 4, 4, 6]), (9, &[0, 1, 1, 3, 1, 5, 5])]),
    (8, &[(3, &[0, 1, 1, 3, 1, 5, 1, 7, 1, 9]), (1, &[0, 1, 2, 3, 3, 5, 3, 7, 3, 9])]),
    (9, &[(2, &[0, 1, 1, 1, 1, 1, 1, 7, 8, 9, 9, 11]), (1, &[0, 1, 1, 3, 1, 5, 6, 7, 7, 7, 7, 7])]),
    (7, &[(4, &[0, 1]), (1, &[0, 1, 1, 1, 1, 1, 1, 7, 1, 9, 1, 11])]),
    (2, &[(9, &[0, 1, 1]), (1, &[0, 1, 2, 2, 2, 2, 2, 2, 2, 9])]),
    (8, &[(1, &[0, 1, 1, 1, 1, 5, 6, 1, 8, 9, 9]), (2, &[0, 1, 2, 2, 4, 4, 4, 4, 4, 9, 9])]),
    (8, &[(1, &[0, 1, 2, 2, 4, 5, 5, 5]), (1, &[0, 1, 2, 3, 3, 2, 6, 6, 6])]),
    (6, &[(1, &[0, 1, 2, 2, 2, 5, 6, 5, 8, 5, 10]), (2, &[0, 1, 2, 2, 1, 5, 5, 5, 5, 9, 10, 10])]),
    (3, &[(7, &[0, 1, 1, 1]), (1, &[0, 1, 1, 3, 4, 4, 4, 3, 8, 9, 8, 11])]),
    (6, &[(3, &[0, 1, 1, 3, 3, 5]), (3, &[0, 1, 1, 3, 4, 5, 4, 7, 4, 9])]),
    (1, &[(8, &[0, 1]), (2, &[0, 1, 1, 1, 4, 4, 1, 7, 7, 1, 10, 11])]),
    (5, &[(6, &[0, 1]), (1, &[0, 1, 1, 3, 3, 1, 6, 6, 1, 9, 10])]),
    (7, &[(4, &[0, 1, 2, 1, 4, 5, 4, 7, 4, 9]), (1, &[0, 1, 2, 3, 4, 3, 6, 3, 8, 9])]),
    (8, &[(1, &[0, 1, 2, 2, 2, 1, 6, 7, 6, 9]), (3, &[0, 1, 2, 2, 2, 5, 1, 7, 8, 8, 10])]),
    (3, &[(7, &[0, 1, 1]), (1, &[0, 1, 1, 1, 1, 5, 6, 7, 7, 7, 10])]),
    (8, &[(3, &[0, 1]), (1, &[0, 1, 1, 3, 3, 1, 6, 7])]),
    (6, &[(3, &[0, 1, 1]), (1, &[0, 1, 1, 1, 1, 5, 6])]),
    (7, &[(2, &[0, 1, 1, 1, 4, 5, 4, 7, 7]), (1, &[0, 1, 2, 2, 2, 5, 1, 7, 8, 9, 9])]),
    (8, &[(1, &[0, 1, 1, 1, 4, 4, 4, 4, 4, 9, 9]), (1, &[0, 1, 1, 1, 4, 5, 4, 7, 4, 9, 9, 9])]),
    (7, &[(1, &[0, 1, 2]), (2, &[0, 1, 1, 1, 4, 5])]),
    (3, &[(1, &[0, 1, 2, 2]), (1, &[0, 1, 1, 1, 1, 1, 1, 1, 8, 9, 9])]),
    (1, &[(7, &[0, 1, 1, 1, 4]), (1, &[0, 1, 1, 1, 1, 5, 1, 7, 1, 9])]),
    (1, &[(8, &[0, 1]), (2, &[0, 1, 2, 2, 1, 5, 6, 7, 6, 9, 6, 11])]),
    (6, &[(1, &[0, 1, 1, 3, 4, 3, 6, 3, 8, 9]), (4, &[0, 1, 1, 3, 4, 5, 4, 7, 4, 9])]),
    (2, &[(6, &[0, 1]), (2, &[0, 1, 1, 1, 1, 1, 6])]),
    (8, &[(1, &[0, 1, 1, 3, 4, 5, 5, 7, 4, 9, 10, 11]), (2, &[0, 1, 2, 3, 1, 5, 5, 7, 1, 9, 10, 11])]),
    (1, &[(3, &[0, 1, 1, 1, 4]), (1, &[0, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 11])]),
    (5, &[(2, &[0, 1]), (2, &[0, 1, 1, 1, 1, 1, 6, 1, 8, 8, 8, 11])]),
    (3, &[(1, &[0, 1, 1, 1, 1, 1, 1, 1, 1, 9, 10]), (1, &[0, 1, 2, 2, 4, 4, 1, 7, 8, 9, 9])]),
    (0, &[(7, &[0, 1, 1]), (2, &[0, 1, 2, 2, 4, 1, 6, 6, 8])]),
    (5, &[(2, &[0, 1, 2, 3, 4, 5, 6, 7]), (1, &[0, 1, 1, 1, 1, 1, 1, 1, 1, 9])]),
    (3, &[(1, &[0, 1, 2, 1, 4, 4]), (1, &[0, 1, 1, 1, 1, 1, 1, 7, 7, 1, 10, 11])]),
    (6, &[(1, &[0, 1, 1, 3, 4, 4, 4, 7, 8]), (1, &[0, 1, 2, 1, 4, 4, 1, 7, 7])]),
    (3, &[(3, &[0, 1]), (3, &[0, 1, 2, 2, 1, 5, 6])]),
    (1, &[(3, &[0, 1, 1, 3, 4, 5]), (1, &[0, 1, 1, 1, 1, 1, 1, 1, 8, 1, 10])]),
    (1, &[(5, &[0, 1, 1, 3]), (1, &[0, 1, 1, 3, 3, 3, 3, 3, 3, 3, 3, 11])]),
    (7, &[(1, &[0, 1]), (1, &[0, 1, 1, 1, 4, 4, 6, 1, 8, 9, 10])]),
    (3, &[(4, &[0, 1]), (1, &[0, 1, 1, 1, 4, 4, 1, 7, 7, 1, 10, 11])]),
    (5, &[(1, &[0, 1, 2]), (1, &[0, 1, 2, 2, 2, 2, 1, 7, 7, 7, 10, 10])]),
    (1, &[(4, &[0, 1]), (2, &[0, 1, 1, 1, 1, 5])]),
    (3, &[(3, &[0, 1, 1]), (1, &[0, 1, 2, 1, 4, 4, 1, 7, 7, 1, 10, 11])]),
    (6, &[(1, &[0, 1]), (1, &[0, 1, 1, 3, 3, 3, 6, 1, 8, 8, 10, 10])]),
    (2, &[(3, &[0, 1]), (1, &[0, 1, 1, 1, 4, 1, 6, 1, 8])]),
    (1, &[(2, &[0, 1, 1, 1, 1, 1]), (1, &[0, 1, 1, 3, 1, 5, 6, 7])]),
    (4, &[(1, &[0, 1]), (1, &[0, 1, 2, 2, 2, 1, 6, 7, 6, 9])]),
    (1, &[(10, &[0, 1, 2, 1, 4, 5]), (3, &[0, 1, 2, 3, 4, 5])]),
    (1, &[(4, &[0, 1, 2, 1, 4, 5]), (9, &[0, 1, 2, 3, 4, 5])]),
    (1, &[(9, &[0, 1, 2, 1, 4, 5, 4, 7]), (3, &[0, 1, 2, 3, 4, 5, 4, 7])]),
    (1, &[(7, &[0, 1, 2, 1, 4, 5, 4, 7]), (5, &[0, 1, 2, 3, 4, 5, 4, 7])]),
    (1, &[(3, &[0, 1, 1, 3, 1, 5, 5]), (9, &[0, 1, 2, 3, 3, 5, 5])]),
    (1, &[(2, &[0, 1, 2, 1, 4, 1, 6, 7]), (10, &[0, 1, 2, 3, 4, 5, 4, 7])]),
    (0, &[(12, &[0, 1]), (1, &[0, 1, 2, 2, 4, 1, 6, 7, 8])]),
    (0, &[(12, &[0, 1]), (1, &[0, 1, 2, 2, 4, 4])]),
    (0, &[(12, &[0, 1]), (1, &[0, 1, 2, 3, 4, 3, 6])]),
    (1, &[(8, &[0, 1, 2, 1, 4, 5]), (4, &[0, 1, 2, 3, 4, 5])]),
    (1, &[(6, &[0, 1, 2, 1, 4, 5]), (6, &[0, 1, 2, 3, 4, 5])]),
    (1, &[(2, &[0, 1, 2, 1, 4, 5]), (10, &[0, 1, 2, 3, 4, 5])]),
    (1, &[(9, &[0, 1, 2, 1, 4, 5, 4, 7]), (2, &[0, 1, 2, 3, 4, 5, 4, 7])]),
    (5, &[(7, &[0, 1, 2, 3, 2, 5]), (1, &[0, 1, 2, 2, 1, 5, 6])]),
    (1, &[(4, &[0, 1, 1, 3, 1, 5, 5]), (7, &[0, 1, 2, 3, 3, 5, 5])]),
    (1, &[(8, &[0, 1, 2, 3, 4, 5]), (3, &[0, 1, 2, 1, 4, 1, 6, 7, 8, 9, 8, 11])]),
    (1, &[(2, &[0, 1, 2, 1, 4, 1, 6, 7]), (9, &[0, 1, 2, 3, 4, 5, 4, 7])]),
    (5, &[(5, &[0, 1, 2, 3, 2, 5, 2, 7]), (2, &[0, 1, 2, 2, 1, 5, 5, 1, 8, 9])]),
    (0, &[(11, &[0, 1]), (1, &[0, 1, 2, 2, 4, 1, 6, 7, 8])]),
    (0, &[(10, &[0, 1, 1, 1, 4]), (1, &[0, 1, 2, 3, 4, 5, 6])]),
    (1, &[(6, &[0, 1, 2, 1, 4, 5]), (5, &[0, 1, 2, 3, 4, 5])]),
    (1, &[(4, &[0, 1, 2, 1, 4, 5]), (7, &[0, 1, 2, 3, 4, 5])]),
    (0, &[(11, &[0, 1]), (1, &[0, 1, 2, 3, 4])]),
    (0, &[(8, &[0, 1, 1, 1, 1, 5]), (1, &[0, 1, 2, 2, 1, 5, 6, 7, 6, 9])]),
    (1, &[(3, &[0, 1, 2, 1, 4, 1, 6, 7]), (7, &[0, 1, 2, 3, 4, 5, 4, 7])]),
    (1, &[(7, &[0, 1, 1, 1]), (2, &[0, 1, 2, 2, 1, 5, 6, 6, 8, 9, 9])]),
    (0, &[(9, &[0, 1, 1, 3, 3, 3, 3]), (1, &[0, 1, 2, 3, 3, 3, 2, 7, 8, 7, 10])]),
    (0, &[(9, &[0, 1]), (2, &[0, 1, 2, 2, 4, 1, 6, 7, 8])]),
    (0, &[(10, &[0, 1]), (1, &[0, 1, 2, 2, 4, 1, 6, 7, 8])]),
    (0, &[(10, &[0, 1]), (1, &[0, 1, 2, 2, 4, 4])]),
    (1, &[(4, &[0, 1, 2, 1, 4, 5]), (6, &[0, 1, 2, 3, 4, 5])]),
    (1, &[(2, &[0, 1, 2, 1, 4, 5]), (8, &[0, 1, 2, 3, 4, 5])]),
    (1, &[(7, &[0, 1, 2, 1, 4, 5, 4, 7]), (2, &[0, 1, 2, 3, 4, 5, 4, 7])]),
    (5, &[(5, &[0, 1, 2, 3, 2, 5]), (1, &[0, 1, 2, 2, 1, 5, 6])]),
    (1, &[(3, &[0, 1, 1, 3, 1, 5, 5]), (6, &[0, 1, 2, 3, 3, 5, 5])]),
    (1, &[(3, &[0, 1, 2, 1, 4, 1, 6, 7]), (6, &[0, 1, 2, 3, 4, 5, 4, 7])]),
    (0, &[(8, &[0, 1, 1, 3, 3, 3, 3]), (1, &[0, 1, 2, 3, 3, 3, 2, 7, 8, 7, 10])]),
    (0, &[(9, &[0, 1]), (1, &[0, 1, 2, 3, 4, 3, 6])]),
    (0, &[(8, &[0, 1, 1, 1, 4]), (1, &[0, 1, 2, 3, 4, 5, 6])]),
    (1, &[(6, &[0, 1, 2, 1, 4, 5]), (3, &[0, 1, 2, 3, 4, 5])]),
    (1, &[(2, &[0, 1, 2, 1, 4, 5]), (7, &[0, 1, 2, 3, 4, 5])]),
    (0, &[(9, &[0, 1]), (1, &[0, 1, 2, 3, 4])]),
    (5, &[(4, &[0, 1, 2, 3, 2, 5]), (1, &[0, 1, 2, 2, 1, 5, 6])]),
    (1, &[(6, &[0, 1, 2, 3, 4, 5]), (2, &[0, 1, 2, 1, 4, 1, 6, 7, 8, 9, 8, 11])]),
    (0, &[(7, &[0, 1, 1, 3, 3, 3, 3]), (1, &[0, 1, 2, 3, 3, 3, 2, 7, 8, 7, 10])]),
    (0, &[(7, &[0, 1]), (2, &[0, 1, 2, 2, 4, 1, 6, 7, 8])]),
    (0, &[(8, &[0, 1]), (1, &[0, 1, 2, 3, 4, 3, 6])]),
    (1, &[(6, &[0, 1, 2, 1, 4, 5]), (2, &[0, 1, 2, 3, 4, 5])]),
    (1, &[(4, &[0, 1, 2, 1, 4, 5]), (4, &[0, 1, 2, 3, 4, 5])]),
    (0, &[(8, &[0, 1]), (1, &[0, 1, 2, 3, 4])]),
    (1, &[(2, &[0, 1, 2, 1, 4, 1, 6, 7]), (5, &[0, 1, 2, 3, 4, 5, 4, 7])]),
    (6, &[(2, &[0, 1, 2, 3, 4, 5]), (1, &[0, 1, 2, 2, 2, 5, 6, 7, 6, 9, 6, 11])]),
    (0, &[(7, &[0, 1]), (1, &[0, 1, 2, 2, 4, 1, 6, 7, 8])]),
    (0, &[(7, &[0, 1]), (1, &[0, 1, 2, 2, 4, 4])]),
    (0, &[(7, &[0, 1]), (1, &[0, 1, 2, 3, 4, 3, 6])]),
    (1, &[(4, &[0, 1, 2, 1, 4, 5]), (3, &[0, 1, 2, 3, 4, 5])]),
    (1, &[(2, &[0, 1, 2, 1, 4, 5]), (5, &[0, 1, 2, 3, 4, 5])]),
    (0, &[(2, &[0, 1, 2, 3, 1, 5, 5, 5, 5, 5, 5, 5]), (1, &[0, 1, 2, 3, 4, 3, 6, 2, 8, 9, 10, 10])]),
    (0, &[(6, &[0, 1]), (1, &[0, 1, 2, 2, 4, 1, 6, 7, 8])]),
    (0, &[(6, &[0, 1]), (1, &[0, 1, 2, 2, 4, 4])]),
    (0, &[(1, &[0, 1, 2, 1, 4, 1, 6, 1, 8, 1, 10]), (1, &[0, 1, 2, 3, 2, 5, 5, 5, 5, 5, 5, 5])]),
    (0, &[(6, &[0, 1]), (1, &[0, 1, 2, 3, 4])]),
    (0, &[(1, &[0, 1, 2, 3, 2, 5, 2, 7, 2, 9]), (1, &[0, 1, 2, 1, 4, 1, 6, 6, 6, 6, 6, 6])]),
    (5, &[(1, &[0, 1, 2, 3, 2, 5]), (1, &[0, 1, 2, 2, 1, 5, 6])]),
    (0, &[(4, &[0, 1]), (2, &[0, 1, 2, 2, 4, 1, 6, 7, 8])]),
    (0, &[(5, &[0, 1]), (1, &[0, 1, 2, 3, 4, 3, 6])]),
    (4, &[(1, &[0, 1, 1, 1, 1, 5, 5, 5]), (1, &[0, 1, 2, 1, 4, 5, 6, 7, 6, 9, 10, 11])]),
    (0, &[(5, &[0, 1]), (1, &[0, 1, 2, 3, 4])]),
    (1, &[(3, &[0, 1]), (1, &[0, 1, 2, 2, 1, 5, 6, 1, 8, 9, 10, 10])]),
    (0, &[(4, &[0, 1]), (1, &[0, 1, 2, 2, 4, 1, 6, 7, 8])]),
    (2, &[(1, &[0, 1, 1, 3, 4, 5, 4, 7, 4, 9, 4, 11])]),
    (0, &[(2, &[0, 1]), (1, &[0, 1, 2, 3, 4, 3, 6, 3, 8, 3, 10])]),
    (3, &[(1, &[0, 1, 2, 1, 4, 1, 6, 1, 8, 9, 10, 11])]),
    (1, &[(1, &[0, 1]), (1, &[0, 1, 2, 3, 4, 1, 6, 7, 6, 9, 6, 11])]),
    (1, &[(1, &[0, 1, 2, 1, 4, 5, 6, 7, 6, 9, 6, 11])]),
    (3, &[(1, &[0, 1, 2, 1, 4, 1, 6, 7, 8, 9])]),
    (1, &[(1, &[0, 1, 2, 1, 4, 1, 6, 7, 8, 9])]),
    (1, &[(1, &[0, 1, 2, 1, 4, 5, 6, 7, 6, 9])]),
    (2, &[(1, &[0, 1, 2, 3, 3, 5, 6, 6])]),
    (1, &[(1, &[0, 1, 2, 1, 4, 5, 6, 7])]),
];

/// The tree of a pinned row, numbered as [`BranchTree::edges`] numbers it:
/// each branch copy's nodes in turn after the center, then the leaves.
fn pinned_tree((leaves, branches): Pinned) -> Vec<Vec<usize>> {
    let mut tree = vec![Vec::new()];
    for &(copies, parents) in branches {
        for _ in 0..copies {
            let start = tree.len() - 1;
            for &parent in parents {
                grow(&mut tree, if parent == 0 { 0 } else { start + parent });
            }
        }
    }
    for _ in 0..leaves {
        grow(&mut tree, 0);
    }
    tree
}

/// The census's open cases as [`SHARED`] and [`ROOM`] list them: whether an
/// integer separates the small hub roots, where one then always failed on
/// room alone.
fn open_cases(census: &[([i128; 3], Route, Option<usize>)]) -> [Vec<[i128; 3]>; 2] {
    let mut cases = [Vec::new(), Vec::new()];
    for (abc, route, _) in census {
        if let Route::Open { separated, room } = route {
            assert_eq!(separated, room, "{abc:?}");
            cases[usize::from(*separated)].push(*abc);
        }
    }
    cases
}

#[test]
fn the_smallest_sextic_salem_numbers_and_their_trees() {
    let census = sextic_census(4);
    assert_eq!(
        tally(&census, 4),
        [
            [0, 0, 0, 0, 0, 0],
            [3, 0, 1, 0, 0, 0],
            [13, 0, 1, 0, 1, 0],
            [31, 0, 3, 1, 4, 0],
            [69, 0, 5, 2, 3, 0],
            [125, 0, 5, 3, 6, 0]
        ]
    );
    let within = |list: &[[i128; 3]]| {
        list.iter()
            .filter(|abc| abc[0] >= -4)
            .copied()
            .collect::<Vec<_>>()
    };
    assert_eq!(open_cases(&census), [within(&SHARED), within(&ROOM)]);
    let find = |abc: [i128; 3]| census.iter().find(|(x, ..)| *x == abc).unwrap();
    // The smallest, x⁶ − x⁴ − x³ − x² + 1: the (2, 2, 3) star.
    let (abc, Route::Levels(levels, tree), Some(8)) = find([0, -1, -1]) else {
        panic!("the smallest sextic Salem number")
    };
    assert_eq!(*levels, [1, 2]);
    assert_eq!(tree.center_degree(), 3);
    assert_eq!(tree.groups(), [(1, 2), (2, 1)]);
    let star = tree_of(tree.edges());
    assert_eq!(divides(&star, &salem_sextic(*abc), &[1]), Some(true));
    assert_squared_factor(&star, &salem_law(abc[0], abc[1], abc[2]));
    // x⁶ − 4x⁴ − 7x³ − 4x² + 1: its small hub roots share (0, 1), so no level
    // tree has it, but a connector carrying hubs of leaf counts 0, 0 and 1
    // has its pole 2 − √2 between them.
    let (abc, Route::Connectors(tree), Some(9)) = find([0, -4, -7]) else {
        panic!("the smallest shared case")
    };
    assert!((1..=4).all(|y| evaluate(&salem_law(0, -4, -7), y) < 0));
    assert_eq!(tree.center_degree(), 3);
    assert_eq!(tree.types(), [(vec![0], 1), (vec![0, 0, 1], 1)]);
    let spokes = tree_of(tree.edges());
    assert_eq!(divides(&spokes, &salem_sextic(*abc), &[1]), Some(true));
    assert_squared_factor(&spokes, &salem_law(abc[0], abc[1], abc[2]));
    // x⁶ − x⁵ − x⁴ + x³ − x² − x + 1: a separating pair of levels lacks room
    // and the bounded connector search fails; a hub one layer deeper works.
    let (
        abc,
        Route::Open {
            separated: true,
            room: true,
        },
        None,
    ) = find([-1, -1, 1])
    else {
        panic!("the smallest open case")
    };
    let (_, (nodes, connectors, degrees)) = DEEPER[21];
    let law = salem_law(-1, -1, 1);
    let found = certify_tree(&law, &salem_sextic(*abc), &[1], connectors, degrees);
    assert_eq!(found, nodes);
}

#[test]
fn a_wider_connector_carries_the_trace_three_sextic() {
    let (a, b, c) = (-3, -15, -23);
    let g = salem_law(a, b, c);
    assert!(matches!(
        route(&g),
        Route::Open {
            separated: false,
            ..
        }
    ));
    let witness = Route::Connectors(
        ConnectorTree::new(6, vec![(vec![0], 3), (vec![0, 0, 1, 1, 1], 1)]).unwrap(),
    );
    assert_eq!(certify_route(&g, &witness), Some(18));
}

#[test]
fn connector_law_can_share_a_lower_root_with_a_branch() {
    // One {0,0} connector on a degree-three center gives y(y-1)(y-4).
    // Inverting E=y(y-2) modulo this reducible cubic would miss the tree.
    let g = [0, 4, -5, 1];
    let tree = ConnectorTree::from_cubic(&g).unwrap();
    assert!(carried(&tree_of(tree.edges()), &g));
}

#[test]
fn the_deeper_trees_carry_their_sextic_stretches() {
    for (abc, (nodes, connectors, degrees)) in DEEPER {
        let [a, b, c] = abc;
        let law = salem_law(a, b, c);
        assert!(matches!(route(&law), Route::Open { .. }), "{abc:?}");
        let found = certify_tree(&law, &salem_sextic(abc), &[1], connectors, degrees);
        assert_eq!(found, nodes, "{abc:?}");
    }
}

/// x⁶ − 3x⁵ − 2x⁴ + 3x³ − 2x² − 3x + 1, the smallest-trace number the census
/// leaves open: g = y³ − 9y² + 19y − 1 has roots near 0.0540, 3.2520 and
/// 5.6940. A center of degree 4 carries three paths of two edges and a
/// connector to two hubs: one with a leaf and a path of two edges, the other
/// with a path of three. Then
/// y − 4 = 3/(y − 1) + (2y − 3)/((y − 1)(y − 4)), which clears to g, and the
/// pole 4 lies below y₃.
#[test]
fn a_deeper_branch_carries_the_smallest_open_sextic() {
    let check = |tree: &BranchTree| {
        let adjacency = tree_of(tree.edges());
        assert_eq!(tree.node_count(), 16);
        assert!(top_root_is(
            &tree_cartan(&adjacency).squared_law().unwrap(),
            &salem_law(-3, -2, 3)
        ));
    };
    let abc = [-3, -2, 3];
    let g = salem_law(-3, -2, 3);
    assert!(ROOM.contains(&abc));
    let mut tree = vec![Vec::new()];
    for _ in 0..3 {
        let middle = grow(&mut tree, 0);
        grow(&mut tree, middle);
    }
    let connector = grow(&mut tree, 0);
    let hub = grow(&mut tree, connector);
    grow(&mut tree, hub);
    let middle = grow(&mut tree, hub);
    grow(&mut tree, middle);
    let mut end = connector;
    for _ in 0..4 {
        end = grow(&mut tree, end);
    }
    assert_eq!(tree.len(), 16);
    assert!(top_root_is(&tree_cartan(&tree).squared_law().unwrap(), &g));
    assert_eq!(divides(&tree, &salem_sextic(abc), &[1]), Some(true));
    check(&BranchTree::from_cubic(&g, 9).unwrap());

    // Every smaller tree has a color class of at most seven nodes. The
    // eight-plus-eight witness itself escapes this exact search. At the
    // same trace a seven-plus-nine witness must be found, not excluded.
    let lists = shape_lists();
    assert_eq!(fewest::<3>(&lists, &g), None);
    assert_eq!(fewest::<3>(&lists, &salem_law(-3, -5, -3)), Some(16));
}

/// Every open case of the census, by [`SHARED`] and [`ROOM`], has a center
/// carrying one or two types of branch of at most twelve nodes: its tree in
/// [`BRANCH_TREES`], certified by the branch recursion and by the crate's
/// Coxeter polynomial. Against [`DEEPER`], five trees are smaller than the
/// seven-hub search's fewest, and each has both color classes above seven
/// nodes, outside that search.
#[test]
fn branches_reach_every_open_sextic_through_trace_twelve() {
    let (mut largest, mut fewer) = ((0, [0; 3]), Vec::new());
    for (&abc, &row) in SHARED.iter().chain(&ROOM).zip(&BRANCH_TREES) {
        let [a, b, c] = abc;
        let tree = pinned_tree(row);
        let nodes = tree.len();
        assert!(carried(&tree, &salem_law(a, b, c)), "{abc:?}");
        assert_eq!(
            divides(&tree, &salem_sextic(abc), &[1]),
            Some(true),
            "{abc:?}"
        );
        largest = largest.max((nodes, abc));
        let seven = DEEPER.iter().find(|row| row.0 == abc).map(|row| row.1.0);
        if seven.is_some_and(|seven| nodes < seven) {
            // Each node after the center joins its parent first.
            let mut even = vec![true; nodes];
            for node in 1..nodes {
                even[node] = !even[tree[node][0]];
            }
            let center_class = even.iter().filter(|&&e| e).count();
            assert!(center_class.min(nodes - center_class) > 7, "{abc:?}");
            fewer.push(abc);
        }
    }
    assert_eq!(largest, (116, [-12, -41, -57]));
    assert_eq!(
        fewer,
        [
            [-8, -23, -34],
            [-8, 10, -17],
            [-6, -6, -15],
            [-6, -4, -13],
            [-5, -17, -25]
        ]
    );
}

/// The branch search over branches of at most twelve nodes finds a tree for
/// every case of [`BRANCH_TREES`], none larger than the pinned one; it
/// returns only trees that `carries` certifies.
#[test]
fn the_branch_search_reaches_every_open_sextic() {
    for (&abc, &row) in SHARED.iter().chain(&ROOM).zip(&BRANCH_TREES) {
        let [a, b, c] = abc;
        let found = BranchTree::from_cubic(&salem_law(a, b, c), 12)
            .unwrap_or_else(|e| panic!("{abc:?}: {e:?}"));
        assert!(found.node_count() <= pinned_tree(row).len(), "{abc:?}");
    }
}

#[test]
#[ignore = "certifies a tree for each of 5886 sextic Salem numbers, about a second in release"]
fn the_sextic_salem_numbers_through_trace_twelve() {
    let census = sextic_census(12);
    assert_eq!(
        tally(&census, 12),
        [
            [0, 0, 0, 0, 0, 0],
            [3, 0, 1, 0, 0, 0],
            [13, 0, 1, 0, 1, 0],
            [31, 0, 3, 1, 4, 0],
            [69, 0, 5, 2, 3, 0],
            [125, 0, 5, 3, 6, 0],
            [204, 0, 5, 6, 6, 0],
            [302, 0, 13, 4, 5, 0],
            [417, 0, 12, 8, 8, 0],
            [554, 0, 16, 13, 9, 0],
            [713, 1, 21, 15, 8, 0],
            [888, 0, 24, 20, 11, 0],
            [1088, 0, 30, 25, 10, 0],
            [1305, 1, 36, 33, 9, 0]
        ]
    );
    assert_eq!(open_cases(&census), [SHARED.to_vec(), ROOM.to_vec()]);
    let multiples: Vec<_> = census
        .iter()
        .filter_map(|(abc, route, nodes)| match route {
            Route::Multiple(r, levels, tree) => Some((
                *abc,
                *r,
                *levels,
                tree.center_degree(),
                tree.groups().to_vec(),
                *nodes,
            )),
            _ => None,
        })
        .collect();
    assert_eq!(
        multiples,
        [
            (
                [-12, -20, -15],
                6,
                [2, 3, 8],
                11,
                vec![(2, 6), (3, 15), (8, 23)],
                Some(63)
            ),
            (
                [-9, -17, -15],
                6,
                [2, 3, 8],
                8,
                vec![(2, 2), (3, 15), (8, 15)],
                Some(48)
            )
        ]
    );
}

#[test]
#[ignore = "exhaustive seven-hub search for 79 sextics; run in release"]
fn seven_hubs_reach_these_open_sextics_through_trace_eight() {
    let lists = shape_lists();
    let mut open = 0;
    for (abc, route, _) in sextic_census(8) {
        if let Route::Open { .. } = route {
            open += 1;
            let [a, b, c] = abc;
            let witness = DEEPER.iter().find(|row| row.0 == abc).map(|row| row.1.0);
            assert_eq!(fewest::<3>(&lists, &salem_law(a, b, c)), witness, "{abc:?}");
        }
    }
    assert_eq!(open, 79);
}
