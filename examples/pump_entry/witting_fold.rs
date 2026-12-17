use super::{Root, dot};
use std::collections::BTreeSet;

// Coefficients of x + yφ. Only the golden product needs special arithmetic.
type Pair = [i128; 2];
fn times([x, y]: Pair, [z, w]: Pair) -> Pair {
    [x * z + y * w, x * w + y * z + y * w]
}

// Three inner products with independent standard dodecahedron vertices.
fn reference() -> BTreeSet<[Pair; 3]> {
    let key = |[x, y, z]: [Pair; 3]| {
        [[1, 1, 1], [1, -1, -1], [-1, 1, -1]]
            .map(|[i, j, k]| std::array::from_fn(|h| i * x[h] + j * y[h] + k * z[h]))
    };
    let mut keys = BTreeSet::new();
    for i in [-1, 1] {
        for j in [-1, 1] {
            for k in [-1, 1] {
                keys.insert(key([[i, 0], [j, 0], [k, 0]]));
            }
            let mut point = [[0, 0], [-i, i], [0, j]];
            for _ in 0..3 {
                keys.insert(key(point));
                point.rotate_left(1);
            }
        }
    }
    assert_eq!(keys.len(), 20);
    keys
}

pub(super) fn check(roots: &BTreeSet<Root>, a: &[Vec<i128>], k: &[Vec<i128>], g: &[Vec<i128>]) {
    let apply = |m: &[Vec<i128>], r: &Root| -> Root { std::array::from_fn(|i| dot(&m[i], r)) };
    let orbit = |r: &Root| {
        let mut v = *r;
        let hexagon: [Root; 6] = std::array::from_fn(|_| {
            let p = v;
            v = apply(a, &v);
            p
        });
        assert_eq!(v, *r);
        assert!(!hexagon[1..].contains(r));
        assert_eq!(hexagon[2], std::array::from_fn(|i| hexagon[1][i] - r[i]));
        assert!(hexagon.iter().all(|v| roots.contains(v)));
        *hexagon.iter().min().unwrap()
    };
    let rays: Vec<_> = roots.iter().copied().filter(|r| orbit(r) == *r).collect();
    assert_eq!(rays.len(), 40);
    let mut outer = Vec::new();
    let mut mates = BTreeSet::new();
    let mut frame = Vec::new();
    for r in &rays {
        let gr = apply(g, r);
        let ar = apply(a, r);
        let bilinear = apply(g, &std::array::from_fn(|i| 2 * ar[i] - r[i]));
        let overlap = |s: &Root| 3 * dot(&gr, s).pow(2) + dot(&bilinear, s).pow(2);
        let mut bins = [0; 3];
        for s in &rays {
            bins[match overlap(s) {
                0 => 0,
                4 => 1,
                12 => 2,
                n => panic!("unexpected normalized overlap {n}/12"),
            }] += 1;
        }
        assert_eq!(bins, [12, 27, 1]);
        if frame.iter().all(|q| overlap(q) == 0) {
            frame.push(*r);
        }
        let mate = apply(k, r);
        assert_eq!(apply(a, &mate), apply(k, &ar));
        if dot(&gr, &mate) == 0 {
            let km = apply(k, &mate);
            assert_eq!(dot(&apply(g, &mate), &km), -2);
            assert_eq!(std::array::from_fn(|i| km[i] + mate[i]), *r);
            assert!(mates.insert(orbit(&mate)));
            outer.push((*r, gr, apply(g, &mate)));
        }
    }
    assert_eq!((frame.len(), outer.len(), mates.len()), (4, 20, 20));

    // In one C² port: 3 times the Bloch dot = 6 times the normalized
    // Hermitian overlap squared minus 3. Divide by (2φ)² exactly.
    let gram: Vec<Vec<Pair>> = outer
        .iter()
        .map(|(_, gr, gkr)| {
            outer
                .iter()
                .map(|(s, _, _)| {
                    let h = |v| [dot(gkr, v), dot(gr, v)]; // √5 ⟨Pr,v⟩
                    let d = h(s);
                    let b = h(&apply(a, s));
                    let e = std::array::from_fn(|i| 2 * b[i] - d[i]);
                    let (d2, e2) = (times(d, d), times(e, e));
                    let num = times([2, -1], std::array::from_fn(|i| 6 * d2[i] + 2 * e2[i]));
                    assert_eq!(num.map(|x| x % 4), [0, 0]);
                    [num[0] / 4 - 3, num[1] / 4]
                })
                .collect()
        })
        .collect();
    let expected = reference();
    // All triples below have Gram diag(3), off-diag(-1), as do the three
    // fixed reference vertices. Matching all keys proves an O(3) isometry.
    let n = gram.len();
    assert!((1..n).any(|j| (j + 1..n).any(|k| {
        let off = [-1, 0];
        gram[0][j] == off
            && gram[0][k] == off
            && gram[j][k] == off
            && gram
                .iter()
                .map(|row| [row[0], row[j], row[k]])
                .collect::<BTreeSet<_>>()
                == expected
    })));
}
