//! Pay for half-window reads before the routing map is known.
use super::physical;
use std::cell::Cell;
use std::collections::HashMap;

const MAX_M: u32 = 6;

#[derive(Clone, Copy, Debug)]
struct Budget {
    m: u32,
    faults: u32,
    suffix: u32,
}

impl Budget {
    fn repetition(self) -> u32 {
        (2 * self.faults + 1).saturating_sub(self.suffix)
    }

    fn prefix(self, fixed: bool) -> u32 {
        let repeats = self.repetition();
        if fixed || self.m == 1 || repeats == 0 {
            return self.m * repeats;
        }
        if self.faults == 1 && self.m == 2 && self.suffix == 0 {
            return 5;
        }
        assert!(repeats <= 2);
        (2 * self.m).next_power_of_two().ilog2() + 2 * u32::from(repeats == 2)
    }

    fn inspect(self, fixed: bool, read: &mut impl FnMut(u32) -> bool) {
        let repeats = self.repetition();
        if fixed || self.m == 1 || repeats == 0 {
            for gap in 0..self.m {
                for _ in 0..repeats {
                    read(gap);
                }
            }
        } else if self.faults == 1 && self.m == 2 && self.suffix == 0 {
            // The two distinct bits name the four bins. Disagreement spends
            // the only lie, so only one pair can need a third read.
            for gap in 0..self.m {
                if read(gap) != read(gap) {
                    read(gap);
                }
            }
        } else {
            let rank = binary_search(2 * self.m, read);
            if repeats == 2 {
                read(rank);
                read((rank + 1 + self.m) % (2 * self.m));
            }
        }
    }

    fn route(
        self,
        fixed: bool,
        mut acquire: impl FnMut(u32) -> bool,
        disclose: impl FnOnce() -> u32,
    ) -> bool {
        let mut storage = [0; (2 * MAX_M) as usize];
        let misses = &mut storage[..(2 * self.m) as usize];
        let mut read = |gap| {
            let yes = acquire(gap);
            for (rank, lost) in misses.iter_mut().enumerate() {
                *lost += u32::from(physical(self.m, gap, rank as u32) != yes);
            }
            yes
        };
        self.inspect(fixed, &mut read);
        let goal = disclose();
        for _ in 0..self.suffix {
            read(goal);
        }
        let mut decisions = [false; 2];
        for (rank, &lost) in misses.iter().enumerate() {
            if lost <= self.faults {
                decisions[usize::from(physical(self.m, goal, rank as u32))] = true;
            }
        }
        match decisions {
            [false, true] => true,
            [true, false] => false,
            _ => panic!("unsettled chute: {self:?}, {misses:?}, goal={goal}"),
        }
    }
}

// After the first read the clean interval is at most m long. The scan
// starting at its midpoint contains the upper part and not the lower.
fn binary_search(n: u32, read: &mut impl FnMut(u32) -> bool) -> u32 {
    let (mut lo, mut hi) = (0, n);
    while hi - lo > 1 {
        let mid = lo + (hi - lo) / 2;
        if read(mid) {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    lo
}

// Independent instrument: list the occupied bins, not the model's modular
// comparison or the controller's proposed clean range.
fn literal(m: u32, gap: u32, rank: u32) -> bool {
    (gap..gap + m).any(|bin| bin % (2 * m) == rank)
}

fn fault_masks(slots: u32, faults: u32, mut use_mask: impl FnMut(u32)) {
    use_mask(0);
    if faults >= 1 {
        for a in 0..slots {
            use_mask(1 << a);
            if faults == 2 {
                for b in 0..a {
                    use_mask((1 << a) | (1 << b));
                }
            }
        }
    }
}

fn replay(budget: Budget, fixed: bool) {
    let prefix = budget.prefix(fixed);
    let mut worst_prefix = 0;
    for rank in 0..2 * budget.m {
        for goal in 0..2 * budget.m {
            fault_masks(prefix + budget.suffix, budget.faults, |wrong| {
                let used = Cell::new(0);
                let disclosed = Cell::new(None);
                let decision = budget.route(
                    fixed,
                    |gap| {
                        let slot = used.get();
                        used.set(slot + 1);
                        assert!(gap < 2 * budget.m && slot < prefix + budget.suffix);
                        if disclosed.get().is_some() {
                            assert_eq!(gap, goal);
                        } else if fixed {
                            assert_eq!(gap, slot / budget.repetition());
                        }
                        literal(budget.m, gap, rank) ^ (wrong & (1 << slot) != 0)
                    },
                    || {
                        worst_prefix = worst_prefix.max(used.get());
                        assert!(used.get() <= prefix);
                        disclosed.set(Some(used.get()));
                        goal
                    },
                );
                assert_eq!(used.get(), disclosed.get().unwrap() + budget.suffix);
                assert_eq!(
                    decision,
                    literal(budget.m, goal, rank),
                    "{budget:?} fixed={fixed} rank={rank} goal={goal} wrong={wrong:b}"
                );
            });
        }
    }
    assert_eq!(worst_prefix, prefix);
}

#[test]
fn ring_inspections_late_chute_all_fault_placements() {
    for m in 1..=MAX_M {
        for faults in 0..=2 {
            for suffix in 0..=2 * faults + 1 {
                let budget = Budget { m, faults, suffix };
                replay(budget, true);
                if m == 1 || budget.repetition() <= 2 || (m, faults, suffix) == (2, 1, 0) {
                    replay(budget, false);
                }
            }
        }
    }
}

#[test]
fn ring_inspections_late_chute_last_answer_can_lie() {
    let budget = Budget {
        m: 2,
        faults: 1,
        suffix: 1,
    };
    let mut trace = Vec::new();
    assert!(budget.route(
        false,
        |gap| {
            let yes = literal(2, gap, 0) ^ (trace.len() == 4);
            trace.push((gap, yes));
            yes
        },
        || 0
    ));
    assert_eq!(
        trace,
        [(2, false), (1, false), (0, true), (3, true), (0, false)]
    );
}

// Tiny minimax referee: try every physical question at every node, with
// disclosure chosen at the boundary. Neither boundary repeats nor binary
// search nor repetition of the disclosed map is assumed.
type Losses = [u8; 4];
type Key = (Losses, u32, Option<u32>);

struct Tree {
    budget: Budget,
    memo: HashMap<Key, bool>,
}

impl Tree {
    fn wins(&mut self, losses: Losses, left: u32, goal: Option<u32>) -> bool {
        let Budget { m, faults, suffix } = self.budget;
        if let Some(gap) = goal {
            let mut sides = [false; 2];
            for rank in 0..2 * m {
                if u32::from(losses[rank as usize]) <= faults {
                    sides[usize::from(literal(m, gap, rank))] = true;
                }
            }
            if sides != [true; 2] {
                return true;
            }
        }
        if left == 0 {
            return goal.is_none() && (0..2 * m).all(|g| self.wins(losses, suffix, Some(g)));
        }
        let key = (losses, left, goal);
        if let Some(&result) = self.memo.get(&key) {
            return result;
        }
        let result = (0..2 * m).any(|gap| {
            [false, true].into_iter().all(|answer| {
                let mut next = losses;
                for rank in 0..2 * m {
                    let lost = &mut next[rank as usize];
                    *lost =
                        (*lost + u8::from(literal(m, gap, rank) != answer)).min(faults as u8 + 1);
                }
                self.wins(next, left - 1, goal)
            })
        });
        self.memo.insert(key, result);
        result
    }
}

#[test]
fn ring_inspections_late_chute_tiny_prefix_optima() {
    let prove = |m, faults, suffix, prefix| {
        let budget = Budget { m, faults, suffix };
        let mut tree = Tree {
            budget,
            memo: HashMap::new(),
        };
        assert!(tree.wins([0; 4], prefix, None), "{budget:?}");
        if prefix > 0 {
            assert!(!tree.wins([0; 4], prefix - 1, None), "{budget:?}");
        }
    };
    for (suffix, prefix) in [(3, 0), (2, 2), (1, 4), (0, 5)] {
        prove(2, 1, suffix, prefix);
    }
    for (suffix, prefix) in [(5, 0), (4, 2), (3, 4)] {
        prove(2, 2, suffix, prefix);
    }
    for m in 1_u32..=2 {
        prove(m, 0, 0, (2 * m).ilog2());
        prove(m, 0, 1, 0);
    }
    for suffix in 0..=5 {
        prove(1, 2, suffix, 5 - suffix);
    }
}
