//! Newton's square-root tick read on the pump's stereographic chart
//! `c = (x − 1)/(x + 1)`, where it is plain squaring (Schröder, Cayley).

type Complex = [f64; 2];

fn mul(a: Complex, b: Complex) -> Complex {
    [a[0] * b[0] - a[1] * b[1], a[0] * b[1] + a[1] * b[0]]
}

fn div(a: Complex, b: Complex) -> Complex {
    let norm = b[0] * b[0] + b[1] * b[1];
    let top = mul(a, [b[0], -b[1]]);
    [top[0] / norm, top[1] / norm]
}

// One Newton tick for x² − a: x ↦ (x + a/x)/2.
fn tick(x: Complex, a: f64) -> Complex {
    let back = div([a, 0.0], x);
    [(x[0] + back[0]) / 2.0, (x[1] + back[1]) / 2.0]
}

fn chart(x: Complex) -> Complex {
    div([x[0] - 1.0, x[1]], [x[0] + 1.0, x[1]])
}

fn gap(a: Complex, b: Complex) -> f64 {
    (a[0] - b[0]).hypot(a[1] - b[1])
}

#[test]
fn the_square_root_tick_squares_the_chart() {
    // Real starts on both sides of zero and inside and outside the unit
    // interval, and two nonreal starts. Reading c from x cancels in x − 1
    // near 1 and in x + 1 near −1, so the relative tolerance 1e−14 is scaled
    // by max(|c|, 1/|c|).
    for start in [
        [3.0, 0.0],
        [0.4, 0.0],
        [-2.5, 0.0],
        [-0.3, 0.0],
        [0.3, 0.8],
        [-1.7, -0.6],
    ] {
        let first = chart(start);
        let (mut x, mut power) = (start, first);
        for k in 1..=3 {
            x = tick(x, 1.0);
            power = mul(power, power);
            let scale = power[0].hypot(power[1]);
            let conditioning = scale.max(1.0 / scale);
            assert!(
                gap(chart(x), power) <= 1e-14 * scale * conditioning,
                "{start:?} tick {k}"
            );
        }
    }
    // The imaginary axis is the unit circle of the chart, the Julia set:
    // the tick stays on it and doubles the chart angle.
    let mut x = [0.0, 2.0];
    let mut angle = chart(x)[1].atan2(chart(x)[0]);
    for _ in 0..6 {
        x = tick(x, 1.0);
        angle = (2.0 * angle + std::f64::consts::PI).rem_euclid(std::f64::consts::TAU)
            - std::f64::consts::PI;
        let c = chart(x);
        assert!(x[0] == 0.0 && (c[0].hypot(c[1]) - 1.0).abs() < 1e-13);
        assert!((c[1].atan2(c[0]) - angle).abs() < 1e-11);
    }
    // Opposite chart signs merge. This descends to u=c², not an
    // equivariance of the Newton state with respect to inversion.
    let (x, inverse) = ([2.0, 0.0], [0.5, 0.0]);
    let landing = tick(x, 1.0);
    assert_eq!(landing, [1.25, 0.0]);
    assert_eq!(tick(inverse, 1.0), landing);
    assert_eq!(div([1.0, 0.0], landing), [0.8, 0.0]);
    let u = |x| {
        let c = chart(x);
        mul(c, c)
    };
    assert_eq!(u(x), u(inverse));
    assert!(gap(u(x), [1.0 / 9.0, 0.0]) < 1e-16);
    assert!(gap(u(landing), mul(u(x), u(x))) < 1e-16);
    // The fixed states have c=0 and c=∞, not the scalar units ±1.
    for root in [-1.0, 1.0] {
        assert_eq!(tick([root, 0.0], 1.0), [root, 0.0]);
    }
}

#[test]
fn the_square_root_tick_doubles_the_rapidity() {
    // x₀ = coth t gives x_k = coth(2^k t); tanh t lands on coth 2t after one
    // tick; scaling by √a covers x² − a. Relative tolerance 1e−14.
    let coth = |t: f64| 1.0 / t.tanh();
    let t = 0.3;
    let mut x = [coth(t), 0.0];
    let mut inner = [t.tanh(), 0.0];
    for k in 1..=5 {
        x = tick(x, 1.0);
        inner = tick(inner, 1.0);
        let due = coth(f64::from(1 << k) * t);
        assert!((x[0] - due).abs() < 1e-14 * due, "tick {k}");
        assert!((inner[0] - due).abs() < 1e-14 * due, "tick {k}");
    }
    let root = 5.0_f64.sqrt();
    let mut scaled = [root * coth(0.2), 0.0];
    for k in 1..=5 {
        scaled = tick(scaled, 5.0);
        let due = root * coth(f64::from(1 << k) * 0.2);
        assert!((scaled[0] - due).abs() < 1e-14 * due, "scaled tick {k}");
    }
    // Negative starts run to the other superattracting pole x = −1, c = ∞.
    let mut x = [-coth(t), 0.0];
    for _ in 0..5 {
        x = tick(x, 1.0);
    }
    assert!((x[0] + coth(32.0 * t)).abs() < 1e-14);
}
