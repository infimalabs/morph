//! Seven-transfer certificate for the grants handbook: 64 owners, one issuance per turn.
use super::{Count, Grid, Rule, Run};

#[path = "caps.rs"]
mod caps;

// Upper bounds on sums of the k largest debts in 64ths. The large ranks
// use the same induction as irrevocable service, rounding the bound up.
const B: [i64; 65] = {
    let mut b = [0; 65];
    let small = [
        63, 124, 183, 240, 296, 350, 403, 455, 503, 551, 598, 643, 686, 727, 767, 808, 848, 886,
        923, 958, 992, 1025, 1110, 1133, 1155, 1177, 1197, 1217, 1236, 1254,
    ];
    let mut k = 63;
    while k > 0 {
        b[k] = if k <= small.len() {
            small[k - 1]
        } else {
            let sum = b[k + 1] + 64;
            sum - sum / (k as i64 + 1)
        };
        k -= 1;
    }
    b
};

impl Run<'_> {
    fn guarded(&mut self) -> bool {
        let tick = self.grid.parts[64][1];
        let debt = &self.owed;
        self.order.sort_unstable_by(|&i, &j| {
            self.comparisons += 1;
            debt[j].cmp(&debt[i])
        });
        let at = |i: usize| debt[self.order[i]];
        let low = tick.times(-56);
        if at(63) < tick.times(-63) || at(56) < low || (at(0) > self.grid.half && at(63) < low) {
            return false;
        }
        let mut sum = Count::ZERO;
        (1..=64).all(|k| {
            sum.add(at(k - 1), 1);
            sum <= tick.times(B[k])
        })
    }

    pub(super) fn repair(&mut self) {
        let demand = matches!(self.rule, Rule::RepairOnDemand);
        let n = self.owed.len();
        for _ in 0..if demand { n - 1 } else { 7 } {
            if matches!(self.rule, Rule::Guarded) && self.guarded() {
                break;
            }
            self.comparisons += n - 1;
            let i = (0..n).rev().max_by_key(|&i| self.owed[i]).unwrap();
            if demand && self.owed[i] <= self.grid.band {
                break;
            }
            self.comparisons += n - 1;
            let j = (0..n).min_by_key(|&j| self.owed[j]).unwrap();
            let mut after = self.owed[i];
            after.add(self.grid.unit, -1);
            if after <= self.owed[j] {
                break;
            }
            assert!(self.owed[j] < Count::ZERO && self.received[j] == 0);
            self.received[i] += 1;
            self.received[j] -= 1;
            self.owed[i] = after;
            self.owed[j].add(self.grid.unit, 1);
        }
    }
}

#[test]
fn crossing_the_ninth_gap_can_require_fractional_ticks() {
    let g = Grid::new(64);
    let tick = g.parts[64][1];
    for last in [55, 56] {
        for split in [8, 9] {
            let mut run = Run::new(&g, 64, Rule::RepairOnDemand);
            for _ in 0..54 {
                run.turn(&[1; 64]);
            }
            // Give ten waiting owners two ticks each, except possibly the
            // last. The first wins, leaving nine unpaid and all others ahead.
            let mut weights = [1; 64];
            let boosted = if last == 55 { 9 } else { 10 };
            weights[..boosted].fill(0);
            weights[54..54 + boosted].fill(2);
            assert_eq!(run.turn(&weights)[54], 1);
            assert!(run.owed[..55].iter().all(|&x| x < Count::ZERO));
            assert_eq!(run.owed[55..63], [tick.times(56); 8]);
            assert_eq!(run.owed[63], tick.times(last as i64));
            weights.fill(0);
            weights[55..55 + split].fill(1);
            run.turn(&weights);
            assert_eq!(run.taken, if split == 9 && last == 56 { 8 } else { 7 });
        }
    }
}

#[test]
fn a_wide_spread_can_wait_beyond_the_seventh_transfer() {
    let g = Grid::new(64);
    let mut runs =
        [Rule::LargestRemainder, Rule::Capped, Rule::Guarded].map(|rule| Run::new(&g, 64, rule));
    for run in &mut runs {
        for _ in 0..31 {
            run.turn(&[1; 64]);
        }
        assert_eq!(run.taken, 0);
        let mut split = [0; 64];
        split[31..63].fill(1);
        run.turn(&split);
    }
    let [best, capped, guard] = &mut runs;
    assert_eq!((best.taken, capped.taken, guard.taken), (31, 7, 0));
    let tick = g.parts[64][1];
    for (run, pairs) in [(&*capped, 24), (&*guard, 31)] {
        for x in [-33, 33] {
            assert_eq!(
                run.owed.iter().filter(|&&d| d == tick.times(x)).count(),
                pairs
            );
        }
    }
    let mut steady = [0; 64];
    steady[63] = 1;
    for moves in [7, 7, 7, 3] {
        let before = capped.taken;
        for run in [&mut *best, &mut *capped, &mut *guard] {
            assert_eq!(run.turn(&steady)[63], 1);
        }
        assert_eq!(capped.taken - before, moves);
    }
    assert_eq!(capped.owed, best.owed);
    assert_eq!(guard.taken, 0);
}

#[test]
fn seven_transfers_are_safe_next_turn_but_not_the_turn_after() {
    let g = Grid::new(64);
    let tick = g.parts[64][1];
    let mut run = Run::new(&g, 64, Rule::OwedMost);
    for i in 0..38 {
        let mut weights = [1; 64];
        if i == 37 {
            weights[i] = 5;
        } else {
            weights[..i].fill(0);
        }
        assert_eq!(run.turn(&weights)[i], 1);
        assert!(run.max <= g.band && run.min >= tick.times(-63));
        run.order.sort_unstable_by_key(|&j| run.owed[j]);
        let mut nine = Count::ZERO;
        for &j in &run.order[55..] {
            nine.add(run.owed[j], 1);
        }
        assert!(nine < tick.times(503));
    }
    // Without payment all 17 violate, but only 16 payments are available.
    for &debt in &run.owed[38..55] {
        let mut due = debt;
        due.add(g.parts[17][1], 2);
        assert!(due > g.band);
    }
}

#[test]
fn seven_transfers_trade_early_work_for_a_lower_peak() {
    let g = Grid::new(64);
    let mut h = Count::ZERO;
    for k in 25..=64 {
        h.add(g.parts[k][1], 1);
    }
    assert!(h < g.parts[64][1].times(62));
    h.add(g.parts[24][1], 1);
    assert!(h > g.band);

    for random in [false, true] {
        let mut rng = crate::mt19937::Random::integer(64);
        let mut weights = [1; 64];
        let mut runs = [
            Rule::RepairOnDemand,
            Rule::LargestRemainder,
            Rule::Capped,
            Rule::Guarded,
        ]
        .map(|rule| Run::new(&g, 64, rule));
        for t in 0..if random { 20_000 } else { 63 } {
            if random {
                crate::redraw(&mut rng, &mut weights);
            } else if t > 0 {
                weights[t - 1] = 0;
            }
            for run in &mut runs {
                run.turn(&weights);
            }
            if !random && t == 39 {
                assert_eq!((runs[0].taken, runs[3].taken), (0, 22));
                println!(
                    "after 40: demand {}, guard {}",
                    runs[0].taken, runs[3].taken
                );
            }
        }
        let moves = runs.each_ref().map(|r| {
            println!(
                "random={random} {:?}: {} moves, peak {}, {} owner comparisons",
                r.rule, r.taken, r.burst, r.comparisons
            );
            (r.taken, r.burst)
        });
        let expected = if random {
            [(0, 0), (4438, 4), (4438, 4), (0, 0)]
        } else {
            [(33, 23), (49, 4), (49, 4), (33, 7)]
        };
        assert_eq!(moves, expected);
    }
}
