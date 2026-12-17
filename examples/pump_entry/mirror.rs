use morph::{
    cubic::{CubicStep, Orientation::Reciprocal},
    experimental::pump::{tick, tick_at},
};

// Positive p names the growing mirror station; the dial charge is q = −p.
fn command(p: f64) -> CubicStep {
    CubicStep::new(-p, Reciprocal).unwrap()
}

// A_q(x) = offset + scale*x carries the forward law at Q to the other
// family at q. Q can exceed the bounded dial even when q is a named charge.
pub(super) fn chart(q: f64) -> (f64, f64, f64) {
    let offset = -q / 3.0;
    let scale = (1.0 + 2.0 * offset.powi(3)).cbrt();
    (offset, scale, 3.0 * (offset / scale).powi(2))
}

fn affine_control(z: f64, p: f64) -> f64 {
    let (offset, scale, charge) = chart(-p);
    offset + scale * tick((z - offset) / scale, charge).unwrap()
}

fn close(actual: f64, expected: f64) {
    assert!((actual - expected).abs() < 1e-12, "{actual} != {expected}");
}

#[test]
fn shared_landing_is_not_a_shared_refusal() {
    for (x, q) in [(-1.0, 2.0), (-2.0, 0.75), (1.0, 0.0), (-0.5, 0.75)] {
        let forward = tick(x, q);
        let mirror = tick_at(x, command(-q));
        assert_eq!(forward, mirror);
        if q == 0.0 {
            assert_eq!(forward, Some(x));
        } else if x == -0.5 {
            assert_eq!(forward, None);
        } else {
            close(forward.unwrap(), x * x / (2.0 * x + 1.0));
        }
        println!("x={x}, q={q}: forward {forward:?}, reciprocal {mirror:?}");
    }
}

#[test]
fn three_starts_reach_the_same_supergolden_landing() {
    let step = command(1.0);
    let starts = morph::experimental::pump::earlier_at(2.0, step).map(Option::unwrap);
    let gap = 33.0_f64.sqrt();
    let roots = [(5.0 - gap) / 4.0, 1.0, (5.0 + gap) / 4.0];
    for (x, expected) in starts.into_iter().zip(roots) {
        close(x, expected);
        close(tick_at(x, step).unwrap(), 2.0);
    }
    println!("q=-1: {starts:?} all land at 2");
}

#[cfg_attr(test, test)]
fn prescaled_orbits() {
    use morph::cubic::Orientation::Forward;

    for q in [-2.0, -1.0, 0.0, 1.0, 2.0] {
        let (offset, scale, reduced) = chart(q);
        let mut z = 2.0;
        let mut x = (z - offset) / scale;
        for _ in 0..6 {
            x = tick(x, reduced).unwrap();
            z = tick_at(z, command(-q)).unwrap();
            close(z, offset + scale * x);
        }
        let forward = CubicStep::new(q, Forward).unwrap();
        let r = forward.scale().factor().unwrap();
        let t = r.powi(3);
        for u in [-0.0625, 0.0625] {
            let v = 1.0 + u;
            let err_f = tick_at(r * v, forward).unwrap() / r - 1.0;
            let err_r = r * tick_at(v / r, command(-q)).unwrap() - 1.0;
            close(
                err_f,
                u * u * t * (3.0 + 2.0 * u) / (3.0 * t * v * v - t + 1.0),
            );
            close(
                err_r,
                u * u * (t + 2.0 + 2.0 * u) / (v * (2.0 * t + 1.0 + 3.0 * u)),
            );
        }
    }
    assert!(CubicStep::new(chart(2.0).2, Forward).is_none());

    let partner = |q: f64| -q / (1.0 - 4.0 * q.powi(3) / 27.0).cbrt();
    let edge = 6.0 / 59.0_f64.cbrt();
    let paired_edge = partner(edge);
    close(paired_edge, -2.0);
    assert!(partner(edge + 1e-5) < -2.0);
    println!("reciprocal pairing edge {edge:.9} maps to {paired_edge:.9}");
    let q = 1.0;
    let other = partner(q);
    let k = -other / q;
    let between = |z| k * (z + 2.0 * q / 3.0);
    close(partner(other), q);
    close(between(0.0), -2.0 * other / 3.0);
    close(between(-2.0 * q / 3.0), 0.0);
    let mut z = -2.0;
    let mut paired = between(z);
    for _ in 0..4 {
        z = tick_at(z, command(-q)).unwrap();
        paired = tick_at(paired, command(-other)).unwrap();
        close(paired, between(z));
    }

    // Switch at physical state z=2, after the q=-1 tick from unity.
    let z = tick_at(1.0, command(1.0)).unwrap();
    let native = tick_at(z, command(2.0)).unwrap();
    close(affine_control(z, 2.0), native);
    let (b1, h1, _) = chart(-1.0);
    let (b2, h2, q2) = chart(-2.0);
    let stale = b2 + h2 * tick((z - b1) / h1, q2).unwrap();
    assert!((stale - native).abs() > 0.01);
    println!(
        "paired reciprocal charges {q} and {other:.9}: four signed ticks agree after the affine change"
    );
}

// A reset-free pair: the second family receives the first family's landing.
#[cfg_attr(test, test)]
fn serial_returns() {
    use morph::cubic::Orientation::Forward;

    let a = (15.0_f64.sqrt() - 1.0) / 2.0;
    let (mut lo, mut hi) = (1.4, 1.43);
    for _ in 0..52 {
        let b = (lo + hi) / 2.0;
        if ((4.0 * b - 4.0) * b - 1.0) * b - 2.0 < 0.0 {
            lo = b;
        } else {
            hi = b;
        }
    }
    let b = (lo + hi) / 2.0;
    for (order, q, midpoint) in [
        ([Forward, Reciprocal], 3.0 - 3.0 / a, a),
        ([Reciprocal, Forward], 3.0 * (1.0 - b) / (2.0 * b - 1.0), b),
    ] {
        let pair = |start, charge| {
            let [first, second] = order.map(|family| CubicStep::new(charge, family).unwrap());
            let mid = tick_at(start, first)?;
            Some((mid, tick_at(mid, second)?))
        };
        assert_eq!(pair(1.0, 0.0), Some((1.0, 1.0)));
        let mut state = 1.0;
        for _ in 0..8 {
            let (mid, end) = pair(state, q).unwrap();
            close(mid, midpoint);
            close(end, 1.0);
            state = end;
        }
        for offset in [-0.001, 0.001] {
            assert!((pair(1.0, q + offset).unwrap().1 - 1.0).abs() > 1e-5);
        }
        // The identity would preserve this perturbation, not reverse it.
        assert!(pair(1.0001, q).unwrap().1 < 1.0);
        if order[0] == Reciprocal {
            assert_eq!(pair(1.0, -1.5), None);
        }
        println!("{order:?}, q={q:.9}: 1 -> {midpoint:.9} -> {state:.9}");
    }
}

pub(super) fn print() {
    println!(
        "held command     station       direct Newton   reciprocal of forward tick (start z=2)"
    );
    for (p, name) in [(1.0, "supergolden"), (2.0, "supersilver")] {
        let station = command(p);
        let rest = station.scale().factor().unwrap();
        assert_eq!(tick_at(0.0, station), None);
        assert_eq!(tick_at(2.0 * p / 3.0, station), None);
        let (mut z, mut x) = (2.0, 0.5);
        for _ in 0..12 {
            let next = tick_at(z, station).unwrap();
            close(next, affine_control(z, p));
            z = next;
            x = tick(x, -p).unwrap();
        }
        close(z, rest);
        close(1.0 / x, rest);
        println!("p={p} {name:11}  {rest:.9}   {z:.9}     {:.9}", 1.0 / x);
    }

    // At the supersilver turning value both central inverse branches meet.
    // Below it, all three starts are distinct and replay to the same landing.
    let supersilver = command(2.0);
    let b = -19.0 / 36.0;
    close(tick_at(2.0 / 3.0, supersilver).unwrap(), b);
    close(tick_at(b, supersilver).unwrap(), 3473.0 / 68742.0);
    let gap = 17.0_f64.sqrt();
    for start in [(-3.0 - gap) / 4.0, (-3.0 + gap) / 4.0, 1.0] {
        close(tick_at(start, supersilver).unwrap(), -1.0);
    }

    println!("two commands from unity       direct Newton          reciprocal of forward tick");
    for (commands, expected_z, expected_read) in [
        ([1.0, 2.0], [2.0, 9.0 / 4.0], [4.0 / 3.0, 2.0]),
        ([2.0, 1.0], [-1.0, -2.0 / 5.0], [5.0 / 3.0, 260.0 / 179.0]),
    ] {
        let (mut z, mut x) = (1.0, 1.0);
        for (i, p) in commands.into_iter().enumerate() {
            let next = tick_at(z, command(p)).unwrap();
            close(next, affine_control(z, p));
            z = next;
            x = tick(x, -p).unwrap();
            close(z, expected_z[i]);
            close(1.0 / x, expected_read[i]);
            println!(
                "{commands:?} tick {}:          {z:13.9}          {:13.9}",
                i + 1,
                1.0 / x
            );
        }
    }

    // Exercise both next commands at each reachable state, not just a held rest.
    let mut lowest = f64::INFINITY;
    for word in 0_u8..=255 {
        let mut z = tick_at(1.0, command(1.0)).unwrap();
        for bit in 0..8 {
            let p = 1.0 + f64::from((word >> bit) & 1);
            let next = tick_at(z, command(p)).unwrap();
            close(next, affine_control(z, p));
            assert!(next > 4.0 / 3.0);
            lowest = lowest.min(next);
            z = next;
        }
    }
    println!(
        "after one supergolden tick: all 256 eight-command drives stay above 4/3 (minimum {lowest:.9})"
    );
    serial_returns();
    prescaled_orbits();
}

// Keep the carried states distinct; only the initial encounter starts reciprocal.
pub(super) fn drive([x, z]: [f64; 2], q: f64) -> [Option<f64>; 2] {
    [
        tick_at(
            x,
            CubicStep::new(q, morph::cubic::Orientation::Forward).unwrap(),
        ),
        tick_at(z, CubicStep::new(q, Reciprocal).unwrap()),
    ]
}

// Two independent resets: equal products, opposite routing choices.
pub(super) fn swapped() -> [[f64; 2]; 2] {
    [1.0, -0.75].map(|q| drive([1.0; 2], q).map(Option::unwrap))
}

pub(super) fn encounter() {
    let pair = |states, q| drive(states, q).map(Option::unwrap);
    let product = |[a, b]: [f64; 2]| a * b;
    for (q, expected) in [(2.0, 15.0 / 7.0), (-2.0, -3.0 / 5.0)] {
        let out = pair([1.0; 2], q);
        close(product(out), expected);
        println!("from unity q={q:+}: {out:?}, product {:.6}", product(out));
    }
    assert_eq!(drive([0.5, 2.0], 0.75)[0], None); // forward pole
    assert_eq!(drive([1.0; 2], -1.5)[1], None); // reciprocal pole
    for x in [-2.0_f64, -1.0, -0.5, 0.5, 1.0, 2.0] {
        for q in [-2.0, -1.0, 0.0, 1.0, 2.0] {
            let p = product(pair([x, x.recip()], q));
            let denominator = x * (3.0 * x * x - q) * (3.0 + 2.0 * q * x);
            let residual = x.powi(3) - q * x - 1.0;
            close((p - 1.0) * denominator, 2.0 * residual.powi(2));
        }
    }

    // The factorization, not binary64 equality, makes all three exact fixed pairs.
    let phi = (1.0 + 5.0_f64.sqrt()) / 2.0;
    for x in [phi, -1.0, -phi.recip()] {
        let [a, b] = pair([x, x.recip()], 2.0);
        close(a, x);
        close(b, x.recip());
        close(a * b, 1.0);
    }
    println!("q=+2: three signed fixed pairs, one product");
    for x in [2.0_f64, 0.5] {
        let [a, b] = pair([x, x.recip()], 0.0);
        close(a * b, 85.0 / 36.0);
        close(a - b, (x - x.recip()) * (2.0 - x - x.recip()) / 3.0);
        assert_eq!(a < b, x > 1.0);
    }

    let [left, right] = swapped();
    assert_eq!(left, [1.5, 0.8]);
    assert_eq!(right, [left[1], left[0]]);
    close(product(left), 6.0 / 5.0);
    println!("q=1 gives {left:?}; q=-3/4 gives {right:?}");
    close(product(pair(left, 0.0)), product(pair(right, 0.0)));
    let (p, other) = (product(pair(left, 1.0)), product(pair(right, 1.0)));
    close(p, 10323.0 / 10120.0);
    close(other, 88.0 / 39.0);
    println!("same 6/5 product, swapped ports; carry both and apply q=+1: {p:.6} vs {other:.6}");
}

#[cfg(test)]
mod bracket {
    use super::*;
    use morph::cubic::Orientation::Forward;

    #[test]
    fn exact_landings_bound_each_positive_root() {
        // x=t/4, q=k/4. Keep N(x)=n/d unreduced; d>0 on entry.
        for k in -8_i64..=8 {
            for t in 1_i64..=16 {
                for (family, n, d) in [
                    (Forward, 2 * t.pow(3) + 64, 4 * (3 * t * t - 4 * k)),
                    (
                        Reciprocal,
                        2 * t.pow(3) + k * t * t + 64,
                        4 * t * (3 * t + 2 * k),
                    ),
                ] {
                    let command = CubicStep::new(k as f64 / 4.0, family).unwrap();
                    let next = tick_at(t as f64 / 4.0, command);
                    if d == 0 {
                        assert_eq!(next, None);
                        continue;
                    }
                    if d < 0 {
                        continue; // outside the theorem
                    }
                    close(next.unwrap(), n as f64 / d as f64);
                    // Sign of the residual after clearing 4*d³.
                    let term = match family {
                        Forward => -k * n * d * d,
                        Reciprocal => k * n * n * d,
                    };
                    let residual = 4 * (n.pow(3) - d.pow(3)) + term;
                    assert!(n > 0 && residual >= 0);
                    assert_eq!(residual == 0, n * 4 == t * d);
                }
            }
        }
    }

    #[test]
    fn native_ticks_close_a_two_sided_bracket() {
        let tol = 16.0 * f64::EPSILON;
        for q in [-2.0, -1.0, 1.0, 2.0] {
            let f = CubicStep::new(q, Forward).unwrap();
            let g = CubicStep::new(q, Reciprocal).unwrap();
            let (mut x, mut z) = (1.0, if q < 0.0 { 2.5 } else { 1.0 });
            for k in 1..=8 {
                let (u, v) = (tick_at(x, f).unwrap(), tick_at(z, g).unwrap());
                assert!(u * v >= 1.0 - tol);
                if k > 1 {
                    assert!(u <= x * (1.0 + tol) && v <= z * (1.0 + tol));
                    assert!(u * v <= (x * z) * (1.0 + tol));
                }
                if q > 0.0 && k <= 2 {
                    let (lower, upper) = match (q, k) {
                        (1.0, 1) => (5.0 / 4.0, 3.0 / 2.0),
                        (1.0, 2) => (440.0 / 333.0, 31.0 / 23.0),
                        (2.0, 1) => (7.0 / 5.0, 3.0),
                        _ => (1505.0 / 943.0, 11.0 / 5.0),
                    };
                    close(1.0 / v, lower);
                    close(u, upper);
                }
                (x, z) = (u, v);
            }
            assert!((x * z - 1.0).abs() <= tol);
        }
    }
}
