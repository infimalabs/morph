//! A complete receipt can resolve the band without preserving the right to act.
use super::*;

#[cfg(test)]
#[path = "phase_pipeline_tests.rs"]
mod phase_pipeline;
#[cfg(test)]
#[path = "phase_purchase_tests.rs"]
mod phase_purchase;
#[cfg(test)]
#[path = "source_action_tests.rs"]
mod tests;

const A: usize = 0;
const B: usize = 1;
const C: usize = 2;
const COPY: usize = 3;
const DIRECT: usize = 4;
const CLOSE: u8 = ISSUE + 3;
const WORLDS: [Cells; 2] = [[1, 7, 0, 0, 0], [1, 7, 2, 0, 0]];
const REPORT_FEE: u32 = 2;
const DIRECT_FEE: u32 = 15;
const HOLD_LOSS: u32 = 32;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Route {
    Remote,
    Late,
    Shared,
    Field, // Read at the remote cabinet using the crew needed for the issue slot.
}

impl Route {
    fn follow(self) -> usize {
        if self == Self::Shared { COPY } else { C }
    }
}

fn desk() -> Meter {
    let mut meter = Meter::independent();
    for offer in &mut meter.offers[..DIRECT] {
        offer.span = (2, 3);
        offer.fee = REPORT_FEE;
    }
    meter.source[COPY] = meter.source[A];
    meter.offers[DIRECT].span = QUERY;
    meter.offers[DIRECT].fee = DIRECT_FEE;
    meter.source[DIRECT] = TRUSTED;
    meter
}

#[derive(Clone, Copy)]
struct Fault {
    source: u8,
    values: [u8; DIRECT], // Replacement chosen separately on each route.
}

fn band(meter: &Meter, packets: impl Iterator<Item = Packet> + Clone, faults: u32) -> Decision {
    let mut totals = 0;
    for cells in WORLDS {
        let mut disagreeing = 0_u16;
        let mut compatible = true;
        for packet in packets.clone() {
            let offer = meter.offers[packet.id];
            if offer.read(packet.id, &cells).total != packet.total {
                let source = meter.source[packet.id];
                if source == TRUSTED {
                    compatible = false;
                    break;
                }
                disagreeing |= 1 << source;
            }
        }
        if compatible && disagreeing.count_ones() <= faults {
            let total: i64 = cells[QUERY.0..QUERY.1].iter().sum();
            totals |= 1 << total;
        }
    }
    decide(totals, LIMIT)
}

#[derive(Clone, Copy)]
struct Paid {
    issue: u8,
    arrival: u8,
    fee: u32,
    frame: Frame,
    packet: Option<Packet>,
}

struct Ledger {
    paid: [Option<Paid>; 3],
    now: u8,
    issue_slot: bool,
}

impl Ledger {
    fn new() -> Self {
        Self {
            paid: [None; 3],
            now: ISSUE,
            issue_slot: true,
        }
    }

    fn order(
        &mut self,
        meter: &Meter,
        cells: &Cells,
        fault: Option<Fault>,
        route: Route,
        id: usize,
    ) {
        let at = self.now;
        let arrival = at
            + if id == C && route == Route::Late {
                2
            } else {
                1
            };
        if id == C && route == Route::Field {
            self.issue_slot = false;
        }
        let mut frame = meter.frame(id, cells);
        if let Some(fault) = fault.filter(|f| frame[3] == f.source && id != DIRECT) {
            frame[6] = fault.values[id];
        }
        let packet = meter.admit_by(id, arrival, frame, CLOSE);
        *self.paid.iter_mut().find(|p| p.is_none()).unwrap() = Some(Paid {
            issue: at,
            arrival,
            fee: meter.offers[id].fee,
            frame,
            packet,
        });
        self.now = arrival.min(CLOSE);
    }

    fn verdict(&self, meter: &Meter) -> Decision {
        band(
            meter,
            self.paid.iter().flatten().filter_map(|p| p.packet),
            1,
        )
    }

    fn issue(&self, verdict: Decision) -> Decision {
        if self.issue_slot {
            verdict
        } else {
            Decision::Hold
        }
    }

    fn fee(&self) -> u32 {
        self.paid.iter().flatten().map(|p| p.fee).sum()
    }

    fn bytes(&self) -> usize {
        self.paid.iter().flatten().map(|p| p.frame.len()).sum()
    }

    fn drain(&self) -> u8 {
        self.paid
            .iter()
            .flatten()
            .map(|p| p.arrival)
            .max()
            .unwrap_or(ISSUE)
    }
}

#[derive(Clone, Copy, Debug)]
enum Policy {
    Adaptive,
    BuyOnDispute, // Diagnostic control: buy even if it cannot reopen the issue slot.
    Direct,
    Hold,
}

fn run(
    meter: &Meter,
    cells: &Cells,
    fault: Option<Fault>,
    route: Route,
    policy: Policy,
) -> (Ledger, Decision) {
    let mut ledger = Ledger::new();
    match policy {
        Policy::Hold => return (ledger, Decision::Hold),
        Policy::Direct => ledger.order(meter, cells, fault, route, DIRECT),
        Policy::Adaptive | Policy::BuyOnDispute => {
            for id in [A, B] {
                ledger.order(meter, cells, fault, route, id);
            }
            let can_resolve = route == Route::Remote;
            if ledger.verdict(meter) == Decision::Hold
                && (can_resolve || matches!(policy, Policy::BuyOnDispute))
            {
                ledger.order(meter, cells, fault, route, route.follow());
            }
        }
    }
    let action = ledger.issue(ledger.verdict(meter));
    (ledger, action)
}

fn cost(ledger: &Ledger, action: Decision) -> u32 {
    let hold = matches!(action, Decision::Hold | Decision::Inconsistent);
    ledger.fee() + ledger.bytes() as u32 + if hold { HOLD_LOSS } else { 0 }
}

fn print_case(meter: &Meter, route: Route, policy: Policy, fault: Fault) {
    let (ledger, action) = run(meter, &WORLDS[1], Some(fault), route, policy);
    let drained =
        band(
            meter,
            ledger.paid.iter().flatten().filter_map(|p| {
                meter.admit_by(usize::from(p.frame[2]), p.arrival, p.frame, p.arrival)
            }),
            1,
        );
    println!("source cutoff {route:?} {policy:?}:");
    for p in ledger.paid.iter().flatten() {
        println!(
            "  report={} source={} value={} ordered={} arrival={} admitted={}",
            p.frame[2],
            p.frame[3],
            p.frame[6],
            p.issue,
            p.arrival,
            p.packet.is_some()
        );
    }
    println!(
        "  issue-slot={} evidence={:?} drained-evidence={drained:?} action={action:?} attempts={} bytes={} fee={} drain={} total={}",
        ledger.issue_slot,
        ledger.verdict(meter),
        ledger.paid.iter().flatten().count(),
        ledger.bytes(),
        ledger.fee(),
        ledger.drain(),
        cost(&ledger, action)
    );
}

pub(super) fn demo() {
    let meter = desk();
    let fault = Fault {
        source: meter.source[A],
        values: [0; DIRECT],
    };
    println!("source cutoff, last issue turn {CLOSE}");
    for (route, policy) in [
        (Route::Remote, Policy::Adaptive),
        (Route::Late, Policy::BuyOnDispute),
        (Route::Field, Policy::BuyOnDispute),
        (Route::Shared, Policy::BuyOnDispute),
        (Route::Field, Policy::Adaptive),
        (Route::Remote, Policy::Direct),
        (Route::Remote, Policy::Hold),
    ] {
        print_case(&meter, route, policy, fault);
    }
}
