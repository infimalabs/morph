use super::{
    GOLDEN_PARENT, GOLDEN_PRIVATE, NINE, PLASTIC_PARENT, SHARED, drive, salem_clock_residual,
    salem_clock_split, samples, step,
};

fn endpoints(word: &[i128]) -> ([i128; 4], [i128; 5], [i128; 7]) {
    (
        drive(word.iter().copied(), &SHARED),
        drive(word.iter().copied(), &PLASTIC_PARENT),
        drive(word.iter().copied(), &GOLDEN_PARENT),
    )
}

// Count, tick sum, even-tick count, and an online three-in-a-row flag.
fn stats(word: &[i128]) -> ([usize; 3], bool) {
    let mut counts = [0; 3];
    let (mut streak, mut burst) = (0, false);
    for (tick, &u) in word.iter().enumerate() {
        assert!(matches!(u, 0 | 1));
        if u == 1 {
            counts[0] += 1;
            counts[1] += tick;
            counts[2] += usize::from(tick % 2 == 0);
            streak += 1;
            burst |= streak == 3;
        } else {
            streak = 0;
        }
    }
    (counts, burst)
}

fn private_counts(word: &[i128]) -> [i128; 3] {
    // A tick t contributes to exponent len−1−t at the terminal phase.
    let mut bins = [0; 6];
    for (exponent, &u) in word.iter().rev().enumerate() {
        bins[exponent % 6] += u;
    }
    std::array::from_fn(|i| bins[i] - bins[i + 3])
}

fn clean_port(word: [i128; 16]) -> [i128; 22] {
    let mut inputs = [0; 16 + NINE.len() - 1];
    for (tick, u) in word.into_iter().enumerate() {
        for (delay, pulse) in NINE.into_iter().enumerate() {
            inputs[tick + delay] += u * pulse;
        }
    }
    inputs
}

fn arrival_words() -> [[i128; 16]; 2] {
    [[0, 5, 6, 9, 10, 15], [1, 2, 3, 12, 13, 14]].map(|ticks| {
        let mut word = [0; 16];
        for tick in ticks {
            word[tick] = 1;
        }
        word
    })
}

#[test]
fn chronology_depends_on_which_private_clock_the_port_writes() {
    let [a, b] = arrival_words();
    assert_eq!(stats(&a), ([6, 45, 3], false));
    assert_eq!(stats(&b), ([6, 45, 3], true));

    // An independent division certificate: A−B equals the plastic parent times this quotient.
    let quotient = [1, -1, 1, -1, 0, 0, 0, -1, 1, -1, 1];
    let mut difference = [0; 16];
    for (i, q) in quotient.into_iter().enumerate() {
        for (j, p) in PLASTIC_PARENT.into_iter().chain([1]).enumerate() {
            difference[i + j] += q * p;
        }
    }
    assert_eq!(difference, std::array::from_fn(|i| a[15 - i] - b[15 - i]));

    let [(qa, pa, ga), (qb, pb, gb)] = [&a, &b].map(|word| endpoints(word));
    assert_eq!(qa, qb);
    assert_eq!(pa, pb);
    assert_ne!(ga, gb);
    let [private_a, private_b] = [a, b].map(|word| {
        let counts = private_counts(&word);
        assert_eq!(drive(word, &GOLDEN_PRIVATE), counts);
        counts
    });
    assert_eq!(private_a, [0, -1, -1]);
    assert_eq!(private_b, [0, 2, 2]);
    let splits = [ga, gb].map(|g| salem_clock_split(samples(g, &GOLDEN_PARENT)));
    assert_eq!(splits, [(0, [-2, -1]), (0, [4, 2])]);
    let alternating = salem_clock_residual(samples(pa, &PLASTIC_PARENT));
    println!(
        "Raw ports: both quartics {qa:?}, same plastic tape residual {alternating}; golden splits {splits:?}."
    );

    let [ca, cb] = [a, b].map(|word| endpoints(&clean_port(word)));
    assert_eq!(ca, cb);
    assert_eq!(ca.0, qa.map(|v| 9 * v));
    assert_eq!(salem_clock_residual(samples(ca.1, &PLASTIC_PARENT)), 0);
    assert_eq!(
        salem_clock_split(samples(ca.2, &GOLDEN_PARENT)),
        (0, [0; 2])
    );
    println!(
        "Clean +9 ports: identical full states after the six-tick flush, both private clocks quiet."
    );
}

#[test]
fn chronology_golden_taps_have_different_blind_laps() {
    fn difference(a: [i128; 7], b: [i128; 7]) -> [i128; 7] {
        std::array::from_fn(|i| b[i] - a[i])
    }

    fn lift([a, b]: [i128; 2]) -> [i128; 7] {
        let mut result = [0; 7];
        for (i, h) in PLASTIC_PARENT.into_iter().chain([1]).enumerate() {
            result[i] += a * h;
            result[i + 1] += b * h;
        }
        result
    }

    let words = arrival_words();
    let [(_, pa, ga), (_, pb, gb)] = words.map(|word| endpoints(&word));
    assert_eq!(pa, pb);
    let increment = [-1, 1];
    let mut phase = difference(ga, gb);
    let taps: [[i128; 2]; 6] = std::array::from_fn(|_| {
        let [a, b] = [phase[5], phase[6]];
        assert_eq!(phase, lift([a, b]));
        assert_eq!(a * a + a * b + b * b, 1);
        phase = step(phase, &GOLDEN_PARENT);
        [a, b]
    });
    assert_eq!(taps, [[-1, 1], [-1, 0], [0, -1], [1, -1], [1, 0], [0, 1]]);
    assert_eq!(phase, lift(increment));
    println!("golden tap differences by lap: {taps:?}");

    for (choices, final_phase) in [([1, 1, 1], [0, 0]), ([1, 0, 1], [-1, 0])] {
        let mut plastic = [[0; 5]; 2];
        let mut golden = [[0; 7]; 2];
        let mut carry = [0, 0];
        for choice in choices {
            for (i, selected) in [0, choice].into_iter().enumerate() {
                for u in words[selected] {
                    plastic[i] = step(plastic[i], &PLASTIC_PARENT);
                    golden[i] = step(golden[i], &GOLDEN_PARENT);
                    plastic[i][0] += u;
                    golden[i][0] += u;
                }
            }
            assert_eq!(plastic[0], plastic[1]);
            let [a, b] = carry;
            // One known 16-tick block multiplies the old difference by x^4 = -x.
            carry = [b - choice as i128, -a - b + choice as i128];
            assert_eq!(difference(golden[0], golden[1]), lift(carry));
        }
        assert_eq!(carry, final_phase);
        println!("block choices {choices:?}: golden carry {carry:?}");
    }
}

#[test]
fn chronology_can_tie_on_the_whole_golden_state_and_more_moments() {
    let block = GOLDEN_PARENT.into_iter().chain([1]);
    let width = block.clone().count();
    for order in 1_u32..=4 {
        let blocks = 1_usize << order;
        let len = width * blocks;
        let (mut a, mut b) = (vec![0; len], vec![0; len]);
        // The block sign is the parity of the chosen powers of two.
        for i in 0..blocks {
            let sign = if i.count_ones() % 2 == 0 { 1 } else { -1 };
            for (j, coefficient) in block.clone().enumerate() {
                let tick = len - 1 - (width * i + j);
                a[tick] = (sign * coefficient).max(0);
                b[tick] = (-sign * coefficient).max(0);
            }
        }
        a[3] += 1;
        b[3] += 1;
        let (counts_a, burst_a) = stats(&a);
        let (counts_b, burst_b) = stats(&b);
        if order == 2 {
            assert_eq!(counts_a[..2], [13, 189]);
            assert_eq!(counts_a, counts_b);
        }
        assert_eq!((burst_a, burst_b), (order % 2 == 1, order % 2 == 0));
        assert_eq!(endpoints(&a), endpoints(&b));

        let moment_difference = |power| {
            a.iter()
                .zip(&b)
                .enumerate()
                .filter(|(_, (a, b))| a != b)
                .map(|(tick, (&a, &b))| (a - b) * (tick as i128).pow(power))
                .sum::<i128>()
        };
        for power in 0..order {
            assert_eq!(moment_difference(power), 0, "m={order}, power={power}");
        }
        let factorial: i128 = (1..=order).map(i128::from).product();
        let first_difference =
            2 * factorial * 8_i128.pow(order) * 2_i128.pow(order * (order - 1) / 2);
        assert_eq!(moment_difference(order).abs(), first_difference);
        println!(
            "{len} ticks: endpoints and moments below {order} agree; moment {order} differs by {first_difference} in magnitude, and only one history has a triple."
        );
    }
}
