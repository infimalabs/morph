//! Forced golden cubic and its causal alternating read, from three prior counts.
pub(super) fn advance(previous: &mut [i64; 3], input: i64) -> (i64, i64) {
    let [last, penultimate, third] = *previous;
    let y = input + 2 * penultimate + third;
    *previous = [y, last, penultimate];
    (y, y - last - penultimate)
}
