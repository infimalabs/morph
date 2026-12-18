use super::*;
use morph::paid_read::{ReadValue, price_read};

pub(super) const OPEN: Stamp = Stamp {
    meter: 17,
    epoch: 2,
    tick: 0,
};
const OPENING: u32 = 6;
const DEFER: u64 = 9;
const WRONG: u64 = 27;
const FEE: u64 = 2;
const DEADLINE: u16 = 4;
const INCREMENTS: [u32; 2] = [1, 3];
const MANY_WINDOWS: u16 = 3;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Arrival {
    OnTime,
    Missing,
    Late,
}

fn window(start: u16, cut: u16, end: u16) -> Window {
    Window {
        start: OPEN.with_tick(start),
        cut,
        end,
        max_per_tick: MAX_PER_TICK,
    }
}

// Equal joint weights for three feasible tariff splits and three delivery
// outcomes. Invoicing actions are fixed absolute bills, not guessed readings.
pub(super) fn quote(fee: u64) -> ReadValue {
    let costs = [3, 2, 1].map(|early| RATE[0] * early + RATE[1] * (4 - early));
    let mut table = [[0; 4]; 4];
    for (i, &bill) in costs.iter().enumerate() {
        let loss: [u64; 4] = std::array::from_fn(|j| {
            if j == 0 {
                DEFER
            } else if costs[j - 1] == bill {
                0
            } else {
                WRONG
            }
        });
        for row in [i + 1, 0, 0] {
            for (value, add) in table[row].iter_mut().zip(loss) {
                *value += add;
            }
        }
    }
    price_read(&table, (costs.len() * costs.len()) as u64, fee).unwrap()
}

#[derive(Debug, Eq, PartialEq)]
pub(super) struct Delivery {
    pub(super) accepted: bool,
    pub(super) attempt: usize,
    pub(super) request_bytes: usize,
    pub(super) reply_bytes: usize,
    pub(super) fees: u64,
    pub(super) result: Answers,
}

fn refine(
    window: Window,
    endpoints: [&Frame; 2],
    fee: u64,
    give: impl FnOnce([u8; REQUEST]) -> Option<(u16, Frame)>,
) -> Delivery {
    let [left, right] = endpoints.map(Frame::bytes);
    let result = window.solve(left, None, right).unwrap();
    let mut delivery = Delivery {
        accepted: false,
        attempt: 0,
        request_bytes: 0,
        reply_bytes: 0,
        fees: 0,
        result,
    };
    if exact(&delivery.result.invoice).is_some() || !quote(fee).buy {
        return delivery;
    }
    let request = window
        .start
        .with_tick(window.cut)
        .request(DEADLINE + window.start.tick);
    delivery.attempt = 1;
    delivery.request_bytes = request.len();
    delivery.fees = fee;
    if let Some((at, frame)) = give(request) {
        let bytes = frame.bytes();
        delivery.reply_bytes = bytes.len();
        if at <= DEADLINE + window.start.tick
            && let Some(result) = window.solve(left, Some(bytes), right)
        {
            delivery.accepted = true;
            delivery.result = result;
        }
    }
    delivery
}

pub(super) fn receive(start: u16, opening: u32, fee: u64, outcome: Arrival) -> Delivery {
    let window = window(start, start + 1, start + 2);
    let stamp = |tick| OPEN.with_tick(tick);
    let ends = [
        Frame::encode(stamp(window.start.tick), opening, false),
        Frame::encode(
            stamp(window.end),
            opening + INCREMENTS.iter().sum::<u32>(),
            false,
        ),
    ];
    refine(window, [&ends[0], &ends[1]], fee, |request| {
        assert_eq!(request, stamp(window.cut).request(start + DEADLINE));
        let at = match outcome {
            Arrival::OnTime => start + DEADLINE,
            Arrival::Late => start + DEADLINE + 1,
            Arrival::Missing => return None,
        };
        Some((
            at,
            Frame::encode(stamp(window.cut), opening + INCREMENTS[0], false),
        ))
    })
}

fn repeated(windows: u16) -> (usize, usize, u64) {
    // Both clients reuse an endpoint frame at an adjoining invoice. Each
    // paid boundary is a different historical stamp, not a cache miss twice.
    let mut full_start = Frame::encode(OPEN, OPENING, true);
    let mut full_bytes = full_start.bytes().len();
    let mut bytes = Frame::encode(OPEN, OPENING, false).bytes().len();
    let mut fees = 0;
    let mut opening = OPENING;
    for start in (0..2 * windows).step_by(2) {
        let got = receive(start, opening, FEE, Arrival::OnTime);
        let total: u32 = INCREMENTS.iter().sum();
        let invoice = INCREMENTS
            .into_iter()
            .zip(RATE)
            .map(|(wh, rate)| u64::from(wh) * rate)
            .sum();
        assert_eq!(exact(&got.result.invoice), Some(invoice));
        let middle = Frame::encode(OPEN.with_tick(start + 1), opening + INCREMENTS[0], true);
        opening += total;
        let full_end = Frame::encode(OPEN.with_tick(start + 2), opening, true);
        let direct = window(start, start + 1, start + 2)
            .solve(full_start.bytes(), Some(middle.bytes()), full_end.bytes())
            .unwrap();
        assert_eq!(exact(&direct.invoice), Some(invoice));
        full_bytes += middle.bytes().len() + full_end.bytes().len();
        full_start = full_end;
        let end = Frame::encode(OPEN.with_tick(start + 2), opening, false);
        bytes += end.bytes().len() + got.request_bytes + got.reply_bytes;
        fees += got.fees;
    }
    (full_bytes, bytes, fees)
}

pub(super) fn run() {
    let count = |tick, value, full| Frame::encode(OPEN.with_tick(tick), value, full);
    let left = count(0, OPENING, false);
    let right = count(2, OPENING + 4, false);
    let opened = window(0, 1, 2)
        .solve(left.bytes(), None, right.bytes())
        .unwrap();
    println!(
        "sealed endpoints ({}B): usage={:?} Wh, candidate invoice extrema={:?} money subunits",
        left.bytes().len() + right.bytes().len(),
        opened.usage,
        opened.invoice
    );
    let long = window(0, 2, 4);
    let bottom = count(0, OPENING, true);
    let end = count(4, OPENING + MODULUS as u32, true);
    let relative = long.solve(left.bytes(), None, end.bytes()).unwrap();
    let absolute = long.solve(bottom.bytes(), None, end.bytes()).unwrap();
    println!(
        "long gap: usage extrema with only absolute end {:?} Wh; both absolute ends {:?} Wh",
        relative.usage, absolute.usage
    );
    for (fee, outcome) in [
        (FEE, Arrival::OnTime),
        (FEE, Arrival::Missing),
        (FEE, Arrival::Late),
        (FEE + 1, Arrival::OnTime),
    ] {
        let offer = quote(fee);
        let result = receive(0, OPENING, fee, outcome);
        println!(
            "fee={fee} reply={outcome:?} quote={offer:?} attempt={} request={}B reply={}B paid={} accepted={} exact invoice={:?} money subunits",
            result.attempt,
            result.request_bytes,
            result.reply_bytes,
            result.fees,
            result.accepted,
            exact(&result.result.invoice)
        );
    }
    for requests in [1, MANY_WINDOWS] {
        let (full, boundary, fees) = repeated(requests);
        println!(
            "{requests} windows: full={full}B/0 reads, staged={boundary}B/{requests} reads/{fees} fee subunits"
        );
    }
}

#[cfg(test)]
pub(super) fn wire_costs(n: u16) -> (usize, usize, u64) {
    repeated(n)
}
