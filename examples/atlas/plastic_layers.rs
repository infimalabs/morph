//! Zorn's product extended coefficientwise to Z[ρ], ρ³ = ρ + 1.
use super::{Even, zorn};
use morph::ring::Plastic;
use std::array::from_fn;

type Layer = [Even; 3];
const ZERO: Even = [0; 8];

fn product(x: &Layer, y: &Layer) -> Layer {
    let mut coefficients = [[0_i128; 5]; 8];
    for (i, a) in x.iter().enumerate() {
        for (j, b) in y.iter().enumerate() {
            for (row, n) in coefficients.iter_mut().zip(zorn(a, b)) {
                row[i + j] += i128::from(n);
            }
        }
    }
    let reduced = coefficients.map(|row| Plastic::from_polynomial(&row).unwrap().0);
    from_fn(|i| from_fn(|j| reduced[j][i].try_into().unwrap()))
}

fn axis(i: usize) -> Even {
    from_fn(|j| i64::from(i == j))
}

fn rho(x: Layer) -> Layer {
    let mut result = [ZERO; 3];
    for j in 0..8 {
        let p = Plastic(x.map(|row| i128::from(row[j])));
        let q = p.checked_mul(Plastic([0, 1, 0])).unwrap();
        for (row, n) in result.iter_mut().zip(q.0) {
            row[j] = n.try_into().unwrap();
        }
    }
    result
}

fn neg(x: Even) -> Even {
    x.map(|n| -n)
}

fn step(x: Layer) -> Layer {
    x.map(|[a, b, c, d, e, f, g, z]| [a, c, d, b + c, f - e, g, e, z])
}

#[test]
fn plastic_planes_multiply_onto_their_faster_lines() {
    let upper = [axis(1), axis(2), axis(3)]; // r
    let lower = [axis(4), axis(6), axis(5)]; // ℓ
    let f = [axis(5), neg(axis(4)), ZERO];
    let g = [axis(6), ZERO, neg(axis(4))];
    let h = [axis(2), ZERO, neg(axis(1))];
    let k = [axis(3), neg(axis(1)), ZERO];
    assert_eq!(step(upper), rho(upper));
    assert_eq!(rho(step(lower)), lower);
    assert_eq!(step(f), rho(g).map(neg));
    let p2g = rho(rho(g));
    assert_eq!(step(g), from_fn(|i| from_fn(|j| f[i][j] - p2g[i][j])));
    for (x, y, line, signed) in [(f, g, upper, upper.map(neg)), (h, k, lower, lower)] {
        assert_eq!(product(&x, &y), signed);
        assert_eq!(product(&y, &x), signed.map(neg));
        for v in [x, y, line] {
            assert_eq!(product(&v, &v), [ZERO; 3]);
            assert_eq!(product(&v, &line), [ZERO; 3]);
            assert_eq!(product(&line, &v), [ZERO; 3]);
        }
    }
    check_complex_plane(lower);
    graded_products(&[
        lower,
        h,
        k,
        [axis(0), ZERO, ZERO],
        [axis(7), ZERO, ZERO],
        f,
        g,
        upper,
    ]);
}

fn check_complex_plane(lower: Layer) {
    // 2(1, β, β²) = x + i√(3ρ²−4)y. Keep the radical out of the ring.
    let add = |a: Layer, b: Layer| from_fn(|i| from_fn(|j| a[i][j] + b[i][j]));
    let twice = |a| add(a, a);
    let d = |a| {
        let b = rho(rho(a));
        add(add(b, twice(b)), twice(twice(a)).map(neg))
    };
    let x = [[0, 2, 0, 2, 0, 0, 0, 0], neg(axis(2)), neg(axis(3))];
    let y = [axis(2), neg(axis(3)), ZERO];
    assert_eq!(twice(step(x)), add(rho(x), d(y)).map(neg));
    assert_eq!(twice(step(y)), add(x, rho(y).map(neg)));
    assert_eq!(rho(product(&x, &y)), twice(lower));

    // Q / √(3ρ²−4) is twice the cross product divided by the pair's square.
    let dot = |a: Layer, b: Layer| product(&a, &b.map(|[_, i, j, k, ..]| [0, 0, 0, 0, i, j, k, 0]));
    let length2 = |a| dot(a, a);
    let pair = |x, y| add(length2(x), d(length2(y)));
    let divisor = pair(x, y);
    assert_eq!(divisor, twice(twice([axis(0), axis(0), ZERO]))); // 4ρ³
    assert_eq!(rho(pair(step(x), step(y))), divisor);
    for (v, sign) in [(y, 1), (y.map(neg), -1)] {
        let area = twice(product(&x, &v));
        let total = area.map(|row| row[5] + row[6]);
        assert_eq!(total, divisor.map(|row| sign * row[0]));
        // Both signs give the same shares after dividing by the last two slots' sum.
        let short = rho(rho(area));
        let long = rho(short);
        assert_eq!(short.map(|row| row[5]), total);
        assert_eq!(long.map(|row| row[6]), total);
        assert_eq!(rho(long).map(|row| row[4]), total);
    }

    // Three ticks give twice the unit seed (β³, β⁴, β⁵), with √D still external.
    let third = |a| step(step(step(a)));
    let (u, v) = (third(x), third(y));
    let four = twice(twice([axis(0), ZERO, ZERO]));
    assert_eq!(pair(u, v), four);
    let lift = |a, n| (0..n).fold(a, |b, _| rho(b));
    assert_eq!(lift(product(&u, &v), 4), twice(lower));
    assert_eq!(lift(product(&u, &v.map(neg)), 4), twice(lower.map(neg)));
    let (next_u, next_v) = (step(u), step(v));
    let leg = |a: Layer, j: usize| a.map(|row| axis(1).map(|n| n * row[j]));
    for j in 1..=3 {
        let (a, b) = (leg(u, j), leg(v, j));
        assert_eq!(lift(pair(a, b), j + 2), four);
        // Before multiplying the next tick by √ρ, the dot is −2ρ times the share.
        let adjacent = add(dot(a, leg(next_u, j)), d(dot(b, leg(next_v, j))));
        assert_eq!(lift(adjacent, j + 1), twice([neg(axis(0)), ZERO, ZERO]));
    }

    // Sample ticks 0,2,3 on both tapes. Multiply the output Gram matrix
    // by ρ⁴ to keep the squared gains (ρ, ρ⁴−1, 1) in the cubic ring.
    let weighted_dot = |a, b| {
        let first = dot(leg(a, 1), leg(b, 1));
        let third = dot(leg(a, 3), leg(b, 3));
        let fourth = dot(leg(step(a), 3), leg(step(b), 3));
        let middle = add(lift(third, 4), third.map(neg));
        add(add(rho(first), middle), fourth)
    };
    for (a, b) in [(x, y), (step(x), step(y))] {
        assert_ne!(dot(a, b), [ZERO; 3]);
        assert_eq!(weighted_dot(a, b), [ZERO; 3]);
        let power = weighted_dot(a, a);
        assert_ne!(power, [ZERO; 3]);
        assert_eq!(power, d(weighted_dot(b, b)));
    }

    // Reflect x across y's perpendicular, clearing 1+ρ² in both pairs.
    // The wedge still agrees after T, but the normalizing lengths diverge.
    let scale = |a| add(a, rho(rho(a)));
    let (u, v) = (scale(x), scale(y));
    let reflected = add(u, twice(add(twice(rho(y)), y.map(neg))));
    assert_eq!(product(&u, &v), product(&reflected, &v));
    assert_eq!(length2(u), length2(reflected));
    let (u, v, reflected) = (step(u), step(v), step(reflected));
    assert_eq!(product(&u, &v), product(&reflected, &v));
    let excess = [16, 16, -8].map(|n| axis(0).map(|a| a * n)); // (4ρ−2)4ρ²
    assert_eq!(length2(reflected), add(length2(u), excess));
}

fn graded_products(basis: &[Layer; 8]) {
    let (upper, lower) = (&basis[7], &basis[0]);
    // Opposite lines pair to 1 + 2ρ³ on opposite diagonal idempotents.
    for (x, y, slot) in [(upper, lower, 0), (lower, upper, 7)] {
        let e = axis(slot);
        assert_eq!(product(x, y), [e.map(|n| 3 * n), e.map(|n| 2 * n), ZERO]);
    }

    // Test every ordered basis product for its target slot and incidence.
    let degrees = [-2, -1, -1, 0, 0, 1, 1, 2];
    for (x, i) in basis.iter().zip(degrees) {
        for (y, j) in basis.iter().zip(degrees) {
            let z = product(x, y);
            let slots: &[usize] = match i + j {
                -2 | 1 => &[4, 5, 6],
                -1 | 2 => &[1, 2, 3],
                0 => &[0, 7],
                _ => &[],
            };
            for row in z {
                for (s, n) in row.into_iter().enumerate() {
                    assert!(slots.contains(&s) || n == 0);
                }
            }
            // Cross zero tests parallelism in one slot, dot zero
            // tests annihilation across opposite slots.
            match i + j {
                1 | 2 => assert_eq!(product(&z, upper), [ZERO; 3]),
                -1 | -2 => assert_eq!(product(&z, lower), [ZERO; 3]),
                _ => {}
            }
        }
    }
}
