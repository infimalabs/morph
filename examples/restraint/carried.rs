//! One stream's pool carried from minute to minute, and what it did.

use super::plant::Size;
use super::pool;
use super::shop::Crew;

/// What a pool did in some minutes.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) struct Did {
    /// Worker-minutes: the pool's size summed over the minutes.
    pub(super) paid: u128,
    /// Jobs left waiting when each minute ended, summed over the minutes.
    pub(super) waited: u128,
    pub(super) started: u128,
    pub(super) stopped: u128,
    /// The most workers started or stopped in one minute.
    pub(super) jump: u64,
    /// Workers started or stopped in the first of the minutes.
    pub(super) entry: u64,
}

impl Did {
    pub(super) fn moved(self) -> u128 {
        self.started + self.stopped
    }

    /// These minutes and then `later` ones.
    pub(super) fn then(self, later: Did) -> Did {
        Did {
            paid: self.paid + later.paid,
            waited: self.waited + later.waited,
            started: self.started + later.started,
            stopped: self.stopped + later.stopped,
            jump: self.jump.max(later.jump),
            entry: self.entry,
        }
    }
}

/// One stream's pool between two minutes: its workers and the jobs waiting.
#[derive(Debug, PartialEq, Eq, Hash)]
pub(super) struct Pool {
    crew: Crew,
    pub(super) held: u64,
    pub(super) waiting: u64,
}

impl Clone for Pool {
    fn clone(&self) -> Self {
        Self {
            crew: self.crew.clone(),
            held: self.held,
            waiting: self.waiting,
        }
    }

    fn clone_from(&mut self, source: &Self) {
        self.crew.clone_from(&source.crew);
        self.held = source.held;
        self.waiting = source.waiting;
    }
}

impl Default for Pool {
    fn default() -> Self {
        Self::with_warmup(0)
    }
}

impl Pool {
    pub(super) fn with_warmup(ticks: usize) -> Self {
        Self {
            crew: Crew::with_warmup(ticks),
            held: 0,
            waiting: 0,
        }
    }

    /// Start a counterfactual at this backlog with all held workers ready;
    /// no old warming cohort survives. Reuse the cohort storage.
    pub(super) fn reseat(&mut self, held: u64, waiting: u64) {
        self.crew.reseat(held);
        self.held = held;
        self.waiting = waiting;
    }

    /// Workers available to serve in the most recently settled minute, excluding warm-up.
    pub(super) fn ready(&self) -> u64 {
        self.crew.ready
    }

    /// One minute: `jobs` arrive, the pool is sized, a new worker is ready
    /// `warm` minutes later and every ready worker finishes one job. Adds
    /// the minute to `did` and returns the workers started or stopped.
    pub(super) fn minute(
        &mut self,
        size: Size,
        warm: u64,
        now: u64,
        jobs: u64,
        did: &mut Did,
    ) -> u64 {
        self.waiting += jobs;
        let next = pool::sized(size, self.held, u128::from(self.waiting));
        let next = next.expect("a valid rule and a size that fits");
        let ready = self.crew.hold(next, now, now + warm);
        self.waiting -= self.waiting.min(ready);
        did.paid += u128::from(next);
        did.waited += u128::from(self.waiting);
        let change = next.abs_diff(self.held);
        if next >= self.held {
            did.started += u128::from(change);
        } else {
            did.stopped += u128::from(change);
        }
        did.jump = did.jump.max(change);
        self.held = next;
        change
    }
}

/// Worker-minutes paid plus job-minutes waited plus the workers started
/// and stopped at a price each.
pub(super) fn cost(did: Did, moving: u128) -> u128 {
    did.paid + did.waited + moving * did.moved()
}
