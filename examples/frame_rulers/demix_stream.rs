//! Mark both ports at the oldest word. Do not invent a prehistory on startup.
#[derive(Default)]
struct Delay {
    words: [i64; 5],
    write: usize,
    used: usize,
}

impl Delay {
    fn word(&self, i: usize) -> i128 {
        self.words[(self.write + i) % 5].into()
    }

    // The residual tests this arrival against five earlier words; the port
    // identity instead holds for every window, whether the residual is zero or not.
    fn push(&mut self, sample: i64) -> Option<([i128; 2], Option<i128>)> {
        let residual = (self.used == 5).then(|| {
            let next = super::predict_sum(self.word(0), self.word(1), self.word(3), self.word(4));
            i128::from(sample) - next
        });
        self.words[self.write] = sample;
        self.write = (self.write + 1) % 5;
        self.used = (self.used + 1).min(5);
        (self.used == 5).then(|| {
            (
                super::ports(self.word(0), self.word(2), self.word(3), self.word(4)),
                residual,
            )
        })
    }
}

pub(crate) fn run(args: impl Iterator<Item = String>) -> Result<(), &'static str> {
    let mut delay = Delay::default();
    for (k, arg) in args.enumerate() {
        let sample = arg
            .parse()
            .map_err(|_| "expected consecutive signed i64 samples")?;
        if let Some(([golden, plastic], residual)) = delay.push(sample) {
            print!(
                "arrival {k}, source {}: golden {golden}, plastic {plastic}",
                k - 4
            );
            match residual {
                None => println!("; five-word fit only"),
                Some(value) => println!("; arrival residual {value}"),
            }
        }
    }
    if delay.used < 5 {
        println!("{} of 5 samples; neither port ready", delay.used);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::super::{Parts, erasure, split};
    use super::Delay;

    fn history(mut seeds: Parts) -> [i64; 12] {
        core::array::from_fn(|_| {
            let word = i64::try_from(seeds.sample().unwrap()).unwrap();
            seeds = seeds.step().unwrap();
            word
        })
    }

    #[test]
    fn one_wrong_word_and_a_new_golden_source_can_give_the_same_golden_seeds() {
        use erasure::{CHECK, Diagnosis, diagnose};

        let original = Parts {
            golden: [2, 3],
            plastic: [1, 4, -2],
        };
        let clean = history(original);
        // Columns of the integer split, oldest tick first.
        let shifts = [
            ([1, -1], [0, 1, 0]),
            ([0, -1], [0, 2, 1]),
            ([-1, 0], [1, 0, 2]),
            ([-1, 1], [1, -1, 0]),
            ([1, 0], [-1, 0, -1]),
        ];
        for (j, (g, p)) in shifts.into_iter().enumerate() {
            for e in [-7i128, 1, 3] {
                let mut fault = clean;
                fault[j] = i64::try_from(i128::from(clean[j]) + e).unwrap();
                let fitted = split(fault[..5].try_into().unwrap());
                let changed = Parts {
                    golden: core::array::from_fn(|i| original.golden[i] + e * g[i]),
                    plastic: core::array::from_fn(|i| original.plastic[i] + e * p[i]),
                };
                assert_eq!(fitted, changed);

                let mut reader = Delay::default();
                let (at, miss) = fault
                    .iter()
                    .enumerate()
                    .find_map(|(t, &x)| {
                        let (_, residual) = reader.push(x)?;
                        residual.filter(|&r| r != 0).map(|r| (t, r))
                    })
                    .unwrap();
                // The first check is blind at j=2; the second sees it.
                assert_eq!(
                    (at, miss),
                    if j == 2 {
                        (6, 2 * e)
                    } else {
                        (5, i128::from(CHECK[j]) * e)
                    }
                );
                let Diagnosis::Replace(tick, value) = diagnose(&CHECK, &fault[..8], false) else {
                    panic!("expected one repair");
                };
                assert_eq!((tick, i128::from(fault[tick]) - i128::from(value)), (j, e));

                // Change only golden, then change plastic too so even the
                // first five *sums* are identical to the damaged recording.
                for plastic in [original.plastic, changed.plastic] {
                    let mut seeds = Parts { plastic, ..changed };
                    let tape = history(seeds);
                    assert_eq!(tape[..5] == fault[..5], plastic == changed.plastic);
                    assert_eq!(diagnose(&CHECK, &tape[..8], false), Diagnosis::Clean);
                    let mut reader = Delay::default();
                    for (t, &x) in tape.iter().enumerate() {
                        if let Some(([golden, _], residual)) = reader.push(x) {
                            assert_eq!(residual, (t >= 5).then_some(0));
                            assert_eq!(golden, seeds.golden[0]);
                            assert_eq!(split(tape[t - 4..=t].try_into().unwrap()), seeds);
                            seeds = seeds.step().unwrap();
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn a_clean_insertion_count_falsely_accuses_tick_zero() {
        use erasure::{CHECK, Diagnosis::*, diagnose};

        // Mark both endpoints. Enumerate the interior without either law.
        // At distance zero or one there is no insertable site.
        let mut one = [0; 9];
        let mut any = [0; 9];
        for n in 2..=8 {
            for inside in 0..1_u16 << (n - 1) {
                let sites = 1 | (inside << 1) | (1 << n);
                if sites & (sites >> 1) != 0 {
                    continue;
                }
                let blocked = sites | (sites << 1) | (sites >> 1);
                let free = !blocked & ((1 << n) - 1);
                one[n] += i64::from(free.count_ones() == 1);
                any[n] += i64::from(free != 0);
            }
        }
        let mut fault = [0; 9];
        fault[4] = 1;
        assert_eq!(fault[..6], one[..6]);
        assert_eq!(one[..5], any[..5]);
        assert_eq!([fault[6], one[6], any[6]], [0, 2, 3]);
        assert_eq!(any[5], 1);
        assert_eq!(diagnose(&CHECK, &any, false), Clean);
        assert_eq!(diagnose(&CHECK, &fault, false), Replace(4, 0));

        // Grant unknown seeds and one bad word, then hold out the ninth.
        let mut prefix: [i64; 8] = one[..8].try_into().unwrap();
        let diagnosis = diagnose(&CHECK, &prefix, false);
        assert_eq!(diagnosis, Replace(0, 1));
        let Replace(tick, value) = diagnosis else {
            unreachable!()
        };
        prefix[tick] = value;
        let forecast = history(split(prefix[..5].try_into().unwrap()));
        assert_eq!(forecast[..8], prefix);
        assert_eq!((forecast[8], one[8]), (4, 3));
        assert_eq!(diagnose(&CHECK, &one, false), Incompatible);
    }

    #[test]
    fn capped_gap_growth_is_pisot_and_trails_golden_by_a_fading_unit() {
        use morph::experimental::unit_law::{Growth, read};

        // Positive reals as outward-rounded bounds, scaled by 2^60.
        const ONE: i128 = 1 << 60;
        type Bound = (i128, i128);
        let mul = |a: Bound, b: Bound| ((a.0 * b.0) >> 60, (a.1 * b.1 + ONE - 1) >> 60);
        let less = |a: Bound| (ONE - a.1, ONE - a.0);
        let root5 = (5 * (ONE as u128).pow(2)).isqrt() as i128;
        let inv_root5 = (root5 / 5, (root5 + 5) / 5);
        let inv_phi = ((root5 - ONE) / 2, (root5 - ONE + 2) / 2);
        let phi = (inv_phi.0 + ONE, inv_phi.1 + ONE);
        // With t = φ^-L/√5 and φ − β = φt(1 + θ), the root solves
        // (1 + θ)(1 − ε/√5)(1 − ε/φ)^(L−1) = 1. That side is 1 − Q_L(φ − ε),
        // below one before the root and above it from there to ε = 1/φ.
        let side = |l: usize, power: Bound, theta: Bound| {
            let epsilon = mul(
                mul(mul(power, phi), inv_root5),
                (ONE + theta.0, ONE + theta.1),
            );
            assert!(epsilon.1 < inv_phi.0);
            let shrink = less(mul(epsilon, inv_phi));
            let tail = (1..l).fold((ONE, ONE), |acc, _| mul(acc, shrink));
            mul(
                mul(
                    (ONE + theta.0, ONE + theta.1),
                    less(mul(epsilon, inv_root5)),
                ),
                tail,
            )
        };
        let mut power = (ONE, ONE);
        for l in 1..=40_usize {
            power = mul(power, inv_phi);
            if l < 3 {
                continue;
            }
            // P_{1,L−1} = x^L − (1 + … + x^(L−2)), ascending.
            let mut law = vec![-1; l - 1];
            law.extend([0, 1]);
            let reading = read(&law).unwrap();
            assert_eq!(reading.residual, Growth::Pisot, "L={l}");
            let turns = if l % 2 == 0 { vec![(2, 1)] } else { vec![] };
            assert_eq!(reading.turns, turns, "L={l}");

            let n = l as i128;
            let t = mul(power, inv_root5);
            let lower = side(l, power, ((n - 1) * t.0, (n - 1) * t.1));
            let upper = side(l, power, (n * power.0, n * power.1));
            assert!(lower.1 < ONE, "L={l}");
            // θ < Lφ^-L from L = 4 on; at L = 3 plastic trails further.
            assert_eq!(upper.0 > ONE, l >= 4, "L={l}");
            assert_eq!(upper.1 < ONE, l == 3, "L={l}");
        }
    }

    #[test]
    fn causal_ports_recover_sources_across_wraps_and_report_an_independent_miss() {
        let golden = [2, 3, 5, 8, 13, 21, 34, 55, 89, 144, 233];
        let plastic = [1, 4, -2, 5, 2, 3, 7, 5, 10, 12, 15];
        for (g, p) in [
            (&golden, &plastic),
            (&golden, &[0; 11]),
            (&[0; 11], &plastic),
        ] {
            let mut delay = Delay::default();
            for k in 0..g.len() {
                let output = delay.push(g[k] + p[k]);
                if k < 4 {
                    assert_eq!(output, None);
                    continue;
                }
                let j = k - 4;
                assert_eq!(
                    output,
                    Some(([g[j].into(), p[j].into()], (k >= 5).then_some(0)))
                );
            }
        }
        let mut delay = Delay::default();
        for w in [0, 0, 0, 0, 1] {
            delay.push(w);
        }
        assert_eq!(delay.push(2), Some(([1, -1], Some(1))));

        // The prediction exceeds i64::MAX by one; the miss is still exact.
        for w in [i64::MIN, 0, 0, 0, 0] {
            delay.push(w);
        }
        assert_eq!(delay.push(i64::MAX).unwrap().1, Some(-1));
    }

    #[test]
    fn one_late_tap_leaks_a_pure_channel() {
        // Hold the newest tap back one tick, leaving the other taps unchanged.
        for (words, clean, slipped) in [
            ([1, 1, 2, 3, 5], [1, 0], [-1, 2]),
            ([1, 0, 0, 1, 0], [0, 1], [1, 0]),
        ] {
            let feed = |last| {
                let mut d = Delay::default();
                for &v in &words[..4] {
                    d.push(v);
                }
                d.push(last).unwrap().0
            };
            assert_eq!(feed(words[4]), clean);
            assert_eq!(feed(words[3]), slipped);
        }
    }
}
