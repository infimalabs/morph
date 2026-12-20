use std::array;

#[path = "arrangement/relay.rs"]
mod relay;

const N: usize = 6;
const ORDER: [usize; N] = [0, 1, 2, 3, 4, 5];
const REWIRED: [usize; N] = [0, 1, 2, 4, 3, 5];
const A: Loads = [60, 40, 40, 60, 20, 40];
const B: Loads = [60, 40, 40, 20, 60, 40];
const BOTH: u8 = 0b11;
const MOVES: [Step; 2] = [Step::Small, Step::Large];

type Loads = [i64; N];

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Step {
    Hold,
    Small,
    Large,
}

impl Step {
    fn ratio(self) -> (i64, i64) {
        match self {
            Self::Hold => (0, 1),
            Self::Small => (1, 20),
            Self::Large => (3, 5),
        }
    }
}

#[derive(Clone, Copy)]
struct Limits {
    available: Loads,
    cap: Loads,
}

fn limits(load: Loads) -> Limits {
    Limits {
        available: load,
        cap: [80; N],
    }
}

fn square(x: i64) -> i64 {
    x * x
}

fn norm(load: Loads) -> i64 {
    load.into_iter().map(square).sum()
}

// Independent stepping route: create each transfer once, then debit and credit
// its endpoints against the same opening allocation. No summary is consulted.
fn trial(
    load: Loads,
    limits: Limits,
    order: [usize; N],
    (a, b): (i64, i64),
    exact: bool,
) -> Option<(Loads, i64)> {
    let mut out = [0; N];
    let mut inc = [0; N];
    for (i, j) in edges(order) {
        let (from, to) = if load[i] >= load[j] { (i, j) } else { (j, i) };
        let scaled = a * (load[from] - load[to]);
        if exact && scaled % b != 0 {
            return None;
        }
        out[from] += scaled / b;
        inc[to] += scaled / b;
    }
    let next = array::from_fn(|i| load[i] - out[i] + inc[i]);
    (0..N)
        .all(|i| out[i] <= limits.available[i] && next[i] <= limits.cap[i])
        .then(|| (next, out.into_iter().sum()))
}

fn edges(order: [usize; N]) -> impl Iterator<Item = (usize, usize)> {
    (0..N).map(move |i| (order[i], order[(i + 1) % N]))
}

// Multiply all three moments by N² so even a fractional mean is exact.
fn moments(x: Loads) -> [i64; 3] {
    let n = N as i64;
    let edge: i64 = edges(ORDER).map(|(i, j)| square(x[i] - x[j])).sum();
    let lap: i64 = (0..N)
        .map(|i| square(2 * x[i] - x[(i + N - 1) % N] - x[(i + 1) % N]))
        .sum();
    [n * norm(x) - square(x.iter().sum()), n * edge, n * lap]
}

fn direct(load: Loads, lim: Limits, order: [usize; N], menu: u8, price: i64) -> (Step, Loads) {
    let mut best = (0, Step::Hold, load);
    for (k, step) in MOVES.into_iter().enumerate() {
        if menu & (1 << k) != 0
            && let Some((next, moved)) = trial(load, lim, order, step.ratio(), true)
        {
            let score = norm(next) - norm(load) + price * moved;
            if score < best.0 {
                best = (score, step, next);
            }
        }
    }
    (best.1, best.2)
}

#[test]
fn opposite_changes_and_separate_worker_limits() {
    let [i, e, fa] = moments(A);
    let [j, f, fb] = moments(B);
    assert_eq!((i, e), (j, f));
    assert_ne!(fa, fb);
    for (load, changes, choice, final_load) in [
        (A, [-296, -384], Step::Large, [36, 52, 52, 24, 56, 40]),
        (B, [-292, 192], Step::Small, [58, 41, 39, 23, 57, 42]),
    ] {
        for (step, delta) in MOVES.into_iter().zip(changes) {
            let (next, _) = trial(load, limits(load), ORDER, step.ratio(), true).unwrap();
            assert_eq!(norm(next) - norm(load), delta);
            assert_eq!(next.iter().sum::<i64>(), load.iter().sum::<i64>());
        }
        assert_eq!(
            direct(load, limits(load), ORDER, BOTH, 1),
            (choice, final_load)
        );
    }

    let mut bound = limits(A);
    bound.cap[2] = 45; // A's large step reduces dispersion but sends site 2 to 52.
    assert_eq!(direct(A, bound, ORDER, BOTH, 1).0, Step::Small);
    assert_eq!(relay::summarize(A, bound, ORDER, BOTH, 1), Step::Small);
    bound.available[3] = 2; // Cannot promise 3 units on the smaller step either.
    assert_eq!(relay::summarize(A, bound, ORDER, BOTH, 1), Step::Hold);

    let indivisible = [2, 1, 1, 1, 1, 1];
    assert_eq!(
        direct(indivisible, limits(indivisible), ORDER, BOTH, 1).0,
        Step::Hold
    );
    assert_eq!(
        relay::summarize(indivisible, limits(indivisible), ORDER, BOTH, 1),
        Step::Hold
    );
}

#[test]
fn three_moments_predict_only_the_fixed_ideal_dispersion() {
    for mut load in [A, B] {
        let [i, e, f] = moments(load);
        // Modal powers at eigenvalues 1, 3, 4, scaled by another factor of six.
        let mut powers = [
            f - 7 * e + 12 * i,
            3 * (-f + 5 * e - 4 * i),
            2 * (f - 4 * e + 3 * i),
        ];
        assert!(powers.iter().all(|&p| p >= 0));
        for (a, b) in [(1, 2), (3, 5), (1, 3), (1, 20)] {
            let prior = moments(load)[0];
            let scaled = load.map(|x| b * x);
            load = trial(
                scaled,
                Limits {
                    available: scaled,
                    cap: [i64::MAX; N],
                },
                ORDER,
                (a, b),
                true,
            )
            .unwrap()
            .0;
            for (power, lambda) in powers.iter_mut().zip([1, 3, 4]) {
                *power *= square(b - a * lambda);
            }
            let [i, e, f] = moments(load);
            assert_eq!(6 * i, powers.iter().sum::<i64>());
            assert_eq!(6 * e, powers[0] + 3 * powers[1] + 4 * powers[2]);
            assert_eq!(6 * f, powers[0] + 9 * powers[1] + 16 * powers[2]);
            if 2 * a <= b {
                assert!(i <= b * b * prior);
            }
        }
    }

    let mut rotated = A;
    rotated.rotate_left(1);
    assert_eq!(moments(A), moments(rotated));
    assert_ne!(
        direct(A, limits(A), ORDER, BOTH, 1).1,
        direct(rotated, limits(rotated), ORDER, BOTH, 1).1
    );
    let (u, v) = (REWIRED.map(|i| A[i]), REWIRED.map(|i| rotated[i]));
    assert_ne!(moments(u)[2], moments(v)[2]);

    let u = [7, 0, -7, -7, 0, 7].map(|x| x + 10);
    let v = [8, 3, -5, -8, -3, 5].map(|x| x + 10);
    assert_eq!(moments(u), moments(v));
    // An explicit alternative that rounds every unsigned edge transfer down.
    let rounded = |x| trial(x, limits(x), ORDER, (1, 8), false).unwrap().0;
    assert_eq!(rounded(u), u);
    assert!(moments(rounded(v))[0] < moments(v)[0]);
}

#[test]
fn changing_chart_preserves_the_metric_not_an_imposed_price() {
    let radial = |r: f64| (r - 1.0).powi(2) + (2.0 - r).powi(2);
    let transported = |s: f64| radial(s.sqrt());
    let flat = |s: f64| (s - 1.0).powi(2) + (4.0 - s).powi(2);
    let r = (1.0 + 2.0) / 2.0;
    let s = (1.0 + 4.0) / 2.0;
    assert!(transported(r * r) < transported(s));
    assert!(flat(s) < flat(r * r));

    let original = moments(A);
    let enlarged = moments(A.map(|x| 2 * x));
    assert_eq!(enlarged, original.map(|m| 4 * m));
    let absolute_limit = 2 * original[0];
    assert!(original[0] < absolute_limit && enlarged[0] > absolute_limit);
}
