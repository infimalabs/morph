//! A byte cursor's layout can expire while its logical stream stays the same.
use std::{
    ffi::OsString,
    fs::{self, File},
    io::{self, Read, Write},
    path::{Path, PathBuf},
    sync::atomic::{AtomicU64, Ordering},
    time::{SystemTime, UNIX_EPOCH},
};

use super::range::{invalid, number};
#[path = "repack/checkpoint.rs"]
mod checkpoint;
#[path = "../../src/test_support/sha256.rs"]
mod sha256;
#[cfg(test)]
#[path = "repack/tests.rs"]
mod tests;
use checkpoint::{Manifest, Next, Stream};

const MANIFEST: &str = "manifest.bin";
const USAGE: &str = "usage: flow --repack [CUT [FILE]]";
const DEFAULT_CUT: u64 = 3; // inside a UTF-8 sequence and a binary record
const MAX_INPUT: u64 = 1 << 20;
const GENERATED: &[u8] = b"\0A\xf0\x9f\x92\xa7\xff\n\0B";
const OLD: u64 = 1;
const NEW: u64 = 2;

#[derive(Debug, Default, Eq, PartialEq)]
struct Bill {
    cursor: usize,
    manifest: usize,
    checked: usize,
    opens: usize,
    maps: usize,
}

struct Scratch(PathBuf);

impl Scratch {
    fn new() -> io::Result<Self> {
        static SERIAL: AtomicU64 = AtomicU64::new(0);
        let nonce = SERIAL.fetch_add(1, Ordering::Relaxed);
        let stamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let root = std::env::temp_dir().join(format!(
            "morph-repack-{}-{stamp}-{nonce}",
            std::process::id()
        ));
        fs::create_dir(&root)?;
        Ok(Self(root))
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn chunk(root: &Path, index: usize) -> PathBuf {
    root.join(format!("chunk-{index}"))
}

fn publish(
    root: &Path,
    bytes: &[u8],
    cuts: &[usize],
    stream: Stream,
    revision: u64,
) -> io::Result<(Manifest, usize)> {
    fs::create_dir(root)?;
    let ends: Vec<_> = cuts
        .iter()
        .copied()
        .map(|e| e.min(bytes.len()))
        .chain([bytes.len()])
        .map(|e| e as u64)
        .collect();
    let manifest = Manifest {
        stream,
        revision,
        ends,
    };
    let view = manifest.view();
    for i in 0..manifest.ends.len() {
        let part = view.range(i).unwrap();
        fs::write(
            chunk(root, i),
            &bytes[part.start as usize..part.end as usize],
        )?;
    }
    let written = manifest.write(&root.join(MANIFEST))?;
    Ok((manifest, written))
}

fn verify(root: &Path, manifest: &Manifest, bill: &mut Bill) -> io::Result<Vec<u8>> {
    let total = manifest.view().total();
    if total > MAX_INPUT {
        return Err(invalid("fixture is limited to one MiB"));
    }
    let mut payload = vec![0; total as usize];
    let mut start = 0;
    for (i, &end) in manifest.ends.iter().enumerate() {
        let mut source = File::open(chunk(root, i))?;
        let stop = end as usize;
        if source.metadata()?.len() != end - start as u64 {
            return Err(invalid("chunk length differs from manifest"));
        }
        let target = &mut payload[start..stop];
        source.read_exact(target)?;
        bill.opens += 1;
        bill.checked += target.len();
        start = stop;
    }
    if sha256::digest(&payload) != manifest.stream {
        return Err(invalid("payload changed under the claimed stream identity"));
    }
    Ok(payload)
}

struct LocalResume {
    payload: Vec<u8>,
    next: usize,
    address: Next,
}

impl LocalResume {
    fn suffix(&self) -> &[u8] {
        &self.payload[self.next..]
    }
}

fn local(
    source_manifest: &Path,
    target: &Path,
    cursor: &Path,
    bill: &mut Bill,
) -> io::Result<LocalResume> {
    let old = Manifest::read(source_manifest, bill)?;
    let checkpoint = checkpoint::read_local(cursor, &old, bill)?;
    let new = Manifest::read(&target.join(MANIFEST), bill)?;
    if new.stream != old.stream {
        return Err(invalid("target manifest names a different logical stream"));
    }
    let payload = verify(target, &new, bill)?;
    let next = checkpoint.rank(old.view())?;
    let address = Next::at(new.view(), next)?;
    bill.maps += 2 * usize::from(checkpoint != Next::End);
    Ok(LocalResume {
        payload,
        next: next as usize,
        address,
    })
}

fn absolute(target: &Path, cursor: &Path, bill: &mut Bill) -> io::Result<(Vec<u8>, usize)> {
    let (stream, offset) = checkpoint::read_absolute(cursor, bill)?;
    let manifest = Manifest::read(&target.join(MANIFEST), bill)?;
    if manifest.stream != stream || offset > manifest.view().total() {
        return Err(invalid("absolute cursor is outside its logical stream"));
    }
    let payload = verify(target, &manifest, bill)?;
    Ok((payload, offset as usize))
}

fn replay(bytes: &[u8], cut: u64, mut output: impl Write) -> io::Result<()> {
    let scratch = Scratch::new()?;
    let old = scratch.0.join("old");
    let new = scratch.0.join("new");
    let stream = sha256::digest(bytes);
    let (opening, old_manifest_bytes) = publish(&old, bytes, &[2, 2, 5], stream, OLD)?;
    let (_, new_manifest_bytes) = publish(&new, bytes, &[1, 4, 4, 7], stream, NEW)?;
    let opening_next = Next::at(opening.view(), cut)?;
    let saved_local = scratch.0.join("local.bin");
    let saved_absolute = scratch.0.join("absolute.bin");
    checkpoint::write_local(&saved_local, &opening, opening_next)?;
    checkpoint::write_absolute(&saved_absolute, stream, cut)?;
    let mut prefix_bill = Bill::default();
    let mut prefix = verify(&old, &opening, &mut prefix_bill)?;
    prefix.truncate(cut as usize);
    for i in 0..opening.ends.len() {
        fs::remove_file(chunk(&old, i))?;
    }
    let mut l = Bill::default();
    let local = local(&old.join(MANIFEST), &new, &saved_local, &mut l)?;
    let mut a = Bill::default();
    let (absolute, absolute_next) = absolute(&new, &saved_absolute, &mut a)?;
    assert_eq!(local.suffix(), &absolute[absolute_next..]);
    assert!(prefix.iter().chain(local.suffix()).eq(bytes));
    output.write_all(local.suffix())?;
    output.flush()?;
    eprintln!(
        "cut={cut} local={opening_next:?} -> {:?}; payload written={} (old/new), manifests written={old_manifest_bytes}/{new_manifest_bytes}, prefix consumed={}",
        local.address,
        2 * bytes.len(),
        prefix.len()
    );
    eprintln!("prefix verification: {prefix_bill:?}");
    eprintln!(
        "local: {l:?}; absolute: {a:?}; suffix={} bytes; seeks=0 (validated snapshot buffered)",
        local.suffix().len()
    );
    Ok(())
}

pub(super) fn run(mut args: impl Iterator<Item = OsString>) -> io::Result<()> {
    let cut = args
        .next()
        .map(|text| text.to_str().ok_or_else(|| invalid(USAGE)).and_then(number))
        .transpose()?
        .unwrap_or(DEFAULT_CUT);
    let input = args.next();
    if args.next().is_some() {
        return Err(invalid(USAGE));
    }
    let bytes = match input {
        Some(path) => {
            let mut bytes = Vec::new();
            File::open(path)?
                .take(MAX_INPUT + 1)
                .read_to_end(&mut bytes)?;
            if bytes.len() as u64 > MAX_INPUT {
                return Err(invalid("fixture is limited to one MiB"));
            }
            bytes
        }
        None => return replay(GENERATED, cut, io::stdout().lock()),
    };
    replay(&bytes, cut, io::stdout().lock())
}
