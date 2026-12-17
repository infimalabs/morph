//! Each probe reflects the original pair, never the previous output.
use super::{ONE, Q, ZERO, bar, mul, norm, tap};
use crate::determinant_in_place as det;
use std::array::from_fn;

type Pair = [Q; 2];
const I: Q = [0, 1, 0, 0];
const J: Q = [0, 0, 1, 0];
const K: Q = [0, 0, 0, 1];
const ROOTS: [Pair; 5] = [
    [J, ONE],
    [ONE, [-1, 0, 0, 0]],
    [K, K],
    [[0, 0, 1, -1], ZERO],
    [ONE, I],
];

fn inner([p, q]: Pair, [s, t]: Pair) -> Q {
    let a = mul(bar(p), s);
    let b = mul(bar(q), t);
    from_fn(|i| a[i] + b[i])
}

fn reflect(x: Pair, r: Pair) -> Pair {
    assert_eq!(inner(r, r)[0], 2);
    let a = inner(r, x)[0];
    from_fn(|i| from_fn(|j| x[i][j] - a * r[i][j]))
}

// Apply xx* to r from just the reading and the known squared norm.
fn apply((w, h): (Q, i128), n: i128, [p, q]: Pair) -> Pair {
    let top = mul(w, q);
    let bottom = mul(bar(w), p);
    [
        from_fn(|j| ((n + h) * p[j] + top[j]) / 2),
        from_fn(|j| ((n - h) * q[j] + bottom[j]) / 2),
    ]
}

#[test]
fn hopf_changed_reading_recovers_a_real_line_not_a_quaternion_line() {
    let r = ROOTS[0];
    let x = [[1, 2, 1, 0], [0, 0, 3, 4]];
    let n = inner(x, x)[0];
    let read = |[p, q]: Pair| tap(p, q);
    let original = read(x);
    let changed = read(reflect(x, r));
    assert_ne!(original, changed);
    let before = apply(original, n, r);
    let after = apply(changed, n, r);
    let delta = from_fn(|i| from_fn(|j| before[i][j] - after[i][j]));
    let recovered = apply(original, n, delta);
    let h = inner(r, x);
    let scale = h[0] * (2 * n - norm(h));
    assert_ne!(scale, 0);
    assert_eq!(recovered, x.map(|p| p.map(|v| scale * v)));
    let opposite = x.map(|p| p.map(|v| -v));
    assert_eq!(
        (read(opposite), read(reflect(opposite, r))),
        (original, changed)
    );

    let orthogonal = x.map(|p| mul(p, I));
    assert_eq!(read(orthogonal), original);
    assert_eq!(reflect(orthogonal, r), orthogonal);
    let on_line = r.map(|p| mul(p, [1, 1, 0, 0]));
    let moved = reflect(on_line, r);
    assert_ne!(moved, on_line);
    assert_eq!(read(moved), read(on_line));
}

#[test]
fn hopf_three_adaptive_normals_break_a_two_probe_tie_even_at_a_pole() {
    let probes = [ONE, I, J].map(|u| [u, ONE]);
    let readings = |p| {
        probes.map(|r| {
            let [s, t] = reflect([p, ZERO], r);
            tap(s, t)
        })
    };
    let pole = tap(K, ZERO);
    assert_eq!(readings(K), [pole; 3]);
    assert_eq!(readings(J), [pole, pole, tap(ZERO, ONE)]);
}

#[test]
fn hopf_five_fixed_roots_cover_lines_containing_a_probe() {
    // Units u on rH satisfy Re((r*s)*u)=0 for each other, off-line s.
    let ranks = ROOTS.map(|r| {
        let mut rows = [ZERO; 4];
        let mut n = 0;
        for s in ROOTS {
            if s != r {
                let row = inner(r, s);
                assert!(norm(row) < 4);
                rows[n] = row;
                n += 1;
            }
        }
        let mut square = rows;
        if det(&mut square).unwrap() != 0 {
            return 4;
        }
        // A rank-three row span can be completed by some coordinate axis.
        for i in 0..4 {
            for axis in [ONE, I, J, K] {
                let mut minor = rows;
                minor[i] = axis;
                if det(&mut minor).unwrap() != 0 {
                    return 3;
                }
            }
        }
        panic!("two independent phases survive on {r:?}");
    });
    assert_eq!(ranks, [3, 3, 3, 3, 4]);
}

#[test]
fn hopf_projected_frames_bound_the_fixed_menu_away_from_blindness() {
    let a = [I, ZERO];
    let b = [ZERO, J];
    let t = [[1, 0, -1, -1], [1, -1, 0, 1]];
    for x in [a, b, t] {
        assert!(ROOTS.iter().all(|&r| inner(r, x)[0] == 0));
    }
    assert_eq!(inner(a, b), ZERO);
    assert_eq!(inner(t, t)[0], 6);
    assert_eq!(inner(a, t), [0, -1, -1, 1]);
    assert_eq!(inner(b, t), [0, -1, -1, -1]);

    // The projection rows on rH are r*s / 2 after normalizing both roots.
    // Their Gram matrix below is scaled by four, its determinant by 64.
    let chain = [2, 3, 0, 1, 4].map(|i| ROOTS[i]);
    for (i, r) in chain.into_iter().enumerate() {
        for (j, s) in chain.into_iter().enumerate() {
            let row = inner(r, s);
            assert_eq!(row[0].abs(), 2_usize.saturating_sub(i.abs_diff(j)) as i128);
            if i != j {
                assert!(norm(row) <= 2);
            }
        }
        assert!((0..5).filter(|&skip| skip != i).any(|skip| {
            let mut others = (0..5).filter(|&j| j != i && j != skip);
            let rows: [Q; 3] = from_fn(|_| inner(r, chain[others.next().unwrap()]));
            let mut gram = rows.map(|u| rows.map(|v| mul(bar(u), v)[0]));
            gram[0][0] + gram[1][1] + gram[2][2] == 6 && det(&mut gram).unwrap() >= 4
        }));
    }
}

#[test]
fn hopf_five_fixed_roots_recover_the_common_kernel_by_quadratic_readings() {
    let mut gram = ROOTS.map(|r| ROOTS.map(|s| inner(r, s)[0]));
    assert_eq!(det(&mut gram), Some(6));
    // Independent kernel coordinates a,b,t occur at p_i, q_j, p_real.
    let read = |a, b, t: i128| {
        let p = [t, a, -t, -t];
        let q = [t, -t, b, t];
        for r in ROOTS {
            assert_eq!(reflect([p, q], r), [p, q]);
        }
        let [w, x, y, z] = mul(p, bar(q));
        [norm(p), norm(q), w, x, y, z]
    };
    let a = read(1, 0, 0);
    let b = read(0, 1, 0);
    let t = read(0, 0, 1);
    let cross = |sum: [i128; 6], x: [i128; 6], y: [i128; 6]| from_fn(|i| sum[i] - x[i] - y[i]);
    let mut coefficients = [
        a,
        b,
        t,
        cross(read(1, 1, 0), a, b),
        cross(read(1, 0, 1), a, t),
        cross(read(0, 1, 1), b, t),
    ];
    assert_eq!(det(&mut coefficients).unwrap().abs(), 8);
}

#[test]
fn hopf_near_blind_probe_and_fixed_menu() {
    // Each input represents its unit direction. Scale squared chords by
    // m*n: the unnormalized readings have lengths m and n, respectively.
    fn chords(x: Pair, y: Pair) -> [i128; 6] {
        let (m, n) = (inner(x, x)[0], inner(y, y)[0]);
        from_fn(|i| {
            let read = |z| {
                let [p, q] = if i == 0 { z } else { reflect(z, ROOTS[i - 1]) };
                tap(p, q)
            };
            let (w, h) = read(x);
            let (v, k) = read(y);
            let dot = w.into_iter().zip(v).map(|(a, b)| a * b).sum::<i128>() + h * k;
            2 * (m * n - dot)
        })
    }

    for n in [1, 10, 1000] {
        let x = [[0, n, 1, 0], ZERO];
        let y = [[0, 0, 1, n], ZERO];
        let square = n * n;
        for z in [x, y] {
            let [p, q] = reflect(z, ROOTS[0]);
            assert_ne!(tap(p, q), tap(z[0], z[1]));
        }
        assert_eq!(
            chords(x, y),
            [0, 8 * square, 0, 4 * square * (square + 1), 0, 0]
        );
    }

    // Orthogonal pole inputs with worst possible separation on that pole.
    let x = [I, ZERO];
    let y = [[1, 0, 1, 1], ZERO];
    assert_eq!(inner(x, y)[0], 0);
    assert_eq!(chords(x, y), [0, 4, 4, 4, 0, 4]);
}
