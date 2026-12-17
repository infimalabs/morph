//! Where a slider lands: on its marked values under a drag, and a visible
//! step on under an arrow key.

/// The share of a slider's length within which a drag lands on a mark.
const NEAR: f64 = 0.015;
/// The most of the gap between two marks that pulls a drag onto them, so a
/// slider with many marks still moves between them.
const PULL: f64 = 0.125;

/// Multiple `at` of `size` above `low`. A size that divides one is held as
/// how many make one, so the hundredth step fifty is exactly a half.
fn multiple(low: f64, size: f64, at: impl Fn(f64) -> f64) -> impl Fn(f64) -> f64 {
    let per = 1.0 / size;
    let per = if (per - per.round()).abs() < 1e-9 {
        per.round()
    } else {
        per
    };
    move |value| low + at((value - low) * per).round() / per
}

/// Where an arrow key takes a slider from `low` to `high` showing `value`:
/// `steps` multiples of `key` on, negative for back, to a multiple of `key`
/// above `low` and never past an end.
pub fn keyed(value: f64, low: f64, high: f64, key: f64, steps: f64) -> f64 {
    multiple(low, key, |at| at + steps)(value).clamp(low, high)
}

/// Where a drag to `value` lands on a slider from `low` to `high` marked
/// every `unit` above `low`: the mark when it is near, else `value`.
pub fn snapped(value: f64, low: f64, high: f64, unit: f64) -> f64 {
    let mark = multiple(low, unit, |at| at)(value).clamp(low, high);
    let near = (NEAR * (high - low)).min(PULL * unit);
    if (value - mark).abs() <= near {
        mark
    } else {
        value
    }
}

/// A named stop within the same drag tolerance on a unit slider.
pub fn snap_stop(value: f64, stops: &[f64]) -> Option<f64> {
    stops
        .iter()
        .copied()
        .min_by(|a, b| (a - value).abs().total_cmp(&(b - value).abs()))
        .filter(|mark| (mark - value).abs() <= NEAR)
}

/// The whole number a typed box asks for, held to `low..=high`: the one
/// nearest what it holds, or nothing when it holds no number.
pub fn typed(text: &str, low: u64, high: u64) -> Option<u64> {
    let asked: f64 = text.trim().parse().ok()?;
    asked
        .is_finite()
        .then(|| asked.round().clamp(low as f64, high as f64) as u64)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn arrow_keys_reach_the_middle_and_the_ends_exactly() {
        // Warp: fifty steps of a hundredth from the low end are no warp.
        let mut warp = 0.0;
        for _ in 0..50 {
            warp = keyed(warp, 0.0, 1.0, 0.01, 1.0);
        }
        assert_eq!(warp, 0.5);
        // A big step is ten, and no step leaves the slider.
        assert_eq!(keyed(0.5, 0.0, 1.0, 0.01, 10.0), 0.6);
        assert_eq!(keyed(0.995, 0.0, 1.0, 0.01, 10.0), 1.0);
        assert_eq!(keyed(0.0, 0.0, 1.0, 0.01, -1.0), 0.0);
        // A value a drag left between steps moves on to the next step.
        assert_eq!(keyed(0.503, 0.0, 1.0, 0.01, 1.0), 0.51);
        assert_eq!(keyed(0.503, 0.0, 1.0, 0.01, -1.0), 0.49);
    }

    #[test]
    fn a_typed_count_is_the_nearest_whole_number_between_the_ends() {
        // The Dots slider's ends: 2^4 and 2^22.
        let typed = |text| typed(text, 16, 4_194_304);
        assert_eq!(typed("1000"), Some(1_000));
        assert_eq!(typed(" 20000 "), Some(20_000));
        assert_eq!(typed("5e3"), Some(5_000));
        assert_eq!(typed("999.6"), Some(1_000));
        // Past an end is that end.
        assert_eq!(typed("3"), Some(16));
        assert_eq!(typed("-7"), Some(16));
        assert_eq!(typed("1e30"), Some(4_194_304));
        // No number asks for nothing, and the slider's count stands.
        for none in ["", "dots", "nan", "inf"] {
            assert_eq!(typed(none), None, "{none}");
        }
    }

    #[test]
    fn a_drag_lands_on_a_near_mark_and_nowhere_else() {
        assert_eq!(snapped(0.492, 0.0, 1.0, 0.5), 0.5);
        assert_eq!(snapped(0.509, 0.0, 1.0, 0.5), 0.5);
        assert_eq!(snapped(0.99, 0.0, 1.0, 0.5), 1.0);
        assert_eq!(snapped(0.47, 0.0, 1.0, 0.5), 0.47);
        // The four legs of a route: each chart on the way is a mark.
        assert_eq!(snapped(0.26, 0.0, 1.0, 0.25), 0.25);
        // Closely spaced marks pull only from an eighth of a gap away.
        assert_eq!(snapped(3.1, 0.0, 30.0, 1.0), 3.0);
        assert_eq!(snapped(3.2, 0.0, 30.0, 1.0), 3.2);
    }
}
