use super::{cube, get, hankel, pole};
use morph::experimental::joining::{short_next, short_prev};
use morph::ring::Plastic;

/// Roots of x³ − x − 1 modulo `p`.
fn roots(p: i64) -> Vec<i64> {
    (0..p).filter(|r| (r * r * r - r - 1) % p == 0).collect()
}

/// Ideals of norm `n` in Z[ρ]. Three roots mod p give three primes of norm p,
/// one root gives norms p and p², none leaves p inert of norm p³, and
/// 23 = P²Q with both of norm 23.
fn ideals(mut n: i64) -> usize {
    let (mut count, mut p) = (1, 2);
    while n > 1 {
        if p * p > n {
            p = n;
        }
        let mut e = 0;
        while n % p == 0 {
            n /= p;
            e += 1;
        }
        if e > 0 {
            count *= match (p, roots(p).len()) {
                (23, _) => e + 1,
                (_, 3) => (e + 1) * (e + 2) / 2,
                (_, 1) => e / 2 + 1,
                _ => usize::from(e % 3 == 0),
            };
        }
        p += 1;
    }
    count
}

/// The smallest of ±Tᵏs for |k| ≤ 30, by squared length and then entries.
fn representative(s: [i64; 3]) -> [i64; 3] {
    let (mut ahead, mut behind) = (s, s);
    let orbit = (0..30).flat_map(|_| {
        ahead = short_next(ahead).expect("forward orbit fits i64");
        behind = short_prev(behind).expect("backward orbit fits i64");
        [ahead, behind]
    });
    std::iter::once(s)
        .chain(orbit)
        .flat_map(|t| [t, t.map(|v| -v)])
        .min_by_key(|u| (u.iter().map(|v| v * v).sum::<i64>(), *u))
        .unwrap()
}

/// The roots r mod primes p ≤ 60 with y ≡ 0 at ρ = r. A tick multiplies y by
/// ρ, and r is a unit mod p, so ticks and sign keep this set.
fn vanishing(Plastic([a, b, c]): Plastic) -> Vec<(i64, i64)> {
    (2..=60)
        .filter(|&p| (2..p).all(|d| p % d != 0))
        .flat_map(|p| roots(p).into_iter().map(move |r| (p, r)))
        .filter(|&(p, r)| {
            let r = i128::from(r);
            (a + b * r + c * r * r) % i128::from(p) == 0
        })
        .collect()
}

/// Exponent of the prime `p` in `n ≠ 0`.
fn valuation(mut n: i128, p: i128) -> usize {
    let mut e = 0;
    while n % p == 0 {
        n /= p;
        e += 1;
    }
    e
}

/// Coefficients of q·∏(1 − qⁿ)(1 − q²³ⁿ) below `len`, from Euler's pentagonal
/// series ∏(1 − qⁿ) = Σ (−1)ʲ q^(j(3j−1)/2) over all integers j.
fn eta_23(len: usize) -> Vec<i64> {
    let mut euler = vec![0_i64; len];
    let reach = len.isqrt() as i64 + 1;
    for j in -reach..=reach {
        let exponent = (j * (3 * j - 1) / 2) as usize;
        if exponent < len {
            euler[exponent] += 1 - 2 * (j & 1);
        }
    }
    let mut eta = vec![0; len];
    for (i, &a) in euler.iter().enumerate().filter(|(_, a)| **a != 0) {
        for (j, &b) in euler.iter().enumerate() {
            let n = 1 + i + 23 * j;
            if n >= len {
                break;
            }
            eta[n] += a * b;
        }
    }
    eta
}

/// Integer states of volume ±n under ticks and sign match the ideals of Z[ρ] of
/// norm n: F = −N(y), class number one and units ±ρᵏ.
pub(super) fn volume_classes() {
    use std::collections::{BTreeMap, BTreeSet};
    let plastic = get("plastic");
    let mut classes: BTreeMap<i64, BTreeSet<[i64; 3]>> = BTreeMap::new();
    for s in cube(6) {
        let volume = hankel(plastic, &s);
        if volume == 0 {
            continue;
        }
        for p in [2, 3, 13] {
            let least = s
                .iter()
                .filter(|&&v| v != 0)
                .map(|&v| valuation(v.into(), p));
            assert_eq!(valuation(volume, p), 3 * least.min().unwrap());
        }
        if volume.abs() <= 60 {
            let state = representative([s[0], s[1], s[2]]);
            let n = volume.abs() as i64;
            classes.entry(n).or_default().insert(state);
        }
    }
    for n in 1..=60 {
        let found = classes.get(&n).map_or(0, BTreeSet::len);
        assert_eq!(found, ideals(n));
        if let Some(states) = classes.get(&n) {
            let marks: BTreeSet<_> = states.iter().map(|s| vanishing(pole(s))).collect();
            assert_eq!(marks.len(), states.len());
        }
    }
    assert_eq!(classes[&1], BTreeSet::from([representative([1, 0, 0])]));
    assert!([2, 3, 13].iter().all(|n| !classes.contains_key(n)));
    assert_eq!(vanishing(pole(&[3, 0, 2])), [(23, 10)]);
    assert_eq!(vanishing(pole(&[2, 2, 1])), [(23, 3)]);
    let three = classes.iter().find(|(_, states)| states.len() >= 3);
    assert_eq!(three.map(|(&n, _)| n), Some(59));
    assert_eq!(hankel(plastic, &[2, 0, 0]), -8);
    assert!([2, 3, 13, 29, 31].into_iter().all(|p| roots(p).is_empty()));
    // 23 = P²Q: the slope 3r² − 1 vanishes mod 23 at the double root 10 only.
    assert_eq!(roots(23), [3, 10]);
    let slope = |r: i64| (3 * r * r - 1) % 23;
    assert!(slope(10) == 0 && slope(3) != 0);
    let split = (2..59).filter(|&p| (2..p).all(|d| p % d != 0) && roots(p).len() == 3);
    assert_eq!((split.count(), roots(59)), (0, vec![4, 13, 42]));

    // Classes with 0 < |F| ≤ X: about 2π ln(ρ) X / √23.
    let density = 2.0 * std::f64::consts::PI * Plastic::RHO.ln() / 23f64.sqrt();
    // The cube already matched the ideal count at each volume through 60.
    let mut labels = classes.len();
    let mut total = classes.values().map(BTreeSet::len).sum::<usize>();
    assert_eq!((labels, total), (19, 24));
    for n in 61..=10_000 {
        let count = ideals(n);
        labels += usize::from(count != 0);
        total += count;
    }
    assert_eq!((labels, total), (2312, 3675));
    assert!((total as f64 / (density * 10_000.0) - 1.0).abs() < 0.01);
    // Classes of volume n number Σ_{d | n} a_d; Σ a_n / n = L(1) is the same density.
    let eta = eta_23(10_001);
    let mut divisor_sums = vec![0_i64; eta.len()];
    for (d, &a) in eta.iter().enumerate().skip(1) {
        for n in (d..eta.len()).step_by(d) {
            divisor_sums[n] += a;
        }
    }
    for (n, &sum) in divisor_sums.iter().enumerate().skip(1) {
        assert_eq!(sum, ideals(n as i64) as i64, "volume {n}");
    }
    let damped: f64 = eta
        .iter()
        .enumerate()
        .skip(1)
        .map(|(n, &a)| a as f64 / n as f64 * (-(n as f64) / 400.0).exp())
        .sum();
    assert!((damped - density).abs() < 1e-12);
    // Independent enclosure of L(1), not a comparison to the floating root.
    // Each floor loses <1 unit; with 15/16 discount their sum costs <16.
    const SCALE: i128 = 10_i128.pow(18);
    let mut h = 0_i128;
    for n in (1..=512).rev() {
        let a = i128::from(eta[n]);
        let n = n as i128;
        h = (15 * (n * h + SCALE * a)).div_euclid(16 * n);
    }
    // In 10⁻¹⁸ units: signed cutoff error <67,000; positive bias <140,000.
    for end in [h - 67_000, h + 16 + 67_000 + 140_000] {
        assert_eq!((end + 500_000) / 1_000_000, 368_409_320_716);
    }
    let counts: Vec<String> = classes
        .iter()
        .map(|(n, states)| format!("{n}:{}", states.len()))
        .collect();
    println!(
        "volume classes: states of volume +-n up to ticks and sign match ideals of norm n for n <= 60 \
         ({}); Perrin and (2,2,1) are the two volume-23 classes, at roots 10 and 3 mod 23; \
         {labels} occupied labels, {total} classes up to volume 10000 against {:.0} = 2 pi ln(rho) X / sqrt(23); \
         divisor sums of q*prod(1-q^n)(1-q^23n) give every count, and its damped series gives L(1) = {damped:.12}",
        counts.join(" "),
        density * 10_000.0
    );
}

/// Ticks until the plastic state `s` first returns modulo `m`.
fn period(s: [i64; 3], m: i64) -> usize {
    let start = s.map(|v| v.rem_euclid(m));
    let (mut state, mut ticks) = (start, 0);
    loop {
        state = [state[1], state[2], (state[0] + state[1]) % m];
        ticks += 1;
        if state == start {
            return ticks;
        }
    }
}

/// The period of (1, 0, 0) modulo m is the order of the step; modulo a prime it
/// divides p − 1, p² − 1 or p² + p + 1 for three, one or no roots of x³ − x − 1.
pub(super) fn modular_periods() {
    let order = |m: i64| period([1, 0, 0], m);
    let primes: Vec<i64> = (2..120).filter(|&p| (2..p).all(|d| p % d != 0)).collect();
    for &p in &primes {
        let n = order(p);
        let bound = match (p, roots(p).len()) {
            (23, _) => 22 * 23,
            (_, 3) => p - 1,
            (_, 1) => p * p - 1,
            _ => p * p + p + 1,
        };
        assert_eq!(bound as usize % n, 0, "prime {p}");
        for s in cube(1) {
            if s.iter().any(|&v| v != 0) {
                assert_eq!(n % period([s[0], s[1], s[2]], p), 0);
            }
        }
        if p < 50 {
            for b in [2, 3] {
                assert_eq!(order(p.pow(b)), n * p.pow(b - 1) as usize);
            }
        }
    }
    let first: Vec<usize> = primes[..6].iter().map(|&p| order(p)).collect();
    assert_eq!(first, [7, 13, 24, 48, 120, 183]);
    assert_eq!((order(19), order(43), order(59)), (180, 231, 58));
    assert_eq!((order(23), period([3, 0, 2], 23)), (506, 22));
    let decimal: Vec<usize> = [(2, 5), (4, 25), (8, 125)]
        .into_iter()
        .map(|(two, five)| {
            let parts = (order(two), order(five));
            let lcm = (1..).find(|k| k % parts.0 == 0 && k % parts.1 == 0);
            let both = order(two * five);
            assert_eq!(lcm, Some(both));
            both
        })
        .collect();
    assert_eq!(decimal, [168, 840, 4200]);

    // Finite horns: modulo p ≠ 23 every nonzero level of F has the same size and
    // splits into whole orbits of the period's length.
    let plastic = get("plastic");
    let single = [2, 3, 5, 7, 11, 13].map(|p| (p, 1));
    for (p, count) in single.into_iter().chain([(19, 2), (59, 58)]) {
        let level = match roots(p).len() {
            0 => p * p + p + 1,
            1 => p * p - 1,
            _ => (p - 1) * (p - 1),
        };
        let mut sizes = vec![0; p as usize];
        for code in 0..p * p * p {
            let s = [code / (p * p), code / p % p, code % p];
            let volume = hankel(plastic, &s).rem_euclid(p.into()) as usize;
            sizes[volume] += 1;
            if volume != 0 {
                assert_eq!(period(s, p), order(p));
            }
        }
        assert!(sizes[1..].iter().all(|&n| n == level), "prime {p}");
        assert_eq!(level as usize, count * order(p));
    }

    // The longest wrap up to a byte: 246 = 2·3·41, three primes without roots.
    let (longest, wrap) = (2..=256).map(|m| (order(m), m)).max().unwrap();
    assert_eq!(
        (longest, wrap, order(251), order(256)),
        (156_793, 246, 63_000, 896)
    );
    assert!([2, 3, 41].into_iter().all(|p| roots(p).is_empty()));
    assert_eq!(longest, 7 * 13 * 1723);
    // Cubing is a bijection on the 80 units modulo 246, so g³ still fixes a gain.
    let units = (1..246_i64).filter(|u| u % 2 != 0 && u % 3 != 0 && u % 41 != 0);
    let cubes: std::collections::BTreeSet<i64> = units.map(|u| u.pow(3) % 246).collect();
    assert_eq!(cubes.len(), 80);
    println!(
        "modular periods: (1,0,0) repeats after 7, 13, 24, 48, 120, 183 ticks modulo 2, 3, 5, 7, 11, 13, \
         506 modulo 23 (Perrin 22), 58 modulo 59; 168, 840 and 4200 with one, two and three decimal digits; \
         the longest wrap up to 256 is {wrap} with {longest} ticks, against 63000 at 251 and 896 at 256"
    );
}
