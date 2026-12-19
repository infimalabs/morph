//! Pay for half-window reads before the routing map is known.
use super::physical;
use crate::inspection_half::{bisect, recheck};
use crate::ring_oracle::{first, probes, wins};
use std::cell::Cell;

#[path = "public_half.rs"]
mod public_half;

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
            let rank = bisect(2 * self.m, read);
            if repeats == 2 {
                recheck(self.m, rank, read);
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

// The blind controller may disclose only where every map has a suffix.
// Neither stage assumes bisection, boundary probes or target repetition.
#[test]
fn ring_inspections_late_chute_tiny_prefix_optima() {
    let prove = |m, faults, suffix, prefix| {
        let budget = Budget { m, faults, suffix };
        let menu = probes(2 * m as usize, m as usize..=m as usize);
        let mut clean = [-1; 4];
        clean[..2 * m as usize].fill(faults as i8);
        let ready = |_, _, left| menu.iter().all(|&goal| wins(left, goal, suffix, 1, &menu));
        let blind = |k| first(clean, 0, k, &menu, 1, &|_, _| true, &ready).is_some();
        assert!(blind(prefix), "{budget:?}");
        if prefix > 0 {
            assert!(!blind(prefix - 1), "{budget:?}");
        }
        if (m, faults, suffix) == (2, 0, 0) {
            // One read per known map wins, but no one blind read works for all.
            assert!(menu.iter().all(|&goal| wins(clean, goal, 1, 1, &menu)));
            assert!(!blind(1));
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
