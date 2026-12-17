//! The companion step has characteristic x³ + ax² + bx − 1: tr T = −a,
//! tr T⁻¹ = b. Five readings give two linear equations. If independent,
//! they interpolate the five exactly; test that inferred step on a withheld tick.
use super::LAWS;

/// Words in each generated history.
const TICKS: usize = 12;

/// An exact reading of the signed quadratic and linear coefficients.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Fit {
    /// (a, b) = (a/den, b/den) in lowest terms with den > 0.
    Unique { a: i128, b: i128, den: i128 },
    /// A line of steps, or every step, carries the words.
    Underdetermined,
    /// No unit-determinant step carries the words.
    Inconsistent,
}

impl Fit {
    fn point(a: i128, b: i128, den: i128) -> Self {
        let g = gcd(gcd(a, b), den) * den.signum();
        Self::Unique {
            a: a / g,
            b: b / g,
            den: den / g,
        }
    }

    /// The reading of the same words in reverse order.
    fn reversed(self) -> Self {
        match self {
            Self::Unique { a, b, den } => Self::Unique { a: -b, b: -a, den },
            other => other,
        }
    }
}

fn gcd(a: i128, b: i128) -> i128 {
    if b == 0 { a.abs() } else { gcd(b, a % b) }
}

/// Solve m·(a, b) = r exactly, telling a line of solutions from none.
fn solve([[p, q], [r, s]]: [[i128; 2]; 2], [u, v]: [i128; 2]) -> Fit {
    let det = p * s - q * r;
    if det != 0 {
        return Fit::point(u * s - q * v, p * v - u * r, det);
    }
    let consistent = if [p, q, r, s] == [0; 4] {
        [u, v] == [0; 2]
    } else {
        p * v == u * r && q * v == u * s
    };
    if consistent {
        Fit::Underdetermined
    } else {
        Fit::Inconsistent
    }
}

/// The step through five consecutive words: x₃ − x₀ = −a·x₂ − b·x₁, twice.
pub(crate) fn read(words: [i64; 5]) -> Fit {
    let [x0, x1, x2, x3, x4] = words.map(i128::from);
    solve([[-x2, -x1], [-x3, -x2]], [x3 - x0, x4 - x1])
}

/// Exact least squares over every four-word stencil of a span.
pub(crate) fn fit(words: &[i64]) -> Fit {
    let [pp, pq, qq, pt, qt] = words.windows(4).fold([0; 5], |[pp, pq, qq, pt, qt], w| {
        let [x0, x1, x2, x3]: [i128; 4] = core::array::from_fn(|i| w[i].into());
        let (p, q, t) = (-x2, -x1, x3 - x0);
        [pp + p * p, pq + p * q, qq + q * q, pt + p * t, qt + q * t]
    });
    solve([[pp, pq], [pq, qq]], [pt, qt])
}

fn backward(words: &[i64]) -> Vec<i64> {
    words.iter().rev().copied().collect()
}

fn history(seed: [i64; 3], next: impl Fn([i64; 3]) -> i64) -> Vec<i64> {
    let mut words = seed.to_vec();
    while words.len() < TICKS {
        let n = words.len();
        words.push(next([words[n - 3], words[n - 2], words[n - 1]]));
    }
    words
}

pub(super) fn run() {
    let seeds = (0..27).map(|code: i64| [code % 3, code / 3 % 3, code / 9].map(|d| d - 1));
    for law in LAWS {
        let want = if law.reciprocal {
            Fit::point(i128::from(law.q), 0, 1)
        } else {
            Fit::point(0, -i128::from(law.q), 1)
        };
        let allowed = [want, Fit::Underdetermined];
        let mut identified = 0;
        for seed in seeds.clone() {
            let words = history(seed, |state| law.next(state));
            for w in words.windows(5) {
                let w: [i64; 5] = w.try_into().unwrap();
                let got = read(w);
                assert!(allowed.contains(&got), "{law:?} {w:?}");
                identified += usize::from(got == want);
                let mut back = w;
                back.reverse();
                assert_eq!(read(back), got.reversed());
            }
            assert_eq!(fit(&backward(&words)), fit(&words).reversed());
        }
        assert!(identified > 0, "{law:?}");
    }
    let smooth = [Fit::point(-3, 3, 1), Fit::Underdetermined];
    for c in seeds.clone() {
        let w = core::array::from_fn(|n| {
            let n = n as i64;
            c[0] + c[1] * n + c[2] * n * n
        });
        assert!(smooth.contains(&read(w)), "{w:?}");
    }
    assert_ne!(read([0, 1, 8, 27, 64]), smooth[0]);
    // For equal traces t, x³ − tx² + tx − 1 = (x − 1)(x² − (t − 1)x + 1).
    for (t, period) in [
        (-1, None),
        (0, Some(3)),
        (1, Some(4)),
        (2, Some(6)),
        (3, None),
    ] {
        let words = history([1, 0, 0], |[x0, x1, x2]| t * x2 - t * x1 + x0);
        let found = (1..=TICKS / 2).find(|&p| words.iter().zip(&words[p..]).all(|(x, y)| x == y));
        assert_eq!(found, period, "equal traces {t}");
    }
    // Padding a bounded transient adds time, not information to the fit.
    let mut pulse = [0; 512];
    pulse[0] = 1;
    pulse[2] = 1;
    assert_eq!(fit(&pulse), Fit::point(1, 0, 1));
    let sse: i64 = pulse.windows(4).map(|w| (w[3] - w[0] + w[2]).pow(2)).sum();
    assert_eq!(sse, 1);
    pulse.reverse();
    assert_eq!(fit(&pulse), Fit::point(0, -1, 1));
    println!(
        "bounded zero-padded pulse: fitted (1,0), reversed (0,-1), squared residual {sse}; extra zeros cannot test a growth law"
    );
    println!(
        "x³ + ax² + bx − 1: forward q reads (0,-q), reciprocal r reads (r,0); reversed words give (-b,-a)"
    );
    println!(
        "identified degree <= 2 reads (-3,3); equal traces 0,1,2 give periods 3,4,6; T is unipotent at (-3,3), only T² at (1,-1)"
    );
}

/// The trace plane on a measured record: per-interval outcomes and one span.
pub(crate) fn measured(calibration: &[i64], scored: &[i64]) {
    let mut outcomes = [0usize; 3];
    for w in scored.windows(5) {
        outcomes[match read(w.try_into().unwrap()) {
            Fit::Unique { .. } => 0,
            Fit::Underdetermined => 1,
            Fit::Inconsistent => 2,
        }] += 1;
    }
    let [unique, under, none] = outcomes;
    println!(
        "scored five-word intervals: {unique} unique, {under} underdetermined, {none} inconsistent"
    );
    let span = fit(calibration);
    assert_eq!(fit(&backward(calibration)), span.reversed());
    if let Fit::Unique { a, b, den } = span {
        let [a, b] = [a, b].map(|t| t as f64 / den as f64);
        let gap = -a - b;
        println!("calibration minute as one span: (a, b) = ({a:.5}, {b:.5}), trace gap {gap:.1e}");
    }
}
