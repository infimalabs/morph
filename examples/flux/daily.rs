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

pub(crate) fn history(jobs: &[u64], warm: u64) -> Vec<Totals> {
    let mut pools = STATIONS.map(|_| Pool::default());
    let mut sums = [(0, 0, 0); STATIONS.len()];
    let mut prefix = Vec::with_capacity(jobs.len() + 1);
    prefix.push(sums);
    for (t, &jobs) in jobs.iter().enumerate() {
        for (i, &spare) in STATIONS.iter().enumerate() {
            let mut did = Did::default();
            pools[i].minute(band(spare), warm, t as u64, jobs, &mut did);
            sums[i].0 += did.paid;
            sums[i].1 += did.waited;
            sums[i].2 += did.moved();
        }
        prefix.push(sums);
    }
    prefix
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
        let from = t.saturating_sub(memory);
        let best = (0..STATIONS.len())
            .min_by_key(|&j| {
                let (a, w, m) = self.prefix[t][j];
                let (b, v, n) = self.prefix[from][j];
                (a - b) + u128::from(self.wait_price) * (w - v) + u128::from(self.price) * (m - n)
            })
            .unwrap();
        STATIONS[best]
    }
}
