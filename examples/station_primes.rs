//! Integer cubic stations over finite fields. A trace failure proves composite;
//! a pass is not a primality certificate. `cargo run --release --example station_primes -- 271441`
use std::error::Error;

#[cfg(test)]
#[path = "station_primes/plastic.rs"]
mod plastic;

const LIMIT: usize = 300_000;
const ROOT_LIMIT: usize = 2_000;
const CHARGES: [i64; 5] = [-2, -1, 0, 1, 2];

fn sieve(limit: usize) -> Vec<bool> {
    let mut prime = vec![true; limit];
    prime[..2].fill(false);
    for p in 2..=limit.isqrt() {
        if prime[p] {
            for n in (p * p..limit).step_by(p) {
                prime[n] = false;
            }
        }
    }
    prime
}

// tr(A^n) mod n, A the companion matrix of X^3-qX-1. Store coefficients
// of I,A,A², squaring modulo A³=I+qA. For n<LIMIT all products fit i64.
fn trace(q: i64, n: i64) -> i64 {
    if q == 0 {
        return if n % 3 == 0 { 3 % n } else { 0 };
    }
    let (mut a, mut b, mut c) = (0_i64, 1_i64, 0_i64); // leading bit: A
    for bit in (0..n.ilog2()).rev() {
        let cube = 2 * b * c;
        let fourth = c * c;
        (a, b, c) = (
            (a * a + cube) % n,
            (2 * a * b + q * cube + fourth).rem_euclid(n),
            (2 * a * c + b * b + q * fourth).rem_euclid(n),
        );
        if n & (1_i64 << bit) != 0 {
            (a, b, c) = (c, (a + q * c).rem_euclid(n), b);
        }
    }
    (3 * a + 2 * q * c).rem_euclid(n)
}

// Check representation by a*x²+x*y+c*y² of discriminant D < 0.
// 4*a*p = (2*a*x+y)² + |D| y². Simultaneous negation allows y >= 0.
fn representation(a: i64, d: i64, p: i64) -> Option<(i64, i64)> {
    let total = 4 * a * p;
    for y in 0..=(total / -d).isqrt() {
        let sq = total + d * y * y;
        let r = sq.isqrt();
        if r * r == sq {
            for numerator in [r - y, -r - y] {
                if numerator % (2 * a) == 0 {
                    return Some((numerator / (2 * a), y));
                }
            }
        }
    }
    None
}

fn factor(q: i64) -> &'static str {
    match q {
        0 => "(X-1)(X^2+X+1)",
        2 => "(X+1)(X^2-X-1)",
        _ => "irreducible over Q",
    }
}

// Coefficients of q·∏(1-qⁿ)(1-q²³ⁿ) below ROOT_LIMIT, from Euler's pentagonal
// series ∏(1-qⁿ) = Σ (-1)^j q^(j(3j-1)/2) over all integers j.
fn eta_23() -> Vec<i64> {
    let mut euler = vec![0_i64; ROOT_LIMIT];
    for j in -40_i64..=40 {
        let exponent = (j * (3 * j - 1) / 2) as usize;
        if exponent < ROOT_LIMIT {
            euler[exponent] += 1 - 2 * (j & 1);
        }
    }
    let mut eta = vec![0; ROOT_LIMIT];
    for (i, &a) in euler.iter().enumerate().filter(|(_, a)| **a != 0) {
        for (j, &b) in euler.iter().enumerate() {
            let n = 1 + i + 23 * j;
            if n >= ROOT_LIMIT {
                break;
            }
            eta[n] += a * b;
        }
    }
    eta
}

fn roots(q: i64, prime: &[bool]) {
    let d = i64::try_from(morph::cubic::discriminant([-1, -q, 0]).unwrap()).unwrap();
    let mut freq = [0; 4];
    let mut compared = 0;
    let mut ramified = None;
    let eta = (q == 1).then(eta_23);
    for (i, &is_prime) in prime[..ROOT_LIMIT].iter().enumerate() {
        if !is_prime {
            continue;
        }
        let p = i as i64;
        let observed = (0..p).filter(|&x| (x * x * x - q * x - 1) % p == 0).count();
        if let Some(eta) = &eta {
            assert_eq!(observed as i64, 1 + eta[i], "eta product p={p}");
        }
        if d % p == 0 {
            ramified = Some((p, observed));
            continue;
        }
        freq[observed] += 1;
        if d < 0 {
            let principal = representation(1, d, p).is_some();
            let other = match d {
                -23 | -31 => representation(2, d, p).is_some(),
                -59 => representation(3, d, p).is_some(),
                _ => false,
            };
            assert!(!(principal && other));
            let expected = if principal {
                3
            } else if other {
                0
            } else {
                1
            };
            assert_eq!(observed, expected, "q={q} p={p}");
            compared += 1;
        }
    }
    let density = if q == 0 || q == 2 {
        "0, 1/2, 0, 1/2"
    } else {
        "1/3, 1/2, 0, 1/6"
    };
    println!(
        "q={q:+} D={d}: {}; counts for 0..3 roots {freq:?}, limiting fractions [{density}]; excluded (prime,roots) {:?}; forms agreed {compared}",
        factor(q),
        ramified.unwrap()
    );
    if let Some(eta) = eta {
        assert_eq!(
            eta[..17],
            [0, 1, -1, -1, 0, 0, 1, 0, 1, 0, 0, 0, 0, -1, 0, 0, -1]
        );
        assert!(eta[17..23].iter().all(|&a| a == 0) && eta[23..26] == [1, -1, 1]);
        let primes = prime[..ROOT_LIMIT].iter().filter(|&&p| p).count();
        println!(
            "q=+1: roots = 1 + coefficient of q^p in q*prod(1-q^n)(1-q^23n) at all {primes} primes, 23 included"
        );
    }
}

#[test]
fn colliding_roots_follow_the_first_nonzero_discriminant_digit() {
    // Start at −33 so the three witnesses occur among the 125 charge classes.
    for q in (-33_i64..-33 + 625).step_by(5) {
        let mut unit = morph::cubic::discriminant([-1, -q, 0]).unwrap();
        let mut e = 0;
        while unit % 5 == 0 {
            unit /= 5;
            e += 1;
        }
        for n in 1..=4 {
            let modulus = 5_i64.pow(n);
            let pair = if n <= e {
                5_i64.pow(n / 2)
            } else if e.is_multiple_of(2) && matches!(unit.rem_euclid(5), 1 | 4) {
                2 * 5_i64.pow(e / 2)
            } else {
                0
            };
            let count = (0..modulus)
                .filter(|&x| (x * x * x - q * x - 1) % modulus == 0)
                .count();
            assert_eq!(count as i64, 1 + pair, "q={q} mod {modulus}");
        }
    }
}

fn trace_controls() {
    for q in CHARGES {
        for n in 2..=200 {
            let (mut a, mut b, mut c) = (3, 0, 2 * q);
            for _ in 2..n {
                (a, b, c) = (b, c, (a + q * b).rem_euclid(n));
            }
            assert_eq!(trace(q, n), c.rem_euclid(n));
        }
    }
    // q=-1: verify the whole orbit modulo 11, not just sampled multiples.
    let initial = (3_i64, 0_i64, 9_i64);
    let mut state = initial;
    let mut zeros = Vec::new();
    for i in 0..60 {
        if state.0 == 0 {
            zeros.push(i);
        }
        state = (state.1, state.2, (state.0 - state.1).rem_euclid(11));
        assert!(i == 59 || state != initial);
    }
    assert_eq!(state, initial);
    assert_eq!(zeros, [1, 11, 20, 24, 40]);
    println!("q=-1 trace mod 11: least period 60; zero indices {zeros:?}");
}

fn main() -> Result<(), Box<dyn Error>> {
    let mut args = std::env::args().skip(1);
    let arg = args.next();
    if args.next().is_some() {
        return Err("expected one n or --all".into());
    }
    let list = arg.as_deref() == Some("--all");
    let prime = sieve(LIMIT);
    trace_controls();
    if let Some(text) = arg.as_deref().filter(|_| !list) {
        let n: usize = text.parse()?;
        if !(2..LIMIT).contains(&n) {
            return Err("expected 2 <= n < 300000".into());
        }
        println!(
            "n={n}, sieve prime={}, traces in charge order -2..2: {:?}",
            prime[n],
            CHARGES.map(|q| trace(q, n as i64))
        );
        let root = n.isqrt();
        if root * root == n {
            println!("square: {n} = {root}^2");
        }
    }
    println!("unramified root census: primes < {ROOT_LIMIT}");
    for q in CHARGES {
        roots(q, &prime);
    }
    let mut passes: [Vec<usize>; 5] = std::array::from_fn(|_| Vec::new());
    let mut counts = [0; 5];
    let mut joint = Vec::new();
    for (n, &is_prime) in prime.iter().enumerate().skip(2) {
        let mut all = true;
        for (i, q) in CHARGES.into_iter().enumerate() {
            let pass = trace(q, n as i64) == 0;
            if is_prime {
                assert!(pass, "false negative q={q} p={n}");
            } else if pass {
                counts[i] += 1;
                if list || (q != 0 && counts[i] <= 12) {
                    passes[i].push(n);
                }
            }
            all &= pass;
        }
        if !is_prime && all {
            joint.push(n);
        }
    }
    for ((q, values), count) in CHARGES.into_iter().zip(passes).zip(counts) {
        if q != 0 || list {
            let shown = if values.len() == count {
                "all"
            } else {
                "first 12; use --all to expand"
            };
            println!("q={q:+}: {count} passing composites < {LIMIT} ({shown}): {values:?}");
        } else {
            println!("q=+0: all {count} composites < {LIMIT} not divisible by 3 (--all to expand)");
        }
    }
    println!("all five passing composites < {LIMIT}: {joint:?}");
    Ok(())
}
