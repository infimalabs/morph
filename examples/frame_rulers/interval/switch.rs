//! Alternate F_p and R_r on one rolling history, without reversing the buffer.
use super::Law;

// Short, signed integer laboratory histories; not an unbounded stream API.
fn tape(p: i64, r: i64, seed: [i64; 3]) -> [i64; 12] {
    let drive = [Law::new(p, false), Law::new(r, true)];
    let mut x = [0; 12];
    x[..3].copy_from_slice(&seed);
    for i in 0..x.len() - 3 {
        x[i + 3] = drive[i % 2].next([x[i], x[i + 1], x[i + 2]]);
    }
    x
}

fn from_odd(p: i64, [b, d, f]: [i64; 3]) -> [i64; 3] {
    [d - p * b, b, f - p * d]
}

#[derive(Debug, PartialEq, Eq)]
enum EvenRead {
    Seed([i64; 3]),
    FreeMiddle,
    Impossible,
}

fn from_even(p: i64, r: i64, [a, c, e]: [i64; 3]) -> EvenRead {
    let middle = e + r * a;
    match 1 - p * r {
        0 if middle == 0 => EvenRead::FreeMiddle,
        d if d != 0 && middle % d == 0 => EvenRead::Seed([a, middle / d, c]),
        _ => EvenRead::Impossible,
    }
}

pub(super) fn run() {
    // Both clock phases satisfy the same pair law. Checking the three basis
    // histories suffices for all seeds because both updates and reads are linear.
    for p in -2..=2 {
        for r in -2..=2 {
            for seed in [[1, 0, 0], [0, 1, 0], [0, 0, 1]] {
                let x = tape(p, r, seed);
                for w in x.windows(7) {
                    assert_eq!(w[6], w[0] - r * w[2] + p * w[4]);
                }
                assert_eq!(from_odd(p, [x[1], x[3], x[5]]), seed);
                let expected = if p * r == 1 {
                    EvenRead::FreeMiddle
                } else {
                    EvenRead::Seed(seed)
                };
                assert_eq!(from_even(p, r, [x[0], x[2], x[4]]), expected);
            }
        }
    }
    let clock = tape(1, 1, [1, 0, 0]);
    assert_eq!(&clock[..8], &[1, 0, 0, 1, -1, 1, 0, 0]);
    assert_eq!(&clock[8..11], &clock[..3]);
    let flow = tape(1, 1, [0, 1, 0]);
    assert!(flow.chunks_exact(2).all(|pair| pair == [0, 1]));
    println!(
        "Switch F_p then R_r: three odd reads recover the seed in all 25 cells. At p=r=1 the even reads miss a flow of one count per pair; a full clock orbit is {:?}.",
        &clock[..8]
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tick(law: Law, x: [i64; 3]) -> [i64; 3] {
        [x[1], x[2], law.next(x)]
    }

    fn pair(p: i64, r: i64, x: [i64; 3]) -> [i64; 3] {
        tick(Law::new(r, true), tick(Law::new(p, false), x))
    }

    // Two simultaneous histories, not the two phases of one alternated drive.
    fn pairing([a, b, c]: [i64; 3], [d, e, f]: [i64; 3]) -> i64 {
        a * f + b * d + c * e
    }

    #[test]
    fn a_reciprocal_reader_sees_only_one_combination_of_two_residuals() {
        let x = [2, -1, 3];
        let y = [4, 1, -2];
        let observed = |x, y, p, r, h, k| {
            let mut nx = tick(Law::new(p, false), x);
            let mut ny = tick(Law::new(r, true), y);
            nx[2] += h;
            ny[2] += k;
            // The instrument expected charge +1 on both channels.
            let rx = nx[2] - Law::new(1, false).next(x);
            let ry = ny[2] - Law::new(1, true).next(y);
            (pairing(nx, ny) - pairing(x, y), rx, ry)
        };
        for p in -2..=2 {
            for r in -2..=2 {
                for (h, k) in [(0, 0), (-3, 1)] {
                    let (change, rx, ry) = observed(x, y, p, r, h, k);
                    assert_eq!(change, (p - r) * x[1] * y[2] + h * y[2] + k * x[1]);
                    assert_eq!(change, y[2] * rx + x[1] * ry);
                }
            }
        }
        assert_eq!(observed(x, y, 1, -1, 0, 0), (4, 0, -4));
        assert_eq!(observed([2, 0, 3], y, 1, -1, 0, 0), (0, 0, -4));
        assert_eq!(observed(x, [4, 1, 0], -1, 1, 0, 0), (0, 2, 0));
        assert_eq!(observed(x, y, 1, 1, 1, -2), (0, 1, -2));
        assert_eq!(observed(x, y, -1, -1, 0, 0), (0, 2, -4));
    }

    #[test]
    fn a_terminal_reader_pulls_back_in_reverse_command_order() {
        let start = [2, -1, 3];
        let (mut x, mut y) = (start, [4, 1, -2]);
        let commands = [1, -2];
        for q in commands {
            x = tick(Law::new(q, false), x);
            y = tick(Law::new(q, true), y);
            assert_eq!(pairing(x, y), -5);
        }
        assert_eq!((x, y), ([3, 1, -7], [-2, 6, 13]));
        let dot = |w: [i64; 3], x: [i64; 3]| w.into_iter().zip(x).map(|(a, b)| a * b).sum::<i64>();
        let terminal = [2, -1, 1];
        let initial = commands
            .into_iter()
            .rev()
            .fold(terminal, |[u, v, w], q| [w, u + q * w, v]);
        let forecast = dot(initial, start);
        assert_eq!(forecast, -2);
        assert_eq!(dot(terminal, x), forecast); // replay, not independent evidence
        x[2] += 1;
        assert_eq!(dot(terminal, x) - forecast, 1); // independently changed final count
    }

    const BASIS: [[i64; 3]; 3] = [[1, 0, 0], [0, 1, 0], [0, 0, 1]];

    #[test]
    fn relative_lag_on_every_dial_law_and_its_inverse() {
        for law in super::super::LAWS {
            let clock = law.clock();
            let read = |x, y| {
                if law.reciprocal {
                    pairing(y, x)
                } else {
                    pairing(x, y)
                }
            };
            for x in BASIS {
                for y in BASIS {
                    let forward = clock.step(x).unwrap();
                    let backward = clock.undo(x).unwrap();
                    let reader = clock.reverse().step(y).unwrap();
                    let previous = clock.reverse().undo(y).unwrap();
                    assert_eq!(read(forward, reader), read(x, y));
                    assert_eq!(read(backward, previous), read(x, y));
                    assert_eq!(read(forward, y), read(x, previous));
                    assert_eq!(read(backward, y), read(x, reader));
                }
            }

            // Can an odd lag look like a meeting? Exhaust all primitive
            // windows with two bits per word, in both time directions.
            for bits in 1..64_i64 {
                let start = [bits & 3, (bits >> 2) & 3, bits >> 4];
                if start.iter().all(|v| v & 1 == 0) {
                    continue;
                }
                for undo in [false, true] {
                    let mut w = start;
                    let period = (1..=14).find(|_| {
                        let step = if undo { clock.undo(w) } else { clock.step(w) };
                        w = step.unwrap().map(|v| v.rem_euclid(4));
                        w == start
                    });
                    let period = period.unwrap();
                    assert_eq!(period % 2 == 1, law.q == 0);
                    if law.q.abs() == 1 {
                        assert_eq!(period, 14);
                    }
                }
            }
        }

        let state = tick(Law::new(1, false), BASIS[1]);
        let reader = tick(Law::new(2, true), BASIS[2]);
        assert_eq!(pairing(BASIS[1], BASIS[2]), 0);
        assert_eq!(pairing(state, reader), -1);
    }

    #[test]
    fn positive_pair_clocks_return_but_their_mixture_can_grow() {
        for p in -2..=2 {
            for r in -2..=2 {
                let mut images = BASIS;
                let first_return = (1..=6).find(|_| {
                    images = images.map(|x| pair(p, r, x));
                    images == BASIS
                });
                let expected = match (p, r) {
                    (0, 0) => Some(3),
                    (1, 1) => Some(4),
                    (2, 2) => Some(6),
                    _ => None,
                };
                assert_eq!(first_return, expected, "charges {p},{r}");
            }
        }
        for x @ [a, b, c] in BASIS {
            assert_eq!(pair(-1, -1, pair(-1, -1, x)), [a, b + c - a, c]);
            assert_eq!(pair(2, 2, pair(0, 0, x)), [b, 2 * a + c, -3 * a - 2 * c]);
        }
    }

    #[test]
    fn a_plastic_pair_needs_the_ruler_of_the_current_phase() {
        let q0 = |[a, b, c]: [i64; 3]| a * a + c * c + (a + 2 * b + c).pow(2);
        let q1 = |[a, b, c]: [i64; 3]| (c - a).pow(2) + b * b + (a + b + c).pow(2);
        let (forward, reciprocal) = (Law::new(1, false), Law::new(1, true));
        // A quadratic's diagonal and cross terms are determined by these six reads.
        for x in BASIS.into_iter().chain([[1, 1, 0], [1, 0, 1], [0, 1, 1]]) {
            assert_eq!(q1(tick(forward, x)), q0(x));
            assert_eq!(q0(tick(reciprocal, x)), q1(x));
        }
        let x = [0, 1, 0];
        let y = tick(forward, x);
        let z = tick(reciprocal, y);
        assert_eq!([q0(x), q1(y), q0(z)], [4, 4, 4]);
        assert_eq!([q0(x), q0(y), q0(z)], [4, 6, 4]);
    }

    #[test]
    fn phase_and_divisibility_change_which_histories_fit() {
        // Same counts: lawful on the odd plastic phase, impossible on the even.
        assert_eq!(from_odd(1, [1; 3]), [0, 1, 0]);
        assert_eq!(from_even(1, 1, [1; 3]), EvenRead::Impossible);
        assert_eq!(from_even(1, 1, [0; 3]), EvenRead::FreeMiddle);
        // Charges 2 and -2 give an index-five image, not five possible seeds.
        assert_eq!(from_even(2, -2, [0, 0, -5]), EvenRead::Seed([0, -1, 0]));
        assert_eq!(from_even(2, -2, [0, 0, -4]), EvenRead::Impossible);
        let hidden = tape(-1, -1, [0, 1, 0]);
        assert_eq!(hidden, [0, 1, 0, -1, 0, 1, 0, -1, 0, 1, 0, -1]);
    }
}
