//! Two hypothetical service plans on the same prepared job records.

use morph::clip::Lengths;
use morph::search::{CapFit, CapSummary};

pub(crate) const LIMIT: u64 = 9;
pub(crate) const POOL: u128 = 5;
const TICKS: usize = LIMIT as usize + 1;
pub(crate) type Jobs = [(char, (u64, u64)); 3];

pub(crate) const EXACT: [Jobs; 2] = [
    [('A', (1, 1)), ('B', (2, 2)), ('C', (9, 9))],
    [('A', (1, 1)), ('B', (3, 3)), ('C', (8, 8))],
];
pub(crate) const BOUNDED: Jobs = [('A', (1, 1)), ('B', (2, 3)), ('C', (8, 9))];
pub(crate) const REORDERED: Jobs = [BOUNDED[2], BOUNDED[0], BOUNDED[1]];
pub(crate) const COINCIDENT: Jobs = [('A', (0, 0)), ('B', (2, 2)), ('C', (2, 2))];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Meter {
    pub total: (u128, u128),
    pub before: Option<(usize, usize)>,
    pub after: (usize, usize),
}

pub(crate) struct Record {
    pub jobs: Jobs,
    pub total: (u128, u128),
    ruler: [Meter; TICKS],
    remaining: CapSummary,
}

impl Record {
    pub fn prepare(jobs: Jobs) -> Self {
        let mut lower = jobs.map(|(_, (lo, _))| lo);
        let mut upper = jobs.map(|(_, (_, hi))| hi);
        // Reflect in the ruler's fixed maximum, without sorting the identities.
        let remaining = CapSummary::prepare(
            &jobs.map(|(_, (lo, hi))| (u128::from(LIMIT - hi), u128::from(LIMIT - lo))),
        )
        .expect("generated duration bands are ordered");
        lower.sort_unstable();
        upper.sort_unstable();
        let mut lo_sums = [0; 3];
        let mut hi_sums = [0; 3];
        let lo = Lengths::prepare(&lower, &mut lo_sums).unwrap();
        let hi = Lengths::prepare(&upper, &mut hi_sums).unwrap();
        // Materialize the ten native reads once for this fixed ruler. A wider
        // or open-ended ruler should retain the indexed rows, not every tick.
        let ruler = core::array::from_fn(|z| {
            let l = lo.read(z as u64);
            let h = hi.read(z as u64);
            Meter {
                total: (l.total(), h.total()),
                before: l.left_slope().zip(h.left_slope()),
                after: (l.right_slope(), h.right_slope()),
            }
        });
        Self {
            jobs,
            total: ruler[TICKS - 1].total,
            ruler,
            remaining,
        }
    }

    pub fn supports_pool(&self) -> bool {
        self.jobs.contains(&('A', (1, 1)))
    }

    /// Cost to get A exactly one unit after adding `added` to its original job.
    /// A gets strictly more iff this cost is less than the pool (and A has
    /// more than one unit of work). Each endpoint uses its own total and clip.
    pub fn pool_cost(&self, added: u64) -> Option<(u128, u128)> {
        if !self.supports_pool() || added > LIMIT {
            return None;
        }
        let (lo, hi) = self.ruler[added as usize].total;
        // Remaining height is added: the original A contributed no excess
        // when added > 0, but the updated A contributes one. At zero it
        // already contributed one and cannot receive any more than that.
        let extra = u128::from(added != 0);
        Some((self.total.0 - lo + extra, self.total.1 - hi + extra))
    }

    pub fn read(&self, z: u64) -> (Meter, CapFit) {
        if z > LIMIT {
            return (
                Meter {
                    total: self.total,
                    before: Some((0, 0)),
                    after: (0, 0),
                },
                CapFit::None,
            );
        }
        let fit = if z >= LIMIT {
            CapFit::None
        } else {
            // Durations are whole: d > z iff LIMIT - d <= LIMIT - z - 1.
            self.remaining.at(u128::from(LIMIT - z - 1))
        };
        (self.ruler[z as usize], fit)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_ruler_tick_agrees_with_independent_job_assignments() {
        for jobs in EXACT.into_iter().chain([BOUNDED, REORDERED, COINCIDENT]) {
            let record = Record::prepare(jobs);
            let [(a, b), (c, d), (e, f)] = jobs.map(|(_, band)| band);
            for z in 0..=LIMIT + 1 {
                let (meter, fit) = record.read(z);
                let mut total = Vec::new();
                let mut served = Vec::new();
                let mut before = Vec::new();
                let mut after = Vec::new();
                let mut certain = 0b111;
                let mut possible = 0;
                for i in a..=b {
                    for j in c..=d {
                        for k in e..=f {
                            let row = [i, j, k];
                            total.push(row.iter().map(|&x| u128::from(x)).sum());
                            served.push(row.iter().map(|&x| u128::from(x.min(z))).sum());
                            before.push(row.iter().filter(|&&x| x >= z).count());
                            let live = row.into_iter().enumerate().fold(0u8, |bits, (slot, x)| {
                                if z < x { bits | 1 << slot } else { bits }
                            });
                            after.push(live.count_ones() as usize);
                            certain &= live;
                            possible |= live;
                        }
                    }
                }
                fn limits<T: Copy + Ord>(values: &[T]) -> (T, T) {
                    (*values.iter().min().unwrap(), *values.iter().max().unwrap())
                }
                assert_eq!(record.total, limits(&total));
                assert_eq!(meter.total, limits(&served));
                assert_eq!(meter.before, (z != 0).then(|| limits(&before)));
                assert_eq!(meter.after, limits(&after));
                match fit {
                    CapFit::None => assert_eq!(possible, 0),
                    CapFit::Possible { slot } => {
                        assert_eq!(possible, 1 << slot);
                        assert_eq!(certain, 0);
                    }
                    CapFit::Guaranteed { slot } => {
                        assert_eq!(possible, 1 << slot);
                        assert_eq!(certain, possible);
                    }
                    CapFit::Multiple { first, second } => {
                        assert_ne!(record.jobs[first].0, record.jobs[second].0);
                        let pair = (1 << first) | (1 << second);
                        assert_eq!(possible & pair, pair);
                    }
                }
            }
        }
    }

    #[test]
    fn shared_pool_matches_direct_longest_first_at_every_tick() {
        // Sixths represent an equal split among one, two or three jobs.
        // Level changes are at whole units of total spend for integer lengths.
        fn share(mut jobs: [u64; 3], a: usize) -> u64 {
            let scale = 6;
            jobs = jobs.map(|length| length * scale);
            let original_a = jobs[a];
            for _ in 0..POOL {
                let longest = jobs.into_iter().max().unwrap();
                let tied = jobs.iter().filter(|&&length| length == longest).count() as u64;
                for length in &mut jobs {
                    if *length == longest {
                        *length -= scale / tied;
                    }
                }
            }
            original_a - jobs[a]
        }

        for jobs in EXACT.into_iter().chain([BOUNDED, REORDERED]) {
            let record = Record::prepare(jobs);
            let a = jobs.iter().position(|&(name, _)| name == 'A').unwrap();
            let [(p, q), (r, s), (u, v)] = jobs.map(|(_, band)| band);
            for added in 0..=LIMIT {
                let mut all = true;
                let mut any = false;
                for i in p..=q {
                    for j in r..=s {
                        for k in u..=v {
                            let mut lengths = [i, j, k];
                            lengths[a] += added;
                            let exceeds = share(lengths, a) > 6;
                            all &= exceeds;
                            any |= exceeds;
                        }
                    }
                }
                let (lo, hi) = record.pool_cost(added).unwrap();
                assert_eq!((hi < POOL, lo < POOL), (all, any), "{jobs:?}, {added}");
            }
        }
        assert_eq!(share([6, 2, 9], 0), 6);
        assert_eq!(share([6, 3, 8], 0), 9);
        assert_eq!(Record::prepare(BOUNDED).pool_cost(5), Some((4, 5)));
        assert_eq!(Record::prepare(COINCIDENT).pool_cost(5), None);
    }
}
