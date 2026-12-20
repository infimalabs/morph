use super::{Bill, invalid};
use morph::partition::Partition;
use std::{fs, io, path::Path};

const STREAM_BYTES: usize = 32;
pub(super) type Stream = [u8; STREAM_BYTES];
const WORD: usize = size_of::<u64>();
const INDEX: usize = size_of::<u32>();
const STAMP: usize = size_of::<Stream>() + WORD;
const LOCAL_BYTE: usize = STAMP + 1 + INDEX + WORD;
const LOCAL_END: usize = STAMP + 1;

pub(super) struct Manifest {
    pub(super) stream: Stream,
    pub(super) revision: u64,
    pub(super) ends: Vec<u64>,
}

impl Manifest {
    pub(super) fn write(&self, file: &Path) -> io::Result<usize> {
        let mut wire = Vec::with_capacity(STAMP + WORD * self.ends.len());
        wire.extend(self.stream);
        wire.extend(self.revision.to_le_bytes());
        for end in &self.ends {
            wire.extend(end.to_le_bytes());
        }
        fs::write(file, &wire)?;
        Ok(wire.len())
    }

    pub(super) fn read(file: &Path, bill: &mut Bill) -> io::Result<Self> {
        let wire = fs::read(file)?;
        bill.manifest += wire.len();
        let (stream, rest) = wire
            .split_first_chunk::<STREAM_BYTES>()
            .ok_or_else(|| invalid("short manifest"))?;
        let (revision, rest) = rest
            .split_first_chunk::<WORD>()
            .ok_or_else(|| invalid("missing manifest revision"))?;
        let (ends, extra) = rest.as_chunks::<WORD>();
        if ends.is_empty() || !extra.is_empty() {
            return Err(invalid("manifest must end in one or more extent words"));
        }
        let ends: Vec<_> = ends.iter().copied().map(u64::from_le_bytes).collect();
        if Partition::from_ends(&ends).is_none() {
            return Err(invalid("manifest ends must be nondecreasing"));
        }
        Ok(Self {
            stream: *stream,
            revision: u64::from_le_bytes(*revision),
            ends,
        })
    }

    pub(super) fn view(&self) -> Partition<'_> {
        Partition::from_ends(&self.ends).expect("validated manifest")
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum Next {
    Byte(usize, u64),
    End,
}

impl Next {
    pub(super) fn at(view: Partition<'_>, next: u64) -> io::Result<Self> {
        if next == view.total() {
            return Ok(Self::End);
        }
        view.locate(next)
            .map(|(chunk, offset)| Self::Byte(chunk, offset))
            .ok_or_else(|| invalid("cursor exceeds stream length"))
    }

    pub(super) fn translate(
        self,
        old: Partition<'_>,
        new: Partition<'_>,
    ) -> io::Result<(u64, Self)> {
        match self {
            Self::End if old.total() == new.total() => Ok((new.total(), Self::End)),
            Self::End => Err(invalid("stream length changed")),
            Self::Byte(i, off) => {
                let point = old
                    .point((i, off))
                    .ok_or_else(|| invalid("cursor is not a source byte"))?;
                let (cell, offset) = point
                    .locate(new)
                    .map_err(|_| invalid("stream length changed"))?;
                let address = Self::Byte(cell, offset.exact().unwrap());
                Ok((point.exact().unwrap(), address))
            }
        }
    }
}

pub(super) fn write_local(file: &Path, manifest: &Manifest, next: Next) -> io::Result<()> {
    let mut wire = Vec::with_capacity(LOCAL_BYTE);
    wire.extend(manifest.stream);
    wire.extend(manifest.revision.to_le_bytes());
    match next {
        Next::End => wire.push(0),
        Next::Byte(i, off) => {
            wire.push(1);
            let i = u32::try_from(i).map_err(|_| invalid("chunk index exceeds cursor format"))?;
            wire.extend(i.to_le_bytes());
            wire.extend(off.to_le_bytes());
        }
    }
    fs::write(file, wire)
}

pub(super) fn read_local(file: &Path, old: &Manifest, bill: &mut Bill) -> io::Result<Next> {
    let wire = fs::read(file)?;
    bill.cursor += wire.len();
    let (stamp, body) = wire
        .split_first_chunk::<STAMP>()
        .ok_or_else(|| invalid("short local cursor"))?;
    let (stream, revision) = stamp.split_at(STREAM_BYTES);
    if stream != old.stream || revision != old.revision.to_le_bytes() {
        return Err(invalid(
            "local cursor needs its source stream and index revision",
        ));
    }
    match body.split_first() {
        Some((&0, [])) if wire.len() == LOCAL_END => Ok(Next::End),
        Some((&1, fields)) if wire.len() == LOCAL_BYTE => {
            let (i, off) = fields.split_at(INDEX);
            Ok(Next::Byte(
                u32::from_le_bytes(i.try_into().unwrap()) as usize,
                u64::from_le_bytes(off.try_into().unwrap()),
            ))
        }
        _ => Err(invalid("malformed local cursor")),
    }
}

pub(super) fn write_absolute(file: &Path, stream: Stream, offset: u64) -> io::Result<()> {
    let mut wire = [0; STAMP];
    wire[..STREAM_BYTES].copy_from_slice(&stream);
    wire[STREAM_BYTES..].copy_from_slice(&offset.to_le_bytes());
    fs::write(file, wire)
}

pub(super) fn read_absolute(file: &Path, bill: &mut Bill) -> io::Result<(Stream, u64)> {
    let wire = fs::read(file)?;
    bill.cursor += wire.len();
    let wire: [u8; STAMP] = wire
        .try_into()
        .map_err(|_| invalid("malformed absolute cursor"))?;
    let (stream, offset) = wire.split_at(STREAM_BYTES);
    Ok((
        stream.try_into().unwrap(),
        u64::from_le_bytes(offset.try_into().unwrap()),
    ))
}
