//! Each rung's turn angles as an even comb bent by plastic's three roots: one
//! extra angle about each of the spiralling pair, one fewer in front of the
//! stretch, and what that leaves of the ladder run backward. Then the
//! integer form each rung's lap keeps, whose time directions the comb
//! locates, and the lap itself as a delay line closed through one junction.

#[path = "turn_comb/restart.rs"]
mod restart;
#[path = "turn_comb/return_law.rs"]
mod return_law;

use core::f64::consts::{PI, TAU};
use morph::experimental::cartan::Cartan;

type Point = [f64; 2];
type Ratio = (i128, i128);

/// Plastic's law `x³ − x − 1`, lowest power first. With `F*` its reversal,
/// forward rung `n` has law `(x^(n−2)·F − F*)/(x − 1)` and backward rung `m`
/// has `(F − x^m·F*)/(x − 1)`.
const F: [i64; 4] = [-1, -1, 0, 1];

/// The real root of `h` near `start`, by Newton's method.
fn real_root(h: &[i64], start: f64) -> f64 {
    let mut x = start;
    for _ in 0..8 {
        let (mut value, mut slope) = (0.0, 0.0);
        for &c in h.iter().rev() {
            slope = slope * x + value;
            value = value * x + c as f64;
        }
        x -= value / slope;
    }
    x
}

/// The three points inside the unit circle that bend the comb: plastic's
/// spiralling root, its mirror image, and the inverse of its stretch.
fn bends() -> [Point; 3] {
    let rho = real_root(&F, 1.3);
    let spiral = [-rho / 2.0, (3.0 * rho * rho - 4.0).sqrt() / 2.0];
    [spiral, [spiral[0], -spiral[1]], [1.0 / rho, 0.0]]
}

/// The Poisson kernel at angle `theta` of the unit circle, seen from `r`.
fn kernel(r: Point, theta: f64) -> f64 {
    let (dx, dy) = (theta.cos() - r[0], theta.sin() - r[1]);
    (1.0 - r[0] * r[0] - r[1] * r[1]) / (dx * dx + dy * dy)
}

/// The kernel's integral over the arc from 0 to `theta`, for `theta` in
/// (0, π]: a full turn times the harmonic measure of that arc seen from `r`.
fn arc(r: Point, theta: f64) -> f64 {
    let bearing = |t: f64| (t.sin() - r[1]).atan2(t.cos() - r[0]);
    2.0 * (bearing(theta) - bearing(0.0)).rem_euclid(TAU) - theta
}

/// The rate at which the bends add turn angles at `theta`: the pair's two
/// kernels less the stretch's.
fn pull(bends: &[Point; 3], theta: f64) -> f64 {
    kernel(bends[0], theta) + kernel(bends[1], theta) - kernel(bends[2], theta)
}

/// That rate summed from 0 to `theta`.
fn pulled(bends: &[Point; 3], theta: f64) -> f64 {
    arc(bends[0], theta) + arc(bends[1], theta) - arc(bends[2], theta)
}

/// The comb of forward rung `n` at `theta`, in levels: the rung has a turn
/// angle wherever this is whole.
fn forward(bends: &[Point; 3], n: usize, theta: f64) -> f64 {
    ((n as f64 - 2.0) * theta + pulled(bends, theta)) / TAU
}

/// The comb of backward rung `m` at `theta`, in levels.
fn backward(bends: &[Point; 3], m: usize, theta: f64) -> f64 {
    (m as f64 * theta - pulled(bends, theta)) / TAU
}

/// Where `f`, of opposite signs at `low` and `high`, crosses zero.
fn crossing(f: impl Fn(f64) -> f64, mut low: f64, mut high: f64) -> f64 {
    let rising = f(high) > 0.0;
    for _ in 0..60 {
        let mid = (low + high) / 2.0;
        if (f(mid) > 0.0) == rising {
            high = mid;
        } else {
            low = mid;
        }
    }
    (low + high) / 2.0
}

/// `h − x^m·h*` at angle `theta`, turned back by half its degree. The sum is
/// minus its own reversal, so the real part vanishes and the imaginary part
/// changes sign at each simple root on the circle.
fn backward_law(h: &[i64], m: usize, theta: f64) -> [f64; 2] {
    let degree = h.len() - 1;
    let half = (m + degree) as f64 / 2.0;
    let mut sum = [0.0; 2];
    for (k, &c) in h.iter().enumerate() {
        for (c, power) in [(c, k), (-h[degree - k], k + m)] {
            let angle = (power as f64 - half) * theta;
            sum[0] += c as f64 * angle.cos();
            sum[1] += c as f64 * angle.sin();
        }
    }
    sum
}

/// How many roots of `h − x^m·h*` lie on the unit circle, counted without
/// the comb: two for each sign change on the open upper half, sampled off
/// every root-of-unity angle, the root at 1, and the root at −1 that an even
/// degree brings when `h` does not vanish there.
fn roots_on_circle(h: &[i64], m: usize) -> usize {
    assert_ne!(h.iter().rev().fold(0, |value, c| c - value), 0);
    let samples = 64 * (m + h.len());
    let sign = |k: usize| backward_law(h, m, PI * (k as f64 + 0.618) / samples as f64)[1] > 0.0;
    let changes = (1..samples).filter(|&k| sign(k) != sign(k - 1)).count();
    2 * changes + 1 + usize::from((m + h.len()) % 2 == 1)
}

/// How many adjacency values of the star with these arms exceed `p/q`: the
/// positive pivots of the adjacency matrix less `p/q`, eliminated from each
/// tip toward the hub in exact integers. A fraction that is not whole is no
/// adjacency value of a tree, so no pivot vanishes. At sixteenths and an arm
/// of 26 every entry stays below 6·10³⁷.
fn values_above(arms: [usize; 3], p: i128, q: i128) -> usize {
    let positive = |d: Ratio| {
        assert_ne!(d.0, 0);
        (d.0 > 0) == (d.1 > 0)
    };
    let (mut above, mut hub) = (0, (-p, q));
    for arm in arms {
        let mut pivot = (-p, q);
        for node in 0..arm {
            if node > 0 {
                // −p/q − 1/pivot
                pivot = (-p * pivot.0 - q * pivot.1, q * pivot.0);
            }
            above += usize::from(positive(pivot));
        }
        // hub − 1/pivot
        hub = (hub.0 * pivot.0 - hub.1 * pivot.1, hub.1 * pivot.0);
    }
    above + usize::from(positive(hub))
}

type Matrix = Vec<Vec<i64>>;

/// A rung of the ladder run either way: rank `n` forward, delay `m` backward.
#[derive(Clone, Copy)]
enum Rung {
    Forward(usize),
    Backward(usize),
}

impl Rung {
    /// How many times the form squares a break of plastic's rule, and the
    /// cubic `A*` each break applies to four neighbours: `n − 2` and `F*`
    /// forward, `m` and `F` backward.
    fn rule(self) -> (usize, [i64; 4]) {
        match self {
            Rung::Forward(n) => (n - 2, [F[3], F[2], F[1], F[0]]),
            Rung::Backward(m) => (m, F),
        }
    }

    /// The signs of the three squares the form takes on a rung's last three
    /// entries: the outer two, then the sum of all three. This is plastic's
    /// own form, and running backward reverses it.
    fn ends(self) -> [i64; 3] {
        match self {
            Rung::Forward(_) => [1, 1, -1],
            Rung::Backward(_) => [-1, -1, 1],
        }
    }

    /// The coordinates whose squares the form adds: one for each break of
    /// plastic's rule, then the outer two of the last three entries and the
    /// sum of all three. Their matrix is triangular above a block of
    /// determinant −1, so they are independent.
    fn squares(self) -> Matrix {
        let (delay, rule) = self.rule();
        let mut g = vec![vec![0; delay + 3]; delay + 3];
        for t in 0..delay {
            g[t][t..t + 4].copy_from_slice(&rule);
        }
        g[delay][delay] = 1;
        g[delay + 1][delay + 2] = 1;
        g[delay + 2][delay..].fill(1);
        g
    }

    /// The junction that closes the rung's delay line, in the squared
    /// coordinates: its rows turn the break leaving the line and the
    /// junction's three words into the break entering and the next three.
    fn junction(self) -> Matrix {
        let rows: [[i64; 4]; 4] = match self {
            Rung::Forward(_) => [
                [-1, 1, 0, -1],
                [0, -1, -1, 1],
                [1, 0, -1, 1],
                [1, -1, -1, 2],
            ],
            Rung::Backward(_) => [
                [-1, 1, 0, -1],
                [0, -1, -1, 1],
                [-1, 1, -1, 0],
                [-1, 0, -1, 1],
            ],
        };
        rows.iter().map(|row| row.to_vec()).collect()
    }

    /// The lap in the squared coordinates: each break moves one place along
    /// the line, and the junction reads the break at the head with its three
    /// words and writes the break at the tail with the next three.
    fn step(self) -> Matrix {
        let (delay, _) = self.rule();
        let reads = [0, delay, delay + 1, delay + 2];
        let writes = [delay - 1, delay, delay + 1, delay + 2];
        let mut step = vec![vec![0; delay + 3]; delay + 3];
        for t in 1..delay {
            step[t - 1][t] = 1;
        }
        for (row, write) in self.junction().iter().zip(writes) {
            for (entry, read) in row.iter().zip(reads) {
                step[write][read] = *entry;
            }
        }
        step
    }

    /// `A`, lowest power first: `x^(n−2)·F` forward, `x^m·F*` backward.
    fn base(self) -> Vec<i64> {
        let (delay, rule) = self.rule();
        let mut a = vec![0; delay];
        a.extend(rule.iter().rev());
        a
    }

    /// The form's integer matrix: [`form_of`] the rung's `A`.
    fn form(self) -> Matrix {
        form_of(&self.base())
    }

    /// The rung's law times `x − 1`, monic, lowest power first: `±(A − A*)`.
    fn law(self) -> Vec<i64> {
        let a = self.base();
        let lead = a[a.len() - 1];
        a.iter()
            .zip(a.iter().rev())
            .map(|(p, q)| lead * (p - q))
            .collect()
    }

    /// The lap on lists: every entry moves down one place and the law fills
    /// the last. The list `1, λ, λ², …` is an eigenvector at each root `λ`.
    fn lap(self) -> Matrix {
        let law = self.law();
        let size = law.len() - 1;
        let mut d = vec![vec![0; size]; size];
        for i in 1..size {
            d[i - 1][i] = 1;
        }
        for (entry, p) in d[size - 1].iter_mut().zip(&law) {
            *entry = -p;
        }
        d
    }
}

fn product(a: &Matrix, b: &Matrix) -> Matrix {
    a.iter()
        .map(|row| {
            (0..b[0].len())
                .map(|j| row.iter().zip(b).map(|(x, other)| x * other[j]).sum())
                .collect()
        })
        .collect()
}

fn transposed(a: &Matrix) -> Matrix {
    (0..a[0].len())
        .map(|j| a.iter().map(|row| row[j]).collect())
        .collect()
}

fn identity(size: usize) -> Matrix {
    (0..size)
        .map(|i| (0..size).map(|j| i64::from(i == j)).collect())
        .collect()
}

fn power(a: &Matrix, exponent: usize) -> Matrix {
    (0..exponent).fold(identity(a.len()), |out, _| product(&out, a))
}

/// `a^exponent − 1`, raised to `nilpotency`: zero exactly when every Jordan
/// block of `a^exponent`, all at 1, has at most that size.
fn drift(a: &Matrix, exponent: usize, nilpotency: usize) -> Matrix {
    let mut excess = power(a, exponent);
    for (i, row) in excess.iter_mut().enumerate() {
        row[i] -= 1;
    }
    power(&excess, nilpotency)
}

fn is_zero(a: &Matrix) -> bool {
    a.iter().flatten().all(|&entry| entry == 0)
}

/// The coefficients of `(A*(x)·A*(y) − A(x)·A(y)) / (1 − x·y)`, with `A*` the
/// reversal of `a`, lowest power first.
fn form_of(a: &[i64]) -> Matrix {
    let size = a.len() - 1;
    let mut k = vec![vec![0; size]; size];
    for i in 0..size {
        for j in 0..size {
            let before = if i > 0 && j > 0 { k[i - 1][j - 1] } else { 0 };
            k[i][j] = a[size - i] * a[size - j] - a[i] * a[j] + before;
        }
    }
    k
}

/// The determinant of a small integer matrix, expanded along its first row.
fn determinant(a: &Matrix) -> i64 {
    let Some((first, rest)) = a.split_first() else {
        return 1;
    };
    first
        .iter()
        .enumerate()
        .map(|(j, entry)| {
            let minor: Matrix = rest
                .iter()
                .map(|row| {
                    row.iter()
                        .enumerate()
                        .filter(|&(k, _)| k != j)
                        .map(|(_, &x)| x)
                        .collect()
                })
                .collect();
            let sign = if j % 2 == 0 { 1 } else { -1 };
            sign * entry * determinant(&minor)
        })
        .sum()
}

/// The mirrors of the blown-up plane's lattice on the classes
/// (ℓ; e_1, …, e_n): ℓ − e_1 − e_2 − e_3, then each e_i − e_(i+1).
fn mirrors(n: usize) -> Matrix {
    let mut mirrors = vec![vec![0; n + 1]; n];
    mirrors[0][..4].copy_from_slice(&[1, -1, -1, -1]);
    for (i, mirror) in mirrors.iter_mut().enumerate().skip(1) {
        (mirror[i], mirror[i + 1]) = (1, -1);
    }
    mirrors
}

/// A junction with the wave at its port, the first row and column, turned
/// round: the break that left now arrives. The port's own entry is −1, so
/// solving the first row for the arriving break keeps every entry whole.
fn reversed(junction: &Matrix) -> Matrix {
    let through = junction[0][0];
    assert_eq!(through, -1);
    (0..4)
        .map(|i| {
            (0..4)
                .map(|j| match (i, j) {
                    (0, 0) => through,
                    (0, _) => -through * junction[0][j],
                    (_, 0) => through * junction[i][0],
                    _ => junction[i][j] - through * junction[i][0] * junction[0][j],
                })
                .collect()
        })
        .collect()
}

/// The form on the list `1, x, x², …` at `x = e^(iθ)` and its mirror image:
/// the squared length of the lap's eigenvector at that angle.
fn square_at(form: &Matrix, theta: f64) -> f64 {
    let mut sum = 0.0;
    for (i, row) in form.iter().enumerate() {
        for (j, &entry) in row.iter().enumerate() {
            sum += entry as f64 * ((i as f64 - j as f64) * theta).cos();
        }
    }
    sum
}

/// The sequence `s_k = s_(k−2) + s_(k−3)` through `s_0, s_1, s_2 = 1, −1, 0`,
/// run both ways: entry `reach + k` holds `s_k` for `|k| ≤ reach`.
fn two_sided(reach: usize) -> Vec<i64> {
    let mut s = vec![0; 2 * reach + 1];
    (s[reach], s[reach + 1]) = (1, -1);
    for k in reach + 3..=2 * reach {
        s[k] = s[k - 2] + s[k - 3];
    }
    for k in (0..reach).rev() {
        s[k] = s[k + 3] - s[k + 1];
    }
    s
}

/// Every forward rung from 3 and backward rung from 1, through 40.
fn rungs() -> impl Iterator<Item = Rung> {
    (3..=40)
        .map(Rung::Forward)
        .chain((1..=40).map(Rung::Backward))
}

#[test]
fn a_forward_rungs_turn_angles_are_an_even_comb_bent_by_plastics_three_roots() {
    let bends = bends();
    // The bends are plastic's own roots: the spiralling one solves the cubic
    // and has squared length one over the stretch.
    let [a, b] = bends[0];
    let cube = [a * (a * a - 3.0 * b * b), b * (3.0 * a * a - b * b)];
    assert!((cube[0] - a - 1.0).abs() < 1e-14 && (cube[1] - b).abs() < 1e-14);
    assert!((a * a + b * b - bends[2][0]).abs() < 1e-14);

    // The count is exact: rung eight's positive adjacency values are
    // 2cos(πe/30) at its exponents e = 1, 7, 11 and 13.
    for (p, above) in [(1, 4), (5, 3), (9, 2), (13, 1), (15, 1)] {
        assert_eq!(values_above([1, 2, 4], p, 8), above);
    }

    for n in 10..=30 {
        for p in (1..32).step_by(2) {
            // A turn angle θ gives the adjacency value 2cos(θ/2), which
            // exceeds p/16 exactly when θ is below this angle.
            let theta = 2.0 * (p as f64 / 32.0).acos();
            let level = forward(&bends, n, theta);
            assert!((level - level.round()).abs() > 1e-3, "rung {n} at {p}/16");
            // One value is the stretch, above 2. The comb rises from level
            // zero, so the turn angles below `theta` number its whole levels.
            let counted = values_above([1, 2, n - 4], p, 16);
            assert_eq!(counted, 1 + level.floor() as usize, "rung {n} at {p}/16");
        }
    }
}

#[test]
fn the_forward_comb_reverses_at_angle_zero_only_below_the_ninth_rung() {
    let bends = bends();
    // At angle zero the three kernels come to 2F′(1)/F(1) − 3 = −7, so the
    // comb's rate there is n − 9: minus the rung's determinant.
    let value: i64 = F.iter().sum();
    let slope: i64 = F.iter().zip(0..).map(|(c, k)| c * k).sum();
    assert_eq!(2 * slope / value - 3, -7);
    assert!((pull(&bends, 0.0) + 7.0).abs() < 1e-12);
    for n in 3..=30_i64 {
        let determinant = Cartan::e_series(n as usize).and_then(|rung| rung.determinant());
        assert_eq!(determinant, Some(-(n - 2 - 7)));
    }

    // Pair opposite powers in |F|² and in 2 Re(z F' conj(F)) − 3|F|².
    // Both are cubics in t = z + 1/z, so four distinct values suffice.
    for t in -2i64..=2 {
        let powers = [1, t, t * t - 2, t * t * t - 3 * t];
        let (mut d, mut n) = (0, 0);
        for (i, &a) in F.iter().enumerate() {
            for (j, &b) in F[..=i].iter().enumerate() {
                let term = a * b * powers[i - j];
                d += term;
                n += (i as i64 + j as i64 - 3) * term;
            }
        }
        // The minimum occurs only at t = 2; the positive factor there
        // gives the coefficient of θ² in the rate, hence 30θ³ in phase.
        let factor = (7 * t + 11).pow(2) + 5;
        assert_eq!(7 * (7 * d + n), (2 - t) * factor);
        if t == 2 {
            assert_eq!(factor, 7 * d * 3 * 30);
        }
        let u = 2 * t + 3;
        assert_eq!(8 * (15 * d - n), 1 + 11 * u + (107 - 15 * u) * u * u);
    }

    // Below nine the comb starts downhill and regains level zero at the first
    // turn angle, a full turn over the Coxeter number.
    for (n, coxeter) in [
        (3, 3.0),
        (4, 5.0),
        (5, 8.0),
        (6, 12.0),
        (7, 18.0),
        (8, 30.0),
    ] {
        let first = TAU / coxeter;
        assert!(forward(&bends, n, first).abs() < 1e-12);
        assert!(forward(&bends, n, first / 2.0) < 0.0);
    }

    // At nine it leaves level zero as the cube of the angle: the first turn
    // angle has reached zero and joined the root at one.
    for theta in [0.02, 0.05] {
        let cubic = forward(&bends, 9, theta) * TAU / (theta * theta * theta);
        assert!(29.0 < cubic && cubic < 30.5);
    }
}

#[test]
fn the_backward_comb_stops_reversing_between_rungs_fourteen_and_fifteen() {
    let bends = bends();
    // N/D has one stationary point in t = 2 cos θ. Read the peak with
    // the three kernels, independently of the bound 15D − N > 0.
    let slope = |t: f64| -((((t + 4.0) * t + 3.0) * t + 8.0) * t + 14.0);
    let peak = (crossing(slope, -2.0, 2.0) / 2.0).acos();
    assert!((peak.to_degrees() - 139.68).abs() < 0.01);
    assert!((pull(&bends, peak) - 14.2566).abs() < 1e-4);

    for m in 15..=40 {
        // The comb rises through (m − 1)/2 levels on the upper half circle,
        // and each whole level short of that is a root of the law itself.
        assert!((backward(&bends, m, PI) - (m as f64 - 1.0) / 2.0).abs() < 1e-12);
        for level in 1..=(m - 2) / 2 {
            let theta = crossing(|t| backward(&bends, m, t) - level as f64, 0.0, PI);
            let [re, im] = backward_law(&F, m, theta);
            assert!(
                re.abs() < 1e-12 && im.abs() < 1e-9,
                "rung {m} level {level}"
            );
        }
        // The law has degree m + 3, so four roots are off the circle.
        assert_eq!(roots_on_circle(&F, m), m - 1);
    }
}

#[test]
fn can_i_keep_my_clock_after_adding_a_site() {
    let bends = bends();
    // Only the middle case needs a reading. Its error is in turns.
    let keep = |n: usize, r: usize, k: f64, a: f64, laps: f64, left: f64, error: f64| {
        let run = laps * (r - n) as f64 * a;
        if run <= (r - 9) as f64 * left {
            return Some(true);
        }
        if run >= (r + 13) as f64 * left {
            return Some(false);
        }
        let excess = forward(&bends, r, a - left / laps) - k;
        if excess + error <= 0.0 {
            Some(true)
        } else if excess - error > 0.0 {
            Some(false)
        } else {
            None
        }
    };

    // Solve for the frequency only as a control. Check it against the
    // reciprocal law x^(r−2) F + R after removing its common half phase.
    let angle = |r: usize, k: f64| {
        let theta = if 2.0 * k == (r - 1) as f64 {
            PI
        } else {
            crossing(|t| forward(&bends, r, t) - k, 0.0, PI)
        };
        let wave = |shift: f64| ((r as f64 + shift) * theta / 2.0).sin();
        assert!((wave(1.0) - wave(-3.0) - wave(-5.0)).abs() < 1e-12);
        theta
    };
    let budget = PI / 2.0;
    for n in 9..=20 {
        for level in 1..=(n - 1) / 2 {
            let k = level as f64;
            let a = angle(n, k);
            let b = angle(n + 1, k);
            for h in 1..=20 {
                let laps = h as f64;
                let direct = laps * (a - b) <= budget;
                assert_eq!(keep(n, n + 1, k, a, laps, budget, 0.0), Some(direct));
            }
        }
    }

    let sixth = |h, error| keep(13, 14, 6.0, PI, h, budget, error);
    assert_eq!(sixth(2.0, 1.0), Some(true));
    assert_eq!(sixth(14.0, 1.0), Some(false));
    assert_eq!(sixth(6.0, 0.25), None);
    assert_eq!(sixth(6.0, 0.0), Some(true));
    assert_eq!(sixth(7.0, 0.0), Some(false));

    // The second change does not buy a fresh quarter turn.
    let spent = 6.0 * (PI - angle(14, 6.0));
    let next = 2.0 * (PI - angle(15, 6.0));
    assert!(spent < budget && next < budget && spent + next > budget);
    assert_eq!(keep(13, 15, 6.0, PI, 2.0, budget - spent, 0.0), Some(false));
}

#[test]
fn a_backward_rung_returns_when_its_reversed_stretch_holds_a_whole_level() {
    let bends = bends();
    // The numerator of the rate is cubic in 2 cos θ. Two sign changes
    // therefore bracket all its interior roots, even on rung fourteen.
    let inside = (-19.0_f64 / 25.0).acos();

    let mut held = Vec::new();
    for m in 2..=14 {
        let rate = |theta| m as f64 - pull(&bends, theta);
        assert!(rate(0.0) > 0.0 && rate(inside) < 0.0 && rate(PI) > 0.0);
        let top = backward(&bends, m, crossing(rate, 0.0, inside));
        let bottom = backward(&bends, m, crossing(rate, inside, PI));
        assert!(bottom < top && top - bottom < 1.0);
        if m == 2 {
            // The top touches level one: the doubled root at a third turn.
            assert!((top - 1.0).abs() < 1e-9 && bottom < 0.5);
            held.push((m, 1));
            continue;
        }
        let whole = top.floor();
        assert!(top - whole > 1e-3 && (bottom - bottom.round()).abs() > 1e-3);
        if bottom < whole {
            held.push((m, whole as usize));
        }
    }
    assert_eq!(held, [(2, 1), (3, 1), (5, 2), (8, 3), (13, 5)]);
    // Level over rung: each fraction is the Farey neighbour of the next.
    for pair in held.windows(2) {
        assert_eq!((pair[0].1 * pair[1].0).abs_diff(pair[0].0 * pair[1].1), 1);
    }

    // The held level is crossed three times. At eight and thirteen the three
    // angles belong to three different cyclotomic factors of the law.
    for (m, level, angles) in [
        (8, 3.0, [120.0_f64, 144.0, 150.0]),
        (13, 5.0, [135.0, 140.0, 144.0]),
    ] {
        for angle in angles {
            assert!((backward(&bends, m, angle.to_radians()) - level).abs() < 1e-12);
        }
    }

    // Rung one reverses all the way to the half turn, where its law
    // (x + 1)³ has its only roots; from fifteen on nothing reverses.
    let turning = ((1.0 - 3.0_f64.sqrt()) / 2.0).acos();
    assert!((pull(&bends, turning) - 1.0).abs() < 1e-12);
    assert!(backward(&bends, 1, PI).abs() < 1e-12);
}

#[test]
fn past_its_summed_kernel_peaks_a_backward_ladder_keeps_a_fixed_count_off_the_circle() {
    // Three short-arm ceilings, plastic, Narayana's number and golden, each
    // with its other conjugates inside the circle at one shared modulus, and
    // the first rung past the sum of those conjugates' kernel peaks.
    let ceilings: [(&[i64], f64, usize); 3] = [
        (&F, 1.3, 29),
        (&[-1, 0, -1, 1], 1.5, 21),
        (&[-1, -1, 1], 1.6, 5),
    ];
    for (h, start, first) in ceilings {
        let inside = h.len() as f64 - 2.0;
        let modulus = real_root(h, start).powf(-1.0 / inside);
        let peaks = inside * (1.0 + modulus) / (1.0 - modulus);
        assert_eq!(peaks.floor() as usize + 1, first);
        // From there the comb of h − x^m·h* rises everywhere: of its m + d
        // roots all but 2(d − 1) are on the circle, where d is the degree.
        for m in first..first + 20 {
            assert_eq!(roots_on_circle(h, m) + 2 * (h.len() - 2), m + h.len() - 1);
        }
    }
}

#[test]
fn a_rungs_lap_keeps_a_sum_of_squares_with_one_time_forward_and_two_backward() {
    for rung in rungs() {
        let (k, d) = (rung.form(), rung.lap());
        let size = k.len();
        assert_eq!(product(&product(&transposed(&d), &k), &d), k);

        // The squared coordinates diagonalise the form, with these signs.
        let (delay, _) = rung.rule();
        let g = rung.squares();
        let mut signs = identity(size);
        for (t, end) in rung.ends().into_iter().enumerate() {
            signs[delay + t][delay + t] = end;
        }
        assert_eq!(product(&product(&transposed(&g), &signs), &g), k);

        // The list of ones is fixed. Its square is the comb's rate at angle
        // zero: the breaks, the two outer ends, less three squared.
        assert!(d.iter().all(|row| row.iter().sum::<i64>() == 1));
        let square: i64 = k.iter().flatten().sum();
        match rung {
            Rung::Forward(n) => assert_eq!(square, n as i64 - 9),
            Rung::Backward(m) => assert_eq!(square, m as i64 + 7),
        }
    }
}

#[test]
fn the_forms_inverse_is_one_sequence_read_upward_forward_and_downward_backward() {
    let reach = 44;
    let s = two_sided(reach);
    for rung in rungs() {
        let k = rung.form();
        let inverse = (0..k.len())
            .map(|i| {
                (0..k.len())
                    .map(|j| match rung {
                        Rung::Forward(_) => s[reach + i.abs_diff(j)],
                        Rung::Backward(_) => -s[reach - i.abs_diff(j)],
                    })
                    .collect()
            })
            .collect();
        assert_eq!(product(&k, &inverse), identity(k.len()));
    }
    // Upward the sequence keeps one sign, as a stretch does; downward every
    // four neighbours hold both signs, as a spiral's do.
    assert!(s[reach + 1..].iter().all(|&term| term <= 0));
    assert!(
        s[..reach]
            .windows(4)
            .all(|four| four.iter().any(|&term| term < 0) && four.iter().any(|&term| term > 0))
    );
}

#[test]
fn the_forward_form_is_the_blown_up_planes_lattice_under_its_coxeter_lap() {
    let reach = 40;
    let s = two_sided(reach);
    // Classes (ℓ; e_1, …, e_n) with the intersection product's sign reversed.
    let dot = |a: &[i64], b: &[i64]| -> i64 {
        a[1..].iter().zip(&b[1..]).map(|(x, y)| x * y).sum::<i64>() - a[0] * b[0]
    };
    for n in 3..=reach {
        // The mirrors ℓ − e_1 − e_2 − e_3 and e_i − e_(i+1), applied in turn.
        let mirrors = mirrors(n);
        let lap = |class: &[i64]| {
            let mut next = class.to_vec();
            for mirror in &mirrors {
                let along = dot(&next, mirror);
                for (entry, m) in next.iter_mut().zip(mirror) {
                    *entry -= along * m;
                }
            }
            next
        };
        // The laps of the first exceptional class.
        let mut laps = vec![vec![0; n + 1]];
        laps[0][1] = 1;
        for step in 0..=n {
            laps.push(lap(&laps[step]));
        }

        // Their products are the sequence, a matrix of determinant ±1, so
        // the first n + 1 are a basis; the law closes them on the next.
        for (i, a) in laps.iter().enumerate().take(n + 1) {
            for (j, b) in laps.iter().enumerate().take(n + 1) {
                assert_eq!(dot(a, b), s[reach + i.abs_diff(j)]);
            }
        }
        let law = Rung::Forward(n).law();
        for class in 0..=n {
            let closed: i64 = law.iter().zip(&laps).map(|(p, lap)| p * lap[class]).sum();
            assert_eq!(closed, 0);
        }

        // The list of ones is the canonical vector (−3; 1, …, 1).
        let mut fixed = vec![0; n + 1];
        for (row, lap) in Rung::Forward(n).form().iter().zip(&laps) {
            let weight: i64 = row.iter().sum();
            for (entry, x) in fixed.iter_mut().zip(lap) {
                *entry += weight * x;
            }
        }
        assert!(fixed[0] == -3 && fixed[1..].iter().all(|&x| x == 1));

        // A vector's products with the classes are the squared coordinates:
        // e_n, …, e_3, negated, give the delay line, e_1 and e_2 the outer
        // two words and ℓ the sum. The lap of a class says how the inverse
        // lap moves the product with it, and that is the line and junction.
        let classes = identity(n + 1);
        let mut reads = vec![vec![0; n + 1]; n + 1];
        for (t, row) in reads.iter_mut().enumerate().take(n - 2) {
            row[n - t] = -1;
        }
        (reads[n - 2][1], reads[n - 1][2], reads[n][0]) = (1, 1, 1);
        let images: Matrix = classes.iter().map(|class| lap(class)).collect();
        assert_eq!(
            product(&reads, &images),
            product(&Rung::Forward(n).step(), &reads)
        );
    }
}

#[test]
fn of_three_ceilings_only_plastics_gives_its_lines_a_form_of_determinant_one() {
    // Plastic, Narayana's number and golden, each with the determinant of
    // its own form.
    let ceilings: [(&[i64], i64); 3] = [(&F, -1), (&[-1, 0, -1, 1], -3), (&[-1, -1, 1], -4)];
    for (ceiling, expected) in ceilings {
        let end = form_of(ceiling);
        assert_eq!(determinant(&end), expected);

        // A line of any length adds squared breaks of the ceiling's rule and
        // keeps that end form on the last entries. The breaks lead with a
        // one, so the determinant is the end form's at every length.
        for delay in 1..=12 {
            let mut a = vec![0; delay];
            a.extend(ceiling);
            let size = a.len() - 1;
            let (mut breaks, mut squares) = (identity(size), identity(size));
            for (t, row) in breaks.iter_mut().enumerate().take(delay) {
                for (entry, c) in row[t..].iter_mut().zip(ceiling.iter().rev()) {
                    *entry = *c;
                }
            }
            for (row, kept) in squares[delay..].iter_mut().zip(&end) {
                row[delay..].copy_from_slice(kept);
            }
            assert_eq!(
                product(&product(&transposed(&breaks), &squares), &breaks),
                form_of(&a)
            );
        }
    }
}

#[test]
fn the_stretch_piles_up_at_plastic_and_its_null_directions_are_waves_along_the_classes() {
    let rho = real_root(&F, 1.3);
    // A forward rung's stretch: its law's root between 1.1 and plastic.
    let stretch = |n: usize| {
        let law = Rung::Forward(n).law();
        let value = |x: f64| law.iter().rev().fold(0.0, |sum, &c| sum * x + c as f64);
        let (mut below, mut above) = (1.1, rho);
        for _ in 0..60 {
            let middle = (below + above) / 2.0;
            if value(middle) < 0.0 {
                below = middle;
            } else {
                above = middle;
            }
        }
        (below + above) / 2.0
    };

    // The junction answers a mode with F*/F, whose one pole outside the
    // circle is plastic. The gap to plastic, scaled by the line's gain
    // there, falls to that pole's residue.
    let residue = rho.powi(4) / (3.0 * rho * rho - 1.0);
    let mut scaled = f64::INFINITY;
    for n in 10..=60 {
        let next = (rho - stretch(n)) * rho.powi(n as i32 - 2);
        assert!(residue < next && next < scaled);
        scaled = next;
    }
    assert!((scaled / residue - 1.0).abs() < 1e-5);

    // The mode a_i = x^i written in the classes (ℓ; e_1, …, e_n): the line
    // on e_n, …, e_3, then the junction's three words.
    let mode = |n: usize, x: f64| -> Vec<f64> {
        let list: Vec<f64> = (0..=n).map(|i| x.powi(i as i32)).collect();
        let squared: Vec<f64> = Rung::Forward(n)
            .squares()
            .iter()
            .map(|row| row.iter().zip(&list).map(|(g, a)| *g as f64 * a).sum())
            .collect();
        let mut class = vec![0.0; n + 1];
        for (t, b) in squared.iter().enumerate().take(n - 2) {
            class[n - t] = -b;
        }
        (class[1], class[2], class[0]) = (squared[n - 2], squared[n - 1], -squared[n]);
        class
    };
    // The mirrors named by `order`, applied in turn.
    let mirrored = |class: &[f64], mirrors: &Matrix, order: &[usize]| -> Vec<f64> {
        let mut next = class.to_vec();
        for &i in order {
            let mirror: Vec<f64> = mirrors[i].iter().map(|&m| m as f64).collect();
            let along = next[1..]
                .iter()
                .zip(&mirror[1..])
                .map(|(x, m)| x * m)
                .sum::<f64>()
                - next[0] * mirror[0];
            for (entry, m) in next.iter_mut().zip(&mirror) {
                *entry -= along * m;
            }
        }
        next
    };
    let scales = |after: &[f64], before: &[f64], factor: f64| {
        let size = before.iter().fold(0.0_f64, |most, x| most.max(x.abs()));
        after
            .iter()
            .zip(before)
            .all(|(a, b)| (a - factor * b).abs() < 1e-9 * size)
    };
    for n in [10, 16, 24] {
        let lambda = stretch(n);
        let mirrors = mirrors(n);

        // The lap shrinks the mode of λ by λ, and that eigenvector falls by
        // λ per class from e_3 to e_n.
        let ascending: Vec<usize> = (0..n).collect();
        let ours = mode(n, lambda);
        let lapped = mirrored(&ours, &mirrors, &ascending);
        assert!(scales(&lapped, &ours, 1.0 / lambda));
        assert!((3..n).all(|i| (ours[i] / ours[i + 1] - lambda).abs() < 1e-9));

        // With the cycle run the other way, the eigenvector the lap shrinks
        // by λ is the Cremona mirror of the mode of 1/λ. It rises by λ per
        // class from e_4 to e_n.
        let descending: Vec<usize> = core::iter::once(0).chain((1..n).rev()).collect();
        let theirs = mirrored(&mode(n, 1.0 / lambda), &mirrors, &[0]);
        let lapped = mirrored(&theirs, &mirrors, &descending);
        assert!(scales(&lapped, &theirs, 1.0 / lambda));
        assert!((4..n).all(|i| (theirs[i + 1] / theirs[i] - lambda).abs() < 1e-9));
    }
}

#[test]
fn the_combs_rate_at_an_angle_is_the_square_of_the_laps_eigenvector_there() {
    let bends = bends();
    let forms: Vec<(Rung, Matrix)> = rungs().map(|rung| (rung, rung.form())).collect();
    for step in 1..40 {
        let theta = PI * step as f64 / 40.0;
        let c = theta.cos();
        // |F|² on the circle, and the bend's rate in closed form.
        let weight = 5.0 + 8.0 * c - 4.0 * c * c - 8.0 * c * c * c;
        let bend = pull(&bends, theta);
        assert!((bend * weight - (1.0 - 4.0 * c - 4.0 * c * c)).abs() < 1e-10);
        for (rung, form) in &forms {
            let rate = match *rung {
                Rung::Forward(n) => n as f64 - 2.0 + bend,
                Rung::Backward(m) => m as f64 - bend,
            };
            assert!((square_at(form, theta) - weight * rate).abs() < 1e-9);
        }
    }

    // Backward rung m's square at cos θ = p/q, times q³, in exact integers.
    let scaled = |m: i64, p: i64, q: i64| {
        m * (5 * q * q * q + 8 * p * q * q - 4 * p * p * q - 8 * p * p * p)
            - (q * q * q - 4 * p * q * q - 4 * p * p * q)
    };
    // Rung fourteen's comb turns round at cos θ = −3/4 and falls just past
    // it, where rung fifteen's still rises.
    assert_eq!(scaled(14, -3, 4), 0);
    assert!(scaled(14, -19, 25) < 0 && scaled(15, -19, 25) > 0);
}

#[test]
fn where_a_rungs_time_directions_sit_decides_whether_it_turns_drifts_or_travels() {
    let exact_order = |rung: Rung, order: usize| {
        let d = rung.lap();
        let one = identity(d.len());
        power(&d, order) == one
            && (2..=order)
                .filter(|&p| order.is_multiple_of(p))
                .all(|p| power(&d, order / p) != one)
    };

    // Forward below nine the one time direction is the fixed list, and the
    // lap turns the rest with the rung's finite order.
    for (n, order) in [(3, 6), (4, 5), (5, 8), (6, 12), (7, 18), (8, 30)] {
        assert!(exact_order(Rung::Forward(n), order));
    }
    // At nine the fixed list is null and the lap drifts: one block of three.
    let nine = Rung::Forward(9).lap();
    assert!(!is_zero(&drift(&nine, 30, 2)) && is_zero(&drift(&nine, 30, 3)));

    // Backward, a returning rung has every root simple on the circle. One
    // clock has negative square, the middle crossing of the held level; the
    // other turn angles, in degrees, are positive.
    let returns: [(usize, usize, f64, &[f64]); 4] = [
        (3, 10, 144.0, &[72.0, 180.0]),
        (5, 24, 135.0, &[45.0, 120.0, 180.0]),
        (8, 60, 144.0, &[30.0, 72.0, 120.0, 150.0]),
        (
            13,
            360,
            140.0,
            &[20.0, 45.0, 72.0, 100.0, 135.0, 144.0, 180.0],
        ),
    ];
    for (m, order, clock, others) in returns {
        assert!(exact_order(Rung::Backward(m), order));
        let form = Rung::Backward(m).form();
        // The fixed list, the clock's two directions, then one direction at
        // the half turn and two at every other angle fill the rung.
        let directions: usize = others.iter().map(|&a| if a == 180.0 { 1 } else { 2 }).sum();
        assert_eq!(3 + directions, form.len());
        assert!(square_at(&form, clock.to_radians()) < -0.1);
        assert!(
            others
                .iter()
                .all(|angle| square_at(&form, angle.to_radians()) > 0.1)
        );
    }

    // Rungs two and one have a repeated root with a null eigenvector, and
    // the lap drifts there as it does at nine: blocks of two and of three.
    let (two, one) = (Rung::Backward(2), Rung::Backward(1));
    assert!(square_at(&two.form(), TAU / 3.0).abs() < 1e-12);
    assert!(!is_zero(&drift(&two.lap(), 3, 1)) && is_zero(&drift(&two.lap(), 3, 2)));
    assert!(square_at(&one.form(), PI).abs() < 1e-12);
    assert!(!is_zero(&drift(&one.lap(), 2, 2)) && is_zero(&drift(&one.lap(), 2, 3)));
}

#[test]
fn a_rung_is_a_delay_line_closed_through_one_junction_whose_port_backward_turns_round() {
    for rung in rungs() {
        // In the squared coordinates the lap is the line and the junction.
        let g = rung.squares();
        assert_eq!(product(&g, &rung.lap()), product(&rung.step(), &g));
    }

    // The rung number is only the line's length. Two junctions serve every
    // rung, and each is the other with its port turned round.
    let (forward, backward) = (Rung::Forward(3), Rung::Backward(1));
    assert_eq!(reversed(&forward.junction()), backward.junction());
    assert_eq!(reversed(&backward.junction()), forward.junction());

    // A junction keeps the port's square plus the store of its three words,
    // and turning the port round reverses the store's sign against the port.
    for rung in [forward, backward] {
        let junction = rung.junction();
        let mut signs = identity(4);
        for (t, end) in rung.ends().into_iter().enumerate() {
            signs[1 + t][1 + t] = end;
        }
        assert_eq!(
            product(&product(&transposed(&junction), &signs), &junction),
            signs
        );
    }
    assert!(
        forward
            .ends()
            .iter()
            .zip(backward.ends())
            .all(|(f, b)| *f == -b)
    );

    // Closed on a one-word line the junction is the whole lap: forward rung
    // three, a turn of order six, and backward rung one, the drift.
    let (turn, slide) = (forward.junction(), backward.junction());
    let one = identity(4);
    assert!(power(&turn, 6) == one && power(&turn, 2) != one && power(&turn, 3) != one);
    assert!(!is_zero(&drift(&slide, 2, 2)) && is_zero(&drift(&slide, 2, 3)));
}
