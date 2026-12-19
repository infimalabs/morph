use super::*;
use crate::range::{
    batch::{number, parse_permissions, request_id},
    file_len,
};
use std::{collections::BTreeSet, ffi::OsString, fs, io::Write, path::Path};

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
    mut output: Output<'_>,
) -> io::Result<()> {
    let mut remaining = jobs;
    while !remaining.is_empty() || clock.outstanding() {
        let count = remaining.partition_point(|job| job.at <= clock.next);
        let (here, later) = remaining.split_at(count);
        clock.tick(here, sources, &mut output)?;
        remaining = later;
    }
    Ok(())
}

fn training(jobs: &[Request], sources: &Sources) -> io::Result<(u64, u64)> {
    let prefix = &jobs[..jobs.partition_point(|job| job.at < TRAIN_END)];
    let mut best = None;
    let mut comparisons = 0;
    for wait in 0..=MAX_WAIT {
        let mut clock = Clock::new(Policy::Fixed(wait));
        clock.active_at = 0;
        let mut total = Bill::default();
        drive(&mut clock, prefix, sources, Output::Score(&mut total))?;
        comparisons += 1 + total.comparisons;
        let key = (total.bill(), wait);
        if best.is_none_or(|previous| key < previous) {
            best = Some(key);
        }
    }
    Ok((best.unwrap().1, comparisons))
}

fn fixture() -> (Vec<Request>, Sources) {
    let mut jobs = Vec::new();
    let mut push = |at, start, due| {
        let id = format!("r{}", jobs.len());
        jobs.push(Request {
            id,
            at,
            version: 1,
            span: start..start + 2,
            due,
        });
    };
    for at in [0, 1, 2] {
        push(at, 1, 12);
    }
    for start in [TRAIN_END, 10, 15, 33, 38, 43] {
        for at in start..start + 3 {
            push(at, 1, at + 8);
        }
    }
    for start in [19, 24, 29] {
        for (at, offset) in (start..start + 3).zip([0, 13, 26]) {
            push(at, offset, at + 8);
        }
    }
    jobs.sort_by_key(|j| j.at);
    jobs.extend([
        job("alone", 47, 1, 7..9, 55),
        job("old", 56, 1, 9..11, 64),
        job("new", 57, 2, 9..11, 59),
    ]);
    let sources = [1, 2]
        .into_iter()
        .map(|version| {
            let bytes = (0..FILE_LEN)
                .map(|i| (i + (version - 1) * FILE_LEN) as u8)
                .collect();
            (version, Source::memory(bytes, vec![0..12, 13..FILE_LEN]))
        })
        .collect();
    (jobs, sources)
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

fn replay(jobs: &[Request], sources: &Sources, output: Option<&Path>) -> io::Result<()> {
    let (fixed, training_work) = training(jobs, sources)?;
    println!(
        "fixed wait {fixed}; trained on arrival ticks < {TRAIN_END}; all live policies issue immediately in the prefix"
    );
    let trained = Bill::policy(training_work, fixed != 0);
    for (name, policy, install) in [
        ("immediate", Policy::Now, None),
        ("trained", Policy::Fixed(fixed), Some(trained)),
        ("break-even", Policy::BreakEven, None),
        ("learned", Policy::Learn, Some(Bill::policy(0, true))),
    ] {
        let dir = output.map(|path| path.join(name));
        if let Some(path) = &dir {
            fs::create_dir_all(path)?;
        }
        let mut trace = Vec::new();
        if let Some(bill) = install {
            trace.push((TRAIN_END, bill, Mark::Account));
        }
        let mut clock = Clock::new(policy);
        drive(&mut clock, jobs, sources, Output::Live(&mut trace))?;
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
        jobs.push(job(id, at, version, start..end, due));
    }
    Ok(jobs)
}

fn load_sources(manifest: &Path) -> io::Result<Sources> {
    let root = manifest.parent().unwrap_or(Path::new(""));
    let contents = fs::read_to_string(manifest)?;
    let mut sources = Sources::new();
    for line in contents.lines().filter(|line| !line.trim().is_empty()) {
        let mut fields = line.split_whitespace();
        let version = number(fields.next().unwrap_or_default())?;
        let file = root.join(fields.next().ok_or_else(|| invalid(USAGE))?);
        let permit = root.join(fields.next().ok_or_else(|| invalid(USAGE))?);
        if fields.next().is_some() || sources.contains_key(&version) {
            return Err(invalid("expected unique VERSION FILE PERMITTED rows"));
        }
        let len = file_len(&file)?;
        let permits = parse_permissions(&fs::read_to_string(permit)?, len)?;
        sources.insert(
            version,
            Source {
                ends: [len],
                permits,
                data: Data::File(file),
            },
        );
    }
    Ok(sources)
}

pub(crate) fn run(mut args: impl Iterator<Item = OsString>) -> io::Result<()> {
    let Some(requests) = args.next() else {
        score::explain();
        let (jobs, sources) = fixture();
        return replay(&jobs, &sources, None);
    };
    let manifest = PathBuf::from(args.next().ok_or_else(|| invalid(USAGE))?);
    let output = PathBuf::from(args.next().ok_or_else(|| invalid(USAGE))?);
    if args.next().is_some() {
        return Err(invalid(USAGE));
    }
    let jobs = parse_jobs(&fs::read_to_string(requests)?)?;
    let sources = load_sources(&manifest)?;
    for job in &jobs {
        let source = sources
            .get(&job.version)
            .ok_or_else(|| invalid("unknown request version"))?;
        validate(&job.span, source.ends[0])?;
        permit(&source.permits, &job.span)?;
    }
    replay(&jobs, &sources, Some(&output))
}
