//! Three charts of the same incidence: projective frame, punctured affine plane,
//! and the affine orbit of two complex reflections. Scalars are a+bω.
use super::{HEX, Point as E, conj, mul};
use std::collections::BTreeSet;
const O: E = (0, 0);
const I: E = (1, 0);
const W: E = (0, 1);
fn add(a: E, b: E) -> E {
    (a.0 + b.0, a.1 + b.1)
}
fn sub(a: E, b: E) -> E {
    (a.0 - b.0, a.1 - b.1)
}
fn minor(a: [E; 2], b: [E; 2]) -> E {
    sub(mul(a[0], b[1]), mul(a[1], b[0]))
}
fn det([x, y, z]: [E; 3], [a, b, c]: [E; 3], [d, e, f]: [E; 3]) -> E {
    add(
        sub(mul(x, minor([b, c], [e, f])), mul(y, minor([a, c], [d, f]))),
        mul(z, minor([a, b], [d, e])),
    )
}
fn mask(i: usize, j: usize, k: usize) -> u8 {
    (1 << i) | (1 << j) | (1 << k)
}
fn lines() -> [u8; 8] {
    std::array::from_fn(|i| mask(i, (i + 1) % 8, (i + 3) % 8))
}
fn triples(mut includes: impl FnMut(usize, usize, usize) -> bool) -> BTreeSet<u8> {
    let mut out = BTreeSet::new();
    for i in 0..8 {
        for j in i + 1..8 {
            for k in j + 1..8 {
                if includes(i, j, k) {
                    out.insert(mask(i, j, k));
                }
            }
        }
    }
    out
}
// Nonzero F₉ in power order of α, α²=1+2α. Its additive coordinates live in AG(2,3).
fn punctured_plane() -> [[i32; 2]; 8] {
    let mut p = [1, 0];
    std::array::from_fn(|_| {
        let [a, b] = p;
        p = [b, (a + 2 * b) % 3];
        [a, b]
    })
}
#[test]
fn kantor_frame_and_hesse_deletion_agree_on_every_triple() {
    let expected = BTreeSet::from(lines());
    for t in [HEX[1], HEX[5]] {
        let s = sub(t, I);
        let p = [
            [I, O, O],
            [O, I, O],
            [O, O, I],
            [I, I, O],
            [O, I, t],
            [I, I, I],
            [s, t, t],
            [s, O, t],
        ];
        assert_eq!(triples(|a, b, c| det(p[a], p[b], p[c]) == O), expected);
        let line = |[_, y, z]: [E; 3]| [z, y];
        let [a, b, c] = [1, 2, 4].map(|i| line(p[i]));
        let x = [O, I, I]; // 05 meets 12 here, not at a ninth labeled vertex.
        assert_eq!(det(p[0], p[5], x), O);
        let d = line(x);
        let den = mul(minor(a, d), minor(b, c));
        assert_ne!(den, O);
        assert_eq!(mul(minor(a, c), minor(b, d)), mul(t, den));
    }
    let p = punctured_plane();
    assert_eq!(BTreeSet::from(p).len(), 8);
    assert!(!p.contains(&[0, 0]));
    assert_eq!(
        triples(|a, b, c| (0..2).all(|i| (p[a][i] + p[b][i] + p[c][i]) % 3 == 0)),
        expected
    );
}

#[test]
fn kantor_third_turn_and_sixth_turn_have_different_quartets() {
    for (k, j) in [(W, 1), (conj(W), 1), (HEX[1], 3), (HEX[5], 3)] {
        let k2 = mul(k, k);
        let [a, b, c, d] = [I, k, k2, mul(k2, k)].map(|z| [z, I]);
        let den = mul(minor(a, b), minor(c, d));
        assert_ne!(den, O);
        assert_eq!(mul(minor(a, c), minor(b, d)), mul((j, 0), den));
        for rest in [[O, I], [I, O]] {
            let n = mul(minor(a, c), minor(b, rest));
            let den = mul(minor(a, rest), minor(b, c));
            assert_ne!(den, O);
            assert_eq!(add(mul(n, sub(n, den)), mul(den, den)) == O, j == 1);
        }
    }
}
#[test]
fn kantor_levi_graph_is_the_generalized_petersen_graph() {
    let mut adj = [0u16; 16];
    for (l, line) in lines().into_iter().enumerate() {
        for p in 0..8 {
            if line & (1 << p) != 0 {
                adj[p] |= 1 << (8 + l);
                adj[8 + l] |= 1 << p;
            }
        }
    }
    let outer = [0, 8, 1, 9, 4, 12, 5, 13];
    let inner = [15, 3, 14, 2, 11, 7, 10, 6];
    for i in 0..8 {
        let ring = |p: [usize; 8], k: usize| (1 << p[(i + k) % 8]) | (1 << p[(i + 8 - k) % 8]);
        assert_eq!(adj[outer[i]], ring(outer, 1) | (1 << inner[i]));
        assert_eq!(adj[inner[i]], ring(inner, 3) | (1 << outer[i]));
    }
    // Bipartite and simple. No two points share two lines; this cycle attains six.
    for p in 0..8 {
        for q in p + 1..8 {
            assert!((adj[p] & adj[q]).count_ones() <= 1);
        }
    }
    for (p, q) in [(0, 8), (8, 1), (1, 9), (9, 2), (2, 15), (15, 0)] {
        assert_ne!(adj[p] & (1 << q), 0);
    }
}
type V = [E; 2];
type M = [V; 2];
fn apply(m: M, v: V) -> V {
    m.map(|[a, b]| add(mul(a, v[0]), mul(b, v[1])))
}
fn product(a: M, b: M) -> M {
    std::array::from_fn(|i| {
        std::array::from_fn(|j| add(mul(a[i][0], b[0][j]), mul(a[i][1], b[1][j])))
    })
}
fn reduce((a, b): E) -> i32 {
    (a + b).rem_euclid(3)
}
#[test]
fn kantor_reflections_give_binary_tetrahedral_group_and_polygon() {
    let id = [[I, O], [O, I]];
    let a = [[W, I], [O, I]];
    let b = [[I, O], [sub(O, W), W]];
    for r in [a, b] {
        assert_eq!(minor(r[0], r[1]), W);
        assert_eq!(add(r[0][0], r[1][1]), add(I, W));
        assert_eq!(product(product(r, r), r), id);
    }
    let mut group = BTreeSet::from([id]);
    let mut work = vec![id];
    while let Some(g) = work.pop() {
        for r in [a, b] {
            let h = product(r, g);
            if group.insert(h) {
                assert!(group.len() <= 24);
                work.push(h);
            }
        }
    }
    let image: BTreeSet<_> = group.iter().map(|m| m.map(|row| row.map(reduce))).collect();
    assert_eq!((group.len(), image.len()), (24, 24));
    assert!(
        image
            .iter()
            .all(|m| (m[0][0] * m[1][1] - m[1][0] * m[0][1]).rem_euclid(3) == 1)
    );
    let ab = product(a, b);
    assert_eq!(product(product(ab, ab), ab), [[(-1, 0), O], [O, (-1, 0)]]);
    assert_ne!(ab, [[(-1, 0), O], [O, (-1, 0)]]);
    let orbit: BTreeSet<_> = group.iter().map(|&g| apply(g, [I, sub(I, W)])).collect();
    assert_eq!(orbit.len(), 8);
    let points =
        punctured_plane().map(|label| *orbit.iter().find(|p| p.map(reduce) == label).unwrap());
    // Real Gram in the invariant Hermitian metric, scaled by two for integrality.
    let h = [[(3, 0), (-2, -1)], [(-1, 1), (3, 0)]];
    for &p in &points {
        for &q in &points {
            let v = apply(h, q);
            let (x, y) = add(mul(conj(p[0]), v[0]), mul(conj(p[1]), v[1]));
            let opposite = q == p.map(|e| sub(O, e));
            assert_eq!(
                2 * x - y,
                if p == q {
                    12
                } else if opposite {
                    -12
                } else {
                    0
                }
            );
        }
    }
    assert_eq!(
        triples(|i, j, k| {
            let difference = |p: V| [sub(p[0], points[i][0]), sub(p[1], points[i][1])];
            minor(difference(points[j]), difference(points[k])) == O
        }),
        BTreeSet::from(lines())
    );
}
