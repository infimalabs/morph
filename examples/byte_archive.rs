//! Match exact record requests after tightening a shared resident byte limit.

#[path = "byte_archive/store.rs"]
mod store;
use store::{Bill, POLICIES, Policy, Reader, Reply, Request};

// Full source belongs to the driver and scorer. The reader sees just the
// delivered arrivals, never later records or the held-out request list.
const SOURCE: [(u8, &[u8]); 10] = [
    (0, b"dup"),
    (1, b"dup"),
    (0, b"aaaaaa"),
    (0, b"cccc"),
    (1, b"quiet"),
    (1, b"ok"),
    (1, b""),
    (0, b"burst"),
    (0, b"last"),
    (0, b"final!"),
];
const OPEN: u8 = 100;
const TIGHT: u8 = 69;
const RELAXED: u8 = 79;
const FLOOR: u8 = 59;
const READ_LIMIT: usize = 9;
const HOT_DELAY: u8 = 1;
const COLD_DELAY: u8 = 3;
const REQUEST_SPACING: u8 = 5;
const WARM: [u8; 4] = [4, 8, 5, 9];
const CHANGED: [u8; 6] = [1, 7, 0, 6, 17, 9];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Verdict {
    OnTime,
    Late,
    Stale,
    Wrong,
    Unavailable,
}

fn judge(request: Request, current: u8, at: u8, reply: Option<Reply<'_>>) -> Verdict {
    let Some(reply) = reply else {
        return Verdict::Unavailable;
    };
    if reply.generation != current || reply.generation != request.generation {
        return Verdict::Stale;
    }
    if reply.id != request.id
        || !SOURCE
            .get(usize::from(request.id))
            .is_some_and(|&(_, expected)| !expected.is_empty() && reply.bytes == expected)
    {
        return Verdict::Wrong;
    }
    if at > request.due {
        Verdict::Late
    } else {
        Verdict::OnTime
    }
}

fn arrive(reader: &mut Reader, cold: &mut Vec<u8>, rows: &[(u8, &[u8])]) {
    for &(stream, bytes) in rows {
        reader.admit(cold, stream, bytes).unwrap();
    }
}

fn setup(policy: Policy) -> (Reader, Vec<u8>) {
    let mut reader = Reader::open(OPEN);
    let mut cold = Vec::new();
    arrive(&mut reader, &mut cold, &SOURCE);
    reader.set_cap(TIGHT, policy).unwrap();
    (reader, cold)
}

fn request(id: u8, generation: u8, due: u8) -> Request {
    Request {
        id,
        generation,
        due,
        limit: READ_LIMIT,
    }
}

fn replay(reader: &mut Reader, cold: &[u8], ids: &[u8]) -> Vec<Verdict> {
    ids.iter()
        .enumerate()
        .map(|(i, &id)| {
            let issued = u8::try_from(i).unwrap() * REQUEST_SPACING;
            let req = request(id, reader.generation(), issued + HOT_DELAY);
            let reply = reader.lookup(cold, req);
            let at = issued
                + if reply.is_some_and(|r| r.cold) {
                    COLD_DELAY
                } else {
                    HOT_DELAY
                };
            let verdict = judge(req, req.generation, at, reply);
            reader.bill.misses += usize::from(verdict != Verdict::OnTime);
            verdict
        })
        .collect()
}

fn handoff() -> (usize, usize, usize) {
    let mut reader = Reader::open(OPEN);
    let mut cold = Vec::new();
    arrive(&mut reader, &mut cold, &SOURCE[..7]);
    let next = SOURCE[7];
    const SETTLED: u8 = 50;
    reader.set_cap(SETTLED, Policy::Direct).unwrap();
    let before = reader.used();
    let peak = reader.admit(&mut cold, next.0, next.1).unwrap_err();
    assert_eq!(reader.used(), before);
    reader
        .set_cap(peak.try_into().unwrap(), Policy::Direct)
        .unwrap();
    assert_eq!(reader.admit(&mut cold, next.0, next.1), Ok(peak));
    reader.set_cap(SETTLED, Policy::Direct).unwrap();
    (before, reader.used(), peak)
}

fn main() {
    let (before, after, peak) = handoff();
    println!("handoff hot bytes: {before} -> {after}, peak {peak}; final floor {FLOOR}");
    for policy in POLICIES {
        let (mut reader, cold) = setup(policy);
        let retained = reader.used();
        let prepare = reader.bill;
        let generation = reader.generation();
        reader = Reader::restart(reader.save());
        assert_eq!(reader.generation(), generation);
        reader.set_cap(RELAXED, policy).unwrap();
        print!("{policy:?}: hot {retained}, cold {}, prepare ", cold.len());
        print_bill(prepare);
        print!("  restart and relax: ");
        print_bill(reader.bill);
        for (name, ids) in [("warm", WARM.as_slice()), ("changed", CHANGED.as_slice())] {
            reader.bill = Bill::default();
            let answers = replay(&mut reader, &cold, ids);
            print!("  {name} {answers:?}: ");
            print_bill(reader.bill);
        }
    }

    let (reader, cold) = setup(Policy::Direct);
    let mut reader = Reader::restart(reader.save());
    let req = request(1, reader.generation(), COLD_DELAY);
    let reply = reader.begin_cold(&cold, req);
    reader.set_cap(RELAXED, Policy::Direct).unwrap();
    let answer = judge(req, reader.generation(), COLD_DELAY, reply);
    reader.bill.misses += usize::from(answer != Verdict::OnTime);
    print!("delayed across cap change: {answer:?}, ");
    print_bill(reader.bill);
}

fn print_bill(bill: Bill) {
    println!(
        "read {} (cold {}), copied {}, written {}, requests {}, misses {}",
        bill.read, bill.cold_read, bill.copied, bill.written, bill.requests, bill.misses
    );
}

#[cfg(test)]
#[path = "byte_archive/tests.rs"]
mod tests;
