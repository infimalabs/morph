//! The half-turn axis that `turn_reach` and `inverse_pair_turns` both turn about.

/// Unit axis at `azimuth` whose tilt away from north is `atan(1 / sqrt(odds))`.
pub fn axis(odds: f64, azimuth: f64) -> [f64; 3] {
    let horizontal = (1.0 / (1.0 + odds)).sqrt();
    let vertical = (odds / (1.0 + odds)).sqrt();
    [
        horizontal * azimuth.cos(),
        horizontal * azimuth.sin(),
        vertical,
    ]
}
