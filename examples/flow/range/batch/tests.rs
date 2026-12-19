use super::*;
use crate::range::CHUNK;
use std::{
    cell::RefCell,
    io::{Cursor, SeekFrom},
};

fn literal(bytes: &[u64], tariff: Tariff) -> (u128, u64) {
    let Some((&first, _)) = bytes.split_first() else {
        return (0, 0);
    };
    bytes
        .iter()
        .enumerate()
        .take_while(|&(_, &end)| tariff.limit.is_none_or(|cap| end - first < cap))
        .map(|(i, &end)| {
            let (price, reads) = literal(&bytes[i + 1..], tariff);
            (price + tariff.charge(1, end - first + 1), reads + 1)
        })
        .min()
        .unwrap()
}

#[test]
fn batch_segmentation_matches_literal_byte_partitions() {
    let view = Partition::from_ends(&[7]).unwrap();
    let permits = std::slice::from_ref(&(0..7));
    for bits in 0..128 {
        let bytes = (0..7).filter(|i| bits & (1 << i) != 0).collect::<Vec<_>>();
        let requests = bytes.iter().map(|&i| i..i + 1).collect::<Vec<_>>();
        for limit in [None, Some(1), Some(2), Some(3), Some(4), Some(6)] {
            for fixed in [0, 1, 2, 3, 5] {
                for byte in [0, 1, 2] {
                    let tariff = Tariff { fixed, byte, limit };
                    let calculated = plan(view, &requests, permits, tariff).unwrap();
                    let read_count = calculated.reads.len() as u64;
                    let len = calculated.reads.iter().map(|s| s.end - s.start).sum();
                    assert_eq!(
                        (tariff.charge(read_count, len), read_count),
                        literal(&bytes, tariff)
                    );
                    for &i in &bytes {
                        assert_eq!(
                            calculated.reads.iter().filter(|s| s.contains(&i)).count(),
                            1
                        );
                    }
                }
            }
        }
    }
    let tariff = Tariff {
        fixed: 3,
        byte: 1,
        limit: Some(4),
    };
    let requests = [0..1, 3..4, 5..6];
    assert_eq!(
        plan(view, &requests, permits, tariff).unwrap().reads,
        [0..1, 3..6]
    );
    let tie = plan(
        view,
        &[0..1, 4..5],
        permits,
        Tariff {
            limit: None,
            ..tariff
        },
    )
    .unwrap();
    // This three-byte gap costs exactly one call.
    assert_eq!((tie.reads.len(), &tie.reads[0]), (1, &(0..5)));
    assert_eq!(tie.direct, Work { reads: 2, bytes: 2 });
    assert_eq!(tie.bounding, Some(Work { reads: 1, bytes: 5 }));
    let single = plan(view, std::slice::from_ref(&(4..5)), permits, tariff).unwrap();
    assert_eq!((single.reads.len(), &single.reads[0]), (1, &(4..5)));
    assert_eq!(single.bounding, Some(single.direct));
}

struct Audit<'a> {
    file: usize,
    cursor: Cursor<&'a [u8]>,
    trace: &'a RefCell<Vec<(usize, Span)>>,
}

impl Read for Audit<'_> {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        let start = self.cursor.position();
        let n = self.cursor.read(buf)?;
        self.trace
            .borrow_mut()
            .push((self.file, start..start + n as u64));
        Ok(n)
    }
}

impl Seek for Audit<'_> {
    fn seek(&mut self, at: SeekFrom) -> io::Result<u64> {
        self.cursor.seek(at)
    }
}

#[test]
fn batch_dispatch_excludes_authorized_and_forbidden_gap_bytes() {
    let files: [&[u8]; 3] = [b"A\0x\xffB!YZ", b"", b"\xe2\x82\xac\0end"];
    let direct = files.concat();
    let view = Partition::from_ends(&[8, 8, 15]).unwrap();
    let requests = [6..11, 0..2, 6..11, 3..5, 7..12, 15..15];
    let permits = parse_permissions("6 15\n0 2\n2 5", view.total()).unwrap();
    let tariff = Tariff {
        fixed: 20,
        byte: 1,
        limit: None,
    };
    let plan = plan(view, &requests, &permits, tariff).unwrap();
    assert_eq!(plan.reads, [0..5, 6..8, 8..12]);
    assert_eq!(plan.bounding, None);
    assert_eq!(
        plan.direct,
        Work {
            reads: 8,
            bytes: 19
        }
    );
    let mut replies = vec![Vec::new(); requests.len()];
    let trace = RefCell::new(Vec::new());
    let meter = deliver(
        view,
        &plan.reads,
        &requests,
        |file| {
            Ok(Audit {
                file,
                cursor: Cursor::new(files[file]),
                trace: &trace,
            })
        },
        |i, payload| {
            replies[i].extend_from_slice(payload);
            Ok(())
        },
    )
    .unwrap();
    for (span, reply) in requests.iter().zip(replies) {
        assert_eq!(reply, direct[span.start as usize..span.end as usize]);
    }
    assert_eq!(trace.into_inner(), [(0, 0..5), (0, 6..8), (2, 0..4)]);
    assert_eq!(
        (
            meter.bytes_read,
            meter.bytes_written,
            meter.seeks,
            meter.peak
        ),
        (11, 19, 1, 5)
    );
    let error = super::plan(view, std::slice::from_ref(&(4..7)), &permits, tariff)
        .err()
        .unwrap();
    assert_eq!(error.kind(), io::ErrorKind::PermissionDenied);
}

#[test]
fn batch_batches_stream_multiple_chunks_to_independent_sinks() {
    let input = (0..CHUNK + 3).map(|i| (i % 251) as u8).collect::<Vec<_>>();
    let size = input.len() as u64;
    let ends = [size];
    let view = Partition::from_ends(&ends).unwrap();
    let requests = [CHUNK as u64 - 1..size, 1..size - 1];
    let tariff = Tariff {
        fixed: 1,
        byte: 1,
        limit: None,
    };
    let plan = plan(view, &requests, std::slice::from_ref(&(0..size)), tariff).unwrap();
    let mut replies = [Vec::new(), Vec::new()];
    let meter = deliver(
        view,
        &plan.reads,
        &requests,
        |_| Ok(Cursor::new(&input)),
        |i, payload| {
            replies[i].extend_from_slice(payload);
            Ok(())
        },
    )
    .unwrap();
    assert_eq!(replies[0], input[CHUNK - 1..]);
    assert_eq!(replies[1], input[1..input.len() - 1]);
    assert_eq!((meter.bytes_read, meter.peak), (size - 1, CHUNK));

    // Unlike a raw reply, batch sends only complete acquisition chunks.
    let mut sent = 0;
    let short = deliver(
        view,
        &plan.reads,
        &requests,
        |_| Ok(Cursor::new(&input[..CHUNK])),
        |_, payload| {
            sent += payload.len();
            Ok(())
        },
    );
    assert_eq!(short.err().unwrap().kind(), io::ErrorKind::UnexpectedEof);
    assert_eq!(sent, 0);
}
