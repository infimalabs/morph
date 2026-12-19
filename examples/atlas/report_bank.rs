//! Buy independently replaceable reports for one fixed sealed query.
#[path = "report_bank/flow.rs"]
mod flow;
#[path = "report_bank/tariff.rs"]
mod tariff;
#[cfg(test)]
#[path = "report_bank/tests.rs"]
mod tests;

use flow::Edge;

type Span = (usize, usize);
type Cost = (i64, i64); // fee, then actual packets; signed in the residual network
const CORRECTION_PATHS: usize = 3;
const NODES: usize = 5;
const CELLS: [i64; NODES] = [2, 7, -3, 4, -1];
const FIXED: [Option<i64>; NODES] = [None, Some(7), None, None, None];
const QUERY: Span = (1, 5);
const EPOCH: u8 = 7;
const ISSUE: u8 = 6;
const DEADLINE: u8 = 8;
const TRUSTED_FEE: u32 = 8;

#[derive(Clone, Copy, Debug)]
struct Leg {
    id: usize,
    sign: i8,
}

type Path = Vec<Leg>;

#[derive(Clone, Copy)]
struct Offer {
    span: Span,
    fee: u32,
    epoch: u8,
    sealed: u8,
    arrival: u8,
    allowed: bool,
}

fn bank() -> [Offer; 10] {
    [
        ((0, 1), 1), // reverse out of the opening boundary
        ((0, 3), 0), // attractive shortcut, needed by no cheapest certificate
        ((3, 5), 1),
        ((2, 3), 2),
        ((0, 5), 2),
        ((1, 5), 4), // parallel to the next receipt after contraction
        ((2, 5), 5),
        ((1, 4), 2), // two-packet tie with the four-fee direct receipt
        ((4, 5), 2),
        ((1, 2), 0), // the fixed cell is already known
    ]
    .map(|(span, fee)| Offer {
        span,
        fee,
        epoch: EPOCH,
        sealed: span.1 as u8,
        arrival: DEADLINE,
        allowed: true,
    })
}

struct Layout([(usize, i128); NODES + 1]);

impl Layout {
    fn new(fixed: [Option<i64>; NODES]) -> Self {
        let mut points = [(0, 0); NODES + 1];
        for (i, cell) in fixed.into_iter().enumerate() {
            let (vertex, offset) = points[i];
            points[i + 1] = match cell {
                Some(value) => (vertex, offset + i128::from(value)),
                None => (vertex + 1, offset),
            };
        }
        Self(points)
    }

    fn span(&self, (a, b): Span) -> (Span, i128) {
        let (u, before) = self.0[a];
        let (v, after) = self.0[b];
        ((u, v), after - before)
    }
}

#[derive(Clone, Copy)]
struct Packet {
    id: usize,
    epoch: u8,
    arrival: u8,
    total: i64,
}

impl Offer {
    fn available(self) -> bool {
        self.allowed && self.epoch == EPOCH && self.sealed <= ISSUE && self.arrival <= DEADLINE
    }

    fn read(self, id: usize, cells: &[i64]) -> Packet {
        Packet {
            id,
            epoch: self.epoch,
            arrival: self.arrival,
            total: cells[self.span.0..self.span.1].iter().sum(),
        }
    }
}

struct Certificate {
    paths: [Path; CORRECTION_PATHS],
    offset: i128,
}

impl Certificate {
    fn buy(offers: &[Offer], layout: &Layout) -> Option<Self> {
        let mut edges = Vec::new();
        let mut ids = Vec::new();
        for (id, offer) in offers
            .iter()
            .enumerate()
            .filter(|(_, offer)| offer.available())
        {
            let (ends, _) = layout.span(offer.span);
            if ends.0 != ends.1 {
                edges.push(Edge {
                    ends,
                    fee: offer.fee,
                });
                ids.push(id);
            }
        }
        let (ends, offset) = layout.span(QUERY);
        let mut paths = flow::plan(&edges, ends)?;
        for leg in paths.iter_mut().flatten() {
            leg.id = ids[leg.id];
        }
        Some(Self { paths, offset })
    }

    #[cfg(test)]
    fn legs(&self) -> impl Iterator<Item = &Leg> {
        self.paths.iter().flatten()
    }

    fn recover(&self, offers: &[Offer], layout: &Layout, received: &[Packet]) -> Option<i128> {
        let mut totals = [self.offset; CORRECTION_PATHS];
        for (total, path) in totals.iter_mut().zip(&self.paths) {
            for &Leg { id, sign } in path {
                // A position is the purchased receipt ID, not the arrival index.
                let packet = received.iter().find(|p| {
                    p.id == id && p.epoch == EPOCH && (ISSUE..=DEADLINE).contains(&p.arrival)
                })?;
                let (_, fixed) = layout.span(offers[id].span);
                *total += i128::from(sign) * (i128::from(packet.total) - fixed);
            }
        }
        totals.sort_unstable();
        Some(totals[CORRECTION_PATHS / 2])
    }
}

fn run(label: &str, offers: &[Offer], trusted: bool) {
    let layout = Layout::new(FIXED);
    if let Some(certificate) = Certificate::buy(offers, &layout) {
        let mut packets = Vec::new();
        let mut fee = 0;
        for path in &certificate.paths {
            print!("  read");
            for &Leg { id, sign } in path {
                let offer = offers[id];
                let packet = offer.read(id, &CELLS);
                fee += offer.fee;
                print!(
                    " {sign:+}#{}[{}, {})={}",
                    id, offer.span.0, offer.span.1, packet.total
                );
                packets.push(packet);
            }
            println!();
        }
        packets[0].total = i64::MIN;
        let total = certificate.recover(offers, &layout, &packets).unwrap();
        println!(
            "{label}: fee={fee}, packets={}, corrected total={total}",
            packets.len()
        );
    } else {
        println!("{label}: hold, no correcting bank (fee=0, packets=0)");
    }
    if trusted {
        let direct = Offer {
            span: QUERY,
            fee: TRUSTED_FEE,
            ..offers[0]
        }
        .read(0, &CELLS);
        println!(
            "  trusted direct: fee={TRUSTED_FEE}, packets=1, total={}",
            direct.total
        );
    } else {
        println!("  trusted direct: denied");
    }
}

pub(super) fn demo() {
    let mut offers = bank();
    println!(
        "One replacement at epoch {EPOCH}, query [{}, {}), issue {ISSUE}, deadline {DEADLINE}",
        QUERY.0, QUERY.1
    );
    run("all timely", &offers, true);
    offers[2].allowed = false;
    run("one receipt denied", &offers, false);
    offers[6].epoch -= 1;
    offers[7].arrival += 1;
    run("denied, stale and late", &offers, false);
    tariff::demo();
}
