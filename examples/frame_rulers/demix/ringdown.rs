//! Predict the orientation and frequency ratio without supplying either to the reader.
use morph::cubic::{CubicStep, Orientation};
use std::array::from_fn;

type Vector = [f64; 3];
type Matrix = [Vector; 3];

fn dot(x: Vector, y: Vector) -> f64 {
    x[0] * y[0] + x[1] * y[1] + x[2] * y[2]
}

fn cross([a, b, c]: Vector, [x, y, z]: Vector) -> Vector {
    [b * z - c * y, c * x - a * z, a * y - b * x]
}

// Unit sampling interval. Apply exp(−A) by its series, not a modal expansion.
fn advance(a: Matrix, w: Vector) -> Vector {
    let mut sum = w;
    let mut term = w;
    for n in 1..=32 {
        term = a.map(|row| -dot(row, term) / f64::from(n));
        sum = from_fn(|i| sum[i] + term[i]);
    }
    sum
}

const FIRST: Matrix = [[1., 1., 0.], [0., 1., 1.], [1., 1., 1.]];
const SECOND: Matrix = [[1., 0., 1.], [1., 2., 0.], [0., 1., 2.]];

// z = a w + b x + c y. The cutoff separates full and deficient ranks here only.
fn coordinates([w, x, y]: Matrix, z: Vector) -> Option<Vector> {
    let volume = |u, v, w| dot(cross(u, v), w);
    let det = volume(w, x, y);
    if det.abs() < 1e-12 {
        return None;
    }
    let a = volume(z, x, y) / det;
    let b = volume(w, z, y) / det;
    let c = volume(w, x, z) / det;
    Some([a, b, c])
}

// Positive real root of t³ − c t² − b t − a in the unit interval.
fn unit_root([a, b, c]: Vector) -> f64 {
    let (mut lo, mut hi) = (0.0, 1.0);
    for _ in 0..54 {
        let p = (lo + hi) / 2.0;
        if ((p - c) * p - b) * p < a {
            lo = p;
        } else {
            hi = p;
        }
    }
    (lo + hi) / 2.0
}

fn spiral([w, x, y, z]: [Vector; 4]) -> Option<(f64, Vector, Vector)> {
    let fit @ [a, _, c] = coordinates([w, x, y], z)?;
    let p = unit_root(fit);
    let re = (c - p) / 2.0;
    let im2 = a / p - re * re;
    if im2 <= 0.0 {
        return None; // symmetric drag alone
    }
    let im = im2.sqrt();
    let u: Vector = from_fn(|i| x[i] - p * w[i]);
    let v = from_fn(|i| (y[i] - p * x[i] - re * u[i]) / im);
    let norm = dot(u, u) + dot(v, v);
    let shares = from_fn(|i| (u[i] * u[i] + v[i] * v[i]) / norm);
    Some((im.atan2(re), shares, cross(u, v).map(|t| 2.0 * t / norm)))
}

#[test]
fn ringdown_selects_opposite_hands_from_the_same_launch() {
    let rho = CubicStep::new(1.0, Orientation::Forward)
        .unwrap()
        .scale()
        .factor()
        .unwrap();
    let close = |x: f64, y: f64| assert!((x - y).abs() < 1e-10, "{x} vs {y}");
    let fast = [1.0, rho, rho * rho];
    let normal = [1.0, rho * rho, rho];
    let d = (3.0 * rho * rho - 4.0).sqrt();
    for start in [[1., 0., 0.], [0., 1., 0.], [0., 0., 1.], [0., 1., -1.]] {
        let mut rates = [0.0; 2];
        for (j, a) in [FIRST, SECOND].into_iter().enumerate() {
            let samples = |a, w| {
                let x = advance(a, w);
                let y = advance(a, x);
                [w, x, y, advance(a, y)]
            };
            let drag: Matrix = from_fn(|i| from_fn(|k| (a[i][k] + a[k][i]) / 2.0));
            let loss = |m: Matrix| dot(start, m.map(|row| dot(row, start)));
            close(loss(a), loss(drag));
            assert!(loss(a) >= 0.0);
            assert!(spiral(samples(drag, start)).is_none());
            assert!(spiral(samples(a, fast)).is_none());
            let (rate, shares, area) = spiral(samples(a, start)).unwrap();
            rates[j] = rate;
            let sign = if j == 0 { 1.0 } else { -1.0 };
            for i in 0..3 {
                close(shares[i], rho.powi(-3 - i as i32));
                close(area[i], sign * d * normal[i] / rho.powi(4));
            }
        }
        close(rates[0], d / 2.0);
        close(rates[1] / rates[0], rho);
    }
}

// Images of w,x,y under the determinant-one lift are l x, m y, n z.
fn projective_step([w, x, y, z, h]: [Vector; 5]) -> Option<(Vector, f64)> {
    let a = coordinates([w, x, y], z)?;
    let b = coordinates([x, y, z], h)?;
    if a.iter().chain(&b).any(|v| v.abs() < 1e-12) {
        return None;
    }
    let gains: Vector = from_fn(|i| b[i] / a[i]);
    let scale = (a[0] * gains.iter().product::<f64>()).cbrt();
    let [l, m, n] = gains.map(|g| g / scale);
    // C³w = w + m n a₁ Cw + n a₂ C²w. Solve for the reciprocal multiplier.
    let reciprocal = unit_root([1.0, -n * a[2], -m * n * a[1]]);
    Some(([l, m, n], reciprocal.recip()))
}

#[test]
fn ringdown_reads_spacing_through_shared_drift() {
    let launch = [[1., 0., 0.], [1., 1., 0.], [0., 1., 1.]];
    let tick = |[a, b, c]: Vector| [b, c, a + b];
    let cubic = |w| dot(w, cross(tick(w), tick(tick(w))));
    let rho = CubicStep::new(1.0, Orientation::Forward)
        .unwrap()
        .scale()
        .factor()
        .unwrap();
    // Both consecutive bases span, but the fourth line lies in a coordinate plane.
    let [a, b, c] = launch;
    assert!(projective_step([a, b, c, [2., 1., 0.], [3., 3., 1.]]).is_none());
    for dt in [0.5, 1.0] {
        let evolve = |a: Matrix, w| advance(a.map(|row| row.map(|x| dt * x)), w);
        for law in [FIRST, SECOND] {
            let mut basis = launch;
            let mut anchor = launch[0];
            let samples @ [w, x, y, z, _] = from_fn(|n| {
                if n > 0 {
                    basis = basis.map(|v| evolve(FIRST, v));
                    anchor = evolve(law, anchor);
                }
                let t = n as f64;
                let read = |[a, b, c]: Vector| [a + t * b, b - t * c, (1.0 + t) * c];
                coordinates(basis.map(read), read(anchor)).unwrap()
            });
            // Cramer's first coefficient is the ratio of successive volumes.
            let fit = coordinates([w, x, y], z);
            let gain = [2., -1., 0.5, 3., -2.];
            let lift = projective_step(from_fn(|i| samples[i].map(|t| t * gain[i])));
            if law == FIRST {
                for [a, b, c] in [w, x, y, z] {
                    assert!((a - 1.0).abs() + b.abs() + c.abs() < 1e-10);
                }
                assert!(fit.is_none());
                assert!(lift.is_none());
            } else {
                let ratio = fit.unwrap()[0];
                assert!((-0.5 * ratio.ln() - dt).abs() < 1e-10);
                let calibrated = |[a, b, c]: Vector| cubic([a + b, b + c, c]);
                assert!((calibrated(x) / calibrated(w) - ratio).abs() < 1e-10);
                let drift = coordinates([w, x, y], z.map(|v| v * 2.0)).unwrap();
                assert!((drift[0] - 2.0 * ratio).abs() < 1e-10);
                let (columns, p) = lift.unwrap();
                for i in 0..3 {
                    let stretch = columns[i] * gain[i + 1] / gain[i];
                    assert!((stretch - ratio.cbrt().recip()).abs() < 1e-9);
                }
                assert!((p.ln() / (rho - rho * rho + 2.0 / 3.0) - dt).abs() < 1e-9);
            }
        }
    }
}
