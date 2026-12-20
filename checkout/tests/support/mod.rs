//! Build replays only from the selected consumer revision, never its worktree.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

pub(super) const PIN: &str = "558b1af6255e423fd98383be15fa2d9896adc1c3";

#[allow(dead_code)]
pub fn kernel() -> &'static Path {
    Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap()
}

/// Copy only the host source these generated targets exercise.
#[allow(dead_code)]
pub fn mount(root: &Path, modules: &[&str]) -> String {
    use std::fmt::Write as _;
    let host = root.join("host");
    fs::create_dir(&host).unwrap();
    let source = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/support");
    let mut declarations = String::new();
    for name in modules {
        let file = format!("{name}.rs");
        fs::copy(source.join(&file), host.join(&file)).unwrap();
        writeln!(
            declarations,
            "\n#[allow(dead_code)] #[path = \"host/{file}\"] mod {name};"
        )
        .unwrap();
    }
    declarations
}

pub fn run(command: &mut Command) -> String {
    let output = command.output().expect("launch replay command");
    assert!(
        output.status.success(),
        "{command:?}: {}\n{}",
        String::from_utf8_lossy(&output.stderr),
        String::from_utf8_lossy(&output.stdout)
    );
    String::from_utf8(output.stdout).unwrap()
}

pub fn source(root: &Path, path: &str) -> String {
    run(Command::new("git").arg("-C").arg(root).args([
        "--no-replace-objects",
        "show",
        &format!("{PIN}:{path}"),
    ]))
}

pub struct Scratch(pub PathBuf);

impl Drop for Scratch {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.0).expect("remove disposable builds");
    }
}
