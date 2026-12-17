//! Two fresh resets identify a held native law and its fractional charge.
use crate::exact::{Q, int};
use morph::{
    cubic::{
        CubicStep,
        Orientation::{self, Forward, Reciprocal},
    },
    experimental::pump::tick_at,
};

/// The exact native Newton landing from reset `x`, computed independently of
/// `tick_at`.
pub(super) fn exact(x: Q, family: Orientation, charge: Q) -> Q {
    let k = int(2) * x * x * x + int(1);
    match family {
        Forward => k / (int(3) * x * x - charge),
        Reciprocal => (k + charge * x * x) / (int(3) * x * x + int(2) * charge * x),
    }
}

/// Every dial command consistent with exact readings after resets 2 and 3.
/// Each family inverts the first reading; the second reading and the dial
/// range then accept or reject that candidate.
fn decode(y2: Q, y3: Q) -> Vec<(Orientation, Q)> {
    let forward = int(12) - int(17) / y2;
    let reciprocal = (int(17) - int(12) * y2) / (int(4) * y2 - int(4));
    [(Forward, forward), (Reciprocal, reciprocal)]
        .into_iter()
        .filter(|&(family, c)| int(-2) <= c && c <= int(2) && exact(int(3), family, c) == y3)
        .collect()
}

fn readings(family: Orientation, charge: Q) -> (Q, Q) {
    (exact(int(2), family, charge), exact(int(3), family, charge))
}

/// The native floating tick agrees with the exact landing.
fn native(x: f64, family: Orientation, charge: Q) {
    let y = tick_at(x, CubicStep::new(charge.f64(), family).unwrap()).unwrap();
    let expected = exact(Q::new(x as i128, 1), family, charge).f64();
    assert!((y - expected).abs() <= 8.0 * f64::EPSILON * expected.abs());
}

/// Floating hypothesis test at absolute allowance `e`: the families whose
/// inverted first reading lies on the dial and predicts the second within `e`.
fn plausible(y2: f64, y3: f64, e: f64) -> Vec<Orientation> {
    let forward = 12.0 - 17.0 / y2;
    let reciprocal = (17.0 - 12.0 * y2) / (4.0 * y2 - 4.0);
    [(Forward, forward), (Reciprocal, reciprocal)]
        .into_iter()
        .filter(|&(family, c)| {
            CubicStep::new(c, family)
                .and_then(|step| tick_at(3.0, step))
                .is_some_and(|y| (y - y3).abs() <= e)
        })
        .map(|(family, _)| family)
        .collect()
}

fn check() {
    check_two_resets();
    check_collision_boundary();
    check_decoder();
}

fn check_two_resets() {
    // Cross-multiplying F_q(x) = R_p(x): the positive denominators leave
    // p(x⁴ + 2x + qx²) + qk as the whole difference.
    for x in 1..=4 {
        let x = int(x);
        let k = int(2) * x * x * x + int(1);
        for i in -8..=8 {
            for j in -8..=8 {
                let (q, p) = (Q::new(i, 4), Q::new(j, 4));
                let cross =
                    k * (int(3) * x * x + int(2) * p * x) - (k + p * x * x) * (int(3) * x * x - q);
                assert_eq!(cross, p * (x * x * x * x + int(2) * x + q * x * x) + q * k);
            }
        }
    }
    // Eliminate p between resets 2 and 3: 17(87 + 9q) − 55(20 + 4q) = 379 − 67q.
    for i in -8..=8 {
        let q = Q::new(i, 4);
        let eliminated = int(17) * (int(87) + int(9) * q) - int(55) * (int(20) + int(4) * q);
        assert_eq!(eliminated, int(379) - int(67) * q);
    }
    assert!(Q::new(379, 67) > int(2));
    // An independent search: match each forward charge at reset 2, then test 3.
    for i in -400..=400 {
        let q = Q::new(i, 200);
        let p = int(-17) * q / (int(20) + int(4) * q);
        assert_eq!(exact(int(2), Forward, q), exact(int(2), Reciprocal, p));
        let collides = exact(int(3), Forward, q) == exact(int(3), Reciprocal, p);
        assert_eq!(collides, i == 0);
    }

    // Any two resets: besides zero, the collision line meets at most one more
    // forward charge. Its numerator is the outer product of the two family
    // tangents at unity, (k/(9x⁴), −(x⁴ + 2x)/(9x⁴)), times 81x₁⁴x₂⁴.
    let other = |x1: i128, x2: i128| {
        let (a, b) = (int(x1), int(x2));
        let k = |x: Q| int(2) * x * x * x + int(1);
        let s = |x: Q| x * x * x * x + int(2) * x;
        let wedge = k(b) * s(a) - k(a) * s(b);
        let q = wedge / (k(a) * b * b - k(b) * a * a);
        let p = int(-1) * q * k(a) / (s(a) + q * a * a);
        assert_eq!(exact(a, Forward, q), exact(a, Reciprocal, p));
        assert_eq!(exact(b, Forward, q), exact(b, Reciprocal, p));
        (wedge, q, p)
    };
    assert_eq!(other(1, 2), (int(-9), Q::new(9, 5), Q::new(-9, 8)));
    let (wedge, q, p) = other(2, 3);
    assert_eq!(
        (wedge, q, p),
        (int(-379), Q::new(379, 67), Q::new(-379, 168))
    );
    let (num, den) = q.parts();
    println!("resets 2 and 3: nonzero collision at forward {num}/{den}, outside the dial");
    let fourth = |x: i128| int(x * x * x * x);
    let tangent = |x: i128, numerator: i128| int(numerator) / (int(9) * fourth(x));
    let wedge_ga = tangent(2, 17) * tangent(3, -87) - tangent(3, 55) * tangent(2, -20);
    assert_eq!(wedge_ga, wedge / (int(81) * fourth(2) * fourth(3)));
    // Among whole resets 1 to 6 only the pair (1, 2) collides on the dial.
    let on = |c: Q| int(-2) <= c && c <= int(2);
    for x1 in 1..=6 {
        for x2 in x1 + 1..=6 {
            let (_, q, p) = other(x1, x2);
            assert_eq!(on(q) && on(p), (x1, x2) == (1, 2));
        }
    }
}

fn check_collision_boundary() {
    // A collision needs p·H_q(x) = −q at both resets, H_q = (s + qx²)/k, and
    // H_q′ = 2(x³ − 1)(x³ − qx − 1)/k². For q ≤ 2 both factors are nonnegative
    // from φ on, so H_q is strictly increasing there: resets at or above φ
    // never collide off zero.
    for i in 0..=24 {
        let x = Q::new(i, 4);
        let k = int(2) * x * x * x + int(1);
        for j in -8..=8 {
            let q = Q::new(j, 4);
            let derivative_numerator = (int(4) * x * x * x + int(2) + int(2) * q * x) * k
                - int(6) * x * x * (x * x * x * x + int(2) * x + q * x * x);
            let cube = x * x * x;
            assert_eq!(
                derivative_numerator,
                int(2) * (cube - int(1)) * (cube - q * x - int(1))
            );
        }
    }
    // Sharp: at q = 2, H has a strict minimum at φ, so resets straddling φ can
    // share H and collide with p = −2/H on the dial.
    let h = |x: f64| (x.powi(4) + 2.0 * x + 2.0 * x * x) / (2.0 * x.powi(3) + 1.0);
    let phi = (1.0 + 5.0_f64.sqrt()) / 2.0;
    assert!(h(phi - 0.01) > h(phi) && h(phi + 0.01) > h(phi));
    let (low, target) = (1.5, h(1.5));
    let (mut lo, mut hi) = (phi, 3.0);
    while hi - lo > 1e-15 {
        let mid = lo.midpoint(hi);
        if h(mid) < target { lo = mid } else { hi = mid }
    }
    let p = -2.0 / target;
    for x in [low, lo] {
        let forward = tick_at(x, CubicStep::new(2.0, Forward).unwrap()).unwrap();
        let reciprocal = tick_at(x, CubicStep::new(p, Reciprocal).unwrap()).unwrap();
        assert!((forward - reciprocal).abs() < 1e-12);
    }
}

fn check_decoder() {
    // At both resets every dial denominator is at least four.
    for x in [2, 3] {
        let x = int(x);
        for c in [int(-2), int(2)] {
            assert!(int(3) * x * x - c >= int(4));
            assert!(int(3) * x * x + int(2) * c * x >= int(4));
        }
    }
    // One reset leaves overlapping images: 3/2 at x = 2 fits both families.
    assert_eq!(exact(int(2), Forward, Q::new(2, 3)), Q::new(3, 2));
    assert_eq!(exact(int(2), Reciprocal, Q::new(-1, 2)), Q::new(3, 2));

    // A careless pair of resets: x = 1 and x = 2 both collide on this pair.
    let (forward, reciprocal) = (Q::new(9, 5), Q::new(-9, 8));
    for (x, common) in [(1, Q::new(5, 2)), (2, Q::new(5, 3))] {
        assert_eq!(exact(int(x), Forward, forward), common);
        assert_eq!(exact(int(x), Reciprocal, reciprocal), common);
        native(x as f64, Forward, forward);
        native(x as f64, Reciprocal, reciprocal);
    }
    assert_eq!(exact(int(3), Forward, forward), Q::new(275, 126));
    assert_eq!(exact(int(3), Reciprocal, reciprocal), Q::new(359, 162));
    assert_eq!(decode(Q::new(5, 3), Q::new(275, 126)), [(Forward, forward)]);
    assert_eq!(
        decode(Q::new(5, 3), Q::new(359, 162)),
        [(Reciprocal, reciprocal)]
    );
    assert_eq!(
        tick_at(1.0, CubicStep::new(-1.5, Reciprocal).unwrap()),
        None
    );

    // Fractional samples and dial endpoints decode alone.
    assert_eq!(
        readings(Forward, Q::new(1, 2)),
        (Q::new(34, 23), Q::new(110, 53))
    );
    assert_eq!(
        readings(Reciprocal, Q::new(-3, 4)),
        (Q::new(14, 9), Q::new(193, 90))
    );
    for family in [Forward, Reciprocal] {
        for charge in [int(-2), Q::new(-3, 4), Q::new(1, 2), int(2)] {
            let (y2, y3) = readings(family, charge);
            assert_eq!(decode(y2, y3), [(family, charge)]);
            native(2.0, family, charge);
            native(3.0, family, charge);
        }
    }
    // Zero charge is one law under two labels.
    let (y2, y3) = readings(Forward, int(0));
    assert_eq!(decode(y2, y3), [(Forward, int(0)), (Reciprocal, int(0))]);
    for x in [2.0, 3.0] {
        assert_eq!(
            tick_at(x, CubicStep::new(0.0, Forward).unwrap()),
            tick_at(x, CubicStep::new(0.0, Reciprocal).unwrap())
        );
    }

    // Finite resolution: a clear sample passes one hypothesis; near zero the
    // opposite label stays inside every fixed allowance.
    let clear = |family, c: f64| {
        let step = CubicStep::new(c, family).unwrap();
        (tick_at(2.0, step).unwrap(), tick_at(3.0, step).unwrap())
    };
    let (y2, y3) = clear(Forward, 0.5);
    assert_eq!(plausible(y2, y3, 1e-9), [Forward]);
    let (y2, y3) = clear(Reciprocal, -0.75);
    assert_eq!(plausible(y2, y3, 1e-9), [Reciprocal]);
    for e in [1e-3, 1e-6, 1e-9] {
        let (y2, y3) = clear(Forward, e);
        assert_eq!(plausible(y2, y3, e), [Forward, Reciprocal]);
    }
}

pub(super) fn print() {
    check();
    println!("held command        reset 2      reset 3      decoded");
    for (family, charge) in [
        (Forward, Q::new(1, 2)),
        (Reciprocal, Q::new(-3, 4)),
        (Forward, Q::new(9, 5)),
        (Reciprocal, Q::new(-9, 8)),
        (Forward, int(0)),
    ] {
        let (y2, y3) = readings(family, charge);
        let decoded: Vec<_> = decode(y2, y3)
            .into_iter()
            .map(|(f, c)| {
                let (n, d) = c.parts();
                format!("{f:?} {n}/{d}")
            })
            .collect();
        println!(
            "{:<10} {:>5}/{:<3} {:>4}/{:<6} {:>4}/{:<6} {}",
            format!("{family:?}"),
            charge.parts().0,
            charge.parts().1,
            y2.parts().0,
            y2.parts().1,
            y3.parts().0,
            y3.parts().1,
            decoded.join(" or ")
        );
    }
    println!(
        "resets 1 and 2 read 5/2 and 5/3 for both forward 9/5 and reciprocal -9/8; \
         near zero no fixed allowance separates the labels"
    );
}
