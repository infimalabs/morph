use super::*;
use std::io::Cursor;

struct ShortSink {
    bytes: Vec<u8>,
    room: usize,
}

impl Write for ShortSink {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        let n = bytes.len().min(1).min(self.room);
        self.bytes.extend_from_slice(&bytes[..n]);
        self.room -= n;
        Ok(n)
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

#[test]
fn file_range_matches_every_small_concatenated_slice() {
    // File boundaries at 1 and 2 split this three-byte UTF-8 character.
    let cells: [&[u8]; 3] = [&[0xe2, 0, 1], &[0x82, 2, 0], &[0xac, 3, 0]];
    for lengths in (0..64usize).map(|k| [k / 16, k / 4 % 4, k % 4]) {
        let files = std::array::from_fn::<_, 3, _>(|i| &cells[i][..lengths[i]]);
        let direct = files.concat();
        let [a, b, c] = lengths.map(|n| n as u64);
        let ends = [a, a + b, a + b + c];
        let view = Partition::from_ends(&ends).unwrap();
        let open = |i| Ok(Cursor::new(files[i]));
        for start in 0..=direct.len() {
            for end in start..=direct.len() {
                for limit in 0..=end - start + 1 {
                    let mut reply = Reply {
                        next: start as u64,
                        end: end as u64,
                    };
                    let mut out = ShortSink {
                        bytes: Vec::new(),
                        room: end - start,
                    };
                    let mut bill = Bill::default();
                    copy_reply(view, open, &mut reply, limit as u64, &mut out, &mut bill).unwrap();
                    let next = end.min(start + limit);
                    assert_eq!(out.bytes, direct[start..next]);
                    assert_eq!(
                        reply,
                        Reply {
                            next: next as u64,
                            end: end as u64
                        }
                    );
                    assert_eq!(bill.bytes_read, (next - start) as u64);
                    assert_eq!(bill.bytes_written, bill.bytes_read);
                    copy_reply(view, open, &mut reply, u64::MAX, &mut out, &mut bill).unwrap();
                    assert_eq!(out.bytes, direct[start..end]);
                    assert_eq!(reply.next, end as u64);
                }
            }
        }
    }
}

#[test]
fn file_range_failures_preserve_the_acknowledged_address() {
    let view = Partition::from_ends(&[2, 2, 7]).unwrap();
    let files: [&[u8]; 3] = [b"ab", b"", b"cde\0g"];
    let open = |i| Ok(Cursor::new(files[i]));
    let mut bill = Bill::default();
    let mut reply = Reply { next: 1, end: 6 };
    let mut out = ShortSink {
        bytes: Vec::new(),
        room: 3,
    };
    let error = copy_reply(view, open, &mut reply, 9, &mut out, &mut bill).unwrap_err();
    assert_eq!(error.kind(), io::ErrorKind::WriteZero);
    assert_eq!(out.bytes, b"bcd");
    assert_eq!(reply, Reply { next: 4, end: 6 });
    assert_eq!((bill.bytes_read, bill.bytes_written), (5, 3));

    assert_eq!(Reply::resume("v1", "v1:byte:4:6").unwrap(), reply);
    assert!(Reply::resume("v2", "v1:byte:4:6").is_err());
    assert!(Reply::resume("v1", "v1:line:4:6").is_err());
    // Same lengths do not authenticate content under a reused snapshot name.
    let replacement: [&[u8]; 3] = [b"ab", b"", b"cdXYg"];
    let mut changed = Vec::new();
    copy_reply(
        view,
        |i| Ok(Cursor::new(replacement[i])),
        &mut reply,
        9,
        &mut changed,
        &mut bill,
    )
    .unwrap();
    assert_eq!(changed, b"XY");
    assert_eq!(reply.next, 6);

    let mut invalid = Reply { next: 1, end: 8 };
    let mut untouched = Vec::new();
    let error = copy_reply(
        view,
        open,
        &mut invalid,
        0,
        &mut untouched,
        &mut Bill::default(),
    )
    .unwrap_err();
    assert_eq!(error.kind(), io::ErrorKind::InvalidInput);
    assert_eq!(invalid.next, 1);
    assert!(untouched.is_empty());

    let mut truncated = Reply { next: 1, end: 7 };
    let short: [&[u8]; 3] = [b"ab", b"", b"c"];
    let error = copy_reply(
        view,
        |i| Ok(Cursor::new(short[i])),
        &mut truncated,
        9,
        &mut untouched,
        &mut Bill::default(),
    )
    .unwrap_err();
    assert_eq!(error.kind(), io::ErrorKind::UnexpectedEof);
    assert_eq!(untouched, b"bc");
    assert_eq!(truncated.next, 3);
}

#[test]
fn file_range_charges_reads_to_the_touched_files() {
    let ends = [1, 2, 3, 4, 5, 6, 7, 8];
    let mut bill = Bill::default();
    let mut reply = Reply { next: 6, end: 8 };
    let mut out = Vec::new();
    copy_reply(
        Partition::from_ends(&ends).unwrap(),
        |i| Ok(Cursor::new([b'a' + i as u8])),
        &mut reply,
        9,
        &mut out,
        &mut bill,
    )
    .unwrap();
    assert_eq!(out, b"gh");
    assert_eq!((bill.opens, bill.seeks, bill.reads), (2, 0, 2));
    let mut direct = Cursor::new(b"abcdefgh");
    direct.seek(SeekFrom::Start(6)).unwrap();
    let mut expected = [0; 2];
    direct.read_exact(&mut expected).unwrap();
    assert_eq!(out, expected);
}
