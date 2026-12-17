//! The forward factor of a charge, as a number and as a ratio of whole
//! numbers.

use super::plant::Ratio;
use morph::cubic::{CubicStep, Orientation};

/// The forward factor of a charge.
pub fn factor(charge: f64) -> f64 {
    let step = CubicStep::new(charge, Orientation::Forward);
    let factor = step.and_then(|step| step.scale().factor());
    factor.expect("a charge from -2 to 2")
}

/// The factor of a charge as a ratio of whole numbers, to one part in
/// 1048576.
pub fn ratio(charge: f64) -> Ratio {
    let per = 1 << 20;
    Ratio {
        up: (factor(charge) * per as f64).round() as u64,
        per,
    }
}
