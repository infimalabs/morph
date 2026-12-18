//! Only an admitted lock (or the public preview) can change an opening grant.
use super::{Receiver, Sender};
use std::error::Error;

#[path = "reservation_tape.rs"]
mod tape;
#[cfg(test)]
#[path = "reservation_tests.rs"]
mod tests;

const STAMP: usize = size_of::<u32>();
const SINGLE: usize = STAMP + 2; // block index and lock
const HALF_PRICE: usize = 128;
const UNDELIVERED: usize = 16;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Purchase {
    Skip,
    Compact,
    Full,
    Separate,
}

struct Schedule {
    epoch: u32,
    preview: usize,
    chunk: usize,
    allowance: usize,
    blocks: Vec<Block>,
}

struct Block {
    issue: usize,
    distance: usize,
}

struct Tape {
    public: Schedule,
    locks: Vec<bool>, // true means only A can take the last turn
    bulk: Vec<u8>,
}

impl Schedule {
    fn selected(&self, purchase: Purchase) -> impl Iterator<Item = usize> + '_ {
        self.blocks
            .iter()
            .enumerate()
            .filter_map(move |(i, block)| {
                (purchase == Purchase::Full || block.distance > self.preview).then_some(i)
            })
    }
}

fn pack(plan: &Schedule, locks: &[bool], purchase: Purchase) -> Vec<u8> {
    let mut bytes = Vec::new();
    if purchase == Purchase::Skip {
        return bytes;
    }
    for (bit, i) in plan.selected(purchase).enumerate() {
        if bit == 0 || purchase == Purchase::Separate {
            bytes.extend(plan.epoch.to_le_bytes());
        }
        if purchase == Purchase::Separate {
            bytes.extend([i as u8, u8::from(locks[i])]);
        } else {
            if bit % 8 == 0 {
                bytes.push(0);
            }
            bytes[STAMP + bit / 8] |= u8::from(locks[i]) << (bit % 8);
        }
    }
    bytes
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Notice {
    at: usize,
    lock: bool,
}

// The epoch binds block order, preview and the agreed format. A stale or
// duplicate record cannot replace a receipt or move its arrival earlier.
fn admit(
    plan: &Schedule,
    purchase: Purchase,
    record: &[u8],
    at: usize,
    inbox: &mut [Option<Notice>],
) {
    let Some(body) = record.strip_prefix(&plan.epoch.to_le_bytes()[..]) else {
        return;
    };
    if purchase == Purchase::Separate {
        if let &[i, lock @ 0..=1] = body
            && let Some(slot) = inbox.get_mut(usize::from(i))
        {
            slot.get_or_insert(Notice {
                at,
                lock: lock == 1,
            });
        }
    } else if body.len() == plan.selected(purchase).count().div_ceil(8) {
        for (bit, i) in plan.selected(purchase).enumerate() {
            inbox[i].get_or_insert(Notice {
                at,
                lock: body[bit / 8] & (1 << (bit % 8)) != 0,
            });
        }
    }
}

#[derive(Default, Debug, PartialEq, Eq)]
struct Link {
    wire: [usize; 2],
    bulk_finish: usize,
    backlog: [usize; 2],
    inbox: Vec<Option<Notice>>,
}

fn deliver(
    plan: &Schedule,
    bulk: &[u8],
    purchase: Purchase,
    bytes: &[u8],
    restart: Option<usize>,
    mut observe: impl FnMut(&[u8]),
) -> Result<Link, &'static str> {
    let record = if purchase == Purchase::Separate {
        SINGLE
    } else {
        bytes.len()
    };
    let mut tx = Sender::new([bulk, bytes], plan.chunk, plan.allowance, true)?;
    let mut rx = Receiver::default();
    let mut link = Link {
        inbox: vec![None; plan.blocks.len()],
        ..Link::default()
    };
    let mut frame = Vec::with_capacity(tx.bound);
    let mut start = 0;
    // Seal one individual notice at a time, without resetting stream offsets
    // or buying a fresh credit balance at each boundary.
    while tx.confirmed != [bulk.len(), bytes.len()] {
        let end = (start + record).min(bytes.len());
        tx.input[1] = &bytes[..end];
        frame.clear();
        if tx.remaining < tx.bound {
            link.backlog = [bulk.len() - tx.confirmed[0], bytes.len() - tx.confirmed[1]];
            break;
        }
        let id = tx.send(&mut frame)?.ok_or("empty send")?;
        observe(&frame);
        link.wire[id] += frame.len();
        let receipt = rx.receive(&mut frame.as_slice())?;
        if !tx.confirm(receipt) {
            return Err("receipt out of order");
        }
        let at = plan.allowance - tx.remaining;
        if id == 0 {
            link.bulk_finish = at;
        } else if receipt.through == end {
            admit(plan, purchase, &rx.0[1][start..end], at, &mut link.inbox);
            start = end;
        }
        if restart == Some(at) {
            // A confirmed frame can still be only part of a message. Retain
            // both received prefixes, original arrivals and scheduling debt.
            let mut resumed = Sender::new([bulk, bytes], plan.chunk, tx.remaining, true)?;
            resumed.confirmed = rx.0.each_ref().map(Vec::len);
            resumed.sharing.set(tx.sharing.owed());
            tx = resumed;
        }
    }
    Ok(link)
}

#[derive(Default, Debug, PartialEq, Eq)]
struct Service {
    paid: [usize; 2],
    balance: isize, // A paid minus A due, in half-turns; B has the opposite
    peak: usize,
}

impl Service {
    fn turn(&mut self, a: bool, due_a: isize) {
        self.paid[usize::from(!a)] += 1;
        self.balance += 2 * isize::from(a) - due_a;
        self.peak = self.peak.max(self.balance.unsigned_abs());
    }

    fn open(&mut self, known: Option<bool>) -> bool {
        let a = known.map_or(self.balance < 0, |last_a| !last_a);
        self.turn(a, 1);
        a
    }
}

fn dispatch(
    tape: &Tape,
    link: &Link,
    mut report: impl FnMut(usize, Option<bool>, bool, &Service),
) -> Service {
    let mut service = Service::default();
    for (i, block) in tape.public.blocks.iter().enumerate() {
        // The host announces the final lock at issue only within preview.
        // Neither partial records nor the link clock enter Service::open.
        let known = if block.distance <= tape.public.preview {
            Some(tape.locks[i])
        } else {
            link.inbox[i]
                .filter(|r| r.at <= block.issue)
                .map(|r| r.lock)
        };
        let first = service.open(known);
        for _ in 1..block.distance {
            service.turn(true, 2);
        }
        service.turn(tape.locks[i], 1);
        report(i, known, first, &service);
    }
    service
}

fn bill(link: &Link, baseline: &Link, peak: usize) -> usize {
    link.wire.iter().sum::<usize>()
        + link.bulk_finish.saturating_sub(baseline.bulk_finish)
        + UNDELIVERED * link.backlog[0]
        + HALF_PRICE * peak
}

fn compare(tape: &Tape) -> Result<(), &'static str> {
    let plan = &tape.public;
    let skip = deliver(plan, &tape.bulk, Purchase::Skip, &[], None, |_| {})?;
    println!(
        "epoch={} preview={} chunk={} budget={} fees: wire=1 bulk-delay=1 missing-bulk={UNDELIVERED} half-turn-peak={HALF_PRICE}",
        plan.epoch, plan.preview, plan.chunk, plan.allowance
    );
    for purchase in [
        Purchase::Skip,
        Purchase::Compact,
        Purchase::Full,
        Purchase::Separate,
    ] {
        let bytes = pack(plan, &tape.locks, purchase);
        let sent;
        let link = if purchase == Purchase::Skip {
            &skip
        } else {
            sent = deliver(plan, &tape.bulk, purchase, &bytes, None, |_| {})?;
            &sent
        };
        println!("{purchase:?}: block issue receipt known first last paid[A,B] balance/half");
        let name = |a| if a { 'A' } else { 'B' };
        let service = dispatch(tape, link, |i, known, first, s| {
            println!(
                "  {i} {} {:?} {} {} {} {:?} {}",
                plan.blocks[i].issue,
                link.inbox[i].map(|r| r.at),
                known.map_or('-', name),
                name(first),
                name(tape.locks[i]),
                s.paid,
                s.balance
            );
        });
        println!(
            "{purchase:?}: wire[bulk,advice]={:?} bulk_last={} delay={} unsent={:?} peak={}/2 bill={}",
            link.wire,
            link.bulk_finish,
            link.bulk_finish.saturating_sub(skip.bulk_finish),
            link.backlog,
            service.peak,
            bill(link, &skip, service.peak)
        );
    }
    Ok(())
}

pub(in super::super) fn run(args: &[String]) -> Result<(), Box<dyn Error>> {
    match args {
        [] => {
            for first in [26, 31] {
                compare(&tape::demo(first))?;
            }
        }
        [file] => {
            let input = if file == "-" {
                std::io::read_to_string(std::io::stdin())?
            } else {
                std::fs::read_to_string(file)?
            };
            compare(&tape::parse(&input)?)?;
        }
        _ => return Err("expected reservations [FILE|-]".into()),
    }
    Ok(())
}
