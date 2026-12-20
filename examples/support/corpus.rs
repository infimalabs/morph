//! Offline admission only. Callers that can fetch also include corpus/acquire.rs.
#[path = "corpus/derived.rs"]
pub(super) mod derived;
#[path = "corpus/manifest.rs"]
pub(super) mod manifest;
#[path = "../../src/test_support/sha256.rs"]
pub(super) mod sha256;
#[path = "sha512.rs"]
mod sha512;

use manifest::{BACK, FORWARD, Manifest, Object, Source, TRAIN, Text};
use std::{
    fmt::Write as _,
    fs::File,
    io::{self, Read, Write},
    path::{Path, PathBuf},
};

pub(super) fn invalid(message: impl Into<String>) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, message.into())
}

pub(super) fn hex(bytes: &[u8]) -> String {
    let mut out = String::with_capacity(bytes.len() * 2);
    for b in bytes {
        write!(out, "{b:02x}").unwrap();
    }
    out
}

fn bounded_read(path: &Path, limit: u64) -> io::Result<Vec<u8>> {
    let mut bytes = Vec::new();
    copy_bounded(&mut File::open(path)?, &mut bytes, limit)?;
    Ok(bytes)
}

pub(super) fn copy_bounded(
    input: &mut impl Read,
    output: &mut impl Write,
    limit: u64,
) -> io::Result<u64> {
    let length = io::copy(&mut input.take(limit), output)?;
    if length == limit && input.read(&mut [0])? != 0 {
        return Err(invalid(format!(
            "transfer exceeds its remaining {limit}-byte allowance"
        )));
    }
    Ok(length)
}

pub(super) fn read_text(dir: &Path, (file, _, size, expected): Text) -> io::Result<Vec<u8>> {
    let data = bounded_read(&dir.join(file), size)?;
    let actual = hex(&sha512::digest(&data));
    if actual != expected {
        return Err(invalid(format!(
            "{file}: expected SHA-512 {expected}, got {actual}"
        )));
    }
    Ok(data)
}

pub(super) fn verify_raw(dir: &Path, manifest: Manifest, objects: &[Object]) -> io::Result<()> {
    let mut used = 0;
    let mut digests = Vec::with_capacity(objects.len() * 32);
    for object in objects {
        let bytes = bounded_read(&dir.join(&object.file), manifest.size - used)
            .map_err(|e| invalid(format!("{}: {}: {e}", manifest.name, object.file)))?;
        used += bytes.len() as u64;
        digests.extend_from_slice(&sha256::digest(&bytes));
    }
    // A single file uses its own SHA-256; collections hash the ordered digests.
    let actual = if objects.len() == 1 {
        hex(&digests)
    } else {
        hex(&sha256::digest(&digests))
    };
    if actual != manifest.sha256 || used != manifest.size {
        return Err(invalid(format!(
            "{}: expected SHA-256 {} ({} bytes), got {actual} ({used} bytes)",
            manifest.name, manifest.sha256, manifest.size
        )));
    }
    Ok(())
}

pub(super) fn verify_text(dir: &Path, manifest: Manifest) -> io::Result<()> {
    if manifest.source == Source::Occupancy {
        for text in [TRAIN, BACK, FORWARD] {
            read_text(dir, text)?;
        }
    }
    for &(file, size, expected) in derived::outputs(manifest.source) {
        let bytes = bounded_read(&dir.join(file), size)?;
        if bytes.len() as u64 != size || hex(&sha256::digest(&bytes)) != expected {
            return Err(invalid(format!(
                "{file}: replay digest or length does not match"
            )));
        }
    }
    Ok(())
}

pub(super) fn entry(root: &Path, manifest: Manifest) -> PathBuf {
    // The submission replay has a different shape from a raw job-events cache.
    if manifest.source == Source::Trace {
        return root.join(format!("trace-minutes-{}", manifest.sha256));
    }
    root.join(format!("{}-{}", manifest.name, manifest.sha256))
}

pub(super) fn verified(
    dir: PathBuf,
    manifest: Manifest,
    objects: &[Object],
) -> io::Result<PathBuf> {
    verify_raw(&dir, manifest, objects)?;
    verify_text(&dir, manifest)?;
    Ok(dir)
}

pub(super) fn path(root: &Path, manifest: Manifest) -> io::Result<PathBuf> {
    verified(entry(root, manifest), manifest, &manifest.objects())
}
