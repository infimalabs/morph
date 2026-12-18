//! One false report, freely chosen start, exactly half a ring per read.
use super::carousel::{Support, update};
use std::collections::HashMap;

#[path = "destinations.rs"]
mod destinations;
#[path = "late_chute.rs"]
mod late_chute;
#[path = "routes.rs"]
mod routes;
#[path = "zone.rs"]
mod zone;

// Two masks per half let the existing inspection update cover up to 256 ranks.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
struct Ring {
    m: u32,
    halves: [Support; 2],
}

impl Ring {
    fn new(m: u32) -> Self {
        let all = u128::MAX >> (128 - m);
        Self {
            m,
            halves: [(all, all); 2],
        }
    }

    fn answer(self, gap: u32, yes: bool) -> Self {
        // A start in the first half takes its suffix and the opposite prefix.
        let prefix = (1u128 << (gap % self.m)) - 1;
        let first = if yes == (gap < self.m) {
            !prefix
        } else {
            prefix
        };
        let [a, b] = self.halves;
        Self {
            m: self.m,
            halves: [update(a, first), update(b, !first)],
        }
    }

    fn counts(self) -> (u32, u32) {
        let [(l, c), (other_l, other_c)] = self.halves;
        (
            l.count_ones() + other_l.count_ones(),
            c.count_ones() + other_c.count_ones(),
        )
    }

    fn weight(self, left: u32) -> u32 {
        let (live, clean) = self.counts();
        live + left * clean
    }

    fn imbalance(self, gap: u32, left: u32) -> u32 {
        let yes = self.answer(gap, true).weight(left - 1);
        self.weight(left).abs_diff(2 * yes)
    }

    fn balance(self, left: u32) -> u32 {
        (0..self.m)
            .min_by_key(|&g| self.imbalance(g, left))
            .unwrap()
    }

    fn at(self, rank: u32) -> (bool, bool) {
        let (l, c) = self.halves[((rank / self.m) % 2) as usize];
        let bit = 1 << (rank % self.m);
        (l & bit != 0, c & bit != 0)
    }

    // After three reports with a clean rank, read off the three runs in
    // cyclic order. Assert the predicted shape against every physical rank.
    fn runs(self) -> (u32, Runs) {
        let (live, clean) = self.counts();
        assert!(clean > 0 && live <= self.m);
        let first = (0..2 * self.m)
            .find(|&i| self.at(i).0 && !self.at(i + 2 * self.m - 1).0)
            .unwrap();
        let a = (0..live).find(|&i| self.at(first + i).1).unwrap();
        for i in 0..2 * self.m {
            assert_eq!(self.at(first + i), (i < live, (a..a + clean).contains(&i)));
        }
        (first, [a, clean, live - a - clean])
    }
}

type Runs = [u32; 3]; // spent, clean, spent

// Keep the first x ranks and allow each excluded clean rank one mismatch.
fn prefix([a, c, _]: Runs, x: u32) -> Runs {
    let kept = x.saturating_sub(a).min(c);
    [a.min(x), kept, x.saturating_sub(a + c) + c - kept]
}

fn split(runs @ [a, c, b]: Runs, x: u32) -> [Runs; 2] {
    let [right, clean, left] = prefix([b, c, a], a + c + b - x);
    [prefix(runs, x), [left, clean, right]]
}

// Translation has no price. Cache the cut offset, never a physical gap.
#[derive(Default)]
struct Search(HashMap<(Runs, u32), Option<u32>>);

impl Search {
    fn cut(&mut self, runs @ [a, c, b]: Runs, left: u32) -> Option<u32> {
        let live = a + c + b;
        if live + left * c > 1 << left {
            return None;
        }
        if live <= 1 || c == 0 {
            // No lie remains: the count alone determines feasibility.
            return Some(live / 2);
        }
        if let Some(answer) = self.0.get(&(runs, left)) {
            return *answer;
        }
        let cut = (1..live).find(|&x| {
            let children = split(runs, x);
            children
                .iter()
                .all(|[l, k, r]| l + left * k + r <= 1 << (left - 1))
                && children
                    .into_iter()
                    .all(|child| self.cut(child, left - 1).is_some())
        });
        self.0.insert((runs, left), cut);
        cut
    }
}

fn physical(m: u32, gap: u32, rank: u32) -> bool {
    (rank + 2 * m - gap) % (2 * m) < m
}

#[test]
fn ring_inspections_jumping_semicircles() {
    for (m, budget, balanced_reads) in [(8, 8, 8), (64, 11, 11), (128, 12, 3)] {
        if m != 8 {
            assert!(2 * m * budget > 1 << (budget - 1));
        }
        let mut search = Search::default();
        let (mut early, mut spent_only) = (false, false);
        for rank in 0..2 * m {
            for lie in 0..=budget {
                let mut ring = Ring::new(m);
                for tick in 0..budget {
                    let left = budget - tick;
                    let (live, clean) = ring.counts();
                    let gap = if live == 1 {
                        early = true;
                        0 // Pad even an early decision to exercise late lies.
                    } else if tick >= balanced_reads && clean != 0 {
                        let (first, runs) = ring.runs();
                        let x = search.cut(runs, left).unwrap();
                        // End the half-window at the chosen cut.
                        let gap = (first + x + m) % (2 * m);
                        for (yes, child) in [true, false].into_iter().zip(split(runs, x)) {
                            let arc = ring.answer(gap, yes);
                            if child[1] == 0 {
                                assert_eq!(arc.counts(), (child.iter().sum(), 0));
                            } else {
                                assert_eq!(arc.runs().1, child);
                            }
                        }
                        gap
                    } else {
                        let g = ring.balance(left);
                        if clean == 0 {
                            spent_only = true;
                            assert!(ring.imbalance(g, left) <= 1);
                        }
                        g
                    };
                    ring = ring.answer(gap, physical(m, gap, rank) ^ (tick == lie));
                }
                assert_eq!(ring.counts(), (1, u32::from(lie == budget)));
                assert!(ring.at(rank).0);
            }
        }
        assert!(early && spent_only);
    }
}

#[test]
fn ring_inspections_forced_cuts_and_failed_balance() {
    // At 16 the counting bound is tight: every reachable child must halve.
    let mut ring = Ring::new(8).answer(0, true);
    for (left, only) in [(6, 4), (5, 6)] {
        let mut exact = (0..8).filter(|&g| ring.imbalance(g, left) == 0);
        assert_eq!(exact.next(), Some(only));
        assert_eq!(exact.next(), None);
        ring = ring.answer(only, true);
    }
    assert_eq!(ring.runs(), (4, [2, 2, 4]));
    assert!((0..8).all(|g| ring.imbalance(g, 4) != 0));
    assert_eq!(Search::default().cut([2, 2, 4], 4), None);

    let (half, budget) = (128, 12);
    let mut ring = Ring::new(half);
    for tick in 0..budget {
        let gap = ring.balance(budget - tick);
        let truth = physical(half, gap, 66);
        assert_eq!(truth, physical(half, gap, 67) ^ (tick == 9));
        ring = ring.answer(gap, truth);
    }
    assert_eq!(ring.at(66), (true, true));
    assert_eq!(ring.at(67), (true, false));
}
