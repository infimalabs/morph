//! Exercise the consumer's real serializer, admission and atomic export offline.

use std::env;
use std::fs;
use std::path::PathBuf;
use std::process::Command;

mod support;
use support::{PIN, Scratch, run, source};

#[test]
#[ignore = "requires MORPH_RUNNER_SOURCE and its cached Cargo dependencies"]
fn research_pages() {
    let root = PathBuf::from(env::var_os("MORPH_RUNNER_SOURCE").expect("set MORPH_RUNNER_SOURCE"));
    let dir = env::temp_dir().join(format!("morph-pages-{}", std::process::id()));
    fs::create_dir(&dir).unwrap();
    let scratch = Scratch(dir);
    let dir = &scratch.0;
    let archive = dir.join("source.tar");
    run(Command::new("git")
        .arg("-C")
        .arg(&root)
        .args(["--no-replace-objects", "archive", "-o"])
        .arg(&archive)
        .args([PIN, "wire", "atomic", "sill", "testing", "Cargo.lock"]));
    run(Command::new("tar")
        .current_dir(dir)
        .args(["xf", "source.tar"]));
    let workspace = source(&root, "Cargo.toml");
    let settings = workspace.split_once("[profile.dev]").unwrap().0;
    let settings = &settings[settings.find("[workspace.package]").unwrap()..];
    let crate_dir = env!("CARGO_MANIFEST_DIR");
    let manifest = format!(
        r#"[package]
name = "page-reader"
version = "0.0.0"
edition = "2024"
[dependencies]
wire = {{ path = "wire" }}
atomic = {{ path = "atomic" }}
morph-control = {{ path = {crate_dir:?} }}
serde = {{ version = "1", features = ["derive"] }}
[[bin]]
name = "page-reader"
path = "reader.rs"
[workspace]
resolver = "3"
members = ["wire", "atomic", "sill", "testing"]
{settings}"#
    );
    fs::write(dir.join("Cargo.toml"), manifest).unwrap();
    fs::write(dir.join("export.rs"), source(&root, "spice/src/export.rs")).unwrap();
    let reader = concat!(
        include_str!("page/reader.rs"),
        "\nmod export;\nmod forms;\n"
    );
    fs::write(dir.join("reader.rs"), reader).unwrap();
    fs::write(dir.join("questions.rs"), include_str!("page/questions.rs")).unwrap();
    fs::write(dir.join("forms.rs"), include_str!("page/forms.rs")).unwrap();
    // The enclosing build may be isolated to this repository's lockfile.
    // Accept the consumer's offline vendor directory only in the scratch build.
    let mut cargo = Command::new(env!("CARGO"));
    if let Some(path) = env::var_os("MORPH_RUNNER_VENDOR") {
        let vendor = PathBuf::from(path).canonicalize().unwrap();
        cargo.args(["--config", "source.crates-io.replace-with='consumer'"]);
        cargo
            .arg("--config")
            .arg(format!("source.consumer.directory={vendor:?}"));
    }
    let output = run(cargo
        .current_dir(dir)
        .env("CARGO_TARGET_DIR", dir.join("target"))
        .args([
            "run",
            "--offline",
            "--quiet",
            "--package",
            "page-reader",
            "--",
        ])
        .arg(crate_dir));
    print!("{output}");
}
