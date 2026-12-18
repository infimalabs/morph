//! Buy only the phase information the declared query needs.
use super::{Coarse, Residue, Split, gcd, split_order};

const COARSE_MASS: [i64; 3] = [12; 3];
const SPLITS: [[i64; 2]; 3] = [[6, 6], [4, 8], [6, 6]];
const COUNT: usize = SPLITS.len() + 1;
const IDENTITY: Residue = Residue { k: 0, order: 1 };

fn lcm(a: i64, b: i64) -> i64 {
    a / gcd(a, b) * b
}

fn full_order() -> i64 {
    SPLITS
        .iter()
        .map(|&[left, _]| split_order(COARSE_MASS[0], left))
        .fold(1, lcm)
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct Stamp {
    epoch: u64,
    domain: u64,
}

#[derive(Clone, Copy)]
struct Window {
    stamp: Stamp,
    now: u8,
    deadline: u8,
}

#[derive(Clone, Copy, Eq, PartialEq)]
enum Source {
    Local(usize),
    Direct,
}

impl Source {
    fn order(self) -> i64 {
        match self {
            Self::Local(i) => split_order(COARSE_MASS[0], SPLITS[i][0]),
            Self::Direct => full_order(),
        }
    }
}

#[derive(Clone, Copy)]
struct Offer {
    source: Source,
    stamp: Stamp,
    launch: u8,
    expected: u8,
    fee: u16,
}

type Offers = [Offer; COUNT];

impl Offer {
    fn eligible(self, window: Window) -> bool {
        self.stamp == window.stamp
            && window.now <= self.launch
            && (self.launch..=window.deadline).contains(&self.expected)
    }
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
struct Plan {
    fee: u32,
    reads: u8,
}

impl Plan {
    fn add(self, i: usize, offer: Offer) -> Self {
        Self {
            fee: self.fee + u32::from(offer.fee),
            reads: self.reads | 1 << i,
        }
    }

    fn key(self) -> (u32, u32, u8) {
        (self.fee, self.reads.count_ones(), self.reads)
    }
}

fn cheapest(offers: &Offers, window: Window, have: Residue, target: i64) -> Option<Plan> {
    if target <= 0 || full_order() % target != 0 {
        return None;
    }
    let mut dp = [None::<Plan>; COARSE_MASS[0] as usize + 1];
    dp[gcd(have.order, target) as usize] = Some(Plan::default());
    for (i, &offer) in offers
        .iter()
        .enumerate()
        .filter(|(_, o)| o.eligible(window))
    {
        let order = gcd(offer.source.order(), target);
        // Lcm cannot decrease the state; descend so this offer is used once.
        for d in (1..target).rev() {
            let Some(old) = dp[d as usize] else {
                continue;
            };
            let reached = lcm(d, order);
            if reached == d {
                continue;
            }
            let candidate = old.add(i, offer);
            let best = &mut dp[reached as usize];
            if best.is_none_or(|p| candidate.key() < p.key()) {
                *best = Some(candidate);
            }
        }
    }
    dp[target as usize]
}

#[derive(Clone, Copy)]
enum Control {
    Direct,
    CheapFirst,
    AllLocal,
}

fn control(
    offers: &Offers,
    window: Window,
    have: Residue,
    target: i64,
    policy: Control,
) -> Option<Plan> {
    if have.order % target == 0 {
        return Some(Plan::default());
    }
    let mut candidates = std::array::from_fn::<_, COUNT, _>(|i| i);
    if matches!(policy, Control::CheapFirst) {
        candidates.sort_unstable_by_key(|&i| (offers[i].fee, i));
    }
    let mut plan = Plan::default();
    let mut order = have.order;
    for i in candidates {
        let offer = offers[i];
        let applies = match policy {
            Control::Direct => offer.source == Source::Direct,
            Control::AllLocal => offer.source != Source::Direct,
            Control::CheapFirst => true,
        };
        if applies && offer.eligible(window) {
            plan = plan.add(i, offer);
            order = lcm(order, offer.source.order());
            if !matches!(policy, Control::AllLocal) && order % target == 0 {
                break;
            }
        }
    }
    (order % target == 0).then_some(plan)
}

#[derive(Clone, Copy)]
enum Value {
    Local(Split),
    Direct(i64),
}

struct Receipt {
    at: u8,
    stamp: Stamp,
    value: Value,
}

struct Frozen {
    stamp: Stamp,
    moments: [[i64; 2]; 3],
    delivered: [u8; COUNT],
}

impl Frozen {
    fn total(&self) -> i64 {
        self.moments.iter().flatten().sum()
    }

    fn coarse(&self) -> Coarse {
        Coarse::freeze(
            self.stamp.epoch,
            COARSE_MASS,
            self.moments.map(|[a, b]| a + b),
        )
    }

    fn read(&self, source: Source) -> Receipt {
        let (i, value) = match source {
            Source::Local(i) => (
                i,
                Value::Local(Split::read(
                    self.stamp.epoch,
                    i,
                    COARSE_MASS[0],
                    SPLITS[i],
                    self.moments[i],
                )),
            ),
            Source::Direct => {
                let period = COARSE_MASS.iter().sum::<i64>() / COARSE_MASS[0];
                (
                    COUNT - 1,
                    Value::Direct(self.total().rem_euclid(period * full_order())),
                )
            }
        };
        Receipt {
            at: self.delivered[i],
            stamp: self.stamp,
            value,
        }
    }
}

fn decode(coarse: Coarse, source: Source, value: Value) -> Option<Residue> {
    match (source, value) {
        (Source::Local(i), Value::Local(split))
            if split.stamp == coarse.stamp && split.block == i && split.masses == SPLITS[i] =>
        {
            split.decode_bucket(coarse.scale(), coarse.representative()[i], split.bucket?)
        }
        (Source::Direct, Value::Direct(fine)) => {
            let period = COARSE_MASS.iter().sum::<i64>() / coarse.scale();
            let order = full_order();
            ((0..period * order).contains(&fine) && fine.rem_euclid(period) == coarse.phase)
                .then_some(Residue {
                    k: fine / period,
                    order,
                })
        }
        _ => None,
    }
}

#[derive(Debug, Eq, PartialEq)]
struct Settled {
    phase: Option<Residue>,
    late: u8,
    rejected: u8,
}

fn receive(
    coarse: Coarse,
    window: Window,
    offers: &Offers,
    have: Residue,
    plan: Plan,
    mut buy: impl FnMut(Source) -> Receipt,
) -> Settled {
    let mut result = Settled {
        phase: Some(have),
        late: 0,
        rejected: 0,
    };
    for (i, &offer) in offers.iter().enumerate() {
        let bit = 1 << i;
        if plan.reads & bit == 0 {
            continue;
        }
        let receipt = buy(offer.source);
        if receipt.at > window.deadline {
            result.late |= bit;
        } else if receipt.stamp != window.stamp || receipt.at < offer.launch {
            result.rejected |= bit;
        } else if let Some(reply) = decode(coarse, offer.source, receipt.value) {
            result.phase = result.phase.and_then(|kept| kept.merge(reply));
        } else {
            result.rejected |= bit;
        }
    }
    result
}

impl Settled {
    fn answer(&self, target: i64) -> Option<i64> {
        self.phase
            .filter(|p| p.order % target == 0)
            .map(|p| p.k.rem_euclid(target))
    }
}

fn fixture() -> (Frozen, Window, Offers) {
    let stamp = Stamp {
        epoch: 1,
        domain: 2,
    };
    let window = Window {
        stamp,
        now: 1,
        deadline: 5,
    };
    let frozen = Frozen {
        stamp,
        moments: [[-11, 7], [8, -13], [4, -6]],
        delivered: [3, 4, 3, 5],
    };
    let sources = [
        Source::Local(0),
        Source::Local(1),
        Source::Local(2),
        Source::Direct,
    ];
    let offers = std::array::from_fn(|i| Offer {
        source: sources[i],
        stamp,
        launch: 2,
        expected: frozen.delivered[i],
        fee: [1, 4, 2, 9][i],
    });
    (frozen, window, offers)
}

fn report(
    label: &str,
    frozen: &Frozen,
    window: Window,
    offers: &Offers,
    target: i64,
    have: Residue,
) {
    let coarse = frozen.coarse();
    let policies = [
        ("minimum", cheapest(offers, window, have, target)),
        (
            "direct",
            control(offers, window, have, target, Control::Direct),
        ),
        (
            "cheapest-first",
            control(offers, window, have, target, Control::CheapFirst),
        ),
        (
            "all-local",
            control(offers, window, have, target, Control::AllLocal),
        ),
    ];
    for (name, plan) in policies {
        let Some(plan) = plan else {
            println!("{label} {name}: no eligible cover");
            continue;
        };
        let answer = receive(coarse, window, offers, have, plan, |source| {
            frozen.read(source)
        });
        println!(
            "{label} {name}: fee={} reads={:04b} late={:04b} rejected={:04b} k mod {target}={:?}, retained={:?}",
            plan.fee,
            plan.reads,
            answer.late,
            answer.rejected,
            answer.answer(target),
            answer.phase
        );
    }
}

pub(crate) fn run() {
    let (mut frozen, window, mut offers) = fixture();
    println!("bits 0–2: local splits A, B, C; bit 3: global fine checkpoint");
    report("full", &frozen, window, &offers, 6, IDENTITY);
    report("parity", &frozen, window, &offers, 2, IDENTITY);
    offers[3].fee = 3;
    report("direct-cheaper", &frozen, window, &offers, 6, IDENTITY);
    let checkpoint = Frozen {
        delivered: [3, 4, 3, 1],
        ..frozen
    };
    let receipt = checkpoint.read(Source::Direct);
    let saved = (receipt.at <= window.now && receipt.stamp == window.stamp)
        .then(|| decode(frozen.coarse(), Source::Direct, receipt.value))
        .flatten()
        .unwrap();
    report("already-retained", &frozen, window, &offers, 6, saved);
    offers[3].fee = 9;
    offers[1].expected = 6;
    frozen.delivered[1] = 6;
    report("known-late", &frozen, window, &offers, 6, IDENTITY);
    offers[1].expected = 4;
    report("unexpected-late", &frozen, window, &offers, 6, IDENTITY);
}

#[cfg(test)]
#[path = "phase_cover_tests.rs"]
mod tests;
