use super::forms::{discriminant, hessian, second};
use super::separation::divide;
use super::*;
use morph::experimental::joining::short_prev;

fn adjacent_minor(w: &[i64]) -> i64 {
    w[0] * w[2] - w[1] * w[1]
}

// Bounded fixtures. Return the lift with positive volume; negating it
// leaves all the observed minors unchanged.
fn lift_minors(y: [i64; 3]) -> Option<[i64; 3]> {
    if y == [0; 3] {
        return Some(y);
    }
    let reciprocal = get("1/plastic");
    let volume = hankel(reciprocal, &y);
    let h = i64::try_from(volume.checked_isqrt()?).ok()?;
    if h == 0 || i128::from(h).pow(2) != volume {
        return None;
    }
    let tape = history(reciprocal, &y, 5);
    let delayed: [i64; 3] = std::array::from_fn(|i| adjacent_minor(&tape[i..]));
    if delayed.iter().any(|v| v % h != 0) {
        return None;
    }
    let mut x = delayed.map(|v| v / h);
    for _ in 0..2 {
        x = short_prev(x).expect("bounded minor lift fits i64");
    }
    Some(x)
}

#[test]
fn reciprocal_minors_recover_the_seed_up_to_sign() {
    let (p, r) = (get("plastic"), get("1/plastic"));
    for seed in cube(3) {
        let x = history(p, &seed, 12);
        let y: Vec<_> = x.windows(3).map(adjacent_minor).collect();
        assert_eq!(y, history(r, &y[..3], y.len()));
        let h = hankel(p, &seed);
        assert_eq!(hankel(r, &y[..3]), h * h);
        for (t, window) in y.windows(3).enumerate() {
            assert_eq!(i128::from(adjacent_minor(window)), h * i128::from(x[t + 2]));
        }
        let lifted = lift_minors(y[..3].try_into().unwrap()).unwrap();
        let expected: [i64; 3] = seed.try_into().unwrap();
        assert_eq!(lifted, expected.map(|v| if h < 0 { -v } else { v }));
    }
    assert_eq!(lift_minors([0; 3]), Some([0; 3]));
    assert_eq!(lift_minors([-1, 2, -4]), Some([-1, -1, 0]));
    for (seed, volume) in [([0, 0, 1], -1), ([-2, 0, 0], 8), ([-3, -1, 0], 25)] {
        assert_eq!(hankel(r, &seed), volume);
        assert_eq!(lift_minors(seed), None);
    }
}

#[test]
fn plastic_gradient_reads_the_cubic_and_its_tangent_ruler() {
    let plastic = get("plastic");
    let from_areas = vec![vec![0, 2, 3], vec![3, 2, 2], vec![2, 3, 0]];
    assert_eq!(determinant(&from_areas), 23);
    let apply = |matrix: &Matrix, s: &[i64]| -> [i64; 3] {
        std::array::from_fn(|i| matrix[i].iter().zip(s).map(|(a, b)| a * b).sum())
    };
    let gradient = |s: &[i64]| {
        let x = history(plastic, s, 5);
        let areas: [i64; 3] = std::array::from_fn(|i| adjacent_minor(&x[i..]));
        apply(&from_areas, &areas)
    };
    let split =
        |s: &[i64], f: [i64; 3]| 2 * i128::from(s.iter().zip(f).map(|(x, y)| x * y).sum::<i64>());
    let (step, inverse) = clock(plastic);
    let dual = transpose(&inverse);
    let axes = identity(3);
    let gradients = axes.iter().map(|e| gradient(e).to_vec()).collect();
    assert_eq!(determinant(&gradients), -23);
    // Differentiate the three moving columns separately, without roots or minors of a tape.
    let cross =
        |[a, b, c]: [i64; 3], [x, y, z]: [i64; 3]| [b * z - c * y, c * x - a * z, a * y - b * x];
    let read = |t: &Matrix, adjoint: &Matrix, x: [i64; 3]| {
        let add = |a: [i64; 3], b: [i64; 3]| std::array::from_fn::<_, 3, _>(|i| a[i] + b[i]);
        let y = apply(t, &x);
        let z = apply(t, &y);
        let c = cross(y, z);
        let d = cross(z, x);
        let e = apply(adjoint, &cross(x, y));
        let back = apply(adjoint, &add(d, e));
        let volume = x
            .iter()
            .zip(c)
            .map(|(a, b)| i128::from(a * b))
            .sum::<i128>();
        (volume, add(c, back), c)
    };
    let cofactor_map = transpose(&filter(&[2, 3], plastic));
    assert_eq!(determinant(&cofactor_map), 23);
    let adjoint = transpose(&step);
    let nudges = cube(1);
    for s in cube(2) {
        let g = gradient(&s);
        let h = hessian(plastic, &s);
        let f = hankel(plastic, &s);
        assert_eq!(determinant(&h), -46 * f);
        // The Hessian is computed independently by centered differences.
        assert_eq!(apply(&h, &s), g.map(|x| 2 * x));
        assert_eq!(split(&s, g), 6 * f);
        assert_eq!(gradient(&apply(&step, &s)), apply(&dual, &g));
        for d in &nudges {
            assert_eq!(split(d, apply(&h, d)), 2 * second(plastic, &s, d));
        }
        let state: [i64; 3] = s.try_into().unwrap();
        assert_eq!(gradient(&state.map(|x| -x)), g);
        let (volume, derivative, cofactor) = read(&step, &adjoint, state);
        assert_eq!((volume, derivative), (f, g));
        assert_eq!(apply(&cofactor_map, &cofactor), g);
        let (square, back, _) = read(&dual, &inverse, g);
        assert_eq!(square, 23 * f * f);
        assert_eq!(back.map(i128::from), state.map(|x| 23 * f * i128::from(x)));
    }
    // The two orbits at dual volume 23 have different integral lift tests.
    for (reading, back) in [([-3, -2, 0], [-23, 0, 0]), ([-2, -1, -2], [-25, 17, -18])] {
        let (volume, lift, _) = read(&dual, &inverse, reading);
        assert_eq!((volume, lift), (23, back));
        assert_eq!(
            hankel(plastic, &[reading[0], reading[2], reading[1]]),
            volume
        );
        assert_eq!(gradient(&lift), reading.map(|x| 23 * 23 * x));
    }
    for law in [get("supergolden"), law("two clocks", &[1, 1, -2, -1])] {
        let (t, inv) = clock(law);
        let (adj, dual) = (transpose(&t), transpose(&inv));
        let factor = -discriminant(law);
        for s in &nudges {
            let state: [i64; 3] = s.as_slice().try_into().unwrap();
            let (f, g, _) = read(&t, &adj, state);
            let (square, back, _) = read(&dual, &inv, g);
            assert_eq!(square, factor * f * f);
            assert_eq!(
                back.map(i128::from),
                state.map(|x| factor * f * i128::from(x))
            );
        }
    }
    assert_eq!(gradient(&[1, -3, 0]), [0, -23, 0]);
    assert_eq!(read(&step, &adjoint, [1, -3, 0]).2, [-4, -9, 6]);
    for a in 0..23 {
        for b in 0..23 {
            let s = [a, b, -7 * a - 10 * b];
            assert_eq!(gradient(&s).map(|x| x % 23), [0; 3]);
        }
    }

    let (switch, back) = clock(get("1/plastic"));
    let start = [1, 1, 1];
    let next = apply(&switch, &start);
    assert_eq!(
        split(&next, apply(&transpose(&back), &gradient(&start))),
        -6
    );
    assert_eq!(split(&next, gradient(&next)), -30);
}

fn modular_tick([a, b, c]: [i64; 3], modulus: i64) -> [i64; 3] {
    [b, c, (a + b).rem_euclid(modulus)]
}

#[test]
fn spaced_counts_measure_both_prime_factors_of_plastic_volume() {
    let plastic = get("plastic");
    let factors = |s: [i64; 3]| {
        let t = (0..22).fold(s, |x, _| modular_tick(x, 23));
        [
            (s[0] - t[0]).rem_euclid(23),
            (s[0] - 7 * t[1]).rem_euclid(23),
        ]
    };
    for (seed, want) in [
        ([3, 0, 2], [0, 3]),
        ([1, 3, 9], [0, 3]),
        ([2, 2, 1], [12, 0]),
        ([1, 10, 8], [0, 0]),
        ([1, 0, 0], [7, 8]),
        ([-1, 0, 0], [16, 15]),
    ] {
        assert_eq!(factors(seed), want);
    }
    let (mut pure, mut mixed, mut simple) = (0, 0, 0);
    for v in 0..23 * 23 * 23 {
        let s @ [a, b, c] = [v / 529, v / 23 % 23, v % 23];
        let [p, q] = factors(s);
        assert_eq!(
            [p, q],
            [(7 * a + 10 * b + c) % 23, (8 * a + 3 * b + c) % 23]
        );
        let volume = hankel(plastic, &s);
        assert_eq!((volume + i128::from(p * p * q)) % 23, 0);
        if p == 0 {
            // Only the sparse readings at 0, 22 and 23 enter the prediction.
            let amp3 = 8 * q % 23; // 3⁻¹ q
            let amp10 = (a - amp3).rem_euclid(23);
            let digit = 17 * amp3 * amp10 * amp10 % 23;
            assert_eq!(volume.rem_euclid(529), i128::from(23 * digit));
            for axis in 0..3 {
                let mut lift = s;
                lift[axis] += 23;
                assert_eq!((hankel(plastic, &lift) - volume) % 529, 0);
            }
            let m = adjacent_minor(&s).rem_euclid(23);
            if m == 0 {
                pure += 1;
                assert_eq!(digit, 0);
                assert!(b == 3 * a % 23 || b == 10 * a % 23);
            } else {
                mixed += 1;
                assert_ne!(digit, 0);
                // The two inverse divisions, checked by multiplication.
                assert_eq!((digit + 2 * m * amp10) % 23, 0);
                assert_eq!(3 * amp3 * amp10 % 23, m);
            }
        } else if q == 0 {
            simple += 1;
            // Same residue history, nonzero slope in the last coordinate.
            let delta = hankel(plastic, &[a, b, c + 23]) - volume;
            assert_eq!((delta + 23 * i128::from(p * p)) % 529, 0);
        }
    }
    assert_eq!((pure, mixed, simple), (45, 484, 506));
    assert_eq!(hankel(plastic, &[3, 0, 2]), -23);
    assert_eq!(hankel(plastic, &[2, 2, 1]), -23);
    assert_eq!(hankel(plastic, &[2, 2, 1 - 4 * 23]) % 529, 0);
}

#[test]
fn one_more_raw_count_cannot_decide_the_union_of_the_two_factor_planes() {
    // On s0=0 the next raw read is a linear form on the two remaining seeds.
    let (mut x, mut y) = ([0, 1, 0], [0, 0, 1]);
    for k in 1..=506 {
        x = modular_tick(x, 23);
        y = modular_tick(y, 23);
        let mut classes = [0u8; 23];
        let mut simple = [0u8; 23];
        for b in 0..23 {
            for c in 0..23 {
                let word = ((b * x[0] + c * y[0]) % 23) as usize;
                let q = (3 * b + c) % 23;
                let p = (10 * b + c) % 23;
                classes[word] |= 1 << u8::from(p * q % 23 == 0);
                simple[word] |= 1 << u8::from(q == 0);
            }
        }
        assert!(classes.contains(&3), "gap {k} separates the union");
        assert_eq!(!simple.contains(&3), k % 23 == 0 && k % 22 != 0);
    }
}

#[test]
fn trace_lattice_and_complement_have_distinct_raw_periods() {
    const N: usize = 23 * 23 * 23;
    let mut seen = [false; N];
    for i in 0..N {
        if seen[i] {
            continue;
        }
        let i = i as i64;
        let s @ [a, b, c] = [i / 529, i / 23 % 23, i % 23];
        let period = if trace_defect(s) != 0 {
            506
        } else if s == [0; 3] {
            1
        } else if b == 3 * a % 23 && c == 3 * b % 23 {
            11
        } else {
            22
        };
        let mut x = s;
        for _ in 0..period {
            let [a, b, c] = x;
            let j = ((23 * a + b) * 23 + c) as usize;
            assert!(!seen[j], "returned early from {s:?}");
            seen[j] = true;
            let next = modular_tick(x, 23);
            assert_eq!(trace_defect(next), 10 * trace_defect(x) % 23);
            x = next;
        }
        assert_eq!(x, s);
    }
}

#[test]
fn two_endpoint_reads_have_a_minimum_gap_and_a_precision_cost() {
    // These on-lattice histories start at the same count. Whenever their
    // second counts differ they span every ordered pair modulo 23.
    let (mut a, mut b, mut off) = ([1, 3, 9], [1, 10, 8], [0, 0, 1]);
    for k in 1..=506 {
        a = modular_tick(a, 23);
        b = modular_tick(b, 23);
        off = modular_tick(off, 23);
        assert_eq!(a[0] == b[0], k % 22 == 0);
        if k % 22 == 0 {
            assert_eq!((a[0], b[0], off[0]), (1, 1, (-k / 22i64).rem_euclid(23)));
        }
    }
    for digit in [1, 23, 529] {
        let modulus = 23 * digit;
        for u in [1, 2] {
            for s in [[3, 0, 2], [0, 0, 1], [-2, 0, 0]] {
                let n = 22 * digit * u;
                let later = (0..n).fold(s, |x, _| modular_tick(x, modulus))[0];
                let diff = (later - s[0]).rem_euclid(modulus);
                assert_eq!(diff % digit, 0);
                assert_eq!(diff / digit, (-u * trace_defect(s)).rem_euclid(23));
            }
        }
    }
}

#[test]
fn rank_nine_restart_preserves_the_sampled_state_until_the_next_digit() {
    for digit in [1, 23, 529] {
        let modulus = 23 * digit;
        let gap = 22 * digit;
        // Walk both native recurrences on a basis, not just the sampled counts.
        let seeds = [
            ([1, 3, 9], 1, 0, 0),
            ([1, 10, 100], 0, 1, 0),
            ([0, 10, 200], 0, 0, 1),
        ];
        for (mut x, a, b, c) in seeds {
            let encode = |offset: i64| -> [i64; 9] {
                std::array::from_fn(|n| {
                    let sign = if n % 2 == 0 { 1 } else { -1 };
                    (sign * a + offset + c * n as i64).rem_euclid(modulus)
                })
            };
            let mut y = encode(b);
            for _ in 0..gap {
                x = modular_tick(x, modulus);
                let next = y[6] + y[5] + y[4] + y[3] - y[8] - y[1] - y[0];
                y.rotate_left(1);
                y[8] = next.rem_euclid(modulus);
            }
            let b = b + gap * c;
            let resumed = [a + b, 3 * a + 10 * (b + c), 9 * a + 100 * (b + 2 * c)];
            assert_eq!(x, resumed.map(|v| v % modulus));
            assert_eq!(x[0], y[0]);
            assert_eq!(y, encode(b));
        }

        // One more digit: even after clearing the other rank-nine periods,
        // the divided plastic displacement does not square to zero.
        let w = [1, 10, 8];
        for u in [1, 15] {
            let displacement = |s: [i64; 3]| {
                let m = 529 * digit;
                let t = (0..gap * u).fold(s, |x, _| modular_tick(x, m));
                std::array::from_fn(|i| {
                    let delta = (t[i] - s[i]).rem_euclid(m);
                    assert_eq!(delta % digit, 0);
                    delta / digit
                })
            };
            assert_eq!(
                displacement(displacement(w)),
                w.map(|v| (-46 * u * u * v).rem_euclid(529))
            );
        }
    }
}

#[test]
fn only_the_split_cubics_and_the_drift_station_exceed_signed_delays() {
    for law in LAWS {
        let expected = match law.name {
            "golden cubic" | "1/golden cubic" => "signed delays and one mode flip",
            DRIFT => "signed delays times curvature shears",
            _ => "signed delays only",
        };
        assert_eq!(excess(law), expected, "{}", law.name);
    }
}

#[test]
fn the_quartet_is_the_only_largest_exact_set_and_reads_as_stated() {
    run();
}

#[test]
fn a_flip_negates_the_alternating_mode_and_keeps_the_golden_one() {
    // Three words of each law's golden-mode history: x² − x − 1, then x² + x − 1.
    for ((name, flip), golden) in FLIPS.into_iter().zip([[0, 1, 1], [0, 1, -1]]) {
        let law = get(name);
        let j = filter(flip, law);
        assert_eq!(product(&j, &j), identity(3));
        assert_eq!(delay(&j, law), None);
        let act = |v: &[i64]| -> Vec<i64> {
            j.iter()
                .map(|row| row.iter().zip(v).map(|(a, b)| a * b).sum())
                .collect()
        };
        assert_eq!(act(&[1, -1, 1]), [-1, 1, -1]);
        assert_eq!(act(&golden), golden);
    }
}

use crate::golden_split::receive as golden_split_receive;

#[test]
fn golden_split_bit_selects_the_neutral_alternator() {
    let short = [(2, 1), (3, 1)];
    let long = [(1, 1), (5, 1)];
    let (short_state, short_read) = golden_split_receive(&short, 0);
    let (_, long_read) = golden_split_receive(&long, 0);
    assert_eq!(short_read, std::array::from_fn(|tick| i64::from(tick == 2)));
    assert!(short_state[15] > short_state[14]); // The raw state still has Fibonacci motion.
    assert_eq!(&long_read[..7], &[0, 1, -1, 1, -1, 2, -2]);
    let [long_tie_a, long_tie_b] = [long, [long[1], long[0]]];
    assert_eq!(
        golden_split_receive(&long_tie_a, 0),
        golden_split_receive(&long_tie_b, 0)
    );
    assert_eq!(golden_split_receive(&[], 0), ([0; 16], [0; 16]));

    let sign = |tick: usize| if tick.is_multiple_of(2) { 1 } else { -1 };
    let signed = [(0, 3), (2, -2), (7, 4)];
    for pulses in [&short[..], &long, &signed] {
        let parity: i64 = pulses.iter().map(|&(j, w)| sign(j) * w).sum();
        for delay in 0..=2 {
            let (_, read) = golden_split_receive(pulses, delay);
            for (tick, actual) in read.into_iter().enumerate() {
                let expected: i64 = pulses
                    .iter()
                    .filter(|&&(j, _)| j + delay <= tick)
                    .map(|&(j, w)| sign(tick - j - delay) * w)
                    .sum();
                assert_eq!(actual, expected);
                if tick >= pulses.last().unwrap().0 + delay {
                    assert_eq!(actual, sign(tick) * sign(delay) * parity);
                }
            }
        }
    }
}

#[test]
fn golden_split_bit_fixed_taps_hide_modes_without_erasing_them() {
    fn tap(tape: &[i64; 16], delays: &[(usize, i64)]) -> [i64; 16] {
        std::array::from_fn(|t| {
            delays
                .iter()
                .filter(|&&(delay, _)| delay <= t)
                .map(|&(delay, gain)| gain * tape[t - delay])
                .sum()
        })
    }

    let odd_pair = [(0, 1), (1, 1)];
    let even_pair = [(0, 1), (2, 1)];
    let fibonacci_null = [(0, 1), (1, -1), (2, -1)];
    let whole_law = [(0, 1), (2, -2), (3, -1)];
    let short = [(2, 1), (3, 1)];
    let long = [(1, 1), (5, 1)];
    let (direct, direct_sign) = golden_split_receive(&long, 0);

    let odd = tap(&direct, &odd_pair);
    let even = tap(&direct, &even_pair);
    assert_eq!(tap(&odd, &fibonacci_null)[8..], [0; 8]);
    assert!(odd[8..].windows(3).all(|w| w[2] == w[1] + w[0]));
    assert!(odd[8..].windows(2).all(|w| w[1] > w[0] && w[0] > 0));
    assert_eq!(
        tap(&even, &fibonacci_null)[8..],
        [-4, 4, -4, 4, -4, 4, -4, 4]
    );
    assert_eq!(tap(&direct, &fibonacci_null), direct_sign);
    assert_eq!(direct_sign[8..], [-2, 2, -2, 2, -2, 2, -2, 2]);

    let (short_state, _) = golden_split_receive(&short, 0);
    for (pulses, raw) in [(short, short_state), (long, direct)] {
        let expected = std::array::from_fn(|t| i64::from(pulses.iter().any(|&(j, _)| j == t)));
        assert_eq!(tap(&raw, &whole_law), expected);
        assert!(raw[15] > raw[13] && raw[13] > 0);
    }
    let (same_split, _) = golden_split_receive(&[(2, 1), (2, -1), (3, 1), (3, -1)], 0);
    for delays in [odd_pair.as_slice(), &even_pair, &fibonacci_null, &whole_law] {
        assert_eq!(tap(&same_split, delays), [0; 16]);
    }
}

#[test]
fn affine_histories_hide_the_plastic_shear_and_a_square_reveals_it() {
    let read = |s: &[i64]| stencil(get("plastic").poly, s);
    let ticks = 0..TICKS as i64;
    let affine: Vec<i64> = ticks.clone().map(|t| 5 - 3 * t).collect();
    let delayed: Vec<i64> = ticks.clone().map(|t| -(5 - 3 * (t - 2))).collect();
    assert_eq!(read(&affine), delayed[..TICKS - 3]);
    let square: Vec<i64> = ticks.clone().map(|t| t * t).collect();
    let sheared: Vec<i64> = ticks.map(|t| 8 + 4 * t - t * t).collect();
    assert_eq!(read(&square), sheared[..TICKS - 3]);
}

fn byte_dot(words: &[u8]) -> u8 {
    CHECK.iter().zip(words).fold(0u8, |sum, (&c, &x)| {
        sum.wrapping_add((c as u8).wrapping_mul(x))
    })
}
// The sensor supplies residues, not signed counts subsequently widened.
fn byte_checks(words: &[u8; 21]) -> [u8; 10] {
    core::array::from_fn(|r| byte_dot(&words[r..]))
}

fn byte_weight(tick: usize, row: usize) -> u8 {
    CHECK.get(tick.wrapping_sub(row)).copied().unwrap_or(0) as u8
}

fn quartet_bytes() -> [u8; 21] {
    let mut tape = [0u8; 21];
    for ((name, _), seeds) in QUARTET.into_iter().zip(SEEDS) {
        for (sum, x) in tape.iter_mut().zip(history(get(name), seeds, 21)) {
            *sum = sum.wrapping_add(x as u8);
        }
    }
    tape
}

#[test]
fn wrapped_quartet_repairs_holes_at_14_and_unknown_byte_faults_at_21() {
    let tape = quartet_bytes();
    assert_eq!(byte_checks(&tape), [0; 10]);
    let disturb = |t: usize, error: u8| {
        let mut changed = tape;
        changed[t] = changed[t].wrapping_add(error);
        byte_checks(&changed)
    };
    assert_eq!(&disturb(6, 128)[..2], &[0; 2]); // 13 words
    assert_eq!(&disturb(6, 128)[..9], &disturb(13, 128)[..9]); // 20 words

    for t in 0..14 {
        let r = (0..3).find(|&r| byte_weight(t, r) & 1 != 0).unwrap();
        let mut blank = tape;
        blank[t] = 0;
        // An odd byte c has c^128 = 1 modulo 256.
        let inverse = byte_weight(t, r).wrapping_pow(127);
        assert_eq!(
            byte_checks(&blank)[r].wrapping_neg().wrapping_mul(inverse),
            tape[t]
        );
    }

    let signatures: [u16; 21] = core::array::from_fn(|t| {
        (0..10).fold(0, |bits, r| bits | (u16::from(byte_weight(t, r) & 1) << r))
    });
    for t in 0..21 {
        for error in 1..=u8::MAX {
            let checks = disturb(t, error);
            let v = checks.iter().map(|s| s.trailing_zeros()).min().unwrap();
            assert!(v < 8, "blind to {error} at tick {t}");
            let bits = checks
                .iter()
                .enumerate()
                .fold(0, |bits, (r, &s)| bits | (u16::from((s >> v) & 1) << r));
            let found = signatures.iter().position(|&c| c == bits).unwrap();
            assert_eq!(found, t);
            let r = bits.trailing_zeros() as usize;
            let inverse = byte_weight(found, r).wrapping_pow(127);
            assert_eq!(checks[r].wrapping_mul(inverse), error);
        }
    }
}

#[test]
fn wrapped_quartet_recovers_both_named_holes_with_an_odd_area() {
    let tape = quartet_bytes();
    let mut twin = tape;
    twin[6] ^= 128;
    twin[13] ^= 128;
    let collision = byte_checks(&twin);
    assert_eq!(&collision[..9], &[0; 9]);
    assert_eq!(collision[9], 128);

    let det = |a: u8, b: u8, c: u8, d: u8| a.wrapping_mul(d).wrapping_sub(b.wrapping_mul(c));
    for i in 0..21 {
        for j in i + 1..21 {
            let area = |r, s| {
                det(
                    byte_weight(i, r),
                    byte_weight(j, r),
                    byte_weight(i, s),
                    byte_weight(j, s),
                )
            };
            if (i, j) == (6, 13) {
                assert_eq!(area(2, 5), (-2i8) as u8);
                assert_eq!(area(2, 9), 1);
            }
            let (r, s) = (1..10)
                .find_map(|s| (0..s).find(|&r| area(r, s) & 1 != 0).map(|r| (r, s)))
                .unwrap();
            let inverse = area(r, s).wrapping_pow(127);
            let mut blank = tape;
            blank[i] = 0;
            blank[j] = 0;
            let rhs = byte_checks(&blank).map(u8::wrapping_neg);
            let x = det(rhs[r], byte_weight(j, r), rhs[s], byte_weight(j, s));
            let y = det(byte_weight(i, r), rhs[r], byte_weight(i, s), rhs[s]);
            assert_eq!(
                [x.wrapping_mul(inverse), y.wrapping_mul(inverse)],
                [tape[i], tape[j]]
            );
        }
    }
}

#[test]
fn four_designed_byte_checks_correct_one_bad_word_in_fifteen() {
    let sums = |words: &[u8; 15]| -> [u8; 4] {
        core::array::from_fn(|r| {
            (1..=15)
                .filter(|label| label & (1 << r) != 0)
                .fold(0u8, |sum, label| sum.wrapping_add(words[label - 1]))
        })
    };
    let data = quartet_bytes();
    let mut packet = [0; 15];
    for (x, label) in data
        .iter()
        .zip((1usize..=15).filter(|n| !n.is_power_of_two()))
    {
        packet[label - 1] = *x;
    }
    for (r, sum) in sums(&packet).into_iter().enumerate() {
        packet[(1 << r) - 1] = sum.wrapping_neg();
    }
    assert_eq!(sums(&packet), [0; 4]);
    for t in 0..15 {
        for e in 1..=u8::MAX {
            let mut read = packet;
            read[t] = read[t].wrapping_add(e);
            let checks = sums(&read);
            // Each check containing this position sees the very same e.
            let label = checks
                .iter()
                .enumerate()
                .fold(0, |n, (r, &s)| n | (usize::from(s != 0) << r));
            let delta = checks.into_iter().find(|&s| s != 0).unwrap();
            read[label - 1] = read[label - 1].wrapping_sub(delta);
            assert_eq!(read, packet);
        }
    }
}

#[test]
fn wrapped_quartet_impulse_attains_the_common_period() {
    let mut seed = [0u8; 11];
    seed[10] = 1;
    for b in 1..=8 {
        let mask = u8::MAX >> (8 - b);
        let period = 84 << (b - 1);
        let mut state = seed;
        let first_return = (1..=period).find(|_| {
            let next = byte_dot(&state).wrapping_neg() & mask;
            state.rotate_left(1);
            state[10] = next;
            state == seed
        });
        assert_eq!(first_return, Some(period));
    }
}

#[test]
fn a_shared_mode_refuses() {
    let (unity, drift) = (get("unity"), get(DRIFT));
    assert_eq!(resultant(unity.poly, drift), 0);
    assert!(stencil(unity.poly, &[1; TICKS]).iter().all(|&v| v == 0));
}

#[test]
fn golden_delay_and_close_has_an_exact_parent() {
    let close = |parent: &[i64]| {
        if parent.first() != Some(&1)
            || parent.last() == Some(&0)
            || parent.iter().sum::<i64>() != -1
        {
            return None;
        }
        let derivative = parent
            .iter()
            .rev()
            .enumerate()
            .map(|(i, c)| i as i64 * c)
            .sum::<i64>();
        let delay = usize::try_from(derivative + 1).ok().filter(|&d| d > 0)?;
        let mut numerator = parent.to_vec();
        numerator.resize(parent.len() + delay, 0);
        *numerator.last_mut().unwrap() = 1;
        let (child, remainder) = divide(&numerator, &[1, -1]);
        assert_eq!(remainder, [0]);
        Some(child)
    };
    let reopen = |child: &[i64]| {
        if child.first() != Some(&1) || child.last() != Some(&-1) || child.iter().sum::<i64>() != -1
        {
            return None;
        }
        let mut numerator = multiply(&[1, -1], child);
        *numerator.last_mut().unwrap() -= 1;
        let last_nonzero = numerator.iter().rposition(|&c| c != 0).unwrap();
        numerator.truncate(last_nonzero + 1);
        Some(numerator)
    };
    let laws: [&[i64]; 5] = [
        &[1, -2],
        &[1, -1, -1],
        &[1, 0, -1, -1],
        &[1, 1, 0, -1, -1, -1],
        &[1, 2, 2, 1, 0, -1, -1, -1, -1, -1, -1, -1],
    ];
    for [parent, child] in laws.array_windows::<2>() {
        assert_eq!(close(parent).as_deref(), Some(*child));
        let recovered = reopen(child).unwrap();
        assert_eq!(recovered, *parent);
        assert_eq!(close(&recovered).as_deref(), Some(*child));
        assert_eq!(resultant(parent, law("closed child", child)), 1);
    }
    assert_eq!(reopen(&[1, 1, -3]), None); // Same value at unity; wrong constant.
    assert_eq!(close(&[1, -3, 1]), None); // Would require delay zero.
    let supergolden = [1, -1, 0, -1];
    let other_parent = reopen(&supergolden).unwrap();
    assert_eq!(other_parent, [1, -2, 1, -1]);
    assert_eq!(
        close(&other_parent).as_deref(),
        Some(supergolden.as_slice())
    );
    assert_eq!(reopen(&[1, -2, 0, -1]), None); // Supersilver is −2 at unity.

    let scaled = |p: &[i64], a: i64, b: i64| {
        p.iter()
            .enumerate()
            .map(|(i, &c)| c * a.pow((p.len() - 1 - i) as u32) * b.pow(i as u32))
            .sum::<i64>()
    };
    assert!(scaled(laws[3], 11, 10) < 0);
    assert!(scaled(laws[3], 6, 5) > 0);
    assert!(scaled(laws[2], 6, 5) < 0);
    assert!(scaled(&supergolden, 6, 5) < 0);
    assert!(scaled(&[1, -2, 0, -1], 6, 5) < 0);
}
