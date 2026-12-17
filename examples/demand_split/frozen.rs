//! Learn one allocation, not a shortlist of methods that may keep reallocating.

use super::{HORIZONS, Policy, movement, served};

// Each queue's marginal hit counts are nonincreasing. Picking the largest
// available head therefore takes the largest `budget` hits across all queues,
// without skipping a unit. Their sum is total service on the training rows.
struct Hits(Vec<Vec<usize>>);

impl Hits {
    fn trained(rows: &[Vec<u64>], budget: usize) -> Self {
        let mut hits = Self(vec![vec![0; budget]; rows[0].len()]);
        for row in rows {
            hits.update(row, true);
        }
        hits
    }

    fn update(&mut self, row: &[u64], add: bool) {
        for (slots, &count) in self.0.iter_mut().zip(row) {
            let n = count.min(slots.len() as u64) as usize;
            for value in &mut slots[..n] {
                if add {
                    *value += 1;
                } else {
                    *value -= 1;
                }
            }
        }
    }

    fn issue(&self, units: &mut [u64]) {
        units.fill(0);
        self.distribute(units, self.0[0].len());
    }

    fn reserved(&self) -> Option<Vec<u64>> {
        let queues = self.0.len();
        let remaining = self.0[0].len().checked_sub(queues)?;
        let mut units = vec![1; queues];
        self.distribute(&mut units, remaining);
        Some(units)
    }

    fn distribute(&self, units: &mut [u64], remaining: usize) {
        for _ in 0..remaining {
            let q = (0..units.len())
                .min_by_key(|&q| std::cmp::Reverse(self.0[q][units[q] as usize]))
                .unwrap();
            units[q] += 1;
        }
    }
}

#[derive(Clone, Default)]
struct Queue {
    jobs: u128,
    run: usize,
    longest: usize,
}

#[derive(Default)]
struct Score {
    jobs: u128,
    moves: u128,
    same: usize,
    tied_service: usize,
    queues: Vec<Queue>,
}

impl Score {
    fn record(&mut self, units: &[u64], moves: u64, row: &[u64], frozen: &[u64]) {
        let jobs = served(units, row);
        self.jobs += u128::from(jobs);
        self.moves += u128::from(moves);
        for ((q, &capacity), &demand) in self.queues.iter_mut().zip(units).zip(row) {
            q.jobs += u128::from(capacity.min(demand));
            if capacity == 0 && demand > 0 {
                q.run += 1;
                q.longest = q.longest.max(q.run);
            } else {
                q.run = 0;
            }
        }
        if units == frozen {
            self.same += 1;
        } else if jobs == served(frozen, row) {
            self.tied_service += 1;
        }
    }
}

pub(super) struct Trial {
    cut: usize,
    fixed: Vec<u64>,
    hindsight: Vec<u64>,
    requested: Vec<u128>,
    reserve: Option<(Vec<u64>, Score)>,
    scores: [Score; 6],
}

impl Trial {
    pub(super) fn new(rows: &[Vec<u64>], cut: usize, budget: usize) -> Self {
        let (train, later) = rows.split_at(cut);
        let horizon = HORIZONS[0];
        let mut full = Hits::trained(&train[..cut - 1], budget);
        let mut window = Hits::trained(&train[cut - 1 - horizon..cut - 1], budget);
        let empty = || vec![0; train[0].len()];
        let mut previous = [empty(), empty()];
        // Start with each continuing policy's last *issued* split, not the
        // one it learns after receiving the last training row.
        full.issue(&mut previous[0]);
        window.issue(&mut previous[1]);
        let mut fixed = empty();
        full.update(&train[cut - 1], true);
        full.issue(&mut fixed);
        let score = || Score {
            queues: vec![Queue::default(); fixed.len()],
            ..Score::default()
        };
        let mut reserve = full.reserved().map(|units| (units, score()));
        let mut requested = vec![0u128; fixed.len()];
        let mut hindsight = empty();
        Hits::trained(later, budget).issue(&mut hindsight);
        let mut scores = std::array::from_fn(|_| score());
        let mut units = empty();
        for (i, row) in later.iter().enumerate() {
            for (total, &demand) in requested.iter_mut().zip(row) {
                *total += u128::from(demand);
            }
            let record_fixed = |s: &mut Score, split: &[u64]| {
                let moved = if i == 0 {
                    movement(&previous[0], split)
                } else {
                    0
                };
                s.record(split, moved, row, &fixed);
            };
            record_fixed(&mut scores[0], &fixed);
            record_fixed(&mut scores[1], &hindsight);
            if let Some((split, s)) = &mut reserve {
                record_fixed(s, split);
            }
            window.update(&rows[cut + i - 1 - horizon], false);
            window.update(&rows[cut + i - 1], true);
            for (j, hits) in [&full, &window].into_iter().enumerate() {
                hits.issue(&mut units);
                let moved = movement(&previous[j], &units);
                scores[j + 2].record(&units, moved, row, &fixed);
                std::mem::swap(&mut previous[j], &mut units);
            }
            full.update(row, true);
        }
        Self {
            cut,
            fixed,
            hindsight,
            requested,
            reserve,
            scores,
        }
    }

    pub(super) fn ranked(
        &mut self,
        tick: usize,
        policy: Policy,
        units: &[u64],
        moved: usize,
        row: &[u64],
    ) {
        if tick >= self.cut {
            let slot = match policy {
                Policy::Plastic => 4,
                Policy::Recent => 5,
                _ => return,
            };
            self.scores[slot].record(units, moved as u64, row, &self.fixed);
        }
    }

    pub(super) fn report(&self) {
        println!(
            "  frozen at {}: {:?}; hindsight {:?}; jobs/moves, jobs behind hindsight, same split, different split with equal jobs",
            self.cut, self.fixed, self.hindsight
        );
        let labels = [
            "Frozen",
            "Hindsight",
            "Cumulative",
            "Rolling",
            "Plastic",
            "Recent",
        ];
        if let Some((split, _)) = &self.reserve {
            println!("  one unit reserved per queue: {split:?}");
        } else {
            println!("  one unit per queue exceeds the budget");
        }
        println!(
            "  requests {:?}; per queue: jobs/longest run requesting with no service",
            self.requested
        );
        let reserved = self.reserve.iter().map(|(_, s)| ("Reserved", s));
        for (label, s) in labels.into_iter().zip(&self.scores).chain(reserved) {
            assert_eq!(s.jobs, s.queues.iter().map(|q| q.jobs).sum::<u128>());
            let gap = self.scores[1].jobs as i128 - s.jobs as i128;
            print!(
                "    {label} {}/{} {gap} {} {}",
                s.jobs, s.moves, s.same, s.tied_service
            );
            for q in &s.queues {
                print!("  {}/{}", q.jobs, q.longest);
            }
            println!();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reserve_starts_above_the_first_hit_and_cannot_exceed_the_budget() {
        let rows = [vec![2, 4, 0], vec![1, 3, 0]];
        assert!(Hits::trained(&rows, 2).reserved().is_none());
        assert_eq!(Hits::trained(&rows, 3).reserved().unwrap(), [1, 1, 1]);
        assert_eq!(Hits::trained(&rows, 5).reserved().unwrap(), [1, 3, 1]);
    }

    #[test]
    fn silence_ends_a_run_and_a_reserve_can_help_or_displace_work() {
        let mut rows = vec![vec![4, 0]; 32];
        rows.extend([vec![2, 4], vec![2, 0], vec![2, 4], vec![2, 4]]);
        let trial = Trial::new(&rows, 32, 4);
        let (units, s) = trial.reserve.unwrap();
        assert_eq!(units, [3, 1]);
        assert_eq!(trial.requested, [8, 12]);
        assert_eq!(
            (trial.scores[0].jobs, trial.scores[0].queues[1].longest),
            (8, 2)
        );
        assert_eq!(
            (s.jobs, s.moves, s.queues[1].jobs, s.queues[1].longest),
            (11, 1, 3, 0)
        );
        rows[32..].fill(vec![4, 0]);
        let trial = Trial::new(&rows, 32, 4);
        let (_, s) = trial.reserve.unwrap();
        assert_eq!((trial.scores[0].jobs, s.jobs, s.moves), (16, 12, 1));
        assert_eq!(trial.scores[0].queues[1].longest, 0);
    }

    #[test]
    fn stack_order_attains_the_best_fixed_service_on_the_prefix_only() {
        let prefix: Vec<_> = [[2, 2, 2], [2, 1, 1], [1, 2, 0]]
            .repeat(6)
            .into_iter()
            .map(Vec::from)
            .collect();
        let mut train = prefix.clone();
        train.push(vec![0, 0, 7]);
        let first = Trial::new(&train, prefix.len(), 4);
        assert_eq!(first.fixed, [2, 2, 0]);
        train[prefix.len()] = vec![7, 0, 0];
        let second = Trial::new(&train, prefix.len(), 4);
        assert_eq!(first.fixed, second.fixed);
        assert_ne!(first.hindsight, second.hindsight);
        let service = |units: &[u64]| prefix.iter().map(|r| served(units, r)).sum::<u64>();
        let best = (0..=4)
            .flat_map(|a| (0..=4 - a).map(move |b| [a, b, 4 - a - b]))
            .map(|units| service(&units))
            .max()
            .unwrap();
        assert_eq!(service(&first.fixed), best);
    }

    #[test]
    fn the_last_training_receipt_can_charge_a_move_on_the_first_scored_tick() {
        let mut rows = vec![vec![1, 1]; 17];
        rows.extend([vec![0, 1], vec![1, 1]]);
        let trial = Trial::new(&rows, 18, 1);
        let [fixed, hindsight, full, rolling, ..] = trial.scores;
        assert_eq!((fixed.moves, full.moves, rolling.moves), (1, 1, 1));
        assert_eq!(
            (hindsight.moves, hindsight.same, hindsight.tied_service),
            (0, 0, 1)
        );
    }
}
