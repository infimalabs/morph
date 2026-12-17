//! Place two fresh resets so that the smallest unknown pump charge is named
//! under a per-reading error.
use super::family::exact;
use crate::exact::{Q, int};
use morph::{
    cubic::{
        CubicStep,
        Orientation::{self, Forward, Reciprocal},
    },
    experimental::pump::tick_at,
};
use std::cmp::Ordering::{self, Equal, Greater, Less};

/// How far a reading may be off: by at most `e`, or by at most the fraction
/// `e` of the reading it should have been.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Error {
    Absolute,
    Relative,
}
use Error::{Absolute, Relative};

/// A positive multiple of the slope numerator of the relative resolution
/// with the first reset at 4/3, as a polynomial in the second reset, lowest
/// power first.
const SLOPE: [i128; 9] = [2480, 1416, -1395, -4960, 5664, -9765, 2480, 5664, -1395];

fn abs(q: Q) -> Q {
    if q < int(0) { int(0) - q } else { q }
}

fn other(family: Orientation) -> Orientation {
    match family {
        Forward => Reciprocal,
        Reciprocal => Forward,
    }
}

/// k = 2x³ + 1 and s = x⁴ + 2x at reset `x`.
fn ks(x: Q) -> (Q, Q) {
    (int(2) * x * x * x + int(1), x * x * x * x + int(2) * x)
}

/// Charge tangents at the shared unity law: one unit of forward charge moves
/// the reading by `a`, one unit of reciprocal charge by `-b`. Relative error
/// measures both against the unity reading k/(3x²).
fn tangents(x: Q, error: Error) -> (Q, Q) {
    let (k, s) = ks(x);
    let fourth = int(9) * x * x * x * x;
    let (a, b) = (k / fourth, s / fourth);
    match error {
        Absolute => (a, b),
        Relative => {
            let unity = k / (int(3) * x * x);
            (a / unity, b / unity)
        }
    }
}

/// First-order sup-norm distance, per unit charge of `family`, from its
/// reading pair to the other family's line through the unity point: the
/// wedge of the two tangents over the l1 norm of the other family's tangent.
fn distance(x: [Q; 2], error: Error, family: Orientation) -> Q {
    let ((a1, b1), (a2, b2)) = (tangents(x[0], error), tangents(x[1], error));
    let wedge = abs(a1 * b2 - a2 * b1);
    match family {
        Forward => wedge / (b1 + b2),
        Reciprocal => wedge / (a1 + a2),
    }
}

/// Closed form of the binding forward distance: a pair names every charge
/// above 2e over this value.
fn resolution(x: [Q; 2], error: Error) -> Q {
    let ([x1, x2], (k1, s1), (k2, s2)) = (x, ks(x[0]), ks(x[1]));
    let wedge = abs(k1 * s2 - k2 * s1);
    match error {
        Absolute => wedge / (int(9) * (s1 * x2 * x2 * x2 * x2 + s2 * x1 * x1 * x1 * x1)),
        Relative => wedge / (int(3) * (s1 * k2 * x2 * x2 + s2 * k1 * x1 * x1)),
    }
}

/// The absolute resolution with the second reset sent to infinity.
fn far(x: Q) -> Q {
    let (k, s) = ks(x);
    k / (int(9) * (s + x * x * x * x))
}

/// The cross-family collision charges (q*, p*) of two resets besides zero.
fn collision(x: [Q; 2]) -> (Q, Q) {
    let ([x1, x2], (k1, s1), (k2, s2)) = (x, ks(x[0]), ks(x[1]));
    let q = (k2 * s1 - k1 * s2) / (k1 * x2 * x2 - k2 * x1 * x1);
    (q, int(0) - q * k1 / (s1 + q * x1 * x1))
}

fn on_dial(c: Q) -> bool {
    int(-2) <= c && c <= int(2)
}

fn invert(x: Q, family: Orientation, y: Q) -> Q {
    let (k, square) = (ks(x).0, x * x);
    match family {
        Forward => int(3) * square - k / y,
        Reciprocal => (k - int(3) * square * y) / (int(2) * x * y - square),
    }
}

fn band([lo, hi]: [Q; 2], e: Q, error: Error) -> [Q; 2] {
    match error {
        Absolute => [lo - int(2) * e, hi + int(2) * e],
        Relative => {
            let factor = (int(1) - e) / (int(1) + e);
            [lo * factor, hi / factor]
        }
    }
}

// Compare quotients by their integer parts, then reciprocate the
// remainders. Reversing the order at each step avoids a wide product.
fn rational_order(a: &Q, b: &Q) -> Ordering {
    let ((mut a, mut b), (mut c, mut d)) = (a.parts(), b.parts());
    let mut reverse = false;
    loop {
        let order = a.div_euclid(b).cmp(&c.div_euclid(d));
        (a, c) = (a.rem_euclid(b), c.rem_euclid(d));
        let order = order.then_with(|| (a != 0).cmp(&(c != 0)));
        if order != Equal || a == 0 {
            return if reverse { order.reverse() } else { order };
        }
        ((a, b), (c, d)) = ((b, a), (d, c));
        reverse = !reverse;
    }
}

/// Intersect the exact competitor charge ranges at both resets. Clip before
/// inversion so the endpoints are attainable and the inverse has no pole.
fn competitors(x: [Q; 2], family: Orientation, bands: [[Q; 2]; 2]) -> Option<[Q; 2]> {
    x.into_iter()
        .zip(bands)
        .try_fold([int(-2), int(2)], |[lo, hi], (x, [a, b])| {
            let mut dial = [int(-2), int(2)].map(|q| exact(x, family, q));
            dial.sort_unstable_by(rational_order);
            let a = [a, dial[0]].into_iter().max_by(rational_order).unwrap();
            let b = [b, dial[1]].into_iter().min_by(rational_order).unwrap();
            if rational_order(&a, &b) == Greater {
                return None;
            }
            let mut bounds = [a, b].map(|y| invert(x, family, y));
            bounds.sort_unstable_by(rational_order);
            let lo = [lo, bounds[0]].into_iter().max_by(rational_order).unwrap();
            let hi = [hi, bounds[1]].into_iter().min_by(rational_order).unwrap();
            (rational_order(&lo, &hi) != Greater).then_some([lo, hi])
        })
}

fn possible(x: [Q; 2], family: Orientation, interval: [Q; 2], e: Q, error: Error) -> bool {
    let bands = x.map(|x| {
        let mut endpoints = interval.map(|q| exact(x, family, q));
        endpoints.sort_unstable();
        band(endpoints, e, error)
    });
    competitors(x, other(family), bands).is_some()
}

/// A hull may match different true charges at the two resets. Only an
/// empty match prunes an interval; an unresolved leaf is not a certificate.
fn separated(
    x: [Q; 2],
    family: Orientation,
    [lo, hi]: [Q; 2],
    e: Q,
    error: Error,
    depth: u8,
) -> bool {
    if !possible(x, family, [lo, hi], e, error) {
        return true;
    }
    let mid = (lo + hi) / int(2);
    depth != 0
        && separated(x, family, [lo, mid], e, error, depth - 1)
        && separated(x, family, [mid, hi], e, error, depth - 1)
}

fn finite_grid() {
    let margin = Q::new(1, 8);
    let reset = |n| Q::new(n, 8);
    let e = |n| Q::new(n, 100_000_000);
    let clears = |x, error, lower| {
        [Forward, Reciprocal].into_iter().all(|family| {
            [[int(-2), int(0) - margin], [margin, int(2)]]
                .into_iter()
                .all(|charges| separated(x, family, charges, lower, error, 28))
        })
    };
    for (error, winner, bounds, baseline, standin) in [
        (
            Absolute,
            [11, 64],
            [323090, 323100],
            [86610, 86620],
            [225900, 225910],
        ),
        (
            Relative,
            [11, 33],
            [102951, 102954],
            [49050, 49060],
            [102951, 102954],
        ),
    ] {
        let comparisons = [(winner, bounds), ([16, 24], baseline), ([11, 33], standin)];
        for (pair, [lower, upper]) in comparisons {
            let x = pair.map(reset);
            assert!(clears(x, error, e(lower)), "{error:?} {pair:?}: lower");
            assert!(
                possible(x, Forward, [margin; 2], e(upper), error),
                "{error:?} {pair:?}: upper"
            );
        }
        for n in 11..=64 {
            let x = reset(n);
            // Both denominators are affine in charge; these are their minima.
            assert!(int(3) * x * x - int(2) > int(0));
            assert!(int(3) * x * x - int(4) * x > int(0));
            for m in n + 1..=64 {
                if [n, m] != winner {
                    let x = [x, reset(m)];
                    assert!(
                        possible(x, Forward, [margin; 2], e(bounds[0]), error),
                        "{error:?} [{n}, {m}]: challenger"
                    );
                }
            }
        }
        let x = [int(2), int(3)];
        assert!(possible(x, Forward, [int(0); 2], int(0), error));
        let x_edge = [reset(11), int(8)];
        assert!(!possible(x_edge, Reciprocal, [int(-2); 2], int(0), error));
        let ceiling = x_edge.map(|x| exact(x, Forward, int(2)));
        assert_eq!(
            competitors(x_edge, Forward, ceiling.map(|y| [y, y + int(1)])),
            Some([int(2); 2])
        );

        // This distinct-parameter pair shares its first reading and has
        // exactly one common second observation at the touching allowance.
        let y = x.map(|x| exact(x, Forward, Q::new(2, 3)));
        let z = x.map(|x| exact(x, Reciprocal, Q::new(-1, 2)));
        assert_eq!(y[0], z[0]);
        let touch = abs(y[1] - z[1])
            / if error == Absolute {
                int(2)
            } else {
                y[1] + z[1]
            };
        assert_eq!(side(y[1], z[1], touch, error), Equal);
        assert_ne!(side(y[1], z[1], touch * Q::new(99, 100), error), Equal);
    }
    let x = [int(1), int(2)];
    let p = Q::new(-3, 2);
    assert!(on_dial(p) && int(3) * x[0] * x[0] + int(2) * p * x[0] == int(0));
    let (q, p) = collision(x);
    assert!(on_dial(q) && on_dial(p) && q != p);
    assert_eq!(
        x.map(|x| exact(x, Forward, q)),
        x.map(|x| exact(x, Reciprocal, p))
    );
}

/// What a host holding one exact fresh-reset reading should do about one
/// more fresh reset, at the price of one read.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Next {
    /// The reading already names the family: save the read.
    Decline(Orientation),
    /// No two dial commands share both readings: buy it.
    Take,
    /// The second reset puts a pole on the dial or collides there.
    Refuse,
}
use Next::{Decline, Refuse, Take};

/// The families with a dial charge that lands on `y` from reset `x`, each by
/// inverting its own landing.
fn candidates(x: Q, y: Q) -> Vec<Orientation> {
    [Forward, Reciprocal]
        .map(|family| (family, invert(x, family, y)))
        .into_iter()
        .filter(|&(_, c)| on_dial(c))
        .map(|(family, _)| family)
        .collect()
}

/// The decision after reading `y` from an admissible first reset `x`
/// (above 4/3): decline when the reading names one family, otherwise take
/// the second reset only if it is admissible and its pair is collision-free.
fn next(x: Q, y: Q, second: Q) -> Next {
    match candidates(x, y)[..] {
        [family] => Decline(family),
        _ if second <= Q::new(4, 3) || second == x => Refuse,
        _ => {
            let (q, p) = collision([x, second]);
            if on_dial(q) && on_dial(p) {
                Refuse
            } else {
                Take
            }
        }
    }
}

/// The decision row: one reading in hand, buy a second reset or not.
fn decide() {
    // The images at reset 2 overlap on [5/4, 17/10]: outside it one reading
    // names the family and the second read is wasted.
    assert_eq!(next(int(2), Q::new(17, 14), int(3)), Decline(Forward));
    assert_eq!(next(int(2), Q::new(9, 4), int(3)), Decline(Reciprocal));
    let tie = Q::new(3, 2);
    assert_eq!(exact(int(2), Forward, Q::new(2, 3)), tie);
    assert_eq!(exact(int(2), Reciprocal, Q::new(-1, 2)), tie);
    assert_eq!(next(int(2), tie, int(3)), Take);
    // At or below 4/3 reciprocal −2 has a pole on the dial.
    let edge = Q::new(4, 3);
    assert_eq!(int(3) * edge * edge - int(4) * edge, int(0));
    assert_eq!(next(int(2), tie, edge), Refuse);

    // Same first reading, opposite decisions by placement: from 3/2,
    // forward q* and reciprocal p* share their readings at 3/2 and 8/5,
    // but not at 2.
    let (first, bad, good) = (Q::new(3, 2), Q::new(8, 5), int(2));
    let (q, p) = collision([first, bad]);
    assert_eq!((q, p), (Q::new(14799, 8420), Q::new(-4933, 4352)));
    for x in [first, bad] {
        assert_eq!(exact(x, Forward, q), exact(x, Reciprocal, p));
    }
    assert_eq!(exact(good, Forward, q), Q::new(8420, 5073));
    assert_eq!(exact(good, Reciprocal, p), Q::new(13563, 8123));
    let y = exact(first, Forward, q);
    assert_eq!(next(first, y, bad), Refuse);
    assert_eq!(next(first, y, good), Take);

    // Zero charge: the second read is bought and still cannot split the
    // labels, since both drive x³ − 1.
    let unity = exact(int(2), Forward, int(0));
    assert_eq!(next(int(2), unity, int(3)), Take);
    assert_eq!(
        exact(int(3), Forward, int(0)),
        exact(int(3), Reciprocal, int(0))
    );

    // On the admissible eighths up to 4 only four pairs collide, each with
    // its first reset below φ: both resets at or above φ always take.
    let mut colliding = vec![];
    for n1 in 11..=32 {
        let x1 = Q::new(n1, 8);
        let unity = exact(x1, Forward, int(0));
        for n2 in n1 + 1..=32 {
            if next(x1, unity, Q::new(n2, 8)) == Refuse {
                colliding.push((n1, n2));
            }
        }
    }
    assert_eq!(colliding, [(11, 12), (11, 13), (11, 14), (12, 13)]);

    // Stability: nudging either reset by 1/50 keeps each decision (finer
    // nudges overflow the i128 collision arithmetic).
    for (x1, x2, decision) in [
        (int(2), int(3), Take),
        (first, good, Take),
        (first, bad, Refuse),
    ] {
        for d1 in [0, 1, -1] {
            for d2 in [0, 1, -1] {
                let (x1, x2) = (x1 + Q::new(d1, 50), x2 + Q::new(d2, 50));
                assert_eq!(next(x1, exact(x1, Forward, int(0)), x2), decision);
            }
        }
    }

    // Floating readings at (2, 3), pushed toward the other family: name a
    // forward charge at 1.1 times 2e/D and refuse at 0.9 times.
    for error in [Absolute, Relative] {
        let x = [int(2), int(3)];
        let both = vec![Forward, Reciprocal];
        assert_eq!(refusal(x, error, 1e-6, 1.1), [vec![Forward], vec![Forward]]);
        assert_eq!(refusal(x, error, 1e-6, 0.9), [both.clone(), both]);
    }
}

/// d⁸ · poly(n/d) for an integer polynomial, lowest power first.
fn scaled(poly: &[i128], n: i128, d: i128) -> i128 {
    let degree = poly.len() as u32 - 1;
    (0..=degree)
        .map(|i| poly[i as usize] * n.pow(i) * d.pow(degree - i))
        .sum()
}

/// Coefficients of poly(x + 1).
fn shifted(poly: &[i128]) -> Vec<i128> {
    let mut out = vec![0; poly.len()];
    for (i, &c) in poly.iter().enumerate() {
        let mut binomial = 1;
        for (j, slot) in out.iter_mut().enumerate().take(i + 1) {
            *slot += c * binomial;
            binomial = binomial * (i - j) as i128 / (j + 1) as i128;
        }
    }
    out
}

fn divisors(n: i128) -> Vec<i128> {
    (1..=n).filter(|d| n % d == 0).collect()
}

/// The slope numerator top'·bottom − top·bottom' of the relative resolution
/// top/(3·bottom) with the first reset at 4/3.
fn slope_numerator(x: Q) -> Q {
    let x1 = Q::new(4, 3);
    let ((k1, s1), (k, s)) = (ks(x1), ks(x));
    let (dk, ds) = (int(6) * x * x, int(4) * x * x * x + int(2));
    let top = k1 * s - s1 * k;
    let bottom = s1 * k * x * x + s * k1 * x1 * x1;
    let dbottom = s1 * (dk * x * x + int(2) * k * x) + ds * k1 * x1 * x1;
    (k1 * ds - s1 * dk) * bottom - top * dbottom
}

/// The best relative second reset with the first at 4/3: the root of SLOPE
/// in (4.124, 4.125), by floating bisection.
fn best_second() -> f64 {
    let value = |x: f64| SLOPE.iter().rev().fold(0.0, |acc, &c| acc * x + c as f64);
    let (mut lo, mut hi) = (4.124, 4.125);
    for _ in 0..60 {
        let mid = (lo + hi) / 2.0;
        if value(mid) > 0.0 { lo = mid } else { hi = mid }
    }
    (lo + hi) / 2.0
}

/// Where the exact mismatch between a true reading `t` and a candidate
/// reading `z` falls against the confusion band at allowance `e`: both
/// readings can sit within `e` of the same observation exactly when Equal.
fn side(t: Q, z: Q, e: Q, error: Error) -> Ordering {
    let (m, lo, hi) = match error {
        Absolute => (t - z, int(0) - int(2) * e, int(2) * e),
        Relative => (
            t / z,
            (int(1) - e) / (int(1) + e),
            (int(1) + e) / (int(1) - e),
        ),
    };
    if m < lo {
        Less
    } else if m > hi {
        Greater
    } else {
        Equal
    }
}

/// The dial charge of `family` whose two readings best match `y`, and its
/// worst mismatch. Floating ternary search: a hint, not a proof.
fn nearest(x: [f64; 2], y: [f64; 2], family: Orientation, error: Error) -> (f64, f64) {
    let worst = |c: f64| {
        let step = CubicStep::new(c, family).unwrap();
        (0..2)
            .map(|i| {
                let z = tick_at(x[i], step).unwrap();
                match error {
                    Absolute => (y[i] - z).abs(),
                    Relative => (y[i] / z - 1.0).abs(),
                }
            })
            .fold(0.0, f64::max)
    };
    let (mut lo, mut hi) = (-2.0, 2.0);
    for _ in 0..200 {
        let (a, b) = (lo + (hi - lo) / 3.0, hi - (hi - lo) / 3.0);
        if worst(a) < worst(b) { hi = b } else { lo = a }
    }
    let c = (lo + hi) / 2.0;
    (c, worst(c))
}

/// Exact first-order check at true charge `c` of `family`. Each reading of
/// either family moves monotonically with its charge, so a rational witness
/// charge of the other family where the two mismatches fall on opposite
/// sides of the band rules out every other-family charge. Allowance
/// (1 − |c|) times the prediction |c|·distance/2 has such a witness, and
/// (1 + |c|) times it fits both readings at that same dial charge.
fn bracket(x: [Q; 2], error: Error, family: Orientation, c: Q) {
    let predicted = abs(c) * distance(x, error, family) / int(2);
    let scale = 10_i128.pow(13);
    let below = (int(1) - abs(c)) * predicted;
    let above = (int(1) + abs(c)) * predicted;
    let (bn, bd) = below.parts();
    let (an, ad) = above.parts();
    let lo = Q::new(bn.strict_mul(scale) / bd, scale);
    let hi = Q::new(an.strict_mul(scale).strict_add(ad - 1) / ad, scale);
    let t = x.map(|x| exact(x, family, c));
    let (hint, _) = nearest(x.map(Q::f64), t.map(Q::f64), other(family), error);
    let guess = Q::new((hint * 1e9).round() as i128, 1_000_000_000);
    let z = x.map(|x| exact(x, other(family), guess));
    let apart = [0, 1].map(|i| side(t[i], z[i], lo, error));
    assert!(
        matches!(apart, [Less, Greater] | [Greater, Less]),
        "{x:?} {error:?} {family:?} {c:?}"
    );
    assert!(on_dial(guess) && (0..2).all(|i| side(t[i], z[i], hi, error) == Equal));
}

/// Floating forward readings at charge `c`, each pushed by just under the
/// error `e` toward the reciprocal family's best match: the worst case for
/// naming the family.
fn pushed(x: [f64; 2], c: f64, e: f64, error: Error) -> [f64; 2] {
    let read = |x: f64, family: Orientation, c: f64| {
        tick_at(x, CubicStep::new(c, family).unwrap()).unwrap()
    };
    let t = x.map(|x| read(x, Forward, c));
    let (near, _) = nearest(x, t, Reciprocal, error);
    let push = e * (1.0 - 1e-6);
    [0, 1].map(|i| {
        let toward = (read(x[i], Reciprocal, near) - t[i]).signum();
        match error {
            Absolute => t[i] + toward * push,
            Relative => t[i] * (1.0 + toward * push),
        }
    })
}

/// Floating hypothesis test: the families with a dial charge that predicts
/// both readings within the allowance `e`. Two answers mean refusal.
fn plausible(x: [f64; 2], y: [f64; 2], e: f64, error: Error) -> Vec<Orientation> {
    [Forward, Reciprocal]
        .into_iter()
        .filter(|&family| nearest(x, y, family, error).1 <= e)
        .collect()
}

/// Resets (2, 3) and the rational stand-in for each error model.
fn cases() -> [([Q; 2], Error); 4] {
    [
        ([int(2), int(3)], Absolute),
        ([Q::new(11, 8), int(100)], Absolute),
        ([int(2), int(3)], Relative),
        ([Q::new(11, 8), Q::new(33, 8)], Relative),
    ]
}

/// The floating test at error `e` on a forward charge `factor` times the
/// stand-in's threshold 2e/D: at the stand-in, then at resets (2, 3).
fn refusal(standin: [Q; 2], error: Error, e: f64, factor: f64) -> [Vec<Orientation>; 2] {
    let c = factor * 2.0 * e / resolution(standin, error).f64();
    [standin, [int(2), int(3)]].map(|x| {
        let x = x.map(Q::f64);
        plausible(x, pushed(x, c, e, error), e, error)
    })
}

fn check() {
    // Above a reset of 1 the reciprocal tangent is the longer one, so the
    // forward charge binds: s − k = (x − 1)³(x + 1).
    for n in 1..=12 {
        let x = Q::new(n, 4);
        let ((k, s), y) = (ks(x), x - int(1));
        assert_eq!(s - k, y * y * y * (x + int(1)));
    }
    let values = [
        Q::new(379, 27108),
        Q::new(18425148537, 270306861880),
        Q::new(379, 47448),
        Q::new(483929632, 28528229169),
    ];
    for ((x, error), value) in cases().into_iter().zip(values) {
        assert_eq!(resolution(x, error), value);
        assert_eq!(distance(x, error, Forward), value);
        assert!(distance(x, error, Reciprocal) > value);
        let (q, p) = collision(x);
        assert!(!(on_dial(q) && on_dial(p)));
        for c in [
            Q::new(1, 100),
            Q::new(-1, 100),
            Q::new(1, 1000),
            Q::new(-1, 1000),
        ] {
            for family in [Forward, Reciprocal] {
                bracket(x, error, family, c);
            }
        }
    }
    assert_eq!(
        collision([Q::new(11, 8), Q::new(33, 8)]).0,
        Q::new(45368403, 7712320)
    );
    // Next to the pole boundary only second resets up to about 1.9 collide.
    let edge = Q::new(4, 3);
    let (q, p) = collision([edge, Q::new(19, 10)]);
    assert!(on_dial(q) && on_dial(p));
    let (q, p) = collision([edge, int(2)]);
    assert!(!(on_dial(q) && on_dial(p)));

    // A lower first reset helps in both models, and the far absolute limit
    // bounds every finite second reset.
    let grid = [
        edge,
        Q::new(11, 8),
        Q::new(3, 2),
        int(2),
        int(3),
        Q::new(33, 8),
        int(5),
        int(8),
    ];
    for error in [Absolute, Relative] {
        for (i, &x1) in grid.iter().enumerate() {
            for &x2 in &grid[i + 1..] {
                for &x0 in &grid[..i] {
                    assert!(resolution([x0, x2], error) > resolution([x1, x2], error));
                }
                if error == Absolute {
                    assert!(resolution([x1, x2], error) < far(x1));
                }
            }
            if i > 0 {
                assert!(far(grid[i - 1]) > far(x1));
            }
        }
    }
    assert_eq!(far(edge), Q::new(155, 2184));

    // SLOPE is a positive multiple of the degree-8 slope numerator (nine
    // points fix it), has one root above 1 (one sign change after x → x + 1),
    // that root lies in (4.124, 4.125), and no rational candidate is a root.
    let ratio = |n: i128| slope_numerator(int(n)) / int(scaled(&SLOPE, n, 1));
    let lambda = ratio(2);
    assert!(lambda > int(0));
    for n in 3..=10 {
        assert_eq!(ratio(n), lambda);
    }
    let signs: Vec<i128> = shifted(&SLOPE)
        .into_iter()
        .filter(|&c| c != 0)
        .map(i128::signum)
        .collect();
    assert_eq!(signs.windows(2).filter(|w| w[0] != w[1]).count(), 1);
    assert!(scaled(&SLOPE, 4124, 1000) > 0 && scaled(&SLOPE, 4125, 1000) < 0);
    for n in divisors(2480) {
        for d in divisors(1395) {
            assert!(scaled(&SLOPE, n, d) != 0 && scaled(&SLOPE, -n, d) != 0);
        }
    }

    // Worst-case floating readings: each stand-in names a forward charge at
    // 1.1 times its threshold and refuses at 0.9 times; (2, 3) refuses at 1.1.
    for (x, error) in [cases()[1], cases()[3]] {
        let both = vec![Forward, Reciprocal];
        assert_eq!(refusal(x, error, 1e-6, 0.9), [both.clone(), both.clone()]);
        assert_eq!(refusal(x, error, 1e-6, 1.1), [vec![Forward], both]);
    }
    decide();
}

pub(super) fn print() {
    check();
    finite_grid();
    println!("error      resets       resolution D   smallest named charge 2e/D");
    let names = ["2, 3", "11/8, 100", "2, 3", "11/8, 33/8"];
    for ((x, error), name) in cases().into_iter().zip(names) {
        let d = resolution(x, error).f64();
        println!(
            "{:<10} {name:<12} {d:<14.6} {:.2} e",
            format!("{error:?}"),
            2.0 / d
        );
    }
    let sup = Q::new(155, 2184).f64();
    println!(
        "absolute supremum 155/2184 = {sup:.6} as the resets approach 4/3 and infinity: {:.2} e",
        2.0 / sup
    );
    let peak = resolution([Q::new(4, 3), Q::new(1031, 250)], Relative).f64();
    println!(
        "relative supremum {peak:.6} as the resets approach 4/3 and {:.5}: {:.2} e",
        best_second(),
        2.0 / peak
    );
    println!(
        "worst-case floating readings, e = 1e-6: each stand-in names forward 1.1 x 2e/D \
         and refuses 0.9 x 2e/D; resets 2 and 3 refuse 1.1 x the stand-in's 2e/D"
    );
    println!(
        "one reading in hand: decline when it names the family; take a second reset only if \
         the pair cannot collide on the dial; from 3/2 the reset 8/5 collides and 2 does not"
    );
    println!(
        "finite grid |charge| >= 1/8, certified allowances:\n\
         absolute: (11/8, 8) in (0.00323090, 0.00323100]\n\
         relative: (11/8, 33/8) in (0.00102951, 0.00102954]"
    );
}

#[cfg(test)]
mod tests {
    #[test]
    fn two_resets_name_charges_down_to_the_first_order_threshold() {
        super::check();
    }

    #[test]
    fn eighth_grid_winners_separate_every_competing_charge() {
        super::finite_grid();
    }
}
