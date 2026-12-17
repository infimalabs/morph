use super::{Meter, Tree};

/// One row per occupied depth. A zero gap means no leaf at that depth
/// received two turns. Neither the initial nor the unfinished wait is a pair.
#[derive(Clone, Copy, Default)]
pub(super) struct Level {
    pub leaves: usize,
    pub behind: i128,
    pub gap: u64,
}

pub(super) fn profile(tree: &Tree, meter: &Meter) -> Vec<Level> {
    let mut levels = vec![Level::default(); tree.height as usize + 1];
    for (leaf, &node) in tree.leaves.iter().enumerate() {
        let level = &mut levels[tree.depth[node] as usize];
        level.leaves += 1;
        level.behind = level.behind.max(meter.behind[leaf]);
        level.gap = level.gap.max(meter.gap[leaf]);
    }
    levels
}
