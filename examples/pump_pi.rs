//! Compare off-station chart readings and actual positive-entry decisions, not a π preset.
use morph::cubic::{CubicStep, Orientation};
use morph::experimental::{dial, joining, pump};
use std::f64::consts::{E, PI};

fn compare() {
    // Integer joining has no floating-point charge port; this is its actual signature.
    let short: fn([i64; 3]) -> Option<[i64; 3]> = joining::short_next;
    assert_eq!(short([0, 1, 0]), Some([1, 0, 1]));
    println!(
        "q chart-rest readback-minus-q unity-entry; then initial station:entry/terminal(ticks)"
    );
    for sign in [1., -1.] {
        for control in [E, 3., 3.1, PI, 22. / 7., 10_f64.sqrt(), 3.2] {
            let q = sign * control;
            let c = dial::at(q).unwrap();
            let read = dial::charge(c.rest, Orientation::Forward).unwrap();
            assert!((read - q).abs() < 2e-13);
            // Independent check of the positive root by the bounded driven API.
            let pump::Hold::Rested { state, .. } = pump::hold(4., q, 64) else {
                panic!("positive start did not settle")
            };
            assert!((state - c.rest).abs() < 2e-13);
            assert!(CubicStep::new(q, Orientation::Forward).is_none());
            assert!(matches!(
                (q > 0., c.height),
                (true, dial::Height::Turn(_)) | (false, dial::Height::Overdrawn(_))
            ));
            let entry = pump::entry(1., q).unwrap();
            print!("{q:+.9} {:.6} {:+.2e} {entry:?}", c.rest, read - q);
            for k in -3..=3 {
                let x = dial::at(f64::from(k)).unwrap().rest;
                let first = pump::entry(x, q).unwrap();
                let (end, t) = match pump::hold(x, q, 128) {
                    pump::Hold::Rested { state, ticks } => {
                        (if state > 0. { "positive" } else { "negative" }, ticks)
                    }
                    pump::Hold::Refused { ticks, .. } => ("refused", ticks),
                    pump::Hold::NotSettled { ticks, .. } => ("limit", ticks),
                };
                print!(" {k}:{first:?}/{end}({t})");
                if q < 0. {
                    assert_eq!((first, end), (pump::Entry::Safe, "positive"));
                }
            }
            println!();
            if q == PI {
                assert_eq!(entry, pump::Entry::Thrown);
            }
            if q == 3. {
                assert_eq!(entry, pump::Entry::Pole);
            }
        }
    }
}
fn main() {
    compare();
}

#[test]
fn chart_and_pump_boundaries() {
    compare();
}

/// The modal table in DIAL.PI.M: rest, share, the other two modal roots,
/// the Cardano auxiliaries `u+v=r`, `u³+v³=1`, `uv=q/3`, and arg(u) in degrees.
#[test]
fn modal_table() {
    for (q, expected) in positive_modal_rows()
        .into_iter()
        .chain(negative_modal_rows())
    {
        check_modal_row(q, expected);
    }
    // At −π the upper modal root has radius 1.799174 and angle 94.925°.
    let r = dial::at(-PI).unwrap().rest;
    let (re, im) = (-r / 2., (4. / r - r * r).sqrt() / 2.);
    assert!((re.hypot(im) - 1.799174).abs() <= 5e-7);
    assert!((im.atan2(re).to_degrees() - 94.925).abs() <= 5e-4);
    // At −3 the auxiliaries are φ^(1/3) and −φ^(−1/3): neither has unit magnitude.
    let phi = (1. + 5_f64.sqrt()) / 2.;
    let u = (0.5 + (0.25_f64 + 1.).sqrt()).cbrt();
    assert!((u - phi.cbrt()).abs() < 1e-12 && (-1. / u + 1. / phi.cbrt()).abs() < 1e-12);
}

#[cfg(test)]
fn positive_modal_rows() -> [(f64, [f64; 8]); 7] {
    use std::f64::consts::FRAC_PI_3;
    [
        (
            E,
            [
                1.808641, 0.643956, -0.389642, -1.419000, 0.951890, 0.951890, 0.906094, 18.190,
            ],
        ),
        (
            3.,
            [1.879385, 0.652704, -0.347296, -1.532089, 1., 1., 1., 20.],
        ),
        (
            3.1,
            [
                1.903999, 0.655647, -0.334673, -1.569326, 1.016530, 1.016530, 1.033333, 20.525,
            ],
        ),
        (
            PI,
            [
                1.914162, 0.656848, -0.329720, -1.584442, 1.023327, 1.023327, FRAC_PI_3, 20.729,
            ],
        ),
        (
            22. / 7.,
            [
                1.914470, 0.656884, -0.329572, -1.584898, 1.023533, 1.023533, 1.047619, 20.735,
            ],
        ),
        (
            10_f64.sqrt(),
            [
                1.919200, 0.657440, -0.327317, -1.591883, 1.026690, 1.026690, 1.054093, 20.828,
            ],
        ),
        (
            3.2,
            [
                1.928361, 0.658512, -0.323034, -1.605327, 1.032796, 1.032796, 1.066667, 21.003,
            ],
        ),
    ]
}

#[cfg(test)]
fn negative_modal_rows() -> [(f64, [f64; 8]); 7] {
    use std::f64::consts::FRAC_PI_3;
    [
        // Negative charges: the other modes are `re ± im·i`.
        (
            -E,
            [
                0.351855, 0.260275, -0.175927, 1.676643, 1.143938, 0.792083, -0.906094, 0.,
            ],
        ),
        (
            -3.,
            [
                0.322185, 0.243676, -0.161093, 1.754381, 1.173985, 0.851800, -1., 0.,
            ],
        ),
        (
            -3.1,
            [
                0.312716, 0.238221, -0.156358, 1.781388, 1.184843, 0.872127, -1.033333, 0.,
            ],
        ),
        (
            -PI,
            [
                0.308925, 0.236015, -0.154463, 1.792531, 1.189381, 0.880456, -FRAC_PI_3, 0.,
            ],
        ),
        (
            -22. / 7.,
            [
                0.308811, 0.235948, -0.154406, 1.792869, 1.189519, 0.880708, -1.047619, 0.,
            ],
        ),
        (
            -(10_f64.sqrt()),
            [
                0.307071, 0.234931, -0.153536, 1.798054, 1.191643, 0.884571, -1.054093, 0.,
            ],
        ),
        (
            -3.2,
            [
                0.303743, 0.232978, -0.151871, 1.808091, 1.195773, 0.892031, -1.066667, 0.,
            ],
        ),
    ]
}

#[cfg(test)]
fn check_modal_row(q: f64, expected: [f64; 8]) {
    let r = dial::at(q).unwrap().rest;
    let disc = r * r - 4. / r;
    let modes = if disc >= 0. {
        [(-r + disc.sqrt()) / 2., (-r - disc.sqrt()) / 2.]
    } else {
        [-r / 2., (-disc).sqrt() / 2.]
    };
    let (u_abs, v_abs, uv, arg) = if q > 0. {
        let theta = (1. / (2. * (q / 3.).powf(1.5))).acos() / 3.;
        let radius = (q / 3.).sqrt();
        assert!((2. * radius * theta.cos() - r).abs() < 1e-12);
        (radius, radius, radius * radius, theta.to_degrees())
    } else {
        let u = (0.5 + (0.25 - (q / 3.).powi(3)).sqrt()).cbrt();
        let v = q / (3. * u);
        assert!((u + v - r).abs() < 1e-12 && (u.powi(3) + v.powi(3) - 1.).abs() < 1e-12);
        (u, v.abs(), u * v, 0.)
    };
    let actual = [r, r / (1. + r), modes[0], modes[1], u_abs, v_abs, uv];
    for (k, (a, e)) in actual.iter().zip(expected).enumerate() {
        assert!((a - e).abs() <= 5e-7, "q={q} column {k}: {a} vs {e}");
    }
    assert!((arg - expected[7]).abs() <= 5e-4, "q={q} arg: {arg}");
}
