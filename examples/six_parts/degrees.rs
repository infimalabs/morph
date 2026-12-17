//! Exact recovery of a rational scalar from raw traces with known degrees.

use super::HIDDEN;

// Search by independent-error amplification, |a|+|b|. For each of these
// coprime pairs a solution exists. This also certifies that no smaller norm works.
fn shortest(m: i32, n: i32) -> (i32, i32) {
    for norm in 1..=m + n {
        for a in -norm..=norm {
            let b = norm - a.abs();
            for b in [-b, b] {
                if a * m + b * n == 1 {
                    return (a, b);
                }
            }
        }
    }
    unreachable!("the experiment uses coprime degrees")
}

// Evaluate on x=1/2 with both raw readings in half-units. One raw unit
// of error is two half-units. Return errors in raw units before division.
fn errors(m: i32, n: i32, a: i32, b: i32, divisor: i32) -> (i32, i32) {
    assert_eq!(a * m + b * n, divisor);
    let (mut independent, mut common) = (0, 0);
    for low in [-1, 1] {
        for high in [-1, 1] {
            let got = a * (m + 2 * low) + b * (n + 2 * high);
            let error = (got - divisor).abs() / 2;
            independent = independent.max(error);
            if low == high {
                common = common.max(error);
            }
        }
    }
    (independent, common)
}

pub(super) fn print() {
    println!(
        "Rational x=1/2. Raw readings L=mx+e, H=nx+f; independent here means each error may range separately in [-1,1], not a probability model. Common means e=f."
    );
    println!(
        "Each row: (aL+bH)/d | reads adds/subs divisions | worst independent, common error (units of x)"
    );
    for (m, n) in [(2, 3), (2, 5), (3, 5)] {
        let (a, b) = shortest(m, n);
        println!("degrees {m},{n}: exact raw readings {m}/2, {n}/2");
        for (name, a, b, d) in [
            ("integer", a, b, 1),
            ("one raw", 0, 1, n),
            ("raw difference", -1, 1, n - m),
        ] {
            let reads = i32::from(a != 0) + i32::from(b != 0);
            let adds = a.abs() + b.abs() - 1;
            let (independent, common) = errors(m, n, a, b, d);
            println!(
                "  {name:<15} ({a:+}L{b:+}H)/{d} | {reads} {adds} {} | {independent}/{d}, {common}/{d}",
                i32::from(d != 1)
            );
        }
        println!(
            "  normalized H    already divided by {n} | 1 0 0 | 1/{n}, 1/{n} (same raw error, upstream division)"
        );
    }
    let mixed = HIDDEN[0];
    println!(
        "Outside the scalar contract: h=(2φ−1)ρ = {mixed}, not zero. Its raw sums are {:?} and {:?}, identical to zero's. No scalar decoder can distinguish those inputs.",
        mixed.plastic_trace(),
        mixed.golden_trace()
    );
}
