//! One Newton step on a polynomial and its reversed coefficients, from reciprocal inputs.
use crate::exact::{Q, int};

// Horner's rule for the value and slope, with coefficients in descending order.
fn evaluate<'a>(coeffs: impl Iterator<Item = &'a i128>, x: Q) -> (Q, Q) {
    coeffs.fold((int(0), int(0)), |(p, dp), &c| (p * x + int(c), dp * x + p))
}

// c[0] is the constant term. Evaluate the second polynomial independently: using
// the reversal identity to compute its slope here would assume the result under test.
fn compare(c: &[i128], x: Q, a: Q) -> Option<(Q, [Q; 2])> {
    if x == int(0) {
        return None;
    }
    let y = int(1) / x;
    let (f, df) = evaluate(c.iter().rev(), x);
    let (g, dg) = evaluate(c.iter(), y);
    if df == int(0) {
        return None;
    }
    let d = int((c.len() - 1) as i128);
    let s = f / (x * df);
    let denominator = int(1) - d * s;
    assert_eq!(dg == int(0), denominator == int(0));
    if dg == int(0) {
        return None;
    }
    let pair = [x - a * f / df, y - a * g / dg];
    assert_eq!(
        pair[0] * pair[1] - int(1),
        a * (d - a) * s * s / denominator,
        "coefficients={c:?}, x={x:?}, a={a:?}"
    );
    Some((s, pair))
}

#[test]
fn degrees() {
    let c = [2, 3, 1, 4, 3, 2, 5, 1];
    for d in 2..=7 {
        // Positive coefficients and starts give two nonzero slopes at every degree.
        for x in [Q::new(1, 2), Q::new(3, 2)] {
            for a in [int(-1), Q::new(1, 2), int(1), int(d as i128)] {
                compare(&c[..=d], x, a).unwrap();
            }
        }
    }

    let quadratic = [-1, 0, 1];
    // At a simple root the logarithmic derivative f'/f is undefined, but both ticks exist.
    assert_eq!(
        compare(&quadratic, int(1), int(1)),
        Some((int(0), [int(1); 2]))
    );
    let (_, pair) = compare(&quadratic, int(2), int(2)).unwrap();
    assert_eq!(pair, [Q::new(1, 2), int(2)]); // x -> 1/x, not an attractor

    assert_eq!(compare(&quadratic, int(0), int(1)), None); // no reciprocal input
    assert_eq!(compare(&[-1, -3, 0, 1], int(1), int(1)), None); // forward pole
    assert_eq!(compare(&[-1, 1, 0, 1], Q::new(3, 2), int(1)), None); // reverse pole
}

#[test]
fn cubics() {
    for charge in -2..=2 {
        let c = [-1, -charge, 0, 1];
        let q = int(charge);
        for x in [int(-1), Q::new(1, 2), int(1), Q::new(3, 2)] {
            let Some((_, [left, right])) = compare(&c, x, int(1)) else {
                continue; // native slope pole
            };
            let f = x * x * x - q * x - int(1);
            let denominator = x * (int(3) * x * x - q) * (int(3) + int(2) * q * x);
            assert_eq!(left * right - int(1), int(2) * f * f / denominator);
        }
    }
    let plastic = [-1, -1, 0, 1];
    let (s, [left, right]) = compare(&plastic, int(1), int(1)).unwrap();
    assert_eq!(s, Q::new(-1, 2));
    assert_eq!(left * right - int(1), Q::new(1, 5));
    let (_, pair) = compare(&plastic, int(1), int(3)).unwrap();
    assert_eq!(pair, [Q::new(5, 2), Q::new(2, 5)]);
}
