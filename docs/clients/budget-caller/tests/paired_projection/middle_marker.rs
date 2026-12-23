use morph::moment::Transitions;

use super::{Binding, Ordered, Pair, dot, ordered_track, turn_captures, wedge};

fn middle_exceeds(ordered: &Ordered, current: Option<Binding>, v: Pair, k: i64) -> Option<bool> {
    if ordered.binding.count != 3 {
        return None;
    }
    let motion = ordered.read(current)?;
    let (a, c) = motion.endpoints()?;
    let delta = motion.signed_sweep().checked_sub(wedge(a, c))?;
    if delta == 0 {
        return None;
    }

    let [x, y] = step_gram_chord_normal(motion, a, c)?;
    let lhs = i128::from(v.0)
        .checked_mul(x)?
        .checked_add(i128::from(v.1).checked_mul(y)?)?;
    let bound = (2 * i128::from(k)).checked_sub(dot(v, a)?.checked_add(dot(v, c)?)?)?;
    let rhs = delta.checked_mul(2)?.checked_mul(bound)?;
    Some(if delta > 0 { lhs > rhs } else { lhs < rhs })
}

// Apply T = 2E - eeᵀ to the endpoint chord's normal (ey, -ex).
fn step_gram_chord_normal(motion: &Transitions, a: Pair, c: Pair) -> Option<[i128; 2]> {
    let ex = i128::from(c.0) - i128::from(a.0);
    let ey = i128::from(c.1) - i128::from(a.1);
    let xx = motion.project(1, 0)?;
    let yy = motion.project(0, 1)?;
    let twice_xy = motion.project(1, 1)?.checked_sub(xx)?.checked_sub(yy)?;
    let txx = xx.checked_mul(2)?.checked_sub(ex.checked_pow(2)?)?;
    let tyy = yy.checked_mul(2)?.checked_sub(ey.checked_pow(2)?)?;
    let txy = twice_xy.checked_sub(ex.checked_mul(ey)?)?;

    let normal_product = |x: i128, y: i128| x.checked_mul(ey)?.checked_sub(y.checked_mul(ex)?);
    Some([normal_product(txx, txy)?, normal_product(txy, tyy)?])
}

#[test]
fn a_verified_triple_can_settle_a_late_middle_threshold() {
    for x in [-1, 1] {
        let points = [(-2, 0), (x, 1), (2, 0)];
        let saved = ordered_track(points);
        assert_eq!(saved.motion.project(1, 0), Some(10));
        assert_eq!(saved.motion.project(0, 1), Some(2));
        assert_eq!(saved.motion.peak_squared_step(), Some(10));
        assert_eq!(saved.motion.signed_sweep(), -4);
        assert_eq!(saved.motion.project(1, 1), Some(12 + 4 * i128::from(x)));
        assert_eq!(
            middle_exceeds(&saved, Some(saved.binding), (1, 0), 0),
            Some(points[1].0 > 0)
        );

        // Reverse handedness, translate every row and the threshold, or
        // tilt the chord so both components of its normal matter.
        for points in [
            points.map(|(x, y)| (x, -y)),
            points.map(|(x, y)| (x + 5, y - 3)),
            points.map(|(x, y)| (x, x + y)),
        ] {
            let saved = ordered_track(points);
            for v in [(1, 0), (0, 1), (2, -1)] {
                let observed = v.0 * points[1].0 + v.1 * points[1].1;
                for k in [observed - 1, observed, observed + 1] {
                    assert_eq!(
                        middle_exceeds(&saved, Some(saved.binding), v, k),
                        Some(observed > k)
                    );
                }
            }
        }
        let translated = ordered_track(points.map(|(x, y)| (x + 5, y - 3)));
        assert_eq!(
            middle_exceeds(&translated, Some(translated.binding), (1, 0), 5),
            Some(points[1].0 > 0)
        );
    }
}

fn check_alias<const N: usize>(left: [Pair; N], right: [Pair; N], delta: i128) {
    assert!(left[1].0 < 0 && right[1].0 > 0);
    let (raw_left, left) = turn_captures(left);
    let (raw_right, right) = turn_captures(right);
    assert_eq!(raw_left.gram, raw_right.gram);
    assert_eq!(left.motion, right.motion);
    let (a, c) = left.motion.endpoints().unwrap();
    assert_eq!(left.motion.signed_sweep() - wedge(a, c), delta);
    for saved in [left, right] {
        assert_eq!(middle_exceeds(&saved, Some(saved.binding), (1, 0), 0), None);
    }
}

#[test]
fn middle_threshold_withholds_when_saved_evidence_does_not_suffice() {
    check_alias([(-2, 0), (-1, 0), (2, 0)], [(-2, 0), (1, 0), (2, 0)], 0);
    check_alias(
        [(-1, 0), (-1, -1), (1, -1), (0, 1)],
        [(-1, 0), (1, -1), (1, 1), (0, 1)],
        5,
    );

    let saved = ordered_track([(-2, 0), (1, 1), (2, 0)]);
    let mut stale = saved.binding;
    stale.stamp.calibration += 1;
    for current in [None, Some(stale)] {
        assert_eq!(middle_exceeds(&saved, current, (1, 0), 0), None);
    }

    let n = i64::MAX;
    let saved = ordered_track([(0, 0), (n, n - 1), (n, n)]);
    assert_eq!(saved.motion.project(1, 1), None);
    assert_eq!(middle_exceeds(&saved, Some(saved.binding), (1, 0), 0), None);

    // All projections fit, but multiplying T by the chord normal does not.
    let n = 1_i64 << 62;
    let saved = ordered_track([(-n, 0), (0, n), (n, 0)]);
    assert_eq!(saved.motion.project(1, 1), Some(1_i128 << 126));
    assert_eq!(middle_exceeds(&saved, Some(saved.binding), (0, 1), 0), None);
}
