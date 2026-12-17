//! The clock is part of a measurement: four samples h ticks apart see T^h, not T.
use super::{LAWS, Law};
use morph::experimental::rank::{AfterMiss, Reader, Verdict};

// Dense reference for the bounded example. At most nine ticks, |q| <= 2,
// so even tripling the largest fixture seed at each tick stays inside i64.
fn observe(law: Law, mut state: [i64; 3], h: usize) -> [i64; 4] {
    let mut samples = [state[0]; 4];
    for sample in &mut samples[1..] {
        for _ in 0..h {
            state = [state[1], state[2], law.next(state)];
        }
        *sample = state[0];
    }
    samples
}

// At unity the third power is the identity; use the stronger constant law
// rather than the unreduced characteristic.
pub(super) fn row(law: Law, h: usize) -> [i64; 4] {
    if law.q == 0 && h == 3 {
        return [0, 0, -1, 1];
    }
    law.clock()
        .stride(h.try_into().unwrap())
        .unwrap()
        .law()
        .unwrap()
}

fn residual(row: [i64; 4], samples: [i64; 4]) -> i128 {
    row.into_iter()
        .zip(samples)
        .map(|(w, x)| i128::from(w) * i128::from(x))
        .sum()
}

// Four raw counts, three ticks apart. At the forward fold the stride multipliers
// are 4 and a double -1/2, so the row is (S-4)(2S+1)^2. Reversing the clock
// tests the reciprocal fold without rescaling any measured amplitude.
fn fold_read(mut samples: [i64; 4], reciprocal: bool) -> i128 {
    if reciprocal {
        samples.reverse();
    }
    residual([-4, -15, -12, 4], samples)
}

#[derive(Debug, PartialEq)]
enum Lift {
    Unique([i128; 3]),
    Ambiguous,
    Impossible,
}

// Three impulse histories give the integer map from dense seeds to coarse
// samples. The first read is s0 itself; only a two-by-two solve remains.
fn lift(law: Law, h: usize, [s0, s1, s2]: [i64; 3]) -> Lift {
    let [a, b, c] =
        [[1, 0, 0], [0, 1, 0], [0, 0, 1]].map(|seed| observe(law, seed, h).map(i128::from));
    let x = i128::from(s0);
    let u = i128::from(s1) - a[1] * x;
    let v = i128::from(s2) - a[2] * x;
    let det = b[1] * c[2] - c[1] * b[2];
    if det == 0 {
        // Only q=0 at stride three: both free columns vanish.
        return if u == 0 && v == 0 {
            Lift::Ambiguous
        } else {
            Lift::Impossible
        };
    }
    let y = u * c[2] - c[1] * v;
    let z = b[1] * v - u * b[2];
    if y % det != 0 || z % det != 0 {
        Lift::Impossible
    } else {
        Lift::Unique([x, y / det, z / det])
    }
}

pub(super) fn run() {
    let plastic = Law {
        q: 1,
        reciprocal: false,
    };
    let samples = observe(plastic, [3, -2, 1], 2);
    let weights = row(plastic, 2);
    let mut reader = Reader::new(vec![weights.to_vec()], 4, 0, AfterMiss::Slide).unwrap();
    assert_eq!(
        samples.into_iter().map(|word| reader.push(word)).last(),
        Some(Verdict::Forecast { law: 0, value: 2 }),
    );
    println!(
        "stride 2: {samples:?}; unit-tick residual {}, stride residual {}, error gain {}; dense seeds {:?}",
        residual(row(plastic, 1), samples),
        residual(weights, samples),
        weights.map(i64::abs).iter().sum::<i64>(),
        lift(plastic, 2, [samples[0], samples[1], samples[2]])
    );
    let zero = LAWS.iter().find(|law| law.q == 0).unwrap();
    println!(
        "stride 3: two phases hidden at q=0: {:?}; q=2 coarse [0,1,2]: {:?}",
        lift(*zero, 3, [3; 3]),
        lift(
            Law {
                q: 2,
                reciprocal: false
            },
            3,
            [0, 1, 2]
        )
    );
    // Fold tape on this stride: 4^j + 8(1+j)(-1/2)^j, including shear.
    let fold = [9, -4, 22, 60];
    let partner = observe(plastic, [1, 0, 0], 3);
    let mixed = std::array::from_fn(|i| fold[i] + partner[i]);
    let contrast = fold_read(mixed, false);
    assert_eq!(contrast, -23 * i128::from(partner[1]));
    println!(
        "fold + plastic at ticks 0,3,6,9: {mixed:?}; contrast {contrast} = -23 times the plastic word {} at tick 3",
        partner[1]
    );

    // Freeze the alternative forecasts before a fifth word is delivered.
    super::visit(&LAWS, &[0, 1, -2], &[2], false, LAWS.len(), |i, _, next| {
        println!("dense [0, 1, -2, 2]: {:?} predicts {next}", LAWS[i].label());
    })
    .unwrap();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stride_three_cancels_fold_shear_but_retains_each_named_partner() {
        // Independent fold basis on j=0..3: 4^j, 8(-1/2)^j, 8j(-1/2)^j.
        for law in LAWS {
            let gain = morph::cubic::discriminant([-1, -law.q, 0]).unwrap();
            for mut fold in [[1, 4, 16, 64], [8, -4, 2, -1], [0, -4, 4, -3]] {
                if law.reciprocal {
                    fold.reverse();
                }
                assert_eq!(fold_read(fold, law.reciprocal), 0);
                for seed in [[1, 0, 0], [0, 1, 0], [0, 0, 1]] {
                    let s = observe(law, seed, 3);
                    let mixed = std::array::from_fn(|i| s[i] + fold[i]);
                    let word = s[if law.reciprocal { 2 } else { 1 }];
                    assert_eq!(fold_read(mixed, law.reciprocal), gain * i128::from(word));
                }
            }
        }
        assert_eq!(fold_read([-1, -1, -1, 1], false), 35); // Sharp at ±1.
        assert_eq!(fold_read([1, -1, -1, -1], true), 35);
        let unity = Law::new(0, false);
        assert_eq!(observe(unity, [0, 1, 0], 3), [0; 4]); // Invisible phase.
        assert_eq!(observe(unity, [1, 0, 0], 3), [1; 4]);
    }

    #[test]
    fn a_fifth_word_separates_the_held_families_only_when_their_forecasts_differ() {
        let mask = |law| 1_u16 << LAWS.iter().position(|&item| item == law).unwrap();
        let forward = mask(Law::new(2, false));
        let reciprocal = mask(Law::new(1, true));
        let read = |words: &[i16]| super::super::read(words, false).unwrap();
        let prefix = read(&[0, 1, -2, 2]);
        assert_eq!(prefix.laws, forward | reciprocal);
        assert_eq!(prefix.next, [-3, -1].into());
        for (word, laws) in [(-3, forward), (-1, reciprocal), (-2, 0)] {
            assert_eq!(read(&[0, 1, -2, 2, word]).laws, laws);
        }
        let silent = read(&[0; 4]);
        assert_eq!(silent.laws.count_ones() as usize, LAWS.len());
        assert_eq!(silent.next, [0].into());
        assert_eq!(read(&[0; 5]), silent);
    }

    #[test]
    fn coarse_observations_recover_integer_seeds_or_expose_aliases() {
        for law in LAWS {
            let inverse = Law {
                reciprocal: !law.reciprocal,
                ..law
            };
            for h in 1..=3 {
                let weights = row(law, h);
                for x in -1..=1 {
                    for y in -1..=1 {
                        for z in -1..=1 {
                            let seed = [x, y, z];
                            let s = observe(law, seed, h);
                            assert_eq!(residual(weights, s), 0);
                            assert_eq!(residual(row(inverse, h), [s[3], s[2], s[1], s[0]]), 0);
                            let recovered = lift(law, h, [s[0], s[1], s[2]]);
                            if h == 3 && law.q == 0 {
                                assert_eq!(s, [x; 4]);
                                assert_eq!(recovered, Lift::Ambiguous);
                            } else {
                                assert_eq!(recovered, Lift::Unique(seed.map(i128::from)));
                            }
                        }
                    }
                }
                // A one-count perturbation aligned with the signs attains the bound.
                let gain: i64 = weights.into_iter().map(i64::abs).sum();
                assert_eq!(
                    residual(weights, weights.map(i64::signum)),
                    i128::from(gain)
                );
            }
        }
    }

    #[test]
    fn a_zero_coarse_residual_need_not_lift_to_dense_integers() {
        for law in LAWS.into_iter().filter(|law| law.q.abs() == 2) {
            let [_, b, c, _] = row(law, 3);
            let sample = [0, 1, 2, -(b + 2 * c)];
            assert_eq!(residual(row(law, 3), sample), 0);
            assert_eq!(lift(law, 3, [0, 1, 2]), Lift::Impossible);
            let valid = (0..4)
                .flat_map(|u| (0..4).map(move |v| [0, u, v]))
                .filter(|&coarse| matches!(lift(law, 3, coarse), Lift::Unique(_)))
                .count();
            assert_eq!(valid, 2); // Index 8, not the whole coarse lattice.
        }
        assert_eq!(
            lift(
                Law {
                    q: 0,
                    reciprocal: false
                },
                3,
                [0, 1, 0]
            ),
            Lift::Impossible
        );
    }
}
