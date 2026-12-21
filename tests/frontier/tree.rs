//! Private trial. The entries, their eligibility and their ordering must stay
//! fixed except through `edit`. Drop the borrow and rebuild for a new rule.
use core::cmp::Ordering;

pub(super) struct Tree<'a, T, F, C> {
    entries: &'a mut [T],
    nodes: &'a mut [usize],
    dirty: Option<usize>,
    head: F,
    compare: C,
}

pub(super) fn space(n: usize) -> Option<usize> {
    n.checked_mul(2)?;
    Some(n.saturating_sub(1))
}

impl<'a, T, H, F, C> Tree<'a, T, F, C>
where
    F: Fn(&T) -> Option<&H>,
    C: Fn(&H, &H) -> Ordering,
{
    pub(super) fn new(
        entries: &'a mut [T],
        nodes: &'a mut [usize],
        head: F,
        compare: C,
    ) -> Option<Self> {
        let nodes = nodes.get_mut(..space(entries.len())?)?;
        let mut tree = Self {
            entries,
            nodes,
            dirty: None,
            head,
            compare,
        };
        for parent in (1..tree.entries.len()).rev() {
            tree.play(parent);
        }
        Some(tree)
    }

    // Leaves n..2n are implicit. At non-power-of-two sizes, left does
    // not always mean earlier: ordinals must break ties even at the root.
    fn contender(&self, child: usize) -> Option<(usize, &H)> {
        let i = if child < self.entries.len() {
            self.nodes[child - 1]
        } else {
            child - self.entries.len()
        };
        let row = (self.head)(self.entries.get(i)?)?;
        Some((i, row))
    }

    fn play(&mut self, parent: usize) {
        let winner = match (self.contender(2 * parent), self.contender(2 * parent + 1)) {
            (Some((i, a)), Some((j, b))) => {
                if (self.compare)(a, b).then(i.cmp(&j)).is_le() {
                    i
                } else {
                    j
                }
            }
            (Some((i, _)), _) | (_, Some((i, _))) => i,
            _ => self.entries.len(),
        };
        self.nodes[parent - 1] = winner;
    }

    fn flush(&mut self) {
        if let Some(i) = self.dirty {
            let mut parent = (self.entries.len() + i) / 2;
            while parent != 0 {
                self.play(parent);
                parent /= 2;
            }
            self.dirty = None;
        }
    }

    pub(super) fn winner(&mut self) -> Option<usize> {
        self.flush();
        self.contender(1).map(|(i, _)| i)
    }

    pub(super) fn edit(&mut self, i: usize) -> &mut T {
        self.flush();
        let slot = &mut self.entries[i];
        self.dirty = Some(i);
        slot
    }
}
