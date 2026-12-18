use std::collections::BTreeMap;

const N: usize = 5;
const MASS: [i64; 3] = [1, 4, 1];

#[derive(Debug, PartialEq, Eq)]
struct Reading {
    total: i64,
    old: [i64; 2],
    root: i64,
}

fn read([a, b, c]: [i64; 3]) -> Reading {
    let [w_a, w_b, w_c] = MASS;
    let ab = a + b;
    let w_ab = w_a + w_b;
    let w = w_ab + w_c;
    let total = ab + c;
    // Direct ceiling contrasts, without reconstructing a child sum.
    let v = -(w_a * b - w_b * a).div_euclid(w_ab);
    let u = -(w_ab * c - w_c * ab).div_euclid(w);
    let root = -(w_a * (b + c) - (w_b + w_c) * a).div_euclid(w);
    // Independent route: recover the old left moments at the transmitted
    // phase and predict at the new root.
    let phase = total.rem_euclid(w);
    let left = (w_ab * phase).div_euclid(w) + u;
    let first = (w_a * left).div_euclid(w_ab) + v;
    assert_eq!(first - (w_a * phase).div_euclid(w), root);
    Reading {
        total,
        old: [v, u],
        root,
    }
}
fn cycle(i: usize, j: usize) -> bool {
    matches!(i.abs_diff(j), 1 | 4)
}

fn support(dense: bool) -> Vec<Reading> {
    (0..N)
        .flat_map(|i| (i + 1..N).map(move |j| (i, j)))
        .enumerate()
        .filter(|&(_, (i, j))| dense || cycle(i, j))
        .flat_map(|(v, (i, j))| {
            let conflict = cycle(i, j);
            [i, j].map(|index| {
                let total = index as i64 + 1;
                let ab = total - if conflict { j as i64 + 1 } else { 1 };
                let a = v as i64 + ab.div_euclid(5);
                read([a, ab - a, total - ab])
            })
        })
        .collect()
}

type Relation = [[bool; N]; N];

fn relations(rows: &[Reading]) -> (Relation, Relation) {
    let (mut common, mut conflict) = ([[false; N]; N], [[false; N]; N]);
    for a in rows {
        for b in rows.iter().filter(|b| a.old == b.old) {
            let (i, j) = ((a.total - 1) as usize, (b.total - 1) as usize);
            common[i][j] = true;
            conflict[i][j] |= a.root != b.root;
        }
    }
    (common, conflict)
}

// In the relabeled cycle, E_i={i,i+1} is an independent pair.
const RECTANGLES: [[usize; 2]; 8] = [
    [0, 0],
    [0, 2],
    [1, 3],
    [2, 0],
    [2, 2],
    [3, 3],
    [4, 4],
    [4, 1],
];

fn dense_label(pair: [usize; 2]) -> usize {
    RECTANGLES
        .iter()
        .position(|start| (0..2).all(|axis| (2 * pair[axis] + N - start[axis]) % N <= 1))
        .expect("cover of all 25 pairs")
}

fn check_decoder(rows: &[Reading], label: impl Fn([usize; 2]) -> usize, alphabet: usize) {
    let mut decoder = BTreeMap::new();
    let mut used = 0;
    let inputs = || rows.iter().flat_map(|a| rows.iter().map(move |b| [a, b]));
    for pair in inputs() {
        let code = label(pair.map(|r| (r.total - 1) as usize));
        used |= 1_u32 << code;
        let reply = pair.map(|r| r.root);
        let entry = decoder.entry((code, pair.map(|r| r.old))).or_insert(reply);
        assert_eq!(
            *entry, reply,
            "one label and side packet cannot have two answers"
        );
    }
    assert_eq!(used.count_ones() as usize, alphabet);
    for pair in inputs() {
        let code = label(pair.map(|r| (r.total - 1) as usize));
        assert_eq!(decoder[&(code, pair.map(|r| r.old))], pair.map(|r| r.root));
    }
}

#[test]
fn batch_coding_same_single_graph_different_pair_alphabets() {
    let sparse = support(false);
    let dense = support(true);
    let (h_sparse, g_sparse) = relations(&sparse);
    let (h_dense, g_dense) = relations(&dense);
    let row = |i| std::array::from_fn(|j| cycle(i, j));
    assert_eq!(g_sparse, std::array::from_fn(row));
    assert_eq!(g_dense, g_sparse);
    assert_eq!(
        h_sparse,
        std::array::from_fn(|i| std::array::from_fn(|j| i == j || cycle(i, j)))
    );
    assert_eq!(h_dense, [[true; N]; N]);

    let [a, b] = [[1, -1, 1], [1, 1, 1]].map(read);
    assert_eq!((a.total, b.total), (1, 3));
    assert_eq!((a.old, a.root), (b.old, b.root));
    assert!(
        [a, b]
            .iter()
            .all(|reading| dense.contains(reading) && !sparse.contains(reading))
    );
    // The 1--5 conflict has no interior total at its side packet, even
    // after adding every neutral pair with a fresh detail.
    let gap = dense.iter().filter(|r| r.old == [3, -4]).map(|r| r.total);
    assert!(gap.eq([1, 5]));

    check_decoder(&sparse, |[i, j]| (i + 2 * j) % N, 5);
    check_decoder(&dense, dense_label, 8);
    check_decoder(&dense, |[i, j]| 3 * (2 * i % N / 2) + (2 * j % N / 2), 9);
    check_decoder(&dense, |[i, j]| N * i + j, 25); // send both phases
}

#[test]
fn batch_coding_interval_support_has_no_interior_hole() {
    let mut fibers = BTreeMap::<_, Vec<_>>::new();
    for a in -2..=2 {
        for b in -2..=2 {
            for c in -2..=2 {
                let leaves = [a, b, c];
                let r = read(leaves);
                fibers.entry(r.old).or_default().push((r.total, leaves));
            }
        }
    }
    for fiber in fibers.values_mut() {
        fiber.sort_unstable();
        for step in fiber.windows(2) {
            assert_eq!(step[1].0 - step[0].0, 1);
            let change = std::array::from_fn(|i| step[1].1[i] - step[0].1[i]);
            assert!([[1, 0, 0], [0, 1, 0], [0, 0, 1]].contains(&change));
        }
    }
}
