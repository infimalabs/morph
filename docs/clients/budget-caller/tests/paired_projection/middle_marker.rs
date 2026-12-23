use core::convert::Infallible;

use morph::moment::{CaptureError, Transitions};

use super::{Binding, Ordered, Pair, WINDOW, ordered_track, row, turn_captures};

fn middle_exceeds(ordered: &Ordered, current: Option<Binding>, v: Pair, k: i64) -> Option<bool> {
    if ordered.binding.count != 3 {
        return None;
    }
    let motion = ordered.read(current)?;
    let (a, c) = motion.endpoints()?;
    let xs = middle_axis(a.0, c.0, motion.project(1, 0)?)?;
    let ys = middle_axis(a.1, c.1, motion.project(0, 1)?)?;

    let mut verdict = None;
    let (vx, vy) = (i128::from(v.0), i128::from(v.1));
    for x in xs.into_iter().flatten() {
        for y in ys.into_iter().flatten() {
            let rows = [a, (x, y), c].into_iter().map(Ok::<_, Infallible>);
            if !Transitions::capture(rows).is_ok_and(|candidate| candidate == *motion) {
                continue;
            }
            // Moving one product to the other side avoids overflowing the dot sum.
            let exceeds = vx * i128::from(x) > i128::from(k) - vy * i128::from(y);
            if verdict.is_some_and(|answer| answer != exceeds) {
                return None;
            }
            verdict = Some(exceeds);
        }
    }
    verdict
}

fn middle_axis(a: i64, c: i64, energy: i128) -> Option<[Option<i64>; 2]> {
    let (a, c) = (i128::from(a), i128::from(c));
    let twice_energy = 2 * u128::try_from(energy).ok()?;
    let offset_sq = twice_energy.checked_sub((c - a).unsigned_abs().pow(2))?;
    let root = offset_sq.isqrt();
    if root * root != offset_sq {
        return None;
    }
    // The root of a u128 fits u64; both signed candidates have the same parity.
    let root = root as i128;
    let center = a + c;
    if (center + root) % 2 != 0 {
        return None;
    }
    let middle = |offset| i64::try_from((center + offset) / 2).ok();
    Some([middle(root), if root == 0 { None } else { middle(-root) }])
}

#[test]
fn a_verified_triple_can_settle_a_late_middle_threshold() {
    const GRID: [Pair; 9] = [
        (-1, -1),
        (-1, 0),
        (-1, 1),
        (0, -1),
        (0, 0),
        (0, 1),
        (1, -1),
        (1, 0),
        (1, 1),
    ];
    // Every axis energy is at most 8, so any matching first step has
    // magnitude at most 2 and its endpoint lies in [-3, 3].
    let candidates: [Pair; 49] = std::array::from_fn(|i| ((i / 7) as i64 - 3, (i % 7) as i64 - 3));
    for a in GRID {
        for c in GRID {
            let records = candidates.map(|b| ordered_track([a, b, c]));
            for b in GRID {
                let saved = ordered_track([a, b, c]);
                for v in [(1, 0), (0, -1), (2, -1)] {
                    let score = |(x, y): Pair| v.0 * x + v.1 * y;
                    let observed = score(b);
                    for k in [observed - 1, observed, observed + 1] {
                        let decision = observed > k;
                        let unanimous = candidates.iter().zip(&records).all(|(&other, record)| {
                            record.motion != saved.motion || (score(other) > k) == decision
                        });
                        assert_eq!(
                            middle_exceeds(&saved, Some(saved.binding), v, k),
                            unanimous.then_some(decision),
                            "{a:?}, {b:?}, {c:?}, {v:?}, {k}",
                        );
                    }
                }
            }
        }
    }
}

fn check_alias<const N: usize>(left: [Pair; N], right: [Pair; N]) {
    assert!(left[1].0 < 0 && right[1].0 > 0);
    let (raw_left, left) = turn_captures(left);
    let (raw_right, right) = turn_captures(right);
    assert_eq!(raw_left.gram, raw_right.gram);
    assert_eq!(left.motion, right.motion);
    for saved in [left, right] {
        assert_eq!(middle_exceeds(&saved, Some(saved.binding), (1, 0), 0), None);
    }
}

#[test]
fn middle_threshold_withholds_when_saved_evidence_does_not_suffice() {
    check_alias([(-2, 0), (-1, 0), (2, 0)], [(-2, 0), (1, 0), (2, 0)]);
    for x in [-1, 1] {
        let saved = ordered_track([(-2, 0), (x, 0), (2, 0)]);
        assert_eq!(
            middle_exceeds(&saved, Some(saved.binding), (1, 0), -2),
            Some(true)
        );
        assert_eq!(
            middle_exceeds(&saved, Some(saved.binding), (1, 0), 1),
            Some(false)
        );
    }
    check_alias(
        [(-1, 0), (-1, -1), (1, -1), (0, 1)],
        [(-1, 0), (1, -1), (1, 1), (0, 1)],
    );

    let saved = ordered_track([(-2, 0), (1, 1), (2, 0)]);
    let mut stale = saved.binding;
    stale.stamp.calibration += 1;
    for current in [None, Some(stale)] {
        assert_eq!(middle_exceeds(&saved, current, (1, 0), 0), None);
    }

    let binding = Binding { count: 3, ..WINDOW };
    let rows = [
        row(0, (i64::MIN, 0)),
        row(1, (i64::MAX, 0)),
        row(2, (i64::MAX, 0)),
    ];
    assert!(matches!(
        Ordered::capture(binding, &rows),
        Err(CaptureError::Overflow)
    ));
}

#[test]
fn a_verified_middle_threshold_survives_wide_coordinates() {
    let max = i64::MAX;
    let half = 1_i64 << 62;
    for (points, v, observed) in [
        ([(0, 0), (max, max - 1), (max, max)], (1, 0), max),
        ([(-half, 0), (0, half), (half, 0)], (0, 1), half),
        ([(i64::MIN, 0), (0, 1), (max, 0)], (1, 1), 1),
    ] {
        let saved = ordered_track(points);
        for k in [observed - 1, observed] {
            assert_eq!(
                middle_exceeds(&saved, Some(saved.binding), v, k),
                Some(observed > k)
            );
        }
    }

    // The true dot product is 2^127; the comparison still fits.
    let min_pair = (i64::MIN, i64::MIN);
    let saved = ordered_track([min_pair; 3]);
    assert_eq!(
        middle_exceeds(&saved, Some(saved.binding), min_pair, max),
        Some(true)
    );
}
