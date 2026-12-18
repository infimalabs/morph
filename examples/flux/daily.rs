//! Band history shared by the knob and clock trials.
use super::throttle::{STATIONS, band};
use crate::{Did, Follow, HORIZON, Pool};

// Fixed physical control. Only the clock experiments enable an inner spare chooser.
pub(crate) const BASE: Follow = Follow {
    slack: STATIONS[2],
    ..Follow::at(HORIZON)
};

// Entry t includes only minutes strictly before t. The five unbroken station
// trajectories are shared across clock policies; price only changes their bills.
type Totals = [(u128, u128, u128); STATIONS.len()]; // paid, waited, moves

pub(super) struct StationBook {
    pools: [Pool; STATIONS.len()],
    prefix: Vec<Totals>,
}

impl StationBook {
    pub(super) fn new(minutes: usize) -> Self {
        let mut prefix = Vec::with_capacity(minutes + 1);
        prefix.push([(0, 0, 0); STATIONS.len()]);
        Self {
            pools: STATIONS.map(|_| Pool::default()),
            prefix,
        }
    }

    pub(super) fn record(&mut self, warm: u64, jobs: u64) {
        let t = self.prefix.len() - 1;
        let mut sums = self.prefix[t];
        for (i, &spare) in STATIONS.iter().enumerate() {
            let mut did = Did::default();
            self.pools[i].minute(band(spare), warm, t as u64, jobs, &mut did);
            sums[i].0 += did.paid;
            sums[i].1 += did.waited;
            sums[i].2 += did.moved();
        }
        self.prefix.push(sums);
    }

    pub(super) fn pick(&self, memory: usize, wait: u128, moving: u64) -> u64 {
        winner(&self.prefix, self.prefix.len() - 1, memory, wait, moving)
    }
}

pub(crate) fn history(jobs: &[u64], warm: u64) -> Vec<Totals> {
    let mut book = StationBook::new(jobs.len());
    for &jobs in jobs {
        book.record(warm, jobs);
    }
    book.prefix
}

pub(crate) struct Case<'a> {
    pub(crate) jobs: &'a [u64],
    pub(crate) warm: u64,
    pub(crate) price: u64,
    pub(crate) wait_price: u64,
    pub(crate) prefix: &'a [Totals],
}

impl Case<'_> {
    pub(crate) fn winner(&self, t: usize, memory: usize) -> u64 {
        winner(
            self.prefix,
            t,
            memory,
            u128::from(self.wait_price),
            self.price,
        )
    }
}

fn winner(prefix: &[Totals], t: usize, memory: usize, wait: u128, moving: u64) -> u64 {
    let from = t.saturating_sub(memory);
    let best = (0..STATIONS.len())
        .min_by_key(|&j| {
            let (a, w, m) = prefix[t][j];
            let (b, v, n) = prefix[from][j];
            (a - b) + wait * (w - v) + u128::from(moving) * (m - n)
        })
        .unwrap();
    STATIONS[best]
}
