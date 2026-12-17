use std::fs;
use std::io;
use std::path::PathBuf;
use std::process::Command;
use std::sync::atomic::{AtomicUsize, Ordering};

pub(super) struct Artifacts {
    build: PathBuf,
    root: PathBuf,
}

impl Artifacts {
    pub(super) fn new() -> io::Result<Self> {
        // The tour itself runs from <target>/<profile>/examples/.
        let exe = std::env::current_exe()?;
        let target = exe
            .ancestors()
            .nth(3)
            .ok_or_else(|| io::Error::other("the tour is not in a cargo target directory"))?;
        let build =
            std::env::var_os("CARGO_BUILD_BUILD_DIR").map_or_else(|| target.into(), Into::into);
        let parent = target.join("tour");
        fs::create_dir_all(&parent)?;
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        loop {
            let id = NEXT.fetch_add(1, Ordering::Relaxed);
            let root = parent.join(format!("{}.{}", std::process::id(), id));
            match fs::create_dir(&root) {
                Ok(()) => return Ok(Self { build, root }),
                Err(err) if err.kind() == io::ErrorKind::AlreadyExists => continue,
                Err(err) => return Err(err),
            }
        }
    }

    /// Cargo can remove a final binary before replacing it. Keep that namespace
    /// private to this worker, but steady across commands that build and run siblings.
    pub(super) fn configure<'a>(&self, command: &'a mut Command) -> &'a mut Command {
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        thread_local!(static SLOT: usize = NEXT.fetch_add(1, Ordering::Relaxed));
        command.env("CARGO_BUILD_BUILD_DIR", &self.build).env(
            "CARGO_TARGET_DIR",
            self.root.join(SLOT.with(usize::to_string)),
        )
    }
}

impl Drop for Artifacts {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.root);
    }
}
