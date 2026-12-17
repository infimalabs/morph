type Pair = [f64; 2];
type Matrix = [Pair; 2];

fn apply(m: Matrix, [x, y]: Pair) -> Pair {
    m.map(|[a, b]| a * x + b * y)
}

fn trace([[a, _], [_, d]]: Matrix) -> f64 {
    a + d
}

fn wedge([x, y]: Pair, [a, b]: Pair) -> f64 {
    x * b - y * a
}

fn salem_step(g: f64, c: f64, s: f64) -> Matrix {
    [[c * g, -s / g], [s * g, c / g]]
}

fn product(a: Matrix, b: Matrix) -> Matrix {
    let [x, y] = apply(a, [b[0][0], b[1][0]]);
    let [z, w] = apply(a, [b[0][1], b[1][1]]);
    [[x, z], [y, w]]
}

#[test]
fn salem_rotation_stretch_preserves_ellipse_but_unequal_switching_grows() {
    let a = 0.5 * (1.0 + 13.0_f64.sqrt());
    let c = 0.5 * (1.0 - a);
    let s = (1.0 - c * c).sqrt();
    let g = 0.5 * (a + (a * a - 4.0).sqrt());
    let m = salem_step(g, c, s);
    assert!((trace(m) + 1.5).abs() < 2e-15);
    let [[aa, bb], [cc, dd]] = m;
    let b = 0.5 * (dd - aa);
    assert!(cc > 0.0 && (cc * -bb - b * b - 7.0 / 16.0).abs() < 2e-15);
    let energy = |u| wedge(u, apply(m, u));
    for start in [[1.0, 0.0], [0.0, 1.0], [0.125, -2.0]] {
        let initial = energy(start);
        assert!(initial > 0.0);
        let mut state = start;
        for _ in 0..1_000_000 {
            state = apply(m, state);
            assert!((energy(state) / initial - 1.0).abs() <= 1e-9);
        }
    }

    let reciprocal = product(salem_step(1.0 / g, c, s), m);
    assert!((trace(reciprocal) - (1.25 - a)).abs() < 2e-15);
    assert!(trace(reciprocal).abs() < 2.0);
    let aggressive = salem_step(1.0 / (g * g), c, s);
    assert!((trace(aggressive) + 1.5 * (a + 1.0) / a).abs() < 2e-15);
    assert!(trace(aggressive) < -2.0);
    let switched = product(aggressive, m);
    let tau = trace(switched);
    assert!((tau + 1.5 + 0.25 * a).abs() < 2e-15);
    assert!(tau < -2.0);
    let expected = 0.5 * (-tau + (tau * tau - 4.0).sqrt());
    // Replay both ordered phases from a seed with a growing component.
    let mut state = [1.0, 0.0];
    for _ in 0..128 {
        state = apply(switched, state);
    }
    let norm = |[x, y]: Pair| x.hypot(y);
    assert!(norm(state) > 1e12);
    assert!((norm(apply(switched, state)) / norm(state) - expected).abs() < 2e-14);
}
