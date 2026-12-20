//! Build the immutable consumer's grouping and refusal branches with a typed
//! catalogue instead of a journal. No publisher is present in the executable.
use super::support::{Scratch, run, source};
use std::{env, fs, path::PathBuf, process::Command};

fn section<'a>(code: &'a str, start: &str, end: &str) -> &'a str {
    let tail = &code[code.find(start).unwrap()..];
    tail.split_once(end).unwrap().0
}

fn program() -> String {
    let root = PathBuf::from(env::var_os("MORPH_RUNNER_SOURCE").expect("set MORPH_RUNNER_SOURCE"));
    let read = |path: &str| source(&root, &format!("spice/src/{path}.rs"));
    let sweep = read("gate/sweep");
    let arms = read("gate/arms");
    let client = read("board_command/client_sweep");
    let split = read("board_command/client_sweep/split");
    let mut out = include_str!("driver.rs").to_owned();
    out.push_str("\nmod menu;\nmod prices;\nmod schedule {\n");
    let schedule = read("gate_command/prove/single_flight/schedule");
    out.push_str(
        schedule
            .split_once("/// One-minute load average")
            .unwrap()
            .0,
    );
    out.push_str(
        "\npub(super) fn fixture(ceiling: usize) -> Budget { Budget { cpus: 6, ceiling } }\n}\n",
    );
    out.push_str(section(
        &arms,
        "pub struct ArmTiming",
        "/// Every recorded arm",
    ));
    out.push_str(section(
        &sweep,
        "pub const ARM_SECONDS_BOUND",
        "const COVER_VERSION",
    ));
    out.push_str(section(
        &sweep,
        "/// Latched fingerprints and slow arms,",
        "/// Every recorded cover",
    ));
    out.push_str(section(&sweep, "pub fn held(", "/// The latches pending"));
    let draft = section(&sweep, "pub fn draft(", "fn plan_text(");
    out.push_str(section(&sweep, "pub struct SweepDraft", "pub fn draft("));
    out.push_str(draft);
    // Same selection and arm order. Only change the grouping of file rows.
    let mut proposed = draft.replace("pub fn draft(", "fn proposed(state: Snapshot, ");
    let start = proposed.find("let plan = plan_text(").unwrap();
    let end = proposed.find("for timing in slow {").unwrap();
    proposed.replace_range(
        start..end,
        "let (plan, mut children, mut covers) = regroup(&files, &slow, state);\n",
    );
    out.push_str(&proposed);
    out.push_str(section(
        &client,
        "fn require_current_preview(",
        "/// Publish the children",
    ));
    out.push_str(section(&split, "struct Target {", "/// Run every target"));
    out.push_str(section(&split, "fn harness_error(", "#[cfg(test)]"));
    out
}

#[test]
#[ignore = "requires MORPH_RUNNER_SOURCE with the pinned consumer commit and stable Rust"]
fn isolated_preview() {
    let dir = env::temp_dir().join(format!("morph-preview-{}", std::process::id()));
    fs::create_dir(&dir).unwrap();
    let scratch = Scratch(dir);
    let dir = &scratch.0;
    fs::write(dir.join("Cargo.toml"), format!(
        "[package]\nname='trial'\nversion='0.1.0'\nedition='2024'\n[workspace]\n[[bin]]\nname='trial'\npath='main.rs'\n[[test]]\nname='checks'\npath='checks.rs'\n[dependencies.morph-control]\npath={:?}\n[dependencies.morph]\npath={:?}\n",
        env!("CARGO_MANIFEST_DIR"), std::path::Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap()
    )).unwrap();
    fs::write(dir.join("main.rs"), program()).unwrap();
    fs::write(dir.join("menu.rs"), include_str!("menu.rs")).unwrap();
    fs::write(dir.join("prices.rs"), include_str!("prices.rs")).unwrap();
    fs::write(
        dir.join("checks.rs"),
        "#[test] fn preview_must_not_run_this() { panic!(\"unexpected test execution\"); }\n",
    )
    .unwrap();
    let output = run(Command::new(env!("CARGO"))
        .current_dir(dir)
        .env("CARGO_TARGET_DIR", dir.join("target"))
        .env("CARGO_NET_OFFLINE", "true")
        .args(["run", "--offline", "--quiet"]));
    print!("{output}");
    assert!(output.contains("error:"));
}
