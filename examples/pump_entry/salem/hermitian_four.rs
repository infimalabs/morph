//! All four rotating lines under one C^10 tick, using full Hermitian matrices.
use super::{
    ROOTS, apply, basis, cartan, coxeter_element, det, dot, eisenstein_times as times, product,
};

type Z = [i128; 2]; // a + bω
const ONE: Z = [1, 0];
const W: Z = [0, 1];
const WB: Z = [-1, -1];
type H = [[Z; 4]; 4];
fn bar([a, b]: Z) -> Z {
    [a - b, -b]
}
fn edge(i: usize, j: usize, z: Z) -> H {
    let mut h = [[[0; 2]; 4]; 4];
    h[i][j] = z;
    h[j][i] = bar(z);
    h
}
fn adjoint(h: H) -> H {
    let u = [ONE, ONE, W, W];
    std::array::from_fn(|i| std::array::from_fn(|j| times(times(u[i], h[i][j]), bar(u[j]))))
}
fn flip(h: H) -> H {
    h.map(|r| r.map(bar))
}
fn scale(h: H, s: i128) -> H {
    h.map(|r| r.map(|z| z.map(|x| x * s)))
}
/// Twice the Jordan product, to avoid division by two in the witness.
fn anti(a: H, b: H) -> H {
    std::array::from_fn(|i| {
        std::array::from_fn(|j| {
            let mut z = [0, 0];
            for k in 0..4 {
                let x = times(a[i][k], b[k][j]);
                let y = times(b[i][k], a[k][j]);
                for l in 0..2 {
                    z[l] += x[l] + y[l];
                }
            }
            z
        })
    })
}
fn trace(h: H) -> i128 {
    (0..4)
        .map(|i| {
            assert_eq!(h[i][i][1], 0);
            h[i][i][0]
        })
        .sum()
}

#[test]
fn hermitian_third_turn_four_slots_are_minimal_and_generate_the_whole_carrier() {
    // Up to a scalar the unitary has three possible eigenvalues; each unequal
    // phase pair supplies one rotating complex line, including multiplicities.
    for n in 1..=3 {
        for a in 0..=n {
            for b in 0..=n - a {
                let c = n - a - b;
                assert!(a * b + b * c + c * a < 4);
            }
        }
    }
    let g = cartan(8);
    let c = coxeter_element(&g);
    let identity: Vec<_> = (0..8).map(|i| basis(8, i)).collect();
    let j = (0..10).fold(identity, |p, _| product(&c, &p));
    let slots = [(0, 2), (0, 3), (1, 2), (1, 3)];
    let images = slots.map(|(i, j)| [edge(i, j, ONE), edge(i, j, WB)]);
    let frame = ROOTS.map(|r| [r, apply(&j, &r).try_into().unwrap()]);
    for (slot, line) in frame.iter().enumerate() {
        let [e, f] = images[slot];
        assert_eq!(adjoint(e), f);
        assert_eq!(adjoint(f), edge(slots[slot].0, slots[slot].1, W)); // ω=−1−ω²
        assert_eq!(
            apply(&j, &line[1]),
            (0..8).map(|i| -line[0][i] - line[1][i]).collect::<Vec<_>>()
        );
        for (v, &x) in line.iter().zip(&images[slot]) {
            assert_eq!(flip(adjoint(x)), adjoint(adjoint(flip(x))));
            assert_ne!(flip(adjoint(x)), adjoint(flip(x)));
            assert_eq!(adjoint(scale(x, 2)), scale(adjoint(x), 2));
            for (w, &y) in frame.iter().flatten().zip(images.iter().flatten()) {
                let p = anti(x, y);
                assert_eq!(trace(p), 2 * dot(&apply(&g, v), w));
                assert_eq!(flip(p), anti(flip(x), flip(y)));
                assert_eq!(anti(scale(x, 2), scale(y, 2)), scale(p, 4));
            }
        }
    }
    // The shared-column and shared-row paths generate both complex block edges.
    for z in [ONE, W] {
        assert_eq!(anti(edge(0, 2, z), edge(1, 2, ONE)), edge(0, 1, z));
        assert_eq!(anti(edge(0, 2, ONE), edge(0, 3, z)), edge(2, 3, z));
    }
    let diagonals: Vec<_> = [(0, 2), (0, 3), (1, 2), (0, 1)]
        .map(|(a, b)| {
            let x = edge(a, b, ONE);
            let square2 = anti(x, x);
            let mut expected = [[[0; 2]; 4]; 4];
            expected[a][a] = [2, 0];
            expected[b][b] = [2, 0];
            assert_eq!(square2, expected);
            assert_eq!(adjoint(square2), square2);
            (0..4).map(|i| square2[i][i][0]).collect::<Vec<_>>()
        })
        .into();
    assert_ne!(det(diagonals), 0);
    let x = images[0][0];
    let p = anti(x, x);
    assert_ne!(anti(scale(x, 2), scale(x, 2)), scale(p, 2));
    assert_eq!(trace(anti(scale(x, 2), scale(x, 2))), 4 * trace(p));
}
