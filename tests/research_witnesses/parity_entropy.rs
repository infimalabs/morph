//! Four local exchanges on two copies, checked against direct partial traces.

use std::f64::consts::{FRAC_1_SQRT_2, FRAC_PI_2, FRAC_PI_3, FRAC_PI_4, FRAC_PI_6};

#[path = "mixed_parity_entropy.rs"]
mod mixed_parity_entropy;

const WORDS: usize = 1 << 4;
const COMPLEMENT: usize = WORDS - 1;
const CUTS: [usize; 3] = [0b0011, 0b0101, 0b1001];
const EVEN_REPRESENTATIVES: [usize; 4] = [0b0000, 0b1100, 0b1010, 0b0110];
const EPS: f64 = 2.0e-13;
type Complex = (f64, f64);
type State = [Complex; WORDS];

fn multiply((a, b): Complex, (c, d): Complex) -> Complex {
    (a * c - b * d, a * d + b * c)
}

fn near(actual: f64, expected: f64) {
    assert!((actual - expected).abs() <= EPS, "{actual} vs {expected}");
}

fn state([a, b, c]: [f64; 3]) -> State {
    let normal = FRAC_1_SQRT_2 / 2.0;
    let mut psi = [(0.0, 0.0); WORDS];
    let phases = [a + b + c, a - b - c, -a + b - c, -a - b + c];
    for (word, phase) in EVEN_REPRESENTATIVES.into_iter().zip(phases) {
        let (sin, cos) = phase.sin_cos();
        psi[word] = (normal * cos, normal * sin);
        psi[word ^ COMPLEMENT] = (normal, 0.0);
    }
    psi
}

fn swap_table(left: &State, right: &State) -> [f64; WORDS] {
    let mut pair = [[(0.0, 0.0); WORDS]; WORDS];
    for (row, &x) in pair.iter_mut().zip(left) {
        for (cell, &y) in row.iter_mut().zip(right) {
            *cell = multiply(x, y);
        }
    }
    // In each local pair basis replace |01>,|10> by the normalized
    // sum and difference. Keep the difference at index (1,0).
    for site in [1, 2, 4, 8] {
        for x in 0..WORDS {
            for y in 0..WORDS {
                if x & site == 0 && y & site != 0 {
                    let (a, b) = pair[x][y];
                    let (c, d) = pair[x | site][y ^ site];
                    pair[x][y] = ((a + c) * FRAC_1_SQRT_2, (b + d) * FRAC_1_SQRT_2);
                    pair[x | site][y ^ site] = ((a - c) * FRAC_1_SQRT_2, (b - d) * FRAC_1_SQRT_2);
                }
            }
        }
    }
    let mut table = [0.0; WORDS];
    for (x, row) in pair.into_iter().enumerate() {
        for (y, (re, im)) in row.into_iter().enumerate() {
            table[x & !y] += re * re + im * im;
        }
    }
    near(table.iter().sum(), 1.0);
    table
}

fn means(table: [f64; WORDS]) -> [f64; 3] {
    CUTS.map(|cut| {
        table
            .iter()
            .enumerate()
            .map(|(i, p)| {
                if (i & cut).count_ones().is_multiple_of(2) {
                    *p
                } else {
                    -*p
                }
            })
            .sum()
    })
}

fn pair_spectrum(psi: &State, cut: usize) -> [f64; 4] {
    let rest = COMPLEMENT ^ cut;
    let rows = [0, cut & cut.wrapping_neg(), cut & (cut - 1), cut];
    let entries = |x: usize, y: usize| {
        let (mut re, mut im) = (0.0, 0.0);
        for z in 0..WORDS {
            if z & rest == z {
                let (a, b) = psi[x | z];
                let (c, d) = psi[y | z];
                let (r, i) = multiply((a, b), (c, -d));
                re += r;
                im += i;
            }
        }
        (re, im)
    };
    let gamma = rows.map(|i| rows.map(|j| entries(i, j)));
    for i in [0, 3] {
        for j in [1, 2] {
            near(gamma[i][j].0.hypot(gamma[i][j].1), 0.0);
        }
    }
    let blocks = [(0, 3), (1, 2)].map(|(i, j)| {
        let (a, b) = (gamma[i][i].0, gamma[j][j].0);
        let (r, s) = gamma[i][j];
        let gap = (a - b).hypot(2.0 * r.hypot(s));
        [(a + b - gap) / 2.0, (a + b + gap) / 2.0]
    });
    let spectrum = sorted_blocks(blocks);
    near(spectrum.iter().sum(), 1.0);
    spectrum
}

fn sorted_blocks([[a, b], [c, d]]: [[f64; 2]; 2]) -> [f64; 4] {
    let mut spectrum = [a, b, c, d];
    spectrum.sort_by(f64::total_cmp);
    spectrum
}

fn entropy(spectrum: impl IntoIterator<Item = f64>) -> f64 {
    spectrum
        .into_iter()
        .filter(|&p| p > 0.0)
        .map(|p| -p * p.log2())
        .sum()
}

fn check(angles: [f64; 3]) -> ([f64; 3], [[f64; 4]; 3]) {
    let psi = state(angles);
    let observed = means(swap_table(&psi, &psi));
    let spectra = CUTS.map(|cut| pair_spectrum(&psi, cut));
    let [x, y, z] = angles.map(|angle| (2.0 * angle).cos());
    for ((p, spectrum), product) in observed.into_iter().zip(spectra).zip([y * z, x * z, x * y]) {
        near(p, spectrum.iter().map(|v| v * v).sum());
        near(8.0 * p - 3.0, product);
    }
    (observed, spectra)
}

#[test]
fn paired_read_checks_strict_signs_and_the_exact_equality_construction() {
    let entropy_sum = |angles| check(angles).1.into_iter().map(entropy).sum::<f64>();
    near(entropy_sum([0.0; 3]), 3.0);
    near(entropy_sum([0.0, 0.0, FRAC_PI_2]), 5.0);

    // Approximate the exact parameter h₂(p)=1/2, p in (1/2,1).
    let (mut lo, mut hi) = (0.5, 1.0);
    while hi - lo > f64::EPSILON {
        let mid = (lo + hi) / 2.0;
        if entropy([mid, 1.0 - mid]) > 0.5 {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    let theta = (lo + hi - 1.0).acos();
    near(entropy_sum([0.0, 0.0, theta]), 4.0);
}

#[test]
fn nonzero_products_fix_spectra_but_zero_products_can_hide_them() {
    let (p, spectra) = check([FRAC_PI_6 / 2.0, FRAC_PI_6, FRAC_PI_3 + FRAC_PI_6 / 4.0]);
    let [yz, xz, xy] = p.map(|v| 8.0 * v - 3.0);
    let x = (xz * xy / yz).sqrt();
    let (y, z) = (xy / x, xz / x);
    for ((u, v), direct) in [(y, z), (x, z), (x, y)].into_iter().zip(spectra) {
        let cross = ((1.0 - u * u) * (1.0 - v * v)).max(0.0).sqrt();
        let blocks = [-cross, cross].map(|delta| {
            let coherence = ((1.0 + u * v + delta) / 2.0).clamp(0.0, 1.0).sqrt();
            [(1.0 - coherence) / 4.0, (1.0 + coherence) / 4.0]
        });
        for (actual, expected) in sorted_blocks(blocks).into_iter().zip(direct) {
            near(actual, expected);
        }
    }

    let (first, first_spectra) = check([FRAC_PI_4, FRAC_PI_4, 0.0]);
    let (second, second_spectra) = check([FRAC_PI_4; 3]);
    for p in first.into_iter().chain(second) {
        near(p, 3.0 / 8.0);
    }
    assert!(first_spectra[0][0] > second_spectra[0][0] + EPS);
    assert!(first_spectra.into_iter().map(entropy).sum::<f64>() > 4.5);
    near(second_spectra.into_iter().map(entropy).sum(), 4.5);

    // A single nonzero product can also hide spectra; the |product|=1
    // endpoint forces both participating cosines to unit magnitude.
    let (p, simple) = check([FRAC_PI_4, FRAC_PI_6, 0.0]);
    let (q, balanced) = check([FRAC_PI_4, FRAC_PI_4 / 2.0, FRAC_PI_4 / 2.0]);
    for (left, right) in p.into_iter().zip(q) {
        near(left, right);
    }
    assert!(simple[0][0] > balanced[0][0] + EPS);
    assert!(simple.into_iter().map(entropy).sum::<f64>() > 4.0);
    assert!(balanced.into_iter().map(entropy).sum::<f64>() > 4.0);
    let (endpoint, spectra) = check([FRAC_PI_4, 0.0, 0.0]);
    for (p, expected) in endpoint.into_iter().zip([0.5, 3.0 / 8.0, 3.0 / 8.0]) {
        near(p, expected);
    }
    assert!(spectra.into_iter().map(entropy).sum::<f64>() > 4.0);
}

#[test]
fn a_shared_lottery_cannot_stand_in_for_independent_copies() {
    let plus = state([0.0; 3]);
    let minus = std::array::from_fn(|i| {
        let (a, b) = plus[i];
        if i & 1 == 0 { (a, b) } else { (-a, -b) }
    });
    let pp = swap_table(&plus, &plus);
    let mm = swap_table(&minus, &minus);
    let pm = swap_table(&plus, &minus);
    let mp = swap_table(&minus, &plus);
    let shared = means(std::array::from_fn(|i| (pp[i] + mm[i]) / 2.0));
    let independent = means(std::array::from_fn(|i| {
        (pp[i] + mm[i] + pm[i] + mp[i]) / 4.0
    }));
    for (together, separate) in shared.into_iter().zip(independent) {
        near(together, 0.5);
        near(separate, 0.25);
    }
}
