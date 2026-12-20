use crate::support::{Scratch, run};
use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

const PIN: &str = "c25bf71e88ebf659222fbf8ebaeed2cf8ffb00d6";
const OUTPUT: &str = "wire/src/output.rs";
const HEADS: &str = "journal/src/guard/indexed_read/head_page.rs";
const PREFIX: &str = include_str!("prefix.rs");

fn unpack(dir: &Path) {
    let root = env::var_os("MORPH_RUNNER_SOURCE").expect("set MORPH_RUNNER_SOURCE");
    run(Command::new("git")
        .arg("-C")
        .arg(root)
        .args(["--no-replace-objects", "--no-lazy-fetch", "archive", "-o"])
        .arg(dir.join("source.tar"))
        .args([
            PIN,
            "Cargo.toml",
            "Cargo.lock",
            "dist/version/counters",
            "journal",
            "wire",
            "atomic",
            "sill",
            "testing",
        ]));
    run(Command::new("tar")
        .current_dir(dir)
        .args(["xf", "source.tar"]));
    let manifest = dir.join("Cargo.toml");
    let settings = fs::read_to_string(&manifest).unwrap();
    let settings = settings.split_once("[profile.dev]").unwrap().0;
    let settings = &settings[settings.find("[workspace.package]").unwrap()..];
    fs::write(
        manifest,
        format!(
            "[workspace]\nresolver='3'\nmembers=['journal','wire','atomic','sill','testing']\n{settings}"
        ),
    )
    .unwrap();
    let tests = dir.join("journal/src/tests.rs");
    let mut code = fs::read_to_string(&tests).unwrap();
    code.push_str("\npub(crate) mod cutoff;\n");
    fs::write(tests, code).unwrap();
    let base = dir.join("journal/src/tests");
    fs::create_dir(base.join("cutoff")).unwrap();
    fs::write(base.join("cutoff.rs"), include_str!("heads.rs")).unwrap();
    fs::write(base.join("cutoff/writer.rs"), include_str!("writer.rs")).unwrap();
}

fn replace(code: &mut String, left: &str, right: &str, new: &str) {
    let start = code.find(left).unwrap();
    let end = start + code[start..].find(right).unwrap();
    code.replace_range(start..end, new);
}

fn writer(mut code: String) -> String {
    replace(
        &mut code,
        "        let exhausted = if self.rows.len()",
        "        self.stop = Some(Stop",
        r#"        let limits = self.budget.limits;
        let exhausted = match take(self.rows.len(), &mut self.shown_bytes, limits.rows, limits.bytes,
            || Ok::<_, serde_json::Error>(bytes))? {
            Cut::Rows => Exhausted::Rows,
            Cut::Bytes(_) => Exhausted::Bytes,
            Cut::Admit(_) => {
                self.rows.push(record);
                return Ok(true);
            }
        };
"#,
    );
    code.push_str("\nuse prefix_trial::{Cut, take};\n");
    code
}

// Both replacements leave SQL, the fetched key, joined decode, claim reads,
// the last accepted cursor and the report's extra charged head with the host.
fn reader(mut code: String, external: bool) -> String {
    for (items, width, measure, kind, last) in [
        (
            "joined",
            "row_bytes",
            "task_row_bytes(row, &indexed)",
            "task head stamp",
            "|task: &JoinedTask| task.stamp.clone()",
        ),
        (
            "heads",
            "length",
            "joined_length(row, 2, \"trust head key\", &indexed)",
            "trust head key",
            "|head: &JournalHead<wire::TrustHead>| head.body.digest.clone()",
        ),
    ] {
        let end = format!("            decoded = decoded.saturating_add({width});\n");
        code = code.replacen(&end, "", 1);
        let stop = if items == "joined" {
            "            joined.push"
        } else {
            "            let position ="
        };
        replace(
            &mut code,
            &format!("            if {items}.len() == budget.rows()"),
            stop,
            &format!(
                r#"            let Some({width}) = admit(
                budget, {items}.len(), &mut decoded, "{kind}", &indexed,
                || {measure},
            )? else {{
                continuation = {items}.last().map({last});
                break;
            }};
"#
            ),
        );
    }
    code.push_str(include_str!("admit.rs"));
    if external {
        replace(
            &mut code,
            "    if shown >= budget.rows()",
            "    if shown == 0",
            r#"    let width = match take(shown, used, budget.rows(), budget.decoded_bytes(), measure)? {
        Cut::Rows => return Ok(None),
        Cut::Admit(width) => return Ok(Some(width)),
        Cut::Bytes(width) => width,
    };
"#,
        );
        code.push_str("\nuse prefix_trial::{Cut, take};\n");
    }
    code
}

fn instrument(code: &str) -> String {
    let mut text = code.to_owned();
    for (anchor, event) in [
        ("read_metrics::observe_row();", "probe(&indexed)"),
        (
            "fn task_row_bytes(row: &Row<'_>, indexed: &str) -> Result<usize, GuardError> {",
            "measure(indexed)",
        ),
        ("let length = row.get::<_, i64>(column)", "measure(value)"),
        (
            "let bytes = row\n        .get::<_, Vec<u8>>(body_column)",
            "decode(key)",
        ),
    ] {
        let hook = format!("crate::tests::cutoff::{event};");
        assert!(text.contains(anchor));
        let replacement = if anchor.starts_with("let") {
            format!("{hook}\n    {anchor}")
        } else {
            format!("{anchor}\n{hook}")
        };
        text = text.replace(anchor, &replacement);
    }
    for width in ["row_bytes", "length"] {
        let hook = format!("read_metrics::observe_decode({width});");
        assert!(text.contains(&hook));
        text = text.replace(
            &hook,
            &format!("crate::tests::cutoff::charge({width});\n{hook}"),
        );
    }
    text
}

fn lines(text: &str) -> isize {
    text.lines().filter(|line| !line.trim().is_empty()).count() as isize
}

fn build(dir: &Path, label: &str, output: &str, heads: &str) -> Vec<String> {
    fs::write(dir.join(HEADS), instrument(heads)).unwrap();
    let meter = "\nimpl<T> Admission<T> { pub fn meter(&self) -> (usize, usize) { (self.population, self.shown_bytes) } }";
    fs::write(dir.join(OUTPUT), format!("{output}{meter}\n")).unwrap();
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
        .env("CARGO_PROFILE_TEST_DEBUG", "0")
        .args([
            "test",
            "--offline",
            "-q",
            "-p",
            "journal",
            "--lib",
            "tests::cutoff::",
            "--",
            "--nocapture",
            "--test-threads=1",
        ]));
    let traces: Vec<_> = output
        .lines()
        .filter_map(|line| line.split_once("bill: ").map(|(_, bill)| bill.to_owned()))
        .collect();
    assert_eq!(traces.len(), 2, "{output}");
    println!("{label}: {traces:?}");
    traces
}

fn install(dir: &Path) {
    let lib = dir.join("prefix-trial");
    fs::create_dir(&lib).unwrap();
    fs::write(lib.join("lib.rs"), format!("#![no_std]\n{PREFIX}")).unwrap();
    fs::write(
        lib.join("Cargo.toml"),
        "[package]\nname='prefix-trial'\nversion='0.0.0'\nedition='2024'\n[lib]\npath='lib.rs'\n",
    )
    .unwrap();
    for member in ["journal", "wire"] {
        let file = dir.join(member).join("Cargo.toml");
        let manifest = fs::read_to_string(&file).unwrap();
        fs::write(
            file,
            manifest.replacen(
                "[dependencies]",
                "[dependencies]\nprefix-trial = { path = '../prefix-trial' }",
                1,
            ),
        )
        .unwrap();
    }
}

#[test]
#[ignore = "requires MORPH_RUNNER_SOURCE at the current trial pin and cached dependencies"]
fn compare_real_pages() {
    let dir = env::temp_dir().join(format!("morph-cutoff-{}", std::process::id()));
    fs::create_dir(&dir).unwrap();
    let scratch = Scratch(dir);
    let dir = &scratch.0;
    unpack(dir);
    let heads = fs::read_to_string(dir.join(HEADS)).unwrap();
    let wire = fs::read_to_string(dir.join(OUTPUT)).unwrap();
    let private = reader(heads.clone(), false);
    let imported = reader(heads.clone(), true);
    let offered = writer(wire.clone());
    println!(
        "nonblank deltas (wire, journal): private (0, {:+}), import ({:+}, {:+}) including one dependency each; prototype {} lines",
        lines(&private) - lines(&heads),
        lines(&offered) - lines(&wire) + 1,
        lines(&imported) - lines(&heads) + 1,
        lines(PREFIX)
    );
    let original = build(dir, "original", &wire, &heads);
    assert_eq!(build(dir, "private", &wire, &private), original);
    install(dir);
    assert_eq!(build(dir, "imported", &offered, &imported), original);
}
