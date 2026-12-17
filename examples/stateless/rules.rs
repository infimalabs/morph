//! Rules that set a whole-number size from an input, with or without
//! reading the size held now.

/// How the size of a tick is chosen.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Rule {
    /// The input itself. Reads only the input.
    Exact,
    /// The least point at or above the input on a grid of this step; the
    /// points are the multiples of the step less the offset. Reads only the
    /// input, and stays less than a step above it.
    Grid { step: u64, offset: u64 },
    /// The size held now while it is at most `under` below the input and at
    /// most `over` above it; otherwise the nearer of those two ends.
    Hold { under: u64, over: u64 },
}

impl Rule {
    /// The size after `held` meets `input`. None when a grid's step is zero,
    /// its offset is not below its step, or its point does not fit.
    pub fn size(self, held: u64, input: u64) -> Option<u64> {
        match self {
            Self::Exact => Some(input),
            Self::Grid { step, offset } => {
                if offset >= step {
                    return None;
                }
                // Grid points have residue -offset modulo step. Add only the
                // distance to the next such point; input + offset need not fit.
                let residue = input % step;
                let target = if offset == 0 { 0 } else { step - offset };
                let distance = if residue <= target {
                    target - residue
                } else {
                    step - (residue - target)
                };
                input.checked_add(distance)
            }
            Self::Hold { under, over } => {
                Some(held.clamp(input.saturating_sub(under), input.saturating_add(over)))
            }
        }
    }
}

/// The distance a rule's size travels as the input moves through `inputs`,
/// after the input stood at `before` and the rule at its size for it. A
/// holding rule stood on `before` itself.
pub fn moved(rule: Rule, before: u64, inputs: &[u64]) -> Option<u128> {
    let mut held = rule.size(before, before)?;
    let mut moved = 0u128;
    for &input in inputs {
        let next = rule.size(held, input)?;
        moved += u128::from(next.abs_diff(held));
        held = next;
    }
    Some(moved)
}

/// The lengths of the one-way runs of the input: the most it rises or falls
/// before it turns. Ticks on which it stands still belong to the run around
/// them.
pub fn runs(before: u64, inputs: &[u64]) -> Vec<u64> {
    let mut runs = Vec::new();
    let (mut at, mut rising, mut length) = (before, None, 0u64);
    for &input in inputs {
        if input == at {
            continue;
        }
        let up = input > at;
        if rising.is_some_and(|rising| rising != up) {
            runs.push(length);
            length = 0;
        }
        length += input.abs_diff(at);
        (at, rising) = (input, Some(up));
    }
    if length > 0 {
        runs.push(length);
    }
    runs
}

/// The most that holding within `width` can save over following the input
/// exactly: the lesser of the width and the length, over the runs.
pub fn saving_bound(runs: &[u64], width: u64) -> u128 {
    runs.iter().map(|&run| u128::from(run.min(width))).sum()
}

/// The first of `inputs` by which the input has been seen at two values
/// `width` or more apart. Two holders of one band of that width, begun at
/// any two sizes, hold the same size from there on. None when it never is.
pub fn spanned(inputs: &[u64], width: u64) -> Option<usize> {
    let (mut low, mut high) = (u64::MAX, 0);
    inputs.iter().position(|&input| {
        (low, high) = (low.min(input), high.max(input));
        high - low >= width
    })
}
