//! Dense oldest-first histories for the pump replays.
use morph::experimental::rank::next_word_wide;

fn next(law: &[i128], history: &[i128]) -> i128 {
    next_word_wide(law, history).expect("companion step fits i128")
}

pub(super) fn extend(mut history: Vec<i128>, law: &[i128], width: usize) -> Vec<i128> {
    history.reserve_exact(width.saturating_sub(history.len()));
    while history.len() < width {
        history.push(next(law, &history));
    }
    history
}

/// The law reads only the newest degree-many words, but the whole window shifts.
pub(super) fn tick<V: AsMut<[i128]>>(law: &[i128], mut state: V) -> V {
    let window = state.as_mut();
    let word = next(law, window);
    window.copy_within(1.., 0);
    *window.last_mut().unwrap() = word;
    state
}
