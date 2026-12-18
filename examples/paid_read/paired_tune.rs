//! Retune an inspection order from separately purchased, settled pairs.
use super::*;
use crate::joint::margins::Margins;
use std::collections::{BTreeMap, BTreeSet};

const HISTORY: usize = 4;
const STRIDE: usize = 8;
const REVIEW_FEE: u128 = 1;
const SWITCH_FEE: u128 = 1;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Rule {
    Hold,
    Single,
    Trained,
    Patrol,
    Causal,
    Marginals,
    Independent,
}

const RULES: [Rule; 7] = [
    Rule::Hold,
    Rule::Single,
    Rule::Trained,
    Rule::Patrol,
    Rule::Causal,
    Rule::Marginals,
    Rule::Independent,
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Audit {
    id: usize,
    epoch: Tick,
    timely: [bool; 2],
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct Tuner {
    meter: Meter,
    epoch: Tick,
    owed: BTreeSet<usize>,
    labels: BTreeMap<usize, [bool; 2]>,
    reviews: u128,
    switches: u128,
    active: bool,
}

fn profitable(total: i64, first: i64, both: i64, fees: [i64; 2]) -> bool {
    both * (MISTAKE as i64 / 2) > total * fees[0] + first * fees[1]
}

fn patrol(row: usize) -> bool {
    let at = row - 1;
    let offset = at / STRIDE % (STRIDE / 2) * 2;
    (offset..offset + 2).contains(&(at % STRIDE))
}

impl Tuner {
    fn new(cap: u64, epoch: Tick, trained: bool) -> Self {
        Self {
            meter: Meter::new(cap),
            epoch,
            owed: BTreeSet::new(),
            labels: BTreeMap::new(),
            reviews: 0,
            switches: 0,
            active: trained,
        }
    }

    fn consider(&self, fees: [i64; 2]) -> bool {
        let mut first = 0;
        let mut both = 0;
        for &[a, b] in self.labels.values() {
            first += i64::from(a);
            both += i64::from(a && b);
        }
        profitable(self.labels.len() as i64, first, both, fees)
    }

    fn settle(&mut self, audit: Audit) -> bool {
        if audit.epoch != self.epoch || !self.owed.remove(&audit.id) {
            return false;
        }
        self.labels.insert(audit.id, audit.timely);
        if self.labels.len() > HISTORY {
            self.labels.pop_first();
        }
        self.reviews += REVIEW_FEE;
        true
    }

    fn choose(&mut self, rule: Rule, count: usize, fees: [i64; 2]) -> Plan {
        if count != 2 {
            return Plan::Skip;
        }
        let survey = patrol(self.meter.requests + 1);
        let yes = |buy| if buy { Plan::Ask } else { Plan::Skip };
        match rule {
            Rule::Hold => Plan::Skip,
            Rule::Single => Plan::Age,
            Rule::Trained => yes(self.active),
            Rule::Patrol => {
                if survey {
                    Plan::Pair
                } else {
                    yes(self.active)
                }
            }
            Rule::Marginals | Rule::Independent | Rule::Causal => {
                let [low, high] = Margins {
                    total: 4,
                    first: 2,
                    second: 2,
                }
                .bounds(fees);
                let wants = match rule {
                    Rule::Independent => profitable(4, 2, 1, fees),
                    Rule::Causal if low <= 0 && high > 0 => {
                        if survey {
                            return Plan::Pair;
                        }
                        if self.labels.len() < HISTORY {
                            self.active
                        } else {
                            self.consider(fees)
                        }
                    }
                    _ => low > 0,
                };
                if wants != self.active {
                    self.switches += SWITCH_FEE;
                    self.active = wants;
                }
                yes(wants)
            }
        }
    }

    fn close(&mut self) -> (Order, Option<Audit>) {
        let order = self.meter.close();
        let audit = (order.plan == Plan::Pair).then(|| {
            let timely = order.slots.map(|slot| {
                matches!(
                    slot.unwrap().result,
                    ResultAtCut::Fresh(Mark::Slot(Some(_)))
                )
            });
            self.owed.insert(order.id);
            Audit {
                id: order.id,
                epoch: self.epoch,
                timely,
            }
        });
        (order, audit)
    }
}

#[path = "paired_tune_replay.rs"]
mod replay;
pub(super) use replay::cli;
#[cfg(test)]
#[path = "paired_tune_tests.rs"]
mod tests;
