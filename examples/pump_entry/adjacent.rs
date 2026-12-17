//! Separate the *observed scalar* parts of two held rungs, not their ambient states.
use super::{DUAL, Poly, coxeter, mul, upper::quotient};
use crate::companion::extend;
use morph::experimental::rank::{Abstain, AfterMiss, Reader, Verdict, next_word_wide};
use morph::experimental::star::plastic::{filter_next, residual};

// E_n is invertible even over Z[x]/R. At a root of R, x⁻¹=x²+x;
// each iteration multiplies the three-word remainder by x⁻¹.
fn lower_filter(n: usize, lower: &[i128], upper: &[i128]) -> Poly {
    let mut h = [1, -1, 0];
    for _ in 3..n {
        let [a, b, c] = h;
        h = [b, a + c, a];
    }
    let mut numerator = mul(&h, lower);
    numerator[0] -= 1;
    let divided = quotient(&numerator, &DUAL).expect("E_n inverse modulo R");
    mul(&divided, upper)
}

fn dot(a: &[i128], b: &[i128]) -> i128 {
    a.iter().zip(b).map(|(a, b)| a * b).sum()
}

// Fit exactly n+m samples; use the product law only to *predict* later ones.
fn split(lower: &[i128], upper: &[i128], observed: &[i128]) -> (Poly, Poly) {
    let (n, m) = (lower.len() - 1, upper.len() - 1);
    assert_eq!(observed.len(), n + m);
    let filter = lower_filter(n, lower, upper);
    let predicted = extend(observed.to_vec(), &mul(lower, upper), filter.len() + m - 1);
    let low: Poly = predicted
        .windows(filter.len())
        .take(m)
        .map(|w| dot(&filter, w))
        .collect();
    let high = observed[..m]
        .iter()
        .zip(&low)
        .map(|(sum, x)| sum - x)
        .collect();
    (low[..n].to_vec(), high)
}

#[test]
fn adjacent_rungs_reconstruct_signed_seeds_and_forecast_one_unseen_word() {
    for n in [8, 9] {
        let (a, b) = (coxeter(n), coxeter(n + 1));
        let horizon = 2 * n + 1;
        // An impulse on every separate coordinate proves the inverse on a basis.
        for i in 0..horizon {
            let lo: Poly = (0..n).map(|k| i128::from(i == k)).collect();
            let hi: Poly = (n..horizon).map(|k| i128::from(i == k)).collect();
            let x = extend(lo.clone(), &a, horizon);
            let y = extend(hi.clone(), &b, horizon);
            let s: Poly = x.iter().zip(y).map(|(x, y)| x + y).collect();
            assert_eq!(split(&a, &b, &s), (lo, hi));
        }
        // Evolve each rung by its sparse (X−1)E_n tick after setting its
        // residual to zero. The product-law forecast never sees the last sum.
        let evolve = |mut words: Vec<i64>| {
            words.push(law_forecast(&words));
            let width = words.len();
            while words.len() <= horizon {
                words.push(filter_next(&words[words.len() - width..]).unwrap());
            }
            words.into_iter().map(i128::from).collect::<Poly>()
        };
        let x = evolve((0..n).map(|i| i as i64 - 2).collect()); // linear shear when n=9
        let y = evolve((0..=n).map(|i| 3 - 2 * i as i64).collect());
        let mut s: Poly = x.iter().zip(&y).map(|(x, y)| x + y).collect();
        let (lo, hi) = split(&a, &b, &s[..horizon]);
        assert_eq!(lo, x[..n]);
        assert_eq!(hi, y[..=n]);
        let parent = mul(&a, &b);
        assert_eq!(next_word_wide(&parent, &s[..horizon]), Some(s[horizon]));
        s[horizon] += 1; // a post-fit kick, not a stationary mixture
        assert_eq!(dot(&parent, &s), 1);
    }
}

#[test]
fn a_shared_period_can_hide_both_level_and_slope() {
    // Each column is what the sum meter sees from one source coordinate.
    let window = |n: usize, m: usize| {
        let mut rows = vec![vec![0; n + m]; n + m];
        for (offset, order) in [(0, n), (n, m)] {
            let law = coxeter(order);
            for i in 0..order {
                let mut seed = vec![0; order];
                seed[i] = 1;
                for (row, word) in rows.iter_mut().zip(extend(seed, &law, n + m)) {
                    row[offset + i] = word;
                }
            }
        }
        rows
    };
    for n in (3..9).chain([13]) {
        let mut rows = window(n, n + 7);
        assert_eq!(morph::determinant_in_place(&mut rows).unwrap().abs(), 1);
    }

    // Nine is odd, so the second seed starts with the opposite sign.
    let opposite: Poly = (0..22).map(|t| 1 - 2 * (t % 2)).collect();
    assert!(window(9, 13).iter().all(|row| dot(row, &opposite) == 0));

    for gap in [7, 11, 23] {
        let m = 9 + gap;
        let p = gap as i128;
        let mut rows = window(9, m);
        let switch = 9 + m - 2;
        for (a, b) in [(1, 0), (-(switch as i128), 1)] {
            let seed: Poly = (0..9)
                .map(|t| a + b * t)
                .chain((0..m as i128).map(|t| -a - b * t))
                .collect();
            assert!(rows.iter().all(|row| dot(row, &seed) % p == 0));
            // The ramp stays hidden if the two solo reads are a period apart.
            if b == 1 {
                let low = extend(seed[..9].to_vec(), &coxeter(9), switch + gap + 1);
                assert_eq!(low[switch] % p, 0);
                assert_eq!(low[switch + gap] % p, 0);
                assert_eq!(low[switch + 1] % p, 1);
            }
        }
        // Switch to the lower source without stopping or rewinding either tick.
        for row in &mut rows[switch..] {
            row[9..].fill(0);
        }
        assert_ne!(morph::determinant_in_place(&mut rows).unwrap() % p, 0);
    }
}

#[test]
fn rank_nine_hides_plastic_until_the_missing_phases_are_read() {
    // Each column is a native impulse response, before any change of clock.
    let nine = coxeter(9);
    let mut rows = [[0_i128; 12]; 22 * 8 + 1];
    for (offset, law) in [(0, &super::FORWARD[..]), (3, &nine[..])] {
        for i in 0..law.len() - 1 {
            let mut seed = vec![0; law.len() - 1];
            seed[i] = 1;
            let tape = extend(seed, law, rows.len());
            for (row, word) in rows.iter_mut().zip(tape) {
                row[offset + i] = (word + 11).rem_euclid(23) - 11;
            }
        }
    }
    let mut native: [_; 12] = std::array::from_fn(|t| rows[t]);
    assert_eq!(morph::determinant_in_place(&mut native).unwrap().abs(), 1);

    let turns = mul(&[1; 3], &[1; 5]);
    for (stride, drift, extra) in [
        (11, &[1, 0, -2, 0, 1][..], &[1, 12][..]),
        (22, &[1, -2, 1][..], &[1, 2, 3, 23][..]),
    ] {
        // Closure on every seed implies the same relation after any shift.
        let law = mul(&turns, drift);
        for (i, _) in rows[0].iter().enumerate() {
            let terms = law.iter().enumerate().map(|(n, c)| c * rows[n * stride][i]);
            assert_eq!(terms.sum::<i128>() % 23, 0);
        }
        let order = law.len() - 1;
        let mut repaired = [[0; 12]; 12];
        for (n, row) in repaired[..order].iter_mut().enumerate() {
            *row = rows[n * stride];
        }
        for (row, &t) in repaired[order..].iter_mut().zip(extra) {
            *row = rows[t];
        }
        assert_ne!(morph::determinant_in_place(&mut repaired).unwrap() % 23, 0);
    }
}

#[test]
fn stride_23_loses_only_the_repeated_factors() {
    use super::{FORWARD, divide_mod, gcd_mod};

    // At rank nine the two slopes cancel on the first late tap.
    let mut plastic = vec![0, 10, 200 % 23]; // t·10^t
    let mut drift: Poly = (0..9).collect();
    let nine = coxeter(9);
    for (tape, source) in [(&mut plastic, &FORWARD[..]), (&mut drift, &nine[..])] {
        while tape.len() <= 243 {
            tape.push(next_word_wide(source, tape).unwrap().rem_euclid(23));
        }
    }
    let sum = |t: usize| (plastic[t] + drift[t]) % 23;
    assert!((0..=230).step_by(23).all(|t| sum(t) == 0));
    let (u, v) = (sum(231), sum(232) * 12 % 23); // 12 = 1/2
    assert_eq!(u, 0);
    assert_eq!((u + 14 * (u - v)).rem_euclid(23), sum(1)); // 14 = 11/9
    assert_eq!(sum(1), 11);
    // One late row can answer just tick 1 iff it spans that row on the
    // two invisible slopes. Earlier rows here are all nonzero.
    for t in 231..=243 {
        let area = plastic[t] * drift[1] - drift[t] * plastic[1];
        assert_eq!(area % 23 == 0, t == 243);
    }
    assert_eq!(sum(243), 243 * sum(1) % 23);

    for (n, lost) in [(9, 2), (13, 1), (20, 1), (32, 2), (139, 5)] {
        let rung = coxeter(n);
        let law = mul(&FORWARD, &rung);
        let derivative: Poly = (1..law.len()).map(|i| i as i128 * law[i]).collect();
        let d = gcd_mod(&law, &derivative, 23);
        assert_eq!(d.len() - 1, lost, "rank {n}");
        if n == 139 {
            let factors = mul(&mul(&[-10, 1], &[1, 2, 1]), &[1, -8, 1]);
            assert!(divide_mod(&d, &factors, 23).1.is_empty());
        }

        // Consecutive shifts of a final-slot impulse give a seed basis:
        // the initial windows form a matrix with ones on the anti-diagonal.
        let width = n + 3;
        let kept = width - lost;
        let last = 23 * kept;
        let mut rows = vec![vec![0; width]; width + 1];
        for (offset, source) in [(0, &FORWARD[..]), (3, &rung[..])] {
            let order = source.len() - 1;
            let mut tape = Vec::with_capacity(order + last + lost);
            tape.resize(order, 0);
            tape[order - 1] = 1;
            for _ in 0..last + lost {
                tape.push(next_word_wide(source, &tape).unwrap().rem_euclid(23));
            }
            let ticks = (0..=last).step_by(23).chain(last + 1..=last + lost);
            for (row, t) in rows.iter_mut().zip(ticks) {
                row[offset..offset + order].copy_from_slice(&tape[t..t + order]);
            }
        }

        // In reading order, just the first surplus stride row is redundant.
        let mut pivots = vec![None::<Poly>; width];
        for (i, mut row) in rows.into_iter().enumerate() {
            let mut independent = false;
            for (j, pivot) in pivots.iter_mut().enumerate() {
                let a = row[j];
                if a == 0 {
                    continue;
                }
                let Some(p) = pivot else {
                    *pivot = Some(row);
                    independent = true;
                    break;
                };
                for k in j..width {
                    row[k] = (p[j] * row[k] - a * p[k]) % 23;
                }
            }
            assert_eq!(independent, i != kept, "rank {n}, reading {i}");
        }
    }
}

#[test]
fn adjacent_rung_hidden_by_the_observation_has_no_identifiable_order() {
    let (a, b) = (coxeter(9), coxeter(10));
    let x = extend(vec![7; 9], &a, 20);
    let y = extend((0..10).map(|k| i128::from(k == 9)).collect(), &b, 20);
    let s: Poly = x.iter().zip(&y).map(|(x, y)| x + y).collect();
    let difference = |t: &[i128]| t.windows(2).map(|w| w[1] - w[0]).collect::<Poly>();
    let seen = difference(&s);
    let dy = difference(&y);
    assert_eq!(seen, dy); // seven units of stationary rank-nine signal disappeared
    assert_eq!(split(&a, &b, &seen), (vec![0; 9], dy[..10].to_vec()));
}

#[test]
fn adjacent_rank_gcd_and_three_residuals() {
    for n in 3..=60 {
        let a = coxeter(n);
        let b = coxeter(n + 1);
        let mut shifted = vec![0];
        shifted.extend(&a);
        for (c, r) in shifted.iter_mut().zip(DUAL) {
            *c -= r;
        }
        assert_eq!(shifted, b);
        // The lower filter is a multiple of B; 1 minus it is a multiple of A.
        let mut complement = lower_filter(n, &a, &b);
        complement[0] -= 1;
        assert!(quotient(&complement, &a).is_some(), "gcd certificate {n}");
        let mut seed = vec![0; n];
        seed[n - 1] = 1;
        let tape = extend(seed, &a, 2 * n + 1);
        for k in n.saturating_sub(1).max(3)..=n + 1 {
            let law = coxeter(k);
            assert_eq!(tape.windows(law.len()).all(|w| dot(&law, w) == 0), k == n);
            assert_eq!(dot(&law, &vec![0; k + 1]), 0); // silence fits all three
        }
    }
}

// Fit n unrestricted real lag coefficients to 2n noisy readings, with
// partial pivoting. The (2n+1)st is a forecast, not used in the fit.
fn free_forecast(seed: &[f64], n: usize) -> f64 {
    let mut rows: Vec<_> = seed.windows(n + 1).map(<[_]>::to_vec).collect();
    for k in 0..n {
        let p = (k..n)
            .max_by(|&i, &j| rows[i][k].abs().total_cmp(&rows[j][k].abs()))
            .unwrap();
        rows.swap(k, p);
        let (above, below) = rows.split_at_mut(k);
        let (pivot, rest) = below.split_first_mut().unwrap();
        let scale = pivot[k];
        assert!(scale.abs() > 1e-10); // nonsingular fixture, not a general rank estimator
        for x in &mut pivot[k..] {
            *x /= scale;
        }
        for row in above.iter_mut().chain(rest) {
            let c = row[k];
            for (y, x) in row[k..].iter_mut().zip(&pivot[k..]) {
                *y -= c * x;
            }
        }
    }
    rows.iter().zip(&seed[n..]).map(|(r, x)| r[n] * x).sum()
}

#[test]
fn adjacent_noisy_catalogue_test_and_free_forecast() {
    let eps = 1e-6;
    for (n, expected, error) in [(10, 18, 9.54e-6), (14, 26, 1.14e-6), (18, 34, 1.70e-6)] {
        let mut impulse = vec![0; n];
        impulse[n - 1] = 1;
        let tape: Vec<_> = extend(impulse, &coxeter(n), 2 * n + 1)
            .into_iter()
            .enumerate()
            .map(|(i, x)| x as f64 + eps * (((37 * i + 11) % 101) as f64 - 50.) / 50.)
            .collect();
        let laws = [coxeter(n - 1), coxeter(n), coxeter(n + 1)];
        let unique = (n + 2..=tape.len()).find(|&len| {
            laws.each_ref().map(|law| {
                let bound = eps * law.iter().map(|c| c.abs() as f64).sum::<f64>() + 1e-13;
                tape[..len].windows(law.len()).all(|w| {
                    w.iter()
                        .zip(law)
                        .map(|(x, c)| x * *c as f64)
                        .sum::<f64>()
                        .abs()
                        <= bound
                })
            }) == [false, true, false]
        });
        assert_eq!(unique, Some(expected));
        let miss = (free_forecast(&tape[..2 * n], n) - tape[2 * n]).abs();
        assert!((miss - error).abs() < 1e-9);
    }
}

/// What one law did at one forecast origin.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Fate {
    FewReads,
    FailedTraining,
    FailedUnused,
    Survived,
}

/// What the trial did before the unused word arrived.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Stance {
    FewReads,
    Both,
    Neither,
    Use(usize),
}

struct Origin {
    stance: Stance,
    forecast: Option<i64>,
    fates: [Fate; 2],
}

fn one_norm(k: usize) -> i128 {
    coxeter(k).iter().map(|c| c.abs()).sum()
}

// The word after the k newest that zeroes E_k: the full law, not its sparse tick.
fn law_forecast(newest: &[i64]) -> i64 {
    let mut w = newest.to_vec();
    w.push(0);
    i64::try_from(-residual(&w).unwrap()).unwrap()
}

// Fix E_n and E_(n+1) first. Origin t trains on the 2n+1 words before t (fewer at
// the start), a rule blind to segment starts. A law is admitted when every complete
// window's residual is within `error` per read times its one-norm; word t is then
// tested with that law's own stencil and never used to form the forecast. The
// stance and forecast are the library reader's verdict; the fates score each law
// separately.
fn neighbour_trial(tape: &[i64], n: usize, error: u64) -> Vec<Origin> {
    let laws = [n, n + 1];
    let coefficients = laws
        .iter()
        .map(|&k| {
            coxeter(k)
                .iter()
                .map(|&c| i64::try_from(c).unwrap())
                .collect()
        })
        .collect();
    let mut reader = Reader::new(coefficients, 2 * n + 1, error, AfterMiss::Slide).unwrap();
    let verdicts = std::iter::once(Verdict::Abstain(Abstain::TooFew))
        .chain(tape.iter().map(|&word| reader.push(word)));
    let bound = laws.map(|k| i128::from(error) * one_norm(k));
    let fits = |w: &[i64], i: usize| residual(w).unwrap().abs() <= bound[i];
    verdicts
        .zip(0..tape.len())
        .map(|(verdict, t)| {
            let seen = &tape[t.saturating_sub(2 * n + 1)..t];
            let (stance, forecast) = match verdict {
                Verdict::Forecast { law, value } => (Stance::Use(laws[law]), Some(value)),
                Verdict::Abstain(Abstain::TooFew) => (Stance::FewReads, None),
                Verdict::Abstain(Abstain::Several) => (Stance::Both, None),
                Verdict::Abstain(Abstain::Neither) => (Stance::Neither, None),
                other => panic!("t={t}: {other:?}; 2n+1 words certify no order past n+1"),
            };
            let fates = [0, 1].map(|i| {
                if seen.len() <= laws[i] {
                    Fate::FewReads
                } else if !seen.windows(laws[i] + 1).all(|w| fits(w, i)) {
                    Fate::FailedTraining
                } else {
                    let unused = [&seen[seen.len() - laws[i]..], &tape[t..=t]].concat();
                    if fits(&unused, i) {
                        Fate::Survived
                    } else {
                        Fate::FailedUnused
                    }
                }
            });
            Origin {
                stance,
                forecast,
                fates,
            }
        })
        .collect()
}

// The law that alone survived its own unused word, if exactly one did.
fn confirmed(o: &Origin, n: usize) -> Option<usize> {
    let failed = |f| matches!(f, Fate::FailedTraining | Fate::FailedUnused);
    match o.fates {
        [Fate::Survived, f] if failed(f) => Some(n),
        [f, Fate::Survived] if failed(f) => Some(n + 1),
        _ => None,
    }
}

fn runs<T: PartialEq>(labels: impl IntoIterator<Item = T>) -> Vec<(T, usize, usize)> {
    let mut out: Vec<(T, usize, usize)> = Vec::new();
    for (t, label) in labels.into_iter().enumerate() {
        match out.last_mut() {
            Some((last, _, end)) if *last == label => *end = t,
            _ => out.push((label, t, t)),
        }
    }
    out
}

// Forecasts made, and the reads they missed, over every origin of the tape.
fn misses(tape: &[i64], forecasts: &[Option<i64>]) -> (usize, Vec<usize>) {
    let missed = (0..tape.len()).filter(|&t| forecasts[t].is_some_and(|f| f != tape[t]));
    (forecasts.iter().flatten().count(), missed.collect())
}

// A fixed-rung control: forecast with E_k wherever k words exist, admitted or not.
fn always(tape: &[i64], k: usize) -> Vec<Option<i64>> {
    (0..tape.len())
        .map(|t| (t >= k).then(|| law_forecast(&tape[t - k..t])))
        .collect()
}

// Three independently seeded segments of `len` words: lower, upper, lower.
// No state is padded or carried across a boundary.
fn three_segments(n: usize, len: usize) -> Vec<i64> {
    let lower: Poly = (0..n).map(|k| ((5 * k + 2) % 7) as i128 - 3).collect();
    let upper: Poly = (0..=n).map(|k| ((3 * k + 1) % 5) as i128 - 2).collect();
    let again: Poly = (0..n).map(|k| 2 - (k % 4) as i128).collect();
    let (a, b) = (coxeter(n), coxeter(n + 1));
    [
        extend(lower, &a, len),
        extend(upper, &b, len),
        extend(again, &a, len),
    ]
    .concat()
    .into_iter()
    .map(|x| i64::try_from(x).unwrap())
    .collect()
}

#[test]
fn neighbour_trial_brackets_each_segment_with_unused_words() {
    // A full window inside one nonzero segment admits exactly that segment's law.
    for n in 3..=12 {
        let tape = three_segments(n, 60);
        for (t, o) in neighbour_trial(&tape, n, 0)
            .iter()
            .enumerate()
            .skip(2 * n + 1)
        {
            let start = t - (2 * n + 1);
            if start / 60 == (t - 1) / 60 {
                let truth = if start / 60 == 1 { n + 1 } else { n };
                assert_eq!(o.stance, Stance::Use(truth), "n={n} t={t}");
            }
        }
    }
    let n = 9;
    let tape = three_segments(n, 60);
    let trial = neighbour_trial(&tape, n, 0);
    use Stance::*;
    assert_eq!(
        runs(trial.iter().map(|o| o.stance)),
        [
            (FewReads, 0, 10),
            (Use(9), 11, 60),
            (Neither, 61, 78),
            (Use(10), 79, 120),
            (Neither, 121, 138),
            (Use(9), 139, 179),
        ]
    );
    let confirmed: Vec<_> = runs(trial.iter().map(|o| confirmed(o, n)))
        .into_iter()
        .filter_map(|(k, first, last)| Some((k?, first, last)))
        .collect();
    assert_eq!(confirmed, [(9, 11, 59), (10, 79, 119), (9, 139, 179)]);
    // The old law passed training, then failed on the word it did not see.
    assert_eq!(trial[60].fates, [Fate::FailedUnused, Fate::FailedTraining]);
    assert_eq!(trial[120].fates, [Fate::FailedTraining, Fate::FailedUnused]);
    let forecasts: Vec<_> = trial.iter().map(|o| o.forecast).collect();
    assert_eq!(misses(&tape, &forecasts), (133, vec![60, 120]));
    let used: Vec<_> = trial
        .iter()
        .filter_map(|o| o.forecast.and(Some(o.stance)))
        .collect();
    assert_eq!(used.windows(2).filter(|w| w[0] != w[1]).count(), 2);
    let control = |k| {
        let (made, missed) = misses(&tape, &always(&tape, k));
        (made, missed.len())
    };
    assert_eq!([control(9), control(10)], [(171, 64), (170, 108)]);
}

#[test]
fn neighbour_trial_edges_follow_the_full_law_not_its_sparse_tick() {
    use Stance::*;
    let n = 9;
    // The same silence first leaves the upper law untested, then admits both.
    let mut quiet = vec![0; 40];
    quiet.extend([1, 0, 0, 0]);
    let trial = neighbour_trial(&quiet, n, 0);
    assert_eq!(
        runs(trial.iter().map(|o| o.stance)),
        [(FewReads, 0, 10), (Both, 11, 40), (Neither, 41, 43)]
    );
    assert_eq!(trial[10].fates, [Fate::Survived, Fate::FewReads]);
    assert_eq!(trial[11].fates, [Fate::Survived; 2]);
    assert_eq!(trial[40].fates, [Fate::FailedUnused; 2]);
    // Rank nine's sparse tick continues j(j−1)/2 exactly, but its residual is 30.
    let triangle: Vec<i64> = (0..40).map(|j| j * (j - 1) / 2).collect();
    for t in 10..40 {
        assert_eq!(residual(&triangle[t - 10..t]), Some(30));
        assert_eq!(filter_next(&triangle[t - 10..t]), Some(triangle[t]));
    }
    assert_eq!(
        runs(neighbour_trial(&triangle, n, 0).iter().map(|o| o.stance)),
        [(FewReads, 0, 10), (Neither, 11, 39)]
    );
}

#[test]
fn neighbour_trial_cannot_detect_a_restart_with_the_same_readings() {
    // Alternate laws every ten words. Each upper segment emits its ten unit
    // seeds, then ends before its first distinct forecast (2) can be observed.
    let tape = [1; 40];
    assert_eq!(law_forecast(&tape[10..20]), 2);
    let trial = neighbour_trial(&tape, 9, 0);
    assert!(trial[11..].iter().all(|o| {
        o.stance == Stance::Use(9) && o.forecast == Some(1) && o.fates[0] == Fate::Survived
    }));
}

#[test]
fn neighbour_trial_tolerance_rejects_but_cannot_certify_a_step_down() {
    let n = 9;
    let error = |t: usize| ((37 * t + 11) % 3) as i64 - 1;
    let noisy: Vec<i64> = (three_segments(n, 60).into_iter().enumerate())
        .map(|(t, x)| x + error(t))
        .collect();
    // One count of read error moves a generating law's residual by at most its one-norm.
    assert_eq!([one_norm(9), one_norm(10)], [8, 9]);
    for (segment, k) in [n, n + 1, n].into_iter().enumerate() {
        for w in noisy[60 * segment..60 * (segment + 1)].windows(k + 1) {
            assert!(residual(w).unwrap().abs() <= one_norm(k));
        }
    }
    // Read error alone passes both laws, so a tolerance cannot certify silence.
    let noise: Vec<i64> = (0..180).map(error).collect();
    assert!(
        neighbour_trial(&noise, n, 1)[19..]
            .iter()
            .all(|o| o.stance == Stance::Both)
    );
    // The small third segment is a lower history; its upper residual hides in the tolerance.
    assert!(
        neighbour_trial(&noisy, n, 1)[139..]
            .iter()
            .all(|o| o.stance == Stance::Both)
    );
}
