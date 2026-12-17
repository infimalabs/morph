//! Real operator coordinates, computed with the integral Zorn product.
use super::{Even, zorn, zorn_norm};
use std::array::from_fn;

fn axis(i: usize) -> Even {
    from_fn(|j| i64::from(i == j))
}

fn plus(x: Even, n: i64, y: Even) -> Even {
    from_fn(|i| x[i] + n * y[i])
}

// The orthonormal trace basis 1, D, U_i ± V_i has squared length two
// in the raw Zorn coordinates, so this is twice the factor norm squared.
fn twice_trace_length_sq(x: Even) -> i64 {
    x.into_iter().map(|v| v * v).sum()
}

#[test]
fn fourth_axis_shear_is_visible_in_one_mixed_product() {
    use super::{cross, zorn_automorphism};
    use morph::experimental::frame::FrameStep::Plastic;

    assert_eq!(zorn_automorphism(|area| Plastic.pair(area).unwrap()), 0);
    // diag(1/8, 2T) acts by T/4 above and 4T⁻ᵀ below. Return four times
    // the exterior image so both multiplication orders stay integral.
    let lifted = |[a, x, y, z, f, g, h, b]: Even| {
        let [x, y, z, f, g, h] = Plastic.pair([x, y, z, f, g, h]).unwrap();
        [4 * a, x, y, z, 16 * f, 16 * g, 16 * h, 4 * b]
    };
    let probe = plus(axis(1), 1, axis(4));
    assert_eq!(zorn_norm(&lifted(probe)), 16 * zorn_norm(&probe));
    let before = lifted(zorn(&axis(1), &axis(2))).map(|n| 4 * n);
    let after = zorn(&lifted(axis(1)), &lifted(axis(2)));
    assert_ne!(after, before);
    assert_eq!(after.map(|n| 64 * n), before);

    // Remove the paired tick. The two maps now agree on V and its faces.
    let x = plus(axis(1), 1, axis(5));
    let y = axis(4);
    assert_eq!([zorn_norm(&x), zorn_norm(&y)], [0, 0]);
    for shift in [[0; 3], [1, 0, 0], [0, 1, 0], [0, 0, 1], [-2, 3, 5]] {
        let shear = |[a, i, j, k, f, g, h, b]: Even| {
            let [p, q, r] = cross(shift, [i, j, k]);
            [a, i, j, k, f + p, g + q, h + r, b]
        };
        let before = shear(zorn(&x, &y));
        let after = zorn(&shear(x), &shear(y));
        let [_, _, _, z, u, v, _, _] = plus(before, -1, after);
        assert_eq!([-v, u, -z], shift);
    }
}

#[test]
fn ordered_split_words_resolve_all_matrix_entries() {
    let axes: [Even; 7] = from_fn(|i| match i {
        0 => plus(axis(0), -1, axis(7)),
        1..=3 => plus(axis(i), -1, axis(i + 3)),
        _ => plus(axis(i - 3), 1, axis(i)),
    });
    assert_eq!(axes.each_ref().map(zorn_norm), [-1, 1, 1, 1, -1, -1, -1]);
    let mut words = [[[0; 8]; 8]; 64];
    let mut count = 0;
    for mask in (0_u8..128).filter(|m| m.count_ones() <= 3) {
        let mut columns: [Even; 8] = from_fn(axis);
        for (i, a) in axes.iter().enumerate().rev() {
            if mask & (1 << i) != 0 {
                columns = columns.map(|x| zorn(a, &x));
            }
        }
        words[count] = columns;
        count += 1;
    }
    assert_eq!(count, 64);
    for (i, a) in words.iter().enumerate() {
        for (j, b) in words[..=i].iter().enumerate() {
            let trace: i64 = a
                .iter()
                .flatten()
                .zip(b.iter().flatten())
                .map(|(x, y)| x * y)
                .sum();
            assert_eq!(trace, 8 * i64::from(i == j));
        }
    }
}

#[test]
fn a_split_two_step_limit_has_no_two_factors() {
    let (u, v, dual) = (axis(1), axis(2), axis(4));
    let h = plus(axis(0), -1, axis(7));
    let one = plus(axis(0), 1, axis(7));
    // (N(u), N(v), 2g(u,v)): the modified plane form vanishes
    // for ℓ = 0 here, and for ℓ(h) = 1, ℓ(u) = 0 on the second plane.
    let gram = |x, y| {
        let (a, b) = (zorn_norm(&x), zorn_norm(&y));
        [a, b, zorn_norm(&plus(x, 1, y)) - a - b]
    };
    assert_eq!(gram(u, v), [0, 0, 0]);
    assert_eq!(gram(h, u), [-1, 0, 0]);
    for x in (0..8).map(axis) {
        let allowed = zorn(&u, &zorn(&v, &x));
        assert_eq!(zorn(&u, &zorn(&v, &allowed)), [0; 8]);
        let mixed = zorn(&plus(one, 1, h), &zorn(&u, &x));
        assert_eq!(mixed, plus(zorn(&u, &x), 1, zorn(&h, &zorn(&u, &x))));
    }
    for n in [1, 2, 3, 4, 7, 1000] {
        let a = plus(dual, n, u);
        let b = plus(a, 1, v);
        let numerator = twice_trace_length_sq(a) * twice_trace_length_sq(b);
        assert_eq!(numerator, (n * n + 1) * (n * n + 2));
        assert_eq!(numerator <= 18 * n * n, n <= 3);
        let mut trace_error = 0;
        for i in 0..8 {
            let x = axis(i);
            let excluded = plus(x, 1, zorn(&u, &zorn(&v, &x)));
            // Clear the denominator of L_(a/n) L_b on every column.
            let actual = zorn(&a, &zorn(&b, &x));
            let error = plus(actual, -n, excluded);
            assert_eq!(error, zorn(&dual, &zorn(&v, &x)));
            trace_error += twice_trace_length_sq(error);
        }
        assert_eq!(trace_error, 2); // ||error/n||_trace² = 2/(8n²).
    }
}

#[test]
fn missing_limits_take_three_normalized_left_steps() {
    let (u, v) = (axis(1), axis(2));
    let one = plus(axis(0), 1, axis(7));
    let d = plus(axis(0), -1, axis(7));
    let scale = |n, x| plus([0; 8], n, x);
    let act = |a, b, c, x| zorn(&a, &zorn(&b, &zorn(&c, &x)));

    let a = plus(one, 1, u);
    let b = plus(one, 1, v);
    let c = plus(plus(one, -1, u), -1, v);
    assert_eq!([a, b, c].each_ref().map(zorn_norm), [1; 3]);
    // Eight times the squared budget.
    let budget = [a, b, c].map(twice_trace_length_sq);
    assert_eq!(budget.into_iter().product::<i64>(), 36);
    for i in 0..8 {
        let x = axis(i);
        assert_eq!(act(a, b, c, x), plus(x, 1, zorn(&u, &zorn(&v, &x))));
    }

    // D ∧ U₁ with ℓ(D) = 1. After the inverse basis rescaling to
    // s = 3/5, clear the three denominators 4, 3q and 12 separately.
    for q in [1, -1, 3] {
        let a = plus(scale(5, one), 3, d);
        let b = plus(scale(3 * q, one), 2, u);
        let c = plus(plus(scale(15 * q, one), -9 * q, d), -4, u);
        assert_eq!(zorn_norm(&a), 16);
        assert_eq!(zorn_norm(&b), 9 * q * q);
        assert_eq!(zorn_norm(&c), 144 * q * q);
        for i in 0..8 {
            let x = axis(i);
            let nilpotent = zorn(&plus(one, 1, d), &zorn(&u, &x));
            let target = plus(nilpotent, q, x);
            assert_eq!(act(a, b, c, x), scale(144 * q, target));
        }
    }
}
