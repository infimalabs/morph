//! Common endpoints, change times and prices of split changes.
use crate::{MOVES, hours};

/// The change split: from this many spare workers to that many, and back.
pub(crate) const ENDS: (u64, u64) = (8, 24);

/// The minutes a split change begins at: every fourth hour of days 2 to 6.
pub(crate) fn starts() -> impl Iterator<Item = usize> {
    hours(6).step_by(4)
}

/// The summed price at each price on a move.
pub(crate) type Sums = [i128; MOVES.len()];

pub(crate) fn add(sums: &mut Sums, weeks_price: crate::Price) {
    for (sum, moving) in sums.iter_mut().zip(MOVES) {
        *sum += weeks_price.at(moving);
    }
}
