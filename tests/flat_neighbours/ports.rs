use morph::experimental::rank::{infer, next_word};

const PORT_TRAIN: usize = 12;
type PortTape = [i64; 39];

// Learn each scalar law on the same prefix, then issue before receipt.
// The ceiling is set by the amount of evidence, not the generator.
fn forecast_port(tape: &PortTape) -> Vec<i64> {
    let law = infer(&tape[..PORT_TRAIN], PORT_TRAIN / 2).unwrap().law;
    for i in PORT_TRAIN..tape.len() {
        assert_eq!(next_word(&law, &tape[..i]), Some(tape[i]));
    }
    law
}

// Each replacement is issued from three source words alone. Unseal the
// target only after deciding whether *any* integer receipt could fit.
fn damage_port(source: &PortTape, target: &PortTape, taps: Poly, d: i128) {
    let issue = |[a, b, c]: Poly| {
        let [x, y, z] = taps;
        let numerator = a * x + b * y + c * z;
        (numerator, numerator.rem_euclid(d) != 0)
    };
    let window = |t: usize| [0, 1, 2].map(|j| i128::from(source[t - 3 + j]));
    let changed = PORT_TRAIN + 2;
    // A single changed source word crosses the newest, middle, then
    // oldest tap. Test a complete set of residues, including a nonzero
    // multiple of the learned denominator, and both signs of one count.
    for delta in (-1..=d).filter(|&v| v != 0) {
        let mut flags = 0;
        let mut misses = 0;
        for t in changed..=changed + 4 {
            let mut input = window(t);
            if (t - 3..t).contains(&changed) {
                input[changed + 3 - t] += delta;
            }
            let (numerator, flagged) = issue(input);
            let residual = numerator - d * i128::from(target[t]);
            let affected = (changed + 1..=changed + 3).contains(&t);
            assert_eq!(flagged, affected && delta % d != 0);
            assert_eq!(residual != 0, affected);
            flags += usize::from(flagged);
            misses += usize::from(residual != 0);
        }
        if delta == 1 || delta == d {
            println!(
                "taps {taps:?}/{d}, +{delta} at {changed}: {flags} impossible, {misses} wrong"
            );
        }
    }

    // Move the *whole* source clock back one tick. Every window still
    // belongs to its original lattice, but now predicts yesterday.
    let mut wrong = 0;
    for t in PORT_TRAIN..target.len() {
        let (numerator, flagged) = issue(window(t - 1));
        assert!(!flagged);
        assert_eq!(numerator / d, i128::from(target[t - 1]));
        wrong += usize::from(numerator != d * i128::from(target[t]));
    }
    assert!(wrong > 0);
    println!(
        "one tick late: 0 impossible, {wrong}/{} wrong",
        target.len() - PORT_TRAIN
    );

    // Two changes in the kernel leave even the receipt unchanged.
    // A neighbouring window sees only one of them and breaks the tie.
    let t = changed + 3;
    let [x, y, _] = taps;
    let [a, b, c] = window(t);
    let hidden = issue([a + y, b - x, c]);
    assert_eq!(hidden, (d * i128::from(target[t]), false));
    let [b, c, e] = window(t + 1);
    let (next, _) = issue([b - x, c, e]);
    assert_ne!(next, d * i128::from(target[t + 1]));
}

// Compare simultaneous rank with the rank after lifting the first
// port to its inferred delays. This control has a three-column lift.
fn compare_ports(source: &PortTape, target: &PortTape) -> (usize, Option<i128>) {
    let law = forecast_port(source);
    let other = forecast_port(target);
    let order = law.len() - 1;
    assert_eq!(order, 3);
    let row = |i: usize| [0, 1, 2].map(|j| i128::from(source[i + j]));
    let history = [0, 1, 2].map(row);
    let volume = det(history);
    assert_ne!(volume, 0);
    let simultaneous = if (0..PORT_TRAIN).any(|i| {
        (0..i).any(|j| {
            i128::from(source[i]) * i128::from(target[j])
                != i128::from(source[j]) * i128::from(target[i])
        })
    }) {
        2
    } else {
        1
    };

    // Cramer's rule on the first three equations. Only admit the map
    // if every remaining training equation agrees without rounding.
    let coefficients = [0, 1, 2].map(|column| {
        let mut matrix = history;
        for (i, r) in matrix.iter_mut().enumerate() {
            r[column] = i128::from(target[i + order]);
        }
        det(matrix) * volume.signum()
    });
    let residual = |i: usize| {
        let [a, b, c] = row(i - order);
        let [x, y, z] = coefficients;
        a * x + b * y + c * z - volume.abs() * i128::from(target[i])
    };
    let fits = (order..PORT_TRAIN).all(|i| residual(i) == 0);
    let denominator = fits.then(|| {
        let mut d = volume.abs();
        for c in coefficients {
            let mut r = c.rem_euclid(d);
            while r != 0 {
                (d, r) = (r, d % r);
            }
        }
        let reduced = volume.abs() / d;
        if simultaneous == 2 {
            damage_port(source, target, coefficients.map(|c| c / d), reduced);
        }
        reduced
    });
    let misses = (PORT_TRAIN..target.len())
        .filter(|&i| residual(i) != 0)
        .count();
    println!(
        "laws {law:?} {other:?}; simultaneous {simultaneous}; volume {volume}; \
         next numerator {coefficients:?}; reduced denominator {denominator:?}; \
         held-out nonzero residuals {misses}/{}",
        target.len() - PORT_TRAIN
    );
    assert_port_forecast(fits, misses, law, other);
    (simultaneous, denominator)
}

fn assert_port_forecast(fits: bool, misses: usize, law: Vec<i64>, other: Vec<i64>) {
    if fits {
        assert_eq!(misses, 0);
        assert_eq!(law, other);
    } else {
        assert!(misses > 0);
        assert_eq!(other.len(), law.len() + 1);
        // The fourth direction is shared by neither the first port
        // nor its delays: the longer law is the shorter times 1+S.
        let mut product = vec![0; law.len() + 1];
        for (i, c) in law.into_iter().enumerate() {
            product[i] += c;
            product[i + 1] += c;
        }
        assert_eq!(other, product);
    }
}

#[test]
fn blind_gap_ports() {
    let tape = |basis, start| {
        let mut list = unit_gaps(basis).skip(start);
        std::array::from_fn(|_| i64::try_from(list.next().unwrap()[0]).unwrap())
    };
    let first = tape(BY_POWERS, 4);
    let second = tape(ROUNDER, 4);
    let shifted = tape(ROUNDER, 9);
    assert_eq!(compare_ports(&first, &first), (1, Some(1)));
    for target in [&second, &shifted] {
        assert_eq!(compare_ports(&first, target), (2, Some(1)));
        assert_eq!(compare_ports(target, &first), (2, Some(23)));
    }

    // Opposite phases cancel at one observation, but not at the other.
    let machine = |phase: i64| -> (PortTape, PortTape) {
        let wave = |i| if i % 2 == 0 { phase } else { -phase };
        (
            std::array::from_fn(|i| first[i] + wave(i) + wave(i + 1)),
            std::array::from_fn(|i| second[i] + wave(i)),
        )
    };
    let (a, b) = machine(1);
    let (c, d) = machine(-1);
    assert_eq!(a, c);
    assert_ne!(b[PORT_TRAIN], d[PORT_TRAIN]);
    for target in [&b, &d] {
        assert_eq!(compare_ports(&a, target), (2, None));
    }
}
