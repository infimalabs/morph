use super::DISK;

/// Unit-time durations minimizing mean integrated squared speed on a fixed
/// sequence of straight moves, with no point moving faster than `limit`.
/// Each pair is (root-mean-square distance, largest distance) on one move.
/// Use the same point weights throughout. A zero-weight point still counts
/// toward the largest distance. Chords alone do not bound speeds on curves.
///
/// Returns durations in input order. Stationary legs take zero time. If all
/// RMS distances vanish, split time in proportion to the maxima, or equally
/// if nothing moves. Returns `None` for no legs, nonfinite inputs, a nonpositive
/// limit, anything outside `0 ≤ RMS ≤ largest`, maxima summing above the limit,
/// or a moving leg whose time rounds to zero. Decisions use rounded arithmetic,
/// not certified bounds. Uses linear stack space and one sort of indices.
///
/// ```
/// use morph::experimental::bend::leg_durations;
/// // One weighted dot moves 1/2 then 1; a zero-weight dot moves 1 then 0.
/// let legs = [(0.5, 1.), (1., 1.)];
/// assert_eq!(leg_durations(&legs, 8.0 / 3.0), Some([0.375, 0.625]));
/// assert_eq!(leg_durations(&legs, 1.9), None);
/// // Omitting the unpriced mover would incorrectly make 1.9 feasible.
/// assert!(leg_durations(&[(0.5, 0.5), (1., 1.)], 1.9).is_some());
/// ```
pub fn leg_durations<const N: usize>(legs: &[(f64, f64); N], limit: f64) -> Option<[f64; N]> {
    if N == 0 || !limit.is_finite() || limit <= 0.0 {
        return None;
    }
    let mut largest_rms = 0.0_f64;
    let mut total = 0.0;
    for &(rms, peak) in legs {
        if !(0.0 <= rms && rms <= peak && peak.is_finite()) {
            return None;
        }
        largest_rms = largest_rms.max(rms);
        total += peak;
    }
    if total > limit {
        return None;
    }
    if total == 0.0 {
        return Some([1.0 / N as f64; N]);
    }

    // Each duration is max(floor, scale * weight). Normalize the RMS
    // distances separately: neither their squares nor limit/RMS need fit.
    let budget = if largest_rms == 0.0 { total } else { limit };
    let mut times = core::array::from_fn(|i| legs[i].1 / budget);
    if total < budget {
        let weight = |i: usize| legs[i].0 / largest_rms;
        let mut order: [usize; N] = core::array::from_fn(|i| i);
        let ratio = |i: usize| {
            let w = weight(i);
            if w == 0.0 {
                f64::INFINITY
            } else {
                times[i] / w
            }
        };
        order.sort_unstable_by(|&i, &j| ratio(i).total_cmp(&ratio(j)));
        // Every prefix must leave the other legs their floors. The prefix
        // of legs above their floors attains its bound, hence the minimum.
        let mut available = (limit - total) / limit;
        let mut length = 0.0;
        let mut scale = f64::INFINITY;
        for i in order {
            available += times[i];
            length += weight(i);
            scale = scale.min(available / length);
        }
        for (i, time) in times.iter_mut().enumerate() {
            *time = time.max(scale * weight(i));
        }
    }
    times
        .iter()
        .zip(legs)
        .all(|(&t, &(_, p))| t > 0.0 || p == 0.0)
        .then_some(times)
}

/// Amount for [`Bend::Fill`](super::Bend::Fill) at unit-time `progress`,
/// with the speed of **every** layer limited to `limit`. For the reverse
/// journey evaluate at `1 - progress`. Does not time other simultaneous bends.
///
/// The sphere radius `R = 1/√π` is the least feasible speed limit. There
/// the amount equals progress. With more room, shrink the hollow's area
/// uniformly until the inner layer reaches the limit, then hold that speed.
/// For uniform volume shares the mean energy is within 1% of the best clock
/// under the same ceiling (proof in `docs/math/bends.md`). This does not
/// minimize each dot's energy. The bounds describe the real-valued law before
/// rounding. Returns `None` outside `[0,1]`, below `R`, or for nonfinite inputs.
///
/// ```
/// use morph::experimental::bend::{Bend, fill_amount};
/// let amount = fill_amount(0.5, 1.0).unwrap();
/// assert!(amount < 0.5);
/// let point = Bend::Fill.place(&[0.25, 0.5, 0.0], amount).unwrap();
/// ```
pub fn fill_amount(progress: f64, limit: f64) -> Option<f64> {
    const R: f64 = DISK / 2.0;
    if !(0.0..=1.0).contains(&progress) || !limit.is_finite() || limit < R {
        return None;
    }
    if limit == R {
        return Some(progress);
    }
    let floor = R / limit;
    let k = 1.0 + ((1.0 - floor) * (1.0 + floor)).sqrt();
    let radius_at_join = floor / k;
    let remaining = 1.0 - progress;
    // Compare times left: the join itself can round to the wrong side
    // of the last representable instant. The final speed is 1 / floor.
    Some(if remaining <= floor * radius_at_join {
        1.0 - remaining / floor
    } else {
        // 2/k = 1 + (floor/k)². Keep the small hollow near closure
        // and rationalize 1 - radius for small initial advances.
        let radius = (remaining - progress * radius_at_join.powi(2)).sqrt();
        2.0 * progress / (k * (1.0 + radius))
    })
}
