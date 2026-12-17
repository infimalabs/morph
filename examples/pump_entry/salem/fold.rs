use super::unity_lock::quotient;
use super::{DUAL, FORWARD, cartan, coxeter_element, product};
use std::collections::{BTreeMap, BTreeSet};

#[path = "../coherence.rs"]
mod coherence;
#[path = "../orbit_fold.rs"]
mod orbit;
#[path = "../two_paths.rs"]
mod two_paths;
#[path = "../witting_fold.rs"]
mod witting;

type Root = [i128; 8];

fn dot(a: &[i128], b: &Root) -> i128 {
    a.iter().zip(b).map(|(x, y)| x * y).sum()
}

fn apply(m: &[Vec<i128>], r: &Root) -> Root {
    std::array::from_fn(|i| dot(&m[i], r))
}

fn witting_ray(c5: &[Vec<i128>], r: &Root) -> Root {
    let mut v = *r;
    let mut least = v;
    for _ in 0..6 {
        v = apply(c5, &v);
        least = least.min(v);
    }
    assert_eq!(v, *r);
    least
}

#[test]
fn witting_and_hessian_complex_exponents() {
    // The forward third turn acts by ω = exp(2πi/3) at either rank.
    for (rank, period, expected) in [(8, 30, &[1, 7, 13, 19][..]), (6, 12, &[1, 4, 7][..])] {
        let j_power = period / 3;
        let c = coxeter_element(&cartan(rank));
        let identity: Vec<Vec<i128>> = (0..rank)
            .map(|i| (0..rank).map(|j| i128::from(i == j)).collect())
            .collect();
        let mut powers = vec![identity.clone()];
        for t in 0..period {
            powers.push(product(&powers[t], &c));
        }
        assert_eq!(powers[period], identity);
        let j = &powers[j_power];
        let j2 = &powers[period - j_power];
        assert_ne!(j2, &identity);
        for i in 0..rank {
            for l in 0..rank {
                assert_eq!(j[i][l] + j2[i][l] + identity[i][l], 0);
            }
        }
        // For complex structure I=(2J+1)/√3, the complex trace of B is
        // (tr_R B − i tr_R(IB))/2. Fourier inversion gives each multiplicity.
        let trace = |t: usize| (0..rank).map(|i| powers[t % period][i][i]).sum::<i128>() as f64;
        for k in 0..period {
            let (mut re, mut im) = (0., 0.);
            for t in 0..period {
                let a = trace(t) / 2.;
                let b = -(trace(t + j_power) + a) / 3_f64.sqrt();
                let (s, h) = (std::f64::consts::TAU * (k * t) as f64 / period as f64).sin_cos();
                re += a * h + b * s;
                im += b * h - a * s;
            }
            assert!(
                (re / period as f64 - f64::from(u8::from(expected.contains(&k)))).abs() < 1e-12
            );
            assert!((im / period as f64).abs() < 1e-12);
        }
    }
}

#[test]
fn e8_folds_into_two_paired_600_cell_shells() {
    let g = cartan(8);
    let c = coxeter_element(&g);
    let c3 = product(&product(&c, &c), &c);
    let u = product(&c3, &c3);
    let u2 = product(&u, &u);
    let u4 = product(&u2, &u2);
    let identity = product(&u4, &u);
    let k: Vec<Vec<_>> = u
        .iter()
        .zip(&u4)
        .map(|(a, b)| a.iter().zip(b).map(|(x, y)| x + y).collect())
        .collect();
    let k2 = product(&k, &k);
    let gk = product(&g, &k);
    for i in 0..8 {
        for j in 0..8 {
            assert_eq!(identity[i][j], i128::from(i == j));
            assert_eq!(k2[i][j] + k[i][j], identity[i][j]);
            assert_eq!(gk[i][j], gk[j][i]);
        }
    }
    two_paths::check(&k, &c, &g);

    let roots = root_system(&g);
    assert_eq!(roots.len(), 240);
    let data: Vec<_> = roots
        .iter()
        .map(|r| {
            let gr: Root = std::array::from_fn(|i| dot(&g[i], r));
            let gkr: Root = std::array::from_fn(|i| dot(&gk[i], r));
            let d = dot(&gkr, r);
            assert_eq!(dot(&gr, r), 2);
            assert!(matches!(d, -2 | 0));
            let partner = std::array::from_fn(|i| dot(&k[i], r) + if d == -2 { r[i] } else { 0 });
            assert!(roots.contains(&partner));
            (r, gr, gkr, d)
        })
        .collect();
    assert_eq!(data.iter().filter(|x| x.3 == 0).count(), 120);
    let labels: std::collections::BTreeMap<Root, i128> =
        data.iter().map(|&(r, _, _, label)| (*r, label)).collect();
    let mut unseen = roots.clone();
    let mut cycles = [0; 2];
    while let Some(&start) = unseen.first() {
        let mut v = start;
        let label = labels[&v];
        for _ in 0..30 {
            assert!(unseen.remove(&v));
            assert_eq!(labels[&v], label);
            v = std::array::from_fn(|i| dot(&c[i], &v));
        }
        assert_eq!(v, start);
        cycles[usize::from(label == 0)] += 1;
    }
    assert_eq!(cycles, [4, 4]);
    let mut mirrors = 0;
    for (r, gr, _, _) in &data {
        // r and −r determine the same reflection.
        if **r < [0; 8] {
            continue;
        }
        mirrors += 1;
        let mut flips = [0; 2];
        for (v, _, _, label) in &data {
            let t = dot(gr, v);
            let reflected = std::array::from_fn(|i| v[i] - t * r[i]);
            if labels[&reflected] != *label {
                flips[usize::from(*label == 0)] += 1;
            }
        }
        assert_eq!(flips, [24, 24]);
    }
    assert_eq!(mirrors, 120);
    let c5 = product(&c3, &product(&c, &c));
    witting::check(&roots, &c5, &k, &g);

    // Classify every within-shell angle exactly. Compare 2 cos(angle) to a+bφ
    // by multiplying by d+2φ (√5 times the common squared radius).
    let angles = [
        (-2, 0),
        (0, -1),
        (-1, 0),
        (1, -1),
        (0, 0),
        (-1, 1),
        (1, 0),
        (0, 1),
        (2, 0),
    ];
    for (_, gr, gkr, d) in &data {
        let mut bins = [0; 9];
        for (s, _, _, _) in data.iter().filter(|x| x.3 == *d) {
            let value = (2 * dot(gkr, s), 2 * dot(gr, s));
            let i = angles
                .iter()
                .position(|(a, b)| value == (a * d + 2 * b, 2 * a + (d + 2) * b))
                .unwrap();
            bins[i] += 1;
        }
        assert_eq!(bins, [1, 12, 20, 12, 30, 12, 20, 12, 1]);
    }
}

/// Every root of a simply laced Cartan matrix, in simple-root coordinates,
/// generated by simple reflections rather than assumed coordinates.
fn root_system(g: &[Vec<i128>]) -> BTreeSet<Root> {
    let seed: Root = [1, 0, 0, 0, 0, 0, 0, 0];
    let mut roots = BTreeSet::from([seed]);
    let mut todo = vec![seed];
    while let Some(r) = todo.pop() {
        for (i, row) in g.iter().enumerate() {
            let mut s = r;
            s[i] -= dot(row, &r);
            if roots.insert(s) {
                todo.push(s);
            }
        }
    }
    roots
}

#[test]
fn forty_witting_rays_advance_alone_but_cannot_read_a_sign() {
    let g = cartan(8);
    let c = coxeter_element(&g);
    let roots = root_system(&g);
    // C⁵ has order six: its orbit of a root is the root's Witting phase hexagon.
    let c5 = (1..5).fold(c.clone(), |m, _| product(&m, &c));
    let ray = |r: &Root| witting_ray(&c5, r);
    let rays: BTreeSet<Root> = roots.iter().map(ray).collect();
    assert_eq!(rays.len(), 40);
    // One canonical representative per ray: a 40-state table, no phase kept.
    let table: BTreeMap<Root, Root> = rays.iter().map(|r| (*r, ray(&apply(&c, r)))).collect();
    let height = |v: &Root| v.iter().sum::<i128>();
    for r in &roots {
        // C commutes with C⁵, so every phased start descends to the same row.
        assert_eq!(ray(&apply(&c, r)), table[&ray(r)]);
        let (mut s, mut v) = (ray(r), *r);
        for step in 1..=30 {
            s = table[&s];
            v = apply(&c, &v);
            assert_eq!(s == ray(r), step % 5 == 0, "ray period five");
            assert_eq!(v == *r, step == 30, "root period thirty");
        }
        // −r = C¹⁵r lies on the same ray, so the two ray tapes agree forever;
        // the signed height read separates them at once.
        let opposite = r.map(|x| -x);
        assert_eq!(ray(&opposite), ray(r));
        assert_ne!(height(r), 0);
        assert_eq!(height(&opposite), -height(r));
    }
}

#[test]
fn paired_roots_recombine_with_a_relative_phase() {
    // In the equal-length orthogonal basis (r, Kr), K²r = r − Kr.
    let numerator = [[1, 2], [2, -1]]; // 2K + I
    for input in 0..2 {
        for output in 0..2 {
            let identity = i32::from(input == output);
            let twice: i32 = (0..2)
                .map(|j| numerator[output][j] * numerator[j][input])
                .sum();
            assert_eq!(twice, 5 * identity); // exact signed two-pass recovery
            let j = f64::from(numerator[output][input]) / 5.0_f64.sqrt();
            let p = (f64::from(identity) + j) / 2.0;
            let q = f64::from(identity) - p;
            for ((re, im), transfer) in [((1.0, 0.0), 0.0), ((0.0, 1.0), 0.4), ((-1.0, 0.0), 0.8)] {
                let expected = if input == output {
                    1.0 - transfer
                } else {
                    transfer
                };
                for (c, s) in [(1.0, 0.0), (0.0, 1.0)] {
                    // Apply the common phase to both arms before adding amplitudes.
                    let real = c * p + (c * re - s * im) * q;
                    let imag = s * p + (s * re + c * im) * q;
                    assert!((real * real + imag * imag - expected).abs() < 1e-14);
                }
            }
        }
    }
}

#[test]
fn ten_beats_read_negative_inverse_golden_and_five_beats_its_square() {
    type Matrix = Vec<Vec<i128>>;
    let combine = |a: &Matrix, b: &Matrix, s: i128| -> Matrix {
        a.iter()
            .zip(b)
            .map(|(x, y)| x.iter().zip(y).map(|(p, q)| p + s * q).collect())
            .collect()
    };
    let trace = |m: &Matrix| (0..8).map(|i| m[i][i]).sum::<i128>();
    let identity: Matrix = (0..8)
        .map(|i| (0..8).map(|j| i128::from(i == j)).collect())
        .collect();
    let zero = vec![vec![0; 8]; 8];
    let c = coxeter_element(&cartan(8));
    // The ten-beat T = C³ reverses every direction after five beats, so
    // T⁻¹ = −T⁴ and the five-beat U = T² = C⁶ has U⁻¹ = T⁸.
    let t = product(&product(&c, &c), &c);
    let t2 = product(&t, &t);
    let t4 = product(&t2, &t2);
    assert_eq!(product(&t4, &t), combine(&zero, &identity, -1));
    let ten = combine(&t, &t4, -1);
    let five = combine(&t2, &product(&t4, &t4), 1);
    // L = T + T⁻¹ satisfies L² = L + I: eigenvalues φ and −1/φ.
    assert_eq!(product(&ten, &ten), combine(&ten, &identity, 1));
    // Doubling: K = U + U⁻¹ = L² − 2I = L − I, so K² + K = I with
    // eigenvalues 1/φ and −φ, each mode shifted down by one.
    assert_eq!(five, combine(&ten, &identity, -1));
    assert_eq!(combine(&product(&five, &five), &five, 1), identity);
    // The traces give the multiplicities: 4φ + 4(−1/φ) = 4 and
    // 4/φ + 4(−φ) = −4, while tr T and tr U are twice μ(10) and μ(5).
    assert_eq!([t, ten, t2, five].map(|m| trace(&m)), [2, 4, -2, -4]);

    // A tenth-root mode is never on the one-tick clock: Φ₁₀ divides no
    // x^(n−2)F + R, while Φ₅ divides it exactly when n ≡ 4 (mod 5). Modulo
    // Φ₁₀ or Φ₅, x¹⁰ ≡ 1, so ten consecutive ranks decide every rank.
    let (phi5, phi10) = ([1, 1, 1, 1, 1], [1, -1, 1, -1, 1]);
    for n in 3..13 {
        let mut blend = vec![0; n + 2];
        for (i, (f, r)) in FORWARD.iter().zip(DUAL).enumerate() {
            blend[n - 2 + i] += f;
            blend[i] += r;
        }
        assert_eq!(quotient(&blend, &phi10), None, "E_{n}");
        assert_eq!(quotient(&blend, &phi5).is_some(), n % 5 == 4, "E_{n}");
    }
}
