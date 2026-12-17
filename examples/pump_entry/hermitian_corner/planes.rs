//! Five calibrated poses of the marked tick choose the missing half of a blind
//! ordinary scan. Doubled Wilson coordinates; `N` is a pose's doubled square.
use super::bridge::{gamma, phi, right, tick};
use super::{Oct, add, basis, contains, dot, unit, wilson_roots};

/// A lattice vector whose Hopf label sums to zero: `e₂ + e₃ − e₄ − e₅`.
const CONTROL: Oct = [0, 0, 2, 2, -2, -2, 0, 0];

type Mat = [[i64; 8]; 8];

fn apply(m: &Mat, x: &Oct) -> Oct {
    std::array::from_fn(|i| m[i].iter().zip(x).map(|(a, b)| a * b).sum())
}

fn compose(a: &Mat, b: &Mat) -> Mat {
    std::array::from_fn(|i| std::array::from_fn(|j| (0..8).map(|k| a[i][k] * b[k][j]).sum()))
}

fn combine(p: i64, a: &Mat, q: i64, b: &Mat) -> Mat {
    std::array::from_fn(|i| std::array::from_fn(|j| p * a[i][j] + q * b[i][j]))
}

fn transpose(m: &Mat) -> Mat {
    std::array::from_fn(|i| std::array::from_fn(|j| m[j][i]))
}

fn columns(f: impl Fn(Oct) -> Oct) -> Mat {
    transpose(&std::array::from_fn(|j| f(unit(j))))
}

const I: Mat = {
    let mut m = [[0; 8]; 8];
    let mut i = 0;
    while i < 8 {
        m[i][i] = 1;
        i += 1;
    }
    m
};

/// `N` times the projector onto the first four calibrated directions `x, Ax, Bx, Jx`.
fn plane(x: Oct) -> Mat {
    let frame = [x, right(1, x), right(2, x), right(1, right(2, x))];
    std::array::from_fn(|i| std::array::from_fn(|j| frame.iter().map(|w| w[i] * w[j]).sum()))
}

/// `N` times the Hopf label: `⟨x, Γ_j x⟩` for `j = 3, …, 7`.
fn label(x: Oct) -> [i64; 5] {
    std::array::from_fn(|j| dot(&x, &gamma(j + 3, x)))
}

/// `C⁻¹ = −C¹⁴`, since `C¹⁵ = −I`.
fn back(x: Oct) -> Oct {
    (0..14).fold(x, |y, _| tick(y)).map(|a| -a)
}

/// The current pose and the four before it.
fn history(x: Oct) -> [Oct; 5] {
    let mut pose = x;
    std::array::from_fn(|_| {
        let now = pose;
        pose = back(pose);
        now
    })
}

/// Rows `P_kᵀm` of the ordinary right scan with letters `e₁, e₂, e_c`.
fn scan(c: usize, m: Oct) -> [Oct; 8] {
    let mut rows = [[0; 8]; 8];
    for j in 0..8 {
        let mut x = unit(j);
        rows[0][j] = dot(&x, &m);
        for (row, letter) in rows[1..].iter_mut().zip([1, 2, 1, c, 1, 2, 1]) {
            x = right(letter, x);
            row[j] = dot(&x, &m);
        }
    }
    rows
}

fn gram(rows: &[Oct; 8]) -> Mat {
    std::array::from_fn(|i| std::array::from_fn(|j| rows.iter().map(|r| r[i] * r[j]).sum()))
}

fn planes_sum(x: Oct) -> Mat {
    history(x)
        .map(plane)
        .iter()
        .fold([[0; 8]; 8], |s, p| combine(1, &s, 1, p))
}

/// `𝒮 = Γ₃ + ⋯ + Γ₇`.
fn spin() -> Mat {
    (3..=7).fold([[0; 8]; 8], |s, j| {
        combine(1, &s, 1, &columns(|x| gamma(j, x)))
    })
}

/// The pole of a root: its one nonzero label axis and sign.
fn pole(x: Oct) -> (usize, i64) {
    let z = label(x);
    let axes: Vec<usize> = (0..5).filter(|&j| z[j] != 0).collect();
    assert_eq!(axes.len(), 1);
    let sigma = z[axes[0]] / 8;
    assert_eq!(sigma.abs(), 1);
    (axes[0] + 3, sigma)
}

/// `2ΣP − 5I = τ₀𝒮`; at a pole `F = ΣP − 2I` is `Φ` or `I − Φ`, and the
/// symmetric `k`-plane correction obeys `F_k² − F_k = (k/4)I`, while the one-way
/// map with the same first action is idempotent.
#[test]
fn five_remembered_planes_give_the_golden_operator() {
    let spin = spin();
    let l = basis();
    let roots = wilson_roots();
    assert_eq!(roots.len(), 240);
    for x in roots {
        let n = dot(&x, &x);
        assert_eq!(n, 8);
        assert!(contains(&l, 1, &x));
        assert_eq!(tick(back(x)), x);
        let (_, sigma) = pole(x);
        let tau: i64 = label(x).iter().sum();
        let sum = planes_sum(x);
        assert_eq!(combine(2, &sum, -5 * n, &I), combine(tau, &spin, 0, &I));
        // 2N·F = N(I ± 𝒮), and on L it is N·Φ or N(I − Φ).
        let f = combine(2, &sum, -4 * n, &I);
        assert_eq!(f, combine(n, &I, n * sigma, &spin));
        assert_eq!(
            compose(&f, &f),
            combine(2 * n, &f, 4 * n * n, &I),
            "F² = F + I"
        );
        for y in l {
            let golden = if sigma == 1 {
                phi(y)
            } else {
                add(&y, &phi(y).map(|a| -a))
            };
            assert_eq!(
                apply(&combine(1, &sum, -2 * n, &I), &y),
                golden.map(|a| n * a)
            );
        }
        // With N = 8: 16F_k = 2M₀ + Σ(2M_i − 8I); 1024E_k = 128M₀ + (8I − M₀)(16F_k)M₀.
        let planes = history(x).map(plane);
        let mut part = combine(2, &planes[0], 0, &I);
        for (k, p) in (1..).zip(&planes[1..]) {
            part = combine(1, &part, 1, &combine(2, p, -8, &I));
            assert_eq!(
                combine(1, &compose(&part, &part), -16, &part),
                combine(64 * k, &I, 0, &I)
            );
            let cross = compose(&compose(&combine(8, &I, -1, &planes[0]), &part), &planes[0]);
            let one = combine(128, &planes[0], 1, &cross);
            assert_eq!(
                combine(1, &one, 1, &transpose(&cross)),
                combine(64, &part, 0, &I)
            );
            assert_eq!(compose(&one, &one), combine(1024, &one, 0, &I));
            assert_eq!(apply(&one, &x), apply(&part, &x).map(|a| 64 * a));
        }
    }
}

/// `u = (F − I)x` is a root over the opposite label. Keeping rows 0–3 and
/// reading rows 4–7 with `u`, or reading `Fx` throughout, is orthogonal; the
/// frozen recurrence `Fʳx = f_{r+1}x + f_r u` reads `TᵀT = N_r I + N_rν_rΓ_c`.
#[test]
fn the_planes_repair_every_blind_root_once() {
    let roots = wilson_roots();
    for &x in &roots {
        let (c, sigma) = pole(x);
        let theta = columns(|y| gamma(c, y));
        let sum = planes_sum(x);
        let golden = |y: Oct| -> Oct {
            apply(&combine(1, &sum, -16, &I), &y).map(|a| {
                assert_eq!(a % 8, 0);
                a / 8
            })
        };
        let fx = golden(x);
        let u = add(&fx, &x.map(|a| -a));
        assert!(roots.contains(&u));
        assert_eq!(label(u), label(x).map(|a| -a));
        assert_eq!(dot(&x, &u), 0);

        let blind = scan(c, x);
        assert_eq!(gram(&blind), combine(2, &plane(x), 0, &I));
        assert!(blind.iter().all(|row| dot(row, &u) == 0));
        let mut switched = blind;
        switched[4..].copy_from_slice(&scan(c, u)[4..]);
        assert_eq!(gram(&switched), combine(8, &I, 0, &I));
        assert_eq!(gram(&scan(c, fx)), combine(16, &I, 0, &I));

        let (mut y, mut f) = (x, (0, 1));
        for _ in 0..10 {
            let (fr, fnext) = f;
            assert_eq!(y, add(&x.map(|a| fnext * a), &u.map(|a| fr * a)));
            assert_eq!(
                gram(&scan(c, y)),
                combine(
                    8 * (fnext * fnext + fr * fr),
                    &I,
                    8 * sigma * (fnext * fnext - fr * fr),
                    &theta
                )
            );
            y = golden(y);
            f = (fnext, fr + fnext);
        }
    }
}

/// With letters `e₁, e₂, e₄`, `−⟨m₀, m₅⟩` at the five poses reads the label in
/// clock order but not its quaternion phase; the forty readings sum to
/// `N(5I + τ₀Γ₄)`, so unit noise costs `40/(25 − τ₀²)` in total.
#[test]
fn five_poses_read_the_label_and_set_the_noise() {
    let theta = columns(|y| gamma(4, y));
    assert_eq!((0..8).map(|i| theta[i][i]).sum::<i64>(), 0);
    let spin = spin();
    let correlations = |x: Oct| {
        history(x).map(|m| {
            let rows = scan(4, m);
            -dot(&rows[0], &rows[5])
        })
    };
    let roots = wilson_roots();
    for &x in &roots {
        let z = label(x);
        // Axes 4, 6, 3, 5, 7: the inverse tick moves the read axis by π = (3 5 7 4 6).
        assert_eq!(correlations(x), [z[1], z[3], z[0], z[2], z[4]]);
        let a = right(1, x);
        assert_ne!(a, x);
        assert_eq!(correlations(a), correlations(x));
        // Four orthogonal poses and one blind one.
        let read = correlations(x);
        assert_eq!(read.iter().filter(|&&r| r == 0).count(), 4);
    }
    // Every root, a generic lattice vector, and one whose label sums to zero.
    let generic = add(&basis()[0], &basis()[3].map(|a| 3 * a));
    let level = CONTROL;
    assert!(contains(&basis(), 1, &level));
    assert_eq!(label(level).iter().sum::<i64>(), 0);
    for x in roots.iter().copied().chain([generic, level]) {
        let n = dot(&x, &x);
        let t: i64 = label(x).iter().sum();
        let total = history(x)
            .map(|m| gram(&scan(4, m)))
            .iter()
            .fold([[0; 8]; 8], |s, g| combine(1, &s, 1, g));
        assert_eq!(total, combine(5 * n, &I, t, &theta));
        assert_eq!(
            compose(&total, &combine(5 * n, &I, -t, &theta)),
            combine(25 * n * n - t * t, &I, 0, &I)
        );
        // The projector sum keeps the golden split only through τ₀.
        assert_eq!(
            combine(2, &planes_sum(x), -5 * n, &I),
            combine(t, &spin, 0, &I)
        );
    }
}
