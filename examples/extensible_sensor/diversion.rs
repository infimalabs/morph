use std::ops::Range;

pub(super) const STROKE: i64 = 4;
pub(super) const STEP: i64 = 2;
pub(super) const COMMAND_FEE: u64 = 1;
pub(super) const SWITCH_FEE: u64 = 1;

pub(super) fn displaced(end: u64, stroke: i64) -> Option<u64> {
    end.checked_add_signed(stroke)
}

pub(super) fn safe_stroke(
    ends: impl Iterator<Item = u64> + Clone,
    window: &Range<u64>,
    free: bool,
) -> Option<i64> {
    ends.clone().next()?;
    [0, -STROKE, STROKE].into_iter().find(|&stroke| {
        (stroke == 0 || free)
            && ends
                .clone()
                .all(|end| displaced(end, stroke).is_some_and(|x| window.contains(&x)))
    })
}
