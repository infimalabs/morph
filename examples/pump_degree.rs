//! Read a degree-dependent rest, not a power of an existing cubic reading.
use morph::experimental::pump::{self, Entry, Hold};
use std::cmp::Ordering;

// Local to the measured dial. No second library consumer for general degrees.
fn entry(n: i32, x: f64, q: f64) -> Option<Entry> {
    if !(2..=9).contains(&n) || x <= 0.0 || !x.is_finite() || !q.is_finite() {
        return None;
    }
    let margin = f64::from(n) * x.powi(n - 1) - q;
    margin
        .is_finite()
        .then(|| match margin.partial_cmp(&0.0).unwrap() {
            Ordering::Less => Entry::Thrown,
            Ordering::Equal => Entry::Pole,
            Ordering::Greater => Entry::Safe,
        })
}

fn tick(n: i32, x: f64, q: f64) -> f64 {
    (f64::from(n - 1) * x.powi(n) + 1.0) / (f64::from(n) * x.powi(n - 1) - q)
}

fn rest(n: i32, q: f64) -> Option<f64> {
    if !(2..=9).contains(&n) || !(-3.0..=3.0).contains(&q) {
        return None;
    }
    // Four is strictly above every positive rest on this grid.
    let mut x = 4.0;
    for _ in 0..64 {
        let y = tick(n, x, q);
        if (y - x).abs() <= 2.0 * f64::EPSILON * x {
            return Some(y);
        }
        x = y;
    }
    None
}

fn bracket(n: i32, q: f64) -> f64 {
    let (mut lo, mut hi) = (0.0_f64, 4.0_f64);
    loop {
        let mid = lo.midpoint(hi);
        if mid == lo || mid == hi {
            return mid;
        }
        if mid.powi(n) - q * mid < 1.0 {
            lo = mid;
        } else {
            hi = mid;
        }
    }
}

// Multiply the named integer factors (ascending coefficients); do not identify
// a named algebraic root from the proximity of two floating-point readings.
fn product(n: i32, q: i32, a: &[i32], b: &[i32]) {
    let mut actual = [0; 10];
    for (i, u) in a.iter().enumerate() {
        for (j, v) in b.iter().enumerate() {
            actual[i + j] += u * v;
        }
    }
    let mut want = [0; 10];
    want[0] = -1;
    want[1] = -q;
    want[n as usize] = 1;
    assert_eq!(actual, want);
}

fn factors(n: i32, q: i32) -> &'static str {
    if q == 0 {
        product(n, q, &[-1, 1], &([1; 9][..n as usize]));
        return "roots of unity: (x-1)(1+...+x^(n-1))";
    }
    match (n, q) {
        (2, _) => "metallic chart: (q+sqrt(q*q+4))/2; q=1 golden, q=2 silver",
        (3, 2) => {
            product(n, q, &[1, 1], &[-1, -1, 1]);
            "(x+1)(x²-x-1): golden"
        }
        (5, -1) => {
            product(n, q, &[1, -1, 1], &[-1, 0, 1, 1]);
            "(x²-x+1)(x³+x²-1): sixth-turn pair and reciprocal plastic"
        }
        (5, 2) => {
            product(n, q, &[1, 1], &[-1, -1, 1, -1, 1]);
            "(x+1)(x⁴-x³+x²-x-1): quartic group S_4, radicals suffice"
        }
        (7, 2) => {
            product(n, q, &[1, 1], &[-1, -1, 1, -1, 1, -1, 1]);
            "(x+1)(x⁶-x⁵+x⁴-x³+x²-x-1): sextic group S_6, no radical formula"
        }
        (9, 2) => {
            product(n, q, &[1, 1], &OCTIC.map(|c| c as i32));
            "(x+1)(x⁸-x⁷+x⁶-x⁵+x⁴-x³+x²-x-1): octic group S_8, no radical formula"
        }
        (_, 1) => "group S_n over Q",
        (3, 3) => "cyclic cubic at +3; its special swap does not transfer",
        (3 | 4, _) => "group S_n by the three-prime certificate; radicals suffice",
        _ => "group S_n by the three-prime certificate; no radical formula",
    }
}

// What x⁵ − 2x − 1, x⁷ − 2x − 1 and x⁹ − 2x − 1 leave after the factor x + 1
// (ascending). For odd n, xⁿ − 2x − 1 = (x + 1)((xⁿ + 1)/(x + 1) − 2).
const QUARTIC: [i64; 5] = [-1, -1, 1, -1, 1];
const SEXTIC: [i64; 7] = [-1, -1, 1, -1, 1, -1, 1];
const OCTIC: [i64; 9] = [-1, -1, 1, -1, 1, -1, 1, -1, 1];

// Polynomials over the prime field 𝔽_p: ascending coefficients, no trailing zeros.
fn trim(mut a: Vec<u64>) -> Vec<u64> {
    while a.last() == Some(&0) {
        a.pop();
    }
    a
}

fn power(mut base: u64, mut e: u64, p: u64) -> u64 {
    let mut out = 1;
    while e > 0 {
        if e & 1 == 1 {
            out = out * base % p;
        }
        base = base * base % p;
        e >>= 1;
    }
    out
}

// Quotient and remainder of `a` by a nonzero `m`.
fn divide(a: &[u64], m: &[u64], p: u64) -> (Vec<u64>, Vec<u64>) {
    let mut rest = a.to_vec();
    let mut quotient = vec![0; (a.len() + 1).saturating_sub(m.len()).max(1)];
    let inverse = power(m[m.len() - 1], p - 2, p);
    while rest.len() >= m.len() {
        let shift = rest.len() - m.len();
        let c = rest[rest.len() - 1] * inverse % p;
        quotient[shift] = c;
        for (i, &x) in m.iter().enumerate() {
            rest[shift + i] = (rest[shift + i] + p - c * x % p) % p;
        }
        rest = trim(rest);
    }
    (trim(quotient), rest)
}

// Only the degree and the divisibility of the result are used, so it is not made monic.
fn gcd(a: &[u64], b: &[u64], p: u64) -> Vec<u64> {
    let (mut a, mut b) = (a.to_vec(), b.to_vec());
    while !b.is_empty() {
        let rest = divide(&a, &b, p).1;
        (a, b) = (b, rest);
    }
    a
}

fn times(a: &[u64], b: &[u64], m: &[u64], p: u64) -> Vec<u64> {
    let mut out = vec![0; a.len() + b.len()];
    for (i, &x) in a.iter().enumerate() {
        for (j, &y) in b.iter().enumerate() {
            out[i + j] = (out[i + j] + x * y) % p;
        }
    }
    divide(&trim(out), m, p).1
}

// h^p modulo g.
fn frobenius(h: &[u64], g: &[u64], p: u64) -> Vec<u64> {
    let (mut base, mut out, mut e) = (h.to_vec(), vec![1], p);
    while e > 0 {
        if e & 1 == 1 {
            out = times(&out, &base, g, p);
        }
        base = times(&base, &base, g, p);
        e >>= 1;
    }
    out
}

// Degrees of the irreducible factors of the monic integer polynomial `f` modulo
// the prime `p`, ascending, by distinct-degree factorization: the product of the
// irreducible factors of degree d is gcd(g, x^(p^d) − x) once smaller degrees are
// removed. `None` when `f` is not squarefree modulo `p`, where Dedekind's theorem
// (the degrees are the cycle type of a Galois element) does not apply.
fn pattern(f: &[i64], p: u64) -> Option<Vec<usize>> {
    let modulus = i64::try_from(p).unwrap();
    let mut g = trim(f.iter().map(|&c| c.rem_euclid(modulus) as u64).collect());
    let slope = trim(
        g.iter()
            .enumerate()
            .skip(1)
            .map(|(i, &c)| i as u64 % p * c % p)
            .collect(),
    );
    if gcd(&g, &slope, p).len() > 1 {
        return None;
    }
    let (mut degrees, mut h, mut d) = (Vec::new(), vec![0, 1], 0);
    while g.len() > 1 {
        d += 1;
        if g.len() - 1 < 2 * d {
            degrees.push(g.len() - 1);
            break;
        }
        h = frobenius(&h, &g, p);
        let mut shifted = h.clone();
        shifted.resize(shifted.len().max(2), 0);
        shifted[1] = (shifted[1] + p - 1) % p;
        let common = gcd(&g, &trim(shifted), p);
        let k = common.len() - 1;
        degrees.resize(degrees.len() + k / d, d);
        if k > 0 {
            g = divide(&g, &common, p).0;
            h = divide(&h, &g, p).1;
        }
    }
    Some(degrees)
}

// The first primes below 10,000 at which `f` of degree n ≥ 3 factors as one
// n-cycle, as a fixed point and an (n − 1)-cycle, and with one 2-cycle among odd
// cycles. The first makes the group transitive, the second 2-transitive and so
// primitive. The third's odd power is a transposition, and a primitive group with
// a transposition is the whole symmetric group (Jordan).
fn symmetric(f: &[i64]) -> Option<[u64; 3]> {
    let n = f.len() - 1;
    let hits = |s: &[usize]| {
        [
            s == [n],
            s == [1, n - 1],
            s.iter().filter(|&&d| d % 2 == 0).eq([&2]),
        ]
    };
    let mut found = [None; 3];
    for p in (2..10_000_u64).filter(|&p| (2..p).take_while(|d| d * d <= p).all(|d| p % d != 0)) {
        let Some(shape) = pattern(f, p) else { continue };
        for (slot, hit) in found.iter_mut().zip(hits(&shape)) {
            if slot.is_none() && hit {
                *slot = Some(p);
            }
        }
        if let [Some(a), Some(b), Some(c)] = found {
            return Some([a, b, c]);
        }
    }
    None
}

// Certify S_n for every station of degree 3–9 and nonzero charge −3…3, and for the
// three residual factors; return the stations without a certificate.
fn groups() -> Vec<(usize, i64)> {
    let mut missing = Vec::new();
    for n in 3..=9 {
        for q in [-3, -2, -1, 1, 2, 3] {
            let mut f = vec![0; n + 1];
            (f[0], f[1], f[n]) = (-1, -q, 1);
            match symmetric(&f) {
                Some([a, b, c]) => println!(
                    "n={n} q={q:+}: S_{n}; irreducible mod {a}, (n-1)-cycle mod {b}, one 2-cycle among odd cycles mod {c}"
                ),
                None => missing.push((n, q)),
            }
        }
    }
    for (name, f) in [
        ("x⁴-x³+x²-x-1", &QUARTIC[..]),
        ("x⁶-x⁵+x⁴-x³+x²-x-1", &SEXTIC),
        ("x⁸-x⁷+x⁶-x⁵+x⁴-x³+x²-x-1", &OCTIC),
    ] {
        let [a, b, c] = symmetric(f).unwrap();
        println!(
            "{name}: S_{}; irreducible mod {a}, (n-1)-cycle mod {b}, one 2-cycle among odd cycles mod {c}",
            f.len() - 1
        );
    }
    missing
}

// Exact quotient by a monic factor, ascending coefficients.
fn quotient(f: &[i64], d: &[i64]) -> Vec<i64> {
    let mut rest = f.to_vec();
    let mut q = vec![0; f.len() - d.len() + 1];
    for i in (0..q.len()).rev() {
        q[i] = rest[i + d.len() - 1];
        for (j, c) in d.iter().enumerate() {
            rest[i + j] -= q[i] * c;
        }
    }
    assert!(rest.iter().all(|&c| c == 0), "the factor does not divide");
    q
}

// Every root of a monic polynomial (ascending coefficients) as (re, im), by
// simultaneous (Weierstrass) iteration.
fn roots(f: &[i64]) -> Vec<(f64, f64)> {
    let mul = |a: (f64, f64), b: (f64, f64)| (a.0 * b.0 - a.1 * b.1, a.0 * b.1 + a.1 * b.0);
    let eval = |z: (f64, f64)| {
        f.iter().rev().fold((0.0, 0.0), |acc, &c| {
            let m = mul(acc, z);
            (m.0 + c as f64, m.1)
        })
    };
    let mut z: Vec<(f64, f64)> =
        std::iter::successors(Some((1.0, 0.0)), |&w| Some(mul(w, (0.4, 0.9))))
            .take(f.len() - 1)
            .collect();
    for _ in 0..1_000 {
        for i in 0..z.len() {
            let d = (0..z.len()).filter(|&j| j != i).fold((1.0, 0.0), |acc, j| {
                mul(acc, (z[i].0 - z[j].0, z[i].1 - z[j].1))
            });
            let v = eval(z[i]);
            let norm = d.0 * d.0 + d.1 * d.1;
            z[i].0 -= (v.0 * d.0 + v.1 * d.1) / norm;
            z[i].1 -= (v.1 * d.0 - v.0 * d.1) / norm;
        }
    }
    for &w in &z {
        let v = eval(w);
        assert!(v.0.hypot(v.1) < 1e-9, "root iteration did not converge");
    }
    z
}

// The law of the reading: xⁿ − qx − 1 for q > 0, whose root is the rest, and its
// reversal xⁿ + qxⁿ⁻¹ − 1 for q < 0, whose root is the reciprocal of the rest.
// The factors x + 1 (q = 2, odd n) and x² − x + 1 (q = −1, n ≡ 5 mod 6) are
// removed first.
fn reading_law(n: usize, q: i64) -> Vec<i64> {
    let mut f = vec![0; n + 1];
    (f[0], f[1], f[n]) = (-1, -q, 1);
    if q == 2 && n % 2 == 1 {
        f = quotient(&f, &[1, 1]);
    }
    if q == -1 && n % 6 == 5 {
        f = quotient(&f, &[1, -1, 1]);
    }
    if q < 0 {
        f.reverse();
        f.iter_mut().for_each(|c| *c = -*c);
    }
    f
}

// Stations of degree 2–12 and charge ±1…±4 whose reading is a Pisot number: the
// largest root is the reading, and every other root lies inside the circle.
fn pisot() -> Vec<(usize, i64)> {
    let mut found = Vec::new();
    for n in 2..=12 {
        for q in [-4, -3, -2, -1, 1, 2, 3, 4] {
            let z = roots(&reading_law(n, q));
            let size = |w: &(f64, f64)| w.0.hypot(w.1);
            let top = *z.iter().max_by(|a, b| size(a).total_cmp(&size(b))).unwrap();
            // The largest root is real, and the rest it gives holds the charge.
            assert!(top.1.abs() < 1e-9);
            let r = if q > 0 { top.0 } else { 1.0 / top.0 };
            assert!((r.powi(n as i32 - 1) - 1.0 / r - q as f64).abs() < 1e-9);
            if z.iter().filter(|w| size(w) > 1.0 - 1e-9).count() == 1 {
                found.push((n, q));
            }
        }
    }
    found
}

// Degree 2; (3, 1) and (3, 2); charge −1 up to degree 5; every charge ≤ −2.
fn pisot_predicted() -> Vec<(usize, i64)> {
    (2..=12)
        .flat_map(|n| [-4, -3, -2, -1, 1, 2, 3, 4].map(|q| (n, q)))
        .filter(|&(n, q)| {
            n == 2 || (n == 3 && matches!(q, 1 | 2)) || (q == -1 && n <= 5) || q <= -2
        })
        .collect()
}

fn compare() -> f64 {
    let mut worst = 0.0_f64;
    for n in 2..=9 {
        if n % 2 == 1 {
            let d = f64::from(n);
            println!(
                "n={n} negative fold q={:.9}",
                d / (d - 1.0).powf((d - 1.0) / d)
            );
        } else {
            println!("n={n} no negative fold");
        }
        for charge in -3..=3 {
            let q = f64::from(charge);
            let x = rest(n, q).unwrap();
            let read = x.powi(n - 1) - 1.0 / x;
            assert!((q - read).abs() < 1e-13);
            worst = worst.max((x - bracket(n, q)).abs());
            let negatives = if n % 2 == 0 {
                1
            } else if charge <= 0 {
                0
            } else {
                // Compare to the fold without rounding equality at the boundary.
                let d = i64::from(n);
                match (i64::from(charge).pow(n as u32) * (d - 1).pow((n - 1) as u32))
                    .cmp(&d.pow(n as u32))
                {
                    Ordering::Less => 0,
                    Ordering::Equal => 1,
                    Ordering::Greater => 2,
                }
            };
            if n == 3 {
                let Hold::Rested { state, .. } = pump::hold(4.0, q, 64) else {
                    panic!("cubic did not settle")
                };
                assert!((x - state).abs() < 1e-13);
                assert!((pump::station(x).unwrap() - read).abs() < 1e-13);
            }
            for start in [0.25, 0.5, 1.0, 2.0, 4.0] {
                let outcome = entry(n, start, q).unwrap();
                let trial = tick(n, start, q);
                assert_eq!(
                    outcome,
                    if trial.is_infinite() {
                        Entry::Pole
                    } else if trial < 0.0 {
                        Entry::Thrown
                    } else {
                        Entry::Safe
                    }
                );
                if n == 3 {
                    assert_eq!(Some(outcome), pump::entry(start, q));
                    assert_eq!(trial.is_finite().then_some(trial), pump::tick(start, q));
                }
            }
            println!(
                "  q={charge:+} r={x:.12} negative roots={negatives}: {}",
                factors(n, charge)
            );
        }
    }
    worst
}

fn main() {
    let error = compare();
    println!("56 rests; max |Newton - bisection|={error:e}");
    assert!(error < 1e-13);
    let missing = groups();
    println!("no certificate (reducible or cyclic): {missing:?}");
    assert_eq!(missing, [(3, 2), (3, 3), (5, -1), (5, 2), (7, 2), (9, 2)]);
    let found = pisot();
    for n in 2..=12 {
        let charges: Vec<i64> = found.iter().filter(|s| s.0 == n).map(|s| s.1).collect();
        println!("n={n}: Pisot reading at charges {charges:?}");
    }
    assert_eq!(found, pisot_predicted());
}

#[test]
fn pisot_readings_match_the_classification() {
    assert_eq!(pisot(), pisot_predicted());
}

#[test]
fn all_stations_match_bisection() {
    assert!(compare() < 1e-13);
}

#[test]
fn residual_factors_have_full_symmetric_groups() {
    for (f, p, shape) in [
        (&SEXTIC[..], 3, &[6][..]),
        (&SEXTIC, 17, &[1, 5]),
        (&SEXTIC, 257, &[1, 1, 1, 1, 2]),
        (&QUARTIC, 5, &[4]),
        (&QUARTIC, 3, &[1, 3]),
        (&QUARTIC, 29, &[1, 1, 2]),
        (&OCTIC, 5, &[8]),
        (&OCTIC, 13, &[1, 7]),
        // Its fifth power is a transposition.
        (&OCTIC, 11, &[1, 2, 5]),
        // x⁹ − x − 1: its cube is a transposition.
        (&[-1, -1, 0, 0, 0, 0, 0, 0, 0, 1], 29, &[1, 2, 3, 3]),
    ] {
        assert_eq!(pattern(f, p).as_deref(), Some(shape));
    }
    // The reducible and the cyclic stations never fake a certificate.
    assert_eq!(groups(), [(3, 2), (3, 3), (5, -1), (5, 2), (7, 2), (9, 2)]);
}

// Conrad's example 2.4: 191 is the first prime at which x⁷ − x − 1 splits as
// five roots and one quadratic factor.
#[test]
fn septic_first_plain_transposition_is_conrads_191() {
    let septic = [-1, -1, 0, 0, 0, 0, 0, 1];
    let first = (2..1_000_u64)
        .filter(|&p| (2..p).take_while(|d| d * d <= p).all(|d| p % d != 0))
        .find(|&p| pattern(&septic, p).as_deref() == Some(&[1, 1, 1, 1, 1, 2][..]));
    assert_eq!(first, Some(191));
}

#[test]
fn outside_entry_domain() {
    assert_eq!(rest(1, 0.0), None);
    assert_eq!(entry(1, 1.0, 0.0), None);
    for n in 2..=9 {
        assert_eq!(entry(n, 0.0, -1.0), None);
        assert_eq!(entry(n, -1.0, -1.0), None);
        assert_eq!(entry(n, 1.0, f64::from(n)), Some(Entry::Pole));
    }
}
