use morph::experimental::{
    cartan::Cartan,
    star::{Regime, Star, StarLadder},
};

#[test]
fn neighbouring_mirrors_cycle_the_point_differences() {
    for n in 2..=12 {
        let path = Cartan::star([n - 2, 0, 0]).unwrap();
        assert_eq!(path.coxeter_law().unwrap(), vec![1; n]);
        // Start at e_0 - e_1. The wrap e_(n-1) - e_0 is minus every simple root.
        let mut difference = vec![0; n - 1];
        difference[0] = 1;
        for tick in 1..=n {
            path.lap(&mut difference).unwrap();
            let i = tick % n;
            for (j, &coordinate) in difference.iter().enumerate() {
                assert_eq!(coordinate, if i == n - 1 { -1 } else { i64::from(i == j) });
            }
        }
    }
}

#[test]
fn counting_the_hub_in_each_arm_gives_the_point_threshold() {
    for q in 2..=7 {
        for r in 2..=12 {
            let star = Star::new(1, q - 1, r - 1).unwrap();
            let det = Cartan::star([1, q as usize - 1, r as usize - 1])
                .unwrap()
                .determinant();
            // Scale the junction excess by 2qr before comparing.
            let margin = i64::from(2 * (q + r)) - i64::from(q * r);
            assert_eq!(det, Some(margin), "q={q}, r={r}");
            let regime = match margin.signum() {
                -1 => Regime::Grows,
                0 => Regime::Balances,
                _ => Regime::Rotates,
            };
            assert_eq!(star.regime(), regime, "q={q}, r={r}");
        }
    }
}

#[test]
fn the_one_flip_ceilings_rise_from_plastic_toward_golden() {
    assert_eq!(Star::new(1, 1, 1).unwrap().short_law(), [-1, 0, 1]);
    let golden = (1.0 + 5.0_f64.sqrt()) / 2.0;
    let mut previous = 1.0;
    for q in 3..=24 {
        let ladder = StarLadder::new(1, q - 1).unwrap();
        let mut expected = vec![-1; q as usize + 1];
        expected[q as usize - 1] = 0;
        expected[q as usize] = 1;
        assert_eq!(ladder.limit_law(), expected);
        let limit = ladder.limit();
        assert!(previous < limit && limit < golden);
        previous = limit;
        let mut last = 1.0;
        for r in 3..=18 {
            if let Some(x) = ladder.stretch(r - 1) {
                assert!(last < x && x < limit, "q={q}, r={r}");
                last = x;
            }
        }
        assert!(last > 1.0);
    }
    assert!(golden - previous < 1e-5);
}

#[test]
fn kim_level_one_compares_polynomials_not_rounded_radii() {
    use morph::experimental::unit_law::{self, Growth};
    use morph::polynomial::exact_quotient;

    // Kim, Table 1: degree, radius in printed units of 10^-5,
    // ascending coefficients through the middle, expected sorted star arms.
    type Row = (usize, u32, &'static [i64], &'static [[u32; 3]]);
    let rows: [Row; 11] = [
        (10, 117628, &[1, 1, 0, -1, -1, -1], &[[1, 2, 6]]),
        (10, 121639, &[1, 0, 0, 0, -1, -1], &[]),
        (10, 126123, &[1, 0, -1, 0, 0, -1], &[[1, 2, 8]]),
        (8, 128064, &[1, 0, 0, -1, -1], &[[1, 2, 9], [1, 3, 4]]),
        (10, 129349, &[1, 0, -1, -1, 0, 1], &[[1, 2, 10]]),
        (10, 135098, &[1, -1, 0, 0, -1, 1], &[]),
        (8, 136000, &[1, -1, 1, -2, 1], &[[1, 3, 5]]),
        (10, 138364, &[1, -1, 0, -1, 1, -1], &[]),
        (
            6,
            140127,
            &[1, 0, -1, -1],
            &[[1, 3, 6], [1, 4, 4], [2, 2, 3]],
        ),
        (8, 142501, &[1, -1, 0, -1, 1], &[[1, 3, 7]]),
        (10, 143100, &[1, -1, -1, 1, 0, -1], &[]),
    ];
    let polynomials = rows.map(|(degree, radius, half, _)| {
        let p: Vec<i128> = half
            .iter()
            .chain(half[..half.len() - 1].iter().rev())
            .map(|&c| c.into())
            .collect();
        assert_eq!(p.len(), degree + 1);
        // Independent printed radius checks transcription, not factor identity.
        let at = |x: f64| p.iter().rev().fold(0.0, |y, &c| y * x + c as f64);
        assert!(
            at((f64::from(radius) - 0.5) / 1e5) < 0.0 && at((f64::from(radius) + 0.5) / 1e5) > 0.0
        );
        p
    });
    // Sign at a/b, clearing the positive denominator. Each Salem polynomial
    // is negative between 1 and its unique expanding root, positive beyond.
    fn sign(p: &[i128], a: i128, b: i128) -> i128 {
        let mut power = 1;
        let mut value = 0;
        for &c in p.iter().rev() {
            value = a * value + c * power;
            power *= b;
        }
        value.signum()
    }
    for (i, p) in polynomials.iter().enumerate() {
        assert_eq!(sign(p, 129, 100), if i < 4 { 1 } else { -1 });
        assert_eq!(sign(p, 4, 3), if i < 5 { 1 } else { -1 });
        assert_eq!(sign(p, 36, 25), 1);
    }
    assert_eq!(sign(&[-1, -1, 0, 1], 4, 3), 1);
    for (a, b) in [(1, 3), (2, 2)] {
        let law: Vec<_> = Star::new(a, b, 11)
            .unwrap()
            .coxeter_law()
            .into_iter()
            .map(i128::from)
            .collect();
        assert_eq!(sign(&law, 36, 25), -1);
    }
    let mut hits = rows.map(|_| Vec::new());
    for a in 1..=10 {
        for b in a..=10 {
            for c in b..=10 {
                let law: Vec<i128> = Star::new(a, b, c)
                    .unwrap()
                    .coxeter_law()
                    .into_iter()
                    .map(i128::from)
                    .collect();
                for (i, p) in polynomials.iter().enumerate() {
                    if let Some(q) = exact_quotient(&law, p).unwrap() {
                        if q != [1] {
                            let q: Vec<_> =
                                q.into_iter().map(|n| i64::try_from(n).unwrap()).collect();
                            assert_eq!(unit_law::read(&q).unwrap().residual, Growth::Cyclotomic);
                        }
                        hits[i].push([a, b, c]);
                    }
                }
                if [a, b, c] == [1, 2, 7] {
                    let missing = exact_quotient(&law, &[1, 1]).unwrap().unwrap();
                    assert_eq!(missing, [1, 0, 0, -1, 0, -1, 0, -1, 0, 0, 1]);
                    assert!(!polynomials.contains(&missing));
                }
            }
        }
    }
    for ((_, _, _, expected), actual) in rows.into_iter().zip(hits) {
        assert_eq!(actual, expected);
    }
    // P(x)P(-x) = Q(x²) for monic P of even degree.
    let p = &polynomials[0];
    let mut product = vec![0; 2 * p.len() - 1];
    for (i, &u) in p.iter().enumerate() {
        for (j, &v) in p.iter().enumerate() {
            product[i + j] += if j % 2 == 0 { u * v } else { -u * v };
        }
    }
    assert!(product.iter().skip(1).step_by(2).all(|&c| c == 0));
    assert!(product.iter().step_by(2).eq(&polynomials[7]));
}
