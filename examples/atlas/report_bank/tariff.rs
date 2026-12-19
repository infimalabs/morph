//! A tariff switch after a sealed one-cell reading. Only payloads can be replaced.
use super::*;

#[path = "fault_epoch.rs"]
mod fault_epoch;
#[path = "receipt_wire.rs"]
mod receipt_wire;
#[path = "source_action.rs"]
mod source_action;

#[cfg(test)]
#[path = "tariff_tests.rs"]
mod tests;

const METER: u8 = 1;
const OPENING: usize = 3; // [2,3)
const FOLLOW: [usize; 2] = [1, 7]; // [0,3), [1,4)
const LIMIT: u8 = 9;
const TRUSTED: u8 = u8::MAX;
const HOLD: u32 = 12;
type Cells = [i64; NODES];
type Frame = [u8; 7];

fn support() -> impl Iterator<Item = Cells> {
    (0..=1).flat_map(|x| {
        [0, 2]
            .into_iter()
            .flat_map(move |p| (0..=1).map(move |b| [x, 7, p, 0, b]))
    })
}

struct Meter {
    offers: [Offer; 10],
    source: [u8; 10],
}

impl Meter {
    fn independent() -> Self {
        let mut offers = bank();
        offers[OPENING].arrival = ISSUE;
        Self {
            offers,
            source: std::array::from_fn(|i| i as u8),
        }
    }

    fn frame(&self, id: usize, cells: &Cells) -> Frame {
        let offer = self.offers[id];
        let value = offer.read(id, cells).total;
        Self::stamp(offer.epoch, id, self.source[id], offer.span, value as u8)
    }

    fn stamp(epoch: u8, id: usize, source: u8, (a, b): Span, value: u8) -> Frame {
        [METER, epoch, id as u8, source, a as u8, b as u8, value]
    }

    fn admit(&self, expected: usize, arrival: u8, frame: Frame) -> Option<Packet> {
        self.admit_by(expected, arrival, frame, DEADLINE)
    }

    fn admit_by(&self, expected: usize, arrival: u8, frame: Frame, cutoff: u8) -> Option<Packet> {
        let [meter, epoch, id, source, a, b, value] = frame;
        let offer = self.offers[expected];
        (meter == METER
            && epoch == EPOCH
            && id as usize == expected
            && source == self.source[expected]
            && (a as usize, b as usize) == offer.span
            && (ISSUE..=cutoff).contains(&arrival))
        .then_some(Packet {
            id: expected,
            epoch,
            arrival,
            total: value.into(),
        })
    }

    // Every disagreeing domain must be omitted; trusted evidence cannot be.
    fn forced(&self, packets: impl IntoIterator<Item = Packet>, cells: &Cells) -> Option<u16> {
        packets.into_iter().try_fold(0, |forced, p| {
            if self.offers[p.id].read(p.id, cells).total == p.total {
                return Some(forced);
            }
            let source = self.source[p.id];
            (source != TRUSTED).then(|| forced | 1 << source)
        })
    }

    fn one_fault_totals(
        &self,
        worlds: impl IntoIterator<Item = Cells>,
        packets: impl Iterator<Item = Packet> + Clone,
    ) -> u16 {
        worlds
            .into_iter()
            .filter(|cells| {
                self.forced(packets.clone(), cells)
                    .is_some_and(|sources| sources.count_ones() <= 1)
            })
            .fold(0, |totals, cells| {
                totals | 1 << cells[QUERY.0..QUERY.1].iter().sum::<i64>()
            })
    }

    fn totals(&self, packets: &[Packet]) -> u16 {
        self.one_fault_totals(support(), packets.iter().copied())
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Decision {
    Charge,
    Waive,
    Hold,
    Inconsistent,
}

fn decide(totals: u16, limit: u8) -> Decision {
    let below = (1 << limit) - 1;
    match (totals & below != 0, totals & !below != 0) {
        (true, true) => Decision::Hold,
        (true, false) => Decision::Waive,
        (false, true) => Decision::Charge,
        (false, false) => Decision::Inconsistent,
    }
}

#[derive(Clone, Copy, Debug)]
enum Plan {
    Keep,
    Threshold,
    Exact,
    Prepay,
}

struct Delivery {
    packets: Vec<Packet>,
    bytes: usize,
    fee: u32,
    drained: u8,
}

impl Delivery {
    fn fetch(&mut self, meter: &Meter, cells: &Cells, id: usize, bad: Option<u8>) {
        let offer = meter.offers[id];
        assert!(offer.allowed && offer.sealed <= ISSUE);
        self.fee += offer.fee;
        let mut frame = meter.frame(id, cells);
        if Some(frame[3]) == bad {
            // Plausible low-pulse readings on the first and last route.
            frame[6] = if id == FOLLOW[1] { 7 } else { 0 };
        }
        self.bytes += frame.len();
        self.drained = self.drained.max(offer.arrival);
        if let Some(packet) = meter.admit(id, offer.arrival, frame) {
            self.packets.push(packet);
        }
    }
}

fn settle(
    meter: &Meter,
    cells: &Cells,
    plan: Plan,
    bad: Option<u8>,
    limit: u8,
) -> (Delivery, Decision) {
    let mut bill = Delivery {
        packets: Vec::new(),
        bytes: 0,
        fee: 0,
        drained: ISSUE,
    };
    // Before disclosure the desk either orders the trusted window outright
    // or retains the ordinary opening receipt. Neither sees the threshold.
    if !matches!(plan, Plan::Prepay) {
        bill.fetch(meter, cells, OPENING, bad);
    }
    // Switch from the opening cell report to a charge on the wider window.
    let totals = match plan {
        Plan::Keep => meter.totals(&bill.packets),
        Plan::Threshold => {
            for id in FOLLOW {
                bill.fetch(meter, cells, id, bad);
            }
            meter.totals(&bill.packets)
        }
        Plan::Exact => {
            let layout = Layout::new(FIXED);
            let Some(certificate) = Certificate::buy(&meter.offers, &layout) else {
                return (bill, Decision::Hold);
            };
            let mut used = 0u16;
            for leg in certificate.paths.iter().flatten() {
                let bit = 1 << meter.source[leg.id];
                if used & bit != 0 {
                    return (bill, Decision::Hold);
                }
                used |= bit;
            }
            for leg in certificate.paths.iter().flatten() {
                if leg.id != OPENING {
                    bill.fetch(meter, cells, leg.id, bad);
                }
            }
            let Some(total) = certificate.recover(&meter.offers, &layout, &bill.packets) else {
                return (bill, Decision::Hold);
            };
            1 << total
        }
        Plan::Prepay => {
            let (a, b) = QUERY;
            let total = cells[a..b].iter().sum::<i64>();
            let frame = [
                METER,
                EPOCH,
                TRUSTED,
                TRUSTED,
                a as u8,
                b as u8,
                total as u8,
            ];
            bill.bytes += frame.len();
            bill.fee = TRUSTED_FEE;
            1 << frame[6]
        }
    };
    (bill, decide(totals, limit))
}

pub(super) fn demo() {
    let mut meter = Meter::independent();
    let cells = [1, 7, 2, 0, 1];
    println!("Meter {METER} epoch {EPOCH}: [2,3) first or prepay [1,5); cutoff {DEADLINE}");
    for (label, limit, hold, trusted, lag) in [
        ("ordinary", LIMIT, HOLD, true, 0),
        ("tight", LIMIT + 1, HOLD, true, 0),
        ("cheap hold", LIMIT, 1, false, 0),
        ("late", LIMIT, HOLD, false, 1),
    ] {
        meter.offers[FOLLOW[1]].arrival = DEADLINE + lag;
        for plan in [Plan::Keep, Plan::Threshold, Plan::Exact, Plan::Prepay] {
            if matches!(plan, Plan::Prepay) && !trusted {
                continue;
            }
            let (bill, choice) = settle(&meter, &cells, plan, Some(OPENING as u8), limit);
            let loss = if matches!(choice, Decision::Hold | Decision::Inconsistent) {
                hold
            } else {
                0
            };
            println!(
                "{label} >= {limit} {plan:?}: bytes={} fee={} settle={} drain={} {choice:?} loss={loss} total={}",
                bill.bytes,
                bill.fee,
                bill.drained.min(DEADLINE),
                bill.drained,
                bill.fee + loss
            );
        }
    }
    fault_epoch::demo();
    receipt_wire::demo();
    source_action::demo();
}
