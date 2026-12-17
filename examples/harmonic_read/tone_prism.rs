//! Finite dictionary readout of sampled tones, not blind order discovery.
#[path = "tone_prism/laws.rs"]
mod laws;

#[path = "../support/mt19937.rs"]
mod mt19937;

use super::Complex;
use laws::{ATOMS, COUNT, Labels, integer_alias};
use mt19937::Random;
use std::{array, f64::consts::TAU};

const N: usize = 1024;
const SEEDS: i64 = 20;
const NOISE: f64 = 0.045;
const PICK: f64 = 0.20;
const ALL: usize = COUNT;

type Taps<const C: usize> = [Complex; C];
type Carrier = Vec<Taps<1>>;

fn tone(f: f64) -> Carrier {
    (0..N)
        .map(|i| [Complex::unit(TAU * f * i as f64)])
        .collect()
}

fn projection<const C: usize>(carrier: &[[Complex; 1]], signal: &[Taps<C>]) -> Taps<C> {
    let mut sum = [Complex::default(); C];
    for (&[x], channels) in carrier.iter().zip(signal) {
        for (total, &y) in sum.iter_mut().zip(channels) {
            *total = *total + x.conjugate() * y;
        }
    }
    sum.map(|z| z * (1.0 / N as f64))
}

fn rms<const C: usize>(samples: &[Taps<C>]) -> f64 {
    (samples.iter().flatten().map(|z| z.power()).sum::<f64>() / N as f64).sqrt()
}

fn norm<const C: usize>(taps: Taps<C>) -> f64 {
    taps.into_iter().map(Complex::power).sum::<f64>().sqrt()
}

struct Prism {
    labels: Labels,
    tones: [Carrier; COUNT],
    gram: [[Complex; COUNT]; COUNT],
    floor: f64,
}

struct Fit {
    amplitudes: [Option<f64>; COUNT],
    residual: f64,
    admitted: bool,
}

impl Fit {
    fn labels(&self) -> impl Iterator<Item = usize> + '_ {
        self.amplitudes
            .iter()
            .enumerate()
            .filter_map(|(i, a)| a.map(|_| i))
    }

    fn source_shares(&self, gains: Option<&[f64; COUNT]>) -> Option<[f64; COUNT]> {
        let gains = gains?;
        let power: [f64; COUNT] = array::from_fn(|i| {
            self.amplitudes[i].map_or(0.0, |amplitude| (amplitude / gains[i]).powi(2))
        });
        let total: f64 = power.iter().sum();
        (total > 0.0).then(|| power.map(|p| p / total))
    }
}

impl Prism {
    fn new() -> Self {
        let labels = Labels::new();
        let tones: [Carrier; COUNT] = array::from_fn(|i| tone(labels.frequency(i)));
        let gram = array::from_fn(|i| array::from_fn(|j| projection(&tones[i], &tones[j])[0]));
        let floor = labels.gram_floor(N);
        Self {
            labels,
            tones,
            gram,
            floor,
        }
    }

    fn refit<const C: usize>(
        &self,
        support: &[usize],
        correlations: &[Taps<C>; COUNT],
    ) -> [Taps<C>; COUNT] {
        let k = support.len();
        let mut rows = [[Complex::default(); COUNT]; COUNT];
        let mut values = [[Complex::default(); C]; COUNT];
        for (r, &i) in support.iter().enumerate() {
            for (c, &j) in support.iter().enumerate() {
                rows[r][c] = self.gram[i][j];
            }
            values[r] = correlations[i];
        }
        // The same Gram elimination updates every tap's right-hand side.
        for j in 0..k {
            let pivot = rows[j][j];
            assert!(pivot.power() > 0.25, "not a separated bank");
            for x in &mut rows[j][j..k] {
                *x = x.divide(pivot);
            }
            values[j] = values[j].map(|x| x.divide(pivot));
            for i in (0..k).filter(|&i| i != j) {
                let [row, pivot_row] = rows.get_disjoint_mut([i, j]).unwrap();
                let factor = row[j];
                for (x, &p) in row[j..k].iter_mut().zip(&pivot_row[j..k]) {
                    *x = *x - factor * p;
                }
                let [rhs, pivot_rhs] = values.get_disjoint_mut([i, j]).unwrap();
                for (x, &p) in rhs.iter_mut().zip(pivot_rhs.iter()) {
                    *x = *x - factor * p;
                }
            }
        }
        values
    }

    fn read<const C: usize>(&self, samples: &[Taps<C>], bank: usize) -> Fit {
        let correlations: [Taps<C>; COUNT] =
            array::from_fn(|i| projection(&self.tones[i], samples));
        let mut support = [0; COUNT];
        let mut values = [[Complex::default(); C]; COUNT];
        let mut amplitudes = [None; COUNT];
        let (mut k, mut selected) = (0, 0u16);
        while k < bank {
            let mut best = (PICK, None);
            for (i, &corr) in correlations[..bank].iter().enumerate() {
                if selected & (1 << i) != 0 {
                    continue;
                }
                let score = norm(array::from_fn::<_, C, _>(|c| {
                    corr[c]
                        - support[..k]
                            .iter()
                            .zip(&values)
                            .fold(Complex::default(), |sum, (&j, a)| {
                                sum + self.gram[i][j] * a[c]
                            })
                }));
                if score > best.0 || (score == best.0 && best.1.is_none()) {
                    best = (score, Some(i));
                }
            }
            let Some(i) = best.1 else { break };
            support[k] = i;
            k += 1;
            selected |= 1 << i;
            values = self.refit(&support[..k], &correlations);
        }
        let mut error = 0.0;
        for (t, channels) in samples.iter().enumerate() {
            for (c, &observed) in channels.iter().enumerate() {
                let fitted = support[..k]
                    .iter()
                    .zip(&values)
                    .fold(Complex::default(), |sum, (&i, a)| {
                        sum + self.tones[i][t][0] * a[c]
                    });
                error += (observed - fitted).power();
            }
        }
        let residual = (error / N as f64).sqrt();
        for (&i, &value) in support[..k].iter().zip(&values) {
            amplitudes[i] = Some(norm(value));
        }
        let margin = 2.0 * NOISE / self.floor.sqrt();
        let admitted = residual <= NOISE + 1e-12
            && margin < PICK
            && amplitudes.iter().flatten().all(|&a| a > PICK + margin);
        Fit {
            amplitudes,
            residual,
            admitted,
        }
    }
}

fn uniform(rng: &mut Random, lo: f64, hi: f64) -> f64 {
    lo + (hi - lo) * rng.random()
}

fn gaussian(rng: &mut Random) -> Complex {
    // Each complex draw consumes both members of Python gauss's cached pair.
    let phase = TAU * rng.random();
    let radius = (-2.0 * (1.0 - rng.random()).ln()).sqrt();
    Complex::unit(phase) * radius
}

fn noise<const C: usize>(rng: &mut Random) -> Vec<Taps<C>> {
    let mut samples = vec![[Complex::default(); C]; N];
    // The seeded draw order is tap-major even though fitting is sample-major.
    for c in 0..C {
        for taps in &mut samples {
            taps[c] = gaussian(rng);
        }
    }
    normalize(&mut samples, NOISE * 0.995);
    samples
}

fn normalize<const C: usize>(samples: &mut [Taps<C>], level: f64) {
    let scale = level / rms(samples);
    for z in samples.iter_mut().flatten() {
        *z = *z * scale;
    }
}

fn add_noise<const C: usize>(samples: &mut [Taps<C>], noise: &[Taps<C>]) {
    for (z, &perturbation) in samples.iter_mut().flatten().zip(noise.iter().flatten()) {
        *z = *z + perturbation;
    }
}

fn mix<const C: usize>(
    prism: &Prism,
    support: [usize; 7],
    coefficients: [Complex; 7],
    columns: [[f64; C]; 7],
) -> Vec<Taps<C>> {
    let mut signal = vec![[Complex::default(); C]; N];
    for ((i, a), col) in support.into_iter().zip(coefficients).zip(columns) {
        let gains = col.map(|g| a * g);
        for (output, &[carrier]) in signal.iter_mut().zip(&prism.tones[i]) {
            for (z, gain) in output.iter_mut().zip(gains) {
                *z = *z + gain * carrier;
            }
        }
    }
    signal
}

fn verify_shares(fit: &Fit, support: [usize; 7], coefficients: [Complex; 7]) {
    assert!(fit.admitted);
    assert!(fit.labels().eq(support));
    let shares = fit.source_shares(Some(&[1.0; COUNT])).unwrap();
    let power = coefficients.map(Complex::power);
    let total: f64 = power.iter().sum();
    for (i, p) in support.into_iter().zip(power) {
        assert!((fit.amplitudes[i].unwrap() - p.sqrt()).abs() < 0.05);
        assert!((shares[i] - p / total).abs() < 0.03);
    }
}

struct Case {
    support: [usize; 7],
    snr: f64,
    restricted: f64,
    unexplained: f64,
    unexplained_share: f64,
}

fn replay(prism: &Prism, seed: i64) -> Case {
    let mut rng = Random::integer(seed);
    let [p, g, r, s, t, l] = array::from_fn(|_| rng.below(2) as usize);
    let support = [p, 2 + g, 4 + g, 6 + r, 8 + s, 10 + t, 12 + l];
    let coefficients = array::from_fn(|_| {
        let amplitude = uniform(&mut rng, 0.45, 0.90);
        Complex::unit(TAU * rng.random()) * amplitude
    });
    let mut beam = mix(prism, support, coefficients, [[1.0]; 7]);
    let disturbance = noise(&mut rng);
    let snr = 20.0 * (rms(&beam) / rms(&disturbance)).log10();
    add_noise(&mut beam, &disturbance);
    verify_shares(&prism.read(&beam, ALL), support, coefficients);
    prism.labels.check_relation(support);
    assert_eq!(support.map(|i| ATOMS[i].degree()), [1, 2, 2, 3, 3, 3, 10]);

    // Unit-norm column calibration, with unknown directions. Before normalizing
    // the three columns, their diagonal 1 exceeds the sum of other magnitudes.
    let buses: [[f64; 3]; 3] = array::from_fn(|i| {
        let v: [f64; 3] = array::from_fn(|j| {
            if i == j {
                1.0
            } else {
                uniform(&mut rng, 0.05, 0.25)
            }
        });
        let length = v.iter().map(|x| x * x).sum::<f64>().sqrt();
        v.map(|x| x / length)
    });
    let columns = array::from_fn(|i| buses[i % 3]);
    let mut taps = mix(prism, support, coefficients, columns);
    let gains: [f64; 7] = array::from_fn(|i| if i % 3 == 0 { 2.0 } else { 1.0 });
    assert_eq!(
        taps,
        mix(
            prism,
            support,
            array::from_fn(|i| coefficients[i] * gains[i].recip()),
            array::from_fn(|i| columns[i].map(|x| x * gains[i]))
        )
    );
    add_noise(&mut taps, &noise(&mut rng));
    let fit = prism.read(&taps, ALL);
    verify_shares(&fit, support, coefficients);
    assert!(fit.source_shares(None).is_none());

    let golden = prism.read(&beam, 6);
    assert!(golden.labels().eq(support[..3].iter().copied()));
    assert!(!golden.admitted && golden.residual > 0.8);
    let outside = 0.55;
    let extra: Vec<_> = beam
        .iter()
        .enumerate()
        .map(|(i, &[z])| [z + Complex::unit(TAU * 0.867_37 * i as f64) * outside])
        .collect();
    let fit = prism.read(&extra, ALL);
    assert!(fit.labels().eq(support));
    assert!(!fit.admitted && (fit.residual - outside).abs() < 0.05);
    let incoming = rms(&extra);
    let unexplained_share = (fit.residual / incoming).powi(2);
    assert!((unexplained_share - (outside / incoming).powi(2)).abs() < 0.02);

    let mut x = uniform(&mut rng, 0.1, 0.9);
    let mut chaos: Carrier = (0..N)
        .map(|_| {
            x = 4.0 * x * (1.0 - x);
            [Complex(x - 0.5, 0.0)]
        })
        .collect();
    let level = rms(&beam);
    for i in (1..N).rev() {
        beam.swap(i, rng.below(i as u32 + 1) as usize);
    }
    let mut white: Carrier = (0..N).map(|_| [gaussian(&mut rng)]).collect();
    for decoy in [&mut white, &mut chaos, &mut beam] {
        normalize(decoy, level);
        let no_fit = prism.read(decoy, ALL);
        assert!(no_fit.labels().next().is_none() && !no_fit.admitted);
    }
    Case {
        support,
        snr,
        restricted: golden.residual,
        unexplained: fit.residual,
        unexplained_share,
    }
}

fn unique_tone(observed: &[[Complex; 1]], candidates: &[f64]) -> Option<f64> {
    let mut winner = None;
    for &f in candidates {
        let carrier = tone(f);
        let [gain] = projection(&carrier, observed);
        let mismatch = observed
            .iter()
            .zip(carrier)
            .map(|(&[z], [x])| (z - gain * x).power())
            .sum::<f64>();
        if (mismatch / N as f64).sqrt() <= NOISE && gain.power() > PICK * PICK {
            if winner.is_some() {
                return None;
            }
            winner = Some(f);
        }
    }
    winner
}

fn close_pairs(labels: &Labels) -> [f64; 6] {
    let roots = labels.irrational_roots();
    let distances = array::from_fn(|i| {
        let (a, b) = if i == 0 {
            (roots[2], roots[3])
        } else {
            (roots[i - 1], roots[i - 1].recip())
        };
        let [f, g] = [a, b].map(|r| 0.33 + r / f64::from(1 << 18));
        let bins = N as f64 * (f - g).abs();
        assert!(bins > 0.0 && bins < 1.0);
        let common: Carrier = tone(f)
            .into_iter()
            .zip(tone(g))
            .map(|([u], [v])| [(u + v) * 0.5])
            .collect();
        assert_eq!(unique_tone(&common, &[f]), Some(f));
        assert_eq!(unique_tone(&common, &[g]), Some(g));
        assert_eq!(unique_tone(&common, &[f, g]), None);
        bins
    });
    assert_eq!(unique_tone(&tone(0.3), &[0.3, 0.31]), Some(0.3));
    assert!(integer_alias([1, 9], 8));
    let alias_gap = tone(0.125)
        .into_iter()
        .zip(tone(1.125))
        .map(|([u], [v])| (u - v).power())
        .sum::<f64>();
    assert!((alias_gap / N as f64).sqrt() < 1e-11);
    distances
}

pub(super) fn run() {
    let prism = Prism::new();
    let (mut low, mut high) = (f64::INFINITY, f64::NEG_INFINITY);
    for seed in 0..SEEDS {
        let case = replay(&prism, seed);
        low = low.min(case.snr);
        high = high.max(case.snr);
        if seed == 0 {
            println!("seed 0 labels, frequencies, degrees:");
            for i in case.support {
                println!(
                    "{} {:.8} {}",
                    ATOMS[i].0,
                    prism.labels.frequency(i),
                    ATOMS[i].degree()
                );
            }
            println!("primitive relation: [0, 2, -1, 0, 0, 0, 0]");
            println!(
                "golden-only residual {:.4}; out-of-bank residual {:.4} ({:.1}% of sampled power)",
                case.restricted,
                case.unexplained,
                100.0 * case.unexplained_share
            );
        }
    }
    println!(
        "{SEEDS} seeds, {N} samples, SNR {low:.2}–{high:.2} dB, Gram lower bound {:.4}",
        prism.floor
    );
    for (name, bins) in [
        "supergold/supersilver",
        "gold/reciprocal",
        "plastic/reciprocal",
        "supergold/reciprocal",
        "supersilver/reciprocal",
        "Lehmer/reciprocal",
    ]
    .into_iter()
    .zip(close_pairs(&prism.labels))
    {
        println!("{name}: {bins:.5} bins; ambiguous at the same noise budget");
    }
    println!(
        "integer-shift alias exact on the grid; gain rescaling unobservable; white, logistic and shuffled controls refused"
    );
}

#[cfg(test)]
#[test]
fn separated_bank_recovers_seed_zero_at_recorded_precision() {
    let case = replay(&Prism::new(), 0);
    assert_eq!(case.support, [1, 3, 5, 6, 9, 11, 13]);
    assert!((case.restricted - 1.3783).abs() < 0.00005);
    assert!((case.unexplained - 0.5516).abs() < 0.00005);
    assert!((case.unexplained_share - 0.068).abs() < 0.0005);
}

#[cfg(test)]
#[test]
fn python_seed_fixture_uses_same_unit_and_gaussian_draws() {
    let mut r = Random::integer(0);
    assert_eq!(
        array::from_fn(|_| r.random()),
        [0.8444218515250481, 0.7579544029403025, 0.420571580830845]
    );
    let mut r = Random::integer(7);
    for (z, [a, b]) in [gaussian(&mut r), gaussian(&mut r)].into_iter().zip([
        [-0.2558802884476004, 0.511431512516514],
        [-0.2260961647831047, -0.3150684223311854],
    ]) {
        assert!((z.0 - a).abs() < 1e-15 && (z.1 - b).abs() < 1e-15);
    }
}
