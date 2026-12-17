//! A det-1 carrier whose trace is the running state of the forward pump.
//!
//! The carrier steps `(v, old) ↦ (y·v − old, v)`, the companion of
//! `x² − yx + 1`, and then the pump ticks `y`. The carrier leaves the pump
//! untouched; the rest the pump reaches decides the carrier's long-run mode.
use morph::experimental::joining::port::{cubic_next, from_cubic_reads};
use morph::experimental::pump::tick;

/// Carrier state `(v_k, v_{k−1})` and the pump state that is its trace.
struct Carrier {
    v: f64,
    old: f64,
    y: f64,
    q: f64,
}

fn held_step(y: f64, (v, old): (f64, f64)) -> (f64, f64) {
    (y * v - old, v)
}

impl Carrier {
    /// A unit impulse `(1, 0)` driven by the pump at `charge` from `start`.
    fn new(charge: f64, start: f64) -> Self {
        Self {
            v: 1.0,
            old: 0.0,
            y: start,
            q: charge,
        }
    }

    /// Advance the pair using the current trace, or leave both states alone
    /// if the pump refuses its next tick.
    fn step(&mut self) -> Option<()> {
        let next_y = tick(self.y, self.q)?;
        (self.v, self.old) = held_step(self.y, (self.v, self.old));
        self.y = next_y;
        Some(())
    }

    /// The form `v² − y·v·old + old²` that a carrier step with fixed trace `y`
    /// preserves exactly.
    fn energy(&self, y: f64) -> f64 {
        self.v * self.v - y * self.v * self.old + self.old * self.old
    }
}

/// Drive `ticks` steps and return the carrier.
fn drive(charge: f64, start: f64, ticks: usize) -> Carrier {
    let mut c = Carrier::new(charge, start);
    for _ in 0..ticks {
        c.step().expect("the pump refused a tick");
    }
    c
}

#[test]
fn the_rest_the_pump_reaches_selects_rotation_unity_or_salem_growth() {
    // Charge 4: the Salem trace and two rotation rests.
    let mut grow = drive(4.0, 50.0, 200);
    let y = grow.y;
    assert!((y - 2.114907541).abs() < 1e-8);
    let lambda = (y + (y * y - 4.0).sqrt()) / 2.0;
    let salem = lambda.powi(6) - lambda.powi(4) - lambda.powi(3) - lambda.powi(2) + 1.0;
    assert!(salem.abs() < 1e-12 && (lambda - 1.40126836).abs() < 1e-7);
    let before = grow.v;
    grow.step().unwrap();
    assert!((grow.v / before - lambda).abs() < 1e-9);

    for (start, rest) in [(0.1, -0.254101688), (-1.5, -1.860805853)] {
        let mut turn = drive(4.0, start, 100);
        assert!((turn.y - rest).abs() < 1e-8 && turn.y.abs() < 2.0);
        let held = turn.energy(turn.y);
        let mut peak = 0.0_f64;
        for _ in 0..10_000 {
            turn.step().unwrap();
            peak = peak.max(turn.v.hypot(turn.old));
        }
        // The rest is exactly fixed, so the conserved form only rounds.
        assert!((turn.energy(turn.y) / held - 1.0).abs() < 1e-9);
        // `Q ≥ (1 − |y|/2)(v² + old²)`, so the held energy bounds the state.
        let bound = (2.0 * held / (2.0 - rest.abs()) * (1.0 + 1e-9)).sqrt();
        assert!(peak <= bound, "peak {peak} over bound {bound}");
    }

    // Charge 7/2 rests exactly at the unity trace 2: `v − old` is then
    // constant and the carrier drifts linearly.
    let mut unity = drive(3.5, 50.0, 100);
    assert_eq!(unity.y, 2.0);
    let slope = unity.v - unity.old;
    assert!(slope.abs() > 1.0);
    let start = unity.v;
    for _ in 0..1000 {
        unity.step().unwrap();
        assert!(((unity.v - unity.old) / slope - 1.0).abs() < 1e-12);
    }
    assert!(((unity.v - start) / (1000.0 * slope) - 1.0).abs() < 1e-12);
}

fn basis() -> impl Iterator<Item = [[i64; 3]; 2]> {
    (0..6).map(|i| {
        let mut pair = [[0; 3]; 2];
        pair[i / 3][i % 3] = 1;
        pair
    })
}

#[test]
fn six_reads_recover_both_rows_through_charge_changes() {
    for mask in 0_i64..64 {
        let q: [i64; 6] = std::array::from_fn(|i| 3 + ((mask >> i) & 1));
        for start in basis() {
            let mut pair = start;
            let rows: [_; 7] = std::array::from_fn(|i| {
                if i > 0 {
                    pair = cubic_next(pair, q[i - 1]).unwrap();
                }
                pair[1]
            });
            let [a, _, c, d, e, _, g] = rows.map(|row| row[2]);
            assert_eq!(g, d - a + (q[2] - 3) * c + (q[4] - 3) * e);
            let tape = std::array::from_fn(|i| rows[i][2]);
            let center = from_cubic_reads(tape, [q[2], q[3]]).unwrap();
            assert_eq!(center, [rows[2], rows[3]]);
            let mut back = [center[1], center[0]];
            for i in (0..=2).rev() {
                back = cubic_next(back, q[i]).unwrap();
            }
            assert_eq!(back, [start[1], start[0]]);
        }
    }
    // Five zeros can be followed by one, not just another zero.
    let mut pair = [[0, 0, 0], [1, 0, 0]];
    for read in [0, 1] {
        pair = cubic_next(pair, 4).unwrap();
        assert_eq!(pair[1][2], read);
    }
    let [_, row] = from_cubic_reads([0, 0, 0, 0, 0, 1], [4; 2]).unwrap();
    assert_eq!(row, [1, 0, 0]);
}

#[test]
fn cubic_port_checks_only_final_words() {
    let m = i64::MAX;
    let now = [m, 0, 1];
    assert_eq!(cubic_next([[1, m, 0], now], m), Some([now, [0, m, 0]]));
    assert_eq!(cubic_next([[1, m - 1, 0], now], m), None);
    let tape = [m, 0, 1, 0, m, 0];
    assert_eq!(from_cubic_reads(tape, [m, 0]), None);
    let [row, _] = from_cubic_reads([m, 0, 1, 0, m - 2, 0], [m, 0]).unwrap();
    assert_eq!(row, [m, 0, 1]);
}

#[test]
fn pairing_the_open_ticks_closes_the_whole_carrier() {
    let block = |mut pair, pulses| {
        for i in 0..9 {
            let hit = i == 0 && pulses >= 1 || i == 2 && pulses == 2;
            pair = cubic_next(pair, if hit { 4 } else { 3 }).unwrap();
        }
        pair
    };
    for start in basis() {
        let neg = start.map(|row| row.map(|x| -x));
        assert_eq!(block(start, 0), neg);
        let mut pair = start;
        for _ in 0..6 {
            pair = block(pair, 2);
        }
        assert_eq!(pair, start);
    }
    let mut lone = [[0; 3], [0, 0, 1]];
    for n in 1..=6 {
        lone = block(lone, 1);
        let next = cubic_next(lone, 3).unwrap();
        let y = cubic_next(next, 3).unwrap()[1][2];
        assert_eq!(y, (2 + n) * lone[1][2]);
    }
}

#[test]
fn negative_wall_alternates_and_a_refused_step_does_not_advance() {
    let mut wall = Carrier::new(4.5, -2.0);
    for expected in [-2.0, 3.0, -4.0] {
        wall.step().unwrap();
        assert_eq!((wall.v, wall.y), (expected, -2.0));
    }
    let mut pole = Carrier::new(3.0, 1.0);
    assert_eq!(pole.step(), None);
    assert_eq!((pole.v, pole.old, pole.y), (1.0, 0.0, 1.0));
}

#[test]
fn integer_trace_turns_return_but_an_irrational_turn_need_not() {
    let start = (1.0, 0.0);
    for (y, period) in [(-1.0, 3), (0.0, 4), (1.0, 6)] {
        let mut pair = start;
        for n in 1..=period {
            pair = held_step(y, pair);
            assert_eq!(pair == start, n == period);
        }
    }
    let turn = (5.0_f64.sqrt() - 1.0) / 2.0;
    let y = 2.0 * (std::f64::consts::TAU * turn).cos();
    let mut pair = start;
    for _ in 0..4096 {
        pair = held_step(y, pair);
        assert!((pair.0 - start.0).abs().max(pair.1.abs()) > 1e-8);
    }
}

/// Four observations of one *fixed* projective tick, in Gaussian integers.
#[test]
fn four_points_read_the_projective_trace() {
    type G = [i64; 2];
    type Point = [G; 2];
    const ZERO: G = [0, 0];
    const ONE: G = [1, 0];
    let mul = |[a, b]: G, [c, d]: G| [a * c - b * d, a * d + b * c];
    let sub = |[a, b]: G, [c, d]: G| [a - c, b - d];
    let bracket = |[a, b]: Point, [c, d]: Point| sub(mul(a, d), mul(b, c));
    let read = |[a, b, c, d]: [Point; 4]| {
        let den = mul(bracket(a, b), bracket(c, d));
        (den != ZERO).then(|| [mul(bracket(a, c), bracket(b, d)), den])
    };
    let matches = |points, ratio| read(points).is_some_and(|r| bracket(r, ratio) == ZERO);
    let affine = |z| [z, ONE];
    let k = [1, 1];
    let mut z = ONE;
    // Camera 1/(z-k) sends the second reading to infinity. Each report
    // independently chooses its homogeneous scale.
    let points = [ONE, [0, 1], [2, 1], [-3, 0], [1, -2]].map(|scale| {
        let p = [scale, mul(scale, sub(z, k))];
        z = mul(z, k);
        p
    });
    let [a, b, c, d, e] = points;
    assert_eq!(b[1], ZERO);
    let j = [[7, 1], [2, 0]];
    assert!(matches([a, b, c, d], j));
    assert!(matches([b, c, d, e], j));
    assert!(!matches([b, c, d, affine(ONE)], j));
    assert!(matches([d, c, b, a], j));
    let conjugate = |p: Point| p.map(|[x, y]| [x, -y]);
    assert!(matches([a, b, c, d].map(conjugate), [[7, -1], [2, 0]]));

    let [p, q, r, s] = [0, 1, 2, 3].map(|x| affine([x, 0]));
    assert!(matches([p, q, r, s], affine([4, 0]))); // Translation.
    assert_eq!(read([p; 4]), None); // A fixed seed, not a trace of zero.
    assert!(matches([p, q, p, q], affine(ZERO)));
    assert!(matches([q, p, q, r], affine(ZERO))); // Corrupted return still reads zero.
    assert_ne!(bracket(r, p), ZERO); // A direct comparison catches it.

    // Ordered (a,b;c,d), represented by numerator and denominator.
    let add = |[a, b]: G, [c, d]: G| [a + c, b + d];
    let cross = |a, b, c, d| {
        [
            mul(bracket(a, c), bracket(b, d)),
            mul(bracket(a, d), bracket(b, c)),
        ]
    };
    let inf = [ONE, ZERO];
    for k in [[-1, 0], [0, 1], [2, 0], [1, 1]] {
        for shift in [-2, 0, 3] {
            let b = [shift, 0];
            // Whole matrices [[k,b],[0,1]]: finite rest b/(1-k) and infinity.
            let rest = [b, sub(ONE, k)];
            for x in -3..=3 {
                let a = affine([x, 1]);
                if bracket(a, rest) == ZERO {
                    continue;
                }
                let step = |[u, v]: Point| [add(mul(k, u), mul(b, v)), v];
                let b = step(a);
                let c = step(b);
                let d = step(c);
                let j = cross(a, d, c, b);
                let trace = add(k, ONE);
                assert!(matches([a, b, c, d], j));
                assert_eq!(bracket(j, [mul(trace, trace), k]), ZERO);
                let pair = cross(a, b, rest, inf);
                assert_ne!(pair[1], ZERO);
                assert_eq!(bracket(pair, [ONE, k]), ZERO);
                assert_eq!(pair[0] == sub(ZERO, pair[1]), k == [-1, 0]);
                // The quarter turn and boost, like the half turn, are not third turns.
                let [n, den] = cross(a, b, c, rest);
                assert_ne!(sub(mul(n, n), mul(den, sub(n, den))), ZERO);
            }
        }
    }
    for u in -4..=4 {
        for v in 0..=3 {
            if u == v || u == -v {
                continue; // Undefined column or a fixed point of inversion.
            }
            let x = [[u, 0], [v, 0]];
            let [n, den] = cross(x, [x[1], x[0]], affine(ONE), affine([-1, 0]));
            assert_ne!(den, ZERO);
            assert_eq!(n, sub(ZERO, den));
        }
    }
}

#[test]
fn harmonic_partner_is_the_other_half_beat_and_the_carriers_orthogonal_line() {
    type Point = [i64; 2];
    let bracket = |[x, w]: Point, [u, v]: Point| x * v - w * u;
    let partner = |[[a, b], [c, d]]: [Point; 2], [x, w]: Point| {
        [(a - d) * x + 2 * b * w, 2 * c * x + (d - a) * w]
    };

    // The camera z ↦ 1/(z+2) takes 4z to z/(4-6z), and the
    // two square-root predictions from 1, namely ±2, to 1/4 and ∞.
    let camera = |[x, w]: Point| [w, x + 2 * w];
    let [a, b, c, d] = [[0, 1], [1, 0], [2, 1], [-2, 1]].map(camera);
    let observed = partner([[1, 0], [-6, 4]], c);
    assert_eq!(d, [1, 0]);
    assert_ne!(observed, [0, 0]);
    assert_eq!(bracket(d, observed), 0);
    let den = bracket(a, observed) * bracket(b, c);
    assert_ne!(den, 0);
    assert_eq!(bracket(a, c) * bracket(b, observed), -den);

    let golden = [[1, 1], [1, 0]];
    assert_eq!(partner(golden, [1, 0]), [1, 2]);
    assert_eq!(partner(golden, [1, 2]), [5, 0]);
    // An entire line becomes the kernel mod 5; mod 2 the map is scalar.
    assert_eq!(partner(golden, [1, 2]).map(|x| x.rem_euclid(5)), [0, 0]);
    for seed in [[1, 0], [0, 1], [1, 1]] {
        assert_eq!(partner(golden, seed).map(|x| x.rem_euclid(2)), seed);
    }
    for y in [-3, 0, 1, 3] {
        for [x, w] in [[1, 0], [0, 1], [2, -3]] {
            let [u, v] = partner([[y, -1], [1, 0]], [x, w]);
            assert_ne!([u, v], [0, 0]);
            assert_eq!(2 * (x * u + w * v) - y * (x * v + w * u), 0);
        }
    }
    let wall = [[2, -1], [1, 0]];
    assert_eq!(partner(wall, [1, 0]), [2, 2]);
    assert_eq!(partner(wall, [1, 1]), [0, 0]);
    assert_eq!(partner([[1, 0], [0, 1]], [3, 1]), [0, 0]);
}

#[test]
fn counter_balance_keeps_three_sides_before_the_same_rounded_observation() {
    use std::cmp::Ordering::{Equal, Greater, Less};

    let m = 1_u64 << 53;
    for (p, n, expected) in [(m + 1, m, Greater), (m, m + 1, Less), (m, m, Equal)] {
        let side = p.cmp(&n);
        let pair = [p, n].map(|v| (v as f64).to_bits());
        assert_eq!(pair, [(m as f64).to_bits(); 2]);
        assert_eq!(side, expected);
    }
    // Direct rounding retains the side of this nonzero value, not its size.
    let negative_half_step = -f64::from_bits(1) * 0.5;
    assert_eq!(negative_half_step.to_bits(), (-0.0_f64).to_bits());
}

#[test]
fn counter_balance_in_two_metrics() {
    let valuation = |n: i128| (n != 0).then(|| n.trailing_zeros());
    for (p, n, diff_twos, sum_twos) in [
        (3_i128, 1_i128, Some(1), 2),
        (1, 3, Some(1), 2),
        (1, 1, None, 1),
    ] {
        for shift in [0, 62, 63, 64] {
            let (a, b) = (p << shift, n << shift);
            let (delta, total) = (a - b, a + b);
            let (x, y) = (a as u64, b as u64);
            let words = [x.wrapping_sub(y), x.wrapping_add(y)];
            let exact = [valuation(delta), valuation(total)];
            assert_eq!(
                exact,
                [diff_twos.map(|v| v + shift), Some(sum_twos + shift)]
            );
            assert_eq!(
                words.map(u64::trailing_zeros),
                exact.map(|v| v.unwrap_or(64).min(64))
            );
            // Cross multiply by the small starting pair, not by a rounded quotient.
            assert_eq!(delta * (p + n), total * (p - n));
            let signed = words[0] as i64;
            if delta.abs() < (1_i128 << 63) {
                assert_eq!(i128::from(signed), delta);
            } else if shift == 62 {
                assert_eq!(signed, i64::MIN); // Both signs have the same word.
            } else {
                assert_eq!(x, y); // Equal residues with unequal exact counters.
                assert_ne!(delta, 0);
            }
            println!(
                "({p},{n}) * 2^{shift}: u={delta}/{total}, sign={}, v2(diff,sum)={exact:?} (None = infinity), words(diff,sum)={words:016x?}",
                delta.signum()
            );
        }
    }
    let ratio_twos =
        |a: i128, b: i128| i64::from(valuation(a).unwrap()) - i64::from(valuation(b).unwrap());
    let mut sum = 0_i128;
    for m in 1..=65 {
        sum += 1_i128 << (m - 1);
        assert_eq!(valuation(sum - (-1)), Some(m));
        // Hold N=1. Read u+1 for a doubling counter, and 1/u for
        // the sum of powers, directly from the chart's integer pair.
        let p = sum + 1;
        let (delta, total) = (p - 1, p + 1);
        assert_eq!(ratio_twos(delta + total, total), i64::from(m + 1));
        if m >= 2 {
            assert_eq!(ratio_twos(sum + 1, sum - 1), i64::from(m - 1));
        }
        if m >= 64 {
            assert_eq!(sum as u64, u64::MAX);
        }
    }
}

/// Trace of the carrier's monodromy over the period-`n` lock cycle through
/// zero at the window center; it does not depend on where the cycle starts.
fn lock_trace(n: usize) -> f64 {
    let q = super::locks::center(n, 3);
    let [mut first, mut second] =
        [(1.0, 0.0), (0.0, 1.0)].map(|(v, old)| Carrier { v, old, y: 0.0, q });
    for _ in 0..n {
        first.step().unwrap();
        second.step().unwrap();
    }
    assert!(first.y.abs() < 1e-9, "period {n} did not return to zero");
    first.v + second.old
}

/// `K(a₁, …, a_m)`: the carrier recurrence `v ↦ a·v − old` run from `(1, 0)`
/// with traces `aᵢ`, the top-left entry of the product of their steps.
fn continuant(a: &[f64]) -> f64 {
    a.iter().fold((1.0, 0.0), |(v, old), &x| (x * v - old, v)).0
}

/// Depths `a₀ = 0, a₁ = 1/q, …, a_{n−1} = 2^(−1/3)` of the period-`n` center
/// cycle, which leaves zero for the negative half-line and climbs back.
fn cycle_depths(n: usize) -> Vec<f64> {
    let q = super::locks::center(n, 3);
    std::iter::successors(Some(0.0_f64), |&y| tick(y, q))
        .take(n)
        .map(|y| -y)
        .collect()
}

#[test]
fn the_lock_trace_is_a_signed_sum_of_two_continuants() {
    let floor = |j: usize| 1.5_f64.powi(j as i32) * 2.0_f64.powf(-1.0 / 3.0);
    for n in 3..=14 {
        let a = cycle_depths(n);
        // The far-field telescope: each depth exceeds 3/2 of the next one.
        for (j, pair) in a[1..].windows(2).rev().enumerate() {
            assert!(pair[0] > 1.5 * pair[1] && pair[1] >= floor(j) * (1.0 - 1e-12));
        }
        let sum = continuant(&a[1..n - 1]) + continuant(&a[2..]);
        let sign = if n % 2 == 1 { 1.0 } else { -1.0 };
        let trace = lock_trace(n);
        assert!(
            (trace - sign * sum).abs() <= 1e-9 * trace.abs(),
            "period {n}"
        );
    }
    let q = super::locks::center(3, 3);
    assert!((lock_trace(3) - (1.0 / q + 2.0_f64.powf(-1.0 / 3.0))).abs() < 1e-12);

    // Certificate for every period n ≥ 5, using only the floors above.
    // Top-down ratios of K(a₂…a_k): any depth ≥ floor(4) > 2 keeps them ≥ depth − 1.
    let top = [3, 2, 1]
        .iter()
        .fold(floor(4) - 1.0, |r, &j| floor(j) - 1.0 / r);
    // Bottom-up ratios of K(a_k…a_{n−2}), from a_{n−2} ≥ floor(1); the least is at j = 2.
    let s2 = floor(2) - 1.0 / floor(1);
    let s3 = floor(3) - 1.0 / s2;
    let s4 = floor(4) - 1.0 / s3;
    assert!(top > 0.0 && s2 > 0.0 && s3 > s2 && s4 > 2.0);
    // u + w ≥ K(a₂…a_{n−2})·(a₁ + a_{n−1} − 1/top − 1/s2) with a₁ ≥ floor(3).
    assert!(floor(3) + floor(0) - 1.0 / top - 1.0 / s2 > 0.2);
}

#[test]
fn a_locked_pump_drives_rotation_only_in_the_period_four_window() {
    let traces: Vec<f64> = (3..=14).map(lock_trace).collect();
    assert!((traces[0] - 2.0993).abs() < 1e-3);
    assert!((traces[1] + 1.8989).abs() < 1e-3);
    for (n, t) in (3..).zip(&traces) {
        assert_eq!(t.is_sign_positive(), n % 2 == 1, "sign at period {n}");
        assert_eq!(t.abs() < 2.0, n == 4, "mode at period {n}");
    }
    // log|trace| = n²/2·ln(3/2) + αn + β + o(1): second differences tend to ln(3/2).
    let logs: Vec<f64> = traces.iter().map(|t| t.abs().ln()).collect();
    let second: Vec<f64> = logs.windows(3).map(|w| w[2] - 2.0 * w[1] + w[0]).collect();
    let settled = &second[4..]; // centered on periods 8 through 13
    assert!(settled.windows(2).all(|d| d[0] < d[1]));
    assert!(settled.iter().all(|&d| d > 0.39 && d < 1.5_f64.ln()));
}
