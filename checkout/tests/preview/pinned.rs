use super::Shape;
use crate::support::run as output;
use std::{env, fmt::Write as _, fs, path::Path, process::Command};

const PIN: &str = "c25bf71e88ebf659222fbf8ebaeed2cf8ffb00d6";

pub(super) struct Cases<'a> {
    dir: &'a Path,
    rows: String,
    count: usize,
}

impl<'a> Cases<'a> {
    pub(super) fn new(root: &'a Path) -> Self {
        let dir = Path::new("gate/preview-inputs");
        fs::create_dir_all(root.join(dir)).unwrap();
        Self {
            dir: root,
            rows: String::new(),
            count: 0,
        }
    }

    pub(super) fn record(&mut self, bytes: &[u8], expected: Option<Shape>) {
        fs::write(
            self.dir
                .join(format!("gate/preview-inputs/{}.rs", self.count)),
            bytes,
        )
        .unwrap();
        match expected {
            Some([lines, bytes]) => writeln!(self.rows, "{lines} {bytes}").unwrap(),
            None => writeln!(self.rows, "-").unwrap(),
        }
        self.count += 1;
    }
}

pub(super) fn run(dir: &Path, repo: &Path, cases: Cases<'_>) {
    let archive = dir.join("gate.tar");
    output(
        Command::new("git")
            .arg("-C")
            .arg(repo)
            .args(["--no-replace-objects", "--no-lazy-fetch", "archive", "-o"])
            .arg(&archive)
            .args([
                PIN,
                "Cargo.toml",
                "Cargo.lock",
                "atomic",
                "dist",
                "gate",
                "rack",
                "sill",
                "testing",
                "wire",
            ]),
    );
    output(Command::new("tar").current_dir(dir).arg("xf").arg(archive));
    let manifest = dir.join("Cargo.toml");
    let source = fs::read_to_string(&manifest).unwrap();
    let (_, rest) = source.split_once("[workspace.package]").unwrap();
    let (shared, _) = rest.split_once("[profile.dev]").unwrap();
    fs::write(&manifest, format!("[workspace]\nresolver='3'\nmembers=['atomic','dist','gate','rack','sill','testing','wire']\n[workspace.package]{shared}")).unwrap();
    fs::write(dir.join("gate/preview-inputs/index"), cases.rows).unwrap();
    let mut lib = fs::read_to_string(dir.join("gate/src/lib.rs")).unwrap();
    lib.push_str("\n#[cfg(test)] mod preview_trial;\n");
    fs::write(dir.join("gate/src/lib.rs"), lib).unwrap();
    fs::write(
        dir.join("gate/src/preview_trial.rs"),
        include_str!("gate.rs"),
    )
    .unwrap();
    let mut cargo = Command::new(env!("CARGO"));
    if let Some(vendor) = env::var_os("MORPH_RUNNER_VENDOR") {
        let vendor = Path::new(&vendor).canonicalize().unwrap();
        cargo
            .args(["--config", "source.crates-io.replace-with='consumer'"])
            .arg("--config")
            .arg(format!("source.consumer.directory={vendor:?}"));
    }
    let checked = output(
        cargo
            .current_dir(dir)
            .env("CARGO_TARGET_DIR", dir.join("target"))
            .env("CARGO_PROFILE_TEST_DEBUG", "0")
            .args([
                "test",
                "--offline",
                "-q",
                "-p",
                "gate",
                "--lib",
                "preview_trial::",
                "--",
                "--nocapture",
            ]),
    );
    assert!(
        checked.contains(&format!(
            "{} postimages checked by pinned Gate",
            cases.count
        )),
        "{checked}"
    );
    println!("{checked}");
}
