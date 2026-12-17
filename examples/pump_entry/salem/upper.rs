//! Opposite sign of the reciprocal term: a double edge ends the delay line.
use super::{DUAL, FORWARD, Poly};
use morph::experimental::joining::plastic_return_next;

fn upper(m: usize) -> Poly {
    let mut p = vec![0; m + 4];
    for (i, (f, r)) in FORWARD.into_iter().zip(DUAL).enumerate() {
        p[m + i] += f;
        p[i] -= r;
    }
    p
}

// Directed Cartan entries on each edge are (-weight, -1).
fn neighbors(m: usize) -> Vec<Vec<(usize, i128)>> {
    let mut adj = vec![vec![]; m + 3];
    let mut edge = |i: usize, j: usize, weight| {
        adj[i].push((j, weight));
        adj[j].push((i, 1));
    };
    edge(0, 1, 1);
    let inner = if m == 1 { 2 } else { 1 };
    edge(1, 2, inner);
    edge(2, 3, inner);
    let mut parent = 1;
    for leaf in 4..m + 3 {
        edge(parent, leaf, if leaf == m + 2 { 2 } else { 1 });
        parent = leaf;
    }
    adj
}

#[test]
fn local_reflections_and_delayed_samples_agree_on_every_characteristic_coefficient() {
    assert_eq!(upper(0), [0, -1, -1, 0]); // grade 3, but not a monic cubic
    for m in 1..=30 {
        let p = upper(m);
        let rank = m + 3;
        let adj = neighbors(m);
        let mut traces = vec![0; rank + 1];
        for seed in 0..rank {
            let mut v = vec![0; rank];
            v[seed] = 1;
            for t in &mut traces[1..] {
                for (i, row) in adj.iter().enumerate() {
                    v[i] = row.iter().map(|&(j, w)| w * v[j]).sum::<i128>() - v[i];
                }
                *t += v[seed];
            }
            let mut h = vec![0; rank];
            h[seed] = 1;
            assert_eq!(plastic_return_next(&h).map(i128::from), Some(-p[seed]));
        }
        // Newton identities from the traces of actual reflection products.
        for k in 1..=rank {
            let sum: i128 = (1..=k).map(|j| traces[j] * p[rank - k + j]).sum();
            assert_eq!(sum + k as i128 * p[rank - k], 0, "m={m}, k={k}");
        }
        assert!(p.iter().eq(p.iter().rev()));
    }
}

// Exact division by a monic polynomial; a nonzero remainder is not a factor.
pub(super) fn quotient(a: &[i128], b: &[i128]) -> Option<Poly> {
    if a.len() < b.len() {
        return None;
    }
    let mut work = a.to_vec();
    for i in (b.len() - 1..a.len()).rev() {
        let c = work[i];
        for (j, &v) in b[..b.len() - 1].iter().rev().enumerate() {
            work[i - 1 - j] -= c * v;
        }
    }
    work[..b.len() - 1]
        .iter()
        .all(|&r| r == 0)
        .then(|| work.split_off(b.len() - 1))
}

#[test]
fn the_upper_factor_table_excludes_other_periodic_clocks() {
    // phi(d)^2 >= d/2 by the prime-power formula, so this search is exhaustive.
    let max_order = 2 * 33 * 33;
    let mut degree: Vec<_> = (0..=max_order).collect();
    for p in 2..=max_order {
        if degree[p] == p {
            for m in (p..=max_order).step_by(p) {
                degree[m] -= degree[m] / p;
            }
        }
    }
    let mut factors: Vec<(usize, Poly)> = Vec::new();
    for (d, &deg) in degree.iter().enumerate().skip(1) {
        if deg > 33 {
            continue;
        }
        let mut phi = vec![0; d + 1];
        phi[0] = -1;
        phi[d] = 1;
        for (j, prior) in &factors {
            if d.is_multiple_of(*j) {
                phi = quotient(&phi, prior).unwrap();
            }
        }
        assert_eq!(phi.len(), deg + 1);
        factors.push((d, phi));
    }
    for m in 1..=30 {
        let mut rest = upper(m);
        for (d, phi) in &factors {
            let expected = match d {
                2 => m % 2 == 0,
                8 => matches!(m, 7 | 15 | 23),
                12 => matches!(m, 10 | 22),
                18 => m == 14,
                30 => m == 21,
                _ => false,
            };
            let q = quotient(&rest, phi);
            assert_eq!(q.is_some(), expected, "delay {m}, order {d}");
            if let Some(q) = q {
                assert!(quotient(&q, phi).is_none());
                rest = q;
            }
        }
    }
}

#[test]
fn reversed_history_recovers_the_entering_sample_and_range_errors_refuse() {
    for m in 1..=30 {
        let mut h: Vec<i64> = (0..m + 3).map(|i| i * i - 7).collect();
        let first = h[0];
        let next = plastic_return_next(&h).unwrap();
        h.rotate_left(1);
        *h.last_mut().unwrap() = next;
        h.reverse();
        assert_eq!(plastic_return_next(&h), Some(first));
    }
    for n in 0..4 {
        assert_eq!(plastic_return_next(&[1; 3][..n]), None);
    }
    assert_eq!(plastic_return_next(&[i64::MAX; 4]), None);
    assert_eq!(plastic_return_next(&[i64::MIN; 4]), None);
    assert_eq!(
        plastic_return_next(&[i64::MAX, 0, i64::MAX, 0]),
        Some(i64::MAX)
    );
}

#[test]
fn plastic_and_golden_delays_share_five_explicit_factors() {
    // Coefficients in ascending order; the sign applies to the golden reversal.
    type FactorCase = (
        usize,
        usize,
        i128,
        &'static [i128],
        &'static [i128],
        &'static [i128],
    );
    let cases: &[FactorCase] = &[
        (
            7,
            5,
            -1,
            &[1, 0, -1, -1, -1, 0, 1],
            &[1, 0, 0, 0, 1],
            &[-1, 1],
        ),
        (4, 6, -1, &[1, -1, 0, -1, 0, -1, 1], &[1, 1], &[-1, 0, 1]),
        (
            3,
            8,
            -1,
            &[1, 0, -1, -2, -1, 0, 1],
            &[1],
            &[-1, 1, 0, -1, 1],
        ),
        (2, 5, 1, &[1, -1, -1, -1, 1], &[1, 1], &[1, 0, 0, 1]),
        (1, 2, 1, &[1, -1, -2, -1, 1], &[1], &[1]),
    ];
    for &(m, k, sign, factor, plastic_cofactor, golden_cofactor) in cases {
        let mut golden = [0; 11];
        for (i, c) in [-1, -1, 1].into_iter().enumerate() {
            golden[k + i] += c;
            golden[2 - i] += sign * c;
        }
        assert_eq!(
            quotient(&upper(m), factor).as_deref(),
            Some(plastic_cofactor)
        );
        assert_eq!(
            quotient(&golden[..k + 3], factor).as_deref(),
            Some(golden_cofactor)
        );
    }
}
