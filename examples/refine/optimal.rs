use super::{Cell, MAX_SPLITS};

#[derive(Clone, Copy)]
struct Choice {
    cost: u64,
    split: [u8; 4],
}
const UNREACHED: Choice = Choice {
    cost: u64::MAX,
    split: [0; 4],
};

/// At each node retain a least cost and its four witnesses for every feasible split count.
pub(super) struct Frontier {
    table: Vec<Choice>,
    row: Vec<usize>,
    /// Child-budget pairs compared while merging.
    pub(super) merges: usize,
}

impl Frontier {
    /// A leaf costs `leaf(id)`; splitting a square adds `split(id)` to its four children.
    pub(super) fn new(
        tree: &[Cell],
        budget: usize,
        leaf: impl Fn(usize) -> u64,
        split: impl Fn(usize) -> u64,
    ) -> Self {
        let mut row = Vec::with_capacity(tree.len() + 1);
        row.push(0);
        for cell in tree {
            row.push(row.last().unwrap() + 1 + budget.min((cell.area - 1) / 3));
        }
        let mut table = vec![UNREACHED; *row.last().unwrap()];
        let mut scratch = [[UNREACHED; MAX_SPLITS + 1]; 2];
        let mut merges = 0;
        for id in (0..tree.len()).rev() {
            let start = row[id];
            let n = row[id + 1] - start;
            table[start].cost = leaf(id);
            if n == 1 {
                continue;
            }
            let mut used = 0;
            scratch[0][0] = Choice {
                cost: 0,
                split: [0; 4],
            };
            for side in 0..4 {
                let child = 4 * id + 1 + side;
                let costs = &table[row[child]..row[child + 1]];
                let limit = (used + costs.len() - 1).min(n - 2);
                let (left, right) = scratch.split_at_mut(1);
                let (prev, next) = if side % 2 == 0 {
                    (&left[0], &mut right[0])
                } else {
                    (&right[0], &mut left[0])
                };
                next[..=limit].fill(UNREACHED);
                for (i, prefix) in prev[..=used].iter().enumerate() {
                    for (j, child) in costs.iter().take(limit - i + 1).enumerate() {
                        merges += 1;
                        let cost = prefix.cost + child.cost;
                        if cost < next[i + j].cost {
                            next[i + j] = *prefix;
                            next[i + j].cost = cost;
                            next[i + j].split[side] = j as u8;
                        }
                    }
                }
                used = limit;
            }
            let overhead = split(id);
            for (slot, choice) in table[start + 1..start + n].iter_mut().zip(&scratch[0]) {
                *slot = *choice;
                slot.cost += overhead;
            }
        }
        Self { table, row, merges }
    }

    /// The root's least cost with exactly `splits` splits.
    pub(super) fn cost(&self, splits: usize) -> u64 {
        self.table[splits].cost
    }

    /// The root's witness with exactly `splits` splits.
    pub(super) fn leaves(&self, splits: usize) -> Vec<usize> {
        fn collect(out: &mut Vec<usize>, id: usize, b: usize, table: &[Choice], row: &[usize]) {
            if b == 0 {
                out.push(id);
            } else {
                for (side, &sub) in table[row[id] + b].split.iter().enumerate() {
                    collect(out, 4 * id + 1 + side, usize::from(sub), table, row);
                }
            }
        }
        let mut leaves = Vec::with_capacity(1 + 3 * splits);
        collect(&mut leaves, 0, splits, &self.table, &self.row);
        leaves
    }
}

/// The least squared error with exactly `budget` splits, and a cut that attains it.
pub(super) fn cut(tree: &[Cell], budget: usize) -> (Vec<usize>, u32) {
    let frontier = Frontier::new(tree, budget, |id| tree[id].error.into(), |_| 0);
    let error = u32::try_from(frontier.cost(budget)).unwrap();
    (frontier.leaves(budget), error)
}
