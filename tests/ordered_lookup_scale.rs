#[path = "../examples/ordered_lookup/extended.rs"]
mod extended;

use Orientation::{Forward, Reciprocal};
use morph::cubic::{CubicStep, Orientation};

#[test]
fn matches_independent_root_log_and_inverse() {
    // Independent dyadic brackets; see docs/research/handbook/lookup.md.
    let mut worst = [[0; 2]; 2]; // old/outer wing, log/factor
    for line in include_str!("../examples/ordered_lookup/scale_reference.txt").lines() {
        let mut fields = line
            .split_ascii_whitespace()
            .map(|v| v.parse::<f64>().unwrap());
        let [q, log, r, inverse] = std::array::from_fn(|_| fields.next().unwrap());
        assert!(fields.next().is_none());
        let forward = extended::scale(q, Forward).unwrap();
        let reverse = extended::scale(q, Reciprocal).unwrap();
        assert_eq!(reverse.ln().to_bits(), (-forward.ln()).to_bits());
        for (step, reference_log, factor) in [(forward, log, r), (reverse, -log, inverse)] {
            for (column, (actual, expected)) in
                [(step.ln(), reference_log), (step.factor().unwrap(), factor)]
                    .into_iter()
                    .enumerate()
            {
                assert!(actual.is_finite());
                assert_eq!(
                    actual.is_sign_negative(),
                    expected.is_sign_negative(),
                    "q={q}"
                );
                let distance = actual.to_bits().abs_diff(expected.to_bits());
                assert!(
                    distance <= 8,
                    "q={q}: {actual} vs {expected}, {distance} ULPs"
                );
                if expected == 0.0 {
                    assert_eq!(actual, 0.0, "q={q}");
                }
                let peak = &mut worst[usize::from(q.abs() > 2.0)][column];
                *peak = (*peak).max(distance);
            }
        }
    }
    println!(
        "Maximum binary64 steps from reference [log, factor]: shipped {:?}, outer wings {:?}",
        worst[0], worst[1]
    );
}

#[test]
fn only_new_charges_get_a_new_solver() {
    for dir in [Forward, Reciprocal] {
        for q in (0..=4096).map(|i| f64::from(i) / 1024.0 - 2.0).chain([
            -0.0,
            f64::from_bits(1),
            -f64::from_bits(1),
            1e-300,
            -1e-300,
        ]) {
            assert_eq!(
                extended::scale(q, dir).unwrap().ln().to_bits(),
                CubicStep::new(q, dir).unwrap().scale().ln().to_bits()
            );
        }
        for q in [-3.0, (-2.0f64).next_down(), 2.0f64.next_up(), 3.0] {
            assert!(CubicStep::new(q, dir).is_none());
            assert!(extended::scale(q, dir).is_some());
        }
        for q in [
            (-3.0f64).next_down(),
            3.0f64.next_up(),
            f64::INFINITY,
            f64::NEG_INFINITY,
            f64::NAN,
        ] {
            assert!(extended::scale(q, dir).is_none());
            assert!(CubicStep::new(q, dir).is_none());
        }
    }
}
