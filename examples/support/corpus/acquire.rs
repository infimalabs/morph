//! Opt-in transport and publication for replays that support fetching.
#[path = "normalize.rs"]
mod normalize;

use crate::cache::{
    self, copy_bounded, invalid,
    manifest::{self, BACK, FORWARD, Manifest, Object, Source, TRAIN},
};
use std::{
    fs::{self, File},
    io,
    path::{Path, PathBuf},
    process::{Command, Stdio},
    sync::atomic::{AtomicU64, Ordering},
};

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
    let final_dir = cache::entry(root, manifest);
    if final_dir.try_exists()? {
        return cache::verified(final_dir, manifest, objects);
    }
    fs::create_dir_all(root)?;
    let stage = Stage::new(root, manifest.name)?;
    let mut remaining = manifest.size;
    for object in objects {
        let mut file = File::create_new(stage.0.join(&object.file))?;
        remaining -= fetch(object, &mut file, remaining)
            .map_err(|e| invalid(format!("{}: {}: {e}", manifest.name, object.file)))?;
    }
    cache::verify_raw(&stage.0, manifest, objects)?;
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
    cache::verify_text(&stage.0, manifest)?;
    // A cooperating writer only publishes a nonempty, verified directory.
    // Rename is atomic within the chosen cache root; concurrent losers reuse it.
    if let Err(error) = fs::rename(&stage.0, &final_dir) {
        if !final_dir.try_exists()? {
            return Err(error);
        }
        return cache::verified(final_dir, manifest, objects);
    }
    Ok(final_dir)
}

#[cfg(test)]
#[path = "tests.rs"]
mod tests;
