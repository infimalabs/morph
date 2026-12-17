//! How far to move toward the cheaper of two proposed allocations.

use super::{
    Adaptive, Contest, Desk, HORIZONS, IntegerWeights, Rule, movement, reader, served, split,
};
use morph::experimental::stream::lead;
use morph::split::PLASTIC;
use std::cmp::Reverse;

#[path = "frozen.rs"]
mod frozen;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Policy {
    Stay,
    Whole,
    Binary,
    Every,
    Plastic,
    Free,
    Recent,
}

use Policy::*;
const POLICIES: [Policy; 7] = [Stay, Whole, Binary, Every, Plastic, Free, Recent];

// For queue q, service with k units minus service with k-1 is exactly
// [requests[q] >= k]. All policies see these differences, even for units
// they didn't issue. Storage is linear in queues times the small budget.
struct Evidence {
    slots: Vec<Vec<Adaptive>>,
    samples: usize,
}

impl Evidence {
    fn new(queues: usize, budget: u64) -> Self {
        Self {
            slots: (0..queues)
                .map(|_| (0..budget).map(|_| reader(HORIZONS[0])).collect())
                .collect(),
            samples: 0,
        }
    }

    fn settle(&mut self, requests: &[u64]) {
        self.samples += 1;
        for (slots, &count) in self.slots.iter_mut().zip(requests) {
            for (i, slot) in slots.iter_mut().enumerate() {
                slot.push(i64::from(count > i as u64));
            }
        }
    }
}

struct Unit {
    queue: usize,
    index: u64,
    hits: usize,
    expected: i64,
}

#[derive(Default)]
struct Route {
    give: Vec<Unit>,
    take: Vec<Unit>,
}

impl Route {
    fn rank(&mut self, old: &[u64], goal: &[u64], past: &[Vec<u64>], evidence: &Evidence) {
        self.give.clear();
        self.take.clear();
        if evidence.samples == 0 {
            return;
        }
        for (q, (&a, &b)) in old.iter().zip(goal).enumerate() {
            let side = if a > b {
                &mut self.give
            } else {
                &mut self.take
            };
            for index in a.min(b)..a.max(b) {
                let hits = past.iter().filter(|r| r[q] > index).count();
                let forecast = evidence.slots[q][index as usize].forecast().unwrap();
                side.push(Unit {
                    queue: q,
                    index,
                    hits,
                    expected: forecast.value.clamp(0, 1),
                });
            }
        }
        // Hits cannot increase with index. Break ties in stack order so
        // each transfer really removes the top unit and fills the next.
        self.give
            .sort_unstable_by_key(|u| (u.hits, u.queue, Reverse(u.index)));
        self.take
            .sort_unstable_by_key(|u| (Reverse(u.hits), u.queue, u.index));
    }

    fn choose(&self, policy: Policy, receipts: usize) -> usize {
        let d = self.give.len();
        if d == 0 || policy == Stay {
            return 0;
        }
        if policy == Whole {
            return d;
        }
        let mut ends = IntegerWeights::of(&PLASTIC).unwrap().ends(d as u64);
        let boundaries = [ends.next().unwrap(), ends.next().unwrap()];
        let scale = if policy == Recent {
            receipts as i128
        } else {
            1
        };
        let value = |u: &Unit| {
            if policy == Recent {
                u.hits as i128
            } else {
                i128::from(u.expected)
            }
        };
        let mut gain = 0;
        let standings = (0..=d).map(|k| {
            if k > 0 {
                gain += value(&self.take[k - 1]) - value(&self.give[k - 1]);
            }
            let allowed = k == 0
                || k == d
                || policy == Every
                || (policy != Binary && boundaries.contains(&(k as u64)));
            // Common offset d bounds the largest possible gain. One job
            // pays for three moves; lead prefers the shorter prefix on ties.
            let moves = if policy == Free { 0 } else { k as i128 * scale };
            allowed.then_some(((3 * (d as i128 * scale - gain) + moves) as u128, 0))
        });
        lead(standings).unwrap().0
    }

    fn apply(&self, units: &mut [u64], count: usize) {
        for (from, to) in self.give[..count].iter().zip(&self.take) {
            debug_assert_eq!(units[from.queue], from.index + 1);
            debug_assert_eq!(units[to.queue], to.index);
            units[from.queue] -= 1;
            units[to.queue] += 1;
        }
    }
}

#[derive(Default, Clone, Copy)]
struct Total {
    jobs: u128,
    moved: u128,
    partial: usize,
    first_move: Option<usize>,
}

fn replay(ticks: &[Vec<u64>], budget: u64, block: usize, freeze: Option<usize>) {
    let mut trial = freeze.map(|cut| frozen::Trial::new(ticks, cut, budget as usize));
    let queues = ticks[0].len();
    let mut desk = Desk::new(Rule::Forecast, queues, HORIZONS[0]);
    let mut contest = Contest::new(queues, HORIZONS[0]);
    let mut evidence = Evidence::new(queues, budget);
    let mut route = Route::default();
    let equal = vec![1; queues];
    let mut paths = POLICIES.map(|_| (split(budget, &equal), 0));
    let mut totals = [Total::default(); POLICIES.len()];
    for (t, requests) in ticks.iter().enumerate() {
        let [count, _] = contest.issue(&desk.readers, budget);
        let goals = [
            contest.candidates[count].units.as_slice(),
            &contest.local_units,
        ];
        let past = &ticks[t.saturating_sub(HORIZONS[0])..t];
        for (i, (units, previous)) in paths.iter_mut().enumerate() {
            let [a, b] = goals.map(|g| movement(units, g));
            if a != b {
                *previous = usize::from(b < a);
            }
            let goal = goals[*previous];
            route.rank(units, goal, past, &evidence);
            let k = route.choose(POLICIES[i], past.len());
            route.apply(units, k);
            if let Some(trial) = &mut trial {
                trial.ranked(t, POLICIES[i], units, k, requests);
            }
            let total = &mut totals[i];
            total.jobs += u128::from(served(units, requests));
            total.moved += k as u128;
            if k > 0 {
                total.first_move.get_or_insert(t % block);
                total.partial += usize::from(k < route.give.len());
            }
        }
        evidence.settle(requests);
        contest.receive(requests);
        desk.receive(requests);
        if (t + 1) % block == 0 {
            println!(
                "  ticks {}..={t}: jobs/moves, partial ticks, first move offset",
                t + 1 - block
            );
            for (policy, total) in POLICIES.into_iter().zip(totals) {
                println!(
                    "    {policy:?} {}/{} {} {:?}",
                    total.jobs, total.moved, total.partial, total.first_move
                );
            }
            totals.fill(Total::default());
        }
    }
    if let Some(trial) = trial {
        trial.report();
    }
}

pub(super) fn study(week: &[Vec<u64>]) {
    let changing: Vec<_> = (0..480)
        .map(|t| match t / 96 {
            0 | 4 => vec![4, 4, 4],
            1 => vec![12, 0, 0],
            2 if t % 2 == 0 => vec![12, 0, 0],
            2 => vec![0, 12, 0],
            _ => vec![0, 0, 12],
        })
        .collect();
    println!("Ranked transfers: changing demand, 12 units");
    replay(&changing, 12, 96, None);
    println!("Ranked transfers: recorded week, 15 units");
    replay(week, 15, week.len(), Some(1440));
    let rotating: Vec<_> = (0..480)
        .map(|t| match t / 120 {
            1 => vec![1, 2, 9],
            2 => [[9, 2, 1], [1, 9, 2], [2, 1, 9]][t % 3].to_vec(),
            _ => vec![9, 2, 1],
        })
        .collect();
    println!("Ranked transfers: rotating demand, 12 units");
    replay(&rotating, 12, rotating.len(), Some(120));

    let mut rows = vec![vec![4, 0]; 32];
    rows.extend([vec![2, 4], vec![2, 0], vec![2, 4], vec![2, 4]]);
    println!("Ranked transfers: unseen burst, 4 units");
    replay(&rows, 4, rows.len(), Some(32));
    rows[32..].fill(vec![4, 0]);
    println!("Ranked transfers: idle second queue, 4 units");
    replay(&rows, 4, rows.len(), Some(32));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_prefix_takes_one_step_toward_the_goal() {
        let mut route = Route::default();
        let mut evidence = Evidence::new(4, 12);
        let start = [7, 4, 1, 0];
        let goal = [0, 2, 5, 5];
        route.rank(&start, &goal, &[], &evidence);
        assert_eq!(route.choose(Whole, 0), 0);
        let past = [vec![6, 0, 1, 5], vec![6, 0, 3, 5]];
        for r in &past {
            evidence.settle(r);
        }
        route.rank(&start, &goal, &past, &evidence);
        for k in 0..=9 {
            let mut units = start;
            route.apply(&mut units, k);
            assert_eq!(units.iter().sum::<u64>(), 12);
            assert_eq!(movement(&start, &units), k as u64);
            assert_eq!(movement(&units, &goal), 9 - k as u64);
            if k == 3 {
                assert_eq!(units, [6, 2, 1, 3]);
            }
        }
    }

    #[test]
    fn new_evidence_can_halt_or_reverse_a_partial_move() {
        let mut evidence = Evidence::new(2, 12);
        let mut route = Route::default();
        let mut units = [12, 0];
        let past = [vec![7, 5], vec![9, 3]];
        evidence.settle(&past[0]);
        route.rank(&units, &[0, 12], &past[..1], &evidence);
        let k = route.choose(Plastic, 1);
        assert_eq!(k, 5);
        assert_eq!(route.choose(Binary, 1), 0);
        route.apply(&mut units, k);
        assert_eq!(units, [7, 5]);
        let jobs = served(&units, &past[1]);
        evidence.settle(&past[1]);
        route.rank(&units, &[0, 12], &past, &evidence);
        assert_eq!(route.choose(Plastic, 2), 0);
        route.rank(&units, &[12, 0], &past, &evidence);
        let back = route.choose(Plastic, 2);
        assert_eq!(back, 2);
        assert_eq!(route.choose(Binary, 2), 0);
        route.apply(&mut units, back);
        assert_eq!(units, [9, 3]);
        assert_eq!(jobs + served(&units, &[9, 3]), 22);
    }

    #[test]
    fn a_gain_of_one_for_three_moves_keeps_the_shorter_prefix() {
        let mut route = Route::default();
        let mut evidence = Evidence::new(2, 7);
        let past = [vec![4, 1]];
        evidence.settle(&past[0]);
        route.rank(&[7, 0], &[0, 7], &past, &evidence);
        assert_eq!(route.choose(Every, 1), 1);
        assert_eq!(route.choose(Plastic, 1), 0);
        assert_eq!(route.choose(Free, 1), 3);
    }
}
