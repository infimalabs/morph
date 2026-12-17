//! Lock windows: charges at which an open set of starts is captured by a
//! cycle and never approaches a rest.
use super::mirror::chart;
use morph::{
    cubic::{
        CubicStep,
        Orientation::{self, Forward, Reciprocal},
    },
    experimental::pump::{Hold, hold, tick, tick_at},
};

#[cfg(test)]
#[path = "locks_carrier.rs"]
mod carrier;

/// Interval endpoints are multiples of `1/GRID`.
const GRID: i128 = 1 << 20;

/// One rational charge `n/d` per window, its period and the inverse
/// half-width of the interval that returns inside itself.
const TRAPS: [(Orientation, i128, i128, usize, i128); 22] = [
    (Forward, 383, 500, 3, 100),
    (Forward, 481, 1000, 4, 100),
    (Forward, 31, 100, 5, 100),
    (Forward, 101, 500, 6, 100),
    (Forward, 133, 1000, 7, 100),
    (Forward, 11, 125, 8, 100),
    (Forward, 1163, 20000, 9, 1000),
    (Forward, 1931, 50000, 10, 1000),
    (Forward, 321, 12500, 11, 1000),
    (Forward, 8547, 500000, 12, 1000),
    (Reciprocal, 351, 250, 3, 100),
    (Reciprocal, -837, 500, 3, 100),
    (Reciprocal, 577, 500, 4, 100),
    (Reciprocal, -63, 50, 4, 100),
    (Reciprocal, 943, 1000, 5, 100),
    (Reciprocal, -493, 500, 5, 100),
    (Reciprocal, 77, 100, 6, 100),
    (Reciprocal, -197, 250, 6, 100),
    (Reciprocal, 627, 1000, 7, 100),
    (Reciprocal, -127, 200, 7, 100),
    (Reciprocal, 5113, 10000, 8, 1000),
    (Reciprocal, -103, 200, 8, 100),
];

/// The held law `x³ + (c₂x² + c₁x + c₀)/m` with integer coefficients.
#[derive(Clone, Copy)]
struct Law {
    m: i128,
    c2: i128,
    c1: i128,
    c0: i128,
}

impl Law {
    /// The native law of `family` at the rational charge `n/d`, `d > 0`.
    fn new(family: Orientation, n: i128, d: i128) -> Self {
        match family {
            Forward => Self {
                m: d,
                c2: 0,
                c1: -n,
                c0: -d,
            },
            Reciprocal => Self {
                m: d,
                c2: n,
                c1: 0,
                c0: -d,
            },
        }
    }

    /// `m d³ P(n/d)`.
    fn residual(self, n: i128, d: i128) -> i128 {
        self.m * n * n * n + self.c2 * n * n * d + self.c1 * n * d * d + self.c0 * d * d * d
    }

    /// `m d² P'(n/d)`: the tick's denominator, a convex quadratic whose
    /// minimum is at the inflection.
    fn slope(self, n: i128, d: i128) -> i128 {
        3 * self.m * n * n + 2 * self.c2 * n * d + self.c1 * d * d
    }

    /// The inflection `−c₂/(3m)`, the only critical point of the tick other
    /// than the rests.
    fn inflection(self) -> (i128, i128) {
        (-self.c2, 3 * self.m)
    }

    /// The exact tick from `n/d`, rounded down and up to the grid.
    fn landing(self, n: i128, d: i128) -> [i128; 2] {
        let num = 2 * self.m * n * n * n + self.c2 * n * n * d - self.c0 * d * d * d;
        let den = d * self.slope(n, d);
        let (num, den) = if den < 0 { (-num, -den) } else { (num, den) };
        [(num * GRID).div_euclid(den), -(-num * GRID).div_euclid(den)]
    }

    /// A grid interval holding the image of `[a, b]/GRID`, or `None` when the
    /// interval meets a pole or a rest, or reaches so far out that the exact
    /// landing could overflow.
    fn image(self, [a, b]: [i128; 2]) -> Option<[i128; 2]> {
        // The landing's numerator is at most a few times `2m n³ GRID`.
        let reach = (i128::MAX as f64 / (16 * self.m * GRID) as f64).cbrt() as i128;
        if a.abs().max(b.abs()) > reach {
            return None;
        }
        let (vn, vd) = self.inflection();
        let inside = a * vd < vn * GRID && vn * GRID < b * vd;
        let sign = self.slope(a, GRID).signum();
        if sign == 0
            || sign != self.slope(b, GRID).signum()
            || (sign > 0 && inside && self.slope(vn, vd) <= 0)
        {
            return None;
        }
        // The cubic is monotone between poles, so equal end signs exclude a rest.
        let rest = self.residual(a, GRID).signum();
        if rest == 0 || rest != self.residual(b, GRID).signum() {
            return None;
        }
        // The tick's derivative P P''/P'² then changes sign only at the
        // inflection, so the ends and the inflection bound the image.
        let [mut low, mut high] = self.landing(a, GRID);
        for [l, h] in [
            Some(self.landing(b, GRID)),
            inside.then(|| self.landing(vn, vd)),
        ]
        .into_iter()
        .flatten()
        {
            low = low.min(l);
            high = high.max(h);
        }
        Some([low, high])
    }

    /// Whether `period` ticks carry the interval of half-width `1/radius`
    /// around `cn/cd` strictly inside itself, avoiding poles and rests.
    fn traps(self, (cn, cd): (i128, i128), period: usize, radius: i128) -> bool {
        let start = [
            ((cn * radius - cd) * GRID).div_euclid(cd * radius),
            -(-(cn * radius + cd) * GRID).div_euclid(cd * radius),
        ];
        (0..period)
            .try_fold(start, |interval, _| self.image(interval))
            .is_some_and(|[a, b]| start[0] < a && b < start[1])
    }
}

/// What one interval orbit of the inflection decides about holding a charge.
/// The inflection is the tick's only critical point other than the rests, and
/// every attracting cycle captures a critical point, so an admitted charge has
/// no attracting cycle but the rests: no open set of starts is trapped. That
/// is not a certificate for every start, since poles and their predecessors
/// remain, and it says nothing about cost.
#[derive(Debug, PartialEq)]
enum Admission {
    /// After `ticks` interval ticks the inflection lies where the tick
    /// provably converges to an extreme rest; `0` also when the inflection is
    /// itself the pole, whose orbit leaves through the repelling fixed point
    /// at infinity.
    Admit { ticks: usize },
    /// A `period`-tick interval around the inflection returns inside itself.
    Refuse { period: usize },
    /// Neither certificate was found within the budget.
    Undecided,
}

impl Law {
    /// Whether every point of `[a, b]/GRID` converges to an extreme rest. Right
    /// of the inflection `P'` increases, so `P'(a) > 0` makes `P` increasing
    /// and convex on `[a, ∞)`; with `P` negative at the inflection the largest
    /// rest lies there, and a tick from any point lands at or beyond it and
    /// then decreases to it. The mirror region is left of the inflection with
    /// `P'(b) > 0` and `P(b) > 0`, where `P` is increasing and concave and the
    /// smallest rest lies below `b`.
    fn settles(self, [a, b]: [i128; 2]) -> bool {
        let (vn, vd) = self.inflection();
        (a * vd > vn * GRID && self.slope(a, GRID) > 0 && self.residual(vn, vd) < 0)
            || (b * vd < vn * GRID && self.slope(b, GRID) > 0 && self.residual(b, GRID) > 0)
    }

    /// Admit or refuse the charge from at most `budget` interval ticks of the
    /// inflection, with the period of a refusal read from a binary64 orbit.
    fn admit(self, budget: usize) -> Admission {
        let (vn, vd) = self.inflection();
        if self.slope(vn, vd) == 0 {
            return Admission::Admit { ticks: 0 };
        }
        let mut interval = [(vn * GRID).div_euclid(vd), -(-vn * GRID).div_euclid(vd)];
        for ticks in 0..=budget {
            if self.settles(interval) {
                return Admission::Admit { ticks };
            }
            match self.image(interval) {
                Some(next) => interval = next,
                None => break,
            }
        }
        // Read a candidate cycle from binary64 and certify a trap around its
        // point nearest the inflection, where the cycle contracts fastest.
        let [m, c2, c1, c0] = [self.m, self.c2, self.c1, self.c0].map(|c| c as f64);
        let land = |x: f64| {
            x - (m * x * x * x + c2 * x * x + c1 * x + c0) / (3.0 * m * x * x + 2.0 * c2 * x + c1)
        };
        let inflection = vn as f64 / vd as f64;
        let settled = (0..4000).fold(inflection, |x, _| land(x));
        let mut cycle = vec![settled];
        while cycle.len() <= 64 {
            let x = land(cycle[cycle.len() - 1]);
            if (x - settled).abs() < 1e-9 {
                break;
            }
            cycle.push(x);
        }
        let period = cycle.len();
        let nearest = cycle
            .into_iter()
            .min_by(|x, y| (x - inflection).abs().total_cmp(&(y - inflection).abs()))
            .unwrap();
        let center = ((nearest * GRID as f64).round() as i128, GRID);
        if period <= 64
            && [100, 1000, 10000]
                .into_iter()
                .any(|r| self.traps(center, period, r))
        {
            Admission::Refuse { period }
        } else {
            Admission::Undecided
        }
    }
}

/// The tick `((d − 1)xᵈ + 1)/(d xᵈ⁻¹ − q)` of `xᵈ − qx − 1`.
fn power_tick(x: f64, q: f64, d: i32) -> Option<f64> {
    let denominator = f64::from(d) * x.powi(d - 1) - q;
    (denominator != 0.0).then(|| (f64::from(d - 1) * x.powi(d) + 1.0) / denominator)
}

/// The predecessor of `y` left of the pole `−(q/d)^(1/(d−1))` at odd degree
/// `d`. For `0 ≤ q ≤ (d − 1)^(1/d)` the tick there is an increasing bijection
/// onto the line with `N(x) > x`.
fn before(y: f64, q: f64, d: i32) -> f64 {
    let pole = -(q / f64::from(d)).powf(1.0 / f64::from(d - 1));
    let (mut low, mut high) = (3.0 * y - 10.0, y.min(pole));
    loop {
        let mid = 0.5 * (low + high);
        if mid == low || mid == high {
            return mid;
        }
        match power_tick(mid, q, d) {
            Some(x) if x < y => low = mid,
            _ => high = mid,
        }
    }
}

/// The `m`-th left-branch predecessor of `−(d − 1)^(−1/d)`, the real point
/// whose degree-`d` tick lands on zero.
fn branch(m: usize, q: f64, d: i32) -> f64 {
    let zero = -f64::from(d - 1).powf(-1.0 / f64::from(d));
    (0..m).fold(zero, |y, _| before(y, q, d))
}

/// The charge at which zero returns to zero after `n ≥ 2` degree-`d` ticks
/// along the negative half-line: `−1/q = b_{n−2}(q)`. The crossing is unique
/// on `0 < q ≤ (d − 1)^(1/d)`.
pub(super) fn center(n: usize, d: i32) -> f64 {
    let (mut low, mut high) = (0.0, f64::from(d - 1).powf(1.0 / f64::from(d)));
    for _ in 0..100 {
        let mid = 0.5 * (low + high);
        if -mid * branch(n - 2, mid, d) < 1.0 {
            low = mid;
        } else {
            high = mid;
        }
    }
    0.5 * (low + high)
}

/// `K_d = lim ((d − 1)/d)^m |b_m(0)|`, the far-field scale of the neutral
/// degree-`d` pump.
fn far_scale(d: i32) -> f64 {
    -branch(60, 0.0, d) * (f64::from(d - 1) / f64::from(d)).powi(60)
}

/// The reciprocal charge of the given sign on the dial whose chart sees the
/// forward charge `q`; the seen charge grows with `|p|`.
fn reciprocal(q: f64, sign: f64) -> Option<f64> {
    let (mut low, mut high) = (0.0, 2.0 * sign);
    if chart(high).2 < q {
        return None;
    }
    for _ in 0..100 {
        let mid = 0.5 * (low + high);
        if chart(mid).2 < q {
            low = mid;
        } else {
            high = mid;
        }
    }
    Some(0.5 * (low + high))
}

/// The state after `n` ticks of `step` from `start`.
fn after(start: f64, n: usize, step: impl Fn(f64) -> Option<f64>) -> Option<f64> {
    (0..n).try_fold(start, |x, _| step(x))
}

/// The first charges below and above the window center `q` at which zero
/// rests within 6000 ticks, scanning outward in steps of `10⁻⁴ q²` and then
/// bisecting, in units of `q²`.
fn edges(q: f64) -> [f64; 2] {
    let rests = |c: f64| matches!(hold(0.0, c, 6000), Hold::Rested { .. });
    [-1.0, 1.0].map(|direction| {
        let step = direction * 1e-4 * q * q;
        let mut locked = q;
        while !rests(locked + step) {
            locked += step;
        }
        let mut rested = locked + step;
        for _ in 0..40 {
            let mid = 0.5 * (locked + rested);
            if rests(mid) {
                rested = mid;
            } else {
                locked = mid;
            }
        }
        (rested - q) / (q * q)
    })
}

fn check() -> Vec<f64> {
    let centers: Vec<f64> = (2..=12).map(|n| center(n, 3)).collect();
    assert!((centers[0] - 2.0_f64.cbrt()).abs() < 1e-12);
    for (n, &q) in (2..).zip(&centers) {
        assert!(after(0.0, n, |x| tick(x, q)).unwrap().abs() < 1e-6);
    }
    // The ratios fall toward 3/2 and the limit of q_n (3/2)^n is 9/(4K).
    for w in centers.windows(3) {
        assert!(1.5 < w[1] / w[2] && w[1] / w[2] < w[0] / w[1]);
    }
    let limit = 2.25 / far_scale(3);
    assert!((limit - 2.210750).abs() < 1e-6);
    assert!((centers[10] * 1.5_f64.powi(12) / limit - 1.0).abs() < 4e-3);
    // Each window below 12/43^(2/3) appears on both reciprocal signs; the
    // inflection −p/3 returns after the same number of ticks.
    for (n, &q) in (2..9).zip(&centers) {
        let images: Vec<f64> = [-1.0, 1.0]
            .into_iter()
            .filter_map(|sign| reciprocal(q, sign))
            .collect();
        assert_eq!(images.len(), if n == 2 { 1 } else { 2 });
        for p in images {
            let step = CubicStep::new(p, Reciprocal).unwrap();
            let start = -p / 3.0;
            assert!((after(start, n, |x| tick_at(x, step)).unwrap() - start).abs() < 1e-6);
        }
    }
    // The image of the forward two-cycle at ∛2 is exact.
    let p = ((81.0 * 6.0_f64.sqrt() - 108.0) / 19.0).cbrt();
    assert!((reciprocal(centers[0], 1.0).unwrap() - p).abs() < 1e-12);
    let step = CubicStep::new(p, Reciprocal).unwrap();
    assert!((after(-p / 3.0, 2, |x| tick_at(x, step)).unwrap() + p / 3.0).abs() < 1e-12);
    for (family, n, d, period, radius) in TRAPS {
        let law = Law::new(family, n, d);
        assert!(law.traps(law.inflection(), period, radius), "{n}/{d}");
    }
    admissions();
    centers
}

/// Charges whose decision the admission certificate reproduces: an admitted
/// and a refused charge in each family, then refusals to decide where the
/// inflection converges to the middle rest.
const ADMISSIONS: [(Orientation, i128, i128, Admission); 6] = [
    (Forward, 3, 8, Admission::Admit { ticks: 0 }),
    (Forward, 31, 100, Admission::Refuse { period: 5 }),
    (Reciprocal, 9, 10, Admission::Admit { ticks: 0 }),
    (Reciprocal, 943, 1000, Admission::Refuse { period: 5 }),
    (Forward, 2, 1, Admission::Undecided),
    (Reciprocal, 2, 1, Admission::Undecided),
];

/// Interval ticks allowed before an admission gives up.
const BUDGET: usize = 200;

/// Whether two decisions agree, ignoring how many ticks an admission took.
fn same(a: &Admission, b: &Admission) -> bool {
    match (a, b) {
        (Admission::Admit { .. }, Admission::Admit { .. }) => true,
        _ => a == b,
    }
}

fn admissions() {
    // Every charge at or below zero is admitted, as the orbit of zero proves.
    for n in -20..=0 {
        let decision = Law::new(Forward, n, 10).admit(BUDGET);
        assert!(
            matches!(decision, Admission::Admit { .. }),
            "{n}/10: {decision:?}"
        );
    }
    for (family, n, d, expected) in ADMISSIONS {
        let decision = Law::new(family, n, d).admit(BUDGET);
        assert!(
            same(&decision, &expected),
            "{family:?} {n}/{d}: {decision:?}"
        );
        // The charges a tenth of the stated precision away keep the decision.
        for neighbour in [10 * n - 1, 10 * n + 1] {
            let near = Law::new(family, neighbour, 10 * d).admit(BUDGET);
            assert!(
                same(&near, &expected),
                "{family:?} {neighbour}/{}: {near:?}",
                10 * d
            );
        }
        // The reciprocal decision is the forward one at the charge its chart sees.
        if family == Reciprocal {
            let seen = (chart(n as f64 / d as f64).2 * 1e6).round() as i128;
            let forward = Law::new(Forward, seen, 1_000_000).admit(BUDGET);
            assert!(
                same(&forward, &expected),
                "forward {seen}/1000000: {forward:?}"
            );
        }
    }
    // A small budget leaves a late admission undecided rather than locked:
    // 3/10 is admitted after 11 ticks, so five are not enough. The late
    // return at 9/5 stays undecided even with the full budget.
    let late = Law::new(Forward, 3, 10);
    assert_eq!(late.admit(BUDGET), Admission::Admit { ticks: 11 });
    assert_eq!(late.admit(5), Admission::Undecided);
    assert_eq!(Law::new(Forward, 9, 5).admit(BUDGET), Admission::Undecided);
}

pub(super) fn print() {
    let centers = check();
    println!("n   center q_n     q_(n-1)/q_n  q_n (3/2)^n  reciprocal images");
    for (n, &q) in (2..).zip(&centers) {
        let ratio = if n > 2 {
            format!("{:.6}", centers[n - 3] / q)
        } else {
            String::new()
        };
        let images: Vec<String> = [-1.0, 1.0]
            .into_iter()
            .filter_map(|sign| reciprocal(q, sign).map(|p| format!("{p:+.6}")))
            .collect();
        println!(
            "{n:<3} {q:<14.9} {ratio:<12} {:<12.6} {}",
            q * 1.5_f64.powi(n as i32),
            images.join(" ")
        );
    }
    let k = far_scale(3);
    println!("K = {k:.10}, 9/(4K) = {:.7}", 2.25 / k);
    for d in [5, 7] {
        let (k, ratio) = (far_scale(d), f64::from(d) / f64::from(d - 1));
        println!("degree {d}: K = {k:.10}, limit = {:.7}", ratio * ratio / k);
        let centers: Vec<f64> = (5..=13).map(|n| center(n, d)).collect();
        for (n, w) in (6..).zip(centers.windows(2)) {
            let scaled = w[1] * ratio.powi(n);
            println!("  {n:<3} {:<14.10} {:<10.6} {scaled:.7}", w[1], w[0] / w[1]);
        }
    }
    for (n, &q) in (3..10).zip(&centers[1..]) {
        let [low, high] = edges(q);
        println!("window {n}: first resting charges at {low:+.5} q^2 and {high:+.5} q^2");
    }
    let p = ((81.0 * 6.0_f64.sqrt() - 108.0) / 19.0).cbrt();
    let step = CubicStep::new(p, Reciprocal).unwrap();
    println!(
        "reciprocal {p:.6}: {:.6} <-> {:.6}",
        -p / 3.0,
        tick_at(-p / 3.0, step).unwrap()
    );
    for (family, n, d, period, radius) in TRAPS {
        println!("{family:?} {n}/{d}: period {period} returns within 1/{radius}");
    }
    println!(
        "admission from the inflection's interval orbit (no open set trapped; not every start, not cost):"
    );
    for (family, n, d, _) in ADMISSIONS {
        println!(
            "{family:?} {n}/{d}: {:?}",
            Law::new(family, n, d).admit(BUDGET)
        );
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn lock_windows_approach_zero_by_three_halves_on_both_reciprocal_signs() {
        super::check();
    }

    #[test]
    fn odd_degree_window_centers_approach_zero_by_n_over_n_minus_one() {
        for (d, k) in [(5, 0.9424590925), (7, 0.9357345370)] {
            assert!((super::far_scale(d) - k).abs() < 1e-9, "degree {d}");
            let ratio = f64::from(d) / f64::from(d - 1);
            let q: Vec<f64> = (11..=13).map(|n| super::center(n, d)).collect();
            assert!(
                ratio < q[1] / q[2] && q[1] / q[2] < q[0] / q[1],
                "degree {d}"
            );
            // Both period-100 centers are below 10⁻⁶, not on a charge floor.
            let scaled = super::center(100, d) * ratio.powi(100);
            assert!((scaled - ratio * ratio / k).abs() < 1e-6, "degree {d}");
        }
    }
}
