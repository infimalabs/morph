#[test]
fn paired_losses_need_a_boundary_valid_at_every_look() {
    const ROUNDS: usize = 24;
    const INVERSE_NOMINAL_ALPHA: u64 = 20;
    const BOUNDARY_SCALE: usize = 5;
    const BOUNDARY_INTERCEPT: usize = 75;
    const FIRST_IDENTICAL_SIGN_CROSSING: usize = 19;
    // Count by number of positive differences. Rejected prefixes never
    // branch again in the survivor columns, but still count in the null.
    let mut paths = [[0_u64; 3]; ROUNDS + 1];
    paths[0] = [1; 3];
    let mut final_rejections = 0;
    for t in 1..=ROUNDS {
        for k in (1..=t).rev() {
            let previous = paths[k - 1];
            for (count, extra) in paths[k].iter_mut().zip(previous) {
                *count += extra;
            }
        }
        final_rejections = 0;
        for k in 0..=t {
            let gap = (2 * k).abs_diff(t);
            let tail: u64 = (0..=t)
                .filter(|&i| (2 * i).abs_diff(t) >= gap)
                .map(|i| paths[i][0])
                .sum();
            if INVERSE_NOMINAL_ALPHA * tail <= 1 << t {
                final_rejections += paths[k][0];
                paths[k][1] = 0;
            }
            if BOUNDARY_SCALE * gap >= BOUNDARY_INTERCEPT + t {
                paths[k][2] = 0;
            }
        }
        let alive = u64::from(t < FIRST_IDENTICAL_SIGN_CROSSING);
        assert_eq!(paths[0][2], alive);
        assert_eq!(paths[t][2], alive);
    }
    let hits = |j: usize| (1_u64 << ROUNDS) - paths.iter().map(|p| p[j]).sum::<u64>();
    assert_eq!(final_rejections, 380_102);
    assert_eq!(hits(1), 1_891_912);
    assert_eq!(hits(2), 672);
}
