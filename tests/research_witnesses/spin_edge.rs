//! Literal valence-bond amplitudes against a classical sign bridge.

use std::f64::consts::FRAC_1_SQRT_2;
use std::ops::Range;

const QUTRIT: usize = 3;

fn word_count(sites: usize) -> usize {
    QUTRIT.pow(sites as u32)
}

fn near(got: f64, want: f64) {
    assert!((got - want).abs() < 2.0e-12, "{got} vs {want}");
}

fn project_triplets(sites: usize) -> Vec<f64> {
    let mut amplitudes = vec![0.; word_count(sites)];
    for links in 0..1 << (sites - 1) {
        let mut left_up = true;
        let mut amplitude = 1.;
        let mut word = 0;
        for site in 0..sites {
            let right_up = site + 1 == sites || links & (1 << site) == 0;
            if site + 1 < sites {
                // (up down - down up)/sqrt(2) on each right-to-left link.
                amplitude *= if right_up {
                    FRAC_1_SQRT_2
                } else {
                    -FRAC_1_SQRT_2
                };
            }
            if left_up != right_up {
                amplitude *= FRAC_1_SQRT_2;
            }
            let up_count = usize::from(left_up) + usize::from(right_up);
            word += up_count * word_count(site);
            left_up = !right_up;
        }
        amplitudes[word] += amplitude;
    }
    amplitudes
}

fn path_weights(sites: usize) -> Vec<u32> {
    let mut words = vec![0; word_count(sites)];
    for flips in 0..1_usize << sites {
        if flips.count_ones() % 2 == 0 {
            continue;
        }
        let mut positive = true;
        let mut stride = 1;
        let mut word = 0;
        for site in 0..sites {
            let digit = if flips & (1 << site) == 0 {
                1
            } else {
                positive = !positive;
                if positive { 0 } else { 2 }
            };
            word += digit * stride;
            stride *= QUTRIT;
        }
        words[word] += 1 << flips.count_ones();
    }
    words
}

fn norm_squared(amplitudes: &[f64]) -> f64 {
    amplitudes.iter().map(|a| a * a).sum()
}

#[test]
fn projected_integer_words_equal_every_conditioned_path() {
    for sites in 1..=7 {
        let state = project_triplets(sites);
        let weights = path_weights(sites);
        let accept = norm_squared(&state);
        let r = -1. / 3_f64;
        near(
            accept,
            0.75_f64.powi(sites as i32) * (1. - r.powi(sites as i32)),
        );
        let total_weight = f64::from(weights.iter().sum::<u32>());
        for (word, (&amplitude, weight)) in state.iter().zip(weights).enumerate() {
            near(
                amplitude * amplitude / accept,
                f64::from(weight) / total_weight,
            );
            if weight != 0 {
                let up: usize = (0..sites)
                    .map(|site| (word / word_count(site)) % QUTRIT)
                    .sum();
                assert_eq!(up, sites + 1);
            }
        }
    }
}

fn word_moments(state: &[f64], cuts: Range<usize>) -> [f64; 2] {
    let accept = norm_squared(state);
    let mut result = [0.; 2];
    for (mut word, &amplitude) in state.iter().enumerate() {
        if amplitude == 0. {
            continue;
        }
        let (mut prefix, mut sum) = (0, 0);
        for cut in 1..cuts.end {
            prefix += (word % QUTRIT) as i32 - 1;
            word /= QUTRIT;
            if cuts.contains(&cut) {
                sum += prefix;
            }
        }
        let mean = f64::from(sum) / cuts.len() as f64;
        let probability = amplitude * amplitude / accept;
        result[0] += probability * mean;
        result[1] += probability * mean * mean;
    }
    [result[0], result[1] - result[0] * result[0]]
}

fn path_moments(sites: usize, cuts: Range<usize>) -> [f64; 2] {
    // Carry mass and two unnormalized moments of the accumulated read, per sign.
    let mut states = [[1., 0., 0.], [0.; 3]];
    for cut in 1..=sites {
        let mut next = [[0.; 3]; 2];
        for (old, [mass, first, second]) in states.into_iter().enumerate() {
            for (new, [p, m, q]) in next.iter_mut().enumerate() {
                let step = (if old == new { 1. } else { 2. }) / 3.;
                let add = if new == 1 && cuts.contains(&cut) {
                    1. / cuts.len() as f64
                } else {
                    0.
                };
                *p += step * mass;
                *m += step * (first + add * mass);
                *q += step * (second + 2. * add * first + add * add * mass);
            }
        }
        states = next;
    }
    let [mass, first, second] = states[1];
    let mean = first / mass;
    [mean, second / mass - mean * mean]
}

#[test]
fn averaging_same_word_prefixes_concentrates_but_one_cut_does_not() {
    for k in 1..=3 {
        let state = project_triplets(3 * k);
        for cuts in [k..k + 1, k..2 * k] {
            let [mean, variance] = word_moments(&state, cuts.clone());
            let [expected_mean, expected_variance] = path_moments(3 * k, cuts);
            near(mean, expected_mean);
            near(variance, expected_variance);
        }
    }
    for k in [8_usize, 64, 128] {
        let [mean, var] = path_moments(3 * k, k..2 * k);
        let r = -1. / 3_f64;
        let (rk, r2k, rn) = (
            r.powi(k as i32),
            r.powi((2 * k) as i32),
            r.powi((3 * k) as i32),
        );
        let stationary = (k as f64
            + 2. * (1..k)
                .map(|d| (k - d) as f64 * r.powi(d as i32))
                .sum::<f64>())
            / (4. * (k * k) as f64);
        near(mean, 0.5 - (rk - r2k) / (2. * k as f64 * (1. - rn)));
        assert!((var - stationary).abs() <= r2k.abs() + 2.0e-12);
        let [hard_mean, hard_var] = path_moments(3 * k, k..k + 1);
        let expected = 0.5 - (rk - r2k) / (2. * (1. - rn));
        near(hard_mean, expected);
        near(hard_var, expected * (1. - expected));
        assert!(hard_var > 0.249);
        assert!((k as f64 * var - 1. / 8.).abs() < 1. / (8. * k as f64));

        // In the fair whole-unit lottery the entire window is 1 or 0.
        // Compute those two outcomes for both reads, not independent cuts.
        for cuts in [k..k + 1, k..2 * k] {
            let outcomes = [1, 3 * k].map(|spin_site| {
                cuts.clone().filter(|&cut| cut >= spin_site).count() as f64 / cuts.len() as f64
            });
            near((outcomes[0] + outcomes[1]) / 2., 0.5);
            near((outcomes[0] - outcomes[1]).powi(2) / 4., 0.25);
        }
    }
}

fn spin_two_coefficient(a: usize, b: usize) -> f64 {
    // Overlap with the symmetric four-qubit vector at fixed up count.
    let site = [1_f64, 2., 1.];
    let four = [1., 4., 6., 4., 1.];
    (site[a] * site[b] / four[a + b]).sqrt()
}

fn spin_two_probabilities(state: &[f64], site: usize) -> [f64; 2] {
    let stride = word_count(site);
    let mut coherent = 0.;
    let mut diagonal = 0.;
    for base in (0..state.len()).step_by(stride * QUTRIT * QUTRIT) {
        for suffix in 0..stride {
            let mut symmetric = [0.; 5];
            for a in 0..QUTRIT {
                for b in 0..QUTRIT {
                    let contribution = state[base + suffix + stride * (a + QUTRIT * b)]
                        * spin_two_coefficient(a, b);
                    symmetric[a + b] += contribution;
                    diagonal += contribution * contribution;
                }
            }
            coherent += norm_squared(&symmetric);
        }
    }
    let accept = norm_squared(state);
    [coherent / accept, diagonal / accept]
}

#[test]
fn trusted_joint_spin_read_breaks_the_full_diagonal_tie() {
    for sites in 2..=7 {
        let state = project_triplets(sites);
        for site in 0..sites - 1 {
            let [coherent, diagonal] = spin_two_probabilities(&state, site);
            near(coherent, 0.);
            assert!(diagonal >= 1. / 6.);
            if sites == 2 {
                near(diagonal, 0.5);
            }
        }
    }
    let least = (0..QUTRIT)
        .flat_map(|a| (0..QUTRIT).map(move |b| spin_two_coefficient(a, b).powi(2)))
        .fold(f64::INFINITY, f64::min);
    near(least, 1. / 6.);
}
