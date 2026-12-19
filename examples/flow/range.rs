//! Deliver raw bytes from one caller-versioned ordered collection of files.
use morph::partition::Partition;
use std::{
    ffi::OsString,
    fs::{self, File},
    io::{self, Read, Seek, SeekFrom, Write},
    ops::Range,
    path::Path,
};

#[path = "range/batch.rs"]
pub(super) mod batch;

const CHUNK: usize = 8192;
type Span = Range<u64>;

const USAGE: &str = "usage: flow --range SNAPSHOT START END LIMIT FILE...
       flow --resume-range SNAPSHOT CHECKPOINT LIMIT FILE...";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Reply {
    next: u64,
    end: u64,
}

impl Reply {
    fn resume(snapshot: &str, checkpoint: &str) -> io::Result<Self> {
        let mut fields = checkpoint.split(':');
        if fields.next() != Some(snapshot) || fields.next() != Some("byte") {
            return Err(invalid("checkpoint snapshot or unit does not match"));
        }
        let next = number(fields.next().unwrap_or_default())?;
        let end = number(fields.next().unwrap_or_default())?;
        if fields.next().is_some() {
            return Err(invalid("unexpected checkpoint field"));
        }
        Ok(Self { next, end })
    }
}

#[derive(Default)]
struct Bill {
    peak: usize,
    opens: usize,
    seeks: usize,
    reads: usize,
    writes: usize,
    bytes_read: u64,
    bytes_written: u64,
}

pub(super) fn invalid(message: &'static str) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidInput, message)
}

pub(super) fn number(text: &str) -> io::Result<u64> {
    text.parse()
        .map_err(|_| invalid("expected an unsigned byte count"))
}

fn validate(span: &Span, total: u64) -> io::Result<()> {
    if span.start > span.end || span.end > total {
        return Err(invalid("range is outside the frozen byte view"));
    }
    Ok(())
}

// Only validated ranges reach here. Empty files have no address to visit.
fn pieces(view: Partition<'_>, mut span: Span) -> impl Iterator<Item = (usize, u64, Span)> {
    std::iter::from_fn(move || {
        if span.is_empty() {
            return None;
        }
        let (file, offset) = view.locate(span.start).unwrap();
        let end = view.range(file).unwrap().end.min(span.end);
        let start = std::mem::replace(&mut span.start, end);
        Some((file, offset, start..end))
    })
}

enum Fill {
    Available,
    Exact,
}

fn transfer<R: Read + Seek>(
    view: Partition<'_>,
    reads: &[Span],
    mut open: impl FnMut(usize) -> io::Result<R>,
    fill: Fill,
    bill: &mut Bill,
    mut consume: impl FnMut(u64, &[u8], &mut Bill) -> io::Result<()>,
) -> io::Result<()> {
    let mut buf = [0; CHUNK];
    for (file, offset, mut part) in reads.iter().flat_map(|r| pieces(view, r.clone())) {
        bill.opens += 1;
        let mut source = open(file)?;
        if offset != 0 {
            bill.seeks += 1;
            source.seek(SeekFrom::Start(offset))?;
        }
        while part.start < part.end {
            let want = (part.end - part.start).min(CHUNK as u64) as usize;
            let mut n = 0;
            while n < want {
                bill.reads += 1;
                let read = match source.read(&mut buf[n..want]) {
                    Err(e) if e.kind() == io::ErrorKind::Interrupted => continue,
                    Ok(0) => {
                        return Err(io::Error::new(
                            io::ErrorKind::UnexpectedEof,
                            "source ended inside frozen file extent",
                        ));
                    }
                    result => result?,
                };
                bill.bytes_read += read as u64;
                n += read;
                if matches!(fill, Fill::Available) {
                    break;
                }
            }
            bill.peak = bill.peak.max(n);
            consume(part.start, &buf[..n], bill)?;
            part.start += n as u64;
        }
    }
    Ok(())
}

fn copy_reply<R: Read + Seek>(
    view: Partition<'_>,
    open: impl FnMut(usize) -> io::Result<R>,
    reply: &mut Reply,
    allowance: u64,
    sink: &mut impl Write,
    bill: &mut Bill,
) -> io::Result<()> {
    validate(&(reply.next..reply.end), view.total())?;
    let stop = reply.end.min(reply.next.saturating_add(allowance));
    transfer(
        view,
        std::slice::from_ref(&(reply.next..stop)),
        open,
        Fill::Available,
        bill,
        |_, mut pending, bill| {
            while !pending.is_empty() {
                bill.writes += 1;
                let written = match sink.write(pending) {
                    Err(e) if e.kind() == io::ErrorKind::Interrupted => continue,
                    result => result?,
                };
                if written == 0 {
                    return Err(io::Error::new(
                        io::ErrorKind::WriteZero,
                        "sink did not acknowledge a byte",
                    ));
                }
                bill.bytes_written += written as u64;
                reply.next += written as u64;
                pending = &pending[written..];
            }
            Ok(())
        },
    )
}

fn file_len(path: &Path) -> io::Result<u64> {
    let metadata = fs::metadata(path)?;
    if !metadata.is_file() {
        return Err(invalid("expected a regular file"));
    }
    Ok(metadata.len())
}

fn file_ends(files: &[OsString]) -> io::Result<Vec<u64>> {
    let mut ends = Vec::with_capacity(files.len());
    let mut total = 0u64;
    for path in files {
        total = total
            .checked_add(file_len(path.as_ref())?)
            .ok_or_else(|| invalid("file extents exceed u64"))?;
        ends.push(total);
    }
    Ok(ends)
}

pub(super) fn run(resume: bool, mut args: impl Iterator<Item = OsString>) -> io::Result<()> {
    let mut take = || {
        args.next()
            .and_then(|a| a.into_string().ok())
            .ok_or_else(|| invalid(USAGE))
    };
    let snapshot = take()?;
    if snapshot.is_empty() || snapshot.contains([':', '\n', '\r']) {
        return Err(invalid(
            "snapshot must be nonempty and contain no colon or newline",
        ));
    }
    let mut reply = if resume {
        Reply::resume(&snapshot, &take()?)?
    } else {
        Reply {
            next: number(&take()?)?,
            end: number(&take()?)?,
        }
    };
    let allowance = number(&take()?)?;
    let files: Vec<_> = args.collect();
    if files.is_empty() {
        return Err(invalid(USAGE));
    }
    let mut bill = Bill::default();
    let ends = file_ends(&files)?;
    let view = Partition::from_ends(&ends).unwrap();
    let mut out = io::stdout().lock();
    let result = copy_reply(
        view,
        |i| File::open(&files[i]),
        &mut reply,
        allowance,
        &mut out,
        &mut bill,
    );
    out.flush()?;
    // Publish a resumable checkpoint only after successful delivery to stdout.
    result?;
    let checkpoint = format!("{snapshot}:byte:{}:{}", reply.next, reply.end);
    eprintln!("resume={checkpoint}");
    eprintln!(
        "payload_read={} payload_written={} metadata_calls={} index_bytes={} checkpoint_bytes={} opens={} seeks={} reads={} writes={}",
        bill.bytes_read,
        bill.bytes_written,
        files.len(),
        size_of_val(ends.as_slice()),
        checkpoint.len(),
        bill.opens,
        bill.seeks,
        bill.reads,
        bill.writes,
    );
    Ok(())
}

#[cfg(test)]
#[path = "range_tests.rs"]
mod tests;
