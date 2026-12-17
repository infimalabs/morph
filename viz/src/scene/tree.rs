//! A plastic split is a substitution on an ordered interval. Its arrival
//! tape forgets the order; its discounted value forgets even the tape.

use morph::ring::Plastic;

pub const DEFAULT: &str = "SS..S..";
const DEPTH: usize = 8;

/// Drawing width only. The ownership test below uses no rounded endpoints.
pub fn width(tick: usize) -> f64 {
    Plastic::RHO.powi(-(tick as i32))
}

fn delays(branch: char) -> Option<(usize, usize)> {
    match branch {
        'S' => Some((2, 3)),
        'L' => Some((1, 5)),
        _ => None,
    }
}

/// Route key 1/3 through one split at a time. Keep this cursor to continue
/// without a tree. Keep elapsed ticks separately if the deadline matters.
///
/// For this starting key there are exactly **22 reachable states**. The
/// `one_third_has_22_distinguishable_positions` test closes the exact triples
/// under both choices, checking each inverse. Induction then covers every
/// finite path, even if the next choice depends on past replies. To merge
/// states for one more step, both output delays and the previous classes
/// of both successors must match. Starting with one class at zero steps,
/// this gives 3, 6, 11, 16, 20, 22 classes at horizons 1 through 6. Hence
/// no two states can share a code for arbitrary future choices. This is
/// a state count, not a linear rank or a bound for other starting keys.
///
/// ```
/// use morph_viz::scene::tree::Third;
/// let mut route = Third::START;
/// assert_eq!(route.split('S'), Some(2)); // left, ready in two ticks
/// assert_eq!(route.split('S'), Some(3)); // right this time
/// let mut other = route;
/// other.split('L').unwrap();
/// // The next five short splits look the same. The long split separates them.
/// for _ in 0..5 {
///     assert_eq!(route.split('S'), Some(2));
///     assert_eq!(other.split('S'), Some(2));
/// }
/// assert_eq!(route.split('L'), Some(1));
/// assert_eq!(other.split('L'), Some(5));
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Third(Plastic);

impl Third {
    /// Three times the local key, so comparison with a cut is integral.
    pub const START: Self = Self(Plastic([1, 0, 0]));

    /// The checkpoint bit: is the key strictly past 1/3 of this interval?
    /// Save it together with the elapsed delay, not the number of splits.
    pub fn above_third(self) -> bool {
        self.0.checked_sub(Self::START.0).unwrap().signum() > 0
    }

    /// Restore at a split boundary with a known elapsed clock. The clock
    /// must belong to this route. `None` means no path reaches this bit
    /// at this tick; success cannot certify which path was taken.
    ///
    /// Why 13? In the basis (1, ρ, ρ²), let q be three times the local key.
    /// Either branch gives q' ≡ ρ^delay q modulo 3: changing the origin
    /// adds a multiple of 3. Thus q ≡ ρ^tick. These residues have period
    /// 13 since ρ¹³ = 7 + 12ρ + 9ρ². The closure test checks that at most
    /// one reachable q lies on each side of 1 at each phase (equality goes
    /// with the lower side). Keep the earliest arrival too: six S splits
    /// return to START at tick 13, so prepending this loop realizes every
    /// later arrival with that phase.
    ///
    /// ```
    /// use morph_viz::scene::tree::Third;
    /// // SLL and SLSS both reach tick 8 but disagree on the next short split.
    /// for (path, expected) in [("SLL", 2), ("SLSS", 3)] {
    ///     let mut cursor = Third::START;
    ///     let elapsed: usize = path.chars().map(|s| cursor.split(s).unwrap()).sum();
    ///     assert_eq!(elapsed, 8);
    ///     let bit = cursor.above_third();
    ///     let mut restored = Third::resume(elapsed, bit).unwrap();
    ///     assert_eq!(restored.split('S'), Some(expected));
    /// }
    /// ```
    pub fn resume(elapsed: usize, above: bool) -> Option<Self> {
        // One shared decoder, built only for hosts using checkpoints.
        type Slots = [[Option<(usize, Third)>; 2]; 13];
        fn visit(slots: &mut Slots, tick: usize, key: Third) {
            let slot = &mut slots[tick % 13][usize::from(key.above_third())];
            if let Some((first, old)) = *slot {
                assert_eq!(old, key);
                if first <= tick {
                    return;
                }
            }
            *slot = Some((tick, key));
            for rule in ['S', 'L'] {
                let mut next = key;
                let delay = next.split(rule).unwrap();
                visit(slots, tick + delay, next);
            }
        }
        static TABLE: std::sync::LazyLock<Slots> = std::sync::LazyLock::new(|| {
            let mut slots = [[None; 2]; 13];
            visit(&mut slots, 0, Third::START);
            slots
        });
        let (first, key) = TABLE[elapsed % 13][usize::from(above)]?;
        (elapsed >= first).then_some(key)
    }

    /// Return the chosen child's delay: left/right = 2/3 for S, 1/5 for L.
    /// Any other input returns `None` without advancing.
    pub fn split(&mut self, branch: char) -> Option<usize> {
        let (a, b) = delays(branch)?;
        // Scale into the left child's units. On the right, subtract the
        // left width and rescale. All reachable triples lie in [-3,3]^3
        // (see the exhaustive closure test), independent of path length.
        for _ in 0..a {
            self.0 = self.0.checked_mul_rho().unwrap();
        }
        let offset = self.0.checked_sub(Plastic([3, 0, 0])).unwrap();
        if offset.signum() < 0 {
            return Some(a);
        }
        self.0 = offset;
        for _ in a..b {
            self.0 = self.0.checked_mul_rho().unwrap();
        }
        Some(b)
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Node {
    pub branch: char,
    pub depth: usize,
    pub tick: usize,
    /// Descendant leaves in left-to-right order, `first..end`.
    pub first: usize,
    pub end: usize,
}

#[derive(Debug)]
pub struct Tree {
    nodes: Vec<Node>,
    counts: Vec<usize>,
    probe: usize,
    cursor: Third,
}

impl Tree {
    /// Preorder: `.` stops, `S` and `L` each take two more trees.
    pub fn parse(word: &str) -> Result<Self, &'static str> {
        if word.len() > (2 << DEPTH) - 1 {
            return Err("tree too long for depth 8");
        }
        let mut tree = Self {
            nodes: Vec::with_capacity(word.len()),
            counts: Vec::new(),
            probe: 0,
            cursor: Third::START,
        };
        let mut input = word.chars();
        tree.read(&mut input, 0, 0, 0)?;
        if input.next().is_some() {
            return Err("extra input after tree");
        }
        tree.locate_probe();
        Ok(tree)
    }

    fn read(
        &mut self,
        input: &mut std::str::Chars<'_>,
        depth: usize,
        tick: usize,
        first: usize,
    ) -> Result<usize, &'static str> {
        let branch = input.next().ok_or("missing tree node")?;
        let index = self.nodes.len();
        self.nodes.push(Node {
            branch,
            depth,
            tick,
            first,
            end: first + 1,
        });
        if branch == '.' {
            if self.counts.len() <= tick {
                self.counts.resize(tick + 1, 0);
            }
            self.counts[tick] += 1;
            return Ok(first + 1);
        }
        let (left, right) = delays(branch).ok_or("tree: expected S, L or .")?;
        if depth == DEPTH {
            return Err("tree exceeds depth 8");
        }
        let mid = self.read(input, depth + 1, tick + left, first)?;
        let end = self.read(input, depth + 1, tick + right, mid)?;
        self.nodes[index].end = end;
        Ok(end)
    }

    pub fn nodes(&self) -> &[Node] {
        &self.nodes
    }

    pub fn counts(&self) -> &[usize] {
        &self.counts
    }

    /// Horner at 1/ρ in the basis (1, ρ, ρ²). At most 256 arrivals,
    /// each shifted at most 40 times; one shift at most doubles a coefficient.
    pub fn value(&self) -> Plastic {
        self.counts
            .iter()
            .rev()
            .fold(Plastic::default(), |sum, &n| {
                let mut next = sum.checked_div_rho().unwrap();
                next.0[0] += n as i128;
                next
            })
    }

    pub fn parity(&self) -> i32 {
        self.counts.iter().rev().fold(0, |p, &n| n as i32 - p)
    }

    /// Preorder index of the leaf owning 1/3, using the exact [`Third`] cursor.
    pub fn probe(&self) -> usize {
        self.probe
    }

    /// Local position of 1/3 inside its leaf. Split this copy to forecast
    /// another cut without changing the tree.
    pub fn probe_cursor(&self) -> Third {
        self.cursor
    }

    fn locate_probe(&mut self) {
        let mut i = 0;
        while self.nodes[i].branch != '.' {
            let parent = self.nodes[i];
            let delay = self.cursor.split(parent.branch).unwrap();
            i += 1;
            let left = self.nodes[i];
            if parent.tick + delay != left.tick {
                // A full binary subtree with k leaves occupies 2k−1 nodes.
                i += 2 * (left.end - left.first) - 1;
            }
        }
        self.probe = i;
    }
}

#[cfg(any(target_arch = "wasm32", test))]
pub(crate) mod board;

#[cfg(test)]
mod exchange;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn one_third_has_22_distinguishable_positions() {
        let mut states = vec![Third::START];
        let mut edges = Vec::new();
        while edges.len() < states.len() {
            let here = states[edges.len()];
            let row = [('S', 2, 3), ('L', 1, 5)].map(|(branch, left, right)| {
                let mut next = here;
                let delay = next.split(branch).unwrap();
                assert!(delay == left || delay == right);
                let Third(Plastic(coefficients)) = next;
                assert!(coefficients.into_iter().all(|c| (-3..=3).contains(&c)));
                // Check from the outside in: undo the contraction about
                // endpoint 0 or 1 and recover the exact pre-split key.
                let origin = Plastic([if delay == left { 0 } else { 3 }, 0, 0]);
                let mut old = next.0.checked_sub(origin).unwrap();
                for _ in 0..delay {
                    old = old.checked_div_rho().unwrap();
                }
                assert_eq!(old.checked_add(origin), Some(here.0));
                assert_eq!(next.0.signum(), 1);
                assert_eq!(next.0.checked_sub(Plastic([3, 0, 0])).unwrap().signum(), -1);
                let index = states.iter().position(|&s| s == next).unwrap_or_else(|| {
                    states.push(next);
                    states.len() - 1
                });
                (delay, index)
            });
            edges.push(row);
        }
        assert_eq!(states.len(), 22);

        // Recover phase independently from each triple, without the clock
        // or traversal order used by the decoder.
        let residue = |Plastic(c): Plastic| c.map(|v| v.rem_euclid(3));
        let mut power = Third::START.0;
        let mut checked = 0;
        for phase in 0..13 {
            for bit in [false, true] {
                let mut matching = states
                    .iter()
                    .copied()
                    .filter(|s| residue(s.0) == residue(power) && s.above_third() == bit);
                let state = matching.next();
                assert!(matching.next().is_none());
                // Even the last new state has arrived by the second lap.
                assert_eq!(Third::resume(phase + 13, bit), state);
                if let Some(s) = state {
                    checked += 1;
                    for rule in ['S', 'L'] {
                        let mut resumed = Third::resume(phase + 13, bit).unwrap();
                        let mut direct = s;
                        let delay = direct.split(rule).unwrap();
                        assert_eq!(resumed.split(rule), Some(delay));
                        assert_eq!(resumed, direct);
                        assert_eq!(
                            Third::resume(phase + 13 + delay, direct.above_third()),
                            Some(direct)
                        );
                    }
                }
            }
            power = power.checked_mul_rho().unwrap();
        }
        assert_eq!(power, Plastic([7, 12, 9]));
        assert_eq!(checked, states.len());

        // Before the first wrap, a valid residue may belong to a key that
        // hasn't arrived yet. Advance by actual delays, not clock phases.
        let mut arrivals = [[false; 22]; 13];
        arrivals[0][0] = true;
        for tick in 0..13 {
            for (i, row) in edges.iter().enumerate() {
                if arrivals[tick][i] {
                    for &(delay, next) in row {
                        if tick + delay < 13 {
                            arrivals[tick + delay][next] = true;
                        }
                    }
                }
            }
            for bit in [false, true] {
                let expected = states
                    .iter()
                    .enumerate()
                    .find(|(i, key)| arrivals[tick][*i] && key.above_third() == bit);
                assert_eq!(Third::resume(tick, bit), expected.map(|(_, key)| *key));
            }
        }

        // At horizon zero no output is required. Two states agree for h+1
        // steps iff both possible delays and the h-step successor classes agree.
        let mut classes = vec![0; states.len()];
        for expected in [3, 6, 11, 16, 20, 22] {
            let mut seen = std::collections::BTreeMap::new();
            classes = edges
                .iter()
                .map(|row| {
                    let key = row.map(|(delay, i)| (delay, classes[i]));
                    let id = seen.len();
                    *seen.entry(key).or_insert(id)
                })
                .collect();
            assert_eq!(seen.len(), expected);
        }
    }

    #[test]
    fn two_different_paths_can_resume_at_the_same_interval() {
        for (rule, expected) in [
            ('S', &[2, 3, 2, 2, 2, 2][..]),
            ('L', &[1, 1, 1, 5, 1, 1, 1, 1, 1]),
        ] {
            let mut route = Third::START;
            let mut tick = 0;
            for &delay in expected {
                assert!(tick == 0 || route != Third::START);
                assert_eq!(route.split(rule), Some(delay));
                tick += delay;
            }
            assert_eq!(tick, 13);
            assert_eq!(route, Third::START);
        }
    }

    #[test]
    fn equal_discounts_then_equal_tapes_still_leave_a_choice() {
        for (word, ticks, parity, owner) in [
            (".", &[0][..], 1, 0),
            ("S..", &[2, 3], 0, 2),
            ("L..", &[1, 5], -2, 1),
            (DEFAULT, &[4, 5, 5, 6], 0, 5),
            ("SS...", &[4, 5, 3], -1, 5),
            ("LS...", &[3, 4, 5], -1, 3),
        ] {
            let t = Tree::parse(word).unwrap();
            assert_eq!(t.value(), Plastic([1, 0, 0]));
            assert_eq!(t.parity(), parity);
            let leaves = t.nodes().iter().filter(|n| n.branch == '.');
            assert!(leaves.map(|n| n.tick).eq(ticks.iter().copied()));
            assert_eq!(t.nodes()[t.probe()].tick, owner);
        }
        let t = Tree::parse("LS...").unwrap();
        assert_eq!(t.counts(), Tree::parse("SS...").unwrap().counts());
        assert!(t.nodes().iter().map(|n| (n.depth, n.first, n.end)).eq([
            (0, 0, 3),
            (1, 0, 2),
            (2, 0, 1),
            (2, 1, 2),
            (1, 2, 3),
        ]));
    }

    #[test]
    fn one_cached_answer_cannot_route_the_same_key_after_grafting() {
        // Independent of probe's tree descent: scan the ordered, half-open
        // leaf intervals. The order is exactly what the tape drops.
        let route = |tree: &Tree, key: f64| {
            let mut end = 0.;
            for n in tree.nodes().iter().filter(|n| n.branch == '.') {
                end += width(n.tick);
                if key < end {
                    return n.tick;
                }
            }
            panic!("uncovered key {key}");
        };
        let read = |t: &Tree| t.nodes()[t.probe()].tick;
        let key = 1. / 3.;
        let words = ["S.SS...", "S.LS..."];
        let parts = words.map(|w| Tree::parse(w).unwrap());
        assert_eq!(parts[0].counts(), parts[1].counts());
        for part in &parts {
            assert_eq!(read(part), 2);
            assert_eq!(read(part), route(part, key));
        }
        // Both parents send this key left, but only S sends it beyond
        // the child's first boundary. The two grafts still tie in time bins.
        for (parent, delay, expected) in [('L', 1, [3, 3]), ('S', 2, [9, 8])] {
            let trees = words.map(|w| Tree::parse(&format!("{parent}{w}.")).unwrap());
            assert_eq!(trees[0].counts(), trees[1].counts());
            for i in 0..2 {
                let tick = read(&trees[i]);
                assert_eq!(tick, expected[i]);
                assert_eq!(tick, route(&trees[i], key));
                assert_eq!(tick, delay + route(&parts[i], key / width(delay)));
            }
        }
    }

    #[test]
    fn last_level_has_all_binomial_multiplicities_and_no_ninth_split() {
        let mut word = String::from(".");
        for _ in 0..8 {
            word = format!("L{word}{word}");
        }
        let t = Tree::parse(&word).unwrap();
        let mut expected = [0; 41];
        for (i, n) in [1, 8, 28, 56, 70, 56, 28, 8, 1].into_iter().enumerate() {
            expected[8 + 4 * i] = n;
        }
        assert_eq!(t.counts(), expected);
        assert_eq!(t.value(), Plastic([1, 0, 0]));
        let mut end = 0.;
        for (i, n) in t
            .nodes()
            .iter()
            .enumerate()
            .filter(|(_, n)| n.branch == '.')
        {
            let start = end;
            end += width(n.tick);
            assert_eq!(i == t.probe(), (start..end).contains(&(1. / 3.)));
        }
        assert!((end - 1.).abs() < 1e-13);
        for invalid in [
            "",
            "S.",
            "..",
            "s..",
            "Sλ.",
            "LLLLLLLLL..........",
            &format!("S{word}."),
        ] {
            assert!(Tree::parse(invalid).is_err());
        }
    }
}
