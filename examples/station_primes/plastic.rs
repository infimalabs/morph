use super::{representation, sieve};

// Coefficients on 1, z, z² with z³ = z+1. For the irreducible primes
// below 2000 this quotient is the field of p³ elements.
type Residue = [i64; 3];
const Z: Residue = [0, 1, 0];

fn mul([a, b, c]: Residue, [d, e, f]: Residue, p: i64) -> Residue {
    let cubic = b * f + c * e;
    let quartic = c * f;
    [
        a * d + cubic,
        a * e + b * d + cubic + quartic,
        a * f + b * e + c * d + quartic,
    ]
    .map(|n| n.rem_euclid(p))
}

fn power(mut base: Residue, mut n: i64, p: i64) -> Residue {
    let mut result = [1, 0, 0];
    while n != 0 {
        if n & 1 != 0 {
            result = mul(result, base, p);
        }
        n >>= 1;
        if n != 0 {
            base = mul(base, base, p);
        }
    }
    result
}

// Scalar affine function evaluated in the cubic quotient.
fn linear([a, b, c]: Residue, slope: i64, intercept: i64, p: i64) -> Residue {
    [slope * a + intercept, slope * b, slope * c].map(|n| n.rem_euclid(p))
}

#[test]
fn form_classes_predict_root_counts_and_orient_both_turns() {
    for (p, prime) in sieve(5000).into_iter().enumerate() {
        if !prime || p == 23 {
            continue;
        }
        let p = p as i64;
        let count = (0..p).filter(|&x| (x * x * x - x - 1) % p == 0).count();
        let principal = representation(1, -23, p).is_some();
        let other = representation(2, -23, p);
        let mut places = (0..p).filter(|&s| (s * s - s + 6) % p == 0);
        // For odd p these are the square roots of -23 via s -> 2s-1;
        // the integral equation also works at 2, where the character is +1.
        let split = match (places.next(), places.next(), places.next()) {
            (Some(s), Some(t), None) => Some([s, t]),
            (None, None, None) => None,
            _ => panic!("unexpected ramification at {p}"),
        };
        assert_eq!(
            (principal, other.is_some(), split.is_some()),
            (count == 3, count == 0, count != 1),
            "p={p}"
        );
        assert!(matches!(count, 0 | 1 | 3));
        let Some((x, y)) = other else { continue };
        if p >= 2000 {
            continue;
        }
        let second = power(Z, p, p);
        let roots = [Z, second, power(second, p, p)];
        for s in split.unwrap() {
            // Away from 2, P₂ * (p,w-s) is principal iff 2x+yw
            // vanishes at s. Calibrate the class of P₂ at p=2 itself.
            let inverse = if p == 2 {
                s == 1
            } else {
                (2 * x + y * s) % p == 0
            };
            for (i, &r) in roots.iter().enumerate() {
                let image = roots[(i + if inverse { 2 } else { 1 }) % 3];
                let den = linear(r, 3, s + 4, p);
                assert_ne!(den, [0; 3]);
                assert_eq!(mul(den, image, p), linear(r, s - 5, -1, p), "p={p}, w={s}");
                match (p, s) {
                    (2, 0) => assert_eq!(image, mul(r, r, p)),
                    (3, 0) => assert_eq!(image, linear(r, 1, -1, p)),
                    (3, 1) => assert_eq!(image, linear(r, 1, 1, p)),
                    _ => (),
                }
            }
        }
    }
}

#[test]
fn padovan_first_returns_include_the_ramified_shear() {
    // Compare coefficients, including multiplicity, not just the root set.
    let [a, b] = [3, 10];
    assert_eq!(
        [-a * b * b, b * b + 2 * a * b, -a - 2 * b].map(|n: i64| n.rem_euclid(23)),
        [22, 22, 0]
    );
    for (p, period) in [(2, 7), (3, 13), (23, 506)] {
        let mut state = [1; 3];
        for tick in 1..=period {
            let [a, b, c] = state;
            state = [b, c, (a + b) % p];
            assert_eq!(state == [1; 3], tick == period, "p={p}, tick={tick}");
        }
    }
}

#[test]
fn plastic_torus_has_the_same_four_and_seven_cycles_in_reverse() {
    for (q, n) in [(5, 4), (2, 7)] {
        let mut primitive_points = 0;
        for a in 0..q {
            for b in 0..q {
                for c in 0..q {
                    let start: Residue = [a, b, c];
                    let first_return = |backward| {
                        let mut state = start;
                        (1..=n).find(|_| {
                            let [x, y, z] = state;
                            state = if backward {
                                [(z - x).rem_euclid(q), x, y]
                            } else {
                                [y, z, (x + y) % q]
                            };
                            state == start
                        })
                    };
                    let period = first_return(false);
                    assert_eq!(period, first_return(true), "mod {q}: {start:?}");
                    if let Some(d) = period.filter(|d| n % d == 0) {
                        assert_eq!(d, if start == [0; 3] { 1 } else { n });
                        primitive_points += i32::from(d == n);
                    } else {
                        assert_ne!(start, [0; 3]);
                    }
                }
            }
        }
        // Each primitive n-cycle needs n distinct points.
        assert_eq!(primitive_points, n);
    }
}
