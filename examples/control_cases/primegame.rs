use morph::LogScale;

// Conway's ordered PRIMEGAME. The seed and all instructions use only these primes.
const RATIOS: [(u16, u16); 14] = [
    (17, 91),
    (78, 85),
    (19, 51),
    (23, 38),
    (29, 33),
    (77, 29),
    (95, 23),
    (77, 19),
    (1, 17),
    (11, 13),
    (13, 11),
    (15, 2),
    (1, 7),
    (55, 1),
];
const PRIMES: [u16; 10] = [2, 3, 5, 7, 11, 13, 17, 19, 23, 29];

fn valuations(mut n: u16) -> [i32; 10] {
    let v = PRIMES.map(|p| {
        let mut e = 0;
        while n.is_multiple_of(p) {
            e += 1;
            n /= p;
        }
        e
    });
    assert_eq!(n, 1, "unrepresented prime factor");
    v
}

#[test]
fn primegame_reads_the_first_ten_prime_exponents() {
    let program = RATIOS.map(|(a, b)| {
        let (numerator, denominator) = (valuations(a), valuations(b));
        let delta: [i32; 10] = std::array::from_fn(|i| numerator[i] - denominator[i]);
        let scale = LogScale::from_factor(f64::from(a) / f64::from(b)).unwrap();
        (delta, scale)
    });
    let mut state = valuations(2);
    let mut scale = LogScale::from_factor(2.0).unwrap();
    let mut expected = PRIMES.into_iter();
    // Each accepted instruction changes a valuation by at most three. This
    // fuel bound also keeps all exact coordinates far inside i32.
    for _ in 0..1_000_000 {
        let (delta, step) = program
            .iter()
            .find(|(d, _)| (0..10).all(|i| state[i] + d[i] >= 0))
            .expect("unexpected halt before the tenth prime");
        for (v, change) in state.iter_mut().zip(delta) {
            *v += change;
        }
        scale = scale.compose(*step).unwrap();
        if state[1..].iter().all(|&v| v == 0) {
            let exponent = state[0];
            assert_eq!(exponent, i32::from(expected.next().unwrap()));
            assert!((scale.ln() - f64::from(exponent) * std::f64::consts::LN_2).abs() < 1e-8);
            if expected.len() == 0 {
                return;
            }
        }
    }
    panic!("fuel exhausted, not a halt or end of the prime sequence");
}
