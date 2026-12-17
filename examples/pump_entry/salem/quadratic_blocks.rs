//! One marked plane, three quadratic algebras. No floating spectral basis.
use super::unity_lock::quotient;
use super::{
    Poly, apply, cartan, characteristic, coxeter, coxeter_element, det, product, scaled, trace,
};

fn orbit(mut v: Poly, steps: usize, mut step: impl FnMut(&[i128]) -> Poly) -> Vec<Poly> {
    let mut rows = vec![v.clone()];
    for _ in 0..steps {
        v = step(&v);
        rows.push(v.clone());
    }
    rows
}
fn unit(n: usize, j: usize) -> Poly {
    (0..n).map(|i| i128::from(i == j)).collect()
}

#[test]
fn quadratic_blocks_classify_rotation_shear_and_boost() {
    for (n, laps, t) in [(8, 10, -1), (9, 1, 2)] {
        let c = coxeter_element(&cartan(n));
        let mut v = unit(n, 3);
        if n == 9 {
            // Remove every factor except (x-1)^2, before taking a basis.
            let q = quotient(&coxeter(n), &[1, -2, 1]).unwrap();
            let powers = orbit(v, q.len() - 1, |v| apply(&c, v));
            v = (0..n)
                .map(|i| q.iter().zip(&powers).map(|(a, r)| a * r[i]).sum())
                .collect();
        }
        let states = orbit(v, 2, |v| (0..laps).fold(v.to_vec(), |a, _| apply(&c, &a)));
        let (a, b) = (&states[0], &states[1]);
        assert!((0..n).any(|i| (0..i).any(|j| a[i] * b[j] != a[j] * b[i])));
        assert!(
            states[2]
                .iter()
                .enumerate()
                .all(|(i, &x)| x == t * b[i] - a[i])
        );
        println!(
            "E{n}, {laps} lap(s): tick in (v,C^{laps}v) is [[0,-1],[1,{t}]], discriminant {}",
            t * t - 4
        );
    }
    let c = coxeter_element(&cartan(10));
    let p = characteristic(&c);
    assert_eq!(p, coxeter(10));
    let q = trace(&p);
    let d = q.len() - 1;
    assert_eq!(d, 5);
    // Q[t]/q uses ascending powers. Tick on (a,b) is (-b,a+t*b).
    let trace_step = |v: &[i128]| {
        let (a, b) = v.split_at(d);
        let mut out: Poly = b.iter().map(|x| -x).collect();
        out.extend((0..d).map(|i| a[i] + if i == 0 { 0 } else { b[i - 1] } - b[d - 1] * q[i]));
        out
    };
    // Match two full Krylov bases and their closing column. This supplies
    // the conjugacy over Q, not just matching characteristic polynomials.
    for rows in [
        orbit(unit(10, 0), 10, |v| apply(&c, v)),
        orbit(unit(10, 0), 10, trace_step),
    ] {
        assert_ne!(det(rows[..10].to_vec()), 0);
        for i in 0..10 {
            assert_eq!(rows.iter().zip(&p).map(|(v, k)| k * v[i]).sum::<i128>(), 0);
        }
    }
    assert!(scaled(&q, 2, 1) < 0 && scaled(&q, 3, 1) > 0); // choose the expanding real embedding
    // In the basis (1,z), twice the norm has Gram matrix [[2,t],[t,2]].
    // Each entry of MᵀGM−G has degree ≤3 in t. Four distinct roots
    // certify the polynomial identity even at the algebraic Salem trace.
    for t in [-1, 0, 2, 3] {
        let m = vec![vec![0, -1], vec![1, t]];
        let mt = vec![vec![0, 1], vec![-1, t]];
        let g = vec![vec![2, t], vec![t, 2]];
        assert_eq!(product(&mt, &product(&g, &m)), g);
    }
    println!(
        "E10, one lap: trace t in (2,3), q ascending {q:?}; [[0,-1],[1,t]] over Q(t). In (1,u=2z−t), norm is a²−(t²−4)b²; the three signs are negative, zero, positive for u²."
    );
}

#[test]
fn marked_cusp_reversal_can_leave_the_integer_lattice() {
    use super::{NULL_ROOT, dot};

    let gram = cartan(10);
    let c = coxeter_element(&gram);
    let next = |v: &[i128]| apply(&c, v);
    let prev = |v: &[i128]| {
        let mut x = v.to_vec();
        for (i, row) in gram.iter().enumerate() {
            x[i] -= dot(row, &x);
        }
        x
    };
    let delta = NULL_ROOT.to_vec();
    let past = prev(&delta);
    let future = next(&delta);
    let moved: Poly = (0..10)
        .map(|i| -past[i] + 2 * (delta[i] + future[i]))
        .collect();
    assert_eq!(dot(&moved, &apply(&gram, &moved)), 0);
    assert_eq!(det(orbit(delta.clone(), 9, next)).abs(), 1);

    // Express δ in the forward basis by Cramer's rule, then apply the
    // same coefficients to the backward orbit before cancelling factors.
    let image = |mark: Poly| {
        let mut forward = orbit(mark.clone(), 9, next);
        let backward = orbit(mark, 9, prev);
        let denominator = det(forward.clone());
        assert_ne!(denominator, 0);
        let mut probe = delta.clone();
        let mut numerator = [0; 10];
        for i in 0..10 {
            std::mem::swap(&mut forward[i], &mut probe);
            let weight = det(forward.clone());
            std::mem::swap(&mut forward[i], &mut probe);
            for (x, y) in numerator.iter_mut().zip(&backward[i]) {
                *x += weight * y;
            }
        }
        (numerator, denominator)
    };
    let (x, d) = image(future.clone());
    assert!(x.into_iter().zip(next(&future)).all(|(a, b)| a == d * b));
    let (x, d) = image(moved);
    assert!(x.iter().any(|a| a % d != 0));
}
