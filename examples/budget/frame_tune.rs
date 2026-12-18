//! Pay the actual wire bill; choose the next ceiling from settled receipts.
use super::{END, ESC, HEADER, Receiver, Sender, frame_bound};
use std::error::Error;

#[path = "frame_tape.rs"]
mod input;
use input::{STREAMS, Tape};

const MENU: [usize; 3] = [2, 4, 6];
const SMALL: usize = 0;
const LARGE: usize = MENU.len() - 1;
const WAIT_LIMIT: usize = 14;
const LINK_CAP: usize = 18;
const TIGHT_CAP: usize = 14;
const MISS: usize = 12;

#[derive(Clone, Copy, Debug)]
enum Policy {
    Fixed(usize),
    Last,
    Tuned { ratio: bool, wait: bool },
}

const TUNED: Policy = Policy::Tuned {
    ratio: true,
    wait: true,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Reason {
    Fixed,
    Quiet,
    Expansion,
    Wait,
}

#[derive(Clone, Copy, Default)]
struct Reading {
    extra: usize,
    payload: usize,
}

fn intent(
    policy: Policy,
    last: usize,
    eligible: [usize; STREAMS],
    ages: [usize; STREAMS],
    readings: [Reading; STREAMS],
    work: &mut usize,
) -> (usize, Reason) {
    if let Policy::Fixed(n) = policy {
        return (n, Reason::Fixed);
    }
    let pressure = matches!(policy, Policy::Tuned { wait: true, .. }) && {
        *work += STREAMS;
        eligible.iter().all(|&n| n > 0) && ages.into_iter().max().unwrap() >= WAIT_LIMIT
    };
    let expanding = matches!(policy, Policy::Last | Policy::Tuned { ratio: true, .. }) && {
        *work += STREAMS;
        readings
            .iter()
            .zip(eligible)
            .any(|(r, n)| n != 0 && r.payload != 0 && r.extra >= r.payload.div_ceil(2))
    };
    let (aim, reason) = if pressure {
        (SMALL, Reason::Wait)
    } else if expanding {
        (SMALL, Reason::Expansion)
    } else {
        (LARGE, Reason::Quiet)
    };
    let wanted = if matches!(policy, Policy::Last) || last == aim {
        aim
    } else if last < aim {
        last + 1
    } else {
        last - 1
    };
    (wanted, reason)
}

#[derive(Default, Debug, PartialEq, Eq)]
struct Bill {
    wire: [usize; STREAMS],
    inspected: usize,
    wait: u64,
    training: u64,
    moves: usize,
    work: usize,
    timely: usize,
    late: usize,
    unavailable: usize,
}

impl Bill {
    fn total(&self) -> u64 {
        self.training
            + self.wait
            + (self.wire.iter().sum::<usize>()
                + self.inspected
                + self.moves
                + self.work
                + MISS * (self.late + self.unavailable)) as u64
    }
}

#[derive(Debug, PartialEq, Eq)]
struct Frame {
    issued: usize,
    arrived: usize,
    id: usize,
    start: usize,
    through: usize,
    reserved: usize,
    octets: usize,
    wanted: usize,
    ceiling: usize,
    reason: Reason,
}

#[derive(Debug, PartialEq, Eq)]
struct Replay {
    bill: Bill,
    received: [Vec<u8>; STREAMS],
    frames: Vec<Frame>,
}

fn encoder_overhead(offset: usize) -> usize {
    HEADER
        + 1
        + (offset as u16)
            .to_le_bytes()
            .into_iter()
            .filter(|b| matches!(*b, ESC | END))
            .count()
}

fn resume<'a>(
    old: Sender<'a>,
    receiver: &mut Receiver,
    input: [&'a [u8]; STREAMS],
    cap: usize,
) -> Result<Sender<'a>, &'static str> {
    assert!(old.pending.is_none());
    let mut restored = Sender::new(input, MENU[LARGE], cap, true)?;
    restored.confirmed = old.confirmed;
    restored.sharing.set(old.sharing.owed());
    let checkpoint = std::mem::take(&mut receiver.0);
    assert_eq!(restored.confirmed, checkpoint.each_ref().map(Vec::len));
    *receiver = Receiver(checkpoint);
    Ok(restored)
}

fn expose_releases(
    stamps: [&[input::Stamp]; STREAMS],
    frontier: &mut [usize; STREAMS],
    now: usize,
    work: &mut usize,
) -> Option<usize> {
    // Counting released addresses never inspects payload bytes.
    let mut next_release = None;
    for (stream, end) in stamps.into_iter().zip(frontier) {
        while let Some(stamp) = stream.get(*end) {
            *work += 1;
            if stamp.release > now {
                next_release =
                    Some(next_release.map_or(stamp.release, |last: usize| last.min(stamp.release)));
                break;
            }
            *end += 1;
        }
    }
    next_release
}

fn replay(tape: &Tape, policy: Policy, restart: bool) -> Result<Replay, &'static str> {
    let lengths = tape.lengths();
    let input = tape.streams.each_ref().map(|s| s.bytes.as_slice());
    let stamps = tape.streams.each_ref().map(|s| s.stamps.as_slice());
    let mut sender = Sender::new(input, MENU[LARGE], tape.cap, true)?;
    let mut receiver = Receiver::default();
    let mut wire = Vec::with_capacity(sender.bound);
    let mut frames = Vec::<Frame>::new();
    let mut bill = Bill::default();
    let mut reading = [Reading::default(); STREAMS];
    let mut frontier = [0; STREAMS];
    let mut ceiling = LARGE;
    let mut now = 0;
    while sender.confirmed != lengths {
        let next_release = expose_releases(stamps, &mut frontier, now, &mut bill.work);
        let pending = std::array::from_fn(|i| frontier[i] - sender.confirmed[i]);
        if pending == [0; STREAMS] {
            now = next_release.expect("not drained");
            continue;
        }
        let ages = std::array::from_fn(|i| {
            if pending[i] == 0 {
                0
            } else {
                now - stamps[i][sender.confirmed[i]].release
            }
        });
        bill.work += STREAMS;
        let (wanted, reason) = intent(policy, ceiling, pending, ages, reading, &mut bill.work);
        let mut candidate = None;
        for i in (SMALL..=wanted).rev() {
            bill.work += 1;
            let reserve = frame_bound(MENU[i]);
            if reserve <= tape.cap {
                candidate = Some((i, reserve));
                break;
            }
        }
        let Some((size, reserve)) = candidate else {
            bill.unavailable =
                lengths.into_iter().sum::<usize>() - sender.confirmed.into_iter().sum::<usize>();
            break;
        };
        bill.moves += usize::from(!frames.is_empty() && ceiling != size);
        ceiling = size;
        sender.chunk = MENU[size];
        sender.bound = reserve;
        sender.remaining = tape.cap;
        sender.input = std::array::from_fn(|i| &input[i][..frontier[i]]);
        let id = sender.send(&mut wire)?.ok_or("released backlog vanished")?;
        let start = sender.confirmed[id];
        let octets = wire.len();
        assert!(octets <= reserve && sender.remaining + octets == tape.cap);
        let receipt = receiver.receive(&mut wire.as_slice())?;
        assert!(sender.confirm(receipt));
        let through = receipt.through;
        let payload = through - start;
        let arrival = now + octets;
        let extra = octets - encoder_overhead(start) - payload;
        reading[id] = Reading { extra, payload };
        bill.wire[id] += octets;
        // The encoder inspects unstuffed header and payload. The receiver
        // scans to the delimiter then decodes every byte before it again.
        bill.inspected += HEADER + payload + octets + (octets - 1);
        for stamp in &stamps[id][start..through] {
            bill.wait += (now - stamp.release) as u64;
            if arrival <= stamp.due {
                bill.timely += 1;
            } else {
                bill.late += 1;
            }
        }
        frames.push(Frame {
            issued: now,
            arrived: arrival,
            id,
            start,
            through,
            reserved: reserve,
            octets,
            wanted: MENU[wanted],
            ceiling: MENU[size],
            reason,
        });
        now = arrival;
        wire.clear();
        if restart && frames.len() == 1 {
            sender = resume(sender, &mut receiver, input, tape.cap)?;
        }
    }
    for (received, expected) in receiver.0.iter().zip(input) {
        assert_eq!(received, &expected[..received.len()]);
    }
    assert_eq!(
        bill.timely + bill.late + bill.unavailable,
        lengths.iter().sum()
    );
    assert_eq!(
        receiver.0.iter().map(Vec::len).sum::<usize>() + bill.unavailable,
        lengths.iter().sum()
    );
    Ok(Replay {
        bill,
        received: receiver.0,
        frames,
    })
}

fn show_change(name: &str, base: &Replay, other: &Replay) {
    let first = base
        .frames
        .iter()
        .zip(&other.frames)
        .find(|(a, b)| a.ceiling != b.ceiling);
    if let Some((a, b)) = first {
        println!(
            "ablation {name} first issue={} ceiling {} -> {} ({:?} -> {:?})",
            a.issued, a.ceiling, b.ceiling, a.reason, b.reason
        );
    } else {
        println!("ablation {name}: no ceiling change");
    }
}

fn trained(tape: &Tape, history: &Tape) -> Result<Replay, &'static str> {
    if history.cap != tape.cap {
        return Err("training and delivery need the same reservation cap");
    }
    let small = replay(history, Policy::Fixed(SMALL), true)?.bill;
    let large = replay(history, Policy::Fixed(LARGE), true)?.bill;
    let size = if small.total() < large.total() {
        SMALL
    } else {
        LARGE
    };
    println!(
        "training prefix={:?} small={small:?} large={large:?} trained ceiling={}",
        history.lengths(),
        MENU[size]
    );
    let mut run = replay(tape, Policy::Fixed(size), true)?;
    run.bill.training = small.total() + large.total();
    Ok(run)
}

fn report(tape: &Tape, history: &Tape) -> Result<(), &'static str> {
    println!("limit={} streams={:?}", tape.cap, tape.lengths());
    let fixed = trained(tape, history)?.bill;
    println!("prefix-trained: {fixed:?} total={}", fixed.total());
    let tuned = replay(tape, TUNED, true)?;
    for (label, policy) in [
        ("small", Policy::Fixed(SMALL)),
        ("large", Policy::Fixed(LARGE)),
        ("last", Policy::Last),
    ] {
        let bill = replay(tape, policy, true)?.bill;
        println!("{label}: {bill:?} total={}", bill.total());
    }
    let mut previous = None;
    for f in &tuned.frames {
        if previous != Some(f.ceiling) {
            println!(
                "tuned issue={} arrival={} stream={} bytes=[{},{}) cap={} want={} reserved={} wire={} {:?}",
                f.issued,
                f.arrived,
                f.id,
                f.start,
                f.through,
                f.ceiling,
                f.wanted,
                f.reserved,
                f.octets,
                f.reason
            );
            previous = Some(f.ceiling);
        }
    }
    println!("tuned: {:?} total={}", tuned.bill, tuned.bill.total());
    for (label, ratio, wait) in [("no ratio", false, true), ("no wait", true, false)] {
        let policy = Policy::Tuned { ratio, wait };
        show_change(label, &tuned, &replay(tape, policy, true)?);
    }
    Ok(())
}

pub(crate) fn run(args: &[String]) -> Result<(), Box<dyn Error>> {
    match args {
        [] => {
            for (name, tape) in [
                (
                    "switch and return",
                    input::generated(LINK_CAP, false, false),
                ),
                ("quiet", input::generated(LINK_CAP, true, false)),
                (
                    "same counts reordered; tight cap",
                    input::generated(TIGHT_CAP, false, true),
                ),
            ] {
                println!("{name}");
                report(&tape, &input::history(tape.cap))?;
            }
        }
        [path] | [path, _] => {
            let tape = input::parse(&std::fs::read_to_string(path)?)?;
            let history = match args.get(1) {
                Some(file) => input::parse(&std::fs::read_to_string(file)?)?,
                None => input::history(tape.cap),
            };
            report(&tape, &history)?;
        }
        _ => return Err("usage: budget frame-tune [FILE [HISTORY]]".into()),
    }
    Ok(())
}

#[cfg(test)]
#[path = "frame_tune_tests.rs"]
mod tests;
