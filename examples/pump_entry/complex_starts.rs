//! Distinct complex starts that the neutral Newton tick `N(z) = (2z³ + 1)/(3z²)`
//! sends to the rest `1` after `n` ticks, counted exactly.
//!
//! Clear `N^n(z) = 1` to the integer polynomial `p_n = u_n − v_n`, with
//! `p_0 = z − 1`. Over the rationals `p_n = p_{n−1}² s_n` exactly, so the roots
//! of `p_n` are those of `R_n = (z − 1) s_1 ⋯ s_n`. If `R_n` is squarefree, it
//! has `deg R_n` distinct roots. A repeated factor over the rationals stays
//! repeated modulo any prime that divides no denominator and not the leading
//! coefficient (Gauss's lemma), so a squarefree reduction modulo the prime
//! `2⁶¹ − 1` proves `R_n` squarefree; the same argument proves `u_n, v_n` share
//! no factor. Integer arithmetic is checked, so an overflow panics instead of
//! miscounting.

type Poly = Vec<i128>; // lowest power first

use crate::exact::{P, Q, int, polynomial_gcd};

fn mul(a: &[i128], b: &[i128]) -> Poly {
    let mut out = vec![0i128; a.len() + b.len() - 1];
    for (i, x) in a.iter().enumerate() {
        for (j, y) in b.iter().enumerate() {
            let term = x.checked_mul(*y).expect("overflow");
            out[i + j] = out[i + j].checked_add(term).expect("overflow");
        }
    }
    out
}

fn combine(a: &[i128], b: &[i128], m: i128, n: i128) -> Poly {
    (0..a.len().max(b.len()))
        .map(|i| m * a.get(i).copied().unwrap_or(0) + n * b.get(i).copied().unwrap_or(0))
        .collect()
}

/// The exact rational quotient `a / b`, or `None` if `b` leaves a remainder.
fn divide(a: &[i128], b: &[i128]) -> Option<Vec<Q>> {
    let mut rest: Vec<Q> = a.iter().copied().map(int).collect();
    let lead = int(b[b.len() - 1]);
    let mut quotient = vec![int(0); a.len() + 1 - b.len()];
    for offset in (0..quotient.len()).rev() {
        let c = rest[offset + b.len() - 1] / lead;
        for (j, &y) in b.iter().enumerate() {
            rest[offset + j] = rest[offset + j] - c * int(y);
        }
        quotient[offset] = c;
    }
    rest.iter().all(|&r| r == int(0)).then_some(quotient)
}

fn mul_mod(a: &[i128], b: &[i128]) -> Poly {
    let mut out = vec![0; a.len() + b.len() - 1];
    for (i, x) in a.iter().enumerate() {
        for (j, y) in b.iter().enumerate() {
            out[i + j] = (out[i + j] + x * y) % P;
        }
    }
    out
}

fn derivative(p: &[i128]) -> Poly {
    (1..p.len()).map(|j| j as i128 * p[j] % P).collect()
}

#[test]
fn neutral_unity_has_two_five_and_fourteen_distinct_starts_by_depth_three() {
    // z = u/v; one tick maps it to (2u³ + v³)/(3u²v).
    let (mut u, mut v): (Poly, Poly) = (vec![0, 1], vec![1]);
    let mut previous: Poly = vec![-1, 1];
    let mut radical: Poly = previous.clone(); // residues modulo P
    for (depth, distinct) in [(1u32, 2usize), (2, 5), (3, 14)] {
        let u2 = mul(&u, &u);
        (u, v) = (
            combine(&mul(&u2, &u), &mul(&mul(&v, &v), &v), 2, 1),
            mul(&u2, &v.iter().map(|c| 3 * c).collect::<Poly>()),
        );
        assert!(u[u.len() - 1] % P != 0 && v[v.len() - 1] % P != 0);
        assert_eq!(polynomial_gcd(&u, &v), [1], "no shared pole factor");
        let p = combine(&u, &v, 1, -1);
        assert_eq!(p.len() - 1, 3usize.pow(depth), "multiplicity");
        let fresh = divide(&p, &mul(&previous, &previous)).expect("p_{n-1}² divides p_n");
        let fresh: Poly = fresh.iter().map(|c| c.residue()).collect();
        radical = mul_mod(&radical, &fresh);
        assert_ne!(radical[radical.len() - 1], 0);
        assert_eq!(polynomial_gcd(&radical, &derivative(&radical)), [1]);
        assert_eq!(radical.len() - 1, distinct, "depth {depth}");
        // C_{n+1} = 3C_n − 1 from C_0 = 1.
        assert_eq!(distinct, 3usize.pow(depth).div_ceil(2));
        previous = p;
    }
}

#[test]
fn neutral_tick_rotates_its_three_root_trees_into_each_other() {
    type C = [f64; 2];
    let mul = |a: C, b: C| [a[0] * b[0] - a[1] * b[1], a[0] * b[1] + a[1] * b[0]];
    let div = |a: C, b: C| {
        let norm = b[0] * b[0] + b[1] * b[1];
        let top = mul(a, [b[0], -b[1]]);
        [top[0] / norm, top[1] / norm]
    };
    let tick = |z: C| {
        let z2 = mul(z, z);
        let top = mul(z2, z);
        div(
            [2.0 * top[0] + 1.0, 2.0 * top[1]],
            [3.0 * z2[0], 3.0 * z2[1]],
        )
    };
    let gap = |a: C, b: C| (a[0] - b[0]).hypot(a[1] - b[1]);
    let w = [-0.5, 3f64.sqrt() / 2.0];
    // Each cube root r is reached from −r/2 as well as from itself.
    for r in [[1.0, 0.0], w, [w[0], -w[1]]] {
        assert!(gap(tick([-r[0] / 2.0, -r[1] / 2.0]), r) < 1e-14);
    }
    // N(ωz) = ωN(z).
    let z = [2.0, -1.0];
    assert!(gap(tick(mul(w, z)), mul(w, tick(z))) < 1e-14);
}
