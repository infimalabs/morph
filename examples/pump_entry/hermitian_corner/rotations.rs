//! Signed images of the seven imaginary units. Entry zero fixes the real unit.
use super::super::unit_product;
use super::{Basis, Oct, S, basis, conj, contains, dot, times, unit};

type Map = [i32; 8];
const ID: Map = [0, 1, 2, 3, 4, 5, 6, 7];

fn apply(p: Map, x: Oct) -> Oct {
    let mut y = x;
    for i in 1..8 {
        y[p[i].unsigned_abs() as usize] = i64::from(p[i].signum()) * x[i];
    }
    y
}

fn swap_chart(mut p: Map) -> Map {
    p.swap(1, 2);
    p.map(|i| match i.abs() {
        1 => 2 * i,
        2 => i.signum(),
        _ => i,
    })
}

// Products of distinct imaginary axes only.
fn axis(i: i32, j: i32) -> i32 {
    let (k, sign) = unit_product(i.unsigned_abs() as usize, j.unsigned_abs() as usize);
    assert_ne!(k, 0);
    i.signum() * j.signum() * sign as i32 * k as i32
}

fn multiplicative(p: Map) -> bool {
    let axes: Basis = std::array::from_fn(|i| unit(i).map(|x| 2 * x));
    let images = axes.map(|x| apply(p, x));
    (0..8).all(|i| {
        (0..8).all(|j| apply(p, times(&axes[i], &axes[j])) == times(&images[i], &images[j]))
    })
}

#[test]
fn paired_rotations_depend_on_the_marked_product_and_axes() {
    let l = basis();
    let a = l.map(|x| times(&x, &S));
    let b = l.map(|x| times(&x, &conj(&S)));
    let tests = |p| {
        [(&l, 1), (&a, 2), (&b, 2)]
            .map(|(base, scale)| base.iter().all(|&x| contains(base, scale, &apply(p, x))))
    };
    let keeps = |p| tests(p) == [true; 3];
    let generator: Map = [0, 3, 6, -7, -4, -2, 5, -1];
    let mut power = ID;
    for n in 1..=6 {
        power = power.map(|i| i.signum() * generator[i.unsigned_abs() as usize]);
        assert_eq!(power == ID, n == 6);
        assert!(multiplicative(power) && keeps(swap_chart(power)));
    }
    let half_turn = [0, 1, -2, 3, -4, -5, -6, 7];
    assert_eq!(dot(&apply(half_turn, a[0]), &a[1]), 4);
    assert!(keeps(swap_chart(half_turn)));
    assert_eq!([1, 2, 4].map(|i| axis(i, 3)), [7, 5, -6]);
    assert_eq!([1, 2, 4].map(|i| axis(i, 7)), [-3, -6, -5]);

    let mut total = [0; 3];
    let mut paired = [[0; 6]; 2];
    let signed = [-7, -6, -5, -4, -3, -2, -1, 1i32, 2, 3, 4, 5, 6, 7];
    for i in signed {
        for j in signed.into_iter().filter(|j| j.abs() != i.abs()) {
            let h = axis(i, j);
            for k in signed {
                if [i.abs(), j.abs(), h.abs()].contains(&k.abs()) {
                    continue;
                }
                let p = [0, i, j, k, h, axis(j, k), -axis(h, k), axis(i, k)];
                assert!(multiplicative(p));
                let q = swap_chart(p);
                let affine = [1, 2, 4].into_iter().any(|m| {
                    (1..=7).all(|n| p[n] == (i - 1 + m * (n as i32 - 1)).rem_euclid(7) + 1)
                });
                assert_eq!(keeps(p), affine);
                total[0] += 1;
                total[1] += usize::from(affine);
                total[2] += usize::from(keeps(q));
                // Stabilizing D and permuting the H axes forces the same
                // signed rotation on HD, including the sign of e6.
                if k == 3 && [i, j].iter().all(|v| [1, 2, 4].contains(&v.abs())) {
                    let common = multiplicative(q);
                    assert_eq!(keeps(q), p == ID || p == half_turn);
                    for (row, (r, ordinary, twisted)) in paired
                        .iter_mut()
                        .zip([(p, true, common), (q, common, true)])
                    {
                        let [l, a, b] = tests(r);
                        for (count, ok) in
                            row.iter_mut()
                                .zip([ordinary, twisted, l, a, b, l && a && b])
                        {
                            *count += usize::from(ok);
                        }
                    }
                }
            }
        }
    }
    assert_eq!(total, [1344, 21, 6]);
    assert_eq!(paired, [[24, 4, 24, 1, 24, 1], [4, 24, 24, 4, 8, 2]]);
}
