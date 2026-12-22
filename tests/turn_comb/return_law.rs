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
