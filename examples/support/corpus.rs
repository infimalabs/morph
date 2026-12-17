//! Checkout-only cache. The replay never needs network access to admit bytes.
#[path = "corpus/manifest.rs"]
pub(super) mod manifest;
#[path = "corpus/normalize.rs"]
mod normalize;
#[path = "../../src/test_support/sha256.rs"]
pub(super) mod sha256;
#[path = "../readiness/panel_draw/sha512.rs"]
mod sha512;

use manifest::{BACK, FORWARD, Manifest, Object, Source, TRAIN, Text};
use std::{
    fmt::Write as _,
    fs::{self, File},
    io::{self, Read, Write},
    path::{Path, PathBuf},
    process::{Command, Stdio},
    sync::atomic::{AtomicU64, Ordering},
};

fn invalid(message: impl Into<String>) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, message.into())
}

fn hex(bytes: &[u8]) -> String {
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

fn curl(object: &Object, output: &mut File, limit: u64) -> io::Result<u64> {
    let mut command = Command::new("curl");
    command.args([
        "-q",
        "--silent",
        "--show-error",
        "--fail",
        "--location",
        "--proto",
        "=http,https",
        "--proto-redir",
        "=http,https",
        "--max-time",
        "45",
    ]);
    // A server that ignores the range sends the whole file, which overruns
    // the allowance below and is refused.
    if let Some(bytes) = object.prefix {
        command.args(["--range", &format!("0-{}", bytes - 1)]);
    }
    // Figshare redirects to a short-lived signed URL. Do not reuse the redirect.
    if object.url == manifest::MOTION_URL {
        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_err(io::Error::other)?;
        command
            .arg("--")
            .arg(format!("{}?download={}", object.url, now.as_millis()));
    } else {
        command.args(["--", &object.url]);
    }
    let mut child = command.stdout(Stdio::piped()).spawn()?;
    let result = copy_bounded(&mut child.stdout.take().unwrap(), output, limit);
    if result.is_err() {
        let _ = child.kill();
    }
    let status = child.wait()?;
    let length = result?;
    if !status.success() {
        return Err(io::Error::other(format!("curl exited with {status}")));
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

fn verify_raw(dir: &Path, manifest: Manifest, objects: &[Object]) -> io::Result<()> {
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

fn verify_text(dir: &Path, manifest: Manifest) -> io::Result<()> {
    if manifest.source == Source::Occupancy {
        for text in [TRAIN, BACK, FORWARD] {
            read_text(dir, text)?;
        }
    }
    for &(file, size, expected) in normalize::outputs(manifest.source) {
        let bytes = bounded_read(&dir.join(file), size)?;
        if bytes.len() as u64 != size || hex(&sha256::digest(&bytes)) != expected {
            return Err(invalid(format!(
                "{file}: replay digest or length does not match"
            )));
        }
    }
    Ok(())
}

fn entry(root: &Path, manifest: Manifest) -> PathBuf {
    // The submission replay has a different shape from a raw job-events cache.
    if manifest.source == Source::Trace {
        return root.join(format!("trace-minutes-{}", manifest.sha256));
    }
    root.join(format!("{}-{}", manifest.name, manifest.sha256))
}

pub(super) fn path(root: &Path, manifest: Manifest) -> io::Result<PathBuf> {
    let dir = entry(root, manifest);
    verify_raw(&dir, manifest, &manifest.objects())?;
    verify_text(&dir, manifest)?;
    Ok(dir)
}

struct Stage(PathBuf);

impl Stage {
    fn new(root: &Path, name: &str) -> io::Result<Self> {
        static NEXT: AtomicU64 = AtomicU64::new(0);
        loop {
            let n = NEXT.fetch_add(1, Ordering::Relaxed);
            let dir = root.join(format!(".{name}.{}.{n}", std::process::id()));
            match fs::create_dir(&dir) {
                Ok(()) => return Ok(Self(dir)),
                Err(e) if e.kind() == io::ErrorKind::AlreadyExists => continue,
                Err(e) => return Err(e),
            }
        }
    }
}

impl Drop for Stage {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

#[cfg(test)]
pub(super) fn with_scratch(test: impl FnOnce(&Path)) {
    let stage = Stage::new(&std::env::temp_dir(), "morph-corpus-test").unwrap();
    test(&stage.0);
}

pub(super) fn sync(root: &Path, manifest: Manifest) -> io::Result<PathBuf> {
    sync_with(root, manifest, &manifest.objects(), curl)
}

pub(super) fn sync_with(
    root: &Path,
    manifest: Manifest,
    objects: &[Object],
    mut fetch: impl FnMut(&Object, &mut File, u64) -> io::Result<u64>,
) -> io::Result<PathBuf> {
    let final_dir = entry(root, manifest);
    if final_dir.try_exists()? {
        verify_raw(&final_dir, manifest, objects)?;
        verify_text(&final_dir, manifest)?;
        return Ok(final_dir);
    }

    fs::create_dir_all(root)?;
    let stage = Stage::new(root, manifest.name)?;
    let mut remaining = manifest.size;
    for object in objects {
        let mut file = File::create_new(stage.0.join(&object.file))?;
        remaining -= fetch(object, &mut file, remaining)
            .map_err(|e| invalid(format!("{}: {}: {e}", manifest.name, object.file)))?;
    }
    verify_raw(&stage.0, manifest, objects)?;
    if manifest.source == Source::Occupancy {
        // Unpack only the pinned archive's three named members.
        let status = Command::new("unzip")
            .current_dir(&stage.0)
            .args(["-qq", "occupancy.zip", TRAIN.0, BACK.0, FORWARD.0])
            .status()?;
        if !status.success() {
            return Err(io::Error::other(format!("unzip exited with {status}")));
        }
    }
    normalize::run(&stage.0, manifest.source, objects)?;
    verify_text(&stage.0, manifest)?;
    // A cooperating writer only publishes a nonempty, verified directory.
    // Rename is atomic within the chosen cache root; concurrent losers reuse it.
    if let Err(error) = fs::rename(&stage.0, &final_dir) {
        if !final_dir.try_exists()? {
            return Err(error);
        }
        verify_raw(&final_dir, manifest, objects)?;
        verify_text(&final_dir, manifest)?;
    }
    Ok(final_dir)
}

#[cfg(test)]
#[path = "corpus/tests.rs"]
mod tests;
