//! Limit incremental loss against a baseline on the same exogenous requests.

#[path = "headroom_replay.rs"]
mod replay;
#[cfg(test)]
#[path = "headroom_tests.rs"]
mod tests;

use std::collections::BTreeMap;

const READ: i64 = 1;
const CHANGE: i64 = 1;
const REVIEW: i64 = 1;
const WRONG: i64 = 8;
const LIMIT: i64 = 11;
const SURVEILLANCE: usize = 4;

fn loss(review: bool, needs_review: bool) -> i64 {
    REVIEW * i64::from(review) + WRONG * i64::from(review != needs_review)
}

fn excess(baseline: bool, action: bool) -> [i64; 2] {
    [false, true].map(|truth| {
        READ + CHANGE * i64::from(baseline != action) + loss(action, truth) - loss(baseline, truth)
    })
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct Stamp {
    id: usize,
    epoch: u16,
    incident: usize,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct Trial {
    stamp: Stamp,
    excess: [i64; 2],
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
struct Incident {
    pending: [i64; 2],
    truth: Option<bool>,
}

impl Incident {
    fn upper(self) -> i64 {
        self.truth
            .map_or(self.pending[0].max(self.pending[1]), |truth| {
                self.pending[usize::from(truth)]
            })
    }

    fn apply(&mut self, delta: [i64; 2]) {
        for (sum, x) in self.pending.iter_mut().zip(delta) {
            *sum += x;
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Policy {
    Never,
    Unbounded,
    Bounded,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Choice {
    Baseline,
    NoCapacity,
    NoHeadroom,
    Bought(bool),
}

#[derive(Debug, Default, Eq, PartialEq)]
struct Ledger {
    settled: i64,
    pending_upper: i64,
    latest: Option<i64>,
    pending: BTreeMap<usize, Trial>,
    groups: BTreeMap<usize, Incident>,
}

impl Ledger {
    fn upper(&self) -> i64 {
        self.settled + self.pending_upper
    }

    fn adjust(&mut self, key: usize, delta: [i64; 2], truth: Option<bool>) {
        let group = self.groups.entry(key).or_default();
        let before = group.upper();
        group.apply(delta);
        if truth.is_some() {
            group.truth = truth;
        }
        self.pending_upper += group.upper() - before;
    }

    fn quote(&self, key: usize, baseline: bool) -> i64 {
        let group = self.groups.get(&key).copied().unwrap_or_default();
        let [kept, flipped] = [excess(baseline, baseline), excess(baseline, !baseline)];
        let mut offered = group;
        // A read can propose either action or fail to arrive (then keep).
        offered.apply(std::array::from_fn(|i| kept[i].max(flipped[i])));
        self.upper() + offered.upper() - group.upper()
    }

    fn issue(
        &mut self,
        stamp: Stamp,
        baseline: bool,
        policy: Policy,
        cap: i64,
        permitted: bool,
        read: impl FnOnce() -> Option<bool>,
    ) -> Choice {
        if policy == Policy::Never
            || self.latest.is_some_and(|loss| loss > 0) && !stamp.id.is_multiple_of(SURVEILLANCE)
        {
            return Choice::Baseline;
        }
        if !permitted {
            return Choice::NoCapacity;
        }
        if policy == Policy::Bounded && self.quote(stamp.incident, baseline) > cap {
            return Choice::NoHeadroom;
        }
        let action = read().unwrap_or(baseline);
        let excess = excess(baseline, action);
        self.adjust(stamp.incident, excess, None);
        assert!(
            self.pending
                .insert(stamp.id, Trial { stamp, excess })
                .is_none()
        );
        Choice::Bought(action)
    }

    fn settle(&mut self, stamp: Stamp, truth: bool) -> bool {
        let Some(trial) = self.pending.get(&stamp.id).copied() else {
            return false;
        };
        if trial.stamp != stamp
            || self.groups[&stamp.incident]
                .truth
                .is_some_and(|held| held != truth)
        {
            return false;
        }
        self.pending.remove(&stamp.id);
        self.adjust(stamp.incident, trial.excess.map(|x| -x), Some(truth));
        let realized = trial.excess[usize::from(truth)];
        self.settled += realized;
        self.latest = Some(realized);
        true
    }
}

pub(super) fn demo() {
    replay::demo();
}
