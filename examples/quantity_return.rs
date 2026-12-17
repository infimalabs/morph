//! Do individual cubic scale actions survive whole-unit rounding in both directions?
#[path = "quantity_return/centered.rs"]
mod centered;
use morph::{
    LogScale,
    cubic::{CubicStep, Orientation},
};
use std::cmp::Ordering;

const BOUND: u64 = 4096;

// q4 is four times the charge. On this grid a,b <= 2*(3*BOUND)+1,
// so the integer tests against both half-unit boundaries fit i64.
fn compare(a: i64, b: i64, q4: i64, direction: Orientation) -> Ordering {
    let constant = 4 * (a * a * a - b * b * b);
    let residual = match direction {
        Orientation::Forward => constant - q4 * a * b * b,
        Orientation::Reciprocal => constant + q4 * a * a * b,
    };
    residual.cmp(&0)
}

fn other(direction: Orientation) -> Orientation {
    match direction {
        Orientation::Forward => Orientation::Reciprocal,
        Orientation::Reciprocal => Orientation::Forward,
    }
}

fn rounded(n: u64, scale: LogScale, q: i64, direction: Orientation) -> u64 {
    let k = scale.apply(n as f64).unwrap().round_ties_even() as u64;
    if n == 0 {
        assert_eq!(k, 0);
        return k;
    }
    // The unique positive root must lie between (k-1/2)/n and (k+1/2)/n.
    let denominator = 2 * n as i64;
    let even = k.is_multiple_of(2);
    let above = compare(2 * k as i64 + 1, denominator, q, direction);
    assert!(above.is_gt() || (even && above.is_eq()));
    if k > 0 {
        let below = compare(2 * k as i64 - 1, denominator, q, direction);
        assert!(below.is_lt() || (even && below.is_eq()));
    }
    k
}

fn quarter_trip(n: u64, q: i64, direction: Orientation, scale: LogScale) -> (u64, u64) {
    let middle = rounded(n, scale, q, direction);
    let end = rounded(middle, scale.inverse(), q, other(direction));
    (middle, end)
}

fn trip(n: u64, q: i64, direction: Orientation, scale: LogScale) -> (u64, u64) {
    quarter_trip(n, 4 * q, direction, scale)
}

fn dial() {
    let critical = (27.0_f64 / 4.0).cbrt();
    println!(
        "critical charge cbrt(27/4) = {critical:.9}; on dial q/4: {:.9}",
        critical / 4.0
    );
    for q4 in [-8_i64, -4, -2, -1, 0, 1, 2, 4, 8] {
        let q = q4 as f64 / 4.0;
        // Scale the roots by four to clear the quarter charge.
        let disc = morph::cubic::discriminant([-64, -4 * q4, 0]).unwrap();
        let roots = if disc > 0 { 3 } else { 1 };
        let returns = [Orientation::Forward, Orientation::Reciprocal].map(|d| {
            let scale = CubicStep::new(q, d).unwrap().scale();
            (1..=BOUND)
                .filter(|&n| quarter_trip(n, q4, d, scale).1 == n)
                .count()
        });
        println!(
            "charge {q:5.2} distinct real roots {roots} exact returns forward/reciprocal {returns:?} of {BOUND}"
        );
    }
}

// Each edge returns two whole counts through an expanding station. An edge
// may also exchange the channel names. On these counts its inverse is itself.
fn triangle() {
    let start = [1, 2];
    let direction = Orientation::Forward;
    let scale = CubicStep::new(2.0, direction).unwrap().scale();
    let edge = |counts: [u64; 2], swap| {
        let mut next = counts.map(|n| trip(n, 2, direction, scale).1);
        if swap {
            next.swap(0, 1);
        }
        next
    };
    for swap_last in [false, true] {
        let mut counts = start;
        for swap in [false, false, swap_last] {
            let next = edge(counts, swap);
            assert_eq!(edge(next, swap), counts);
            counts = next;
        }
        println!(
            "three-edge loop, last swap {swap_last}: {start:?} -> {counts:?}; total {}, first channel {}",
            counts.iter().sum::<u64>(),
            counts[0]
        );
    }
}

fn main() {
    match std::env::args().nth(1).as_deref() {
        Some("--centered") => {
            centered::print();
            dial();
            return;
        }
        Some("--future") => return centered::future::print(),
        None => (),
        Some(arg) => panic!("unknown quantity_return argument: {arg}"),
    }
    let mut last_any = 0;
    let (mut one, mut kib, mut action) = ([0; 9], [0; 9], 0);
    println!("count domain 1..={BOUND}, nearest-even on both legs; None means no such count");
    println!("charge direction   returned failures last-fail suffix-from");
    for q in -2..=2 {
        for direction in [Orientation::Forward, Orientation::Reciprocal] {
            if q == 0 && direction == Orientation::Reciprocal {
                continue;
            }
            let scale = CubicStep::new(q as f64, direction).unwrap().scale();
            let mut failed = 0;
            let mut last = 0;
            for n in 1..=BOUND {
                let end = trip(n, q, direction, scale).1;
                match n {
                    1 => one[action] = end,
                    1024 => kib[action] = end,
                    _ => (),
                }
                if end != n {
                    failed += 1;
                    last = n;
                }
            }
            last_any = last_any.max(last);
            println!(
                "{q:>6} {direction:?} {:>8} {failed:>8} {:?} {:?}",
                BOUND - failed,
                (last != 0).then_some(last),
                (last < BOUND).then_some(last + 1),
            );
            action += 1;
        }
    }
    println!(
        "all-nine finite suffix starts at {:?}",
        (last_any < BOUND).then_some(last_any + 1)
    );
    println!("1 byte and 1 KiB have the same numeric returns: {one:?}");
    println!("represent that 1 KiB as 1024 bytes instead: {kib:?}");
    triangle();
}

#[test]
fn inverse_golden_loses_one_but_recovers_two() {
    // 1/phi = .618...; 2/phi = 1.236... . Both round to one, then phi rounds to two.
    let direction = Orientation::Reciprocal;
    let scale = CubicStep::new(2.0, direction).unwrap().scale();
    assert_eq!(trip(0, 2, direction, scale), (0, 0));
    assert_eq!(trip(1, 2, direction, scale), (1, 2));
    assert_eq!(trip(2, 2, direction, scale), (1, 2));
}
