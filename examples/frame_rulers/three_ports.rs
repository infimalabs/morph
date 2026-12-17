use morph::experimental::unified::UnifiedLaw;
use std::f64::consts::TAU;

#[cfg(test)]
#[path = "beam_fold.rs"]
mod beam_fold;

fn powers(turns: [f64; 3]) -> [f64; 3] {
    core::array::from_fn(|k| {
        let (mut real, mut imag) = (0.0, 0.0);
        for (j, input) in turns.into_iter().enumerate() {
            let (s, c) = (TAU * (input - (k * j) as f64 / 3.0)).sin_cos();
            real += c;
            imag += s;
        }
        (real * real + imag * imag) / 9.0
    })
}

fn delayed_powers(delays: [f64; 3], first_gap: f64) -> [f64; 3] {
    let frequency = first_gap / (delays[1] - delays[0]);
    powers(delays.map(|d| frequency * d))
}

fn morphic() -> [(&'static str, f64); 2] {
    let plastic = UnifiedLaw::forward(1.0).unwrap().rest().unwrap().root;
    let golden = (1.0 + 5.0_f64.sqrt()) / 2.0;
    [("plastic", plastic), ("golden", golden)]
}

fn average_unlocked() -> [f64; 3] {
    let mut sum = [0.0; 3];
    let phases = [0.0, 1.0 / 3.0, 2.0 / 3.0];
    for a in phases {
        for b in phases {
            for (sum, power) in sum.iter_mut().zip(powers([0.0, a, b])) {
                *sum += power;
            }
        }
    }
    sum.map(|p| p / 9.0)
}

pub(super) fn run() {
    println!("unit input power | port 0   port 1   port 2 | first relative phase = 1/3 cycle");
    let report = |name, [a, b, c]: [f64; 3]| println!("{name:14}   {a:.6} {b:.6} {c:.6}");
    for (name, gamma) in morphic() {
        report(name, delayed_powers([1.0, gamma, gamma * gamma], 1.0 / 3.0));
    }
    report("commensurate", delayed_powers([1.0, 2.0, 3.0], 1.0 / 3.0));
    report("phase average", average_unlocked());
}

// Columns are branch powers, then the two ports of each balanced combiner.
fn analyzer(a: [f64; 2], b: [f64; 2]) -> [[f64; 2]; 3] {
    let power = |[x, y]: [f64; 2]| x * x + y * y;
    let balanced =
        |[x, y]: [f64; 2]| [1.0, -1.0].map(|sign| power([a[0] + sign * x, a[1] + sign * y]) / 2.0);
    [[power(a), power(b)], balanced(b), balanced([-b[1], b[0]])]
}

pub(super) fn phase_ports() {
    println!("relative phase | branch powers | balanced (+,−) | quarter-shifted (+,−)");
    let mut mean = [[0.0; 2]; 3];
    for (name, b) in [
        ("equal", [1.0, 0.0]),
        ("opposite", [-1.0, 0.0]),
        ("+quarter", [0.0, 1.0]),
        ("-quarter", [0.0, -1.0]),
    ] {
        let rows = analyzer([1.0, 0.0], b);
        println!("{name:14} {rows:?}");
        for (avg, pair) in mean.iter_mut().zip(rows) {
            for (v, p) in avg.iter_mut().zip(pair) {
                *v += p / 4.0;
            }
        }
    }
    println!("phase average  {mean:?}");
}

#[cfg(test)]
mod tests {
    use super::*;

    fn near(actual: f64, expected: f64) {
        assert!((actual - expected).abs() < 1e-13, "{actual} != {expected}");
    }

    #[test]
    fn phase_analyzer_keeps_both_coherences_and_total_power() {
        for (a, b) in [
            ([3.0, 4.0], [1.0, -2.0]),
            ([0.0, 0.0], [2.0, 1.0]),
            ([1.0, 0.0], [0.0, 1.0]),
        ] {
            let [direct, real, quarter] = analyzer(a, b);
            let total = direct[0] + direct[1];
            assert_eq!([real.iter().sum::<f64>(), quarter.iter().sum()], [total; 2]);
            let [x, y, z] = [
                real[0] - real[1],
                quarter[1] - quarter[0],
                direct[0] - direct[1],
            ];
            assert_eq!(x, 2.0 * (a[0] * b[0] + a[1] * b[1]));
            assert_eq!(y, 2.0 * (a[0] * b[1] - a[1] * b[0]));
            assert_eq!(x * x + y * y + z * z, total * total);
        }
        let mut b = [1.0, 0.0];
        let mut sums = [[0.0; 2]; 2];
        for _ in 0..4 {
            let [branch, p, q] = analyzer([1.0, 0.0], b);
            assert_eq!(branch, [1.0; 2]);
            for (s, pair) in sums.iter_mut().zip([p, q]) {
                for (v, p) in s.iter_mut().zip(pair) {
                    *v += p;
                }
            }
            b = [-b[1], b[0]];
        }
        assert_eq!(sums, [[4.0; 2]; 2]);
    }

    #[test]
    fn partner_clock_can_hide_two_active_amplitudes() {
        // Cosines at integer quarter turns, with no floating-point phase error.
        let quarter = [1, 0, -1, 0];
        let tick = |[u, v]: [i32; 2], k: usize| u * quarter[k % 4] + v * quarter[(5 * k) % 4];
        for k in 0..4 {
            assert_eq!(tick([2, -1], k), tick([-3, 4], k));
            assert_eq!(tick([2, -2], k), 0);
        }
        // Both gains are absorbed into the signed amplitudes. Keep the same
        // port for the extra reading; only its sampling time changes.
        let row = |delay: f64| [1.0, 5.0].map(|m| (m * TAU * delay / 4.0).cos());
        let read = |[a, b]: [f64; 2], [u, v]: [f64; 2]| a * u + b * v;
        let recover = |[a, b]: [f64; 2], y0, y1, noise, tolerance| {
            let det = b - a;
            if det == 0.0 {
                return Err("dependent readings");
            }
            if noise * (1.0 + a.abs().max(b.abs())) > tolerance * det.abs() {
                return Err("amplitudes below requested resolution");
            }
            Ok([(b * y0 - y1) / det, (y1 - a * y0) / det])
        };
        let half = row(0.5);
        near(read(half, [2.0, -2.0]), 2.0 * 2.0_f64.sqrt());
        for uv in [[2.0, -1.0], [-3.0, 4.0], [2.0, -2.0]] {
            let y0 = uv[0] + uv[1];
            let y1 = read(half, uv);
            let recovered = recover(half, y0, y1, 0.001, 0.002).unwrap();
            near(recovered[0], uv[0]);
            near(recovered[1], uv[1]);
            assert_eq!(
                recover(row(0.0), y0, y0, 0.0, 0.002),
                Err("dependent readings")
            );
            let early = row(0.001);
            assert_eq!(
                recover(early, y0, read(early, uv), 0.001, 0.002),
                Err("amplitudes below requested resolution")
            );
        }
    }

    #[test]
    fn passive_voltage_distinguishes_the_shunted_frequency_ratio() {
        let frequency = |u: f64, v: f64, b: f64| {
            // Advance one time unit by the Taylor series of the circuit itself.
            let mut state = [0.0, 0.0, 1.0];
            let mut voltage = [0.0; 4];
            for time in 1..=19 {
                let mut term = state;
                for n in 1..=26 {
                    let [left, right, current] = term;
                    term = [-u * current, v * current - b * right, left - right]
                        .map(|x| x / f64::from(n));
                    for (value, increment) in state.iter_mut().zip(term) {
                        *value += increment;
                    }
                }
                if time >= 16 {
                    voltage[time - 16] = state[0];
                }
            }
            let [a, c, d, e] = voltage;
            let p = c * c - a * d;
            let q = d * d - c * e;
            assert!(p > 0.0 && q > 0.0);
            ((c * d - a * e) / (2.0 * (p * q).sqrt())).acos()
        };

        let rho = morphic()[0].1;
        let omega = (3.0 * rho * rho - 4.0).sqrt() / 2.0;
        for (b, first, second) in [(2.0, omega, rho * omega), (0.0, 1.0 / 3.0_f64.sqrt(), 1.0)] {
            assert!((frequency(17.0 / 54.0, 1.0 / 54.0, b) - first).abs() < 1e-9);
            assert!((frequency(0.5, 0.5, b) - second).abs() < 1e-9);
        }
    }

    #[test]
    fn first_phase_alignment_does_not_sort_morphic_delays() {
        for (_, gamma) in morphic() {
            let delays = [1.0, gamma, gamma * gamma];
            for relative in [-2.0 / 3.0, -1.0 / 3.0, 0.0, 1.0 / 3.0, 0.5, 2.0 / 3.0] {
                let p = delayed_powers(delays, relative);
                near(p.into_iter().sum(), 1.0);
                if relative == 1.0 / 3.0 {
                    let target = (5.0 + 4.0 * (TAU * (gamma - 1.0) / 3.0).cos()) / 9.0;
                    near(p[1], target);
                    near(p[0] + p[2], 1.0 - target);
                    assert!(p[1] > p[0] && p[1] > p[2] && target < 0.99);
                }
            }
        }
    }

    #[test]
    fn commensurate_delays_sort_and_independent_phases_do_not() {
        for n in -4_i32..=4 {
            let p = delayed_powers([1.0, 2.0, 3.0], f64::from(n) / 3.0);
            let selected = n.rem_euclid(3) as usize;
            for (port, power) in p.into_iter().enumerate() {
                near(power, if port == selected { 1.0 } else { 0.0 });
            }
        }
        for power in average_unlocked() {
            near(power, 1.0 / 3.0);
        }
    }

    #[test]
    fn bell_witness_needs_two_trusted_joint_bases() {
        use crate::exact::{Q, int};

        // Real ket with integer amplitudes in 00, 01, 10, 11 order.
        // An X read applies an unnormalized H⊗H before counting outcomes.
        let probabilities = |ket: [i128; 4], x_basis: bool| {
            let norm = ket.iter().map(|v| v * v).sum::<i128>();
            core::array::from_fn::<_, 4, _>(|outcome| {
                if x_basis {
                    let amplitude: i128 = ket
                        .iter()
                        .enumerate()
                        .map(|(i, v)| {
                            if (i & outcome).count_ones() % 2 == 0 {
                                *v
                            } else {
                                -*v
                            }
                        })
                        .sum();
                    Q::new(amplitude * amplitude, 4 * norm)
                } else {
                    Q::new(ket[outcome] * ket[outcome], norm)
                }
            })
        };
        let [zz, xx] = [false, true].map(|x| {
            let bell = probabilities([1, 0, 0, 1], x);
            let reversed = probabilities([1, 0, 0, -1], x);
            let product = probabilities([1, 0, 0, 0], x);
            let other = probabilities([0, 0, 0, 1], x);
            let mixture = core::array::from_fn(|i| (product[i] + other[i]) / int(2));
            [bell, reversed, mixture, product]
        });
        let half = Q::new(1, 2);
        let zero = int(0);
        assert_eq!(zz[0], [half, zero, zero, half]);
        assert_eq!(zz[0], zz[1]);
        assert_eq!(zz[0], zz[2]);
        assert_eq!(xx[0], [half, zero, zero, half]);
        assert_eq!(xx[1], [zero, half, half, zero]);
        assert_eq!(xx[2], [Q::new(1, 4); 4]);
        for &[pp, pm, mp, mm] in &xx[..3] {
            assert_eq!([pp + pm, pp + mp, mp + mm, pm + mm], [half; 4]);
        }
        let parity = |[pp, pm, mp, mm]: [Q; 4]| pp + mm - pm - mp;
        let witness = |x: Q, z: Q, error: Q| {
            (x.abs() - error).max(zero) + (z.abs() - error).max(zero) > int(1)
        };
        for (i, (x, z)) in xx.map(parity).into_iter().zip(zz.map(parity)).enumerate() {
            assert_eq!(witness(x, z, zero), i < 2);
        }

        // The maximally mixed state contributes 1/4 to each outcome in either basis.
        let noisy = |p: [Q; 4], visibility: Q| {
            parity(p.map(|p| visibility * p + (int(1) - visibility) / int(4)))
        };
        for (visibility, error, resolves) in [
            (Q::new(1, 4), zero, false),
            (half, zero, false),
            (Q::new(3, 4), zero, true),
            (Q::new(3, 4), Q::new(1, 4), false),
            (Q::new(3, 4), Q::new(1, 8), true),
        ] {
            assert_eq!(
                witness(noisy(xx[0], visibility), noisy(zz[0], visibility), error),
                resolves
            );
        }
    }

    #[test]
    fn correlation_volume_bounds_bell_mixtures_but_does_not_pick_a_score() {
        // Counts of Φ+, Φ−, Ψ+, Ψ− share a denominator divisible by 3
        // and 16. Scale D by n³ and S²/4 by n².
        let n = 48_i64;
        let mut range = (i64::MAX, i64::MIN);
        let mut separable_max = 0;
        for a in 0..=n {
            for b in 0..=n - a {
                for c in 0..=n - a - b {
                    let d = n - a - b - c;
                    let xx = a - b + c - d;
                    let yy = -a + b + c - d;
                    let zz = a + b - c - d;
                    let volume = -xx * yy * zz;
                    let mut squares = [xx * xx, yy * yy, zz * zz];
                    squares.sort_unstable();
                    let best = squares[1] + squares[2];
                    assert!(best.pow(3) >= 8 * volume.pow(2));
                    assert!(n * best <= n.pow(3) + volume);
                    if xx.abs() + yy.abs() + zz.abs() <= n {
                        // Mix signed axis products and fill with white noise.
                        separable_max = separable_max.max(volume.abs());
                    }
                    // The fixed CHSH operator scores only Φ+ and Ψ−, oppositely.
                    assert!(2 * (a - d).pow(2) <= best);
                    if volume == n.pow(3) / 64 {
                        range = (range.0.min(best), range.1.max(best));
                    }
                }
            }
        }
        assert_eq!(separable_max, n.pow(3) / 27);
        // At D=1/64 both bounds occur, on opposite sides of S=2.
        assert_eq!(range, (n * n / 8, n * n * 65 / 64));
    }

    #[test]
    fn correlation_volume_survives_two_plastic_steps_but_not_the_chsh_decision() {
        use morph::ring::Plastic;

        let one = Plastic([1, 0, 0]);
        let two = Plastic([2, 0, 0]);
        let mut r = one.checked_div_rho().unwrap().checked_div_rho().unwrap();
        let mut s2 = r.checked_mul(r).unwrap();
        let volume = r.checked_mul(s2).unwrap();
        let scaled = Plastic([27, 0, 0]).checked_mul(volume).unwrap();
        assert_eq!(scaled.checked_sub(one).unwrap().signum(), 1);
        for side in [-1, -1, 1] {
            let r2 = r.checked_mul(r).unwrap();
            assert!(one.checked_sub(r).unwrap().signum() >= 0);
            assert!(r2.checked_sub(s2).unwrap().signum() >= 0);
            assert_eq!(r.checked_mul(s2), Some(volume));
            let best = r2.checked_add(s2).unwrap();
            assert_eq!(best.checked_sub(one).unwrap().signum(), side);

            // Even the middle s = t^(5/2) needs no square root:
            // r+s > √2 iff 2rs > 2−r²−s², both sides nonnegative.
            let gap = two.checked_sub(best).unwrap();
            let lhs = Plastic([4, 0, 0]).checked_mul(r2).unwrap();
            let lhs = lhs.checked_mul(s2).unwrap();
            let rhs = gap.checked_mul(gap).unwrap();
            assert_eq!(lhs.checked_sub(rhs).unwrap().signum(), side);
            r = r.checked_mul_rho().unwrap();
            s2 = s2.checked_div_rho().unwrap();
        }
        assert_eq!(r.checked_sub(one).unwrap().signum(), 1);
    }

    #[test]
    fn correlation_volume_times_imbalance_is_the_seven_tick_chord_excess() {
        use morph::ring::Plastic;

        // Schmidt amplitudes a,b before normalization; u=b²/n.
        // Clear n³ in N(1+2uρ⁴) using ρ⁴=ρ+ρ².
        for a in 0_i128..=5 {
            for b in 0_i128..=5 {
                let n = a * a + b * b;
                if n == 0 {
                    continue;
                }
                let k = 2 * b * b;
                let excess = Plastic([n, k, k]).norm().unwrap() - n.pow(3);
                let xx = 2 * a * b;
                assert_eq!(excess, (a * a - b * b) * xx.pow(2));
            }
        }
    }

    #[test]
    fn threshold_audit_keeps_the_all_trial_denominator() {
        use crate::exact::{Q, int};

        // Half-bin phases: every threshold/setting edge below lies on a bin
        // boundary. Counting cells is exact integration, not random sampling.
        const N: i32 = 128;
        for a in 0..=N / 4 {
            let read = |phase: i32, axis: i32| -> i32 {
                let x = (phase - axis).rem_euclid(N);
                if !(a..N / 2 - a).contains(&(x % (N / 2))) {
                    0
                } else if x < N / 2 {
                    1
                } else {
                    -1
                }
            };
            let mut all = int(0);
            let mut post = Some(int(0));
            for (left, right, sign) in [(0, 16, 1), (0, -16, 1), (32, 16, 1), (32, -16, -1)] {
                let (mut singles_a, mut singles_b, mut both, mut sum) = (0, 0, 0, 0);
                for phase in 0..N {
                    let x = read(phase, left);
                    let y = read(phase, right);
                    singles_a += x * x;
                    singles_b += y * y;
                    both += (x * y).abs();
                    sum += x * y;
                }
                assert_eq!(singles_a, N - 4 * a);
                assert_eq!(singles_b, singles_a);
                let delta = (left - right).abs();
                let same = 2 * (N / 2 - delta - 2 * a).max(0);
                let opposite = 2 * (delta - 2 * a).max(0);
                assert_eq!((both, sum), (same + opposite, same - opposite));
                let ratio = |p, q| Q::new(i128::from(p), i128::from(q));
                all = all + ratio(sign * sum, N);
                post = post.and_then(|s| (both > 0).then(|| s + ratio(sign * sum, both)));
            }
            if a <= 8 {
                let f = Q::new(i128::from(N - 8 * a), i128::from(N));
                let s = (int(1) + f) / int(2);
                assert_eq!(post, Some(int(2) / f));
                assert_eq!(post, Some(int(4) / (f / s) - int(2)));
                assert_eq!(all, int(2));
                assert_eq!(int(2) / f > int(2), a > 0);
                assert_eq!((int(2) / f) * (int(2) / f) > int(8), a >= 5);
            } else {
                let f = Q::new(i128::from((96 - 4 * a).max(0)), i128::from(N));
                assert_eq!(post, (a < 24).then(|| int(4)));
                assert_eq!(all, int(4) * f);
            }
        }
    }
}
