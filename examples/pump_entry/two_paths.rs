//! One coefficient vector per power of φ. Clear the *known* denominator √5
//! per pass, so the check needs only integers, including on its second pass.
use super::{Root, dot};

type Signal = [Root; 2]; // x + yφ in the marked simple-root basis

fn add(a: Signal, b: Signal) -> Signal {
    std::array::from_fn(|h| std::array::from_fn(|i| a[h][i] + b[h][i]))
}
fn scale(a: Signal, m: i128) -> Signal {
    a.map(|part| part.map(|v| m * v))
}
fn phi([x, y]: Signal) -> Signal {
    [y, std::array::from_fn(|i| x[i] + y[i])]
}
fn apply(m: &[Vec<i128>], a: Signal) -> Signal {
    a.map(|part| std::array::from_fn(|i| dot(&m[i], &part)))
}
fn norm(g: &[Vec<i128>], a: Signal) -> [i128; 2] {
    let [gx, gy] = apply(g, a);
    let [x, y] = a;
    [dot(&x, &gx) + dot(&y, &gy), 2 * dot(&x, &gy) + dot(&y, &gy)]
}

pub(super) fn check(k: &[Vec<i128>], c: &[Vec<i128>], g: &[Vec<i128>]) {
    let sqrt5 = |v| add(scale(phi(v), 2), scale(v, -1));
    let split = |v| {
        let p = add(apply(k, v), phi(v)); // √5 P v
        [p, add(sqrt5(v), scale(p, -1))] // √5 Q v by complement
    };
    let route = |[a, b]: [Signal; 2]| {
        let [pa, qa] = split(a);
        let [pb, qb] = split(b);
        [add(pa, qb), add(qa, pb)]
    };
    let zero = [[0; 8]; 2];
    let basis = |j| [std::array::from_fn(|i| i128::from(i == j)), [0; 8]];
    for j in 0..8 {
        let e = basis(j);
        let f = add(phi(basis((j + 1) % 8)), scale(e, -2));
        for input @ [a, b] in [[e, zero], [zero, e], [e, e], [e, f]] {
            let out @ [y, z] = route(input);
            assert_eq!(route(out), input.map(|v| scale(v, 5)));
            assert_eq!(route(input.map(|v| apply(c, v))), out.map(|v| apply(c, v)));
            assert_eq!(add(y, z), sqrt5(add(a, b)));
            let diff = add(a, scale(b, -1));
            assert_eq!(add(y, scale(z, -1)), add(scale(apply(k, diff), 2), diff));
            let [na, nb, ny, nz] = [a, b, y, z].map(|v| norm(g, v));
            for h in 0..2 {
                assert_eq!(ny[h] + nz[h], 5 * (na[h] + nb[h]));
            }
        }
        let [p, q] = route([e, zero]); // (P e,Q e) times √5
        assert_eq!(route([e, e]), [sqrt5(e); 2]);
        // √5 times any ordinary integral vector has even φ coefficients.
        assert_eq!(p[1][j], 1);
        // Different field inputs (√5 Qe, √5 Pe) and (0,0) have the same first output.
        assert_eq!(route([q, p]), [zero, scale(e, 5)]);
        assert_ne!([q, p], [zero; 2]);
    }
}
