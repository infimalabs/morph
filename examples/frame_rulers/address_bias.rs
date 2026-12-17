fn bayes_and_overlap(bias: &[f64], p: f64, q: f64) -> [f64; 2] {
    match bias.split_first() {
        None => [p.min(q) / 2.0, (p * q).sqrt()],
        Some((&d, rest)) => {
            let [le, lh] = bayes_and_overlap(rest, p * (0.5 + d), q / 2.0);
            let [re, rh] = bayes_and_overlap(rest, p * (0.5 - d), q / 2.0);
            [le + re, lh + rh]
        }
    }
}

fn bias(c: f64, alpha: f64, k: u32) -> f64 {
    c * f64::from(k).powf(-alpha)
}

// h² = (1 + sqrt(1 - 4d²))/2. Rationalize 1 - h² before taking a log.
fn log_drop(d: f64) -> f64 {
    -0.5 * (-2.0 * d * d / (1.0 + (1.0 - 4.0 * d * d).sqrt())).ln_1p()
}

#[test]
fn address_bias_bayes_error_from_all_finite_addresses() {
    let mut last_errors = [0.5; 3];
    for n in [0, 1, 4, 8, 12] {
        let mut across = 0.0;
        for (i, alpha) in [0.25, 0.5, 1.0].into_iter().enumerate() {
            let biases: Vec<_> = (1..=n).map(|k| bias(0.25, alpha, k)).collect();
            let h = (-biases.iter().copied().map(log_drop).sum::<f64>()).exp();
            let [e, direct_h] = bayes_and_overlap(&biases, 1.0, 1.0);
            assert!((h - direct_h).abs() < 1e-12);
            let lower = h * h / (2.0 * (1.0 + (1.0 - h * h).sqrt()));
            assert!(e > 0.0 && lower <= e + 1e-12 && e <= h / 2.0 + 1e-12);
            assert!(e <= last_errors[i] + 1e-12 && e >= across - 1e-12);
            across = e;
            last_errors[i] = e;
            if n == 1 {
                assert_eq!(e, 0.375);
            }
        }
    }
    assert!(last_errors[0] < last_errors[1] && last_errors[1] < last_errors[2]);
    assert_eq!(bayes_and_overlap(&[0.0; 4], 1.0, 1.0), [0.5, 1.0]);
}

#[test]
fn address_bias_dyadic_windows_separate_the_three_scales() {
    // On (n, 2n] compare against the integral of the quadratic term.
    // Its coefficient cancels; the three predictions are sqrt, constant, inverse.
    let c = 0.25;
    for (alpha, ratio) in [(0.25, 2.0_f64.sqrt()), (0.5, 1.0), (1.0, 0.5)] {
        let loss = |n: u32| {
            (n + 1..=2 * n)
                .map(|k| log_drop(bias(c, alpha, k)))
                .sum::<f64>()
        };
        let near = loss(4096);
        let far = loss(8192);
        assert!((far / near - ratio).abs() < 0.001);
        if alpha == 0.5 {
            assert!((near - c * c / 2.0 * 2.0_f64.ln()).abs() < 0.00001);
        }
    }
}
