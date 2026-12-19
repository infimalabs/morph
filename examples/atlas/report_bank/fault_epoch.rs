//! A frozen old reading and a later check of a different, known-zero window.
use super::*;

#[cfg(test)]
#[path = "fault_epoch_tests.rs"]
mod tests;

const OLD: Span = (0, 2);
const ZERO: Span = (2, 3);
const EXTRA: usize = 2;
const CHECK: usize = 3;
const DIRECT: usize = 4;
const A: u8 = 0;
const SOURCES: [Option<u8>; 4] = [None, Some(A), Some(1), Some(2)];
const LIMIT: u8 = 1;

fn fixture() -> Meter {
    let mut meter = Meter::independent();
    for (id, (span, fee, source)) in [
        (OLD, 2, A),
        (OLD, 2, 1),
        (OLD, 11, 2),
        (ZERO, 1, A),
        (OLD, TRUSTED_FEE, TRUSTED),
    ]
    .into_iter()
    .enumerate()
    {
        meter.offers[id] = Offer {
            span,
            fee,
            epoch: EPOCH,
            sealed: if id == CHECK { ISSUE + 1 } else { ISSUE },
            arrival: if id == CHECK { DEADLINE } else { ISSUE },
            allowed: true,
        };
        meter.source[id] = source;
    }
    meter
}

fn cells(pulse: u8) -> Cells {
    [0, i64::from(pulse), 0, 0, 0]
}

// Two totals per omission hypothesis. Preserve the join key rather than
// keeping the independent sets of totals and suspect sources.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Evidence(u8);

const STAMP: [u8; 4] = [METER, EPOCH, OLD.0 as u8, OLD.1 as u8];
type Record = [u8; 5];

impl Evidence {
    fn seal(meter: &Meter, frames: &[Frame]) -> Self {
        let admitted: [Option<Packet>; EXTRA + 1] =
            std::array::from_fn(|i| meter.admit(i, ISSUE, *frames.get(i)?));
        let mut pairs = 0;
        for total in 0..=1 {
            let Some(forced) = meter.forced(admitted.iter().flatten().copied(), &cells(total))
            else {
                continue;
            };
            for (row, omit) in SOURCES.into_iter().enumerate() {
                if forced & !omit.map_or(0, |source| 1 << source) == 0 {
                    pairs |= 1 << (2 * row + usize::from(total));
                }
            }
        }
        Self(pairs)
    }

    fn pack(self) -> Record {
        let [meter, epoch, start, stop] = STAMP;
        [meter, epoch, start, stop, self.0]
    }

    fn restore([meter, epoch, start, stop, pairs]: Record) -> Option<Self> {
        ([meter, epoch, start, stop] == STAMP).then_some(Self(pairs))
    }

    fn totals(self) -> u16 {
        (0..4).fold(0, |totals, row| {
            totals | u16::from((self.0 >> (2 * row)) & 3)
        })
    }

    fn check(self, meter: &Meter, receipt: Check) -> Self {
        if receipt.verified
            && meter
                .admit(CHECK, receipt.arrival, receipt.frame)
                .is_some_and(|p| p.arrival >= meter.offers[CHECK].sealed && p.total != 0)
        {
            // A known-zero calibration can lie only under omission A.
            return Self(self.0 & (3 << 2));
        }
        self
    }
}

#[derive(Clone, Copy)]
struct Check {
    frame: Frame,
    arrival: u8,
    verified: bool,
}

#[derive(Clone, Copy, Debug)]
enum Route {
    Carry,
    Raw,
    Extra,
    Trusted,
    Hold,
}

struct Offers {
    old: [Frame; EXTRA + 1],
    check: Check,
    trusted: Option<Frame>,
}

#[derive(Debug, PartialEq, Eq)]
struct Settlement {
    decision: Decision,
    fee: u32,
    bytes: usize,
    drain: u8,
    checked: bool,
}

impl Settlement {
    fn bill(&self, hold: u32) -> u32 {
        self.fee
            + self.bytes as u32
            + if matches!(self.decision, Decision::Hold | Decision::Inconsistent) {
                hold
            } else {
                0
            }
    }
}

fn replay(meter: &Meter, offers: &Offers, route: Route, limit: u8) -> Settlement {
    // Old acquisition rights expire after ISSUE. Only the sealed archive
    // transfer and the younger check are available when the tariff is set.
    let mut bill = Settlement {
        decision: Decision::Hold,
        fee: 0,
        bytes: 0,
        drain: ISSUE,
        checked: false,
    };
    let count = match route {
        Route::Hold => return bill,
        Route::Trusted => {
            if let Some(frame) = offers.trusted {
                bill.fee += meter.offers[DIRECT].fee;
                bill.bytes += frame.len();
                if let Some(packet) = meter.admit(DIRECT, ISSUE, frame) {
                    bill.decision = decide(1 << packet.total, limit);
                }
            }
            return bill;
        }
        Route::Extra => EXTRA + 1,
        Route::Carry | Route::Raw => EXTRA,
    };
    let frames = &offers.old[..count];
    bill.fee += meter.offers[..count].iter().map(|o| o.fee).sum::<u32>();
    let mut evidence = if matches!(route, Route::Raw) {
        bill.bytes += std::mem::size_of_val(frames);
        Evidence::seal(meter, frames)
    } else {
        let record = Evidence::seal(meter, frames).pack();
        bill.bytes += record.len();
        Evidence::restore(record).unwrap()
    };
    // Decide only after buying the check, not from its availability or true value.
    if matches!(decide(evidence.totals(), limit), Decision::Hold) && !matches!(route, Route::Extra)
    {
        bill.checked = true;
        bill.fee += meter.offers[CHECK].fee;
        bill.bytes += offers.check.frame.len();
        bill.drain = offers.check.arrival.max(bill.drain);
        evidence = evidence.check(meter, offers.check);
    }
    bill.decision = decide(evidence.totals(), limit);
    bill
}

fn disputed(meter: &Meter, pulse: u8) -> Offers {
    let cells = cells(pulse);
    let mut old = std::array::from_fn(|i| meter.frame(i, &cells));
    old[0][6] = 1 - pulse;
    let mut check = meter.frame(CHECK, &cells);
    check[6] = 1;
    Offers {
        old,
        check: Check {
            frame: check,
            arrival: meter.offers[CHECK].arrival,
            verified: true,
        },
        trusted: Some(meter.frame(DIRECT, &cells)),
    }
}

pub(super) fn demo() {
    let meter = fixture();
    println!(
        "\nMeter fault epoch {EPOCH}: old access ends at {ISSUE}, new tariff cutoff {DEADLINE}"
    );
    for pulse in 0..=1 {
        let mut offers = disputed(&meter, pulse);
        let evidence = Evidence::seal(&meter, &offers.old[..EXTRA]);
        println!(
            "old reports {:?}, exact bill held at totals {:#04b}, archive record {:?}, check A={}",
            [offers.old[0][6], offers.old[1][6]],
            evidence.totals(),
            evidence.pack(),
            offers.check.frame[6]
        );
        for route in [
            Route::Carry,
            Route::Raw,
            Route::Extra,
            Route::Trusted,
            Route::Hold,
        ] {
            let paid = replay(&meter, &offers, route, LIMIT);
            println!(
                "  {route:?}: {paid:?}; total at hold cost 22: {}",
                paid.bill(22)
            );
        }
        offers.check.arrival = DEADLINE + 1;
        let late = replay(&meter, &offers, Route::Carry, LIMIT);
        println!(
            "  late check: {late:?}; total at hold cost 22: {}",
            late.bill(22)
        );
    }
}
