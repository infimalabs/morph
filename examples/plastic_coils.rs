//! Why the plastic pair of turns draws coils on a curved chart.
//!
//! Every quantity is read from `morph::turn::plastic` and `morph::turn::golden`
//! themselves: a position's signed distance from the nearest whole turn is the
//! position read as `i64` over `2^64`. `docs/math/plastic/coils.md` states and
//! proves what the tests below replay.
use morph::turn::{golden, plastic};

/// `2^64`, the number of positions in one whole turn.
const TURN: f64 = 18_446_744_073_709_551_616.0;

/// Signed distance of a position from the nearest whole turn, in turns.
fn signed(position: u64) -> f64 {
    position.cast_signed() as f64 / TURN
}

/// The miss of a count: `(q/rho, q/rho^2)` less the nearest whole pair.
fn miss(count: u64) -> [f64; 2] {
    let (across, up) = plastic(count);
    [signed(across), signed(up)]
}

/// The golden turn laid against arrival order among `dots` dots: a count
/// moves `count/dots` along the arrivals and its signed golden miss round.
fn golden_offset(count: u64, dots: u64) -> [f64; 2] {
    [count as f64 / dots as f64, signed(golden(count))]
}

/// The Padovan numbers `P(0) = P(1) = P(2) = 1`, `P(n+3) = P(n+1) + P(n)`,
/// through the first one past `last`.
fn padovan(last: u64) -> Vec<u64> {
    let mut p = vec![1, 1, 1];
    while p[p.len() - 1] <= last {
        let n = p.len();
        p.push(p[n - 2] + p[n - 3]);
    }
    p
}

#[derive(Clone, Copy, Debug)]
struct C(f64, f64);

impl C {
    fn mul(self, o: C) -> C {
        C(self.0 * o.0 - self.1 * o.1, self.0 * o.1 + self.1 * o.0)
    }
    fn div(self, o: C) -> C {
        let n = o.0 * o.0 + o.1 * o.1;
        C(
            (self.0 * o.0 + self.1 * o.1) / n,
            (self.1 * o.0 - self.0 * o.1) / n,
        )
    }
    fn sub(self, o: C) -> C {
        C(self.0 - o.0, self.1 - o.1)
    }
    fn abs(self) -> f64 {
        self.0.hypot(self.1)
    }
    fn pow(self, n: usize) -> C {
        (0..n).fold(C(1.0, 0.0), |z, _| z.mul(self))
    }
}

/// The plastic ratio and the complex root `w` of `x^3 - x - 1` in the upper
/// half plane: `x^2 + rho x + 1/rho` is the quotient by `x - rho`.
fn roots() -> (f64, C) {
    let mut rho = 1.3_f64;
    for _ in 0..8 {
        rho -= (rho * rho * rho - rho - 1.0) / (3.0 * rho * rho - 1.0);
    }
    (rho, C(-rho / 2.0, (4.0 / rho - rho * rho).sqrt() / 2.0))
}

/// The closed form. `B = w^4/(3w^2 - 1)` is the coefficient of `w^n` in
/// `P(n)`, and `c_j = rho^-j - w^-j`. The miss of `P(n)` is
/// `2 Re(B w^n c_j)`, that is `M (Re B w^n, Im B w^n)` with the real matrix
/// `M = 2 [[Re c1, -Im c1], [Re c2, -Im c2]]`.
struct Screw {
    rho: f64,
    w: C,
    b: C,
    m: [[f64; 2]; 2],
}

impl Screw {
    fn new() -> Self {
        let (rho, w) = roots();
        let w2 = w.mul(w);
        let b = w2.mul(w2).div(C(3.0 * w2.0 - 1.0, 3.0 * w2.1));
        let c1 = C(1.0 / rho, 0.0).sub(C(1.0, 0.0).div(w));
        let c2 = C(1.0 / (rho * rho), 0.0).sub(C(1.0, 0.0).div(w2));
        let m = [[2.0 * c1.0, -2.0 * c1.1], [2.0 * c2.0, -2.0 * c2.1]];
        Self { rho, w, b, m }
    }

    /// The miss of `P(n)` by the closed form.
    fn miss(&self, n: usize) -> [f64; 2] {
        let z = self.b.mul(self.w.pow(n));
        [
            self.m[0][0] * z.0 + self.m[0][1] * z.1,
            self.m[1][0] * z.0 + self.m[1][1] * z.1,
        ]
    }

    /// The point `z` of the plane with `M (Re z, Im z) = e`.
    fn unmix(&self, e: [f64; 2]) -> C {
        let [[a, b], [c, d]] = self.m;
        let det = a * d - b * c;
        C((d * e[0] - b * e[1]) / det, (a * e[1] - c * e[0]) / det)
    }

    /// The squared semi-axes of the ellipse `M` makes of the unit circle,
    /// least first: the eigenvalues of `M^T M`.
    fn axes(&self) -> [f64; 2] {
        let [[a, b], [c, d]] = self.m;
        let (p, q, r) = (a * a + c * c, a * b + c * d, b * b + d * d);
        let half = ((p - r) * (p - r) / 4.0 + q * q).sqrt();
        [(p + r) / 2.0 - half, (p + r) / 2.0 + half]
    }

    /// The limits of `P(n) |e|^2`: the roots of
    /// `x^2 - (4/23)(rho^2 + 4 rho - 2) x + 4/23`.
    fn limits(&self) -> [f64; 2] {
        let rho = self.rho;
        let sum = 4.0 / 23.0 * (rho * rho + 4.0 * rho - 2.0);
        let half = (sum * sum / 4.0 - 4.0 / 23.0).sqrt();
        [sum / 2.0 - half, sum / 2.0 + half]
    }
}

/// Row gap over dot gap. Among the counts that at least half of `dots` dots
/// repeat, `1..=dots/2`, take the shortest offset under `stretch` and the
/// shortest offset not parallel to it. They span a lattice; its rows run along
/// its shortest vector, and the measure is the gap between rows over the gap
/// between dots in a row, `area / shortest^2`. A square lattice gives 1 and a
/// hexagonal one `sqrt(3)/2`.
fn stringiness(dots: u64, stretch: f64, offset: impl Fn(u64) -> [f64; 2]) -> f64 {
    let s = stretch.sqrt();
    let mut v: Vec<[f64; 2]> = (1..=dots / 2)
        .map(|q| {
            let e = offset(q);
            [s * e[0], e[1] / s]
        })
        .collect();
    let norm = |v: [f64; 2]| v[0] * v[0] + v[1] * v[1];
    let cross = |a: [f64; 2], b: [f64; 2]| a[0] * b[1] - a[1] * b[0];
    v.sort_by(|a, b| norm(*a).total_cmp(&norm(*b)));
    let mut a = v[0];
    let mut b = *v[1..]
        .iter()
        .find(|b| cross(a, **b) != 0.0)
        .expect("two offsets are never parallel");
    // Gauss reduction: `a` becomes the lattice's shortest vector.
    loop {
        if norm(b) < norm(a) {
            (a, b) = (b, a);
        }
        let k = ((a[0] * b[0] + a[1] * b[1]) / norm(a)).round();
        let next = [b[0] - k * a[0], b[1] - k * a[1]];
        if norm(next) >= norm(a) {
            return cross(a, next).abs() / norm(a);
        }
        b = next;
    }
}

fn main() {
    let screw = Screw::new();
    let p = padovan(3329);
    println!("count  miss across  miss up      q|e|^2   q|e1 e2|  closed form  turn by w");
    for n in 6..=30 {
        let (q, e) = (p[n], miss(p[n]));
        let closed = screw.miss(n);
        let off = (closed[0] - e[0]).abs().max((closed[1] - e[1]).abs());
        let z = screw.unmix(e);
        let turned = screw.unmix(miss(p[n + 1])).sub(screw.w.mul(z)).abs() / z.abs();
        let len2 = e[0] * e[0] + e[1] * e[1];
        println!(
            "{q:>5}  {:>+11.8}  {:>+11.8}  {:.5}  {:.5}  {off:>11.1e}  {turned:>9.1e}",
            e[0],
            e[1],
            q as f64 * len2,
            q as f64 * (e[0] * e[1]).abs()
        );
    }
    let [low, high] = screw.limits();
    let [minor, major] = screw.axes();
    println!(
        "limits of q|e|^2: {low:.6} and {high:.6}; their ratio {:.6} is the squared axis ratio {:.6}",
        high / low,
        major / minor
    );
    println!("stringiness: dots  plastic square  plastic pi  golden square  golden pi");
    for dots in [1000, 3000, 10000] {
        let golden_at = |q| golden_offset(q, dots);
        println!(
            "{dots:>17}  {:>14.3}  {:>10.3}  {:>13.3}  {:>9.3}",
            stringiness(dots, 1.0, miss),
            stringiness(dots, core::f64::consts::PI, miss),
            stringiness(dots, 1.0, golden_at),
            stringiness(dots, core::f64::consts::PI, golden_at)
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use core::f64::consts::PI;

    /// Indices `n` of the Padovan counts 4 through 3329: `P(6) = 4`,
    /// `P(30) = 3329`.
    const RANGE: core::ops::RangeInclusive<usize> = 6..=30;

    #[test]
    fn padovan_misses_follow_the_rule_and_turn_by_the_complex_root() {
        let screw = Screw::new();
        let p = padovan(3329);
        assert_eq!((p[6], p[30]), (4, 3329));
        for n in RANGE {
            let e = miss(p[n]);
            // The nearest whole pair is (P(n-1), P(n-2)), and the miss is
            // the closed form.
            let q = p[n] as f64;
            assert!((q / screw.rho - p[n - 1] as f64 - e[0]).abs() < 1e-12);
            let rho2 = screw.rho * screw.rho;
            assert!((q / rho2 - p[n - 2] as f64 - e[1]).abs() < 1e-12);
            let closed = screw.miss(n);
            assert!((closed[0] - e[0]).abs() < 1e-12 && (closed[1] - e[1]).abs() < 1e-12);
            if n + 3 <= *RANGE.end() {
                // e(n+3) = e(n+1) + e(n), exactly in positions.
                let at = |k: usize| plastic(p[k]);
                let (a, b, c) = (at(n + 3), at(n + 1), at(n));
                assert_eq!(a.0, b.0.wrapping_add(c.0));
                assert_eq!(a.1, b.1.wrapping_add(c.1));
            }
            if n < *RANGE.end() {
                // One count on, the point behind the miss is turned by w:
                // by arg w and shrunk by |w| = rho^(-1/2).
                let (z, next) = (screw.unmix(e), screw.unmix(miss(p[n + 1])));
                assert!(next.sub(screw.w.mul(z)).abs() < 1e-9 * z.abs(), "n = {n}");
            }
        }
        let turn = screw.w.1.atan2(screw.w.0).to_degrees();
        assert!((turn - 139.671_923_191_73).abs() < 1e-9);
        assert!((screw.w.abs() - screw.rho.powf(-0.5)).abs() < 1e-15);
        assert!((turn.to_radians().cos() + screw.rho.powf(1.5) / 2.0).abs() < 1e-15);
    }

    #[test]
    fn every_new_shortest_miss_below_3000_is_a_padovan_count() {
        let p = padovan(3000);
        let mut best = f64::INFINITY;
        let mut records = Vec::new();
        for q in 1..3000 {
            let e = miss(q);
            let len = e[0].hypot(e[1]);
            if len < best {
                best = len;
                records.push(q);
            }
        }
        assert_eq!(
            records,
            [
                1, 3, 4, 5, 9, 12, 16, 37, 49, 65, 114, 151, 200, 465, 616, 1432, 1897, 2513
            ]
        );
        assert!(records.iter().all(|q| p.contains(q)));
    }

    #[test]
    fn padovan_counts_keep_count_times_squared_miss_inside_the_ellipse_bounds() {
        let screw = Screw::new();
        let p = padovan(3329);
        let values: Vec<f64> = RANGE
            .map(|n| {
                let e = miss(p[n]);
                p[n] as f64 * (e[0] * e[0] + e[1] * e[1])
            })
            .collect();
        let least = values.iter().copied().fold(f64::INFINITY, f64::min);
        let most = values.iter().copied().fold(0.0, f64::max);
        assert!(0.30 < least && most < 0.58, "{least} {most}");
        // The limits bracket every value, and their ratio is the squared
        // axis ratio of the ellipse M makes of the circle.
        let [low, high] = screw.limits();
        assert!(low <= least && most <= high, "{low} {high}");
        assert!((low - 0.300_860_112_66).abs() < 1e-10 && (high - 0.578_052_843_03).abs() < 1e-10);
        let [minor, major] = screw.axes();
        let norm_b = screw.b.abs() * screw.b.abs();
        let a = screw.rho.powi(4) / (3.0 * screw.rho * screw.rho - 1.0);
        // A |B|^2 is the norm of A: 1/23.
        assert!((a * norm_b - 1.0 / 23.0).abs() < 1e-15);
        assert!((low - minor / 23.0).abs() < 1e-14 && (high - major / 23.0).abs() < 1e-14);
        assert!((high / low - major / minor).abs() < 1e-12);
        let [[m11, m12], [m21, m22]] = screw.m;
        assert!(((m11 * m22 - m12 * m21).abs() - 2.0 * 23_f64.sqrt()).abs() < 1e-12);
    }

    #[test]
    fn rows_stay_near_square_in_the_square_and_string_out_at_the_sphere_equator() {
        for (dots, square, equator) in [
            (1000, 1.279, 2.329),
            (3000, 1.063, 1.535),
            (10000, 0.958, 1.535),
        ] {
            let flat = stringiness(dots, 1.0, miss);
            let stretched = stringiness(dots, PI, miss);
            assert!(
                flat <= 1.35 && stretched > 1.5,
                "{dots}: {flat} {stretched}"
            );
            assert!((flat - square).abs() < 5e-4 && (stretched - equator).abs() < 5e-4);
        }
    }

    #[test]
    fn the_product_of_the_two_misses_comes_near_zero() {
        let product = |q: u64| {
            let e = miss(q);
            q as f64 * (e[0] * e[1]).abs()
        };
        assert!((product(4) - 0.0218).abs() < 1e-4 && (product(7) - 0.0221).abs() < 1e-4);
        // Measured: the record lows below 2^17.
        let mut best = f64::INFINITY;
        let mut records = Vec::new();
        for q in 1..1 << 17 {
            if product(q) < best {
                best = product(q);
                records.push(q);
            }
        }
        assert_eq!(records, [1, 4, 6458, 11333, 63760, 111891]);
        assert!(best < 1.3e-4);
    }

    #[test]
    fn finite_golden_spacing_tracks_the_ideal_floor_only_on_the_checked_range() {
        let floor = 1.0 / (1.5_f64 + 1.25_f64.sqrt()); // 1/phi^2
        let least = (1..=1_000_000_u64)
            .map(|q| q as f64 * signed(golden(q)).abs())
            .fold(f64::INFINITY, f64::min);
        assert!((least - floor).abs() < 1e-15, "{least}");
        // The finite step can return one grid tick from zero well inside
        // its period, beating the irrational floor even before a full lap.
        let q = 1_018_231_460_777_725_123;
        assert_eq!(golden(q), u64::MAX);
        assert!((q as f64) * signed(golden(q)).abs() < floor);
        for dots in [1000_u64, 3000, 10000] {
            for stretch in [0.01, 0.1, 1.0 / PI, 1.0, PI, 10.0, 100.0] {
                let s = stretch.sqrt();
                let closest = (1..dots)
                    .map(|q| {
                        let e = golden_offset(q, dots);
                        (s * e[0]).powi(2) + (e[1] / s).powi(2)
                    })
                    .fold(f64::INFINITY, f64::min);
                assert!(dots as f64 * closest >= 2.0 * floor - 1e-12);
                let rows = stringiness(dots, stretch, |q| golden_offset(q, dots));
                assert!(rows <= 1.0 / (2.0 * floor), "{dots} {stretch}: {rows}");
            }
        }
    }
}
