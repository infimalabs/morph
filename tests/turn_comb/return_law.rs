use super::Rung;

// Reflect the nine actual ports, without assuming equal side amplitudes.
fn reflect(ports: [i64; 9]) -> [i64; 9] {
    let sum = ports.iter().sum::<i64>();
    assert_eq!(sum % 9, 0);
    ports.map(|x| 2 * (sum / 9) - x)
}

#[test]
fn equal_delay_does_not_preserve_a_growth_cap() {
    // With matching prehistory even a quadratic probe looks eight ticks late.
    // Reading one tick later at the common mark gives nine for both paths.
    let mut ports = [36; 9];
    for t in 0_i64..=10 {
        ports[0] = t * t;
        ports = reflect(ports);
        assert_eq!(ports[0], (t - 8).pow(2));
        assert_eq!(&ports[1..], &[t * t - 7 * t + 28; 8]);
    }

    // Close the reflected loop. Its side amplitudes and core all double.
    let rung = Rung::Forward(10);
    let mut launch = [2; 9];
    launch[0] = 11;
    let returned = reflect(launch);
    assert_eq!(&returned[1..], &[4; 8]);
    let input = [returned[0], -1, -4, -7];
    let junction = rung.junction();
    let output = std::array::from_fn(|i| {
        junction[i]
            .iter()
            .zip(input)
            .map(|(x, y)| x * y)
            .sum::<i64>()
    });
    assert_eq!(output, [launch[0], -2, -8, -14]);

    // The FIFO polynomial vanishes at one with negative slope. Each Horner
    // prefix is positive at 3/2, so by induction stays positive above it.
    let law = rung.law();
    assert_eq!(law.iter().sum::<i64>(), 0);
    let slope: i64 = law.iter().zip(0..).map(|(c, degree)| c * degree).sum();
    assert_eq!(slope, -1);
    let mut scaled = 0;
    for (degree, coefficient) in law.iter().rev().enumerate() {
        scaled = 3 * scaled + (coefficient << degree);
        assert!(scaled > 0);
    }
}

#[test]
fn equal_delay_returns_separate_only_after_the_fifo_flushes() {
    let g = |t: i64| t.pow(3);
    let residual = |t, w, next| 9 * next - 7 * w + 7 * g(t + 1) - 9 * g(t);

    let mut fifo = [0; 8];
    fifo[7] = 71;
    let returned: [i64; 10] = std::array::from_fn(|t| {
        let slot = t % fifo.len();
        std::mem::replace(&mut fifo[slot], g(t as i64))
    });
    let [a, b, c] = [returned[7], returned[8], returned[9]];
    assert_eq!([a, b, c], [71, 0, 1]);
    assert_eq!(residual(7, a, b), 0);
    assert_eq!(residual(8, b, c), 504);

    // Equal sides give the one-reading tie. Unequal sides with the same
    // sum show the residual does not require the common-mode ansatz.
    for spread in [0, 1] {
        let mut ports = [190; 9];
        ports[1] += spread;
        ports[2] -= spread;
        let [a, b, c] = [7, 8, 9].map(|t| {
            ports[0] = g(t);
            ports = reflect(ports);
            ports[0]
        });
        assert_eq!([a, b, c], [71, 0, -55]);
        assert_eq!(residual(7, a, b), 0);
        assert_eq!(residual(8, b, c), 0);
    }

    // A zero-filled nine-word line still returns zero at both ticks.
    assert_eq!(residual(8, 0, 0), 495);
    // A trusted zero reset permits a cheaper discriminator at launch.
    let mut impulse = [0; 9];
    impulse[0] = 9;
    assert_eq!(reflect(impulse)[0], -7);
}
