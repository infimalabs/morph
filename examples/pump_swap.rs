//! Read the other two roots from a known rest; independently solve for comparison.
use morph::experimental::pump::{FOLD_CHARGE, RestCharge, RestPair, other_rests};
use std::f64::consts::PI;

fn f(x: f64, q: f64) -> f64 {
    x.mul_add(x, -q).mul_add(x, -1.0)
}

// The comparisons below use only |q| <= 4 and a simple root in each interval.
fn bisect(q: f64, mut lo: f64, mut hi: f64) -> f64 {
    let negative = f(lo, q) < 0.0;
    assert_ne!(negative, f(hi, q) < 0.0);
    loop {
        let x = lo.midpoint(hi);
        let value = f(x, q);
        if value == 0.0 || x == lo || x == hi {
            return x;
        }
        if (value < 0.0) == negative {
            lo = x;
        } else {
            hi = x;
        }
    }
}

fn ulps(a: f64, b: f64) -> u64 {
    assert!(a.is_finite() && b.is_finite() && a.signum() == b.signum());
    a.to_bits().abs_diff(b.to_bits())
}

fn comparator() -> u64 {
    let mut worst = 0;
    for i in -1024..=1024 {
        let q = f64::from(i) / 256.0;
        let p = bisect(q, 0.0, 4.0);
        let h = (q / 3.0).powi(3);
        if h < 0.25 {
            // Cardano: u³+v³=1, uv=q/3; imaginary components ±sqrt(3)(u-v)/2.
            let diff = (1.0 - 4.0 * h).sqrt();
            let u = ((1.0 + diff) / 2.0).cbrt();
            let v = q / (3.0 * u);
            let imaginary = 0.5 * 3.0_f64.sqrt() * diff / (u * u + u * v + v * v);
            let Some(RestPair::Spiraling { real, imag }) = other_rests(p, RestCharge::Known(q))
            else {
                panic!("complex pair at {q}")
            };
            worst = worst
                .max(ulps(real, -0.5 * (u + v)))
                .max(ulps(imag, imaginary));
        } else {
            let t = -(q / 3.0).sqrt();
            let roots = [bisect(q, -4.0, t), bisect(q, t, 0.0), p];
            for (j, x) in roots.iter().enumerate() {
                let Some(RestPair::Real { lower, upper }) = other_rests(*x, RestCharge::Known(q))
                else {
                    panic!("real pair at {x}, {q}")
                };
                let mut expected = roots
                    .iter()
                    .enumerate()
                    .filter(|(k, _)| *k != j)
                    .map(|(_, &v)| v);
                worst = worst
                    .max(ulps(lower, expected.next().unwrap()))
                    .max(ulps(upper, expected.next().unwrap()));
            }
        }
    }
    worst
}

fn row(q: f64, x: f64, charge: RestCharge) {
    let pair = other_rests(x, charge).unwrap();
    let (sum, prod, fy, fz) = match pair {
        RestPair::Spiraling { real: a, imag: b } => {
            let re = a * (a * a - 3.0 * b * b - q) - 1.0;
            let im = b * (3.0 * a * a - b * b - q);
            (
                x + 2.0 * a,
                x * a.mul_add(a, b * b),
                re.hypot(im),
                re.hypot(im),
            )
        }
        RestPair::Real { lower: a, upper: b } => {
            (x + a + b, x * a * b, f(a, q).abs(), f(b, q).abs())
        }
        RestPair::Coincident(a) => (x + 2.0 * a, x * a * a, f(a, q).abs(), f(a, q).abs()),
    };
    println!(
        "q={q:+.12} x={x:.12} {pair:?}; sum={sum:.3e} product={prod:.16} |f|=[{:.2e},{fy:.2e},{fz:.2e}]",
        f(x, q).abs()
    );
    assert!(sum.abs() < 1e-13 && (prod - 1.0).abs() < 1e-13 && fy < 1e-13 && fz < 1e-13);
}

fn main() {
    for q in [-PI, -3.0, -2.0, -1.0, 0.0, 1.0, 2.0, 3.0, PI] {
        row(q, bisect(q, 0.0, 4.0), RestCharge::Known(q));
    }
    row(FOLD_CHARGE, 4.0_f64.cbrt(), RestCharge::Fold);
    let worst = comparator();
    println!(
        "2049 dyadic charges; max component difference {worst} ulps vs ordinary cubic solve (budget 512). A caller already logging q need not retain an additional state or orientation to solve for an unordered set again."
    );
    assert!(worst <= 512);
}

#[test]
fn known_and_inferred_reads() {
    main();
    assert_eq!(
        other_rests(-1.0, RestCharge::FromRest),
        other_rests(-1.0, RestCharge::Known(2.0))
    );
    assert_eq!(other_rests(0.5, RestCharge::Known(2.0)), None);
    assert_eq!(other_rests(1.0, RestCharge::Known(3.0)), None);
    for q in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        assert_eq!(other_rests(1.0, RestCharge::Known(q)), None);
    }
    // The residual fits, but the discriminant overflows on either side.
    for q in [-1e150, 1e150] {
        assert_eq!(other_rests(-1.0 / q, RestCharge::Known(q)), None);
    }
}

#[test]
fn marked_fold_is_not_its_neighbors() {
    let x = 4.0_f64.cbrt();
    let q = FOLD_CHARGE;
    assert_eq!(
        other_rests(x, RestCharge::Fold),
        Some(RestPair::Coincident(-x / 2.0))
    );
    assert_eq!(other_rests(-x / 2.0, RestCharge::Fold), None);
    for below in [q.next_down(), q] {
        assert!(matches!(
            other_rests(x, RestCharge::Known(below)),
            Some(RestPair::Spiraling { imag, .. }) if imag > 0.0
        ));
    }
    let above = RestCharge::Known(q.next_up());
    let Some(RestPair::Real { lower, upper }) = other_rests(x, above) else {
        panic!("expected two distinct negative partners");
    };
    assert!(lower < upper && upper < 0.0);
    // Deflating either negative rest must recover the other and the positive one.
    for (source, partner) in [(lower, upper), (upper, lower)] {
        let Some(RestPair::Real { lower, upper }) = other_rests(source, above) else {
            panic!("missing partners of {source}");
        };
        assert!(ulps(lower, partner) <= 8 && ulps(upper, x) <= 8);
    }
    let inferred = morph::experimental::pump::station(x).unwrap();
    let pair = other_rests(x, RestCharge::FromRest);
    assert_eq!(pair, other_rests(x, RestCharge::Known(inferred)));
    assert!(matches!(
        pair,
        Some(RestPair::Spiraling { .. } | RestPair::Real { .. })
    ));
}

#[test]
fn residual_balance_is_not_a_sequence_of_ticks() {
    // Four equal shares of residual; k of them read the reciprocal family.
    // Return the unreduced Newton numerator and denominator at integer x.
    let step = |x: i64, q: i64, k: i64| {
        let f = x.pow(3) - q * x - 1;
        let r = x.pow(3) + q * x * x - 1;
        let slope = (4 - k) * (3 * x * x - q) + k * (3 * x * x + 2 * q * x);
        (x * slope - (4 - k) * f - k * r, slope)
    };
    assert_eq!(step(-1, 2, 2), (0, 0));
    assert_eq!(step(1, 2, 2), (16, 16));
    assert_eq!(step(1, 2, 0), (12, 4));
    assert_eq!(step(3, 2, 4), (292, 156)); // sequential landing: 73/39
    assert_eq!(step(1, 2, 4), (20, 28)); // separate first tick: 5/7

    // Multiplicities from value and slope; the balanced triple is cubic.
    for x in -2..=2 {
        let (n, d) = step(x, -6, 2);
        assert_eq!(x * d - n, 4 * (x - 1).pow(3));
    }
    // Independent full-cubic discriminant, not the factored quadratic.
    let sign = |q: i64, k: i64| {
        let (a, b, c, d) = (4, k * q, -(4 - k) * q, -4);
        // In u = ax the monic law has a² times the discriminant.
        let disc = morph::cubic::discriminant([a * a * d, a * c, b]).unwrap();
        disc.signum() as i64
    };
    for q in -2..=3 {
        assert_eq!(sign(q, 2), (q - 2).signum());
        let (n, d) = step(1, q, 2);
        assert_eq!(n, d);
        assert_ne!(d, 0);
    }
    for k in 0..=4 {
        assert_eq!(sign(2, k), i64::from(k != 2));
        let (n, d) = step(-1, 2, k);
        assert_eq!(n, -d); // pinned root; its slope reverses across the crossing
        assert_eq!(d.signum(), (2 - k).signum());
    }
}

#[test]
fn only_charge_three_has_a_rational_cycle_formula() {
    // For q = a/b in lowest terms, scale each root by b. This
    // multiplies the discriminant by b⁶, preserving square status.
    let square = |n: i128| n > 0 && n.isqrt().pow(2) == n;
    let coprime = |mut a: i128, mut b: i128| {
        while b != 0 {
            (a, b) = (b, a % b);
        }
        a.abs() == 1
    };
    let mut found = Vec::new();
    for b in 1_i128..=60 {
        for a in -5000_i128..=5000 {
            let law = [-b.pow(3), -a * b, 0];
            if coprime(a, b) && square(morph::cubic::discriminant(law).unwrap()) {
                found.push((a, b));
            }
        }
    }
    assert_eq!(found, [(3, 1)]);
}

#[test]
fn cube_root_of_seven_cycles_its_rests_over_the_charge() {
    // 4q³ − 27 = 1, so d = 1 lies in ℚ(q) and T(X) = (−X + (6qX² − 9X − 4q²)/d)/2
    // is 3qX² − 5X − 2q².
    let q = 7.0_f64.cbrt();
    let t = -(q / 3.0).sqrt();
    let rests = [bisect(q, -4.0, t), bisect(q, t, 0.0), bisect(q, 0.0, 4.0)];
    let turn = |x: f64| (3.0 * q * x).mul_add(x, -5.0 * x) - 2.0 * q * q;
    // Ascending rests a < b < c: T sends c → b → a → c.
    for (from, to) in [(2, 1), (1, 0), (0, 2)] {
        assert!((turn(rests[from]) - rests[to]).abs() < 1e-12);
    }
}
