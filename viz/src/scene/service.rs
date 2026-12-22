//! A fixed integer ruler for three jobs that receive equal service in parallel.

use morph::clip::Lengths;
use morph::search::{CapFit, CapSummary};

pub(crate) const LIMIT: u64 = 9;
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
}
