//! Each intact serial frame publishes all its receipts at its closing byte.
use super::*;

#[cfg(test)]
#[path = "receipt_wire_tests.rs"]
mod tests;

const HEADER: u8 = 0xD1;
const SEAL: u8 = 0xD2;
const REPORTS: usize = 3;
const DIRECT: usize = REPORTS;
const STAGED_BYTES: usize = REPORTS * (3 + std::mem::size_of::<Frame>());

fn size(count: usize) -> usize {
    3 + count * std::mem::size_of::<Frame>()
}

fn fixture(shared: bool) -> Meter {
    let mut meter = Meter::independent();
    for offer in &mut meter.offers[..REPORTS] {
        offer.span = (2, 3);
        offer.fee = 2;
        offer.sealed = ISSUE;
    }
    if shared {
        meter.source[1] = meter.source[0];
    }
    meter.offers[DIRECT].span = QUERY;
    meter.offers[DIRECT].fee = TRUSTED_FEE;
    meter.offers[DIRECT].sealed = ISSUE;
    meter.source[DIRECT] = TRUSTED;
    meter
}

#[derive(Clone, Copy, Debug)]
enum Schedule {
    Bundle,
    PairThenOne,
    Staged,
    Trusted,
    Hold,
}

struct Tape {
    reports: [Frame; REPORTS],
    trusted: Option<Frame>,
}

#[derive(Debug)]
struct Stream {
    cutoff: usize,         // bytes that can arrive at one byte per tick
    outage: Option<usize>, // unknown until the link reports termination
    wire: Vec<u8>,
    fee: u32,
    attempts: usize,
}

impl Stream {
    fn new(cutoff: usize, outage: Option<usize>) -> Self {
        Self {
            cutoff,
            outage,
            wire: Vec::with_capacity(STAGED_BYTES),
            fee: 0,
            attempts: 0,
        }
    }

    fn fetch(&mut self, meter: &Meter, first: usize, frames: &[Frame]) -> &[u8] {
        let offers = &meter.offers[first..first + frames.len()];
        assert!(offers.iter().all(|o| o.allowed && o.sealed <= ISSUE));
        self.attempts += offers.len();
        self.fee += offers.iter().map(|o| o.fee).sum::<u32>();
        let start = self.wire.len();
        for byte in [HEADER, frames.len() as u8]
            .into_iter()
            .chain(frames.iter().flatten().copied())
            .chain([SEAL])
        {
            if self.outage == Some(self.wire.len()) {
                break;
            }
            self.wire.push(byte);
        }
        &self.wire[start..self.wire.len().min(self.cutoff)]
    }

    fn can_stage(&self, count: usize) -> bool {
        self.wire.len() + size(count) <= self.cutoff
    }
}

fn receive<F: FnMut(Packet)>(
    meter: &Meter,
    bytes: &[u8],
    first: usize,
    count: usize,
    start: usize,
    cutoff: usize,
    mut publish: F,
) -> usize {
    // This is a trusted record boundary, not a checksum: only report values
    // may be substituted. Partial bytes never reach the tariff receiver.
    if bytes.len() != size(count)
        || bytes[0..2] != [HEADER, count as u8]
        || bytes.last() != Some(&SEAL)
    {
        return 0;
    }
    let arrival = ISSUE + (start + bytes.len()) as u8;
    let mut admitted = 0;
    for (i, body) in bytes[2..bytes.len() - 1]
        .chunks_exact(std::mem::size_of::<Frame>())
        .enumerate()
    {
        if let Some(packet) = meter.admit_by(
            first + i,
            arrival,
            body.try_into().unwrap(),
            ISSUE + cutoff as u8,
        ) {
            admitted += 1;
            publish(packet);
        }
    }
    admitted
}

fn order<F: FnMut(Packet)>(
    stream: &mut Stream,
    meter: &Meter,
    first: usize,
    frames: &[Frame],
    publish: F,
) -> usize {
    let start = stream.wire.len();
    let cutoff = stream.cutoff;
    let bytes = stream.fetch(meter, first, frames);
    receive(meter, bytes, first, frames.len(), start, cutoff, publish)
}

#[derive(Debug)]
struct Bill {
    stream: Stream,
    action: Decision,
    admitted: usize,
    settled: usize,
}

impl Bill {
    fn total(&self, hold: u32) -> u32 {
        self.stream.fee
            + self.stream.wire.len() as u32
            + if matches!(self.action, Decision::Hold | Decision::Inconsistent) {
                hold
            } else {
                0
            }
    }
}

fn run(
    meter: &Meter,
    tape: &Tape,
    schedule: Schedule,
    cutoff: usize,
    outage: Option<usize>,
) -> Bill {
    let mut stream = Stream::new(cutoff, outage);
    let mut packets = Vec::with_capacity(REPORTS);
    let mut action = Decision::Hold;
    match schedule {
        Schedule::Hold => {}
        Schedule::Trusted => {
            if let Some(frame) = tape.trusted {
                order(&mut stream, meter, DIRECT, &[frame], |p| packets.push(p));
                if let [p] = packets.as_slice() {
                    action = decide(1 << p.total, LIMIT);
                }
            }
        }
        Schedule::Bundle => {
            order(&mut stream, meter, 0, &tape.reports, |p| packets.push(p));
            action = decide(meter.totals(&packets), LIMIT);
        }
        Schedule::Staged | Schedule::PairThenOne => {
            let batches: &[usize] = if matches!(schedule, Schedule::Staged) {
                &[1, 1, 1]
            } else {
                &[2, 1]
            };
            let mut first = 0;
            for &count in batches {
                if !stream.can_stage(count)
                    || order(
                        &mut stream,
                        meter,
                        first,
                        &tape.reports[first..first + count],
                        |p| packets.push(p),
                    ) == 0
                {
                    break;
                }
                action = decide(meter.totals(&packets), LIMIT);
                if action != Decision::Hold {
                    break;
                }
                first += count;
            }
        }
    }
    let settled = if matches!(action, Decision::Hold) {
        cutoff
    } else {
        stream.wire.len().min(cutoff)
    };
    Bill {
        stream,
        action,
        admitted: packets.len(),
        settled,
    }
}

fn tape(meter: &Meter, pulse: i64) -> Tape {
    let cells = [0, 7, pulse, 0, 0];
    Tape {
        reports: std::array::from_fn(|i| meter.frame(i, &cells)),
        trusted: Some(meter.frame(DIRECT, &cells)),
    }
}

fn show(meter: &Meter, tape: &Tape, cutoff: usize, outage: Option<usize>) {
    for schedule in [
        Schedule::Staged,
        Schedule::PairThenOne,
        Schedule::Bundle,
        Schedule::Trusted,
        Schedule::Hold,
    ] {
        let bill = run(meter, tape, schedule, cutoff, outage);
        println!(
            "  {schedule:?}: {:?}, admitted={}, attempts={}, fee={}, settle={} drain={} bytes={} total={} wire={:02X?}",
            bill.action,
            bill.admitted,
            bill.stream.attempts,
            bill.stream.fee,
            ISSUE as usize + bill.settled,
            ISSUE as usize + bill.stream.wire.len(),
            bill.stream.wire.len(),
            bill.total(25),
            bill.stream.wire
        );
    }
}

pub(super) fn demo() {
    let meter = fixture(false);
    let mut tape = tape(&meter, 2);
    println!("\nTariff serial frames, one byte per tick, transport closes at each frame seal");
    println!("clean, twenty bytes before cutoff");
    show(&meter, &tape, 20, None);
    tape.reports[0][6] = 0;
    for (label, cutoff, outage) in [
        ("dispute", 24, None),
        ("room to drain", 30, None),
        ("truncated third", 30, Some(23)),
    ] {
        println!("{label}, cutoff after {cutoff} bytes");
        show(&meter, &tape, cutoff, outage);
    }
    println!("truncated opening frame, thirty bytes permitted");
    show(&meter, &tape, 30, Some(9));
}
