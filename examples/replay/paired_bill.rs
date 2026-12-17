/// Relative excess in percent and two paired block standard errors in percentage points.
/// The caller selects a single positive-bill reference for the entire track.
/// Its blocks are consecutive, not independent replications of the experiment.
pub(super) fn relative(blocks: impl ExactSizeIterator<Item = (u64, u64)> + Clone) -> (f64, f64) {
    let m = blocks.len() as f64;
    let (arm, reference) = blocks.clone().fold((0, 0), |(a, r), (x, y)| (a + x, r + y));
    assert!(m > 1.0 && reference > 0);
    let reference = reference as f64;
    let ratio = arm as f64 / reference;
    let ss: f64 = blocks
        .map(|(a, r)| (a as f64 - ratio * r as f64).powi(2))
        .sum();
    (
        100.0 * (ratio - 1.0),
        200.0 * (ss * m / (m - 1.0)).sqrt() / reference,
    )
}
