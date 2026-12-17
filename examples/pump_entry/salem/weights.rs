use super::{
    DUAL, FORWARD, Poly, characteristic, coxeter, coxeter_element, divide, increasing_zero, mul,
    scaled, star, weighted_rank_blend, weighted_rank_top,
};

// Clear the hub-edge denominators by a diagonal change of basis followed by
// scaling the whole lap by d. Each directed edge pair has the same product
// as in the symmetric Gram matrix; the hub reflection acts last.
fn weighted_rank_gram_rows(n: usize, k: i128, d: i128) -> Vec<Poly> {
    let mut a = star([1, 2, n - 4]);
    a[0][4] = -d;
    for (arm, strength) in [(1, 2 * d - k), (2, k)] {
        a[0][arm] = -strength;
        if strength == 0 {
            a[arm][0] = 0;
        }
    }
    a
}

fn weighted_rank_lap(n: usize, k: i128, d: i128) -> Vec<Poly> {
    let a = weighted_rank_gram_rows(n, k, d);
    let mut lap = vec![vec![0; n]; n];
    for (i, row) in lap.iter_mut().enumerate() {
        row[i] = d;
    }
    for i in (0..n).rev() {
        for j in 0..n {
            let incident: i128 = a[i]
                .iter()
                .zip(&lap)
                .enumerate()
                .filter(|(node, _)| *node != i)
                .map(|(_, (edge, row))| edge * row[j])
                .sum();
            lap[i][j] = -lap[i][j] - if i == 0 { incident / d } else { incident };
        }
    }
    lap
}

#[test]
fn weighted_rank_reflection_coefficients_match_the_charged_blend() {
    for n in 5..=12 {
        for (k, d) in [(0, 1), (1, 2), (1, 1), (3, 2), (2, 1)] {
            let (law, remainder) = divide(&weighted_rank_blend(n, k, d), 1);
            assert_eq!(remainder, 0);
            // Convert coefficients of d*E(x) to those of det(xI-d*C).
            let scaled: Poly = law
                .iter()
                .enumerate()
                .map(|(i, c)| c * d.pow((n - i) as u32) / d)
                .collect();
            assert_eq!(characteristic(&weighted_rank_lap(n, k, d)), scaled);
            assert_eq!(law.iter().sum::<i128>(), 6 * d - k * (n as i128 - 3));
            let old = weighted_rank_gram_rows(n, k, d);
            let next = weighted_rank_gram_rows(n + 1, k, d);
            for (row, grown) in old.iter().zip(&next) {
                assert_eq!(row, &grown[..n]);
            }
            if (k, d) == (1, 1) {
                assert_eq!(law, coxeter(n));
            }
        }
    }
}

#[test]
fn straight_star_tangent_stretches_but_boundary_curve_shears() {
    let arms = [1, 2, 5];
    let rows = star(arms);
    // In this unequal-arm star g=(1,1,1) is affine. For d=(4,-3,0),
    // sum r_i d_i=0, sum r_i d_i²=14 and the hub-one null norm² is 10/3.
    let direction = [4.0, -3.0, 0.0];
    let sites: Vec<_> = std::iter::once((0, 0))
        .chain(
            arms.into_iter()
                .enumerate()
                .flat_map(|(arm, n)| (1..=n).map(move |depth| (arm, depth))),
        )
        .collect();
    let depths: Vec<_> = sites.iter().map(|&(_, depth)| depth).collect();
    let profile = |g: [f64; 3]| -> Vec<_> {
        sites
            .iter()
            .map(|&(arm, j)| {
                if j == 0 {
                    1.0
                } else {
                    g[arm] * (1.0 - j as f64 / (arms[arm] + 1) as f64)
                }
            })
            .collect()
    };
    let adjacent = |g: [f64; 3], i: usize, state: &[f64]| -> f64 {
        rows[i]
            .iter()
            .zip(state)
            .enumerate()
            .filter(|&(_, (&edge, _))| edge == -1)
            .map(|(j, (_, &v))| {
                if i == 0 || j == 0 {
                    g[sites[i.max(j)].0] * v
                } else {
                    v
                }
            })
            .sum()
    };
    let original = profile([1.0; 3]);
    for side in [-1.0, 1.0] {
        let mut previous_error = f64::INFINITY;
        for size in [0.01_f64, 0.001] {
            let t = side * size;
            let linear = direction.map(|d| 1.0 + t * d);
            let curve = linear.map(|g| g / (1.0 + 7.0 * t * t).sqrt());
            let linear_pivot = 2.0 - adjacent(linear, 0, &profile(linear));
            assert!((linear_pivot + 14.0 * t * t).abs() < 2e-15);
            let mu = star_perron(rows.len(), |i, s| adjacent(linear, i, s));
            let k = 21.0 / 5.0;
            let log_stretch = 2.0 * (mu / 2.0).acosh();
            assert!(((mu - 2.0) / (t * t) - k).abs() < 3.0 * size);
            let error = (log_stretch / size - 2.0 * k.sqrt()).abs();
            assert!(error < 2.0 * size && error < previous_error / 4.0);
            previous_error = error;

            let h = profile(curve);
            assert!((star_perron(rows.len(), |i, s| adjacent(curve, i, s)) - 2.0).abs() < 2e-14);
            for (i, &v) in h.iter().enumerate() {
                assert!((2.0 * v - adjacent(curve, i, &h)).abs() < 2e-15);
            }
            let lap = |s: &mut [f64]| star_color_lap(s, &depths, |i, x| adjacent(curve, i, x));
            let mut old = original.clone();
            lap(&mut old);
            assert!((old[1] - original[1]).abs() > 2.0 * size);
            let mut fixed = h.clone();
            lap(&mut fixed);
            let mut imbalance: Vec<_> = h
                .iter()
                .zip(&depths)
                .map(|(v, j)| if j % 2 == 0 { 0.0 } else { *v })
                .collect();
            for _ in 0..4 {
                lap(&mut imbalance);
            }
            for ((&v, &fixed), (&im, &depth)) in
                h.iter().zip(&fixed).zip(imbalance.iter().zip(&depths))
            {
                let expected = if depth % 2 == 0 { 8.0 } else { 9.0 } * v;
                assert!((fixed - v).abs() < 2e-15);
                assert!((im - expected).abs() < 3e-14);
            }
        }
    }
}

#[test]
fn weighted_rank_fractional_trace_crosses_unity_smoothly() {
    use std::f64::consts::PI;

    let trace = |m: f64, q: f64| {
        let unity = 6.0 / m;
        if q == unity {
            return 2.0;
        }
        if q > unity {
            // Even the largest admitted charge has rest below exp(1).
            let t = increasing_zero(0.0, 1.0, |t| {
                2.0 * (1.5 * t).sinh() * (0.5 * (m + 1.0) * t).cosh() / (0.5 * m * t).sinh() - q
            });
            2.0 * t.cosh()
        } else {
            let theta = increasing_zero(0.0, PI / (m + 1.0), |theta| {
                q - 2.0 * (1.5 * theta).sin() * (0.5 * (m + 1.0) * theta).cos()
                    / (0.5 * m * theta).sin()
            });
            2.0 * theta.cos()
        }
    };
    let native_trace = |m, q| weighted_rank_top(m, q).powi(2) - 2.0;
    for q in [0.5, 1.0, 1.5, 2.0] {
        for m in 2..=14 {
            let interpolated = trace(m as f64, q);
            let native = native_trace(m, q);
            assert!((interpolated - native).abs() < 1e-12, "m={m} q={q}");
        }
        let critical = 6.0 / q;
        let half_below = trace(critical - 0.5, q);
        let half_above = trace(critical + 0.5, q);
        assert!(native_trace(critical as usize - 1, q) < half_below && half_below < 2.0);
        assert!(2.0 < half_above && half_above < native_trace(critical as usize + 1, q));

        // Both one-sided divided differences converge to the same slope.
        let slope = 12.0 / (critical * (critical * critical + 3.0 * critical + 6.0));
        for sign in [-1.0, 1.0] {
            let slope_at = |step| (trace(critical + step, q) - 2.0) / step;
            let coarse = (slope_at(sign / 128.0) / slope - 1.0).abs();
            let fine = (slope_at(sign / 256.0) / slope - 1.0).abs();
            assert!(
                fine < 0.6 * coarse && fine < 0.01,
                "q={q} sign={sign} fine={fine}"
            );
        }
    }
    // Rank s = m + 3 at native charge one. The error of the secant
    // derivative is first order on either side, not a fitted central slope.
    for sign in [-1.0, 1.0] {
        let error = |h: f64| ((trace(6.0 + sign * h, 1.0) - 2.0) / (sign * h) - 1.0 / 30.0).abs();
        let (coarse, fine) = (error(1e-3), error(1e-4));
        assert!(fine < 1e-6 && (0.08..0.12).contains(&(fine / coarse)));
    }
    // Affine E7: (x−1)² Φ₂² Φ₃ Φ₄. Its unity value changes by −2,
    // not −1, per site added to the moving arm.
    use morph::experimental::star::Star;
    let affine = Star::new(1, 3, 3).unwrap();
    let law = affine.coxeter_law();
    assert_eq!(law, [1, 1, 0, -1, -2, -1, 0, 1, 1]);
    let half_second: i64 = law
        .iter()
        .enumerate()
        .skip(2)
        .map(|(j, c)| c * (j * (j - 1) / 2) as i64)
        .sum();
    let next = Star::new(1, 3, 4).unwrap();
    assert_eq!(
        (next.determinant() - affine.determinant(), half_second),
        (-2, 24)
    );
}

#[test]
fn weighted_rank_ceiling_and_unity_crossover() {
    for (q, n) in [(0.5, 80), (1.5, 32)] {
        let r = increasing_zero(1.0, 2.0, |x| x * x * x - q * x - 1.0);
        let lambda = (2.0 * (weighted_rank_top(n - 3, q) / 2.0).acosh()).exp();
        let gap = q * r * (1.0 + r) / ((3.0 * r * r - q) * r.powi(n as i32 - 2));
        assert!(((r - lambda) / gap - 1.0).abs() < 0.01);
    }
    for c in 2..=8 {
        let weighted = characteristic(&weighted_rank_lap(c + 4, 2, 1));
        let (common, remainder) = divide(&weighted, -1);
        assert_eq!(remainder, 0);
        let ordinary = characteristic(&coxeter_element(&star([2, 2, c])));
        assert_eq!(ordinary, mul(&[1, 1, 1], &common));
    }
    for m in [128, 512] {
        let scale = m as f64;
        let theta = 2.0 * scale * (weighted_rank_top(m, 3.0 / scale) / 2.0).acos();
        assert!((0.0..std::f64::consts::PI).contains(&theta));
        assert!((3.0 * theta / (theta / 2.0).tan() - 3.0).abs() < 20.0 / scale);
        assert!((weighted_rank_top(m, 6.0 / scale) - 2.0).abs() < 1e-14);
        let s = 2.0 * scale * (weighted_rank_top(m, 9.0 / scale) / 2.0).acosh();
        assert!((3.0 * s / (s / 2.0).tanh() - 9.0).abs() < 20.0 / scale);
    }
}

// Numerator and denominator of q_n(a/b), before reduction.
fn retuned_charge(n: u32, a: i128, b: i128) -> (i128, i128) {
    (
        (a.pow(3) - b.pow(3)) * (a.pow(n - 2) + b.pow(n - 2)),
        (a * b).pow(2) * (a.pow(n - 3) - b.pow(n - 3)),
    )
}

#[test]
fn weighted_rank_retuning_holds_one_pair_but_not_the_old_clock() {
    let (a, b) = (6_i128, 5_i128);
    let charge = |n| retuned_charge(n, a, b);
    let (k7, d7) = charge(7);
    let (k8, d8) = charge(8);
    for (n, k, d) in [(7, k7, d7), (8, k8, d8)] {
        assert!((0..=2 * d).contains(&k));
        let (law, _) = divide(&weighted_rank_blend(n, k, d), 1);
        assert_eq!([scaled(&law, a, b), scaled(&law, b, a)], [0, 0]);
        let (other, _) = divide(&weighted_rank_blend(15 - n, k, d), 1);
        assert_ne!(scaled(&other, a, b), 0); // an unchanged charge does not hold the pair
    }
    let (k6, d6) = charge(6);
    assert!(k6 > 2 * d6);

    for n in 6..=12 {
        let d = n as i128 - 3;
        let (law, _) = divide(&weighted_rank_blend(n, 6, d), 1);
        let (once, at_one) = divide(&law, 1);
        let (twice, after_one) = divide(&once, 1);
        assert_eq!((at_one, after_one), (0, 0));
        assert_ne!(twice.iter().sum::<i128>(), 0); // exactly double
    }
    let (lowest, _) = divide(&weighted_rank_blend(5, 2, 1), 1);
    assert!(lowest.iter().sum::<i128>() > 0); // even full charge cannot reach unity
}

#[test]
fn weighted_rank_quiet_sum_requires_a_prepared_pair() {
    use crate::exact::{Q, int};
    let u = Q::new(6, 5);
    let r = Q::new(5, 6);
    let pow = |j| (0..j).fold(int(1), |x, _| x * r);
    let mut sums = [int(0); 6];
    for (n, grow, fall, sign) in [(7, 1, 2, 1), (8, 3, -1, 1), (9, 4, 1, -1)] {
        let (k, d) = retuned_charge(n as u32, 6, 5);
        let gram = weighted_rank_gram_rows(n, k, d);
        let mut depths = vec![0];
        let mut state = vec![int(grow + fall)];
        for length in [1, 2, n - 4] {
            for j in 1..=length {
                // Zero boundary one site past this arm. The two lap modes
                // have the same even profile but different odd factors.
                let image = (int(1) - pow(length + 1 - j)) / (int(1) - pow(length + 1));
                state.push(image * (int(grow) * pow(j.div_ceil(2)) + int(fall) * pow(j / 2)));
                depths.push(j);
            }
        }
        let lap = |v: &mut [Q]| {
            for color in [1, 0] {
                for (i, row) in gram
                    .iter()
                    .enumerate()
                    .filter(|(i, _)| depths[*i] % 2 == color)
                {
                    let incident = row
                        .iter()
                        .zip(&*v)
                        .filter(|(e, _)| **e < 0)
                        .fold(int(0), |s, (edge, x)| s + int(-edge) * *x);
                    v[i] = incident / int(if i == 0 { d } else { 1 }) - v[i];
                }
            }
        };
        if n == 9 {
            // Off-plane error three edges from the hub: invisible on reads
            // zero and one, detectable on read two under the same local lap.
            let mut bad = state.clone();
            bad[6] = bad[6] + int(1);
            let mut clean = state.clone();
            for _ in 0..2 {
                assert_eq!(bad[0], clean[0]);
                lap(&mut bad);
                lap(&mut clean);
            }
            assert_ne!(bad[0], clean[0]);
        }
        let mut pair = [int(grow + fall), int(grow) * u + int(fall) * r];
        for sum in &mut sums {
            assert_eq!(state[0], pair[0]);
            assert_ne!(state[0], int(0));
            *sum = *sum + int(sign) * state[0];
            lap(&mut state);
            pair = [pair[1], (u + r) * pair[1] - pair[0]];
        }
    }
    assert_eq!(sums, [int(0); 6]);
}

#[test]
fn weighted_rank_two_center_reads_carry_a_unity_shear() {
    fn fixture(n: usize) -> (Vec<(usize, usize)>, Vec<Poly>) {
        let arms = [1, 2, n - 4]
            .into_iter()
            .flat_map(|length| (1..=length).map(move |depth| (length, depth)));
        let sites = [(0, 0)].into_iter().chain(arms).collect();
        (sites, weighted_rank_gram_rows(n, 6, (n - 3) as i128))
    }

    let lift = |sites: &[(usize, usize)], [first, second]: [i128; 2]| -> Poly {
        let other = (3 * first - second) / 2;
        // At adjacency eigenvalue 2, each arm profile decreases linearly
        // from the unit hub towards a zero one site past the tip.
        sites
            .iter()
            .map(|&(length, depth)| {
                let amplitude = if depth % 2 == 0 { first } else { other };
                amplitude * (length + 1 - depth) as i128 / (length + 1) as i128
            })
            .collect()
    };
    let lap = |sites: &[(usize, usize)], gram: &[Poly], state: &mut [i128]| {
        for color in [1, 0] {
            for (i, &(_, depth)) in sites.iter().enumerate() {
                if depth % 2 != color {
                    continue;
                }
                let mut incident: i128 = -gram[i]
                    .iter()
                    .zip(&*state)
                    .enumerate()
                    .filter(|(j, _)| *j != i)
                    .map(|(_, (edge, value))| edge * value)
                    .sum::<i128>();
                if i == 0 {
                    let d = (sites.len() - 3) as i128;
                    assert_eq!(incident % d, 0);
                    incident /= d;
                }
                state[i] = incident - state[i];
            }
        }
    };
    let advance = |sites: &[(usize, usize)], gram: &[Poly], state: &[i128]| {
        let mut next = state.to_vec();
        lap(sites, gram, &mut next);
        next
    };

    let (low, low_gram) = fixture(7);
    let (high, high_gram) = fixture(8);
    let start = lift(&low, [60, 300]);
    let low_updated = advance(&low, &low_gram, &start);
    let upper = lift(&high, [start[0], low_updated[0]]);
    let after_one = advance(&high, &high_gram, &upper);
    let after_two = advance(&high, &high_gram, &after_one);
    assert_eq!([after_one[0], after_two[0]], [300, 540]);
    assert_eq!(after_one, lift(&high, [300, 540]));
    assert_eq!(lift(&low, [after_one[0], after_two[0]]), low_updated);

    let fixed = lift(&low, [60, 60]);
    assert_eq!(fixed[0], start[0]);
    assert_eq!(advance(&low, &low_gram, &fixed), fixed);
    assert_eq!(low_updated[0], 300);
}

const PLASTIC_RHO: f64 = morph::ring::Plastic::RHO;

fn two_color_lap(rows: &[Poly], depths: &[usize], state: &mut [f64]) {
    for color in [1, 0] {
        for (i, depth) in depths.iter().enumerate() {
            if depth % 2 == color {
                let incident: f64 = rows[i]
                    .iter()
                    .zip(&*state)
                    .filter(|&(edge, _)| *edge == -1)
                    .map(|(_, amplitude)| amplitude)
                    .sum();
                state[i] = incident - state[i];
            }
        }
    }
}

#[test]
fn plastic_bound_finite_line_converges_after_zero_extension() {
    let z = PLASTIC_RHO.sqrt().recip();
    let short_arms = |mu: f64| [mu.recip(), mu / (mu * mu - 1.0), 1.0 / (mu * mu - 1.0)];
    let lift = |a, j: usize, t| if j.is_multiple_of(2) { a } else { t * a };
    for c in [7, 12, 19, 26, 33] {
        let mu = weighted_rank_top(c + 1, 1.0);
        let lambda = (2.0 * (mu / 2.0).acosh()).exp();
        let t = lambda.sqrt().recip();
        let depths: Vec<_> = [0, 1, 1, 2].into_iter().chain(1..=c).collect();
        let tip_image = t.powi(2 * (c + 1) as i32);
        let finite: Vec<_> = [1.0]
            .into_iter()
            .chain(short_arms(mu))
            .chain(
                (1..=c as i32)
                    .map(|j| (t.powi(j) - t.powi(2 * (c + 1) as i32 - j)) / (1.0 - tip_image)),
            )
            .zip(&depths)
            .map(|(a, &j)| lift(a, j, t))
            .collect();

        let mut evolved = finite.clone();
        two_color_lap(&star([1, 2, c]), &depths, &mut evolved);
        for (&a, &b) in finite.iter().zip(&evolved) {
            assert!((b - lambda * a).abs() < 1e-13, "cut {c}");
        }
        let infinite_tail = |j| lift(z.powi(j as i32), j, z);
        let infinite_inside = [1.0]
            .into_iter()
            .chain(
                short_arms(z + z.recip())
                    .into_iter()
                    .zip([1, 1, 2])
                    .map(|(a, j)| lift(a, j, z)),
            )
            .chain((1..=c).map(infinite_tail));
        let mut inside_error2 = 0.0;
        for (i, (a, b)) in finite.iter().zip(infinite_inside).enumerate() {
            let error = (a - b).abs();
            if i <= 6 {
                assert!(error <= 4.0 * z.powi(2 * c as i32), "cut {c}, site {i}");
            }
            inside_error2 += error * error;
        }
        // Two parity subsequences, each with squared-amplitude ratio z^4.
        let missing2 =
            (infinite_tail(c + 1).powi(2) + infinite_tail(c + 2).powi(2)) / (1.0 - z.powi(4));
        let scaled_error = (inside_error2 + missing2).sqrt() / z.powi(c as i32);
        assert!(
            (1.0..4.0).contains(&scaled_error),
            "cut {c}: {scaled_error}"
        );
    }
}

#[test]
fn plastic_bound_contour_and_center_pulse_have_different_readouts() {
    const PROBE: usize = 6;
    const PROBE_SITE: usize = 3 + PROBE;
    let check = |tail_length| {
        let rows = star([1, 2, tail_length]);
        let depths: Vec<_> = [0, 1, 1, 2].into_iter().chain(1..=tail_length).collect();
        let lap = |state: &mut [f64]| two_color_lap(&rows, &depths, state);

        let mut pulse = vec![0.0; rows.len()];
        pulse[0] = 1.0;
        let arrivals = std::array::from_fn::<_, 5, _>(|k| {
            if k != 0 {
                lap(&mut pulse);
            }
            for (&depth, &a) in depths.iter().zip(&pulse) {
                if depth > 2 * k {
                    assert_eq!(a, 0.0);
                }
            }
            pulse[PROBE_SITE]
        });
        if tail_length > PROBE {
            let rho = PLASTIC_RHO;
            let t = rho.sqrt().recip();
            let mu = t + t.recip();
            let profile = [1.0, mu.recip(), mu / (mu * mu - 1.0), 1.0 / (mu * mu - 1.0)]
                .into_iter()
                .chain((1..=tail_length).map(|j| t.powi(j as i32)));
            for (scale, expanding) in [(rho, true), (rho.recip(), false)] {
                let mut mode: Vec<_> = profile
                    .clone()
                    .zip(&depths)
                    .map(|(a, depth)| {
                        if depth % 2 == 0 {
                            a
                        } else {
                            a * mu / (1.0 + scale)
                        }
                    })
                    .collect();
                let (from, to) = if expanding {
                    (PROBE_SITE, PROBE_SITE + 2)
                } else {
                    (PROBE_SITE + 2, PROBE_SITE)
                };
                for &arrival in &arrivals[1..=2] {
                    let before = [mode[from], mode[from + 1]];
                    lap(&mut mode);
                    for (observed, expected) in mode[to..to + 2].iter().zip(before) {
                        assert!((observed - expected).abs() < 1e-13);
                    }
                    assert!(mode[PROBE_SITE] > 0.0);
                    assert_eq!(arrival, 0.0);
                }
            }
        }
        arrivals
    };
    let short = check(PROBE);
    let long = check(14);
    assert_eq!(&short[..4], &[0.0, 0.0, 0.0, 1.0]);
    assert_eq!(&long[..4], &short[..4]);
    assert_eq!(long[4] - short[4], 1.0);
}
pub(super) fn star_color_lap(
    state: &mut [f64],
    depths: &[usize],
    adjacent: impl Fn(usize, &[f64]) -> f64,
) {
    for color in [0, 1] {
        for (i, depth) in depths.iter().enumerate() {
            if depth % 2 == color {
                state[i] = adjacent(i, state) - state[i];
            }
        }
    }
}

// Shifting the adjacency suppresses the equally large negative Perron mode.
pub(super) fn star_perron(sites: usize, adjacent: impl Fn(usize, &[f64]) -> f64) -> f64 {
    let mut state = vec![1.0; sites];
    let mut next = vec![0.0; sites];
    let mut norm = 0.0;
    for _ in 0..1024 {
        for (i, out) in next.iter_mut().enumerate() {
            *out = 2.0 * state[i] + adjacent(i, &state);
        }
        norm = next.iter().map(|v| v * v).sum::<f64>().sqrt();
        for v in &mut next {
            *v /= norm;
        }
        std::mem::swap(&mut state, &mut next);
    }
    norm - 2.0
}

#[test]
fn two_native_rungs_recover_the_laws_and_predict_a_third() {
    let native = |rank| characteristic(&coxeter_element(&star([1, 2, rank - 4])));
    for n in [8, 10] {
        let [a, b, mut actual] = [n, n + 1, n + 2].map(native);
        let mut difference = b.clone();
        for (d, c) in difference.iter_mut().zip(&a) {
            *d -= c;
        }
        assert!(difference[..n - 2].iter().all(|&c| c == 0));
        assert_eq!(difference[n - 2..], FORWARD);
        let terminal = std::iter::once(0).chain(a).zip(&b).map(|(x, y)| x - y);
        assert!(
            terminal
                .zip(DUAL.into_iter().chain(std::iter::repeat(0)))
                .all(|(r, expected)| r == expected)
        );

        let mut predicted = b;
        predicted.push(0);
        for (c, d) in predicted[1..].iter_mut().zip(difference) {
            *c += d;
        }
        assert_eq!(actual, predicted);
        actual[1] += 1;
        actual[0] -= 1;
        assert_eq!(actual.iter().sum::<i128>(), predicted.iter().sum::<i128>());
        assert_ne!(actual, predicted);
    }
}

#[test]
fn rank_twelve_maximizes_stretch_per_reflection() {
    // The sole expanding root lies between the two sign witnesses.
    // Compare that interval against (105/103)^n without taking an nth root.
    for (n, (a, b), (c, d)) in [
        (10, (7, 6), (6, 5)),
        (11, (11, 9), (37, 30)),
        (12, (63, 50), (19, 15)),
        (13, (32, 25), (41, 32)),
        (14, (9, 7), (13, 10)),
    ] {
        let law = coxeter(n as usize);
        assert!(scaled(&law, a, b) < 0 && scaled(&law, c, d) > 0);
        let (numerator, denominator) = (105_i128.pow(n), 103_i128.pow(n));
        if n == 12 {
            assert!(numerator * b < denominator * a);
        } else {
            assert!(denominator * c < numerator * d);
        }
    }
    // From n=15 on even the fixed ceiling ρ is below the separator's nth power.
    assert!(scaled(&FORWARD, 4, 3) > 0);
    assert!(4 * 103_i128.pow(15) < 3 * 105_i128.pow(15));
}

#[test]
fn three_native_rungs_dephase_on_the_inverse_gap_clock() {
    use morph::experimental::star::StarLadder;

    let ladder = StarLadder::new(1, 2).unwrap();
    let rho = ladder.limit();
    let signed = |[a, b, c]: [f64; 3]| a - 2.0 * b + c;
    let taus: [f64; 2] = [0.5, 3.0];
    let limiting =
        taus.map(|tau| signed([(-tau).exp(), (-tau / rho).exp(), (-tau / rho / rho).exp()]));
    assert!(limiting[0] < -0.01 && limiting[1] > 0.02);

    let mut previous = [f64::INFINITY; 3];
    for rank in [26, 38, 50] {
        let gap = [0, 1, 2].map(|j| (rho - ladder.stretch(rank + j - 4).unwrap()) / rho);
        assert!(gap[0] > gap[1] && gap[1] > gap[2] && gap[2] > 0.0);
        let read = |ticks: f64| signed(gap.map(|h| (ticks * (-h).ln_1p()).exp()));
        let scaled = taus.map(|tau| read((tau / gap[0]).floor()));
        let errors = [
            read(7.0).abs(),
            (scaled[0] - limiting[0]).abs(),
            (scaled[1] - limiting[1]).abs(),
        ];
        assert!(
            errors
                .iter()
                .zip(previous)
                .all(|(&error, prior)| error < prior)
        );
        previous = errors;
    }
    assert!(previous.into_iter().all(|error| error < 5e-5));
}
