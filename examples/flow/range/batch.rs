//! Plan logical reads; only dispatch request intersections from the buffer.
use super::{file_ends, invalid, number};
use morph::partition::Partition;
use std::{
    collections::{BTreeMap, BTreeSet},
    ffi::OsString,
    fs::{self, File},
    io::{self, Read, Seek, SeekFrom, Write},
    ops::Range,
    path::PathBuf,
};

const USAGE: &str =
    "usage: flow --batch-range FIXED PER_BYTE LIMIT REQUESTS PERMITTED OUT_DIR FILE...";
const CHUNK: usize = 8192;
type Span = Range<u64>;

#[path = "batch/flush.rs"]
mod flush;
pub(crate) use flush::run as run_flush;

#[derive(Clone, Copy)]
struct Tariff {
    fixed: u32,
    byte: u32,
    limit: Option<u64>,
}

impl Tariff {
    fn charge(self, reads: u64, bytes: u64) -> u128 {
        u128::from(self.fixed) * u128::from(reads) + self.transfer(bytes)
    }

    fn transfer(self, bytes: u64) -> u128 {
        u128::from(self.byte) * u128::from(bytes)
    }
}

#[derive(Default, Clone, Copy, Debug, PartialEq, Eq)]
struct Work {
    reads: u64,
    bytes: u64,
}

impl Work {
    fn span(&mut self, len: u64, limit: Option<u64>) {
        self.bytes += len;
        self.reads += limit.map_or(1, |cap| len.div_ceil(cap));
    }
}

fn union(mut spans: Vec<Span>) -> Vec<Span> {
    spans.retain(|span| !span.is_empty());
    spans.sort_unstable_by_key(|span| span.start);
    spans.dedup_by(|next, prev| {
        if next.start <= prev.end {
            prev.end = prev.end.max(next.end);
            true
        } else {
            false
        }
    });
    spans
}

struct Label {
    score: (u128, u64), // Logical bill, then number of reads.
    last: Span,
}

fn bounded(runs: &[Span], tariff: Tariff, cap: u64, out: &mut Vec<Span>) {
    let first = runs[0].start;
    let end = runs.last().unwrap().end;
    let mut pending = BTreeMap::from([(
        first,
        Label {
            score: (0, 0),
            last: first..first,
        },
    )]);
    let mut parents = BTreeMap::new();
    while let Some((start, label)) = pending.pop_first() {
        let stop = start.saturating_add(cap);
        let i = runs.partition_point(|run| run.end <= start);
        for (j, run) in runs.iter().enumerate().skip(i) {
            if run.start >= stop {
                break;
            }
            // Within this run, extending to the cap (or the run's end) just
            // shifts the boundary with another read. An earlier cut cannot win.
            let cut = run.end.min(stop);
            let next = if cut < run.end {
                cut
            } else {
                runs.get(j + 1).map_or(end, |next| next.start)
            };
            let score = (
                label.score.0 + tariff.charge(1, cut - start),
                label.score.1 + 1,
            );
            let slot = pending.entry(next).or_insert_with(|| Label {
                score,
                last: start..cut,
            });
            if score < slot.score {
                *slot = Label {
                    score,
                    last: start..cut,
                };
            }
        }
        parents.insert(start, label.last);
    }
    let at = out.len();
    let mut cursor = end;
    while cursor > first {
        let span = parents.remove(&cursor).unwrap();
        cursor = span.start;
        out.push(span);
    }
    out[at..].reverse();
}

fn segment(runs: &[Span], tariff: Tariff, out: &mut Vec<Span>) {
    let Some(first) = runs.first() else { return };
    if let Some(cap) = tariff.limit
        && runs.last().unwrap().end - first.start > cap
    {
        bounded(runs, tariff, cap, out);
        return;
    }
    let mut span = first.clone();
    for run in &runs[1..] {
        if tariff.transfer(run.start - span.end) <= u128::from(tariff.fixed) {
            span.end = run.end;
        } else {
            out.push(span);
            span = run.clone();
        }
    }
    out.push(span);
}

struct Plan {
    reads: Vec<Span>,
    direct: Work,
    bounding: Option<Work>,
}

fn plan(
    view: Partition<'_>,
    requests: &[Span],
    permissions: Vec<Span>,
    tariff: Tariff,
) -> io::Result<Plan> {
    if requests
        .iter()
        .chain(&permissions)
        .any(|s| s.start > s.end || s.end > view.total())
    {
        return Err(invalid("range is outside the frozen byte view"));
    }
    requests.iter().try_fold(0u64, |sum, span| {
        sum.checked_add(span.end - span.start)
            .ok_or_else(|| invalid("batch reply bytes exceed u64"))
    })?;
    let permissions = union(permissions);
    let required = union(requests.to_vec());
    let mut reads = Vec::new();
    let mut pieces = Vec::new();
    let mut group = None;
    let mut groups = 0;
    for span in &required {
        let permit = permissions.partition_point(|p| p.end <= span.start);
        if !permissions
            .get(permit)
            .is_some_and(|p| p.start <= span.start && span.end <= p.end)
        {
            return Err(io::Error::new(
                io::ErrorKind::PermissionDenied,
                "request crosses a forbidden byte",
            ));
        }
        let mut start = span.start;
        while start < span.end {
            let (file, _) = view.locate(start).unwrap();
            let stop = view.range(file).unwrap().end.min(span.end);
            if group != Some((file, permit)) {
                segment(&pieces, tariff, &mut reads);
                pieces.clear();
                group = Some((file, permit));
                groups += 1;
            }
            pieces.push(start..stop);
            start = stop;
        }
    }
    segment(&pieces, tariff, &mut reads);

    let mut direct = Work::default();
    for span in requests {
        let mut start = span.start;
        while start < span.end {
            let (file, _) = view.locate(start).unwrap();
            let stop = view.range(file).unwrap().end.min(span.end);
            direct.span(stop - start, tariff.limit);
            start = stop;
        }
    }
    let bounding = match (groups, required.first(), required.last()) {
        (0, _, _) => Some(Work::default()),
        (1, Some(first), Some(last)) => {
            let bytes = last.end - first.start;
            tariff
                .limit
                .is_none_or(|cap| bytes <= cap)
                .then_some(Work { reads: 1, bytes })
        }
        _ => None,
    };
    Ok(Plan {
        reads,
        direct,
        bounding,
    })
}

#[derive(Default)]
struct Meter {
    read: u64,
    emitted: u64,
    seeks: usize,
    peak: usize,
}

fn deliver<R: Read + Seek>(
    view: Partition<'_>,
    reads: &[Span],
    requests: &[Span],
    mut open: impl FnMut(usize) -> io::Result<R>,
    mut emit: impl FnMut(usize, &[u8]) -> io::Result<()>,
) -> io::Result<Meter> {
    let mut order: Vec<_> = (0..requests.len())
        .filter(|&i| !requests[i].is_empty())
        .collect();
    order.sort_unstable_by_key(|&i| (requests[i].start, i));
    let mut pending = order.iter().copied().peekable();
    let mut active: Vec<usize> = Vec::new();
    let mut meter = Meter::default();
    let mut buf = [0; CHUNK];
    for span in reads {
        let (file, offset) = view.locate(span.start).unwrap();
        let mut source = open(file)?;
        if offset != 0 {
            source.seek(SeekFrom::Start(offset))?;
            meter.seeks += 1;
        }
        let mut start = span.start;
        while start < span.end {
            let want = (span.end - start).min(buf.len() as u64) as usize;
            source.read_exact(&mut buf[..want])?;
            let end = start + want as u64;
            meter.read += want as u64;
            meter.peak = meter.peak.max(want);
            active.retain(|&i| requests[i].end > start);
            while pending.peek().is_some_and(|&i| requests[i].start < end) {
                active.push(pending.next().unwrap());
            }
            for &i in &active {
                let lo = requests[i].start.max(start) - start;
                let hi = requests[i].end.min(end) - start;
                let reply = &buf[lo as usize..hi as usize];
                emit(i, reply)?;
                meter.emitted += reply.len() as u64;
            }
            start = end;
        }
    }
    Ok(meter)
}

pub(crate) fn run(mut args: impl Iterator<Item = OsString>) -> io::Result<()> {
    let mut take = || args.next().ok_or_else(|| invalid(USAGE));
    let fixed = take()?
        .to_str()
        .and_then(|s| s.parse::<u32>().ok())
        .ok_or_else(|| invalid(USAGE))?;
    let byte = take()?
        .to_str()
        .and_then(|s| s.parse::<u32>().ok())
        .ok_or_else(|| invalid(USAGE))?;
    let limit = take()?;
    let limit = if limit == "-" {
        None
    } else {
        let cap = number(limit.to_str().ok_or_else(|| invalid(USAGE))?)?;
        if cap == 0 {
            return Err(invalid("read limit must be positive"));
        }
        Some(cap)
    };
    let requests = fs::read_to_string(take()?)?;
    let allowed = fs::read_to_string(take()?)?;
    let output = PathBuf::from(take()?);
    let files: Vec<_> = args.collect();
    if files.is_empty() {
        return Err(invalid(USAGE));
    }
    let (ids, requests) = parse_requests(&requests)?;
    let permissions = parse_permissions(&allowed)?;
    let ends = file_ends(&files)?;
    let view = Partition::from_ends(&ends).unwrap();
    let tariff = Tariff { fixed, byte, limit };
    let plan = plan(view, &requests, permissions, tariff)?;
    let mut sinks = ids
        .iter()
        .map(|id| File::create_new(output.join(id)))
        .collect::<io::Result<Vec<_>>>()?;
    let meter = deliver(
        view,
        &plan.reads,
        &requests,
        |i| File::open(&files[i]),
        |i, payload| sinks[i].write_all(payload),
    )?;
    for ((id, span), sink) in ids.iter().zip(&requests).zip(&mut sinks) {
        sink.flush()?;
        eprintln!("reply {id}: {} bytes", span.end - span.start);
    }
    eprintln!(
        "batch logical_reads={} bytes_read={} bytes_emitted={} seeks={} peak_payload={} bill={} file_index_bytes={} request_count={} plan_index_bytes={}",
        plan.reads.len(),
        meter.read,
        meter.emitted,
        meter.seeks,
        meter.peak,
        tariff.charge(plan.reads.len() as u64, meter.read),
        size_of_val(ends.as_slice()),
        requests.len(),
        size_of_val(plan.reads.as_slice())
    );
    print_work("direct", plan.direct, tariff);
    if let Some(work) = plan.bounding {
        print_work("bounding", work, tariff);
    } else {
        eprintln!("bounding unavailable under file, permission or length limits");
    }
    Ok(())
}

fn parse_requests(input: &str) -> io::Result<(Vec<&str>, Vec<Span>)> {
    let mut ids = Vec::new();
    let mut used = BTreeSet::new();
    let mut requests = Vec::new();
    for line in input.lines().filter(|line| !line.trim().is_empty()) {
        let mut fields = line.split_whitespace();
        let id = fields.next().unwrap();
        request_id(id, &mut used)?;
        let (start, len) = pair(fields)?;
        let end = start
            .checked_add(len)
            .ok_or_else(|| invalid("request end exceeds u64"))?;
        ids.push(id);
        requests.push(start..end);
    }
    Ok((ids, requests))
}

fn request_id<'a>(id: &'a str, used: &mut BTreeSet<&'a str>) -> io::Result<&'a str> {
    if id.is_empty()
        || !id
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-')
        || !used.insert(id)
    {
        return Err(invalid("request IDs must be safe and unique"));
    }
    Ok(id)
}

fn parse_permissions(input: &str) -> io::Result<Vec<Span>> {
    input
        .lines()
        .filter(|line| !line.trim().is_empty())
        .map(|line| {
            let (start, end) = pair(line.split_whitespace())?;
            Ok(start..end)
        })
        .collect()
}

fn pair(mut fields: std::str::SplitWhitespace<'_>) -> io::Result<(u64, u64)> {
    let a = number(fields.next().unwrap_or_default())?;
    let b = number(fields.next().unwrap_or_default())?;
    if fields.next().is_some() {
        return Err(invalid("unexpected manifest field"));
    }
    Ok((a, b))
}

fn print_work(name: &str, work: Work, tariff: Tariff) {
    eprintln!(
        "{name} logical_reads={} bytes_read={} bill={}",
        work.reads,
        work.bytes,
        tariff.charge(work.reads, work.bytes)
    );
}

#[cfg(test)]
#[path = "batch/tests.rs"]
mod tests;
