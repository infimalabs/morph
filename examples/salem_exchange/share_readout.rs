use morph::experimental::arc::{midpoint_interval, warped_fraction};

fn bin(share: f64, error: f64) -> [f64; 2] {
    [share - error, share + error]
}

pub(super) fn print() {
    let (warp, width, step) = (0.5, 0.5, 0.125);
    let observe = |mid| warped_fraction(warp, mid - width / 2.0, width).unwrap();
    // The decoder gets one common first reading and a measured second, not
    // the midpoint used to make them. Predict before querying the third tick.
    for mid in [-0.25_f64, 0.25] {
        let first = bin(0.5, 1e-12);
        assert!((observe(mid) - 0.5).abs() < 1e-14);
        let second = observe(mid + step);
        let [lo, hi] = midpoint_interval(warp, width, step, [first, bin(second, 1e-12)]).unwrap();
        let predicted = observe(lo.midpoint(hi) + 2.0 * step);
        let actual = observe(mid + 2.0 * step);
        assert!(lo <= mid && mid <= hi && (predicted - actual).abs() < 1e-11);
        println!(
            "First share 0.5, second {second:.6}: predicted third {predicted:.6}, observed {actual:.6}."
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn two_readings_separate_reflected_wide_arcs_across_the_seam() {
        for warp in [-0.4, 0.6] {
            for step in [-0.375, 0.375] {
                for mid in [-0.40625, 0.40625] {
                    let width = 0.75;
                    let read = |m| warped_fraction(warp, m - width / 2.0, width).unwrap();
                    let first = read(mid);
                    assert!((first - read(-mid)).abs() < 1e-14);
                    let bins = [bin(first, 1e-10), bin(read(mid + step), 1e-10)];
                    let [lo, hi] = midpoint_interval(warp, width, step, bins).unwrap();
                    assert!(lo <= mid && mid <= hi && hi - lo < 1e-8);
                    let prediction = read(lo.midpoint(hi) + 2.0 * step);
                    assert!((prediction - read(mid + 2.0 * step)).abs() < 1e-9);
                }
            }
        }
    }

    #[test]
    fn flat_symmetric_and_unresolved_readings_do_not_choose_a_bearing() {
        let mid = 0.25;
        for (warp, width, step, error) in [
            (0.0, 0.5, 0.125, 1e-8),
            (0.5, 1.0, 0.125, 1e-8),
            (0.5, 0.5, 0.0, 1e-8),
            (0.5, 0.5, -0.5, 1e-8),
            (0.5, 0.5, 1e-9, 1e-6),
            (1e-10, 0.5, 0.125, 1e-6),
            (0.5, 0.5, 0.125, 0.36),
        ] {
            let share = |m| warped_fraction(warp, m - width / 2.0, width).unwrap();
            let now = share(mid);
            let next = share(mid + step);
            assert!((now - share(-mid)).abs() <= error);
            assert!((next - share(-mid + step)).abs() <= 2.0 * error);
            let bins = [
                bin(now, error),
                bin(next.midpoint(share(-mid + step)), error),
            ];
            assert_eq!(midpoint_interval(warp, width, step, bins), None);
        }
        // Individually possible but not successive at a quarter-turn.
        assert_eq!(midpoint_interval(0.5, 0.5, 0.25, [[0.78, 0.79]; 2]), None);
    }
}
