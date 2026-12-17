//! Worst distance *to* a representable log scale, as opposed to distance between codes.
use super::{G, GRID, P, UNIT, certify_log, exp_bounds};

// The same Taylor intervals certify these logs without trusting libm.
fn integer_log(n: u128, lo: i64) -> i64 {
    assert!(exp_bounds(lo).1 < n * GRID && exp_bounds(lo + 1).0 > n * GRID);
    lo
}

// Coefficients use log bracket midpoints; each code is displaced from its
// true position by at most 2k in midpoint units. Distance to a finite set
// changes by at most that displacement everywhere, including the endpoints.
fn measure(k: i64, a: i64, b: i64) -> (i64, i64) {
    let unit = 2 * UNIT;
    let mut points: Vec<_> = (-k..=k)
        .flat_map(|i| (-k..=k).map(move |j| i * (2 * a + 1) + j * (2 * b + 1)))
        .collect();
    points.sort_unstable();
    assert!(points[0] < -unit && *points.last().unwrap() > unit);
    let (mut gap, mut twice_radius) = (i64::MAX, 0);
    for pair in points.windows(2) {
        let (l, r) = (pair[0], pair[1]);
        gap = gap.min(r - l);
        // Max distance in this Voronoi gap occurs at its midpoint clipped
        // to [-1,1]. Entirely external gaps contribute a negative value.
        let q = (l + r).clamp(-2 * unit, 2 * unit);
        twice_radius = twice_radius.max((q - 2 * l).min(2 * r - q));
    }
    assert!(gap > 4 * k);
    (twice_radius, 2 * gap)
}

pub(super) fn quotients(mut a: i64, mut b: i64) -> Vec<i64> {
    let mut digits = Vec::new();
    let (mut prev, mut p) = (0, 1);
    while p <= 128 {
        let q = a / b;
        digits.push(q);
        (prev, p) = (p, q * p + prev);
        (a, b) = (b, a % b);
    }
    digits
}

fn sums() {
    let smooth = |mut n: u64| {
        for p in [2, 3] {
            while n.is_multiple_of(p) {
                n /= p;
            }
        }
        n == 1
    };
    let hits: Vec<_> = (1..=9).filter(|&n| smooth(n) && smooth(n + 1)).collect();
    assert_eq!(hits, [1, 2, 3, 8]);
    println!(
        "two-three: 1 + n is smooth for normalized n = {hits:?}; differences reverse the same sums"
    );
}

pub(crate) fn run() {
    certify_log(G, 2);
    certify_log(P, 3);
    for (name, a, b) in [
        ("golden-plastic", G, P),
        (
            "three-two",
            integer_log(3, 109_861_228),
            integer_log(2, 69_314_718),
        ),
    ] {
        let cf = quotients(a, b + 1);
        assert_eq!(cf, quotients(a + 1, b));
        println!("{name} log quotient CF through first numerator >128: {cf:?}");
        for k in [4_i64, 16, 64] {
            let bits = 2 * (2 * k).ilog2() + 2;
            let levels = 1_i64 << bits;
            let (radius, gap) = measure(k, a, b);
            let err = 4 * k; // reporting in units 1/(4*UNIT)
            assert!((radius - err) * (levels - 1) > 4 * UNIT);
            println!(
                "K={k} {name}: radius [{},{}], packing [{},{}] / {}; {bits}-bit log fixed point radius 1/{}",
                radius - err,
                radius + err,
                gap - 2 * err,
                gap + 2 * err,
                4 * UNIT,
                levels - 1
            );
        }
    }
    sums();
}
