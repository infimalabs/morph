//! One generated catalogue. Bits name stable subjects, not ranks. Left and
//! Right are mutually exclusive edits to one registry, never sweep subjects.
use morph_control::{Offer, Room, Window, plan::Table};

pub type Set = u8;
pub const A: Set = 1;
pub const B: Set = 2;
pub const C: Set = 4;
pub const ARM: Set = 8;
pub const LEFT: Set = 16;
pub const RIGHT: Set = 32;
pub const DEBT: Set = A | B | C | ARM;
pub const LAYOUT: Set = LEFT | RIGHT;
const WARM: Set = A | B | LAYOUT;
const COMPONENTS: [Set; 3] = [WARM, C, ARM];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Snapshot {
    pub debt: Set,
    // One review per item, four available once existing commitments drain.
    pub committed: usize,
    // Predicted stale appends avoided by either layout, not arm duration.
    pub avoided: Option<[u64; 2]>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Schedule {
    /// Exactly the mandatory children, including those not reviewed now.
    pub children: Vec<Set>,
    pub now: Set,
}

impl Schedule {
    pub fn check(&self, state: Snapshot) {
        let mut subjects = 0;
        for &group in &self.children {
            assert_ne!(group, 0);
            assert_eq!(group & subjects, 0);
            assert!([0, group].contains(&(group & self.now)));
            subjects |= group;
        }
        assert_eq!(subjects, state.debt);
        assert_eq!(self.now & !LAYOUT & !subjects, 0);
        assert_ne!(self.now & LAYOUT, LAYOUT);
        assert!(self.now.count_ones() as usize + state.committed <= 4);
    }
}

pub fn files(debt: Set) -> Vec<Set> {
    [A | C, B, ARM]
        .into_iter()
        .map(|g| g & debt)
        .filter(|g| *g != 0)
        .collect()
}

// Same reached build and same review wave permit a shared repair. A child
// is never split between now and later, nor does a layout gain a cover.
fn grouped(debt: Set, now: Set) -> Schedule {
    let mut children = vec![];
    for domain in COMPONENTS {
        for wave in [now, !now] {
            let group = domain & debt & wave;
            if group != 0 {
                children.push(group);
            }
        }
    }
    Schedule { children, now }
}

#[derive(Default, Debug)]
pub struct Bill {
    pub visits: u64,
    pub builds: u64,
    pub rereads: u64,
    pub review: u64,
    pub regroup: u64,
    pub transition: u64,
    pub postponed: u64,
    pub measurement: u64,
    pub retries: u64,
}

impl Bill {
    pub fn cost(&self) -> u64 {
        self.visits
            + self.builds
            + self.rereads
            + self.review
            + self.regroup
            + self.transition
            + self.postponed
            + self.measurement
            + self.retries
    }
}

/// Price one schedule through clearance. The queued useful edit has already
/// opened one region and will pay its reached build, but only this wave.
pub fn bill(schedule: &Schedule, original: &[Set]) -> Bill {
    let mut bill = Bill::default();
    let now = schedule.now;
    let mut later = 0;
    for &group in &schedule.children {
        bill.review += 2;
        if !original.contains(&group) {
            bill.regroup += u64::from(group.count_ones());
        }
        later |= group & !now;
    }
    if now & LAYOUT != 0 {
        bill.transition = 4;
    }
    bill.review += 2 * u64::from((now | later).count_ones());
    bill.postponed = 2 * u64::from(later.count_ones());
    for cold in [now & !WARM, later] {
        bill.rereads += u64::from(cold.count_ones());
        for domain in COMPONENTS {
            if cold & domain != 0 {
                bill.visits += 2;
                bill.builds += 4;
            }
        }
    }
    bill
}

fn menu(state: Snapshot, domain: Set, original: &[Set]) -> Vec<Option<Offer>> {
    let allowed = (state.debt | LAYOUT) & domain;
    (0..=allowed)
        .map(|now| {
            if now & !allowed != 0 || now & LAYOUT == LAYOUT {
                return None;
            }
            let saved = match now & LAYOUT {
                LEFT => state.avoided?[0],
                RIGHT => state.avoided?[1],
                _ => 0,
            };
            let plan = grouped(state.debt & domain, now);
            Some(Offer {
                starts: now.count_ones() as usize,
                demand: 0,
                saving: 6 * saved,
                transition: bill(&plan, original).cost(),
            })
        })
        .collect()
}

pub fn propose(state: Snapshot) -> Schedule {
    let original = files(state.debt);
    // Collapse shared-build and hunk alternatives BEFORE independent pruning.
    // The groups are disjoint; no path, timing or proof identity is a permit.
    let tables: [_; 3] = std::array::from_fn(|i| {
        let domain = COMPONENTS[i];
        Table::<3, 6>::leaf(i, u64::from(domain), &menu(state, domain, &original)).unwrap()
    });
    let table = tables[0]
        .join(&tables[1])
        .unwrap()
        .join(&tables[2])
        .unwrap();
    let pick = table
        .select(Window {
            ceiling: 4,
            active: state.committed,
            progress: false,
            room: Room::Fresh(0),
        })
        .unwrap();
    let now = pick
        .plan
        .selected
        .into_iter()
        .flatten()
        .fold(0, |mask, id| mask | id as Set);
    let schedule = grouped(state.debt, now);
    schedule.check(state);
    assert_eq!(
        pick.plan.offer.transition,
        bill(&schedule, &original).cost()
    );
    schedule
}
