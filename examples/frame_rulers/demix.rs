//! Five time samples of a sum, not six coefficients of a field product.
use morph::experimental::frame::SixRegister;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Parts {
    golden: [i128; 2],
    plastic: [i128; 3],
}

// Output is anchored at the oldest tick, available only on receipt of the fifth word.
// Widen before subtracting: every linear form here fits i128 for any five i64s.
fn split(words: [i64; 5]) -> Parts {
    split_wide(words.map(i128::from))
}

fn ports(oldest: i128, second_delay: i128, first_delay: i128, newest: i128) -> [i128; 2] {
    let plastic = second_delay + first_delay - newest;
    [oldest - plastic, plastic]
}

// The six-beat experiment subtracts a recovered phase first. Those corrected
// counts can exceed i64, but are still bounded linear forms of seven i64 inputs.
fn split_wide([s0, s1, s2, s3, s4]: [i128; 5]) -> Parts {
    let [a, c] = ports(s0, s2, s3, s4);
    let b = s3 - s1 - s0;
    Parts {
        golden: [a, b],
        plastic: [c, s1 - b, s2 - a - b],
    }
}

// Golden plus plastic, oldest first. Only these four taps of [u,v,a,b,c]
// matter. Keep the prediction wide: a residual can use it even when a step
// cannot store it. All taps here are widened i64 samples.
fn predict_sum(u: i128, v: i128, b: i128, c: i128) -> i128 {
    c - u + 2 * (b - v)
}

// GF = E⁵ − E⁴ − 2E³ + 2E + 1, which acts as E on period-two words.
fn split_two_cycle(words: [i64; 7]) -> (Parts, [i128; 2]) {
    let s = words.map(i128::from);
    let contrast = |i: usize| s[i + 5] - predict_sum(s[i], s[i + 1], s[i + 3], s[i + 4]);
    let phases = [contrast(1), contrast(0)];
    let motion = split_wide(core::array::from_fn(|i| s[i] - phases[i % 2]));
    (motion, phases)
}

fn golden_step([a, b]: [i128; 2]) -> Option<[i128; 2]> {
    Some([b, a.checked_add(b)?])
}

fn plastic_step([c, d, e]: [i128; 3]) -> Option<[i128; 3]> {
    Some([d, e, c.checked_add(d)?])
}

impl Parts {
    fn sample(self) -> Option<i128> {
        self.golden[0].checked_add(self.plastic[0])
    }

    fn step(self) -> Option<Self> {
        Some(Self {
            golden: golden_step(self.golden)?,
            plastic: plastic_step(self.plastic)?,
        })
    }
}

// Ordinary elimination: subtract the golden recurrence from each successive triple.
// The three remaining equations for the plastic seeds are e-d-c, c-e, and -c.
fn eliminate(words: [i64; 5]) -> Parts {
    let s = words.map(i128::from);
    let [r, t, u]: [i128; 3] = core::array::from_fn(|i| s[i + 2] - s[i + 1] - s[i]);
    let (c, d, e) = (-u, -t - r, -u - t);
    Parts {
        golden: [s[0] - c, s[1] - d],
        plastic: [c, d, e],
    }
}

// Build independent raw histories, sum, then give the decoder only their sum.
fn verify_seeds([a, b, c, d, e]: [i64; 5]) {
    let mut g = [0i64; 12];
    let mut p = [0i64; 12];
    g[..2].copy_from_slice(&[a, b]);
    p[..3].copy_from_slice(&[c, d, e]);
    // Called only on the signed grid -2..=2 for twelve ticks.
    for j in 2..g.len() {
        g[j] = g[j - 1] + g[j - 2];
    }
    for j in 3..p.len() {
        p[j] = p[j - 2] + p[j - 3];
    }
    let observed: [i64; 12] = core::array::from_fn(|i| g[i] + p[i]);
    erasure::check_seed(&observed);
    let mut decoded = split(observed[..5].try_into().unwrap());
    for (j, window) in observed.windows(5).enumerate() {
        let w = window.try_into().unwrap();
        assert_eq!(decoded.golden, [g[j], g[j + 1]].map(i128::from));
        assert_eq!(decoded.plastic, [p[j], p[j + 1], p[j + 2]].map(i128::from));
        assert_eq!(split(w), decoded);
        assert_eq!(eliminate(w), decoded);
        assert_eq!(decoded.sample(), Some(i128::from(w[0])));
        decoded = decoded.step().unwrap();
    }
}

#[path = "balance.rs"]
mod balance;
#[path = "charge_bank.rs"]
mod charge_bank;
#[path = "detector.rs"]
mod detector;
#[path = "drift.rs"]
mod drift;
#[path = "electrode.rs"]
pub(super) mod electrode;
#[path = "erasure.rs"]
mod erasure;
#[path = "demix/ladder.rs"]
pub(super) mod ladder;
#[cfg(test)]
#[path = "mixed_stride.rs"]
mod mixed_stride;
#[path = "orientations.rs"]
mod orientations;
#[path = "products.rs"]
mod products;
#[cfg(test)]
#[path = "reverse_error.rs"]
mod reverse_error;
#[path = "six_beat.rs"]
mod six_beat;
#[path = "demix_stream.rs"]
pub(super) mod stream;
#[path = "symmetry.rs"]
mod symmetry;

pub(super) fn run() {
    for mut code in 0..5usize.pow(5) {
        verify_seeds(core::array::from_fn(|_| {
            let digit = (code % 5) as i64 - 2;
            code /= 5;
            digit
        }));
    }
    let words = [3, 7, 3, 13, 15];
    let mut state = split(words);
    println!(
        "3125 independent seed states matched; at fifth sample {words:?} -> tick-zero seeds {:?} + {:?}",
        state.golden, state.plastic
    );
    for y in words {
        assert_eq!(state.sample(), Some(i128::from(y)));
        state = state.step().unwrap();
    }
    let predicted = state.sample().unwrap();
    assert_eq!(predicted, 24);
    println!(
        "sixth sample: predicted {predicted}; an observed 25 differs by 1; the first five readings alone cannot test the model"
    );
    let (motion, phases) = split_two_cycle([7, 6, 7, 12, 19, 23, 45]);
    println!(
        "seven readings with a two-cycle: tick-zero seeds {:?} + {:?}, phase words {phases:?}",
        motion.golden, motion.plastic
    );
    let noise = split([1, 0, -1, -1, 1]);
    assert_eq!((noise.golden[0], noise.plastic[0]), (4, -3));
    println!("oldest outputs: per-sample noise ≤ 1 can give simultaneous errors +4 and -3");

    // Q = E³-E+1 in place of P. Eliminating the three plastic seeds leaves
    // u = 2a+b and v = a+3b; reuse the strict integral port, not its noise repair.
    for (w, expect) in [([3, 7, 3, 11, 7], Some([2, 3])), ([0, 0, 0, 0, 1], None)] {
        let [s0, s1, s2, s3, s4]: [i64; 5] = w;
        let (u, v) = (s3 - s1 + s0, s4 - s2 + s1); // bounded controls above
        let pair =
            SixRegister::from_plastic_pair([u, 0, 0], [v, 0, 0]).map(|r| [r.0[0][0], r.0[1][0]]);
        assert_eq!(pair, expect);
        println!("reflected plastic {w:?}: reduced reads ({u},{v}), integral golden pair {pair:?}");
    }
    detector::run();
    erasure::controls();
    products::run();
    charge_bank::run();
    orientations::run();
    six_beat::run();
    symmetry::run();
    balance::run();
    drift::run();
}

#[cfg(test)]
#[path = "demix/centers.rs"]
mod centers;

#[cfg(test)]
#[path = "demix/ringdown.rs"]
mod ringdown;

#[cfg(test)]
#[path = "demix/side_root_collision.rs"]
mod side_root_collision;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn any_five_words_reconstruct_before_the_next_reveal() {
        for mut mask in 0..3usize.pow(5) {
            let words = core::array::from_fn(|_| {
                let value = (mask % 3) as i64 - 1;
                mask /= 3;
                value
            });
            let mut parts = split(words);
            for y in words {
                assert_eq!(parts.sample(), Some(i128::from(y)));
                parts = parts.step().unwrap();
            }
            let [a, b, _, d, e] = words.map(i128::from);
            // The product recurrence (E²−E−1)(E³−E−1) predicts a sixth word.
            assert_eq!(parts.sample(), Some(predict_sum(a, b, d, e)));
        }
    }

    #[test]
    fn two_cycle_reconstructs_both_phases_and_predicts_an_unused_word() {
        let (mut g, mut p) = ([2, 3], [1, 4, -2]);
        let phases = [4, -1];
        let observed: [i64; 8] = core::array::from_fn(|i| {
            let word = g[0] + p[0] + phases[i % 2];
            g = [g[1], g[0] + g[1]];
            p = [p[1], p[2], p[0] + p[1]];
            word
        });
        for (start, golden, plastic, phases) in [
            (0, [2, 3], [1, 4, -2], [4, -1]),
            (1, [3, 5], [4, -2, 5], [-1, 4]),
        ] {
            let (mut motion, recovered) =
                split_two_cycle(observed[start..start + 7].try_into().unwrap());
            assert_eq!(motion, Parts { golden, plastic });
            assert_eq!(recovered, phases);
            for (i, &word) in observed[start..].iter().enumerate() {
                assert_eq!(
                    motion.sample().unwrap() + recovered[i % 2],
                    i128::from(word)
                );
                motion = motion.step().unwrap();
            }
        }
    }

    #[test]
    fn golden_short_arm_window_prices_two_cycle_separation() {
        use morph::experimental::cartan::determinant;

        for (b, index) in [(2, 1), (3, 0), (4, 3), (6, 5)] {
            let n = b + 5;
            let mut window = vec![vec![0; n]; n];
            for column in 0..n {
                let mut rung = vec![0; n];
                let mut golden = [0, 0];
                let mut phases = [0, 0];
                match column {
                    0..2 => golden[column] = 1,
                    c if c < n - 2 => rung[c - 2] = 1,
                    c => phases[c - (n - 2)] = 1,
                }
                // P_{1,b} = x^(b+1) − (1 + … + x^(b−1)).
                for i in b + 1..n {
                    rung[i] = rung[i - b - 1..i - 1].iter().sum();
                }
                for (i, row) in window.iter_mut().enumerate() {
                    row[column] = rung[i] + golden[0] + phases[i % 2];
                    golden = [golden[1], golden[0] + golden[1]];
                }
            }
            assert_eq!(determinant(&window).unwrap().abs(), index, "b={b}");
            if b == 3 {
                // The alternating rung seeds [1,-1,1,-1] and opposite phases cancel.
                for row in &window {
                    assert_eq!(row[2] - row[3] + row[4] - row[5] - row[6] + row[7], 0);
                }
                window.pop();
                for row in &mut window {
                    row.pop();
                }
                assert_ne!(determinant(&window), Some(0));
            } else if b == 4 {
                // (1+E)GP ≡ 3(1+E) mod (E²−1). The two contrasts
                // must sum to a multiple of 3 for any integer phase words.
                let sum = |s: [i64; 9]| {
                    [1, 3, 3, 2, 1, -2, -3, 0, 1]
                        .into_iter()
                        .zip(s)
                        .map(|(a, b)| a * b)
                        .sum::<i64>()
                };
                for (j, _) in window[0].iter().enumerate() {
                    assert_eq!(sum(core::array::from_fn(|i| window[i][j])) % 3, 0);
                }
                assert_eq!(sum([0, 0, 0, 0, 0, 0, 0, 0, 1]), 1);
            }
        }
    }

    #[test]
    fn a_provisional_level_shifts_both_seed_sets_until_the_third_difference() {
        use morph::experimental::rank::{
            LevelClock, LevelRepair, correct_delayed, restore_delayed,
        };

        let law = [1, 2, 0, -2, -1, 1];
        let delta = [-1; 4];
        let mut clock = LevelClock::new(&law, &delta).unwrap();
        assert_eq!(
            [(); 3].map(|_| clock.step().unwrap().coefficient),
            [1, 1, 3]
        );
        // 00001 continues 1,3,5. Only the first transmission was increased.
        let rows = [Some(1), Some(-2), Some(-2)];
        let early = restore_delayed(&law, &delta, &rows[..1]).unwrap();
        assert_eq!(early.history, [1, 1, 1, 1, 2]);
        for n in 1..=2 {
            assert_eq!(
                correct_delayed(&law, &delta, &rows[..n], 1),
                Ok(LevelRepair::Ambiguous)
            );
        }
        let LevelRepair::Unique {
            history,
            mismatches,
        } = correct_delayed(&law, &delta, &rows, 1).unwrap()
        else {
            panic!("two honest differences should decide");
        };
        assert_eq!(mismatches, [1]);
        assert_eq!(history, [0, 0, 0, 0, 1]);
        let wrong = split(early.history.try_into().unwrap());
        let actual = split(history.try_into().unwrap());
        let g = [0, 1].map(|i| wrong.golden[i] - actual.golden[i]);
        let p = [0, 1, 2].map(|i| wrong.plastic[i] - actual.plastic[i]);
        assert_eq!((g, p), ([0, -1], [1, 2, 2]));
    }

    #[test]
    fn wide_seeds_survive_a_handoff_but_steps_can_exhaust_the_word() {
        let words = [i64::MAX, 0, i64::MIN, i64::MIN, i64::MAX];
        let mut parts = split(words);
        assert!(parts.golden[0] > i128::from(i64::MAX));
        for y in words {
            assert_eq!(parts.sample(), Some(i128::from(y)));
            parts = parts.step().unwrap();
        }
        assert_eq!(golden_step([i128::MAX, 1]), None);
        assert_eq!(plastic_step([i128::MIN, -1, 0]), None);
        assert_eq!(
            Parts {
                golden: [i128::MAX, 0],
                plastic: [1, 0, 0]
            }
            .sample(),
            None
        );
    }
}
