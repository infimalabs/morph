//! One source and one count unit, with explicit epoch, slot and span on wire.
use std::error::Error;

#[path = "meter_menu.rs"]
pub(super) mod menu;

const HEADER: usize = 5;
const TAGGED: usize = HEADER + 1;
const SHORT: usize = TAGGED + 8;
const WIDE: usize = TAGGED + 16;
const LIMIT_PER_SLOT: i128 = 4;
const EPOCH_SLOTS: usize = u16::MAX as usize + 1;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Address {
    epoch: u16,
    slot: u16,
    span: u8,
}

impl Address {
    fn encode(self) -> [u8; HEADER] {
        let [e0, e1] = self.epoch.to_le_bytes();
        let [s0, s1] = self.slot.to_le_bytes();
        [e0, e1, s0, s1, self.span]
    }

    fn decode([e0, e1, s0, s1, span]: [u8; HEADER]) -> Self {
        Self {
            epoch: u16::from_le_bytes([e0, e1]),
            slot: u16::from_le_bytes([s0, s1]),
            span,
        }
    }
}

struct Packet {
    bytes: [u8; WIDE],
    len: usize,
}

impl Packet {
    fn new(address: Address, value: Option<i128>) -> Self {
        let mut bytes = [0; WIDE];
        bytes[..HEADER].copy_from_slice(&address.encode());
        let len = match value {
            None => TAGGED,
            Some(v) => match i64::try_from(v) {
                Ok(word) => {
                    bytes[HEADER] = 1;
                    bytes[TAGGED..SHORT].copy_from_slice(&word.to_le_bytes());
                    SHORT
                }
                Err(_) => {
                    bytes[HEADER] = 2;
                    bytes[TAGGED..WIDE].copy_from_slice(&v.to_le_bytes());
                    WIDE
                }
            },
        };
        Self { bytes, len }
    }

    fn wire(&self) -> &[u8] {
        &self.bytes[..self.len]
    }
}

struct Source<'a> {
    epoch: u16,
    counts: &'a [Option<i64>],
}

impl Source<'_> {
    fn address(&self, slot: u16, span: u8) -> Address {
        Address {
            epoch: self.epoch,
            slot,
            span,
        }
    }

    fn measure(&self, address: Address) -> Option<Packet> {
        if address.epoch != self.epoch {
            return None;
        }
        let slot = usize::from(address.slot);
        let value = match address.span {
            1 => self.counts.get(slot)?.map(i128::from),
            2 if slot.is_multiple_of(2) => {
                let [a, b] = *self.counts.get(slot..)?.first_chunk()?;
                a.zip(b).map(|(a, b)| i128::from(a) + i128::from(b))
            }
            _ => return None,
        };
        Some(Packet::new(address, value))
    }

    fn reply(&self, request: [u8; HEADER], permitted: Address) -> Option<Packet> {
        let address = Address::decode(request);
        if address != permitted || address.span != 1 {
            return None;
        }
        self.measure(address)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Reading {
    Absent,
    Missing,
    Value(i128),
}

impl Reading {
    fn alarm(self, span: u8) -> Option<bool> {
        match self {
            Self::Absent | Self::Missing => None,
            Self::Value(value) => Some(value > LIMIT_PER_SLOT * i128::from(span)),
        }
    }
}

// Either component can be any i64 whose complement still fits i64.
fn fine_from_total(reading: Reading) -> Option<bool> {
    let Reading::Value(total) = reading else {
        return None;
    };
    let lo = (total - i128::from(i64::MAX)).max(i128::from(i64::MIN));
    let hi = (total - i128::from(i64::MIN)).min(i128::from(i64::MAX));
    if lo > LIMIT_PER_SLOT {
        Some(true)
    } else if hi <= LIMIT_PER_SLOT {
        Some(false)
    } else {
        None
    }
}

#[derive(Debug, PartialEq, Eq)]
enum Delivery {
    Accepted,
    WrongSlot,
    WrongScale,
    Stale,
    Late,
    Malformed,
}

struct Query {
    target: Address,
    deadline: u16,
    reading: Reading,
    sealed: bool,
}

impl Query {
    fn new(target: Address, deadline: u16) -> Self {
        Self {
            target,
            deadline,
            reading: Reading::Absent,
            sealed: false,
        }
    }

    fn receive(&mut self, wire: &[u8], arrival: u16) -> Delivery {
        if self.sealed || arrival > self.deadline {
            return Delivery::Late;
        }
        let Some((header, payload)) = wire.split_first_chunk::<HEADER>() else {
            return Delivery::Malformed;
        };
        let stamp = Address::decode(*header);
        if stamp.epoch != self.target.epoch {
            return Delivery::Stale;
        }
        if stamp.slot != self.target.slot {
            return Delivery::WrongSlot;
        }
        if stamp.span != self.target.span {
            return Delivery::WrongScale;
        }
        self.reading = match payload {
            [0] => Reading::Missing,
            [1, word @ ..] => match word.try_into() {
                Ok(word) => Reading::Value(i128::from(i64::from_le_bytes(word))),
                Err(_) => return Delivery::Malformed,
            },
            [2, word @ ..] if stamp.span == 2 => match word.try_into() {
                Ok(word) => {
                    let total = i128::from_le_bytes(word);
                    if !(2 * i128::from(i64::MIN)..=2 * i128::from(i64::MAX)).contains(&total) {
                        return Delivery::Malformed;
                    }
                    Reading::Value(total)
                }
                Err(_) => return Delivery::Malformed,
            },
            _ => return Delivery::Malformed,
        };
        Delivery::Accepted
    }

    fn issue(&mut self) -> Option<bool> {
        self.sealed = true;
        self.reading.alarm(self.target.span)
    }
}

#[derive(Default)]
struct Bill {
    native: usize,
    totals: usize,
    requests: usize,
    replies: usize,
}

fn replay(epoch: u16, counts: &[Option<i64>]) -> Bill {
    let source = Source { epoch, counts };
    let mut bill = Bill::default();
    for (index, pair) in counts.chunks(2).enumerate() {
        let start = u16::try_from(2 * index).unwrap();
        let target = source.address(start + u16::from(pair.len() == 2), 1);
        let mut coarse = Query::new(source.address(start, 2), 2);
        let mut fine = Query::new(target, 2);
        let mut full = Query::new(target, 2);
        if let Some(packet) = source.measure(coarse.target) {
            bill.totals += packet.wire().len();
            coarse.receive(packet.wire(), 1);
        }
        // These full-native receipts are a separate arm, never used to request
        // or decide in the totals-plus-fine arm.
        for offset in 0..u16::try_from(pair.len()).unwrap() {
            let address = source.address(start + offset, 1);
            let packet = source.measure(address).unwrap();
            bill.native += packet.wire().len();
            if address == target {
                full.receive(packet.wire(), 1);
            }
        }
        let pair_alarm = coarse.issue();
        let totals_only = fine_from_total(coarse.reading);
        if totals_only.is_none() {
            let request = target.encode();
            bill.requests += request.len();
            if let Some(packet) = source.reply(request, target) {
                bill.replies += packet.wire().len();
                fine.receive(packet.wire(), 2);
            }
        }
        let fine_alarm = totals_only.or_else(|| fine.issue());
        let native_alarm = full.issue();
        println!(
            "epoch={epoch} pair_start={start} total={:?} pair_alarm={pair_alarm:?} target={} totals_only={totals_only:?} fine={:?} fine_alarm={fine_alarm:?} native_alarm={native_alarm:?}",
            coarse.reading, target.slot, fine.reading,
        );
    }
    bill
}

fn print_bill(epoch: u16, counts: &[Option<i64>]) {
    let bill = replay(epoch, counts);
    println!(
        "epoch={epoch} wire_bytes native={} totals={} targeted={} (requests={} replies={})",
        bill.native,
        bill.totals,
        bill.totals + bill.requests + bill.replies,
        bill.requests,
        bill.replies,
    );
}

pub(super) fn run(args: &[String]) -> Result<(), Box<dyn Error>> {
    match args {
        [] => {
            for epoch in 0..3 {
                let counts = std::array::from_fn::<_, 4, _>(|slot| {
                    Some(if epoch == 1 {
                        3
                    } else {
                        1 + 4 * i64::from(slot % 2 == 1)
                    })
                });
                print_bill(epoch, &counts);
            }
        }
        [file] => print_bill(0, &super::read_counts_up_to(file, EPOCH_SLOTS)?),
        _ => return Err("usage: session --meter [FILE] (one i64 count or ? per slot)".into()),
    }
    Ok(())
}

#[cfg(test)]
#[path = "meter_wire_tests.rs"]
mod tests;
