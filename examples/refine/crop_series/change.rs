//! Lift only leased bytes from a trusted, exact comparison of two captures.
use super::*;

#[cfg(test)]
#[path = "change_tests.rs"]
mod tests;

const CAMERA: u8 = 1;
const OLD: u64 = archive::STAMP;
const NEW: u64 = OLD + 1;
const FIELD: usize = size_of::<u64>();
const CERT: usize = 2 + 3 * FIELD;

#[derive(Clone, Copy, Debug)]
enum Policy {
    Certify,
    Drop,
    Raw,
}

fn certificate(old: &[u8; N], new: &[u8; N]) -> [u8; CERT] {
    let mut equal = u64::MAX;
    for (i, (a, b)) in old.iter().zip(new).enumerate() {
        if a != b {
            let rank = morton_spread(i % W) | (morton_spread(i / W) << 1);
            equal &= !(1 << (rank / AREA));
        }
    }
    let mut body = [0; CERT];
    body[..2].copy_from_slice(&[b'=', CAMERA]);
    for (dst, field) in body[2..].chunks_exact_mut(FIELD).zip([OLD, NEW, equal]) {
        dst.copy_from_slice(&field.to_le_bytes());
    }
    body
}

fn admit_change(bytes: &[u8], from: u64, to: u64, authorized: bool) -> Option<u64> {
    if !authorized || bytes.len() != CERT || bytes[..2] != [b'=', CAMERA] {
        return None;
    }
    let mut fields = bytes[2..]
        .chunks_exact(FIELD)
        .map(|b| u64::from_le_bytes(b.try_into().unwrap()));
    if fields.next()? != from || fields.next()? != to {
        return None;
    }
    fields.next()
}

#[derive(Default)]
struct Change {
    compared: usize,
    carried: usize,
    metadata: usize,
    ready: Option<u64>,
    lifted: usize,
}

struct Trial {
    change: Change,
    outcomes: Vec<Outcome>,
    link: Link,
}

fn source(image: &[u8; N], stamp: u64) -> Source<'_> {
    Source {
        image,
        stamp,
        grant: u64::MAX,
        retained: u64::MAX,
        stale: 0,
    }
}

// The sender holds both planes. The receiver's only old data is a Snapshot.
fn publish(
    snapshot: archive::Snapshot,
    view: &mut View<'_>,
    link: &mut Link,
    body: &[u8],
    authorized: bool,
) -> Fallible<Change> {
    let before = link.bill.bytes[Kind::Summary as usize];
    let frame = link.send(link.free, Kind::Summary, body);
    let at = frame.arrival;
    let accepted = admit_change(&frame.read()?, snapshot.stamp, NEW, authorized);
    Ok(Change {
        compared: N,
        carried: snapshot.payload_bytes(),
        metadata: link.bill.bytes[Kind::Summary as usize] - before,
        ready: accepted.map(|_| at),
        lifted: view.lift(snapshot, accepted.unwrap_or(0), at),
    })
}

fn trial(
    images: [&[u8; N]; 2],
    at: u64,
    tape: &[Entry],
    policy: Policy,
    trace: bool,
) -> Fallible<Trial> {
    let cut = tape.partition_point(|e| e.release < at);
    let (before, after) = tape.split_at(cut);
    if before.is_empty() || after.is_empty() || before.last().unwrap().query.deadline > at {
        return Err("need queries on both captures and no window crossing the change".into());
    }
    let mut link = Link::default();
    let mut outcomes = Vec::with_capacity(tape.len());
    let mut change = Change::default();
    let mut saved = None;
    for (stamp, image, entries) in [(OLD, images[0], before), (NEW, images[1], after)] {
        let src = source(image, stamp);
        let mut view = if matches!(policy, Policy::Raw) {
            None
        } else {
            if stamp == NEW {
                link.free = link.free.max(at);
            }
            Some(View::new(src, Arm::Cache, &mut link)?)
        };
        if let (Some(snapshot), Some(current)) = (saved.take(), &mut view) {
            let body = certificate(images[0], images[1]);
            change = publish(snapshot, current, &mut link, &body, true)?;
        }
        run_entries(
            src,
            entries,
            Arm::Cache,
            trace,
            view.as_mut(),
            &mut link,
            &mut outcomes,
        )?;
        if let Some(mut view) = view {
            if stamp == OLD && matches!(policy, Policy::Certify) {
                saved = Some(view.close(at)?);
            } else {
                view.receive(link.free, trace)?;
            }
        }
    }
    Ok(Trial {
        change,
        outcomes,
        link,
    })
}

fn compare(images: [&[u8; N]; 2], at: u64, entries: &[Entry]) -> Fallible<()> {
    for policy in [Policy::Certify, Policy::Drop, Policy::Raw] {
        println!(" {policy:?} change at {at}");
        let Trial {
            change,
            outcomes,
            link,
        } = trial(images, at, entries, policy, true)?;
        let answers = outcomes.iter().filter(|r| r.answer.is_some()).count();
        let [published, request, reply] = link.bill.bytes;
        println!(
            "  {answers}/{} answers; compared={} pairs; carried={} pixel bytes; certificate at {:?}, lifted={} tiles",
            entries.len(),
            change.compared,
            change.carried,
            change.ready,
            change.lifted
        );
        println!(
            "  summary={} certificate={} request={request} reply={reply} total={} B; busy={} turns drain={}",
            published - change.metadata,
            change.metadata,
            published + request + reply,
            link.bill.turns,
            link.free
        );
    }
    Ok(())
}

const CHANGE: u64 = 10;

fn workload(wide: bool) -> [Entry; 2] {
    let (rect, threshold) = if wide {
        (
            Rect {
                x: 1,
                y: 0,
                w: SIDE * 2 - 1,
                h: SIDE * 2,
            },
            PATCH_LIMIT + 0x7e + 1,
        )
    } else {
        (
            Rect {
                x: SIDE,
                y: 7,
                w: 1,
                h: 1,
            },
            PATCH_LIMIT,
        )
    };
    [
        entry(1, 4, CHANGE, rect, threshold, GRANT),
        entry(2, CHANGE, CHANGE + 6, rect, threshold, GRANT),
    ]
}

fn plane(path: &OsString) -> Fallible<[u8; N]> {
    read_frame(Path::new(path), N)?
        .try_into()
        .map_err(|_| "expected a 64x64 grayscale plane".into())
}

pub(super) fn run(args: impl Iterator<Item = OsString>) -> Fallible<()> {
    let args: Vec<_> = args.collect();
    match &args[..] {
        [] => {
            let old = fixture();
            let mut new = old;
            new[N - 1] = 1;
            println!("coherent");
            compare([&old, &new], CHANGE, &workload(true))?;
            println!("sparse holdout, swapped pixels");
            new.swap(7 * W + SIDE, SIDE);
            compare([&old, &new], CHANGE, &workload(false))
        }
        [old, new, at, queries] => compare(
            [&plane(old)?, &plane(new)?],
            number(at.clone())?,
            &tape(&std::fs::read_to_string(queries)?)?,
        ),
        _ => Err(USAGE.into()),
    }
}
