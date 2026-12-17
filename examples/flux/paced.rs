//! The same residual-limited reserve and service plant at every depth.
use super::plans::requests;
use super::throttle::{START, STATIONS, station};
use crate::carried::{Did, Pool, cost};
use crate::{Size, Week};
use std::cmp::Ordering;
pub(crate) const DEPTH: usize = 5;
pub(super) const GRANT: u64 = 256;
pub(super) const HELD: u64 = 20;

pub(crate) struct Arm {
    pub(crate) plant: Pool,
    pub(crate) service: Did,
    // Index 0 is the reserve; higher entries are slew allowances on the entry below.
    pub(crate) setting: [u64; DEPTH - 1],
    unfilled: [u64; DEPTH - 1],
    // Counts of setting increases and decreases, not magnitudes. Index 0 is headcount.
    pub(crate) changes: [[u64; 2]; DEPTH],
    pub(crate) binds: usize,
    pub(crate) different: usize,
    pub(crate) drain: usize,
}

impl Arm {
    pub(crate) fn new(warm: u64) -> Self {
        Self {
            plant: Pool::with_warmup(warm as usize),
            service: Did::default(),
            setting: [STATIONS[START], 1, 1, 1],
            unfilled: [0; DEPTH - 1],
            changes: [[0; 2]; DEPTH],
            binds: 0,
            different: 0,
            drain: 0,
        }
    }

    // Descend so the current parent grant bounds this move. The child's unfilled
    // request is overwritten only AFTER its parent has read the previous tick's.
    pub(crate) fn govern(&mut self, depth: usize, reserve: u64) {
        let n = depth.saturating_sub(1);
        for i in (0..n).rev() {
            let want = if i == 0 {
                reserve
            } else {
                self.unfilled[i - 1].max(1)
            };
            let old = self.setting[i];
            let next = if i + 1 == n {
                want
            } else {
                let allowance = self.setting[i + 1];
                want.clamp(old.saturating_sub(allowance), old + allowance)
            };
            self.unfilled[i] = want.abs_diff(next);
            if i + 2 == n && want != next {
                self.binds += 1;
            }
            changed(&mut self.changes[i + 1], old, next);
            self.setting[i] = next;
        }
    }

    pub(crate) fn serve(&mut self, depth: usize, t: usize, arriving: u64, warm: u64) -> u64 {
        let old = self.plant.held;
        let next = if depth == 0 {
            HELD
        } else {
            station(self.setting[0], old, self.plant.waiting + arriving).min(GRANT)
        };
        self.plant.minute(
            Size::Fixed(next),
            warm,
            t as u64,
            arriving,
            &mut self.service,
        );
        changed(&mut self.changes[0], old, next);
        next
    }

    pub(crate) fn bill(&self, moving: u64, fee: u64) -> i128 {
        let alterations: u64 = self.changes[1..].iter().flatten().sum();
        (cost(self.service, moving.into()) + u128::from(alterations) * u128::from(fee)) as i128
    }
}

fn changed(count: &mut [u64; 2], old: u64, next: u64) {
    match next.cmp(&old) {
        Ordering::Greater => count[0] += 1,
        Ordering::Less => count[1] += 1,
        Ordering::Equal => (),
    }
}

pub(crate) fn targets<'a>(week: &'a Week<'_>, moving: u64) -> impl Iterator<Item = u64> + 'a {
    std::iter::once(STATIONS[START]).chain(requests(week, 1, 1, moving).map(|(_, s)| s))
}
