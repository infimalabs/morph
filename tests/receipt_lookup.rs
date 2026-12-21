//! Compare locked receipt reads in two disposable builds of the pinned host.

#[allow(dead_code)]
mod support;

use std::{env, fs, path::Path, process::Command};
use support::{Scratch, run};

const PIN: &str = "c25bf71e88ebf659222fbf8ebaeed2cf8ffb00d6";
const STORE: &str = "gate/src/evidence_store.rs";
const LAYOUT: &str = "gate/src/evidence_store/layout.rs";
const FINGERPRINT: &str = "gate/src/evidence_store/fingerprint.rs";
const PROVE: &str = "spice/src/gate_command/prove.rs";
const CLASSIFY: &str = "fn classify_prepared(";
const AFTER_CLASSIFY: &str = "fn normalized_action_environment(";
const ORDER: &str = "fn gate_id(";
const AFTER_ORDER: &str = "fn now()";

fn between<'a>(text: &'a str, start: &str, end: &str) -> &'a str {
    let start = text.find(start).unwrap();
    let end = start + text[start..].find(end).unwrap();
    &text[start..end]
}

fn replace(text: &str, old: &str, new: &str, times: usize) -> String {
    assert_eq!(text.matches(old).count(), times, "patch anchor {old:?}");
    text.replace(old, new)
}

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
            "atomic",
            "dist",
            "gate",
            "rack",
            "sill",
            "testing",
            "wire",
            PROVE,
        ]));
    run(Command::new("tar")
        .current_dir(dir)
        .args(["xf", "source.tar"]));
    let manifest = dir.join("Cargo.toml");
    let settings = fs::read_to_string(&manifest).unwrap();
    let settings = between(&settings, "[workspace.package]", "[profile.dev]");
    fs::write(
        manifest,
        format!(
            "[workspace]\nresolver='3'\nmembers=['atomic','dist','gate','rack','sill','testing','wire']\n{settings}"
        ),
    )
    .unwrap();
    let prove = fs::read_to_string(dir.join(PROVE)).unwrap();
    let parent = dir.join("gate/src/evidence_store");
    fs::write(
        parent.join("receipt_trial.rs"),
        format!(
            "{}\n{}\n{}",
            include_str!("receipt_lookup/probe.rs"),
            between(&prove, CLASSIFY, AFTER_CLASSIFY),
            between(&prove, ORDER, AFTER_ORDER),
        ),
    )
    .unwrap();
    let path = dir.join(FINGERPRINT);
    let fingerprint = fs::read_to_string(&path).unwrap();
    fs::write(
        path,
        replace(
            &fingerprint,
            "mod tests {",
            "mod tests {\n    #[path = \"../../receipt_trial.rs\"]\n    mod receipt_trial;",
            1,
        ),
    )
    .unwrap();
    fs::create_dir_all(parent.join("fingerprint/tests")).unwrap();
    fs::write(
        parent.join("receipt_meter.rs"),
        include_str!("receipt_lookup/meter.rs"),
    )
    .unwrap();
}

fn paired_layout(layout: &str) -> String {
    let found = between(
        layout,
        "pub(super) fn read_index(",
        "pub(super) fn read_index_and_receipt_bounded",
    );
    let paired = replace(found, "fn read_index(", "fn read_index_and_receipt(", 1);
    let paired = replace(
        &paired,
        "Option<ActionIndex>",
        "Option<(ActionIndex, PassReceipt)>",
        1,
    );
    let paired = replace(
        &paired,
        "    read_receipt(layout, &index.receipt, Some(action))?;\n    Ok(Some(index))",
        "    let receipt = read_receipt(layout, &index.receipt, Some(action))?;\n    Ok(Some((index, receipt)))",
        1,
    );
    let wrapper = "pub(super) fn read_index(\n    layout: &Layout,\n    action: &ActionKey,\n) -> Result<Option<ActionIndex>, EvidenceStoreError> {\n    Ok(read_index_and_receipt(layout, action)?.map(|(index, _)| index))\n}\n\n";
    replace(layout, found, &format!("{wrapper}{paired}"), 1)
}

fn paired_store(store: &str) -> String {
    let single = replace(
        store,
        "let Some(index) = read_index(layout, action)? else {\n                return Ok(None);\n            };\n            read_receipt(layout, &index.receipt, Some(action)).map(Some)",
        "Ok(read_index_and_receipt(layout, action)?.map(|(_, receipt)| receipt))",
        1,
    );
    replace(
        &single,
        "let Some(index) = read_index(layout, expected.action_key())? else {\n                return Ok(None);\n            };\n            let receipt = read_receipt(layout, &index.receipt, Some(expected.action_key()))?;",
        "let Some((index, receipt)) = read_index_and_receipt(layout, expected.action_key())? else {\n                return Ok(None);\n            };",
        1,
    )
}

fn metered(layout: &str) -> String {
    let layout = replace(
        layout,
        "            fs::read(path)\n                .map(Some)",
        "            trial_meter::read(path)\n                .map(Some)",
        1,
    );
    let layout = replace(
        &layout,
        "    let index: ActionIndex = decode_canonical(&bytes",
        "    trial_meter::validate(&path);\n    let index: ActionIndex = decode_canonical(&bytes",
        2,
    );
    let layout = replace(
        &layout,
        "    let observed = ReceiptId(Digest::compute(Domain::GatePassReceipt, &bytes));",
        "    trial_meter::validate(&path);\n    let observed = ReceiptId(Digest::compute(Domain::GatePassReceipt, &bytes));",
        2,
    );
    format!("{layout}\n#[path = \"receipt_meter.rs\"]\npub(super) mod trial_meter;\n")
}

fn build(dir: &Path, store: &str, layout: &str, arm: &str) -> Vec<String> {
    fs::write(dir.join(STORE), store).unwrap();
    fs::write(dir.join(LAYOUT), metered(layout)).unwrap();
    let mut cargo = Command::new(env!("CARGO"));
    if let Some(vendor) = env::var_os("MORPH_RUNNER_VENDOR") {
        let vendor = Path::new(&vendor).canonicalize().unwrap();
        cargo.args(["--config", "source.crates-io.replace-with='consumer'"]);
        cargo
            .arg("--config")
            .arg(format!("source.consumer.directory={vendor:?}"));
    }
    let output = run(cargo
        .current_dir(dir)
        .env("CARGO_TARGET_DIR", dir.join("target"))
        .env("CARGO_PROFILE_TEST_DEBUG", "0")
        .env("MORPH_RECEIPT_TRIAL_ARM", arm)
        .args([
            "test",
            "--offline",
            "-q",
            "-p",
            "gate",
            "--lib",
            "evidence_store::",
            "--",
            "--nocapture",
            "--test-threads=1",
        ]));
    let traces = output
        .lines()
        .filter_map(|line| {
            line.split_once("decision: ")
                .map(|(_, value)| value.to_owned())
        })
        .collect::<Vec<_>>();
    assert!(!traces.is_empty(), "{output}");
    for (_, bill) in output.lines().filter_map(|line| line.split_once("bill: ")) {
        println!("{arm} bill: {bill}");
    }
    traces
}

fn lines(text: &str) -> isize {
    text.lines().filter(|line| !line.trim().is_empty()).count() as isize
}

#[test]
#[ignore = "requires MORPH_RUNNER_SOURCE at the pinned revision and cached dependencies"]
fn compare_locked_receipt_lookups() {
    let dir = env::temp_dir().join(format!("morph-receipt-lookup-{}", std::process::id()));
    fs::create_dir(&dir).unwrap();
    let scratch = Scratch(dir);
    let dir = &scratch.0;
    unpack(dir);
    let store = fs::read_to_string(dir.join(STORE)).unwrap();
    let layout = fs::read_to_string(dir.join(LAYOUT)).unwrap();
    let paired_store = paired_store(&store);
    let paired_layout = paired_layout(&layout);
    println!(
        "paired nonblank deltas: store {:+}, layout {:+}; no dependency or public interface",
        lines(&paired_store) - lines(&store),
        lines(&paired_layout) - lines(&layout),
    );
    let original = build(dir, &store, &layout, "original");
    assert_eq!(
        build(dir, &paired_store, &paired_layout, "paired"),
        original
    );
}
