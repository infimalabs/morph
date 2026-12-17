//! Determinant of a bicolored Coxeter product, independent of the delay formula.
use super::{Poly, mul};
use crate::exact::{Q, int};
use morph::experimental::star::StarLadder;

#[derive(Clone, Copy, Debug)]
struct End {
    nodes: usize,
    mark: usize, // zero based
    double: bool,
}

impl End {
    fn path(nodes: usize, mark: usize) -> Self {
        Self {
            nodes,
            mark,
            double: false,
        }
    }

    // End minus deleted end = x^s L; the reciprocal mate is −L*.
    fn law(self) -> (usize, Poly) {
        let a = self.mark;
        let b = self.nodes - 1 - a;
        if self.double {
            (1, vec![-1, 1])
        } else if a == 0 || b == 0 {
            (self.nodes, vec![1])
        } else if (a, b) == (1, 1) {
            (1, vec![-1, 0, 1])
        } else {
            let ladder = StarLadder::new(a as u32, b as u32).unwrap();
            (1, ladder.limit_law().into_iter().map(i128::from).collect())
        }
    }
}

type Tree = Vec<Vec<(usize, i128)>>;

fn join(tree: &mut Tree, a: usize, b: usize, weight: i128) {
    tree[a].push((b, weight));
    tree[b].push((a, weight)); // product of opposite Cartan entries
}

fn end_nodes(tree: &mut Tree, end: End) -> usize {
    let first = tree.len();
    tree.resize_with(first + end.nodes, Vec::new);
    for j in 1..end.nodes {
        join(
            tree,
            first + j - 1,
            first + j,
            if end.double { 2 } else { 1 },
        );
    }
    first + end.mark
}

// In the block determinant of xI−w a tree edge is either absent or a
// transposition of weight −wx. Return the determinants with/without the root.
fn determinant(tree: &Tree, root: usize, parent: usize) -> (Poly, Poly) {
    let (mut full, mut deleted) = (vec![1, 1], vec![1]);
    for &(next, weight) in &tree[root] {
        if next == parent {
            continue;
        }
        let (child, child_deleted) = determinant(tree, next, root);
        full = mul(&full, &child);
        for (c, used) in full[1..].iter_mut().zip(mul(&deleted, &child_deleted)) {
            *c -= weight * used;
        }
        deleted = mul(&deleted, &child);
    }
    (full, deleted)
}

fn rung(left: End, sites: usize, right: Option<End>) -> Poly {
    let mut tree = Vec::new();
    let mut tip = end_nodes(&mut tree, left);
    for _ in 0..sites {
        let next = tree.len();
        tree.push(Vec::new());
        join(&mut tree, tip, next, 1);
        tip = next;
    }
    if let Some(right) = right {
        let mark = end_nodes(&mut tree, right);
        join(&mut tree, tip, mark, 1);
    }
    determinant(&tree, 0, usize::MAX).0
}

fn delay(law: &[i128], shift: usize) -> Poly {
    let mut blend = vec![0; law.len() + shift];
    for (j, &c) in law.iter().enumerate() {
        blend[j + shift] += c;
        blend[law.len() - 1 - j] -= c;
    }
    blend
}

#[test]
fn decorated_paths_agree_with_the_bicolored_determinant() {
    let named: &[(usize, usize, &[i128])] = &[
        (2, 3, &[-1, -1, 0, 1]),
        (2, 4, &[-1, -1, -1, 0, 1]),
        (3, 3, &[-1, -2, -1, 0, 1]),
        (2, 5, &[-1, -1, -1, -1, 0, 1]),
        (3, 4, &[-1, -2, -2, -1, 0, 1]),
    ];
    for &(p, q, law) in named {
        let end = End::path(p + q - 1, p - 1);
        assert_eq!(end.law(), (1, law.to_vec()));
        for k in 1..=20 {
            assert_eq!(mul(&[-1, 1], &rung(end, k - 1, None)), delay(law, k + 1));
        }
    }

    let ends: Vec<_> = (1..=6)
        .flat_map(|m| (0..m).map(move |i| End::path(m, i)))
        .chain((0..2).map(|mark| End {
            double: true,
            ..End::path(2, mark)
        }))
        .collect();
    for (i, &left) in ends.iter().enumerate() {
        let (s, l) = left.law();
        for &right in &ends[i..] {
            let (t, r) = right.law();
            let fixed = mul(&l, &r);
            for k in 0..=20 {
                assert_eq!(
                    mul(&[-1, 1], &rung(left, k, Some(right))),
                    delay(&fixed, k + 1 + s + t),
                    "{left:?}, {right:?}, k={k}"
                );
            }
        }
    }
}

#[test]
fn two_free_arm_lengths_enter_separately() {
    for b in [1, 2, 5, 8] {
        let end = End::path(b + 2, 1);
        for r in 1..=20 {
            let mut expected = vec![0; r + b + 5];
            expected[..3].copy_from_slice(&[1, -1, -1]);
            expected[r + 2] += 1;
            expected[b + 2] += 1;
            expected[r + b + 2..].copy_from_slice(&[-1, -1, 1]);
            assert_eq!(mul(&[1, -2, 1], &rung(end, r, None)), expected);
        }
    }
}

fn weighted_lap(weights: [Q; 3], mark: usize, n: usize) -> Vec<Q> {
    let color = |j| if j < 4 { j % 2 } else { (mark + j - 3) % 2 };
    let mut neighbors = vec![Vec::new(); n];
    let mut edge = |a: usize, b: usize, weight| {
        if weight != int(0) {
            let (black, white) = if color(a) == 0 { (a, b) } else { (b, a) };
            neighbors[black].push((white, weight));
            neighbors[white].push((black, int(1)));
        }
    };
    for (a, weight) in weights.into_iter().enumerate() {
        edge(a, a + 1, weight);
    }
    let mut tip = mark;
    for j in 4..n {
        edge(tip, j, int(1));
        tip = j;
    }

    let mut columns = vec![vec![0; n]; n];
    let mut v = vec![int(0); n];
    for (column, entries) in columns.iter_mut().enumerate() {
        v.fill(int(0));
        v[column] = int(1);
        for side in 0..2 {
            for (i, row) in neighbors.iter().enumerate() {
                if color(i) == side {
                    v[i] = row
                        .iter()
                        .fold(int(0) - v[i], |next, &(j, w)| next + w * v[j]);
                }
            }
        }
        // Fractional coefficients act in the first color only, so 2C is integral.
        for (entry, &value) in entries.iter_mut().zip(&v) {
            let (num, den) = (int(2) * value).parts();
            assert_eq!(den, 1);
            *entry = num;
        }
    }
    // Transposing preserves the characteristic polynomial. Undo the scaling.
    super::characteristic(&columns)
        .into_iter()
        .enumerate()
        .map(|(j, c)| Q::new(c, 1 << (n - j)))
        .collect()
}

#[test]
fn either_mark_closes_the_correct_seed_law() {
    let half = Q::new(1, 2);
    let three_halves = Q::new(3, 2);
    let examples = [
        (
            [half, three_halves, three_halves],
            [
                [int(-1), Q::new(-7, 4), Q::new(-1, 2)],
                [int(-2), Q::new(-11, 4), Q::new(-1, 2)],
            ],
        ),
        (
            [half, three_halves, int(0)],
            [
                [int(-1), int(-1), int(1)],
                [Q::new(-1, 2), Q::new(-1, 2), int(1)],
            ],
        ),
        (
            [three_halves, half, int(0)],
            [[int(-1), int(-1), int(1)], [half, half, int(1)]],
        ),
    ];
    for n in 4..=8 {
        let rungs = examples.map(|(weights, laws)| {
            std::array::from_fn::<_, 2, _>(|side| {
                let [d, minus_q, p] = laws[side];
                let mut expected = vec![int(0); n + 2];
                for (j, c) in [d, minus_q, p, int(1)].into_iter().enumerate() {
                    expected[n - 2 + j] = expected[n - 2 + j] + c;
                    expected[3 - j] = expected[3 - j] - c;
                }
                let actual = weighted_lap(weights, side + 1, n);
                let mut closed = vec![int(0); n + 2];
                for (i, &c) in actual.iter().enumerate() {
                    closed[i] = closed[i] - c;
                    closed[i + 1] = closed[i + 1] + c;
                }
                assert_eq!(
                    closed,
                    expected,
                    "rank {n}, mark {}, weights {weights:?}",
                    side + 2
                );
                actual
            })
        });
        assert_eq!(rungs[1][0], rungs[2][0]);
        assert_eq!(rungs[1][1] == rungs[2][1], n == 4);
    }
}
