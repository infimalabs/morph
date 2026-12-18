//! Search only the commands this small host would actually permit.
use super::{MIN, read_back, relays};
use std::collections::BTreeMap;

const TOP: u32 = 4;
const OPEN_DIAL: u32 = 2;
const NEXT_DIAL: u32 = 3;
const BASE: u64 = MIN as u64;
const ACTIVE: u64 = BASE + 5;
const PROBE_WAIT: u32 = 1;
const DEADLINE: u32 = 3 * PROBE_WAIT;
const TIGHT_BILL: u64 = 7;

#[derive(Clone, Copy)]
struct Request {
    dial: u32,
    active: u64,
    next_dial: u32,
    target: u64,
    floor: u32,
    service: u64,
    deadline: u32,
    refusal: u64,
}

impl Default for Request {
    fn default() -> Self {
        Self {
            dial: OPEN_DIAL,
            active: ACTIVE,
            next_dial: NEXT_DIAL,
            target: BASE + 7,
            floor: 1,
            service: BASE + 3,
            deadline: DEADLINE,
            refusal: 11,
        }
    }
}

#[derive(Clone, Copy)]
struct Pair {
    opening: u16,
    current: u16,
}

#[derive(Debug)]
enum Plan {
    Decide(bool),
    Probe {
        dial: u32,
        replies: BTreeMap<u64, Plan>,
    },
}

#[derive(Debug)]
struct Quote {
    worst: u64,
    plan: Plan,
}

fn bank(request: Request) -> Vec<Pair> {
    // Without the shortest row, all subsets of lengths 2..=TOP are
    // valid checkpoints; reconstruct its state using the observed dial.
    (0..1 << (TOP - 1))
        .filter_map(|opening| {
            (relays(opening, request.dial) == (opening, request.active)).then_some(Pair {
                opening,
                current: opening,
            })
        })
        .collect()
}

fn safe(request: Request, opening: u16) -> bool {
    relays(opening, request.next_dial).1 >= request.target.max(request.service)
}

#[derive(Debug, Default)]
struct Bill {
    probes: u64,
    wait: u64,
    lost: u64,
    refusal: u64,
}

impl Bill {
    fn record(&mut self, nominal: u64, actual: u64) {
        self.probes += 1;
        self.wait += u64::from(PROBE_WAIT);
        self.lost += nominal.saturating_sub(actual) * u64::from(PROBE_WAIT);
    }

    fn total(&self) -> u64 {
        self.probes + self.wait + self.lost + self.refusal
    }
}

fn quote(request: Request, pairs: &[Pair], dial: u32, remaining: u32) -> Option<Quote> {
    let agreed = safe(request, pairs.first()?.opening);
    if dial == request.dial
        && pairs
            .iter()
            .all(|p| p.opening == p.current && safe(request, p.opening) == agreed)
    {
        return Some(Quote {
            worst: 0,
            plan: Plan::Decide(agreed),
        });
    }
    let remaining = remaining.checked_sub(PROBE_WAIT)?;
    (request.floor..=TOP)
        .filter(|&next| next != dial)
        .filter_map(|next| probe(request, pairs, next, remaining))
        .min_by_key(|proposal| proposal.worst)
}

fn probe(request: Request, pairs: &[Pair], dial: u32, remaining: u32) -> Option<Quote> {
    let mut groups = BTreeMap::<_, Vec<_>>::new();
    for p in pairs {
        let (current, active) = relays(p.current, dial);
        if active < request.service {
            return None;
        }
        groups
            .entry(active)
            .or_default()
            .push(Pair { current, ..*p });
    }
    let mut replies = BTreeMap::new();
    let mut worst = 0;
    for (active, group) in groups {
        let mut bill = Bill::default();
        bill.record(request.active, active);
        let suffix = quote(request, &group, dial, remaining)?;
        worst = worst.max(bill.total() + suffix.worst);
        replies.insert(active, suffix.plan);
    }
    Some(Quote {
        worst,
        plan: Plan::Probe { dial, replies },
    })
}

fn choose(request: Request, pairs: &[Pair]) -> Option<Quote> {
    if !(request.floor..=TOP).contains(&request.dial)
        || !(request.floor..=TOP).contains(&request.next_dial)
        || request.active < request.service
    {
        return None;
    }
    quote(request, pairs, request.dial, request.deadline)
        .filter(|q| matches!(q.plan, Plan::Decide(_)) || q.worst < request.refusal)
}

struct Replay {
    commands: Vec<(u32, u64)>,
    restored: u16,
    result: Option<bool>,
    final_slots: u64,
    final_bank: u16,
    bill: Bill,
}

fn replay(request: Request, opening: u16, chosen: Option<&Quote>) -> Replay {
    let mut commands = Vec::new();
    let (mut live, mut dial) = (opening, request.dial);
    let mut bill = Bill::default();
    let (result, final_bank, final_slots) = if let Some(chosen) = chosen {
        let mut plan = &chosen.plan;
        while let Plan::Probe {
            dial: next,
            replies,
        } = plan
        {
            dial = *next;
            let (next_bank, slots) = relays(live, dial);
            assert!(dial >= request.floor && slots >= request.service);
            live = next_bank;
            commands.push((dial, slots));
            bill.record(request.active, slots);
            plan = &replies[&slots];
        }
        assert_eq!((live, dial), (opening, request.dial));
        assert!(bill.wait <= u64::from(request.deadline));
        let Plan::Decide(yes) = plan else {
            unreachable!()
        };
        assert_eq!(*yes, safe(request, opening));
        let (next_bank, slots) = if *yes {
            relays(live, request.next_dial)
        } else {
            (live, request.active)
        };
        (Some(*yes), next_bank, slots)
    } else {
        bill.refusal = request.refusal;
        (None, live, request.active)
    };
    Replay {
        commands,
        restored: live,
        result,
        final_slots,
        final_bank,
        bill,
    }
}

pub(super) fn run() {
    let base = Request::default();
    for (name, request) in [
        (
            "direct",
            Request {
                target: BASE + 6,
                floor: OPEN_DIAL,
                ..base
            },
        ),
        ("adaptive", base),
        (
            "floor-refusal",
            Request {
                floor: OPEN_DIAL,
                ..base
            },
        ),
        (
            "deadline-refusal",
            Request {
                deadline: DEADLINE - PROBE_WAIT,
                ..base
            },
        ),
        (
            "service-refusal",
            Request {
                service: ACTIVE,
                ..base
            },
        ),
        (
            "fee-tie",
            Request {
                refusal: TIGHT_BILL,
                ..base
            },
        ),
    ] {
        let starts = bank(request);
        let chosen = choose(request, &starts);
        println!(
            "{name}: dial={} slots={} candidates={} floor={} service={} next={} target={} deadline={} refusal={} selected-worst={:?}",
            request.dial,
            request.active,
            starts.len(),
            request.floor,
            request.service,
            request.next_dial,
            request.target,
            request.deadline,
            request.refusal,
            chosen.as_ref().map(|q| q.worst)
        );
        if request.floor == OPEN_DIAL {
            let full = read_back(TOP, request.dial, request.active, request.floor, |_| {
                unreachable!("this floor refuses whole-bank recovery before probing")
            });
            assert!(full.is_none());
            println!("  whole-bank readback refused at this floor");
        }
        for pair in &starts {
            let result = replay(request, pair.opening, chosen.as_ref());
            let action = match result.result {
                Some(true) => "apply",
                Some(false) => "hold (unsafe)",
                None => "abstain",
            };
            println!(
                "  oracle opening={} probes={:?} restored={} action={action} slots={} final-bank={} bill={:?}",
                pair.opening,
                result.commands,
                result.restored,
                result.final_slots,
                result.final_bank,
                result.bill
            );
        }
    }
}

#[cfg(test)]
#[path = "relay_decision_tests.rs"]
mod tests;
