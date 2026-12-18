//! Quantized reports from calibrated orthonormal row pairs.
use super::{EIGHT_FORMS, PhaseForm, hermitian_row, rank_mod_101, resilient_phase_bank};
use morph::determinant_in_place as det;
use std::f64::consts::TAU;

const SURVIVORS: usize = 8;
const COVER_DEN: i128 = 450; // common denominator of the normalized fixture rows
const PROJECTOR_INV_BOUND: i128 = 1 << 20;
const DET_INV_BOUND: i128 = 1 << 19;
const ANTIPODAL_INV_RADIUS: i128 = 16;
const ERROR_DEN: i128 = 1 << 24;

pub(super) fn survivors() -> impl Iterator<Item = [usize; SURVIVORS]> {
    (0..10).flat_map(|i| {
        (i + 1..10).map(move |j| {
            let mut kept = (0..10).filter(|&k| k != i && k != j);
            std::array::from_fn(|_| kept.next().unwrap())
        })
    })
}

type Point = [f64; 6];

fn rows(c: PhaseForm) -> [[i128; 6]; 2] {
    let row = |j: usize, imag| {
        let ((re, im), odd) = (c[j / 2], !j.is_multiple_of(2));
        i128::from(match (imag, odd) {
            (false, false) | (true, true) => re,
            (false, true) => -im,
            (true, false) => im,
        })
    };
    [false, true].map(|imag| std::array::from_fn(|j| row(j, imag)))
}

fn norm_sq(c: PhaseForm) -> i128 {
    c.into_iter()
        .map(|(a, b)| i128::from(a).pow(2) + i128::from(b).pow(2))
        .sum()
}

pub(super) fn calibrated(c: PhaseForm) -> [Point; 2] {
    let scale = (norm_sq(c) as f64).sqrt().recip();
    rows(c).map(|row| row.map(|v| v as f64 * scale))
}

fn gram_entry(c: PhaseForm, d: PhaseForm) -> i128 {
    let [r, s] = rows(c);
    let [t, _] = rows(d);
    let [re, im] = [r, s].map(|row| row.into_iter().zip(t).map(|(a, b)| a * b).sum::<i128>());
    re * re + im * im
}

// For G = D^-1 K D^-1, D_ii = norm(c_i)^2, trace(G^-1) is the
// weighted cofactor sum divided by det(K), without fraction elimination.
fn inverse_trace<const N: usize>(m: [[i128; N]; N], weights: [i128; N]) -> (i128, i128) {
    let mut full = m;
    let determinant = det(&mut full).unwrap();
    assert!(determinant > 0);
    let sum = (0..N)
        .map(|k| {
            let mut minor = m;
            for row in &mut minor {
                row[k] = 0;
            }
            minor[k] = [0; N];
            minor[k][k] = 1;
            weights[k] * det(&mut minor).unwrap()
        })
        .sum();
    (sum, determinant)
}

fn coverage(bank: [PhaseForm; SURVIVORS]) -> [[i128; 6]; 6] {
    let mut cov = [[0; 6]; 6];
    for c in bank {
        let n = norm_sq(c);
        assert_eq!(COVER_DEN % n, 0);
        let [r, s] = rows(c);
        for i in 0..6 {
            for j in 0..6 {
                cov[i][j] += (r[i] * r[j] + s[i] * s[j]) * (COVER_DEN / n);
            }
        }
    }
    cov
}

// For theta >= 30 degrees and ||x+y|| >= 1/16, sin(theta) >= 1/64.
// Hence the worst noiseless port determinant is > 1/2^19. Using
// 2 eta + eta² <= 3 eta, (1+eta)² <= 4 and 2 pi < 7 removes transcendental
// and floating-point bounds from the certificate. These tests use eta=1/d.
fn separated_away_from_antipodes(bits: u32, error_den: i128) -> bool {
    let bins = (1_i128 << bits) - 1;
    (3 * bins + 28 * error_den) * DET_INV_BOUND < error_den * bins
}

fn separated_near_antipodes(bits: u32, error_den: i128) -> bool {
    // At least one port has radius >= 1/8 for x; ||x+y|| <= 1/16.
    // Need ||x+y|| + 3 eta < radius and a phase bin narrower than pi/2.
    bits >= 3 && 3 * ANTIPODAL_INV_RADIUS < error_den
}

fn disk(rows: [Point; 2], point: Point) -> [f64; 2] {
    rows.map(|row| row.into_iter().zip(point).map(|(a, b)| a * b).sum())
}

fn phase_bin([u, v]: [f64; 2], bits: u32) -> Option<u32> {
    (u != 0.0 || v != 0.0).then(|| {
        let bins = (1_u32 << bits) - 1;
        ((v.atan2(u).rem_euclid(TAU) / TAU) * f64::from(bins)).floor() as u32 % bins
    })
}

#[test]
fn fixed_angle_views_certify_finite_survivor_separation() {
    let bank = resilient_phase_bank();
    let x = [1.0, 0.0, 0.0, 0.0, 0.0, 0.0];
    assert_eq!(survivors().count(), 45);
    for kept in survivors() {
        let forms = kept.map(|index| bank[index]);
        let raw = std::array::from_fn(|i| std::array::from_fn(|j| gram_entry(forms[i], forms[j])));
        let (g, det) = inverse_trace(raw, forms.map(|c| norm_sq(c).pow(2)));
        assert!(g <= PROJECTOR_INV_BOUND * det, "projector Gram {kept:?}");
        let (s, det) = inverse_trace(coverage(forms), [COVER_DEN; 6]);
        // Lambda_min(S) >= 1/8, hence max radius² >= 1/64 on eight ports.
        assert!(s <= 8 * det, "coverage Gram {kept:?}");
        assert!(forms.iter().any(|&c| {
            let [a, b] = disk(calibrated(c), x);
            let eta = 1.0 / ERROR_DEN as f64;
            a.hypot(b) >= 0.125 && phase_bin([a + eta, b], 24) != phase_bin([-a + eta, -b], 24)
        }));
    }
    assert!(separated_away_from_antipodes(24, ERROR_DEN));
    assert!(separated_near_antipodes(24, ERROR_DEN));
    assert!(!separated_away_from_antipodes(23, ERROR_DEN));
    assert!(separated_near_antipodes(23, ERROR_DEN));
    assert!(!separated_away_from_antipodes(7, 10));
    assert!(!separated_near_antipodes(7, 10));
    // Strict endpoint: keep unresolved at equality.
    assert!(!separated_near_antipodes(24, 3 * ANTIPODAL_INV_RADIUS));
}

#[test]
fn fixed_angle_views_tilt_preserves_rank_but_merges_phase_bins() {
    // tan(epsilon/2)=1/n. Use its rational point on the circle and
    // multiply all three coefficients by its common denominator.
    let n = 1024_i64;
    let den = n * n + 1;
    let mut forms = EIGHT_FORMS;
    forms[7] = [(3 * den, 0), (4 * (den - 2), 8 * n), (5 * den, 0)];
    let raw = forms.map(hermitian_row);
    assert_eq!(rank_mod_101(raw), 8);
    assert!(raw.iter().all(|r| r[0] + r[1] == r[2]));

    // Normalize by positive factors only. tan(h) > h > 6/511, so these
    // exact disk slopes are in bin zero, including the positive real axis.
    for point in [[2, 0, 1, 0, 0, 0], [1, 0, 2, 0, 0, 0]] {
        for form in forms {
            let [re, im] =
                rows(form).map(|row| row.into_iter().zip(point).map(|(a, b)| a * b).sum::<i128>());
            assert!(re > 0 && im >= 0 && 511 * im < 6 * re);
        }
    }

    let u = 5.0_f64.sqrt().recip();
    let x = [2.0 * u, 0.0, u, 0.0, 0.0, 0.0];
    let y = [u, 0.0, 2.0 * u, 0.0, 0.0, 0.0];
    assert!(x.into_iter().zip(y).map(|(a, b)| a * b).sum::<f64>() < (TAU / 12.0).cos());
    let rows = forms.map(calibrated);
    let [a, b] = [x, y].map(|z| rows.map(|plane| disk(plane, z)));
    assert_eq!(a.map(|v| phase_bin(v, 9)), [Some(0); SURVIVORS]);
    assert_eq!(b.map(|v| phase_bin(v, 9)), [Some(0); SURVIVORS]);
    let ([u, v], [s, t]) = (a[7], b[7]);
    let measured = u * t - v * s;
    assert!(measured > 0.0);
    assert!((measured - 36.0 * (2 * n) as f64 / (250.0 * den as f64)).abs() < 1e-12);
}
