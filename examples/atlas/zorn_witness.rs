//! Split-product witnesses for norm, automorphisms, and recoverable probes.

use morph::experimental::joining::{short_next, short_prev};

use super::{Even, zorn, zorn_norm};
#[cfg(test)]
use super::{Plastic, volume_tape};

/// Every e_i and e_i + e_j: a quadratic form vanishing there vanishes.
pub(super) fn zorn_probes() -> Vec<Even> {
    let unit = |i: usize| -> Even { std::array::from_fn(|k| i64::from(k == i)) };
    let mut probes: Vec<Even> = (0..8).map(unit).collect();
    for i in 0..8 {
        for j in i + 1..8 {
            probes.push(std::array::from_fn(|k| unit(i)[k] + unit(j)[k]));
        }
    }
    probes
}

/// Act on the six areas of each even element and keep the scalar and volume.
/// Insist on the norm; return how many of the 64 basis products break.
pub(super) fn zorn_automorphism(act: impl Fn([i64; 6]) -> [i64; 6]) -> usize {
    let image = |x: &Even| -> Even {
        let area = act(std::array::from_fn(|i| x[i + 1]));
        std::array::from_fn(|i| match i {
            0 | 7 => x[i],
            _ => area[i - 1],
        })
    };
    let probes = zorn_probes();
    for x in &probes {
        assert_eq!(zorn_norm(&image(x)), zorn_norm(x));
    }
    let basis = &probes[..8];
    basis
        .iter()
        .flat_map(|x| basis.iter().map(move |y| (x, y)))
        .filter(|(x, y)| zorn(&image(x), &image(y)) != image(&zorn(x, y)))
        .count()
}

// Recover all six columns from two crossed null inputs, assuming a paired step.
pub(super) fn paired_probes(act: impl Fn([i64; 6]) -> [i64; 6]) {
    let ask = |x| {
        let [a, b, c, d, e, f] = act(x);
        [0, a, b, c, d, e, f, 0]
    };
    let x = ask([1, 0, 0, 0, 1, 0]);
    let y = ask([0, 1, 0, 1, 0, 0]);
    let top = [1, 0, 0, 0, 0, 0, 0, 0];
    let (u, v) = (zorn(&top, &x), zorn(&top, &y));
    let (f, g) = (zorn(&y, &top), zorn(&x, &top));
    let columns = [u, v, zorn(&g, &f), f, g, zorn(&u, &v)];
    for (j, image) in columns.into_iter().enumerate() {
        assert_eq!(image, ask(std::array::from_fn(|i| i64::from(i == j))));
    }
}

#[test]
fn mixed_zorn_five_samples_can_fill_the_integer_slots_when_four_cannot() {
    use std::array::from_fn;

    let samples = |mut state| -> [Even; 5] {
        from_fn(|_| {
            let [a, b, c, x, y, z] = state;
            state = Plastic.pair(state).unwrap();
            [0, a, b, c, x, y, z, 0]
        })
    };
    let top = [1, 0, 0, 0, 0, 0, 0, 0];
    let separate = |x: [Even; 5], i: usize| {
        let u = from_fn(|j| x[i + 3][j] + x[i + 2][j] - x[i][j]);
        let f = from_fn(|j| x[1][j] + x[2][j] - x[4][j]);
        let e = zorn(&u, &f);
        assert_eq!(e, top);
        (x.map(|v| zorn(&e, &v)), x.map(|v| zorn(&v, &e)))
    };
    // The two volume-five orbits supply a unimodular upper basis together.
    let (u, f) = separate(samples([-1, -1, 0, -2, 1, 0]), 1);
    let face = zorn(&u[0], &u[1]);
    let g = zorn(&f[0], &f[1]);
    assert_eq!(zorn(&u[2], &face), top.map(|n| 5 * n));
    assert_eq!(zorn(&g, &f[2]), top.map(|n| -5 * n));
    let third = from_fn(|j| 3 * u[2][j] + 2 * g[j]);
    assert_eq!(zorn(&third, &face), top);

    // The replacement covector spans the annihilator of the upper plane mod 5.
    let bad = samples([-1, -1, 0, 1, -1, 2]);
    for [_, a, b, c, x, y, z, _] in bad {
        assert_eq!([(a - b + 2 * c) % 5, (x + y) % 5, (2 * x - z) % 5], [0; 3]);
    }

    let good = samples([1, 0, 0, 1, 0, 1]);
    let inside =
        |[a, x, y, z, _, q, r, b]: Even| (x + q + r) % 2 == 0 && (a + b + y + z + q) % 2 == 0;
    assert!(good[..4].iter().copied().all(inside));
    assert!(!inside(good[4]));
    let basis = |i: usize| {
        let [a, y, z, p, q, r] = from_fn(|j| i64::from(i == j));
        [a, q + r, y, z, p, q, r, a + y + z + q]
    };
    for i in 0..6 {
        for j in 0..6 {
            assert!(inside(zorn(&basis(i), &basis(j))));
        }
    }
    let (u, _) = separate(good, 0);
    assert_eq!(zorn(&u[2], &zorn(&u[0], &u[1])), top.map(|n| -n));
}

fn diagonal_swap([a, u, v, w, f, g, h, b]: Even) -> Even {
    [b, -f, -g, -h, -u, -v, -w, a]
}

#[test]
fn alternating_diagonal_exchanges_carry_a_clock_that_neither_runs_alone() {
    use volume_tape::step;
    let even = |x| diagonal_swap(step(true, x));
    let odd = |x| step(true, diagonal_swap(x));
    let axis = |i: usize| std::array::from_fn(|j| i64::from(i == j));
    let upper = axis(1);
    assert_eq!(even(upper), axis(6).map(|a| -a));
    assert_eq!(odd(upper), [0, 0, 0, 0, 1, 0, -1, 0]);

    for i in 0..8 {
        let start = axis(i);
        let (mut left, mut right) = (start, start);
        let (mut stored, mut clock) = (start, start);
        for k in 0..8 {
            left = even(left);
            right = odd(right);
            if i == 1 && k == 3 {
                assert_ne!(left, start);
                assert_ne!(right, start);
            }
            stored = if k % 2 == 0 {
                even(stored)
            } else {
                odd(stored)
            };
            clock = step(true, clock);
            let decoded = if k % 2 == 0 {
                diagonal_swap(stored)
            } else {
                stored
            };
            assert_eq!(decoded, clock);
        }
        assert_eq!((left, right), (start, start));
        if i == 1 {
            assert_ne!(stored, start);
        }
        // Switch laws on the odd turn, while the two labels are reversed.
        let [p, a, b, c, x, y, z, q] = start;
        assert_eq!(
            step(false, diagonal_swap(even(start))),
            [p, c, b + c, -a - b, x - y + z, y - x, -x, q]
        );
    }
}

#[test]
fn plastic_ancestry_can_hide_two_input_signs_from_every_product() {
    let h = [0, 1, 0, 0, -1, 0, 0, 0];
    let turn = |x: &Even, y: &Even| (zorn(&h, x), zorn(y, &h));
    let output = |z: &Even| zorn(&zorn(&h, z), &h);
    let probes = zorn_probes();
    for x in &probes[..8] {
        for y in &probes[..8] {
            let z = zorn(x, y);
            // Three larger branches leave all ports alone. Two smaller ones
            // agree on the entire output map, not on either signed input.
            let (a, b) = turn(x, y);
            assert_eq!(zorn(&a, &b), output(&z));
            let (c, d) = turn(&a, &b);
            assert_eq!((c, d), (x.map(|v| -v), y.map(|v| -v)));
            assert_eq!(output(&output(&z)), z);
            assert_eq!(zorn(&c, &d), z);
        }
    }
}

/// Split octonions: the norm multiplies, and a null element kills its
/// conjugate. The product is biquadratic in the norm test, so the probes
/// certify every pair.
pub(super) fn zorn_split() {
    let probes = zorn_probes();
    maximizing_cells(&probes[..8]);
    for x in &probes {
        for y in &probes {
            assert_eq!(zorn_norm(&zorn(x, y)), zorn_norm(x) * zorn_norm(y));
        }
    }
    // 1 + (01 + 23) + 0123: f(u) = ab = 1, so it is null.
    let null: Even = [1, 1, 0, 0, 1, 0, 0, 1];
    let conjugate: Even = [1, -1, 0, 0, -1, 0, 0, 1];
    assert_eq!(zorn_norm(&null), 0);
    assert_eq!(zorn(&null, &conjugate), [0; 8]);
    let one: Even = [1, 0, 0, 0, 0, 0, 0, 1];
    assert_eq!(zorn(&null, &one), null);
    // Nonzero divisors of zero in the marked slots: scalar times volume.
    let (scalar, volume) = ([1, 0, 0, 0, 0, 0, 0, 0], [0, 0, 0, 0, 0, 0, 0, 1]);
    assert_eq!(zorn(&scalar, &volume), [0; 8]);
    // Not the even Clifford product: that one is associative.
    let [u1, u2, v2] = [1, 2, 5].map(|i| std::array::from_fn(|k| i64::from(k == i)));
    assert_eq!(zorn(&zorn(&u1, &u2), &v2), u1);
    assert_eq!(zorn(&u1, &zorn(&u2, &v2)), [0; 8]);

    // An automorphism outside the paired subgroup exchanges the diagonals.
    assert_eq!(diagonal_swap(scalar), volume);
    for &x in &probes[..8] {
        for &y in &probes[..8] {
            assert_eq!(
                diagonal_swap(zorn(&x, &y)),
                zorn(&diagonal_swap(x), &diagonal_swap(y))
            );
        }
    }
    // A singular pair misses the shear T = I + e₁ e₃ᵀ.
    let shear = |[a, b, c, x, y, z]: [i64; 6]| [a + c, b, c, x, y, z - x];
    assert_eq!(zorn_automorphism(shear), 0);
    for x in [[1, 0, 0, 0, 1, 0], [0, 1, 0, 0, 0, 1]] {
        assert_eq!(shear(x), x);
    }
    let missing = [0, 0, 1, 0, 0, 0];
    assert_ne!(shear(missing), missing);
    expanding_intersections(&probes[..4]);
}

// For an idempotent p the boost is (1+3p)/2. Clear the denominator and
// compare the two expansion equations on a basis of the left expanding plane.
fn expanding_intersections(parameters: &[Even]) {
    let one = [1, 0, 0, 0, 0, 0, 0, 1];
    let boost = |p: Even| std::array::from_fn(|i| one[i] + 3 * p[i]);
    let a = [1, 1, 0, 0, 0, 0, 0, 0];
    for s in [-1, 1, 2] {
        let b = [0, s, 0, 0, 0, 0, 0, 1];
        for p in [a, b] {
            assert_eq!(zorn(&p, &p), p);
            assert_eq!(zorn_norm(&p), 0);
            assert_eq!(zorn_norm(&boost(p)), 4);
        }
        assert_eq!(zorn_norm(&std::array::from_fn(|i| a[i] + b[i])), 1);
        assert_eq!(zorn(&a, &b), [0, 1 + s, 0, 0, 0, 0, 0, 0]);
        assert_eq!(zorn(&b, &a), [0; 8]);
        for x in parameters {
            let y = zorn(&a, x);
            assert_eq!(y[..4], x[..4]);
            assert_eq!(zorn(&boost(a), &y), y.map(|v| 4 * v));
            let right = zorn(&y, &boost(b));
            let defect = std::array::from_fn(|i| 4 * y[i] - right[i]);
            let [c, _, v, w, ..] = *x;
            // One pivot in c; two more in v,w precisely when ab is nonzero.
            let k = 3 * (1 + s);
            assert_eq!(defect, [3 * c, -3 * s * c, 0, 0, 0, -k * w, k * v, 0]);
        }
    }
}

/// A derivation of the split product from traceless m and vectors u, v:
/// DE = U(u) + V(v) = −DF, DU(p) = −(v·p)H + U(mp) + V(u×p) and
/// DV(f) = −(u·f)H + U(v×f) − V(mᵀf), where H = E − F.
fn zorn_derivation(m: [[i64; 3]; 3], u: [i64; 3], v: [i64; 3]) -> impl Fn(&Even) -> Even {
    move |x| {
        let dot = |p: [i64; 3], q: [i64; 3]| p[0] * q[0] + p[1] * q[1] + p[2] * q[2];
        let cross = |[p, q, r]: [i64; 3], [x, y, z]: [i64; 3]| {
            [q * z - r * y, r * x - p * z, p * y - q * x]
        };
        let (p, f) = ([x[1], x[2], x[3]], [x[4], x[5], x[6]]);
        let (diagonal, up, vf) = (x[0] - x[7], cross(u, p), cross(v, f));
        let h = -dot(v, p) - dot(u, f);
        let mut out = [h, 0, 0, 0, 0, 0, 0, -h];
        for i in 0..3 {
            let (mp, mf) = (dot(m[i], p), (0..3).map(|j| m[j][i] * f[j]).sum::<i64>());
            out[1 + i] = diagonal * u[i] + mp + vf[i];
            out[4 + i] = diagonal * v[i] + up[i] - mf;
        }
        out
    }
}

fn check_derivations(basis: &[Even; 8]) {
    let axis = |i: usize| std::array::from_fn(|k| i64::from(k == i));
    let mut generators = Vec::new();
    for i in 0..3 {
        for j in (0..3).filter(|&j| j != i) {
            let mut m = [[0; 3]; 3];
            m[i][j] = 1;
            generators.push((m, [0; 3], [0; 3]));
        }
    }
    for k in 0..2 {
        let mut m = [[0; 3]; 3];
        (m[k][k], m[k + 1][k + 1]) = (1, -1);
        generators.push((m, [0; 3], [0; 3]));
    }
    for k in 0..3 {
        generators.push(([[0; 3]; 3], axis(k), [0; 3]));
        generators.push(([[0; 3]; 3], [0; 3], axis(k)));
    }
    let derivations: Vec<_> = generators
        .into_iter()
        .map(|(m, u, v)| zorn_derivation(m, u, v))
        .collect();
    for d in &derivations {
        for x in basis {
            for y in basis {
                let (left, right) = (zorn(&d(x), y), zorn(x, &d(y)));
                assert_eq!(d(&zorn(x, y)), std::array::from_fn(|k| left[k] + right[k]));
            }
        }
    }

    // Fourteen independent directions: their Gram determinant is nonzero.
    // Restricted to two probes it vanishes, so some derivation kills both.
    let gram = |probes: &[Even]| {
        let rows: Vec<Vec<i64>> = derivations
            .iter()
            .map(|d| probes.iter().flat_map(d).collect())
            .collect();
        let dot = |x: &[i64], y: &[i64]| -> i128 {
            x.iter().zip(y).map(|(&a, &b)| i128::from(a * b)).sum()
        };
        let mut g: Vec<Vec<i128>> = rows
            .iter()
            .map(|x| rows.iter().map(|y| dot(x, y)).collect())
            .collect();
        morph::determinant_in_place(&mut g).unwrap()
    };
    assert_ne!(gram(basis), 0);
    // The scalar, two null markers and a non-null mixed element.
    let mixed = [2, 1, 0, -1, 0, 1, 1, 1];
    let probes = [
        basis[0],
        basis[7],
        [1, 0, 0, 0, 0, 0, 0, 1],
        basis[1],
        basis[5],
        mixed,
    ];
    let polar = |x: &Even, y: &Even| {
        x[0] * y[7] + x[7] * y[0]
            - (1..4)
                .map(|i| x[i] * y[i + 3] + x[i + 3] * y[i])
                .sum::<i64>()
    };
    for x in &probes {
        for d in &derivations {
            // Trace-free and tangent to the norm, so at most six directions.
            let dx = d(x);
            assert_eq!((dx[0] + dx[7], polar(x, &dx)), (0, 0));
        }
        for y in &probes {
            assert_eq!(gram(&[*x, *y]), 0);
        }
    }
}

/// Three upper axes fix any split automorphism through products; two
/// probes leave a nonzero derivation, even chosen adaptively.
pub(super) fn split_probes() {
    let axis = |i: usize| std::array::from_fn(|k| i64::from(k == i));
    let basis = std::array::from_fn(|i| std::array::from_fn(|k| i64::from(k == i)));
    check_derivations(&basis);
    // exp D = I + D + D²/2 when D³ = 0: an integral automorphism.
    fn exp(d: impl Fn(&Even) -> Even) -> impl Fn(&Even) -> Even {
        move |x| {
            let (dx, ddx) = (d(x), d(&d(x)));
            assert_eq!(d(&ddx), [0; 8]);
            std::array::from_fn(|k| {
                assert_eq!(ddx[k] % 2, 0);
                x[k] + dx[k] + ddx[k] / 2
            })
        }
    }
    let automorphism = |phi: &dyn Fn(&Even) -> Even| {
        for x in &basis {
            for y in &basis {
                assert_eq!(phi(&zorn(x, y)), zorn(&phi(x), &phi(y)));
            }
        }
    };
    // Identity answers on U(e₁), U(e₂) from a nonidentity automorphism.
    let fool = exp(zorn_derivation([[0; 3]; 3], [0; 3], axis(2)));
    automorphism(&fool);
    assert_eq!([fool(&basis[1]), fool(&basis[2])], [basis[1], basis[2]]);
    assert_ne!(fool(&basis[3]), basis[3]);

    // Three answers suffice: U(eᵢ)U(eⱼ) = V(eᵢ × eⱼ), U(e₁)V(e₁) = E and
    // V(e₁)U(e₁) = F. Test a step that moves E and one that swaps E, F.
    let swap = |[a, u, v, w, f, g, h, b]: Even| [b, -f, -g, -h, -u, -v, -w, a];
    let moving = exp(zorn_derivation([[0; 3]; 3], axis(0), [0; 3]));
    let swapped = |x: &Even| moving(&swap(*x));
    for phi in [&moving as &dyn Fn(&Even) -> Even, &swapped] {
        automorphism(phi);
        let upper = [1, 2, 3].map(|i| phi(&basis[i]));
        let lower = [(1, 2), (2, 0), (0, 1)].map(|(i, j)| zorn(&upper[i], &upper[j]));
        let rebuilt = [
            zorn(&upper[0], &lower[0]),
            upper[0],
            upper[1],
            upper[2],
            lower[0],
            lower[1],
            lower[2],
            zorn(&lower[0], &upper[0]),
        ];
        assert_eq!(rebuilt, basis.map(|x| phi(&x)));
    }
    assert_ne!(moving(&basis[0]), basis[0]);
}

/// Integral points need fewer probes than real ones. x = U(e₁) − V(e₁) and
/// y = U(e₂) − kV(e₂) generate a definite quaternion algebra Q. Its
/// complement holds (a, p, q, kr, p, kq, r, −a) with −N = a² + p² + k(q² + r²).
/// An automorphism fixing x, y fixes Q and is fixed by the image of
/// H = E − F, an integral vector there of norm −1. Return how many of those
/// candidates give an integral map, checking each as an automorphism.
fn integral_fixers(k: i64) -> (usize, Vec<[Even; 8]>) {
    let (x, y) = ([0, 1, 0, 0, -1, 0, 0, 0], [0, 0, 1, 0, 0, -k, 0, 0]);
    let h = [1, 0, 0, 0, 0, 0, 0, -1];
    let algebra = [[1, 0, 0, 0, 0, 0, 0, 1], x, y, zorn(&x, &y)];
    let images = |w: &Even| -> [Even; 8] {
        std::array::from_fn(|j| match j {
            0..4 => algebra[j],
            _ => zorn(&algebra[j - 4], w),
        })
    };
    let frame = images(&h);
    let det = |columns: &[Even; 8]| {
        let mut m: Vec<Vec<i128>> = (0..8)
            .map(|i| columns.iter().map(|c| i128::from(c[i])).collect())
            .collect();
        morph::determinant_in_place(&mut m).unwrap()
    };
    let scale = det(&frame);
    // Cramer: scale · φ(eᵢ) = Σⱼ det(frame with column j replaced by eᵢ) · φ(frame column j).
    let cramer: [[i128; 8]; 8] = std::array::from_fn(|i| {
        std::array::from_fn(|j| {
            let mut columns = frame;
            columns[j] = std::array::from_fn(|t| i64::from(t == i));
            det(&columns)
        })
    });
    let complement = [
        h,
        [0, 1, 0, 0, 1, 0, 0, 0],
        [0, 0, 1, 0, 0, k, 0, 0],
        [0, 0, 0, k, 0, 0, 1, 0],
    ];
    let mut candidates = 0;
    let mut integral = Vec::new();
    for code in 0..81 {
        let c: [i64; 4] = std::array::from_fn(|t| (code / 3_i64.pow(t as u32)) % 3 - 1);
        let w: Even = std::array::from_fn(|i| (0..4).map(|t| c[t] * complement[t][i]).sum());
        if zorn_norm(&w) != -1 {
            continue;
        }
        candidates += 1;
        let target = images(&w);
        let scaled: [[i128; 8]; 8] = cramer.map(|row| {
            std::array::from_fn(|s| (0..8).map(|j| row[j] * i128::from(target[j][s])).sum())
        });
        if scaled.iter().flatten().all(|v| v % scale == 0) {
            let phi: [Even; 8] = scaled.map(|row| row.map(|v| i64::try_from(v / scale).unwrap()));
            let apply = |z: &Even| -> Even {
                std::array::from_fn(|s| (0..8).map(|i| z[i] * phi[i][s]).sum())
            };
            assert_eq!([apply(&x), apply(&y)], [x, y]);
            for (i, p) in phi.iter().enumerate() {
                for (j, q) in phi.iter().enumerate() {
                    let unit = |t: usize| std::array::from_fn(|s| i64::from(s == t));
                    assert_eq!(apply(&zorn(&unit(i), &unit(j))), zorn(p, q));
                }
            }
            integral.push(phi);
        }
    }
    (candidates, integral)
}

pub(super) fn integral_probes() {
    let identity: [Even; 8] = std::array::from_fn(|i| std::array::from_fn(|s| i64::from(s == i)));
    // k = 1: eight candidates; the Cayley–Dickson flip H ↦ −H stays integral.
    let (candidates, integral) = integral_fixers(1);
    assert_eq!((candidates, integral.len()), (8, 2));
    assert!(integral.contains(&identity));
    let flip = integral.iter().find(|&phi| phi != &identity).unwrap();
    let h: Even = std::array::from_fn(|s| flip[0][s] - flip[7][s]);
    assert_eq!(h, [-1, 0, 0, 0, 0, 0, 0, 1]);
    // k ≥ 2: four candidates and only the identity is integral, so these two
    // probes identify every integral automorphism.
    for k in 2..=6 {
        assert_eq!(integral_fixers(k), (4, vec![identity]));
    }
}

// Each Wilson basis vector is real or i times a real Zorn vector.
// Check the complex product without introducing a second multiplication.
pub(super) fn zorn_real_forms() {
    let one = [1, 0, 0, 0, 0, 0, 0, 1];
    let d = [1, 0, 0, 0, 0, 0, 0, -1];
    let h: [Even; 3] = std::array::from_fn(|j| {
        let mut axis = [0; 8];
        axis[1 + j] = -1;
        axis[4 + j] = 1;
        axis
    });
    let [e7, e5, neg_e6] = h.map(|axis| zorn(&axis, &d));
    let axes = [one, h[0], h[1], d, h[2], e5, neg_e6.map(|x| -x), e7];
    let imaginary = [false, false, false, true, false, true, true, true];
    let check = |i: usize, j: usize, k: usize, sign: i64| {
        assert_eq!(imaginary[i] ^ imaginary[j], imaginary[k]);
        let scale = if imaginary[i] && imaginary[j] {
            -sign
        } else {
            sign
        };
        assert_eq!(zorn(&axes[i], &axes[j]), axes[k].map(|x| scale * x));
    };
    wilson_products(check);
}

pub(super) fn wilson_products(mut check: impl FnMut(usize, usize, usize, i64)) {
    check(0, 0, 0, 1);
    for t in 0..7 {
        let i = t + 1;
        check(i, 0, i, 1);
        check(0, i, i, 1);
        check(i, i, 0, -1);
        // Wilson's oriented triples (t, t+1, t+3) modulo seven.
        let mut cycle = [i, (t + 1) % 7 + 1, (t + 3) % 7 + 1];
        for _ in 0..3 {
            let [a, b, c] = cycle;
            check(a, b, c, 1);
            check(b, a, c, -1);
            cycle.rotate_left(1);
        }
    }
}

// Trace of the Gram matrix, and of its inverse, without diagonalizing.
pub(super) fn plastic_stretches() {
    let axes = [[1, 0, 0], [0, 1, 0], [0, 0, 1]];
    let (mut forward, mut backward) = (axes, axes);
    let norm2 = |m: &[[i64; 3]; 3]| m.iter().flatten().map(|x| x * x).sum::<i64>();
    let traces = [
        (4, 4),
        (5, 6),
        (7, 7),
        (11, 7),
        (18, 9),
        (32, 16),
        (55, 23),
        (96, 24),
    ];
    for (i, expected) in traces.into_iter().enumerate() {
        forward = forward.map(|x| short_next(x).unwrap());
        backward = backward.map(|x| short_prev(x).unwrap());
        let (a, b) = (norm2(&forward), norm2(&backward));
        assert_eq!((a, b), expected);
        if i < 4 {
            let discriminant = a * a * b * b - 4 * (a.pow(3) + b.pow(3)) + 18 * a * b - 27;
            assert_eq!(discriminant, [5, 49, 512, 592][i]);
        }

        // Swapping the last two output coordinates gives a symmetric
        // signed square root of the Gram matrix, not a positive one.
        let [x, y, z] = forward.map(|[a, b, c]| [a, c, b]);
        assert_eq!([x[1], x[2], y[2]], [y[0], z[0], z[1]]);
    }
}

// In the oriented (high, middle, low) Gram frame the mixed label at
// a tie is α U(high) + β V(low). Its pure endpoints also cover strict ticks.
fn maximizing_cells(basis: &[Even]) {
    for (p, q) in [(1, 0), (0, 1), (2, -3)] {
        let label = [0, p, 0, 0, 0, 0, q, 0];
        for x @ &[a, _, j, k, r, s, _, b] in basis {
            let left = zorn(&label, x);
            let right = zorn(x, &label);
            assert_eq!(
                left,
                [
                    p * r,
                    p * b + q * s,
                    -q * r,
                    0,
                    0,
                    -p * k,
                    q * a + p * j,
                    q * k
                ]
            );
            assert_eq!(
                right,
                [
                    q * k,
                    p * a - q * s,
                    q * r,
                    0,
                    0,
                    p * k,
                    q * b - p * j,
                    p * r
                ]
            );
            assert_eq!((zorn_norm(&left), zorn_norm(&right)), (0, 0));
        }
    }
    assert_eq!(zorn(&basis[5], &basis[6]), basis[1].map(|x| -x));
    assert_eq!(zorn(&basis[1], &basis[2]), basis[6]);
}

// The null label dF + xU₁ + yU₂ + zV₃ represents [d + iz : x + iy].
pub(super) fn sphere_spiral() {
    let label = |d, z, x, y| [0, x, y, 0, 0, 0, z, d];
    let swap = [0, 1, 0, 0, 1, 0, 0, 0];
    let twist = [0, 1, -1, 0, 1, -1, 0, 0];
    let scale = [1, 0, 0, 0, 0, 0, 0, 2];
    let spiral = |v: &Even| zorn(&scale, &zorn(&twist, &zorn(&swap, v)));
    let shear = [0, 1, 0, 0, 1, 0, 0, 1];
    for (d, z, x, y) in [(1, 0, 0, 0), (0, 1, 0, 0), (0, 0, 1, 0), (0, 0, 0, 1)] {
        let v = label(d, z, x, y);
        let swapped = zorn(&swap, &v);
        assert_eq!(swapped, label(x, y, d, z));
        assert_eq!(zorn(&swap, &swapped), v);
        // diag(2+2i, 1-i) fixes both poles. Translation has a double root.
        assert_eq!(spiral(&v), label(2 * (d - z), 2 * (d + z), x + y, y - x));
        assert_eq!(zorn(&shear, &swapped), label(d + x, z + y, x, y));

        // diag(-det, 1) times [[0, 1], [1, trace]]. Two values per
        // parameter determine the separately affine product on this column.
        for trace in [0, 2] {
            let factor = [trace, 1, 0, 0, 1, 0, 0, 0];
            let first = zorn(&factor, &v);
            for det in [-1, 1] {
                let diagonal = [1, 0, 0, 0, 0, 0, 0, -det];
                assert_eq!(
                    zorn(&diagonal, &first),
                    label(-det * x, -det * y, d + trace * x, z + trace * y)
                );
            }
        }
    }

    let sq = |w: Even| w.iter().map(|a| a * a).sum::<i64>();
    // E has kernel [1:0]. Squared chordal distance is |Ev|² / |v|².
    let numerator = |v: &Even| sq(zorn(&[1, 0, 0, 0, 0, 0, 0, 0], v));
    let mut v = label(1, 0, 1, 0);
    assert_eq!(2 * numerator(&v), sq(v));
    for (re, im) in [(0, 2), (-4, 0), (0, -8), (16, 0)] {
        v = spiral(&v);
        let [_, x, y, _, _, _, z, d] = v;
        assert_ne!((x, y), (0, 0));
        assert_eq!((d, z), (re * x - im * y, im * x + re * y));
        assert_eq!(numerator(&v) * (1 + re * re + im * im), sq(v));
    }
}
