use super::*;
use crate::range::batch::{deliver, number, parse_permissions, request_id};
use std::{
    collections::BTreeSet,
    ffi::OsString,
    fs::{self, File},
    io::{Cursor, Write},
    path::{Path, PathBuf},
};

const USAGE: &str = "usage: flow --flush-range [REQUESTS SOURCES OUT_DIR]";
const MAX_TICK: u64 = 4096;
const MAX_PAYLOAD: u64 = 1 << 20;
const FILE_LEN: u64 = 32;
const PHASES: [(&str, u64); 5] = [
    ("prefix", 0),
    ("clustered", TRAIN_END),
    ("scattered", 19),
    ("return", 33),
    ("quiet", 47),
];

pub(super) fn drive(
    clock: &mut Clock,
    jobs: &[Request],
    sources: &Sources,
    read: &mut Reader<'_>,
    trace: &mut Trace,
) -> io::Result<()> {
    let mut remaining = jobs;
    while !remaining.is_empty() || clock.outstanding() {
        let count = remaining.partition_point(|job| job.at <= clock.next);
        let (here, later) = remaining.split_at(count);
        clock.tick(here, sources, read, trace)?;
        remaining = later;
    }
    Ok(())
}

pub(super) fn read_bytes<R: io::Read + io::Seek>(
    view: Partition<'_>,
    reads: &[Span],
    requests: &[Span],
    open: impl FnMut(usize) -> io::Result<R>,
) -> io::Result<Payloads> {
    let mut bodies: Vec<_> = requests
        .iter()
        .map(|span| Vec::with_capacity((span.end - span.start) as usize))
        .collect();
    deliver(view, reads, requests, open, |i, bytes| {
        bodies[i].extend_from_slice(bytes);
        Ok(())
    })?;
    Ok(Some(bodies))
}

fn training(jobs: &[Request], sources: &Sources) -> io::Result<(u64, u64)> {
    let prefix = jobs.partition_point(|job| job.at < TRAIN_END);
    let mut best = None;
    let mut comparisons = 0;
    for wait in 0..=MAX_WAIT {
        let mut clock = Clock::new(Policy::Fixed(wait));
        clock.active_at = 0;
        let mut trace = Vec::new();
        drive(
            &mut clock,
            &jobs[..prefix],
            sources,
            &mut |_, _, _, _| Ok(None),
            &mut trace,
        )?;
        let total = trace.iter().map(|(_, b, _)| b.bill()).sum::<u128>();
        comparisons += 1 + trace.iter().map(|(_, b, _)| b.comparisons).sum::<u64>();
        let key = (total, wait);
        if best.is_none_or(|previous| key < previous) {
            best = Some(key);
        }
    }
    Ok((best.unwrap().1, comparisons))
}

fn fixture() -> (Vec<Request>, Sources) {
    let mut jobs = Vec::new();
    let mut push = |at, start, version, due| {
        jobs.push(Request {
            at,
            id: format!("r{}", jobs.len()),
            version,
            span: start..start + 2,
            due,
        })
    };
    for at in [0, 1, 2] {
        push(at, 1, 1, 12);
    }
    for start in [TRAIN_END, 10, 15, 33, 38, 43] {
        for at in start..start + 3 {
            push(at, 1, 1, at + 8);
        }
    }
    for start in [19, 24, 29] {
        for (at, offset) in (start..start + 3).zip([0, 13, 26]) {
            push(at, offset, 1, at + 8);
        }
    }
    jobs.sort_by_key(|j| j.at);
    push_quiet(&mut jobs);
    let sources = [1, 2]
        .into_iter()
        .map(|version| {
            (
                version,
                Source {
                    ends: [FILE_LEN],
                    permits: vec![0..12, 13..FILE_LEN],
                },
            )
        })
        .collect();
    (jobs, sources)
}

fn push_quiet(jobs: &mut Vec<Request>) {
    jobs.extend([
        Request {
            at: 47,
            id: "alone".into(),
            version: 1,
            span: 7..9,
            due: 55,
        },
        Request {
            at: 56,
            id: "old".into(),
            version: 1,
            span: 9..11,
            due: 64,
        },
        Request {
            at: 57,
            id: "new".into(),
            version: 2,
            span: 9..11,
            due: 59,
        },
    ]);
}

fn emit(name: &str, trace: Trace, output: Option<&Path>) -> io::Result<()> {
    let mut bills = [Bill::default(); PHASES.len()];
    let mut total = Bill::default();
    for (tick, bill, mark) in trace {
        let phase = PHASES.partition_point(|&(_, start)| start <= tick) - 1;
        bills[phase].add(bill);
        total.add(bill);
        match mark {
            Mark::Flush {
                version,
                reason,
                reads,
                ids,
            } => println!(
                "{name} tick={tick} issue version={version} {reason:?} reads={reads:?} ids={ids:?}"
            ),
            Mark::Receipt { id, bytes, late } => {
                if let Some(dir) = output {
                    File::create_new(dir.join(&id))?.write_all(&bytes)?;
                }
                print!(
                    "{name} tick={tick} receipt id={id} size={} late={late}",
                    bytes.len()
                );
                if output.is_none() {
                    print!(" bytes={bytes:02x?}");
                }
                println!();
            }
            Mark::Tune(wait) => println!("{name} tick={tick} settled adjustment wait={wait}"),
            Mark::Account => (),
        }
    }
    for (phase, bill) in PHASES
        .map(|(name, _)| name)
        .into_iter()
        .zip(bills)
        .chain([("total", total)])
    {
        println!("{name} {phase} {bill:?} charge={}", bill.bill());
    }
    Ok(())
}

fn replay(
    jobs: &[Request],
    sources: &Sources,
    read: &mut Reader<'_>,
    output: Option<&Path>,
) -> io::Result<()> {
    let (fixed, training_work) = training(jobs, sources)?;
    println!(
        "fixed wait {fixed}; trained on arrival ticks < {TRAIN_END}; all live policies issue immediately in the prefix"
    );
    for policy in [
        Policy::Now,
        Policy::Fixed(fixed),
        Policy::BreakEven,
        Policy::Learn,
    ] {
        let name = policy.name();
        let dir = output.map(|path| path.join(name));
        if let Some(path) = &dir {
            fs::create_dir_all(path)?;
        }
        let mut trace = Vec::new();
        if matches!(policy, Policy::Fixed(_)) {
            trace.push((
                TRAIN_END,
                Bill {
                    comparisons: training_work,
                    switches: u64::from(fixed != 0),
                    ..Bill::default()
                },
                Mark::Account,
            ));
        }
        if matches!(policy, Policy::Learn) {
            trace.push((
                TRAIN_END,
                Bill {
                    switches: 1,
                    ..Bill::default()
                },
                Mark::Account,
            ));
        }
        drive(&mut Clock::new(policy), jobs, sources, read, &mut trace)?;
        // Training is recorded when the selection is installed, not before live acquisition.
        trace.sort_by_key(|(tick, _, _)| *tick);
        emit(name, trace, dir.as_deref())?;
    }
    Ok(())
}

fn parse_jobs(input: &str) -> io::Result<Vec<Request>> {
    let mut ids = BTreeSet::new();
    let mut jobs = Vec::new();
    let mut bytes = 0u64;
    for line in input.lines().filter(|line| !line.trim().is_empty()) {
        let mut fields = line.split_whitespace();
        let at = number(fields.next().unwrap_or_default())?;
        let id = request_id(fields.next().unwrap_or_default(), &mut ids)?;
        let version = number(fields.next().unwrap_or_default())?;
        let start = number(fields.next().unwrap_or_default())?;
        let length = number(fields.next().unwrap_or_default())?;
        let due = number(fields.next().unwrap_or_default())?;
        let end = start
            .checked_add(length)
            .ok_or_else(|| invalid("request end exceeds u64"))?;
        bytes = bytes
            .checked_add(length)
            .ok_or_else(|| invalid("reply size exceeds u64"))?;
        if fields.next().is_some()
            || at > MAX_TICK
            || bytes > MAX_PAYLOAD
            || jobs.len() >= MAX_TICK as usize
        {
            return Err(invalid(
                "timed manifest exceeds replay limits or has extra fields",
            ));
        }
        if jobs.last().is_some_and(|j: &Request| j.at > at) {
            return Err(invalid("arrival ticks must be ordered"));
        }
        jobs.push(Request {
            at,
            id: id.into(),
            version,
            span: start..end,
            due,
        });
    }
    Ok(jobs)
}

fn load_sources(manifest: &Path) -> io::Result<(Sources, BTreeMap<u64, PathBuf>)> {
    let root = manifest.parent().unwrap_or(Path::new(""));
    let contents = fs::read_to_string(manifest)?;
    let mut sources = Sources::new();
    let mut paths = BTreeMap::new();
    for line in contents.lines().filter(|line| !line.trim().is_empty()) {
        let mut fields = line.split_whitespace();
        let version = number(fields.next().unwrap_or_default())?;
        let file = root.join(fields.next().ok_or_else(|| invalid(USAGE))?);
        let permit = root.join(fields.next().ok_or_else(|| invalid(USAGE))?);
        if fields.next().is_some() || paths.contains_key(&version) {
            return Err(invalid("expected unique VERSION FILE PERMITTED rows"));
        }
        let len = fs::metadata(&file)?.len();
        let permits = parse_permissions(&fs::read_to_string(permit)?)?;
        let ends = [len];
        plan(
            Partition::from_ends(&ends).unwrap(),
            &[],
            permits.clone(),
            TARIFF,
        )?;
        sources.insert(
            version,
            Source {
                ends: [len],
                permits,
            },
        );
        paths.insert(version, file);
    }
    Ok((sources, paths))
}

pub(crate) fn run(mut args: impl Iterator<Item = OsString>) -> io::Result<()> {
    let Some(requests) = args.next() else {
        score::explain();
        let (jobs, sources) = fixture();
        let data: [[u8; FILE_LEN as usize]; 2] =
            std::array::from_fn(|v| std::array::from_fn(|i| (i + v * FILE_LEN as usize) as u8));
        let mut reader = |version: u64, view: Partition<'_>, reads: &[Span], spans: &[Span]| {
            read_bytes(view, reads, spans, |_| {
                Ok(Cursor::new(&data[(version - 1) as usize]))
            })
        };
        return replay(&jobs, &sources, &mut reader, None);
    };
    let manifest = PathBuf::from(args.next().ok_or_else(|| invalid(USAGE))?);
    let output = PathBuf::from(args.next().ok_or_else(|| invalid(USAGE))?);
    if args.next().is_some() {
        return Err(invalid(USAGE));
    }
    let jobs = parse_jobs(&fs::read_to_string(requests)?)?;
    let (sources, paths) = load_sources(&manifest)?;
    for job in &jobs {
        let source = sources
            .get(&job.version)
            .ok_or_else(|| invalid("unknown request version"))?;
        plan(
            Partition::from_ends(&source.ends).unwrap(),
            std::slice::from_ref(&job.span),
            source.permits.clone(),
            TARIFF,
        )?;
    }
    let mut reader = |version: u64, view: Partition<'_>, reads: &[Span], spans: &[Span]| {
        read_bytes(view, reads, spans, |_| File::open(&paths[&version]))
    };
    replay(&jobs, &sources, &mut reader, Some(&output))
}
