//! A tree of tasks with whole-number shares at every fork, four ways to give
//! its leaves single turns, and a meter for how far each leaf is from its share.

use morph::credit::serve;
use morph::partition::Partition;
use morph::split::Weights;
use morph::turn::{golden, rank};

/// What a tree is built from: a leaf, or children with tuning weights.
/// A fork without children is a leaf.
pub enum Shape {
    Leaf,
    Fork(Vec<(f64, Shape)>),
}

/// Nodes are numbered in the order a walk first meets them, the root first.
pub struct Tree {
    /// Each fork divides `grid` units. All lags use `whole` ticks per turn.
    grid: u64,
    whole: u64,
    pub parent: Vec<usize>,
    pub kids: Vec<Vec<usize>>,
    pub weight: Vec<f64>,
    /// A node's issued share of its parent, in units of `1/grid`.
    pub width: Vec<u64>,
    /// Cumulative widths of each fork's children.
    pub fork_ends: Vec<Vec<u64>>,
    pub depth: Vec<u32>,
    pub height: u32,
    /// Leaves in walk order, so the leaves of any subtree are adjacent.
    pub leaves: Vec<usize>,
    /// Place of the first leaf below each node, including the leaf itself.
    pub place: Vec<usize>,
}

impl Tree {
    /// None when a fork has no weight, or when `bits` times the height is
    /// zero or exceeds 56, the range in which every balance below fits.
    pub fn new(shape: &Shape, bits: u32) -> Option<Self> {
        Self::on_grid(shape, 1_u64.checked_shl(bits)?)
    }

    pub(super) fn on_grid(shape: &Shape, grid: u64) -> Option<Self> {
        let mut tree = Self {
            grid,
            whole: 0,
            parent: Vec::new(),
            kids: Vec::new(),
            weight: Vec::new(),
            width: Vec::new(),
            fork_ends: Vec::new(),
            depth: Vec::new(),
            height: 0,
            leaves: Vec::new(),
            place: Vec::new(),
        };
        tree.grow(shape, 0, 1.0, 0);
        tree.whole = grid.checked_pow(tree.height)?;
        if !(2..=1 << 56).contains(&tree.whole) {
            return None;
        }
        for fork in 0..tree.kids.len() {
            if !tree.kids[fork].is_empty() && !tree.issue(fork) {
                return None;
            }
        }
        Some(tree)
    }

    fn grow(&mut self, shape: &Shape, parent: usize, weight: f64, depth: u32) -> usize {
        let node = self.kids.len();
        self.parent.push(parent);
        self.kids.push(Vec::new());
        self.weight.push(weight);
        self.width.push(0);
        self.fork_ends.push(Vec::new());
        self.depth.push(depth);
        self.place.push(self.leaves.len());
        self.height = self.height.max(depth);
        match shape {
            Shape::Fork(children) if !children.is_empty() => {
                for (weight, child) in children {
                    let kid = self.grow(child, node, *weight, depth + 1);
                    self.kids[node].push(kid);
                }
            }
            _ => {
                self.leaves.push(node);
            }
        }
        node
    }

    /// Reissue a fork's shares from its children's weights; the kernel
    /// rounds each cut once, so the widths sum to `grid` on success. False,
    /// with every width zero, when no child has weight.
    fn issue(&mut self, fork: usize) -> bool {
        let weights: Vec<f64> = self.kids[fork]
            .iter()
            .map(|&kid| self.weight[kid])
            .collect();
        self.install(fork, &weights)
    }

    fn install(&mut self, fork: usize, weights: &[f64]) -> bool {
        let ends = &mut self.fork_ends[fork];
        ends.clear();
        match Weights::of(weights) {
            Some(weights) => ends.extend(weights.ends(self.grid)),
            None => ends.resize(weights.len(), 0),
        }
        let mut start = 0;
        for (&kid, &end) in self.kids[fork].iter().zip(ends.iter()) {
            self.width[kid] = end - start;
            start = end;
        }
        start != 0
    }

    /// Change one node's weight among its siblings. A fork left with no
    /// weight below it leaves its own parent too.
    pub fn set(&mut self, node: usize, weight: f64) {
        self.weight[node] = weight;
        let fork = self.parent[node];
        if node != 0 && !self.issue(fork) {
            self.set(fork, 0.0);
        }
    }

    /// The unit of a leaf's share: every turn is `whole()` units.
    pub fn whole(&self) -> u64 {
        self.whole
    }

    /// A node's share of every turn: the product of the widths above it.
    pub fn share(&self, mut node: usize) -> u64 {
        let mut share = self.grid.pow(self.height - self.depth[node]);
        while node != 0 {
            share *= self.width[node];
            node = self.parent[node];
        }
        share
    }

    /// Cumulative shares of the leaves in walk order.
    pub fn leaf_ends(&self) -> Vec<u64> {
        let mut end = 0;
        let shares = self.leaves.iter().map(|&leaf| {
            end += self.share(leaf);
            end
        });
        shares.collect()
    }

    fn under(&self, mut node: usize, top: usize) -> bool {
        while node != top && node != 0 {
            node = self.parent[node];
        }
        node == top
    }

    /// Proved limits on how far each leaf falls behind and gets ahead when
    /// every fork serves the child it owes most and no share changes, in
    /// units of `1 / (12 * whole())`. A leaf's distance from its share is its
    /// parent's distance times its width, plus its distance from its share of
    /// the turns the parent received; the kernel bounds the second term by
    /// `1/2 + ... + 1/n` behind and `1 - 1/n` ahead for a fork of `n`.
    /// None when a fork has more than four children.
    pub fn nested_limits(&self) -> Option<Vec<(u128, u128)>> {
        let mut limit = vec![(0_u128, 0_u128); self.kids.len()];
        for node in 1..self.kids.len() {
            let fork = self.parent[node];
            let (behind, ahead) = match self.kids[fork].len() {
                1 => (0, 0),
                2 => (6, 6),
                3 => (10, 8),
                4 => (13, 9),
                _ => return None,
            };
            let (unit, width) = (
                u128::from(self.grid.pow(self.depth[node])),
                u128::from(self.width[node]),
            );
            limit[node] = (
                width * limit[fork].0 + behind * unit,
                width * limit[fork].1 + ahead * unit,
            );
        }
        let scale = |leaf: &usize| {
            let factor = u128::from(self.grid.pow(self.height - self.depth[*leaf]));
            (limit[*leaf].0 * factor, limit[*leaf].1 * factor)
        };
        Some(self.leaves.iter().map(scale).collect())
    }
}

// For a fixed roster, keep one residual per gap in leaf order. The fork
// separating the two leaves owns that gap. All amounts use the root grid.
impl Tree {
    fn cuts(&self, fork: usize) -> impl Iterator<Item = (usize, i128)> {
        self.kids[fork]
            .iter()
            .skip(1)
            .zip(&self.fork_ends[fork])
            .map(|(&right, &end)| (self.place[right] - 1, i128::from(end)))
    }

    fn scores<'a>(
        &'a self,
        gaps: &'a [i128],
        fork: usize,
        lag: i128,
    ) -> impl Iterator<Item = (usize, i128)> + 'a {
        // A fork's lag is a multiple of the local grid.
        let scale = lag / i128::from(self.grid);
        let prefixes = self
            .cuts(fork)
            .map(move |(i, end)| gaps[i] + scale * end)
            .chain([lag]);
        self.kids[fork]
            .iter()
            .zip(prefixes)
            .scan(0, |left, (&kid, right)| {
                Some((kid, right - std::mem::replace(left, right)))
            })
    }

    pub(super) fn lag(&self, gaps: &[i128], node: usize) -> i128 {
        if node == 0 {
            return 0;
        }
        let parent = self.parent[node];
        self.scores(gaps, parent, self.lag(gaps, parent))
            .find(|&(kid, _)| kid == node)
            .unwrap()
            .1
    }

    /// Change a live fork's shares without repricing any past entitlement.
    pub fn retune(&mut self, gaps: &mut [i128], fork: usize, weights: &[f64]) {
        assert_eq!(weights.len(), self.kids[fork].len());
        let scale = self.lag(gaps, fork) / i128::from(self.grid);
        for (i, end) in self.cuts(fork) {
            gaps[i] += scale * end;
        }
        for (&kid, &weight) in self.kids[fork].iter().zip(weights) {
            self.weight[kid] = weight;
        }
        assert!(self.install(fork, weights));
        for (i, end) in self.cuts(fork) {
            gaps[i] -= scale * end;
        }
    }

    /// Move the two marks between prebuilt layouts differing by one binary
    /// rotation. `side` is the old paired child's index (0 for XY, 1 for YZ).
    /// The outer fork keeps its preorder index, lag and two levels of precision.
    #[cfg(test)]
    pub(super) fn rotate(
        &self,
        gaps: &mut [i128],
        outer: usize,
        side: usize,
        target: &Tree,
    ) -> Option<()> {
        if self.grid != target.grid || self.whole != target.whole {
            return None;
        }
        let pair = self.kids[outer][side];
        let next = target.kids[outer][1 - side];
        let near = self.width[self.kids[pair][side]];
        let far = target.width[target.kids[next][1 - side]];
        // Equal products at both outside branches force equality in the middle.
        if self.width[pair] * near != self.grid * target.width[target.kids[outer][side]]
            || target.width[next] * far != self.grid * self.width[self.kids[outer][1 - side]]
        {
            return None;
        }
        let (i, _) = self.cuts(pair).next()?;
        let (j, _) = self.cuts(outer).next()?;
        let grid = i128::from(self.grid);
        // Lift the inner mark to the outer fork, then lower the other one.
        // Keep either fork ready for an arbitrary local retune.
        if gaps[j] % grid != 0 {
            return None;
        }
        let lifted = gaps[i] + gaps[j] / grid * i128::from(near);
        if lifted % grid != 0 {
            return None;
        }
        gaps[j] -= lifted / grid * i128::from(far);
        gaps[i] = lifted;
        Some(())
    }

    /// Start with leaves.len() - 1 zeroes. Only the winning path changes.
    pub fn grant(&self, gaps: &mut [i128]) -> usize {
        let whole = i128::from(self.whole());
        let scale = whole / i128::from(self.grid);
        let (mut fork, mut lag) = (0, whole);
        while !self.kids[fork].is_empty() {
            let (winner, score) = self
                .scores(gaps, fork, lag)
                .min_by_key(|&(_, score)| -score)
                .unwrap();
            let leaf = self.place[winner];
            for (i, end) in self.cuts(fork) {
                gaps[i] += scale * end - if leaf <= i { whole } else { 0 };
            }
            (fork, lag) = (winner, score);
        }
        self.place[fork]
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Rule {
    /// One list of leaves; serve whichever is owed most of its product share.
    Flat,
    /// Each fork on the way down serves whichever child it owes most.
    Nested,
    /// The leaf whose stretch of the whole holds the turn's golden position.
    Golden,
    /// The leaf whose stretch holds a pseudorandom position.
    Lottery,
}

pub const RULES: [(Rule, &str); 4] = [
    (Rule::Flat, "flat list"),
    (Rule::Nested, "fork by fork"),
    (Rule::Golden, "golden turn"),
    (Rule::Lottery, "lottery"),
];

fn splitmix(state: &mut u64) -> u64 {
    *state = state.wrapping_add(0x9e37_79b9_7f4a_7c15);
    let mut z = *state;
    z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
    z ^ (z >> 31)
}

/// Zero one balance and add it to the others in proportion to `heirs`, in
/// whole units that conserve it.
fn hand_on(balances: &mut [i64], from: usize, heirs: &[f64]) {
    let amount = std::mem::take(&mut balances[from]);
    let Some(weights) = Weights::of(heirs) else {
        return;
    };
    let mut start = 0;
    for (balance, end) in balances.iter_mut().zip(weights.ends(amount.unsigned_abs())) {
        *balance += amount.signum() * (end - start) as i64;
        start = end;
    }
}

/// The state one rule keeps between turns.
#[derive(Clone)]
pub struct Turns {
    rule: Rule,
    /// What each leaf is owed, in units of `1 / whole()`.
    flat: Vec<i64>,
    /// What each fork owes each child, in units of `1/grid`.
    forks: Vec<Vec<i64>>,
    ends: Vec<u64>,
    state: u64,
}

impl Turns {
    /// `seed` is the first golden turn, or the lottery's seed.
    pub fn new(rule: Rule, tree: &Tree, seed: u64) -> Self {
        Self {
            rule,
            flat: vec![0; tree.leaves.len()],
            forks: tree.kids.iter().map(|kids| vec![0; kids.len()]).collect(),
            ends: tree.leaf_ends(),
            state: seed,
        }
    }

    /// Reread the leaf shares after the tree changed.
    pub fn refresh(&mut self, tree: &Tree) {
        self.ends = tree.leaf_ends();
    }

    /// Cumulative leaf shares as last read.
    pub fn ends(&self) -> &[u64] {
        &self.ends
    }

    /// Every balance this rule holds, added up. Serving and settling keep it.
    pub fn balance(&self) -> i64 {
        self.flat.iter().chain(self.forks.iter().flatten()).sum()
    }

    /// The place of the leaf that takes the next turn. None when no leaf
    /// has a share. A departed leaf can be returned if it was not settled.
    pub fn next(&mut self, tree: &Tree) -> Option<usize> {
        let leaves = Partition::from_ends(&self.ends)?;
        match self.rule {
            Rule::Flat => serve(&mut self.flat, leaves),
            Rule::Nested => {
                let mut node = 0;
                while !tree.kids[node].is_empty() {
                    let shares = Partition::from_ends(&tree.fork_ends[node])?;
                    node = tree.kids[node][serve(&mut self.forks[node], shares)?];
                }
                Some(tree.place[node])
            }
            Rule::Golden => {
                self.state += 1;
                let unit = rank(golden(self.state - 1), leaves.total());
                Some(leaves.locate(unit)?.0)
            }
            Rule::Lottery => {
                let unit = rank(splitmix(&mut self.state), leaves.total());
                Some(leaves.locate(unit)?.0)
            }
        }
    }

    /// After a leaf's weight became zero: hand what it was owed, or owes, to
    /// those that inherit its share. Its balance is then zero and its share
    /// is zero, so it is never chosen again and no entitlement is lost.
    pub fn settle(&mut self, tree: &Tree, leaf: usize) {
        let mut node = tree.leaves[leaf];
        match self.rule {
            Rule::Flat => {
                let mut top = tree.parent[node];
                while top != 0 && tree.width[top] == 0 {
                    top = tree.parent[top];
                }
                let heir = |&node: &usize| match tree.under(node, top) {
                    true => tree.share(node) as f64,
                    false => 0.0,
                };
                let heirs: Vec<f64> = tree.leaves.iter().map(heir).collect();
                hand_on(&mut self.flat, leaf, &heirs);
            }
            Rule::Nested => loop {
                let fork = tree.parent[node];
                let kids = &tree.kids[fork];
                let Some(index) = kids.iter().position(|&kid| kid == node) else {
                    return;
                };
                let heirs: Vec<f64> = kids.iter().map(|&kid| tree.width[kid] as f64).collect();
                hand_on(&mut self.forks[fork], index, &heirs);
                if fork == 0 || tree.width[fork] != 0 {
                    return;
                }
                node = fork;
            },
            Rule::Golden | Rule::Lottery => {}
        }
    }
}

/// How far each leaf has been from its share of the turns so far, read
/// after every turn in units of `1 / whole()`.
pub struct Meter {
    whole: i128,
    due: Vec<i128>,
    got: Vec<i128>,
    /// The most each leaf was ever behind its share, and ahead of it.
    pub behind: Vec<i128>,
    pub ahead: Vec<i128>,
    last: Vec<u64>,
    /// The longest wait for a turn, from the start or from the leaf's turn
    /// before, times the leaf's share when the wait ended.
    pub wait: Vec<u128>,
    /// Longest interval in root turns between two services of this leaf.
    pub gap: Vec<u64>,
    pub turn: u64,
}

impl Meter {
    pub fn new(tree: &Tree) -> Self {
        let leaves = tree.leaves.len();
        Self {
            whole: i128::from(tree.whole()),
            due: vec![0; leaves],
            got: vec![0; leaves],
            behind: vec![0; leaves],
            ahead: vec![0; leaves],
            last: vec![0; leaves],
            wait: vec![0; leaves],
            gap: vec![0; leaves],
            turn: 0,
        }
    }

    /// One turn: every leaf earns its current share and `served` takes the turn.
    pub fn count(&mut self, ends: &[u64], served: Option<usize>) {
        self.turn += 1;
        let mut start = 0;
        for (leaf, &end) in ends.iter().enumerate() {
            let share = end - start;
            start = end;
            self.due[leaf] += i128::from(share);
            if served == Some(leaf) {
                let interval = self.turn - self.last[leaf];
                if self.last[leaf] != 0 {
                    self.gap[leaf] = self.gap[leaf].max(interval);
                }
                let waited = u128::from(interval) * u128::from(share);
                self.wait[leaf] = self.wait[leaf].max(waited);
                self.last[leaf] = self.turn;
                self.got[leaf] += self.whole;
            }
            let lag = self.due[leaf] - self.got[leaf];
            self.behind[leaf] = self.behind[leaf].max(lag);
            self.ahead[leaf] = self.ahead[leaf].max(-lag);
        }
    }

    /// How far a leaf is behind its share now; negative when ahead.
    pub fn lag(&self, leaf: usize) -> i128 {
        self.due[leaf] - self.got[leaf]
    }

    /// Turns each leaf has taken.
    #[cfg(test)]
    pub fn taken(&self) -> Vec<u64> {
        self.got
            .iter()
            .map(|&got| (got / self.whole) as u64)
            .collect()
    }
}
