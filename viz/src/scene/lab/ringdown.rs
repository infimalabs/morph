//! Timing from a fourth velocity in a moving basis. See
//! docs/math/plastic/modes.md, “Can a moving frame tell time?”

use morph::ring::Plastic;
use std::array::from_fn;

type Vector = [f64; 3];

/// Measure on the invariant span selected by the launch, not a rank
/// guessed from a small determinant.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Measure {
    Length,
    Area,
    Volume,
    Frozen,
}

impl Measure {
    /// Negative trace of T − T² on the active subspace. The line and
    /// plane rates add to the full rate, even in a skew reference basis.
    pub fn rate(self) -> f64 {
        let line = Plastic::RHO * (Plastic::RHO - 1.);
        match self {
            Self::Length => line,
            Self::Area => 2. - line,
            Self::Volume => 2.,
            Self::Frozen => 0.,
        }
    }
}

/// Four equally spaced observations, with a common detector per observation.
#[derive(Debug)]
pub struct Trace {
    /// Three moving reference arrows followed by the probe, in detector coordinates.
    pub observed: [[Vector; 4]; 4],
    /// Probe in the basis of the three simultaneous references.
    pub locked: [Vector; 4],
    /// What the two successive groups of locked tips measure.
    pub measure: Measure,
    /// Lengths, triangle areas or signed pyramid volumes, starting at 0 and 1.
    pub measures: [f64; 2],
    /// Time between captures inferred from their ratio, if resolved.
    pub interval: Option<f64>,
}

fn dot(x: Vector, y: Vector) -> f64 {
    x[0] * y[0] + x[1] * y[1] + x[2] * y[2]
}

fn cross([a, b, c]: Vector, [x, y, z]: Vector) -> Vector {
    [b * z - c * y, c * x - a * z, a * y - b * x]
}

// The reference basis starts invertible and both flow and detector stay
// invertible. The *probe trace* can lose rank even when the basis cannot.
fn read(observed: [[Vector; 4]; 4], measure: Measure) -> Trace {
    let locked = observed.map(|[a, b, c, p]| {
        let bc = cross(b, c);
        let det = dot(a, bc);
        [dot(p, bc), dot(p, cross(c, a)), dot(p, cross(a, b))].map(|v| v / det)
    });
    let [w, x, y, z] = locked;
    let norm = |v| dot(v, v).sqrt();
    let (measures, resolved) = match measure {
        Measure::Frozen => ([0.; 2], false),
        Measure::Length => ([norm(w), norm(x)], dot(w, x) > 0.),
        Measure::Area => {
            let a = cross(w, x);
            let b = cross(x, y);
            let clear = |v, face| dot(face, face) > f64::EPSILON * dot(v, v) * dot(x, x);
            (
                [norm(a) / 2., norm(b) / 2.],
                clear(w, a) && clear(y, b) && dot(a, b) > 0.,
            )
        }
        Measure::Volume => {
            let face = cross(x, y);
            let a = dot(w, face);
            let b = dot(z, face);
            let scale = f64::EPSILON * dot(x, x) * dot(y, y);
            (
                [a / 6., b / 6.],
                a * a > scale * dot(w, w) && b * b > scale * dot(z, z),
            )
        }
    };
    let interval = if resolved {
        let ratio = measures[1] / measures[0];
        (ratio > 0. && ratio < 1.).then(|| -ratio.ln() / measure.rate())
    } else {
        None
    };
    Trace {
        observed,
        locked,
        measure,
        measures,
        interval,
    }
}

/// Time between two tips in the original plastic coordinates, under the
/// relative law T − T². Use `X * locked` for a known launch basis X (identity
/// in [`capture`]). Both tips must have the same gain. Unlike [`Trace::interval`],
/// this needs neither a declared span nor a third tip to resolve a turn.
///
/// Returns `None` for unresolved decay or a step inconsistent with either
/// mode, at relative resolution `sqrt(f64::EPSILON)`. This checks the model,
/// not the calibration: a gain change on the line can imitate elapsed time.
///
/// ```
/// use morph_viz::scene::ringdown::{calibrated_interval, capture};
/// let trace = capture(0.5, 1e-12, -1., false);
/// assert_eq!(trace.interval, None); // unresolved volume
/// let [a, b, ..] = trace.locked;
/// assert!((calibrated_interval(a, b).unwrap() - 0.5).abs() < 1e-9);
/// ```
pub fn calibrated_interval(first: Vector, second: Vector) -> Option<f64> {
    // One common scale keeps the mode products independent of sample units.
    let scale = first.into_iter().map(f64::abs).fold(0., f64::max);
    if scale == 0. {
        return None;
    }
    let rho = Plastic::RHO;
    let im = (3. * rho * rho - 4.).sqrt() / 2.;
    let modes = |v: Vector| {
        let [a, b, c] = v.map(|x| x / scale);
        // a/t + bt + c at ρ and λ = −ρ/2 + i im; 1/λ = ρ conjugate(λ).
        [
            a / rho + rho * b + c,
            c - rho / 2. * (rho * a + b),
            im * (b - rho * a),
        ]
    };
    let [y, u, v] = modes(first);
    let next @ [z, p, q] = modes(second);
    let radius = u.hypot(v);
    let line = Measure::Length.rate();
    let spiral = Measure::Area.rate() / 2.;
    // Read the larger factor of the cubic, never divide by the weak one.
    let (ratio, rate) = if y.abs() >= radius {
        (z / y, line)
    } else {
        (p.hypot(q) / radius, spiral)
    };
    let resolution = f64::EPSILON.sqrt();
    if !(resolution..1. - resolution).contains(&ratio) {
        return None;
    }
    let dt = -ratio.ln() / rate;
    let [axial, re, imag] = multipliers(dt);
    let error = [
        z - y * axial,
        p - (re * u - imag * v),
        q - (imag * u + re * v),
    ];
    let size = dot(next, next);
    (size.is_finite() && dot(error, error) <= f64::EPSILON * size).then_some(dt)
}

// Multipliers of the real and complex coordinates under exp(dt (T − T²)).
fn multipliers(dt: f64) -> Vector {
    let rho = Plastic::RHO;
    let im = (3. * rho * rho - 4.).sqrt() / 2.;
    let (s, c) = ((1. + rho) * im * dt).sin_cos();
    let decay = (-Measure::Area.rate() * dt / 2.).exp();
    [(-Measure::Length.rate() * dt).exp(), decay * c, decay * s]
}

/// Divide the motion between two calibrated tips into equal time steps.
/// Continue applying the same step to forecast beyond the second capture.
/// Returns `None` for zero steps or an unresolved [`calibrated_interval`].
/// The relative generator fixes the winding, not the two directions alone.
///
/// ```
/// use morph_viz::scene::ringdown::{calibrated_step, capture};
/// let [a, b, c, d] = capture(0.85, 0.4, 1., false).locked;
/// let step = calibrated_step(a, c, 2).unwrap();
/// let middle = step(a);
/// let forecast = step(step(middle));
/// for i in 0..3 {
///     assert!((middle[i] - b[i]).abs() < 1e-9);
///     assert!((forecast[i] - d[i]).abs() < 1e-9);
/// }
/// ```
pub fn calibrated_step(a: Vector, b: Vector, steps: u32) -> Option<impl Fn(Vector) -> Vector> {
    if steps == 0 {
        return None;
    }
    let dt = calibrated_interval(a, b)? / f64::from(steps);
    let [axial, re, imag] = multipliers(dt);
    // Fit the conjugate pair with a + bT. T² + ρT + ρ² − 1 vanishes at
    // both roots, so adding a multiple corrects only the real multiplier.
    let rho = Plastic::RHO;
    let b = 2. * imag / (3. * rho * rho - 4.).sqrt();
    let a = re + rho * b / 2.;
    let c = (axial - a - b * rho) / (3. * rho * rho - 1.);
    let coeff = [a + c * (rho * rho - 1.), b + c * rho, c];
    Some(move |tip| advance(coeff, tip))
}

// Compute exp(−dt(I + Tʲ)) once per law as a polynomial in T, using
// T³ = I + T. For dt ≤ 1, both dt T and dt T² have infinity norm ≤ 2;
// after degree 24 the exponential tail is below 3e−18 before rounding.
fn flow(dt: f64, squared: bool) -> Vector {
    let mut coeff = [1.0, 0.0, 0.0];
    for k in (1..=24).rev() {
        let [a, b, c] = coeff;
        let shifted = if squared {
            [b, b + c, a + c]
        } else {
            [c, a + c, b]
        };
        let factor = -dt / f64::from(k);
        coeff = shifted.map(|v| factor * v);
        coeff[0] += 1.0;
    }
    let drag = (-dt).exp();
    coeff.map(|v| drag * v)
}

fn advance([p, q, r]: Vector, v @ [a, b, c]: Vector) -> Vector {
    let tv = [b, c, a + b];
    let ttv = [c, a + b, b + c];
    from_fn(|i| p * v[i] + q * tv[i] + r * ttv[i])
}

/// `tilt` is a fraction of a quarter turn from the spiral plane to the
/// real axis. At either end the probe misses a mode. `drift` changes the
/// common shear and gain, never the underlying velocities. The spacing
/// range stays below the first half-turn alias of the relative spiral.
///
/// Panics unless spacing is in (0, 1], tilt in [0, 1] and drift in [−1, 1].
pub fn capture(spacing: f64, tilt: f64, drift: f64, same_law: bool) -> Trace {
    assert!(spacing > 0.0 && spacing <= 1.0);
    assert!((0.0..=1.0).contains(&tilt) && drift.abs() <= 1.0);
    let rho = Plastic::RHO;
    let axis = [1.0, rho, rho * rho];
    // Perpendicular to both the axis and the left eigenvector (1, ρ², ρ).
    let plane = [1.0, 1.0 - rho, 1.0 - rho];
    let (sin, cos) = (tilt * std::f64::consts::FRAC_PI_2).sin_cos();
    let axial = sin / dot(axis, axis).sqrt();
    let radial = cos / dot(plane, plane).sqrt();
    let mut probe = from_fn(|i| axial * axis[i] + radial * plane[i]);
    let mut basis = [[1., 0., 0.], [0., 1., 0.], [0., 0., 1.]];
    let reference = flow(spacing, false);
    let fourth = if same_law {
        reference
    } else {
        flow(spacing, true)
    };
    let measure = if same_law {
        Measure::Frozen
    } else if tilt == 0. {
        Measure::Area
    } else if tilt == 1. {
        Measure::Length
    } else {
        Measure::Volume
    };
    let observed = from_fn(|n| {
        if n != 0 {
            basis = basis.map(|v| advance(reference, v));
            probe = advance(fourth, probe);
        }
        let k = drift * n as f64 / 3.0;
        let [a, b, c] = basis;
        [a, b, c, probe].map(|[x, y, z]| [x + k * y, y - k * z, (1.0 + k / 2.0) * z])
    });
    read(observed, measure)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn close(x: f64, y: f64) {
        assert!((x - y).abs() < 1e-9, "{x} vs {y}");
    }

    // In calibrated coordinates, project along the complementary mode.
    // The normal to the turning plane is a *left* eigenvector of T.
    fn split(v: Vector) -> [Vector; 2] {
        let r = Plastic::RHO;
        let axis = [1., r, r * r];
        let normal = [1., r * r, r];
        let a = dot(normal, v) / dot(normal, axis);
        let line = axis.map(|x| a * x);
        [line, from_fn(|i| v[i] - line[i])]
    }

    // Independent of both simulated force laws. On the plane,
    // J = (T + ρI/2) / Im λ squares to −I, so use a damped turn.
    fn evolve([line, plane]: [Vector; 2], time: f64) -> [Vector; 2] {
        let r = Plastic::RHO;
        let rate = r * r - r;
        let im = (3. * r * r - 4.).sqrt() / 2.;
        let (s, c) = ((1. + r) * im * time).sin_cos();
        let [x, y, z] = plane;
        let t = [y, z, x + y];
        let decay = ((rate / 2. - 1.) * time).exp();
        let turn = from_fn(|i| {
            let j = (t[i] + r / 2. * plane[i]) / im;
            decay * (c * plane[i] + s * j)
        });
        [line.map(|x| x * (-rate * time).exp()), turn]
    }

    #[test]
    fn shedding_a_mode_keeps_the_interval_not_the_tip() {
        let clock = |path: [Vector; 4], measure| {
            // Already locked: the references are now the coordinate axes.
            let samples = path.map(|p| [[1., 0., 0.], [0., 1., 0.], [0., 0., 1.], p]);
            read(samples, measure).interval
        };
        for dt in [0.2, 0.5, 1.] {
            let trace = capture(dt, 0.4, -1., false);
            let parts = trace.locked.map(split);
            close(trace.interval.unwrap(), dt);
            assert_eq!(clock([[0.; 3]; 4], Measure::Length), None);
            assert_eq!(clock([[0.; 3]; 4], Measure::Area), None);
            let from_line = clock(parts.map(|v| v[0]), Measure::Length).unwrap();
            let from_plane = clock(parts.map(|v| v[1]), Measure::Area).unwrap();
            close(from_line, dt);
            close(from_plane, dt);
            for (n, [line, plane]) in parts.into_iter().enumerate() {
                // Restore each missing part using the other clock and the
                // saved launch, without consulting the simulator's spacing.
                let [a, _] = evolve(parts[0], n as f64 * from_plane);
                let [_, b] = evolve(parts[0], n as f64 * from_line);
                for i in 0..3 {
                    close(a[i] + plane[i], trace.locked[n][i]);
                    close(b[i] + line[i], trace.locked[n][i]);
                }
                // Opposite axial launches have the same entire plane record.
                let rival = from_fn(|i| b[i] - a[i]);
                for (x, y) in split(rival)[1].into_iter().zip(plane) {
                    close(x, y);
                }
                assert!((rival[0] - trace.locked[n][0]).abs() > 0.1);
            }
        }
        // Dropping z instead even loses the next visible x, y. Advance
        // the hidden difference between two initially coincident screen tips.
        let [a, b] = evolve(split([0., 0., 1.]), 0.5);
        assert!(a[0] + b[0] < -0.1 && a[1] + b[1] > 0.1);
    }

    #[test]
    fn a_common_moving_detector_cancels_but_a_changing_probe_gain_does_not() {
        for dt in [0.5, 1.0] {
            let fixed = capture(dt, 0.5, 0.0, false);
            close(fixed.interval.unwrap(), dt);
            // The left eigenvector sees pure decay, at different rates for
            // the two laws. The volume ratio alone wouldn't check the axes.
            let rho = Plastic::RHO;
            let normal = [1.0, rho * rho, rho];
            for (n, [a, b, c, p]) in fixed.observed.into_iter().enumerate() {
                let t = n as f64 * dt;
                close(dot(a, cross(b, c)), (-3.0 * t).exp());
                close(dot(normal, a), (-(1.0 + rho) * t).exp());
                close(
                    dot(normal, p),
                    dot(normal, fixed.observed[0][3]) * (-(1.0 + rho * rho) * t).exp(),
                );
            }
            for drift in [-1.0, 1.0] {
                let moving = capture(dt, 0.5, drift, false);
                assert_ne!(moving.observed[3], fixed.observed[3]);
                close(moving.interval.unwrap(), dt);
                for (v, w) in moving.locked.into_iter().zip(fixed.locked) {
                    for (a, b) in v.into_iter().zip(w) {
                        close(a, b);
                    }
                }
            }
            let mut samples = fixed.observed;
            for (n, arrows) in samples.iter_mut().enumerate() {
                for arrow in arrows {
                    *arrow = arrow.map(|x| x * (1.0 + n as f64));
                }
            }
            close(read(samples, Measure::Volume).interval.unwrap(), dt);
            for arrows in &mut samples {
                arrows[3] = arrows[3].map(|v| v * 1e-6);
            }
            close(read(samples, Measure::Volume).interval.unwrap(), dt);
            samples[3][3] = samples[3][3].map(|v| 2.0 * v);
            close(
                read(samples, Measure::Volume).interval.unwrap(),
                dt - 0.5 * 2.0_f64.ln(),
            );
            samples[3][3] = samples[3][3].map(|v| -v);
            assert_eq!(read(samples, Measure::Volume).interval, None);
        }
    }

    #[test]
    fn frozen_probes_have_no_clock_but_invariant_subspaces_do() {
        for dt in [0.2, 0.5, 1.0] {
            for tilt in [0.0, 0.5, 1.0] {
                let shared = capture(dt, tilt, 1.0, true);
                assert_eq!(shared.interval, None);
                for v in shared.locked {
                    for (x, y) in v.into_iter().zip(shared.locked[0]) {
                        close(x, y);
                    }
                }
            }
            for (tilt, measure) in [(0., Measure::Area), (1., Measure::Length)] {
                let trace = capture(dt, tilt, -1., false);
                assert_eq!(trace.measure, measure);
                close(trace.interval.unwrap(), dt);
                // A skew change of reference basis alters individual sizes,
                // not their ratios. The enclosing volume still tells nothing.
                let skew = trace.observed.map(|[a, b, c, p]| {
                    let shear = from_fn(|i| b[i] + 3. * a[i]);
                    [a, shear, c, p]
                });
                close(read(skew, measure).interval.unwrap(), dt);
                assert_eq!(read(skew, Measure::Volume).interval, None);
            }
            for tilt in [1. / 90., 89. / 90.] {
                let trace = capture(dt, tilt, 1., false);
                assert_eq!(trace.measure, Measure::Volume);
                close(trace.interval.unwrap(), dt);
            }
        }
    }

    #[test]
    fn a_nearly_flat_launch_is_not_a_declared_plane() {
        let trace = capture(0.5, 1e-12, 0., false);
        assert_eq!(trace.measure, Measure::Volume);
        assert_eq!(trace.interval, None);
    }

    #[test]
    fn calibrated_pair_keeps_time_through_both_rank_changes() {
        for tilt in [0., 1e-12, 0.25, 0.75, 1. - 1e-12, 1.] {
            for dt in [0.2, 0.5, 1.] {
                let trace = capture(dt, tilt, -1., false);
                if tilt == 1e-12 || tilt == 1. - 1e-12 {
                    assert_eq!(trace.interval, None);
                }
                for pair in trace.locked.windows(2) {
                    for gain in [1e-200, 1., -1e200] {
                        let a = pair[0].map(|x| x * gain);
                        let b = pair[1].map(|x| x * gain);
                        close(calibrated_interval(a, b).unwrap(), dt);
                    }
                }
                let [a, b, ..] = capture(dt, tilt, 1., true).locked;
                assert_eq!(calibrated_interval(a, b), None);
            }
        }
    }

    #[test]
    fn calibrated_turn_returns_the_direction_not_the_radius() {
        let r = Plastic::RHO;
        let period = 2. * std::f64::consts::TAU / ((1. + r) * (3. * r * r - 4.).sqrt());
        let a = [1., 1. - r, 1. - r];
        let turn = ((r * r - r - 2.) * period / 2.).exp();
        let b = a.map(|x| x * turn);
        let c = b.map(|x| x * turn);
        assert_eq!(calibrated_interval(a, a), None);
        close(calibrated_interval(a, b).unwrap(), period);
        close(calibrated_interval(a, c).unwrap(), 2. * period);
        let half = calibrated_step(a, b, 2).unwrap();
        let middle = half(a);
        let end = half(middle);
        for i in 0..3 {
            close(middle[i], -turn.sqrt() * a[i]);
            close(end[i], b[i]);
        }
        assert!(calibrated_step(a, a, 2).is_none());
        assert!(calibrated_step(a, b, 0).is_none());
        assert_eq!(calibrated_interval(a, b.map(|x| -x)), None);
        assert_eq!(calibrated_interval(a, [0.; 3]), None);
        assert_eq!(calibrated_interval([0.; 3], b), None);
        // Keep the correct spiral, but add a line component out of nowhere.
        let wrong = [b[0] + 1., b[1] + r, b[2] + r * r];
        assert_eq!(calibrated_interval(a, wrong), None);
    }
}
