//! Independent Born tables and Schmidt spectra for two small local-meter menus.

const SITES: usize = 4;
const MAX_MODULUS: usize = 4;
const MAX_WORDS: usize = MAX_MODULUS.pow(SITES as u32);
const MAX_SIDE: usize = MAX_MODULUS * MAX_MODULUS;
type Word = [usize; SITES];
type Amplitudes = [i32; MAX_WORDS];

#[derive(Clone, Copy)]
enum Setting {
    Position,
    FourierExceptC,
    FourierExceptB,
}

const MENU: [Setting; 3] = [
    Setting::Position,
    Setting::FourierExceptC,
    Setting::FourierExceptB,
];

impl Setting {
    fn fourier(self) -> [bool; SITES] {
        match self {
            Self::Position => [false; SITES],
            Self::FourierExceptC => [true, true, false, true],
            Self::FourierExceptB => [true, false, true, true],
        }
    }

    fn passes(self, [a, b, c, d]: Word, m: usize) -> bool {
        match self {
            Self::Position => (a + b + c + d).is_multiple_of(m),
            Self::FourierExceptC => a == d && b == (a + m / 2 * c) % m,
            Self::FourierExceptB => a == d && c == (d + m / 2 * b) % m,
        }
    }

    // The relative phase this table is needed to see. Each rival is the
    // equal mixture of the target and this involution applied to the target.
    fn twist(self, psi: &Amplitudes, m: usize, index: usize) -> i32 {
        let [a, b, c, _] = digits(index, m);
        match self {
            Self::Position => psi[index - a + (a + m / 2) % m],
            Self::FourierExceptC => parity_sign(b) * psi[index],
            Self::FourierExceptB => parity_sign(c) * psi[index],
        }
    }
}

fn digits(mut index: usize, m: usize) -> Word {
    std::array::from_fn(|_| {
        let digit = index % m;
        index /= m;
        digit
    })
}

fn parity_sign(n: usize) -> i32 {
    if n.is_multiple_of(2) { 1 } else { -1 }
}

fn target(m: usize) -> Amplitudes {
    std::array::from_fn(|index| {
        let [a, b, c, d] = digits(index, m);
        if index < m.pow(SITES as u32) && (a + b + c + d).is_multiple_of(m) {
            parity_sign(b * c)
        } else {
            0
        }
    })
}

fn born(state: &Amplitudes, setting: Setting, m: usize) -> [i32; MAX_WORDS] {
    let fourier = setting.fourier();
    let words = m.pow(SITES as u32);
    std::array::from_fn(|outcome| {
        if outcome >= words {
            return 0;
        }
        let out = digits(outcome, m);
        let (mut real, mut imag) = (0, 0);
        'inputs: for (index, &a) in state[..words].iter().enumerate().filter(|&(_, a)| *a != 0) {
            let input = digits(index, m);
            let mut exponent = 0;
            for (site, &x) in input.iter().enumerate() {
                if fourier[site] {
                    exponent += out[site] * x;
                } else if out[site] != x {
                    continue 'inputs;
                }
            }
            // Fourier bras contribute exp(−2πi * exponent/m).
            const FOURIER_ORDER: usize = 4;
            match (exponent * (FOURIER_ORDER / m)) % FOURIER_ORDER {
                0 => real += a,
                1 => imag -= a,
                2 => real -= a,
                _ => imag += a,
            }
        }
        real * real + imag * imag
    })
}

fn assert_flat_spectrum(state: &Amplitudes, m: usize, rank: i32) {
    // Flatten actual amplitudes with ab as columns and cd as rows.
    // Check R² = (Tr R / rank) R for R = MᵀM instead of assuming sum blocks.
    let side = m * m;
    let gram: [[i32; MAX_SIDE]; MAX_SIDE] = std::array::from_fn(|i| {
        std::array::from_fn(|j| {
            if i < side && j < side {
                state[..side * side]
                    .chunks_exact(side)
                    .map(|row| row[i] * row[j])
                    .sum()
            } else {
                0
            }
        })
    });
    let norm: i32 = (0..side).map(|i| gram[i][i]).sum();
    assert!(norm > 0);
    for row in &gram[..side] {
        for j in 0..side {
            let square: i32 = (0..side).map(|k| row[k] * gram[k][j]).sum();
            assert_eq!(rank * square, norm * row[j]);
        }
    }
}

#[test]
fn full_tables_lose_a_rank_m_rival_only_with_all_three_settings() {
    for m in [2, MAX_MODULUS] {
        let psi = target(m);
        assert_flat_spectrum(&psi, m, 2 * m as i32);
        let tables = MENU.map(|setting| born(&psi, setting, m));
        let words = m.pow(SITES as u32);
        for (test, (setting, ideal)) in MENU.into_iter().zip(&tables).enumerate() {
            for (index, &weight) in ideal[..words].iter().enumerate() {
                let expected = if setting.passes(digits(index, m), m) {
                    if test == 0 { 1 } else { (m * m).pow(2) as i32 }
                } else {
                    0
                };
                assert_eq!(weight, expected);
            }

            let twisted = std::array::from_fn(|i| {
                if i < words {
                    setting.twist(&psi, m, i)
                } else {
                    0
                }
            });
            for sign in [-1, 1] {
                let projected = std::array::from_fn(|i| psi[i] + sign * twisted[i]);
                assert_flat_spectrum(&projected, m, m as i32);
            }
            // Measuring and ignoring the involution sign gives precisely this
            // mixture; check every cell of both surviving tables, not just totals.
            for (read, (meter, reference)) in MENU.into_iter().zip(&tables).enumerate() {
                let twin = born(&twisted, meter, m);
                if read == test {
                    for (a, b) in reference.iter().zip(twin) {
                        if *a != 0 {
                            assert_eq!(b, 0);
                        }
                    }
                    assert_eq!(twin.iter().sum::<i32>(), reference.iter().sum::<i32>());
                } else {
                    assert_eq!(twin, *reference);
                }
            }
        }
    }
}

#[test]
fn all_preparations_are_charged_at_the_certificate_cutoff() {
    const SHOTS: i32 = 1024;
    // One-sided simultaneous 95% sampling error and an independent bias bound.
    const SAMPLE_PER_MILLE: i32 = 45;
    const BIAS_PER_MILLE: i32 = 10;
    const PER_MILLE: i32 = 1000;
    const INCOMPLETE_CASES: [(i32, bool); 2] = [(64, true), (128, false)];
    let m = MAX_MODULUS;
    let psi = target(m);
    for (missing, should_certify) in INCOMPLETE_CASES {
        let mut failures = 0;
        for setting in MENU {
            let table = born(&psi, setting, m);
            let total: i32 = table.iter().sum();
            let mut pass = 0;
            for (word, w) in table.into_iter().enumerate() {
                let scaled = w * (SHOTS - missing);
                assert_eq!(scaled % total, 0);
                if setting.passes(digits(word, m), m) {
                    pass += scaled / total;
                }
            }
            failures += SHOTS - pass;
        }
        let allowances = MENU.len() as i32 * SHOTS * (SAMPLE_PER_MILLE + BIAS_PER_MILLE);
        let error_bound = PER_MILLE * failures + allowances;
        assert_eq!(2 * error_bound < PER_MILLE * SHOTS, should_certify);
    }
}
