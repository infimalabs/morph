fn quadratic_plane(
    k: usize,
    r: usize,
    rows: &[&[(usize, usize)]],
) -> (Cartan, Vec<bool>, [Vec<i64>; 2]) {
    let gcd = |mut a: i128, mut b: i128| {
        while b != 0 {
            (a, b) = (b, a % b);
        }
        a.abs()
    };
    let ratio = |n: i128, d: i128| (n / gcd(n, d), d / gcd(n, d));
    // `1 − Σ c/x_j` over a row of children, the closure of Dong and Zhang
    // in the coordinate x = √k·q, where a leaf has x = k.
    let rest = |row: &[(usize, usize)], x: &[(i128, i128)]| {
        row.iter().fold((1, 1), |(n, d), &(j, c)| {
            let (xn, xd) = x[j];
            ratio(n * xn - c as i128 * xd * d, d * xn)
        })
    };
    let mut x = vec![(k as i128, 1)];
    for row in &rows[..rows.len() - 1] {
        let (n, d) = rest(row, &x);
        assert!(n > 0, "{k} {r}");
        x.push(ratio(k as i128 * n, d));
    }
    assert_eq!(rest(rows[rows.len() - 1], &x).0, 0, "{k} {r}");
    let mut nodes = vec![(rows.len(), 0)];
    let mut next = 0;
    while next < nodes.len() {
        let (kind, _) = nodes[next];
        if kind > 0 {
            for &(j, count) in rows[kind - 1] {
                nodes.extend(core::iter::repeat_n((j, next), count));
            }
        }
        next += 1;
    }
    let n = nodes.len();
    // A child's Perron weight divided by its parent's is √k/x.
    // Carry odd depths without the factor √k.
    let (mut odd, mut weight) = (vec![false; n], vec![(1, 1); n]);
    for (v, &(kind, parent)) in nodes.iter().enumerate().skip(1) {
        odd[v] = !odd[parent];
        let ((xn, xd), (wn, wd)) = (x[kind], weight[parent]);
        let lift = if odd[v] { 1 } else { k as i128 };
        weight[v] = ratio(wn * xd * lift, wd * xn);
    }
    let lcm = weight.iter().fold(1, |l, &(_, d)| l / gcd(l, d) * d);
    let whole: Vec<i64> = weight
        .iter()
        .map(|&(w, d)| i64::try_from(w * (lcm / d)).unwrap())
        .collect();
    assert!(whole.iter().all(|&w| w > 0), "{k} {r}");
    let tree = tree_from_parents(nodes.iter().map(|&(_, parent)| parent));
    let degree = tree
        .rows()
        .iter()
        .map(|row| row.iter().filter(|&&a| a < 0).count());
    assert_eq!(degree.max(), Some(r), "{k} {r}");
    let class = |side| -> Vec<i64> {
        let weight = |v: usize| if odd[v] == side { whole[v] } else { 0 };
        (0..n).map(weight).collect()
    };
    let sides = [class(false), class(true)];
    (tree, odd, sides)
}

fn assert_quadratic_plane(k: usize, r: usize, rows: &[&[(usize, usize)]]) {
    let (tree, odd, [even, odd_weights]) = quadratic_plane(k, r, rows);
    let n = odd.len();
    let t = k as i128 - 2;
    let half = |w: &[i64], side| {
        let mut w = w.to_vec();
        for v in (0..n).filter(|&v| odd[v] == side) {
            tree.reflect(&mut w, v).unwrap();
        }
        w
    };
    let plane = |a, b| -> Vec<i64> {
        even.iter()
            .zip(&odd_weights)
            .map(|(&e, &o)| a * e + b * o)
            .collect()
    };
    // Each even neighbor sum is the weight and each odd one k
    // times it: exactly these four reflections of the plane. The
    // positive vector even + √k·odd is then the Perron vector
    // with value √k, and the bipartite Coxeter element, odd
    // class first, acts on the plane by trace k − 2 = t and
    // determinant one.
    assert_eq!(half(&even, false), plane(-1, 0), "{k} {r}");
    assert_eq!(half(&odd_weights, false), plane(1, 1), "{k} {r}");
    assert_eq!(half(&even, true), plane(1, k as i64), "{k} {r}");
    assert_eq!(half(&odd_weights, true), plane(0, -1), "{k} {r}");
    if n <= 30 {
        let law = tree.coxeter_law().unwrap();
        let mut law: Vec<i128> = law.into_iter().map(i128::from).collect();
        // Reduce by x² = t·x − 1; nothing may remain.
        for i in (2..law.len()).rev() {
            let top = core::mem::take(&mut law[i]);
            law[i - 1] += t * top;
            law[i - 2] -= top;
        }
        assert_eq!(law[..2], [0, 0], "{k} {r}");
    }
}

#[test]
fn quadratic_stretches_take_every_degree_the_bounds_allow() {
    // Trees the depth-two family below cannot give, as branch kinds: kind
    // 0 is a leaf, row `i` lists the children of kind `i + 1` as (kind,
    // count), and the last row is the hub's.
    type Kinds = &'static [&'static [(usize, usize)]];
    let deep: [(usize, usize, Kinds); 6] = [
        (6, 3, &[&[(0, 2)], &[(1, 2)], &[(2, 3)]]),
        (
            7,
            3,
            &[
                &[(0, 1)],
                &[(1, 2)],
                &[(1, 1), (2, 1)],
                &[(0, 2)],
                &[(4, 2)],
                &[(5, 2)],
                &[(6, 2)],
                &[(7, 2)],
                &[(3, 1), (8, 2)],
            ],
        ),
        (
            8,
            4,
            &[
                &[(0, 2)],
                &[(1, 2)],
                &[(0, 3)],
                &[(3, 3)],
                &[(2, 2), (4, 2)],
            ],
        ),
        (
            9,
            4,
            &[
                &[(0, 2)],
                &[(0, 3)],
                &[(2, 3)],
                &[(2, 1), (3, 2)],
                &[(1, 1), (4, 3)],
            ],
        ),
        (
            10,
            4,
            &[
                &[(0, 2)],
                &[(0, 1), (1, 2)],
                &[(2, 3)],
                &[(0, 3)],
                &[(4, 3)],
                &[(5, 3)],
                &[(6, 3)],
                &[(3, 1), (7, 3)],
            ],
        ),
        (
            10,
            5,
            &[&[(0, 1)], &[(0, 4)], &[(1, 2), (2, 2)], &[(0, 1), (3, 4)]],
        ),
    ];
    assert!(deep.iter().all(|&(k, r, _)| 2 * r <= k));
    for k in 5..=10 {
        for r in k / 4 + 2..=k {
            // From 2r > k a hub of degree r whose neighbors each carry
            // k − r leaves will do, with Perron vector r, √k and 1.
            let (leaves, spokes) = ([(0, k - r)], [(1, r)]);
            let shallow = [&leaves[..], &spokes[..]];
            let rows = if 2 * r > k {
                &shallow[..]
            } else {
                deep.iter()
                    .find(|deep| (deep.0, deep.1) == (k, r))
                    .unwrap()
                    .2
            };
            assert_quadratic_plane(k, r, rows);
        }
    }
}
/// How many adjacency eigenvalues of a tree exceed 2. Q has real roots,
/// so Descartes' rule on Q shifted by 4 counts them exactly.
fn above_two(adjacency: &[Vec<usize>]) -> usize {
    let law = tree_cartan(adjacency).squared_law().unwrap();
    let mut shifted = vec![0_i128; law.len()];
    for (i, &c) in law.iter().enumerate() {
        let mut binomial = 1_i128;
        for (j, slot) in shifted.iter_mut().enumerate().take(i + 1) {
            *slot += c * binomial * 4_i128.pow((i - j) as u32);
            binomial = binomial * (i - j) as i128 / (j as i128 + 1);
        }
    }
    let signs: Vec<bool> = shifted
        .iter()
        .filter(|&&c| c != 0)
        .map(|&c| c > 0)
        .collect();
    signs.windows(2).filter(|w| w[0] != w[1]).count()
}

/// A tree's Coxeter polynomial from Q. Two-coloring gives
/// C(x²) = xⁿ·χ(x + 1/x), so with h = ⌊n/2⌋
/// C(x) = (x + 1)^(n − 2h)·Σ qₖ·(x + 1)^(2k)·x^(h − k).
fn matching_law(adjacency: &[Vec<usize>]) -> Vec<i128> {
    let q = tree_cartan(adjacency).squared_law().unwrap();
    let (n, half) = (adjacency.len(), q.len() - 1);
    let grow = |p: &[i128]| -> Vec<i128> {
        let mut next = vec![0; p.len() + 1];
        for (i, &t) in p.iter().enumerate() {
            next[i] += t;
            next[i + 1] += t;
        }
        next
    };
    let mut power = if n % 2 == 1 { vec![1, 1] } else { vec![1] };
    let mut law = vec![0; n + 1];
    for (k, &c) in q.iter().enumerate() {
        for (i, &t) in power.iter().enumerate() {
            law[i + half - k] += c * t;
        }
        power = grow(&grow(&power));
    }
    law
}

fn tree_cartan(adjacency: &[Vec<usize>]) -> Cartan {
    let n = adjacency.len();
    let mut form = vec![vec![0; n]; n];
    for (v, row) in adjacency.iter().enumerate() {
        form[v][v] = 2;
        for &u in row {
            form[v][u] = -1;
        }
    }
    Cartan::new(form).unwrap()
}

/// The cyclotomic polynomials of degree at most `rank`, ascending. An
/// order n has φ(n)² ≥ n/2, so orders through 2·rank² cover them.
fn cyclotomics(rank: usize) -> Vec<(usize, Vec<i128>)> {
    let limit = 2 * rank * rank;
    let mut phi: Vec<usize> = (0..=limit).collect();
    for prime in 2..=limit {
        if phi[prime] == prime {
            for n in (prime..=limit).step_by(prime) {
                phi[n] -= phi[n] / prime;
            }
        }
    }
    let mut built: Vec<(usize, Vec<i128>)> = Vec::new();
    for order in (1..=limit).filter(|&n| phi[n] <= rank) {
        // xⁿ − 1 with the polynomial of every smaller divisor divided out.
        let mut factor = vec![0_i128; order + 1];
        (factor[0], factor[order]) = (-1, 1);
        for (_, smaller) in built.iter().filter(|(d, _)| order % d == 0) {
            factor = crate::polynomial::exact_quotient(&factor, smaller)
                .unwrap()
                .unwrap();
        }
        built.push((order, factor));
    }
    built
}

/// A law with every cyclotomic factor divided out. What is left is the
/// product of its factors that have a root off the unit circle
/// (Kronecker).
fn divide_turns(
    mut rest: Vec<i128>,
    cyclotomics: &[(usize, Vec<i128>)],
    mut report: impl FnMut(usize, usize),
) -> Vec<i128> {
    for (order, factor) in cyclotomics {
        let mut count = 0;
        while let Some(quotient) = crate::polynomial::exact_quotient(&rest, factor).unwrap() {
            rest = quotient;
            count += 1;
        }
        if count > 0 {
            report(*order, count);
        }
    }
    rest
}

fn residual_of(law: Vec<i128>, cyclotomics: &[(usize, Vec<i128>)]) -> Vec<i64> {
    divide_turns(law, cyclotomics, |_, _| {})
        .into_iter()
        .map(|c| i64::try_from(c).unwrap())
        .collect()
}

fn at(q: &[i64], x: i64) -> i64 {
    q.iter().rev().fold(0, |s, &c| s * x + c)
}

/// q(x + m), by repeated synthetic division. If every coefficient is
/// positive, q has no root from m up.
fn moved(q: &[i64], m: i64) -> Vec<i64> {
    let mut q = q.to_vec();
    for start in 0..q.len() - 1 {
        for i in (start..q.len() - 1).rev() {
            q[i] += m * q[i + 1];
        }
    }
    q
}

/// The monic reversal p̃ of a monic p of degree d and constant (−1)^d:
/// its roots are the inverses of p's.
fn reversal(p: &[i64]) -> Vec<i64> {
    let sign = if p.len().is_multiple_of(2) { -1 } else { 1 };
    p.iter().rev().map(|&c| sign * c).collect()
}

/// A monic law s of degree 2d, d from three to five, as p·p̃ with p
/// monic of constant (−1)^d, or `None` when no integer p exists. With
/// every root positive both traces are positive and sum to −s[2d − 1],
/// so p's second coefficient a runs from that sum up to zero, the next
/// coefficients of s fix the rest, and multiplying back decides. The
/// first hit has the larger trace when the traces differ.
fn split(s: &[i64]) -> Option<Vec<i64>> {
    let top = *s.get(s.len().wrapping_sub(2))?;
    (top..=0).find_map(|a| {
        let fits = |p: &Vec<i64>| multiply(p, &reversal(p)) == s;
        match s.len() {
            // x³ + a·x² + b·x − 1: x⁵ gives b, and x⁴ is b − a − a·b.
            7 => {
                let b = a - top;
                (b - a - a * b == s[4]).then(|| vec![-1, b, a, 1])
            }
            // x⁴ + a·x³ + b·x² + c·x + 1: x⁷ gives c, and x⁶ is 2b + a·c.
            9 => {
                let c = top - a;
                ((s[6] - a * c) % 2 == 0).then(|| vec![1, c, (s[6] - a * c) / 2, a, 1])
            }
            // x⁵ + a·x⁴ + b·x³ + c·x² + e·x − 1: x⁹ gives e, x⁸ is
            // b − c − a·e, and x⁷ is c − b − a·c − b·e.
            11 => {
                let e = a - top;
                let gap = s[8] + a * e;
                let from = |c: i64| vec![-1, e, c, c + gap, a, 1];
                if a + e != 0 {
                    let scaled = -gap - e * gap - s[7];
                    (scaled % (a + e) == 0).then(|| from(scaled / (a + e)))
                } else {
                    // Equal traces T leave c free. It is minus the third
                    // symmetric function of five positive roots, at most
                    // 10·(T/5)³ (Maclaurin).
                    (-2 * (-a).pow(3) / 25 - 1..=0).map(from).find(fits)
                }
            }
            _ => None,
        }
        .filter(fits)
    })
}

/// Whether a monic p of degree at most five, with positive roots and
/// constant ±1, is irreducible. A factor has positive roots of product
/// one, so one of degree one is x − 1 and one of degree two is
/// x² − t·x + 1, and a reducible p has one or the other.
fn irreducible(p: &[i64]) -> bool {
    let wide: Vec<i128> = p.iter().map(|&c| c.into()).collect();
    p.iter().sum::<i64>() != 0
        && (3..=-p[p.len() - 2]).all(|t| {
            crate::polynomial::exact_quotient(&wide, &[1, -i128::from(t), 1])
                .unwrap()
                .is_none()
        })
}

/// The tree with one hub of each given degree, one node joining each
/// listed set of hubs, and leaves filling every hub to its degree.
fn hub_tree(degrees: &[usize], joins: &[&[usize]]) -> Vec<Vec<usize>> {
    let mut tree = vec![Vec::new(); degrees.len()];
    for hubs in joins {
        for &hub in *hubs {
            let joint = tree.len();
            tree[hub].push(joint);
        }
        tree.push(hubs.to_vec());
    }
    for (hub, &degree) in degrees.iter().enumerate() {
        while tree[hub].len() < degree {
            let leaf = tree.len();
            tree[hub].push(leaf);
            tree.push(vec![hub]);
        }
    }
    tree
}

/// Every tree made by hanging one of `pieces`, six-node trees, by one
/// edge from one of `cores`, kept when it gains an eigenvalue above 2.
fn hung(cores: &[Vec<Vec<usize>>], pieces: &[Vec<Vec<usize>>]) -> Vec<Vec<Vec<usize>>> {
    let n = cores[0].len();
    let mut seen = std::collections::BTreeMap::new();
    for core in cores {
        for at in 0..n {
            for piece in pieces {
                for root in 0..6 {
                    let mut tree = core.clone();
                    tree.extend(piece.iter().map(|row| row.iter().map(|&u| u + n).collect()));
                    tree[at].push(n + root);
                    tree[n + root].push(at);
                    seen.entry(canonical(&tree)).or_insert(tree);
                }
            }
        }
    }
    seen.into_values()
        .filter(|tree| above_two(tree) == n / 6 + 1)
        .collect()
}

/// The trees that attain the bound of n/6 adjacency eigenvalues above 2,
/// on 6, 12, … 6·pairs nodes. Removing a node lowers that count by at
/// most one (interlacing) and no tree on five nodes or fewer has any, so
/// removing a deepest node whose branch has six nodes or more gives the
/// bound by induction. Where it is attained that branch has exactly six
/// nodes and the rest attains it too. The branch has one such eigenvalue
/// itself: removing the node it hangs from leaves it and 6k − 7 other
/// nodes, which hold at most k − 2. So hanging each six-node tree that
/// has one from every smaller such tree reaches them all.
fn most_above_two(pairs: usize) -> Vec<Vec<Vec<Vec<usize>>>> {
    let six = trees_up_to(6, usize::MAX).pop().unwrap();
    let one: Vec<_> = six
        .into_iter()
        .filter(|tree| above_two(tree) == 1)
        .collect();
    let mut levels = vec![one.clone()];
    while levels.len() < pairs {
        levels.push(hung(levels.last().unwrap(), &one));
    }
    levels
}

#[test]
fn a_cubic_stretch_first_appears_on_one_eighteen_node_tree() {
    // A cubic stretch is a unit with three positive conjugates: three
    // expanding directions, so three adjacency eigenvalues above 2. A
    // tree on n nodes has at most n/6, so 18 nodes are the fewest, and
    // there every candidate is three six-node trees in a chain.
    let levels = most_above_two(3);
    let (one, heavy) = (&levels[0], &levels[2]);
    assert_eq!([one.len(), heavy.len()], [2, 131]);
    let mut cubic = Vec::new();
    for tree in heavy {
        // The matchings give the crate's law.
        let law = tree_cartan(tree).coxeter_law().unwrap();
        assert!(law.iter().map(|&c| i128::from(c)).eq(matching_law(tree)));
        let reading = crate::experimental::unit_law::read(&law).unwrap();
        // A cubic stretch takes all six roots off the circle into p·p̃,
        // and a factor with no root off the circle is cyclotomic
        // (Kronecker), so the residual is then exactly p·p̃.
        let residual: Vec<i64> = reading
            .residual_factor
            .iter()
            .map(|&c| i64::try_from(c).unwrap())
            .collect();
        if let Some(p) = split(&residual) {
            cubic.push((tree, reading.turns, residual, p));
        }
    }
    // One tree: hubs of degree 5, 6 and 6 in a row, the middle hub
    // sharing one neighbor with each end hub, 13 leaves.
    assert_eq!(cubic.len(), 1);
    let (tree, turns, residual, p) = &cubic[0];
    assert_eq!(*turns, [(2, 12)]);
    assert_eq!(*p, [-1, 5, -6, 1]);
    assert_eq!(
        canonical(tree),
        canonical(&hub_tree(&[5, 6, 6], &[&[0, 1], &[1, 2]]))
    );

    // Hubs in a row with degrees d₁, d₂, d₃, one shared neighbor between
    // consecutive hubs and leaves elsewhere. On the hub class A² is
    // diag(d) plus the path's adjacency, so the nonzero μ² are the roots
    // of f(y) = (y − d₁)(y − d₂)(y − d₃) − (y − d₁) − (y − d₃), and
    // y = x + 1/x + 2 turns f into the sextic x³f(y).
    let powers: Vec<Vec<i64>> = (0..4)
        .map(|k| (0..2 * k).fold(vec![1], |term, _| multiply(&term, &[1, 1])))
        .collect();
    let sextic = |[d1, d2, d3]: [i64; 3]| -> Vec<i64> {
        let f = [
            d1 + d3 - d1 * d2 * d3,
            d1 * d2 + d1 * d3 + d2 * d3 - 2,
            -(d1 + d2 + d3),
            1,
        ];
        let mut s = vec![0; 7];
        for (k, &c) in f.iter().enumerate() {
            for (i, &t) in powers[k].iter().enumerate() {
                s[i + 3 - k] += c * t;
            }
        }
        s
    };
    assert_eq!(sextic([5, 6, 6]), *residual);
    let mut rows = Vec::new();
    for d1 in 1..=60 {
        for d2 in 2..=60 {
            for d3 in d1..=60 {
                if let Some(p) = split(&sextic([d1, d2, d3])) {
                    rows.push(([d1, d2, d3], p));
                }
            }
        }
    }
    assert_eq!(
        rows,
        [
            ([5, 6, 6], vec![-1, 5, -6, 1]),
            ([5, 6, 9], vec![-1, 6, -8, 1]),
            ([5, 10, 6], vec![-1, 6, -9, 1]),
        ]
    );
    // p̃'s roots are positive, so each lies below its trace b = p[1]; then
    // p(b) < 0 puts a root of p above them all: the stretch is p's.
    for (_, p) in &rows {
        assert!(at(p, p[1]) < 0);
    }
    // p(x²) splits through the heptagon's long-diagonal ratio
    // σ = 1 + 2cos(2π/7), a root of x³ − 2x² − x + 1: the stretch is σ².
    assert_eq!(
        multiply(&[1, -1, -2, 1], &[-1, -1, 2, 1]),
        [-1, 0, 5, 0, -6, 0, 1]
    );
    let sigma = 1.0 + 2.0 * (2.0 * core::f64::consts::PI / 7.0).cos();
    assert!((sigma.powi(3) - 2.0 * sigma.powi(2) - sigma + 1.0).abs() < 1e-12);
    assert!((sigma - 2.246_979_603_717).abs() < 1e-12);
    let stretch = sigma * sigma;
    assert!((stretch.powi(3) - 6.0 * stretch.powi(2) + 5.0 * stretch - 1.0).abs() < 1e-11);
    assert!((stretch - 5.048_917_339_522).abs() < 1e-11);
}

// Every tree admits a centroid: none of its rooted branches uses
// more than half the vertices. Enumerate unordered multisets of
// such branches, not all labelings. A bicentroid can be read twice.
struct CensusBranch {
    tree: Vec<Vec<usize>>,
    root: usize,
    full: i64,
    cut: i64,
}
// Matchings at adjacency pitch 5, with and without the root.
fn at_five(tree: &[Vec<usize>], v: usize, parent: usize) -> (i64, i64) {
    let (mut full, mut cut) = (5, 1);
    for &u in tree[v].iter().filter(|&&u| u != parent) {
        let (a, b) = at_five(tree, u, v);
        (full, cut) = (full * a - cut * b, cut * a);
    }
    (full, cut)
}
fn forests(
    branches: &[CensusBranch],
    start: usize,
    left: usize,
    path: &mut Vec<usize>,
    full: i64,
    cut: i64,
    visit: &mut impl FnMut(&[usize], i64),
) {
    if left == 0 {
        visit(path, full);
        return;
    }
    for (i, b) in branches.iter().enumerate().skip(start) {
        if b.tree.len() > left {
            break;
        }
        path.push(i);
        forests(
            branches,
            i,
            left - b.tree.len(),
            path,
            full * b.full - cut * b.cut,
            cut * b.full,
            visit,
        );
        path.pop();
    }
}

fn rooted_branches() -> Vec<CensusBranch> {
    use std::collections::BTreeSet;

    let mut branches = vec![];
    for trees in trees_up_to(10, usize::MAX) {
        for tree in trees {
            let mut roots = BTreeSet::new();
            for root in 0..tree.len() {
                if roots.insert(nesting(&tree, root, usize::MAX)) {
                    let (full, cut) = at_five(&tree, root, usize::MAX);
                    branches.push(CensusBranch {
                        tree: tree.clone(),
                        root,
                        full,
                        cut,
                    });
                }
            }
        }
    }
    branches
}

#[test]
fn cubic_trees_through_twenty_one_nodes() {
    use crate::polynomial::exact_quotient;
    use std::collections::BTreeMap;

    let branches = rooted_branches();
    for n in 19..=21 {
        let mut hits = BTreeMap::new();
        let mut count = 0;
        let mut visit = |path: &[usize], full: i64| {
            count += 1;
            // The three distinct squared adjacency roots sum to t+s+6.
            // The sum of ALL positive squared adjacency roots is n-1.
            for (t, s) in [(6_i64, 5_i64), (7, 6), (8, 6)] {
                if t + s + 6 > n as i64 - 1 {
                    continue;
                }
                let g25 = (25 - 4) * (25 - s - 1) * (25 - t - 1) - (t - s).pow(2);
                if full % g25 != 0 {
                    continue;
                }
                let mut tree = vec![Vec::new()];
                for &i in path {
                    let b = &branches[i];
                    let at = tree.len();
                    tree.extend(
                        b.tree
                            .iter()
                            .map(|row| row.iter().map(|u| u + at).collect()),
                    );
                    tree[0].push(at + b.root);
                    tree[at + b.root].push(0);
                }
                let law = matching_law(&tree);
                let p = [-1_i64, s, -t, 1];
                let both = multiply(&p, &reversal(&p))
                    .into_iter()
                    .map(i128::from)
                    .collect::<Vec<_>>();
                if exact_quotient(&law, &both).unwrap().is_some() {
                    assert_eq!(above_two(&tree), 3);
                    assert!(
                        tree_cartan(&tree)
                            .coxeter_law()
                            .unwrap()
                            .into_iter()
                            .map(i128::from)
                            .eq(law)
                    );
                    hits.insert(canonical(&tree), (t, s));
                }
            }
        };
        let end = branches.partition_point(|b| b.tree.len() <= n / 2);
        forests(&branches[..end], 0, n - 1, &mut vec![], 5, 1, &mut visit);
        assert_eq!(count, [317_955, 1_081_186, 2_144_505][n - 19]);
        let expected = if n == 21 {
            BTreeMap::from([(
                canonical(&hub_tree(&[5, 6, 9], &[&[0, 1], &[1, 2]])),
                (8, 6),
            )])
        } else {
            BTreeMap::new()
        };
        assert_eq!(hits, expected, "{n} vertices");
    }
}

#[test]
#[ignore = "grows every tree through 18 nodes; run in release"]
fn every_tree_through_eighteen_nodes_has_at_most_a_sixth_above_two() {
    let by_size = trees_up_to(18, usize::MAX);
    let sizes: Vec<_> = by_size.iter().map(Vec::len).collect();
    assert_eq!(sizes[14..], [7741, 19320, 48629, 123867]);
    let built = most_above_two(3);
    for (n, trees) in (1..).zip(&by_size) {
        let mut attained = std::collections::BTreeSet::new();
        for tree in trees {
            let above = above_two(tree);
            assert!(6 * above <= n);
            if 6 * above == n {
                attained.insert(canonical(tree));
            }
        }
        // Where the bound is attained, hanging six-node trees finds the
        // same trees.
        if n % 6 == 0 {
            let hung: std::collections::BTreeSet<_> = built[n / 6 - 1]
                .iter()
                .map(|tree| canonical(tree))
                .collect();
            assert_eq!(attained, hung, "{n} nodes");
        }
    }
}

#[test]
fn a_quartic_stretch_meets_the_six_node_bound_and_a_quintic_misses_it_by_one() {
    // q with its roots doubled, so a half-integer point becomes whole.
    let doubled = |q: &[i64]| -> Vec<i64> {
        let degree = q.len() - 1;
        q.iter()
            .enumerate()
            .map(|(k, &c)| c * (1 << (degree - k)))
            .collect()
    };
    let quartic = [1, -7, 14, -8, 1];
    let quintic = [-1, 10, -30, 29, -10, 1];
    let row = hub_tree(&[5, 6, 7, 5], &[&[0, 1], &[1, 2], &[2, 3]]);
    let fork = hub_tree(&[5, 6, 6, 6], &[&[0, 1, 2], &[1, 3]]);
    let longer = hub_tree(&[5, 7, 5, 7, 6], &[&[0, 1], &[1, 2], &[2, 3], &[3, 4]]);
    // Each witness with its node count, p ascending, and twice a point
    // above every root of p̃ and below the largest root of p.
    for (tree, nodes, p, twice) in [
        (&row, 24, &quartic[..], 8),
        (&fork, 24, &quartic[..], 8),
        (&longer, 31, &quintic[..], 11),
    ] {
        let pairs = p.len() - 1;
        assert_eq!((tree.len(), above_two(tree)), (nodes, pairs));
        // The crate's law is (x + 1)^(n − 2d)·p·p̃, and the matchings
        // give the same law.
        let law = tree_cartan(tree).coxeter_law().unwrap();
        assert!(law.iter().map(|&c| i128::from(c)).eq(matching_law(tree)));
        let mut product = multiply(p, &reversal(p));
        for _ in 0..nodes - 2 * pairs {
            product = multiply(&product, &[1, 1]);
        }
        assert_eq!(law, product);
        assert!(irreducible(p) && reversal(p) != p);
        assert!(at(&doubled(p), twice) < 0);
        assert!(moved(&doubled(&reversal(p)), twice).iter().all(|&c| c > 0));
    }
    // On the page: p(4) = −59 and p̃(x + 4) = x⁴ + 9x³ + 26x² + 24x + 1.
    assert_eq!(at(&quartic, 4), -59);
    assert_eq!(moved(&reversal(&quartic), 4), [1, 24, 26, 9, 1]);
    // The quintic and its reversal have equal traces, the case where the
    // split has to search.
    let half = split(&multiply(&quintic, &reversal(&quintic))).unwrap();
    assert!(half == quintic || half == reversal(&quintic));

    // Every 24-node tree with four eigenvalues above 2. A nonreciprocal
    // quartic stretch takes all eight roots off the circle into p·p̃,
    // so the residual is p·p̃ with p irreducible: only the two above.
    let tight = most_above_two(4).pop().unwrap();
    assert_eq!(tight.len(), 2050);
    let turns = cyclotomics(24);
    let found: std::collections::BTreeSet<_> = tight
        .iter()
        .filter(|tree| {
            split(&residual_of(matching_law(tree), &turns))
                .is_some_and(|p| p.len() == 5 && irreducible(&p) && reversal(&p) != p)
        })
        .map(|tree| canonical(tree))
        .collect();
    assert_eq!(found, [canonical(&row), canonical(&fork)].into());
}

#[test]
#[ignore = "builds 38193 thirty-node trees; run in release"]
fn no_thirty_node_tree_has_a_quintic_stretch() {
    let levels = most_above_two(5);
    let sizes: Vec<_> = levels.iter().map(Vec::len).collect();
    assert_eq!(sizes, [2, 11, 131, 2050, 38193]);
    let keys = |trees: &[Vec<Vec<usize>>]| -> std::collections::BTreeSet<Vec<u8>> {
        trees.iter().map(|tree| canonical(tree)).collect()
    };
    // Every hung piece has an eigenvalue above 2 itself: hanging all six
    // six-node trees reaches the same 24-node trees.
    let six = trees_up_to(6, usize::MAX).pop().unwrap();
    assert_eq!(keys(&hung(&levels[2], &six)), keys(&levels[3]));
    // Check the reader's entire factorization against independent division.
    let turns = cyclotomics(30);
    for tree in &levels[3] {
        let law = tree_cartan(tree).coxeter_law().unwrap();
        let matched = matching_law(tree);
        assert!(
            law.iter()
                .map(|&c| i128::from(c))
                .eq(matched.iter().copied())
        );
        let reading = crate::experimental::unit_law::read(&law).unwrap();
        assert_eq!(
            reading.residual,
            crate::experimental::unit_law::Growth::Other
        );
        let mut orders = reading.turns.into_iter();
        let residual = divide_turns(matched, &turns, |order, count| {
            assert_eq!(orders.next(), Some((order, count)));
        });
        assert_eq!(orders.next(), None);
        assert_eq!(reading.residual_factor, residual);
        // The page's claim: each residual is positive at one, so the
        // reader settles it without a Sturm calculation.
        assert!(residual.iter().sum::<i128>() > 0);
    }
    // A quintic stretch takes all ten roots off the circle into p·p̃
    // with p irreducible. Two residuals split in halves of degree five,
    // one (x² − 3x + 1)(x³ − 7x² + 6x − 1), the other its monic reversal.
    let halves: Vec<_> = levels[4]
        .iter()
        .filter_map(|tree| {
            let p = split(&residual_of(matching_law(tree), &turns))?;
            (p.len() == 6).then(|| (canonical(tree), p))
        })
        .collect();
    let cubic = [-1, 6, -7, 1];
    let half = multiply(&[1, -3, 1], &cubic);
    assert!(!irreducible(&half) && irreducible(&cubic));
    assert!(halves.iter().all(|(_, p)| *p == half));
    let trees: std::collections::BTreeSet<_> = halves.into_iter().map(|(tree, _)| tree).collect();
    assert_eq!(
        trees,
        [
            canonical(&hub_tree(&[6, 6, 6, 6, 5], &[&[0, 1, 2], &[0, 3], &[3, 4]])),
            canonical(&hub_tree(
                &[7, 5, 5, 6, 6],
                &[&[0, 1], &[0, 2], &[0, 3], &[3, 4]]
            )),
        ]
        .into()
    );
    // Their stretch is the cubic's: it is negative at 5, where its
    // reversal and x² − 3x + 1 have no root left.
    assert!(at(&cubic, 5) < 0);
    for below in [reversal(&cubic), vec![1, -3, 1]] {
        assert!(moved(&below, 5).iter().all(|&c| c > 0));
    }
}
