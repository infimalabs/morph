//! One frozen queue-age field, two separately scoped review requests.
use super::queue::Job;
use morph::paid_read::price_read;

const PORTS: usize = 2;
const WORLDS: usize = 4;
const ALL: u8 = (1 << WORLDS) - 1;
const DELIVERY_FEE: u64 = 1; // charged per attempted reply, even if late

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Stamp {
    epoch: u8,
    tick: u8,
}

const SNAPSHOTS: [Stamp; PORTS] = [Stamp { epoch: 7, tick: 10 }, Stamp { epoch: 8, tick: 11 }];

type World = [Job; PORTS];

fn worlds() -> [World; WORLDS] {
    std::array::from_fn(|w| {
        std::array::from_fn(|s| Job {
            submitted: u64::from(SNAPSHOTS[s].tick) - if w & (1 << s) == 0 { 2 } else { 4 },
            urgent: true,
        })
    })
}

fn reply(source: usize, job: Job) -> [u8; 3] {
    let stamp = SNAPSHOTS[source];
    [
        stamp.epoch,
        stamp.tick,
        u8::from(job.old_at(u64::from(stamp.tick))),
    ]
}

fn truth(source: usize, job: Job) -> bool {
    job.urgent && job.submitted + 4 <= u64::from(SNAPSHOTS[source].tick)
}

#[derive(Clone, Copy)]
struct Request {
    source: usize,
    deadline: u8,
    allows: bool,
    mistake: u64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Evidence {
    NoRead,
    Denied,
    OtherSnapshot,
    Late,
    Age(bool),
}

impl Request {
    fn admit(self, [epoch, tick, old]: [u8; 3], arrival: u8) -> Evidence {
        if !self.allows {
            Evidence::Denied
        } else if (Stamp { epoch, tick }) != SNAPSHOTS[self.source] {
            Evidence::OtherSnapshot
        } else if arrival > self.deadline {
            Evidence::Late
        } else {
            Evidence::Age(old == 1)
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Purchase {
    Stop,
    Shared,
    Separate(u8),
}

struct Desk {
    asks: [Request; PORTS],
    arrival: [u8; PORTS],
    fee: u64,
    capacity: usize,
    cached: Option<[u8; 3]>,
}

impl Default for Desk {
    fn default() -> Self {
        let a = Request {
            source: 0,
            deadline: 13,
            allows: true,
            mistake: 8,
        };
        Self {
            asks: [a, Request { mistake: 10, ..a }],
            arrival: [12, 12],
            fee: 6,
            capacity: PORTS,
            cached: None,
        }
    }
}

impl Desk {
    // Known at quote time: route, scope, snapshot and deterministic delay.
    fn route(&self, buy: Purchase, i: usize) -> Result<usize, Evidence> {
        let ask = self.asks[i];
        let source = match buy {
            Purchase::Shared => 0,
            Purchase::Separate(mask) if mask & (1 << i) != 0 => ask.source,
            _ => return Err(Evidence::NoRead),
        };
        if !ask.allows {
            Err(Evidence::Denied)
        } else if source != ask.source {
            Err(Evidence::OtherSnapshot)
        } else {
            Ok(source)
        }
    }

    fn read_count(&self, buy: Purchase, routes: [Result<usize, Evidence>; PORTS]) -> u64 {
        let attempts = routes.iter().filter(|r| r.is_ok()).count() as u64;
        match buy {
            Purchase::Shared => u64::from(attempts != 0 && self.cached.is_none()),
            _ => attempts,
        }
    }
}

#[derive(Clone, Copy)]
struct Masks {
    prior: u8,
    old: [u8; PORTS],
    needs_review: [u8; PORTS],
}

impl Masks {
    fn new(desk: &Desk, worlds: &[World; WORLDS]) -> Self {
        let mask_of = |source, predicate: fn(usize, Job) -> bool| {
            worlds.iter().enumerate().fold(0, |mask, (i, world)| {
                mask | (u8::from(predicate(source, world[source])) << i)
            })
        };
        let old =
            std::array::from_fn(|s| mask_of(s, |s, job| job.old_at(u64::from(SNAPSHOTS[s].tick))));
        let needs_review = std::array::from_fn(|s| mask_of(s, truth));
        let prior = match desk.cached {
            Some([_, _, 1]) => old[0],
            Some(_) => ALL ^ old[0],
            None => ALL,
        };
        Self {
            prior,
            old,
            needs_review,
        }
    }

    fn target(self, ask: Request) -> u8 {
        self.needs_review[ask.source] & self.prior
    }

    fn view(self, desk: &Desk, buy: Purchase, i: usize) -> u8 {
        if let Ok(source) = desk.route(buy, i)
            && desk.arrival[i] <= desk.asks[i].deadline
        {
            self.old[source] & self.prior
        } else {
            0
        }
    }

    fn mass(self) -> u64 {
        self.prior.count_ones().into()
    }
}

// A two-bit table per recipient: low bit after no accepted old reply,
// high bit after accepted old. A denied/late view is always the low branch.
fn action(table: u8, old: bool) -> bool {
    (table >> u8::from(old)) & 1 != 0
}

fn yes_mask(table: u8, yes: u8, prior: u8) -> u8 {
    let no = if action(table, false) { prior ^ yes } else { 0 };
    no | if action(table, true) { yes } else { 0 }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Quote {
    buy: Purchase,
    table: [u8; PORTS],
    risk: u64,
    total: u64,
}

fn quote(desk: &Desk, masks: Masks, buy: Purchase) -> Quote {
    let routes = std::array::from_fn(|i| desk.route(buy, i));
    let charge = desk.read_count(buy, routes) * desk.fee
        + routes.iter().filter(|r| r.is_ok()).count() as u64 * DELIVERY_FEE;
    let view = std::array::from_fn::<_, PORTS, _>(|i| masks.view(desk, buy, i));
    let loss = |i: usize, yes: u8| {
        u64::from((masks.target(desk.asks[i]) ^ yes).count_ones()) * desk.asks[i].mistake
    };
    let (risk, table) = (0..4)
        .flat_map(|a| (0..4).map(move |b| [a, b]))
        .filter_map(|table| {
            let [a, b] = std::array::from_fn(|i| yes_mask(table[i], view[i], masks.prior));
            (desk.capacity == PORTS || a & b == 0).then(|| (loss(0, a) + loss(1, b), table))
        })
        .min()
        .unwrap();
    Quote {
        buy,
        table,
        risk,
        total: risk + charge * masks.mass(),
    }
}

fn individual_gains(desk: &Desk, masks: Masks) -> [u64; PORTS] {
    std::array::from_fn(|i| {
        let ask = desk.asks[i];
        let old = masks.target(ask);
        let view = masks.view(desk, Purchase::Shared, i);
        let rows = [masks.prior ^ view, view].map(|class| {
            [
                u64::from((class & old).count_ones()) * ask.mistake,
                u64::from((class & !old).count_ones()) * ask.mistake,
            ]
        });
        let value = price_read(&rows, masks.mass(), 0).unwrap();
        value.stop - value.informed
    })
}

#[derive(Debug, PartialEq, Eq)]
struct Delivered {
    reads: u64,
    frames: [Option<[u8; 3]>; PORTS],
    evidence: [Evidence; PORTS],
    review: [bool; PORTS],
    loss: u64,
}

impl Delivered {
    fn bill(&self, fee: u64) -> u64 {
        self.loss + fee * self.reads + self.frames.iter().flatten().count() as u64 * DELIVERY_FEE
    }
}

fn execute(desk: &Desk, quote: Quote, world: World) -> Delivered {
    let mut carried = desk.cached;
    let mut reads = 0;
    let mut frames = [None; PORTS];
    let evidence = std::array::from_fn(|i| {
        let source = match desk.route(quote.buy, i) {
            Ok(source) => source,
            Err(reason) => return reason,
        };
        let mut measure = || {
            reads += 1;
            reply(source, world[source])
        };
        let frame = if quote.buy == Purchase::Shared {
            *carried.get_or_insert_with(measure)
        } else {
            measure()
        };
        frames[i] = Some(frame);
        desk.asks[i].admit(frame, desk.arrival[i])
    });
    let review =
        std::array::from_fn(|i| action(quote.table[i], evidence[i] == Evidence::Age(true)));
    assert!(review.iter().filter(|&&yes| yes).count() <= desk.capacity);
    let loss = desk
        .asks
        .iter()
        .zip(review)
        .map(|(ask, yes)| u64::from(yes != truth(ask.source, world[ask.source])) * ask.mistake)
        .sum();
    Delivered {
        reads,
        frames,
        evidence,
        review,
        loss,
    }
}

fn cases() -> [(&'static str, Desk); 7] {
    let a = Desk::default();
    let mut restricted = Desk::default();
    restricted.asks[1].allows = false;
    let mut separate = Desk {
        fee: 2,
        ..Desk::default()
    };
    separate.asks[1].source = 1;
    [
        ("additive", a),
        (
            "capacity-one",
            Desk {
                capacity: 1,
                ..Desk::default()
            },
        ),
        (
            "fee-tie",
            Desk {
                fee: 7,
                ..Desk::default()
            },
        ),
        (
            "late",
            Desk {
                arrival: [12, 14],
                ..Desk::default()
            },
        ),
        ("restricted", restricted),
        ("distinct-snapshots", separate),
        (
            "copied",
            Desk {
                cached: Some(reply(0, worlds()[1][0])),
                ..Desk::default()
            },
        ),
    ]
}

fn show(desk: &Desk, worlds: &[World; WORLDS], masks: Masks, label: &str, quote: Quote) {
    let mut total = 0;
    for (i, &world) in worlds
        .iter()
        .enumerate()
        .filter(|(i, _)| masks.prior & (1 << i) != 0)
    {
        let d = execute(desk, quote, world);
        total += d.bill(desk.fee);
        let bytes: usize = d.frames.iter().flatten().map(|frame| frame.len()).sum();
        println!(
            "  {label} world={i} reads={} bytes={bytes} replies={:?} evidence={:?} review={:?} loss={} bill={}",
            d.reads,
            d.frames,
            d.evidence,
            d.review,
            d.loss,
            d.bill(desk.fee)
        );
    }
    assert_eq!(total, quote.total);
}

pub(super) fn run() {
    let worlds = worlds();
    for (name, desk) in cases() {
        let masks = Masks::new(&desk, &worlds);
        let stop = quote(&desk, masks, Purchase::Stop);
        let offered = quote(&desk, masks, Purchase::Shared);
        let separate = (1..4)
            .map(|m| quote(&desk, masks, Purchase::Separate(m)))
            .fold(
                stop,
                |best, try_| if try_.total < best.total { try_ } else { best },
            );
        let buys = offered.total < separate.total;
        println!(
            "{name} mass={} gains={:?} stop={} offered={} separate={} buy_shared={buys}",
            masks.mass(),
            individual_gains(&desk, masks),
            stop.total,
            offered.total,
            separate.total
        );
        show(&desk, &worlds, masks, "stop", stop);
        show(
            &desk,
            &worlds,
            masks,
            if buys { "buy-shared" } else { "forced-shared" },
            offered,
        );
        show(&desk, &worlds, masks, "best-separate", separate);
    }
}

#[cfg(test)]
#[path = "shared_tests.rs"]
mod tests;
