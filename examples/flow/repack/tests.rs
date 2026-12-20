use super::*;

const OLD_CUTS: [usize; 3] = [2, 2, 5];
const NEW_CUTS: [usize; 4] = [1, 4, 4, 7];
const LOCAL_BYTE_CURSOR: usize = 53;
const LOCAL_EOF_CURSOR: usize = 41;
const ABSOLUTE_CURSOR: usize = 40;
const BOTH_MANIFESTS: usize = 152;
const TARGET_MANIFEST: usize = 80;

struct Fixture {
    scratch: Scratch,
    new: PathBuf,
    manifest: PathBuf,
    opening: Manifest,
}

impl Fixture {
    fn new(data: &[u8]) -> Self {
        let scratch = Scratch::new().unwrap();
        let old = scratch.0.join("old");
        let new = scratch.0.join("new");
        let stream = sha256::digest(data);
        let (opening, _) = publish(&old, data, &OLD_CUTS, stream, OLD).unwrap();
        publish(&new, data, &NEW_CUTS, stream, NEW).unwrap();
        for i in 0..opening.ends.len() {
            fs::remove_file(chunk(&old, i)).unwrap();
        }
        Self {
            scratch,
            new,
            manifest: old.join(MANIFEST),
            opening,
        }
    }

    fn cursors(&self, old: Next, offset: u64) -> (PathBuf, PathBuf) {
        let native = self.scratch.0.join("native");
        let flat = self.scratch.0.join("flat");
        checkpoint::write_local(&native, &self.opening, old).unwrap();
        checkpoint::write_absolute(&flat, self.opening.stream, offset).unwrap();
        (native, flat)
    }
}

// Deliberately no Partition operations: walk the literal array of cuts.
fn address(n: usize, at: usize, cuts: &[usize]) -> Next {
    if at == n {
        return Next::End;
    }
    let mut start = 0;
    for (i, end) in cuts.iter().copied().chain([n]).enumerate() {
        let end = end.min(n);
        if at < end {
            return Next::Byte(i, (at - start) as u64);
        }
        start = end;
    }
    unreachable!()
}

#[test]
fn repack_every_cut_matches_literal_bytes_after_retiring_the_opening() {
    for bytes in [GENERATED, &b"\xff\0"[..], &b""[..]] {
        let f = Fixture::new(bytes);
        for cut in 0..=bytes.len() {
            let old = address(bytes.len(), cut, &OLD_CUTS);
            let (native, flat) = f.cursors(old, cut as u64);
            let mut l = Bill::default();
            let r = local(&f.manifest, &f.new, &native, &mut l).unwrap();
            let mut a = Bill::default();
            let (literal, offset) = absolute(&f.new, &flat, &mut a).unwrap();
            assert_eq!(r.address, address(bytes.len(), cut, &NEW_CUTS));
            assert!(bytes[..cut].iter().chain(r.suffix()).eq(bytes));
            assert_eq!(&literal[offset..], &bytes[cut..]);
            assert_eq!(
                (l.checked, a.checked, l.opens, a.opens),
                (
                    bytes.len(),
                    bytes.len(),
                    NEW_CUTS.len() + 1,
                    NEW_CUTS.len() + 1
                )
            );
            assert_eq!(
                (l.cursor, a.cursor, l.manifest, a.manifest),
                (
                    if old == Next::End {
                        LOCAL_EOF_CURSOR
                    } else {
                        LOCAL_BYTE_CURSOR
                    },
                    ABSOLUTE_CURSOR,
                    BOTH_MANIFESTS,
                    TARGET_MANIFEST,
                )
            );
            assert_eq!((l.maps, a.maps), (if old == Next::End { 0 } else { 2 }, 0));
        }
    }
    // Actual old-prefix reads and actual emission take the same path as CLI.
    let mut output = Vec::new();
    replay(GENERATED, DEFAULT_CUT, &mut output).unwrap();
    assert_eq!(output, GENERATED[DEFAULT_CUT as usize..]);
}

#[test]
fn repack_needs_the_source_revision_but_absolute_needs_only_the_stream() {
    let f = Fixture::new(GENERATED);
    let (native, flat) = f.cursors(Next::Byte(0, 1), 1);
    let another_revision = f.new.join(MANIFEST);
    let mut bill = Bill::default();
    let error = local(&another_revision, &f.new, &native, &mut bill)
        .err()
        .unwrap();
    assert!(error.to_string().contains("index revision"));
    assert_eq!(bill.opens, 0);
    fs::remove_file(&f.manifest).unwrap();
    let error = local(&f.manifest, &f.new, &native, &mut Bill::default())
        .err()
        .unwrap();
    assert_eq!(error.kind(), io::ErrorKind::NotFound);
    let (bytes, offset) = absolute(&f.new, &flat, &mut Bill::default()).unwrap();
    assert_eq!(&bytes[offset..], &GENERATED[1..]);
}

#[test]
fn repack_refuses_equal_length_rewrites_and_nonerasing_cursor_errors() {
    let f = Fixture::new(GENERATED);
    let invalid_address = Next::Byte(1, 0); // old empty chunk
    let (native, flat) = f.cursors(invalid_address, GENERATED.len() as u64 + 1);
    let mut bill = Bill::default();
    let error = local(&f.manifest, &f.new, &native, &mut bill)
        .err()
        .unwrap();
    assert!(error.to_string().contains("not a source byte"));
    assert_eq!(bill.opens, 0);
    assert!(absolute(&f.new, &flat, &mut Bill::default()).is_err());

    let (native, flat) = f.cursors(Next::End, GENERATED.len() as u64);
    fs::write(chunk(&f.new, 0), b"X").unwrap(); // same extent; different logical payload
    let error = local(&f.manifest, &f.new, &native, &mut Bill::default())
        .err()
        .unwrap();
    assert!(error.to_string().contains("payload changed"));
    let error = absolute(&f.new, &flat, &mut Bill::default()).unwrap_err();
    assert!(error.to_string().contains("payload changed"));

    let mut changed = GENERATED.to_vec();
    changed[0] = b'X';
    let revised = f.scratch.0.join("rewritten");
    publish(&revised, &changed, &NEW_CUTS, sha256::digest(&changed), NEW).unwrap();
    let mut bill = Bill::default();
    assert!(local(&f.manifest, &revised, &native, &mut bill).is_err());
    assert!(absolute(&revised, &flat, &mut bill).is_err());
    assert_eq!(bill.opens, 0);
}

#[test]
fn repack_rejects_a_different_extent_even_for_eof_before_payload_access() {
    let f = Fixture::new(GENERATED);
    let target = f.new.join(MANIFEST);
    let mut bill = Bill::default();
    let mut manifest = Manifest::read(&target, &mut bill).unwrap();
    *manifest.ends.last_mut().unwrap() += 1;
    manifest.write(&target).unwrap();
    for old in [Next::Byte(0, 0), Next::End] {
        let (native, _) = f.cursors(old, 0);
        let error = local(&f.manifest, &f.new, &native, &mut bill)
            .err()
            .unwrap();
        assert_eq!(error.to_string(), "stream length changed");
        assert_eq!(bill.opens, 0);
    }
}
