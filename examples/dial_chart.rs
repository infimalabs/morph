//! DIAL.CHART.M/G: a static chart; no trajectories, inferred labels, or pump ticks.
use morph::cubic::{CubicStep, Orientation};
use morph::experimental::dial::{Chart, Error, Height, UNIT_CURVATURE_CHARGE, at, charge, fold};
use morph::experimental::pump::FOLD_CHARGE;
use std::f64::consts::PI;

// Independent binary64 bisection on the example grid. Bounds are not an oracle
// for arbitrary charges. Stop when the two bounding floats are adjacent.
fn bracket(q: f64) -> f64 {
    let (mut lo, mut hi) = (0.0_f64, 4.0_f64);
    loop {
        let r = lo.midpoint(hi);
        let f = (r * r - q).mul_add(r, -1.0);
        if f == 0.0 || r == lo || r == hi {
            return r;
        }
        if f < 0.0 {
            lo = r;
        } else {
            hi = r;
        }
    }
}

fn closed(q: f64, chart: Chart) -> f64 {
    let radius = (q.abs() / 3.0).sqrt();
    match chart.height {
        Height::Unity => 1.0,
        Height::Fold => fold().rest,
        Height::Overdrawn(h) => 2.0 * radius * (h / 3.0).sinh(),
        Height::Split(h) => 2.0 * radius * (h / 3.0).cosh(),
        Height::Turn(h) => 2.0 * radius * (h / 3.0).cos(),
    }
}

fn report(label: &str, q: f64, c: Chart) {
    let error = charge(c.rest, Orientation::Forward).unwrap() - q;
    println!(
        "{label:>15} {q:+.12} {:>29?} {:14.9} {:14.9} {error:+.3e}",
        c.height, c.center, c.rest
    );
}

fn main() {
    println!("landmark charge regime/height |center| forward-rest charge-readback-error");
    for q in [-PI, -3.0, -2.0, -1.0, 0.0, 1.0, 2.0, 3.0, PI] {
        report("", q, at(q).unwrap());
    }
    report("exact fold", FOLD_CHARGE, fold());
    let q = UNIT_CURVATURE_CHARGE;
    report("imaginary half", q, at(q).unwrap());
    assert!((at(q).unwrap().center - 0.5).abs() < 1e-15);
    let Height::Overdrawn(h) = at(-3.0).unwrap().height else {
        panic!("expected overdrawn split")
    };
    let phi = (1.0 + 5.0_f64.sqrt()) / 2.0;
    assert!((h - phi.ln()).abs() < 1e-15);
    let Height::Turn(angle) = at(3.0).unwrap().height else {
        panic!("expected turn")
    };
    assert!((angle - PI / 3.0).abs() < 1e-15);

    let mut stable_ulps = 0;
    let mut outside_ulps = 0;
    let mut closed_worse = 0;
    for i in -4000..=4000 {
        let q = f64::from(i) / 1000.0;
        let c = at(q).unwrap();
        let reference = bracket(q).to_bits();
        let solver_error = c.rest.to_bits().abs_diff(reference);
        if let Some(step) = CubicStep::new(q, Orientation::Forward) {
            let stable = step.scale().factor().unwrap();
            stable_ulps = stable_ulps.max(c.rest.to_bits().abs_diff(stable.to_bits()));
        } else {
            outside_ulps = outside_ulps.max(solver_error);
        }
        closed_worse += usize::from(closed(q, c).to_bits().abs_diff(reference) > solver_error);
    }
    println!("max ULP differences: stable {stable_ulps}, outside vs bisection {outside_ulps}");
    println!("closed form farther from bisection in {closed_worse}/8001 cases");
    assert_eq!(stable_ulps, 0);
    assert!(outside_ulps <= 4);
    let r = at(2.0).unwrap().rest;
    let a = charge(r, Orientation::Forward).unwrap();
    let b = charge(r, Orientation::Reciprocal).unwrap();
    assert!((a - 2.0).abs() < 2e-15 && (b - (1.0 - 5.0_f64.sqrt())).abs() < 2e-15);
    assert!((at(b).unwrap().rest.recip() - r).abs() < 1e-15);
    for q in [f64::INFINITY, f64::NEG_INFINITY, f64::NAN] {
        assert_eq!(at(q), Err(Error::InvalidInput));
    }
    for x in [0.0, -1.0, f64::NAN] {
        assert_eq!(charge(x, Orientation::Forward), Err(Error::InvalidInput));
    }
    for q in [f64::MAX, -f64::MAX, f64::from_bits(1), -f64::from_bits(1)] {
        assert_eq!(at(q), Err(Error::Unrepresentable));
    }
    assert_eq!(
        charge(f64::MAX, Orientation::Forward),
        Err(Error::Unrepresentable)
    );
    assert_eq!(charge(f64::MAX, Orientation::Reciprocal), Ok(-f64::MAX));
    // For q = m/2^52, compare m³ with 27·2^154 as (high, low) limbs.
    let cube = |m: u128| {
        let (low, high) = (m * m).carrying_mul(m, 0);
        (high, low)
    };
    let below = FOLD_CHARGE;
    let above = below.next_up();
    assert!(below >= 1.0 && above < 2.0);
    let m = (1_u128 << 52) + u128::from(below.to_bits() - 1.0_f64.to_bits());
    let threshold = (27_u128 << (154 - 128), 0);
    assert!(cube(m) < threshold && threshold < cube(m + 1));
    assert!(cube(2 * m + 1) > (threshold.0 << 3, 0)); // below is nearer
    assert!(matches!(at(below).unwrap().height, Height::Split(h) if h > 0.0));
    assert!(matches!(at(above).unwrap().height, Height::Turn(t) if t > 0.0));
    assert_eq!(fold().height, Height::Fold);
}

#[test]
fn chart_contract() {
    main();
}
