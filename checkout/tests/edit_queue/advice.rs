use morph::search::{Cursor, Order, Probe, Scope, Step};

use super::model::{COUNT, Hold, Host, Patch, Stamp};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Policy {
    Fifo,
    FirstFit,
    TrimFirst,
    Reserve,
}

pub const POLICIES: [Policy; 4] = [
    Policy::Fifo,
    Policy::FirstFit,
    Policy::TrimFirst,
    Policy::Reserve,
];

#[derive(Clone, Copy)]
pub enum Search {
    Direct,
    Morph,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct Key {
    authority: Stamp,
    observation: u64,
    trim: bool,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct Scan {
    key: Key,
    ordered: Vec<usize>,
    misses: Vec<(usize, Hold)>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Queue {
    waiting: Vec<usize>,
    pub ready: Vec<usize>,
    scan: Option<Scan>,
    pub deadline: Option<u32>,
}

#[derive(Debug, Eq, PartialEq)]
pub enum Decision {
    Try(usize),
    InspectMore,
    Park,
    WaitForPreparation,
    WaitForNewDeadline,
    Complete,
}

#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct Bill {
    pub ticks: u32,
    pub prepared: u32,
    pub probes: u32,
    pub signs: u32,
    pub switches: u32,
    pub checks: u32,
    pub failed: u32,
    pub waits: u32,
    pub exposure: i32,
    pub denied_preparation: u32,
}

impl Bill {
    pub fn plus_assign(&mut self, other: &Self) {
        self.ticks += other.ticks;
        self.prepared += other.prepared;
        self.probes += other.probes;
        self.signs += other.signs;
        self.switches += other.switches;
        self.checks += other.checks;
        self.failed += other.failed;
        self.waits += other.waits;
        self.exposure += other.exposure;
        self.denied_preparation += other.denied_preparation;
    }
}

impl Queue {
    pub fn new(order: &[usize]) -> Self {
        Self {
            waiting: order.to_vec(),
            ready: Vec::new(),
            scan: None,
            deadline: None,
        }
    }

    pub fn complete(&self) -> bool {
        self.waiting.is_empty() && self.ready.is_empty()
    }

    pub fn withdraw(&mut self, id: usize) {
        self.waiting.retain(|&slot| slot != id);
        self.ready.retain(|&slot| slot != id);
        self.scan = None;
    }

    pub fn finish(&mut self, id: usize, accepted: bool) {
        self.ready.retain(|&slot| slot != id);
        if !accepted {
            self.ready.push(id);
        }
        self.scan = None;
    }

    fn positive_work(&self, patches: &[Patch; COUNT]) -> i32 {
        self.ready
            .iter()
            .map(|&id| patches[id].delta.0.max(0))
            .sum()
    }

    pub fn prepare(
        &mut self,
        patches: &[Patch; COUNT],
        lines: i32,
        target: i32,
        reserve: bool,
        bill: &mut Bill,
    ) {
        let mut outstanding = self.positive_work(patches);
        let mut kept = 0;
        for i in 0..self.waiting.len() {
            let id = self.waiting[i];
            let delta = patches[id].delta.0.max(0);
            bill.probes += u32::from(reserve);
            if reserve && delta > 0 && lines + outstanding + delta > target {
                bill.denied_preparation += 1;
                self.waiting[kept] = id;
                kept += 1;
                continue;
            }
            self.ready.push(id);
            outstanding += delta;
            bill.prepared += 1;
            self.scan = None;
        }
        self.waiting.truncate(kept);
        bill.exposure += (lines + outstanding - target).max(0);
    }

    pub fn holds(&self) -> &[(usize, Hold)] {
        self.scan.as_ref().map_or(&[], |scan| &scan.misses)
    }

    // A NoMatch means *not admissible now*, not an impossible suffix. The scan
    // records why and may reuse a rejection only under this exact host snapshot.
    pub fn decide(&mut self, offer: Offer<'_>, budget: usize, bill: &mut Bill) -> Decision {
        if self.complete() {
            return Decision::Complete;
        }
        if self.deadline.is_some_and(|end| offer.tick >= end) {
            return Decision::WaitForNewDeadline;
        }
        let Some(&head) = self.ready.first() else {
            return Decision::WaitForPreparation;
        };
        if matches!(offer.policy, Policy::Fifo | Policy::Reserve) {
            return Decision::Try(head);
        }
        let key = Key {
            authority: offer.host.stamp,
            observation: offer.observation,
            trim: offer.policy == Policy::TrimFirst && offer.trim,
        };
        if !self.scan.as_ref().is_some_and(|scan| scan.key == key) {
            let mut ordered = self.ready.clone();
            if key.trim {
                // Stable partition without rereading signs inside a comparator.
                let grows = ordered.iter().fold(0, |bits, &id| {
                    bill.signs += 1;
                    bits | (u8::from(offer.patches[id].delta.0 > 0) << id)
                });
                ordered.sort_by_key(|&id| grows & (1 << id) != 0);
            }
            self.scan = Some(Scan {
                key,
                ordered,
                misses: Vec::new(),
            });
        }
        let scan = self.scan.as_mut().unwrap();
        scan.select(offer, budget, bill)
    }
}

#[derive(Clone, Copy)]
pub struct Offer<'a> {
    pub host: &'a Host,
    pub patches: &'a [Patch; COUNT],
    pub tick: u32,
    pub observation: u64,
    pub trim: bool,
    pub policy: Policy,
    pub search: Search,
}

impl Scan {
    fn select(&mut self, offer: Offer<'_>, budget: usize, bill: &mut Bill) -> Decision {
        let next = self.misses.len();
        let mut probe = |slot| {
            let id = self.ordered[slot];
            bill.probes += 1;
            match offer.host.forecast(id, &offer.patches[id]) {
                Ok(()) => Probe::Match(id),
                Err(why) => {
                    self.misses.push((id, why));
                    Probe::NoMatch
                }
            }
        };
        match offer.search {
            Search::Direct => {
                let end = next + budget.min(self.ordered.len() - next);
                for slot in next..end {
                    if let Probe::Match(id) = probe(slot) {
                        return Decision::Try(id);
                    }
                }
                if end == self.ordered.len() {
                    Decision::Park
                } else {
                    Decision::InspectMore
                }
            }
            Search::Morph => {
                // Exact Key matching above binds both row identities and all
                // evidence. Tokens here are local to this already verified scan.
                let scope = Scope {
                    view: 0,
                    rule: 0,
                    len: self.ordered.len(),
                };
                let cursor = Cursor::<0>::restore(scope, Order::First, next, &[]).unwrap();
                match cursor.inspect(scope, budget, probe) {
                    Step::Found(found) => Decision::Try(found.evidence),
                    Step::Absent(_) => Decision::Park,
                    Step::Paused(_, _) => Decision::InspectMore,
                    Step::Stale(_) => unreachable!("local scope"),
                }
            }
        }
    }
}
