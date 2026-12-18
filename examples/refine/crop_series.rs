use super::*;
#[path = "crop_series/archive.rs"]
mod archive;
#[path = "crop_series/change.rs"]
mod change;
#[path = "crop_series/link.rs"]
mod link;
#[cfg(test)]
#[path = "crop_series/tests.rs"]
mod tests;

use archive::{Source, View};
use link::{Bill, Frame, Kind, Link};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Arm {
    Cache,
    Forget,
    Upfront,
    Raw,
}

#[derive(Clone, Copy)]
struct Entry {
    id: usize,
    release: u64,
    query: Query,
}

#[derive(Debug, PartialEq, Eq)]
enum Stop {
    Answer,
    Denied,
    NotRetained,
    InFlight,
    Rejected,
    LinkBusy,
    UpfrontOnly,
}

#[derive(Debug, PartialEq, Eq)]
struct Outcome {
    answer: Option<bool>,
    at: u64,
    stop: Stop,
}

fn tiles(mut mask: u64) -> impl Iterator<Item = usize> {
    std::iter::from_fn(move || {
        if mask == 0 {
            return None;
        }
        let i = mask.trailing_zeros() as usize;
        mask &= mask - 1;
        Some(i)
    })
}

fn extent(pieces: &[Bounds; TILES]) -> Bounds {
    pieces
        .iter()
        .fold((0, 0), |(lo, hi), &(a, b)| (lo + a, hi + b))
}

fn staged(
    view: &mut View<'_>,
    entry: &Entry,
    masks: &[u64; TILES],
    access: (u64, u64),
    arm: Arm,
    link: &mut Link,
    trace: bool,
) -> Fallible<Outcome> {
    let &Entry { id, release, query } = entry;
    let (rights, retained) = access;
    let mut now = release.max(view.summary_at);
    let mut attempted = 0;
    let stop = loop {
        if now > query.deadline {
            break Stop::InFlight;
        }
        view.receive(now, trace)?;
        let pieces = view.pieces(masks, rights, now, id, arm);
        let range = extent(&pieces);
        if let Some(answer) = verdict(range, query.threshold) {
            return Ok(Outcome {
                answer: Some(answer),
                at: now,
                stop: Stop::Answer,
            });
        }
        let uncertain = pieces
            .iter()
            .enumerate()
            .fold(0, |m, (i, &(lo, hi))| m | (u64::from(lo < hi) << i));
        let useful = uncertain & rights & retained;
        if useful == 0 {
            break if uncertain & rights == 0 {
                Stop::Denied
            } else {
                Stop::NotRetained
            };
        }
        let awaiting = view.earliest(useful);
        if arm != Arm::Upfront
            && awaiting.is_none()
            && link.free.max(now) < query.deadline
            && let Some(tile) = tiles(useful & !attempted)
                .max_by_key(|&i| (pieces[i].1 - pieces[i].0, std::cmp::Reverse(i)))
        {
            if trace {
                println!(
                    "  request id={id} tile={tile} at={now} deadline={}",
                    query.deadline
                );
            }
            attempted |= 1 << tile;
            view.request(tile, id, now, link)?;
            continue;
        }
        if let Some(at) = awaiting {
            now = at;
        } else {
            break if arm == Arm::Upfront {
                Stop::UpfrontOnly
            } else if useful & !attempted == 0 {
                Stop::Rejected
            } else {
                Stop::LinkBusy
            };
        }
    };
    Ok(Outcome {
        answer: None,
        at: now.min(query.deadline),
        stop,
    })
}

struct Report {
    outcomes: Vec<Outcome>,
    bill: Bill,
    wait: u64,
    drain: u64,
}

fn replay_series(source: Source<'_>, tape: &[Entry], arm: Arm, trace: bool) -> Fallible<Report> {
    let mut link = Link::default();
    let mut view = (arm != Arm::Raw)
        .then(|| View::new(source, arm, &mut link))
        .transpose()?;
    let mut outcomes = Vec::with_capacity(tape.len());
    run_entries(
        source,
        tape,
        arm,
        trace,
        view.as_mut(),
        &mut link,
        &mut outcomes,
    )?;
    if let Some(view) = &mut view {
        view.receive(link.free, trace)?;
    }
    let wait = tape
        .iter()
        .zip(&outcomes)
        .map(|(q, r)| r.at - q.release)
        .sum();
    Ok(Report {
        outcomes,
        bill: link.bill,
        wait,
        drain: link.free,
    })
}

fn run_entries(
    source: Source<'_>,
    tape: &[Entry],
    arm: Arm,
    trace: bool,
    mut view: Option<&mut View<'_>>,
    link: &mut Link,
    outcomes: &mut Vec<Outcome>,
) -> Fallible<()> {
    for entry in tape {
        let Entry { id, release, query } = *entry;
        let max = WHITE * (query.rect.w * query.rect.h) as u32;
        let outcome = if let Some(answer) = verdict((0, max), query.threshold) {
            Outcome {
                answer: Some(answer),
                at: release,
                stop: Stop::Answer,
            }
        } else {
            let masks = query.rect.masks();
            let rights = source.grant & query.rights;
            if let Some(view) = view.as_deref_mut() {
                staged(
                    view,
                    entry,
                    &masks,
                    (rights, source.retained),
                    arm,
                    link,
                    trace,
                )?
            } else {
                let intersect = masks
                    .iter()
                    .enumerate()
                    .fold(0, |m, (i, &bits)| m | (u64::from(bits != 0) << i));
                source.raw(entry, intersect, link)?
            }
        };
        let literal = replay::direct(source.image, query.rect) >= query.threshold;
        assert!(outcome.answer.is_none_or(|answer| answer == literal));
        if trace {
            println!(
                "  id={id} release={release} deadline={} at={} answer={:?} {:?}",
                query.deadline, outcome.at, outcome.answer, outcome.stop
            );
        }
        outcomes.push(outcome);
    }
    Ok(())
}

const GRANT: u64 = 0xf;
const PATCH: Rect = Rect {
    x: 7,
    y: 7,
    w: 2,
    h: 2,
};
const PATCH_LIMIT: u32 = 125;

fn fixture() -> [u8; N] {
    let mut image = [0; N];
    image[0] = 200;
    image[7 * W + SIDE] = PATCH_LIMIT as u8;
    image[SIDE * W + SIDE] = 0x7e;
    image
}

fn entry(id: usize, release: u64, deadline: u64, rect: Rect, threshold: u32, rights: u64) -> Entry {
    Entry {
        id,
        release,
        query: Query {
            rect,
            threshold,
            deadline,
            rights,
        },
    }
}

fn compare(name: &str, source: Source<'_>, tape: &[Entry]) -> Fallible<()> {
    println!(
        "{name}: {} bytes/turn, grant={:016x}",
        link::BYTES_PER_TURN,
        source.grant
    );
    for arm in [Arm::Cache, Arm::Forget, Arm::Upfront, Arm::Raw] {
        println!(" {arm:?}");
        let r = replay_series(source, tape, arm, true)?;
        println!(
            "  {}/{} answers; [summary, request, reply] bytes={:?} frames={:?} escapes={} wait={} drain={}",
            r.outcomes.iter().filter(|r| r.answer.is_some()).count(),
            tape.len(),
            r.bill.bytes,
            r.bill.frames,
            r.bill.escapes,
            r.wait,
            r.drain
        );
    }
    Ok(())
}

fn demo() -> Fallible<()> {
    let image = fixture();
    let source = Source {
        image: &image,
        stamp: archive::STAMP,
        grant: GRANT,
        retained: GRANT,
        stale: 0,
    };
    let limits = PATCH_LIMIT + 0x7e;
    let q = |id, release, deadline| entry(id, release, deadline, PATCH, limits, GRANT);
    let dense = |id, release, deadline| {
        let x = 1 + id % 2;
        let rect = Rect {
            x,
            y: 0,
            w: 2 * SIDE - x,
            h: 2 * SIDE,
        };
        entry(id, release, deadline, rect, limits + id as u32, GRANT)
    };
    compare(
        "coherent",
        source,
        &[
            dense(1, 4, 10),
            dense(2, 10, 16),
            dense(3, 24, 30),
            dense(4, 30, 36),
        ],
    )?;
    let point = |x, y| Rect { x, y, w: 1, h: 1 };
    compare(
        "scattered",
        source,
        &[
            entry(1, 4, 8, point(0, 0), 200, GRANT),
            entry(2, 8, 12, point(8, 7), PATCH_LIMIT, GRANT),
            entry(3, 12, 16, point(7, 8), 1, GRANT),
            entry(4, 16, 20, point(8, 8), 0x7e, GRANT),
        ],
    )?;
    compare("late then usable", source, &[q(1, 4, 5), q(2, 6, 16)])?;
    compare(
        "one small crop",
        source,
        &[entry(1, 4, 8, point(8, 7), PATCH_LIMIT, GRANT)],
    )
}

fn tape(text: &str) -> Fallible<Vec<Entry>> {
    let mut entries: Vec<Entry> = Vec::new();
    for row in text.lines().filter(|line| !line.trim().is_empty()) {
        let mut words = row.split_whitespace().map(OsString::from);
        let id = usize::try_from(number(words.next().ok_or("missing query ID")?)?)?;
        let release = number(words.next().ok_or("missing release tick")?)?;
        let query = parse_query(&mut words)?;
        if words.next().is_some()
            || release > query.deadline
            || query.deadline > u64::from(u32::MAX)
            || entries
                .last()
                .is_some_and(|prev| prev.query.deadline > release)
            || entries.iter().any(|e| e.id == id)
            || entries.len() == TILES
        {
            return Err(
                "need at most 64 disjoint, ordered windows with unique IDs and 32-bit ticks".into(),
            );
        }
        entries.push(Entry { id, release, query });
    }
    Ok(entries)
}

pub(super) fn run(mut args: impl Iterator<Item = OsString>) -> Fallible<()> {
    let Some(path) = args.next() else {
        return demo();
    };
    if path == "--change" {
        return change::run(args);
    }
    if args.next().is_some() {
        return Err(USAGE.into());
    }
    let entries = tape(&std::fs::read_to_string(path)?)?;
    let image = read_raster()?;
    let source = Source {
        image: &image,
        stamp: archive::STAMP,
        grant: u64::MAX,
        retained: u64::MAX,
        stale: 0,
    };
    compare("caller tape", source, &entries)
}
