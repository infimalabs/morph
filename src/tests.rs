use super::LogScale;
use crate::cubic::{CubicStep, Orientation};
use crate::split::{from_weights, shares};
use std::vec::Vec;

fn ln(x: f64) -> LogScale {
    LogScale::from_ln(x).unwrap()
}

fn near(actual: f64, expected: f64, tolerance: f64) {
    assert!(
        (actual - expected).abs() <= tolerance,
        "{actual} vs {expected}"
    );
}

#[test]
fn scalar_range_and_units() {
    assert_eq!(size_of::<LogScale>(), size_of::<f64>());
    for bad in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        assert_eq!(LogScale::from_ln(bad), None);
        assert_eq!(LogScale::from_factor(bad), None);
    }
    for bad in [0.0, -0.0, -1.0] {
        assert_eq!(LogScale::from_factor(bad), None);
    }
    for factor in [
        f64::from_bits(1),
        f64::MIN_POSITIVE,
        1e-150,
        0.75,
        1.0,
        2.0,
        1e150,
        f64::MAX,
    ] {
        let step = LogScale::from_factor(factor).unwrap();
        near(step.factor().unwrap() / factor, 1.0, 1e-13);
    }
    assert_eq!(ln(800.0).factor(), None);
    assert_eq!(ln(-800.0).factor(), None);
    assert_eq!(
        ln(-740.0).factor().unwrap().classify(),
        std::num::FpCategory::Subnormal
    );
}

#[test]
fn compose_invert_and_subdivide() {
    for x in [f64::MIN_POSITIVE, -1e-150, -3.0, 0.0, 1.0, 1500.0, f64::MAX] {
        let scale = ln(x);
        assert_eq!(scale.compose(scale.inverse()), Some(LogScale::IDENTITY));
        assert_eq!(scale.fraction(0.0), Some(LogScale::IDENTITY));
        assert_eq!(scale.fraction(1.0), Some(scale));
        let half = scale.fraction(0.5).unwrap();
        assert_eq!(half.compose(half), Some(scale));
    }
    assert_eq!(ln(f64::MAX).compose(ln(f64::MAX)), None);
    assert_eq!(ln(f64::from_bits(1)).fraction(0.25), None);
    for bad in [-0.1, 1.0001, f64::NAN, f64::INFINITY] {
        assert_eq!(LogScale::IDENTITY.fraction(bad), None);
    }
}

#[test]
fn rounded_composition_can_lose_the_first_log() {
    // The exact integer sum is strictly between adjacent floats.
    let b = 1_u64 << 54;
    let exact = b + 1;
    assert!(exact - b < (b + 4) - exact);
    let second = ln(b as f64);
    let combined = ln(1.0).compose(second).unwrap();
    assert_eq!(combined, second);
    assert_eq!(combined.compose(second.inverse()), Some(ln(0.0)));
}

#[test]
fn apply_across_the_binary64_range() {
    for q in [0.0_f64, -0.0] {
        assert_eq!(ln(f64::MAX).apply(q).unwrap().to_bits(), q.to_bits());
    }
    assert_eq!(LogScale::IDENTITY.apply(f64::NAN), None);
    assert_eq!(LogScale::IDENTITY.apply(f64::INFINITY), None);
    assert_eq!(ln(1.0).apply(f64::MAX), None);
    assert_eq!(ln(-1.0).apply(f64::from_bits(1)), None);
    near(
        LogScale::from_factor(2.0).unwrap().apply(-3.0).unwrap(),
        -6.0,
        1e-14,
    );
    // Factors 2^2070 and 2^-2070 are out of range even though the results fit.
    let min = f64::from_bits(1); // 2^-1074
    let exponent = 2070.0 * std::f64::consts::LN_2;
    near(
        ln(exponent).apply(-min).unwrap() / -2.0_f64.powi(996),
        1.0,
        2e-13,
    );
    assert_eq!(ln(-exponent).apply(2.0_f64.powi(996)), Some(min));
    let max_shrink = ln(-740.0).apply(f64::MAX).unwrap();
    near(max_shrink / (f64::MAX.ln() - 740.0).exp(), 1.0, 1e-13);
    assert_eq!(ln(f64::MAX).apply(min), None);
    assert_eq!(ln(-f64::MAX).apply(f64::MAX), None);
}

#[test]
fn cubic_projects_all_valid_charges_to_the_positive_root() {
    use std::f64::consts::PI;
    for q in [
        f64::NAN,
        f64::INFINITY,
        f64::NEG_INFINITY,
        -2.0001,
        2.0001,
        -3.0,
        3.0,
        -PI,
        PI,
    ] {
        for orientation in [Orientation::Forward, Orientation::Reciprocal] {
            assert!(CubicStep::new(q, orientation).is_none());
        }
    }
    for i in -2000..=2000 {
        let q = f64::from(i) / 1000.0;
        let forward = CubicStep::new(q, Orientation::Forward).unwrap();
        let reciprocal = CubicStep::new(q, Orientation::Reciprocal).unwrap();
        let log = forward.scale();
        let r = log.factor().unwrap();
        let (mut lo, mut hi) = (0.4, 2.0);
        for _ in 0..54 {
            let mid = (lo + hi) * 0.5;
            if mid * mid - 1.0 / mid < q {
                lo = mid;
            } else {
                hi = mid;
            }
        }
        near(r, (lo + hi) * 0.5, 7e-16);
        assert_eq!(log.inverse(), reciprocal.scale());
        near(
            log.apply(1.0).unwrap() * reciprocal.scale().factor().unwrap(),
            1.0,
            3e-16,
        );
    }
    for orientation in [Orientation::Forward, Orientation::Reciprocal] {
        let unity = CubicStep::new(0.0, orientation).unwrap();
        assert_eq!(unity.charge(), 0.0);
        assert_eq!(unity.orientation(), orientation);
        assert_eq!(unity.scale(), LogScale::IDENTITY);
    }
    for q in [-1e-300, 1e-300] {
        let log = CubicStep::new(q, Orientation::Forward).unwrap().scale();
        near(log.ln() / q, 1.0 / 3.0, 1e-16);
        assert_eq!(log.factor(), Some(1.0));
    }
}

#[test]
fn integer_brackets_certify_five_shipped_stations() {
    const D: i128 = 1 << 40;
    for q in -2..=2 {
        let residual = |k: i128| k.pow(3) - i128::from(q) * k * D * D - D.pow(3);
        let (mut lo, mut hi) = (0, 2 * D);
        while hi - lo > 1 {
            let mid = (lo + hi) / 2;
            match residual(mid).cmp(&0) {
                std::cmp::Ordering::Less => lo = mid,
                std::cmp::Ordering::Greater => hi = mid,
                std::cmp::Ordering::Equal => {
                    lo = mid;
                    hi = mid;
                }
            }
        }
        assert!(residual(lo) <= 0 && residual(hi) >= 0);
        let root = CubicStep::new(f64::from(q), Orientation::Forward)
            .unwrap()
            .scale()
            .factor()
            .unwrap();
        // Both dyadic endpoints are exactly representable.
        assert!(
            (lo as f64..=hi as f64).contains(&(root * D as f64)),
            "q={q}"
        );
    }
}

#[test]
fn ordered_split_and_recovery() {
    for i in -600..=600 {
        let x = f64::from(i) * 0.5;
        let [a, b] = shares(ln(x));
        assert_eq!(a + b, 1.0);
        assert_eq!(shares(ln(-x)), [b, a]);
        near(from_weights(a, b).unwrap().ln(), x, 1e-13);
    }
    for q in [1.0, 2.0] {
        let step = CubicStep::new(q, Orientation::Forward).unwrap().scale();
        let r = step.factor().unwrap();
        let [a, b] = shares(step);
        let d = if q == 1.0 { 3 } else { 2 };
        near(a, r.powi(1 - d), 4e-16);
        near(b, r.powi(-d), 4e-16);
    }
    let exported = shares(ln(50.0));
    assert_eq!(exported[0], 1.0);
    near(
        from_weights(exported[0], exported[1]).unwrap().ln(),
        50.0,
        1e-14,
    );
    assert!(from_weights(exported[0], 1.0 - exported[0]).is_none());
    for x in [-800.0, 800.0] {
        let [a, b] = shares(ln(x));
        assert_eq!(a.min(b), 0.0);
        assert!(from_weights(a, b).is_none());
    }
    let smallest = f64::from_bits(1);
    let huge = from_weights(f64::MAX, smallest).unwrap();
    near(huge.ln(), f64::MAX.ln() - smallest.ln(), 1e-12);
    assert_eq!(from_weights(smallest, f64::MAX), Some(huge.inverse()));
    let next = f64::from_bits(1.0_f64.to_bits() + 1);
    assert_eq!(from_weights(next, 1.0).unwrap().ln(), f64::EPSILON.ln_1p());
    for bad in [-1.0, 0.0, f64::INFINITY, f64::NAN] {
        assert!(from_weights(1.0, bad).is_none() && from_weights(bad, 1.0).is_none());
    }
}

#[test]
fn geometric_mean_separates_common_weight_from_odds() {
    for (a, b, mean) in [(18, 2, 6), (72, 8, 24)] {
        assert_eq!(a * b, mean * mean);
        let odds = from_weights(f64::from(a), f64::from(b)).unwrap();
        let half = odds.fraction(0.5).unwrap();
        near(half.apply(f64::from(mean)).unwrap(), f64::from(a), 3e-14);
        near(
            half.inverse().apply(f64::from(mean)).unwrap(),
            f64::from(b),
            3e-14,
        );
        let [first, second] = shares(odds);
        near(first, f64::from(a) / f64::from(a + b), 2e-16);
        near(second, f64::from(b) / f64::from(a + b), 2e-16);
    }
}

#[test]
fn partition_skips_empty_cells_without_losing_their_places() {
    use crate::partition::Partition;

    let p = Partition::from_ends(&[0, 3, 3, 3, 4, 4]).unwrap();
    assert_eq!(p.range(2), Some(3..3));
    assert_eq!(p.prefix_len(0), 1);
    assert_eq!(p.prefix_len(2), 1);
    assert_eq!(p.locate(2), Some((1, 2)));
    assert_eq!(p.locate(3), Some((4, 0)));
    assert_eq!(p.prefix_len(4), 6);
    assert_eq!(p.locate(4), None);
    assert_eq!(p.rank((2, 0)), None);
    assert_eq!(p.rank((1, 3)), None);
    assert!(Partition::from_ends(&[3, 2]).is_none());
    assert_eq!(Partition::from_ends(&[]).unwrap().locate(0), None);
}

#[test]
fn adjacent_integer_ranks_remain_distinct_above_float_precision() {
    use crate::partition::Partition;

    let p = Partition::from_ends(&[u64::MAX - 1, u64::MAX]).unwrap();
    assert_eq!(p.locate(u64::MAX - 2), Some((0, u64::MAX - 2)));
    assert_eq!(p.locate(u64::MAX - 1), Some((1, 0)));
    assert_eq!(p.rank((1, 0)), Some(u64::MAX - 1));
    assert_eq!(p.rank((1, u64::MAX)), None);
    assert_eq!(p.locate(u64::MAX), None);
}

/// Five charges in both orientations: ten labels, nine distinct ratios.
fn named_ratios() -> Vec<LogScale> {
    let mut ratios = Vec::new();
    for charge in [-2.0, -1.0, 0.0, 1.0, 2.0] {
        for orientation in [Orientation::Forward, Orientation::Reciprocal] {
            ratios.push(CubicStep::new(charge, orientation).unwrap().scale());
        }
    }
    ratios
}

#[test]
fn margin_is_the_centred_coordinate_of_a_split() {
    use crate::split::{from_margin, margin};

    for odds in named_ratios() {
        let [first, second] = shares(odds);
        near(margin(odds), first - second, 4e-16);
        assert_eq!(margin(odds.inverse()), -margin(odds));
        near(from_margin(margin(odds)).unwrap().ln(), odds.ln(), 1e-15);
    }
    assert_eq!(margin(LogScale::IDENTITY), 0.0);
    assert_eq!(from_margin(0.0), Some(LogScale::IDENTITY));

    // Near even, both shares round to one half and their difference is lost.
    let slight = ln(1e-20);
    let [first, second] = shares(slight);
    assert_eq!(first - second, 0.0);
    assert_eq!(margin(slight), 5e-21);
    assert_eq!(from_margin(5e-21), Some(slight));
    assert_eq!(margin(ln(f64::from_bits(1))), 0.0);

    assert_eq!(margin(ln(800.0)), 1.0);
    assert_eq!(margin(ln(-800.0)), -1.0);
    for bad in [1.0, -1.0, 1.5, f64::NAN] {
        assert_eq!(from_margin(bad), None);
    }
}

#[test]
fn a_ratio_acts_on_a_cut_position() {
    use crate::cut::transport;

    let ratios = named_ratios();
    for step in 0..=64 {
        let share = f64::from(step) / 64.0;
        assert_eq!(transport(share, LogScale::IDENTITY), Some(share));
        for &first in &ratios {
            let moved = transport(share, first).unwrap();
            assert!((0.0..=1.0).contains(&moved));
            near(transport(moved, first.inverse()).unwrap(), share, 1e-13);
            let half = first.fraction(0.5).unwrap();
            let halfway = transport(share, half).unwrap();
            near(transport(halfway, half).unwrap(), moved, 1e-13);
            for &second in &ratios {
                near(
                    transport(moved, second).unwrap(),
                    transport(share, first.compose(second).unwrap()).unwrap(),
                    1e-13,
                );
            }
        }
    }
    for &ratio in &ratios {
        assert_eq!(transport(0.0, ratio), Some(0.0));
        assert_eq!(transport(1.0, ratio), Some(1.0));
        let mut last = 0.0;
        for step in 1..=1_000 {
            let moved = transport(f64::from(step) / 1_000.0, ratio).unwrap();
            assert!(moved >= last);
            last = moved;
        }
    }

    // A footprint holding 0.36 of a unit disk holds 0.488 of the ball behind
    // it and 0.2 of the sphere around it.
    let power = |factor: f64| LogScale::from_factor(factor).unwrap();
    near(transport(0.36, power(1.5)).unwrap(), 0.488, 1e-15);
    near(transport(0.36, power(0.5)).unwrap(), 0.2, 1e-15);
    // The golden and plastic splits balance the squared and three-halves
    // powers: the smaller share outside becomes the larger share inside.
    for (charge, factor) in [(2.0, 2.0), (1.0, 1.5)] {
        let odds = CubicStep::new(charge, Orientation::Forward)
            .unwrap()
            .scale();
        let [larger, smaller] = shares(odds);
        near(transport(smaller, power(factor)).unwrap(), larger, 4e-16);
    }
    // One minus a power computed directly would return zero here.
    near(
        transport(1e-300, power(1.5)).unwrap() / 1.5e-300,
        1.0,
        1e-15,
    );

    for bad in [-1e-300, 1.000_000_1, f64::NAN, f64::INFINITY] {
        assert_eq!(transport(bad, power(2.0)), None);
    }
    for extreme in [ln(-800.0), ln(800.0)] {
        assert_eq!(transport(0.0, extreme), Some(0.0));
        assert_eq!(transport(1.0, extreme), Some(1.0));
        assert_eq!(transport(0.5, extreme), None);
    }
    let saturated = transport(0.5, power(64.0)).unwrap();
    assert_eq!(saturated, 1.0);
    assert_eq!(transport(saturated, power(1.0 / 64.0)), Some(1.0));
}
