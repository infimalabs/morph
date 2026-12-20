//! Quantized reports from calibrated orthonormal row pairs.
use super::{EIGHT_FORMS, PhaseForm, hermitian_row, rank_mod_101, resilient_phase_bank};
use morph::determinant_in_place as det;
use std::f64::consts::TAU;

const SURVIVORS: usize = 8;
const COVER_DEN: i128 = 450; // common denominator of the normalized fixture rows
const PROJECTOR_INV_BOUND: i128 = 1 << 20;
const DUAL_WEIGHT_LIMIT: i128 = 390;
const WEIGHTED_FRAME_LIMIT: i128 = 236;
const PHASE_BITS: u32 = 13;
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

fn principal_cofactors<const N: usize>(m: [[i128; N]; N]) -> ([i128; N], i128) {
    let mut full = m;
    let determinant = det(&mut full).unwrap();
    assert!(determinant > 0);
    let cofactors = std::array::from_fn(|k| {
        let mut minor = m;
        for row in &mut minor {
            row[k] = 0;
        }
        minor[k] = [0; N];
        minor[k][k] = 1;
        det(&mut minor).unwrap()
    });
    (cofactors, determinant)
}

fn weighted_frame(bank: [PhaseForm; SURVIVORS], weights: [i128; SURVIVORS]) -> [[i128; 6]; 6] {
    let mut cov = [[0; 6]; 6];
    for (c, weight) in bank.into_iter().zip(weights) {
        let n = norm_sq(c);
        assert_eq!(COVER_DEN % n, 0);
        let [r, s] = rows(c);
        for i in 0..6 {
            for j in 0..6 {
                cov[i][j] += weight * (r[i] * r[j] + s[i] * s[j]) * (COVER_DEN / n);
            }
        }
    }
    cov
}

fn positive_definite(matrix: [[i128; 6]; 6]) -> bool {
    // Sylvester in complex dimension three. Taking the full real
    // determinant squares the Hermitian determinant and cannot test its sign.
    let [a, b, c] = [0, 2, 4].map(|i| matrix[i][i]);
    let [ab, ac, bc] = [(0, 2), (0, 4), (2, 4)].map(|(i, j)| (matrix[i][j], matrix[i + 1][j]));
    let square = |(re, im): (i128, i128)| re * re + im * im;
    let cycle = (ab.0 * bc.0 - ab.1 * bc.1) * ac.0 + (ab.0 * bc.1 + ab.1 * bc.0) * ac.1;
    a > 0
        && a * b > square(ab)
        && a * b * c + 2 * cycle > a * square(bc) + b * square(ac) + c * square(ab)
}

fn dual_weights(forms: [PhaseForm; SURVIVORS]) -> [i128; SURVIVORS] {
    let raw: [[_; SURVIVORS]; SURVIVORS] =
        std::array::from_fn(|i| std::array::from_fn(|j| gram_entry(forms[i], forms[j])));
    let (cofactors, determinant) = principal_cofactors(raw);
    // For G = D^-1 K D^-1, the inverse diagonal is D_j² C_j / det(K).
    let numerators = std::array::from_fn(|j| norm_sq(forms[j]).pow(2) * cofactors[j]);
    assert!(numerators.iter().sum::<i128>() <= PROJECTOR_INV_BOUND * determinant);
    numerators.map(|num| {
        assert!(num > 0);
        // First integer with ℓ² >= Q_jj, no square root or division.
        (1..=DUAL_WEIGHT_LIMIT)
            .find(|&weight| weight * weight * determinant >= num)
            .unwrap()
    })
}

fn determinant_margins(bits: u32) -> [bool; 2] {
    let bins = (1_i128 << bits) - 1;
    // Upper bounds: bin width < 7/bins, 2η+η² < 3η, and
    // 2η+32η² < 3η since η = 2^-24. Shared denominator: bins/η.
    let noise = 3 * DUAL_WEIGHT_LIMIT;
    let denom = ERROR_DEN * bins;
    let acute = noise * bins + 7 * (WEIGHTED_FRAME_LIMIT * ERROR_DEN + noise);
    let obtuse = ANTIPODAL_INV_RADIUS * noise * bins
        + 7 * (3 * WEIGHTED_FRAME_LIMIT * ERROR_DEN / 4 + noise);
    [
        24 * acute * acute < denom * denom,
        12 * obtuse * obtuse < denom * denom,
    ]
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
    let [acute, obtuse] = determinant_margins(PHASE_BITS);
    assert!(acute && obtuse);
    assert_eq!(determinant_margins(PHASE_BITS - 1), [false, false]);
    assert!(separated_near_antipodes(PHASE_BITS, ERROR_DEN));
    assert!(!separated_near_antipodes(
        PHASE_BITS,
        3 * ANTIPODAL_INV_RADIUS
    ));
    assert_eq!(survivors().count(), 45);
    for kept in survivors() {
        let forms = kept.map(|index| bank[index]);
        let weights = dual_weights(forms);
        assert!(
            weights.iter().sum::<i128>() <= DUAL_WEIGHT_LIMIT,
            "{kept:?}"
        );
        let frame = weighted_frame(forms, weights);
        let gap = std::array::from_fn(|i| {
            std::array::from_fn(|j| {
                i128::from(i == j) * COVER_DEN * WEIGHTED_FRAME_LIMIT - frame[i][j]
            })
        });
        assert!(positive_definite(gap), "{kept:?}");
        let (cofactors, determinant) = principal_cofactors(weighted_frame(forms, [1; SURVIVORS]));
        // Lambda_min(S) >= 1/8, hence max radius² >= 1/64 on eight ports.
        assert!(
            COVER_DEN * cofactors.iter().sum::<i128>() <= 8 * determinant,
            "{kept:?}"
        );
    }
}

#[test]
fn fixed_angle_views_cover_phase_report_boundaries() {
    let bank = resilient_phase_bank().map(calibrated);
    let eta = 1.0 / ERROR_DEN as f64;
    let s = 1.0 / ANTIPODAL_INV_RADIUS as f64;
    let x = [1.0, 0.0, 0.0, 0.0, 0.0, 0.0];
    let word = |point| bank.map(|rows| phase_bin(disk(rows, point), PHASE_BITS));
    let a = word(x);
    for (name, re, im) in [
        ("30 degrees", 3.0_f64.sqrt() / 2.0, 0.5),
        ("right angle", 0.0, 1.0),
        (
            "norm of sum boundary",
            s * s / 2.0 - 1.0,
            s * (1.0 - s * s / 4.0).sqrt(),
        ),
        ("antipodal", -1.0, 0.0),
    ] {
        let b = word([re, im, 0.0, 0.0, 0.0, 0.0]);
        assert!(
            a.iter().zip(b).filter(|(p, q)| **p != *q).count() >= 3,
            "{name}"
        );
        assert!(
            a.iter().zip(b).any(|(p, q)| p.is_none() && q.is_none()),
            "{name}"
        );
    }
    // Positive real is included in the first bin; small negative angles
    // land in the last bin, not the same bin on the far side of the seam.
    assert_eq!(phase_bin([1.0, -0.0], PHASE_BITS), Some(0));
    assert_eq!(phase_bin([1.0, eta], PHASE_BITS), Some(0));
    assert_eq!(
        phase_bin([1.0, -eta], PHASE_BITS),
        Some((1 << PHASE_BITS) - 2)
    );
    assert_eq!(phase_bin([0.0, -0.0], PHASE_BITS), None);
    assert_ne!(phase_bin([eta, 0.0], PHASE_BITS), None);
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
