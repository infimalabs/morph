//! Deliver raw bytes from one caller-versioned ordered collection of files.
use morph::partition::Partition;
use std::{
    ffi::OsString,
    fs::{self, File},
    io::{self, Read, Seek, SeekFrom, Write},
};

#[path = "range/batch.rs"]
pub(super) mod batch;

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
    metadata: usize,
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

fn copy_reply<R: Read + Seek>(
    view: Partition<'_>,
    mut open: impl FnMut(usize) -> io::Result<R>,
    reply: &mut Reply,
    allowance: u64,
    sink: &mut impl Write,
    bill: &mut Bill,
) -> io::Result<()> {
    if reply.next > reply.end || reply.end > view.total() {
        return Err(invalid("range is outside the frozen byte view"));
    }
    let stop = reply.end.min(reply.next.saturating_add(allowance));
    let mut buf = [0; 8192];
    while reply.next < stop {
        let (file, mut offset) = view.locate(reply.next).unwrap();
        let file_stop = view.range(file).unwrap().end.min(stop);
        bill.opens += 1;
        let mut source = open(file)?;
        if offset != 0 {
            bill.seeks += 1;
            source.seek(SeekFrom::Start(offset))?;
        }
        while reply.next < file_stop {
            let want = (file_stop - reply.next).min(buf.len() as u64) as usize;
            bill.reads += 1;
            let read = match source.read(&mut buf[..want]) {
                Err(e) if e.kind() == io::ErrorKind::Interrupted => continue,
                result => result?,
            };
            if read == 0 {
                return Err(io::Error::new(
                    io::ErrorKind::UnexpectedEof,
                    "source ended inside frozen file extent",
                ));
            }
            bill.bytes_read += read as u64;
            let mut pending = &buf[..read];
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
                offset += written as u64;
                // The byte just accepted exists even if the next one is an extent end.
                reply.next = view.rank((file, offset - 1)).unwrap() + 1;
                pending = &pending[written..];
            }
        }
    }
    Ok(())
}

fn file_ends(files: &[OsString]) -> io::Result<Vec<u64>> {
    let mut ends = Vec::with_capacity(files.len());
    let mut total = 0u64;
    for path in files {
        let metadata = fs::metadata(path)?;
        if !metadata.is_file() {
            return Err(invalid("expected a regular file"));
        }
        total = total
            .checked_add(metadata.len())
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
    let mut bill = Bill {
        metadata: files.len(),
        ..Bill::default()
    };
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
        bill.metadata,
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
