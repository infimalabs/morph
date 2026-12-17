//! Private scalar projection for the endpoint comparison, not a new kernel domain.
use morph::LogScale;
use morph::cubic::{CubicStep, Orientation};

pub(super) fn scale(q: f64, dir: Orientation) -> Option<LogScale> {
    if let Some(old) = CubicStep::new(q, dir) {
        return Some(old.scale());
    }
    if !(-3.0..=3.0).contains(&q) {
        return None;
    }
    // Upper bounds on the positive root on the two outer wings. Neither
    // branch needs to recover a tiny displacement from unity.
    let mut r: f64 = if q < 0.0 { 0.5 } else { 2.0 };
    for _ in 0..8 {
        let square = r * r;
        let residual = (square - q).mul_add(r, -1.0);
        let next = r - residual / (3.0 * square - q);
        if next == r {
            break;
        }
        r = next;
    }
    let forward = LogScale::from_factor(r)?;
    Some(match dir {
        Orientation::Forward => forward,
        Orientation::Reciprocal => forward.inverse(),
    })
}
