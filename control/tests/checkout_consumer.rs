use std::fs;
use std::path::Path;
use std::process::Command;

// Only the test launcher uses these helpers. The generated project gets
// exactly the manifest and main program from the reader's instructions.
#[allow(dead_code)]
mod support;
use support::{Scratch, run};

const GUIDE: &str = include_str!("../../docs/README.md");

fn recipe_block<'a>(section: &'a str, language: &str) -> &'a str {
    let (_, contents) = section.split_once(&format!("```{language}\n")).unwrap();
    contents.split_once("\n```").unwrap().0
}

fn copy_sources(from: &Path, to: &Path) {
    fs::create_dir(to).unwrap();
    for entry in fs::read_dir(from).unwrap() {
        let entry = entry.unwrap();
        let destination = to.join(entry.file_name());
        if entry.file_type().unwrap().is_dir() {
            copy_sources(&entry.path(), &destination);
        } else {
            fs::copy(entry.path(), destination).unwrap();
        }
    }
}

fn expected() -> String {
    // At room 1 only the one-seat offer fits; it saves 4 - 1. Staleness
    // does not remove an obligation, and a new ceiling of one is already
    // exceeded. These counts follow the caller's actual admissions.
    let active = 1 + 1;
    // At ceiling 2 the joint menu allows either alone, but not both.
    // Compare just the three feasible complete choices by total net saving.
    let (_, best) = [(0, [0, 0]), (4 - 1, [1, 0]), (9 - 1, [0, 1])]
        .into_iter()
        .max()
        .unwrap();
    let split = 2 * 4 < 4 + 2 * 3;
    let cuts = if split {
        [Some(0..1), Some(1..2)]
    } else {
        [Some(0..2), None]
    };
    format!(
        "start {active} Some(Pressure)\nstale {active} Some(Stale)\ndrain {active} Some(Overcommitted)\njoin {:?}\ncuts {cuts:?}\n",
        best.map(Some)
    )
}

#[test]
fn documented_consumer_needs_only_the_control_sources() {
    let root = std::env::temp_dir().join(format!("morph-control-caller-{}", std::process::id()));
    fs::create_dir(&root).unwrap();
    let scratch = Scratch(root);
    let project = scratch.0.join("caller");
    let control = scratch.0.join("morph/control");
    let original = Path::new(env!("CARGO_MANIFEST_DIR"));
    fs::create_dir_all(project.join("src")).unwrap();
    fs::create_dir_all(&control).unwrap();
    fs::copy(original.join("Cargo.toml"), control.join("Cargo.toml")).unwrap();
    copy_sources(&original.join("src"), &control.join("src"));

    let (_, section) = GUIDE
        .split_once("## How do I use the control library?\n")
        .unwrap();
    fs::write(project.join("Cargo.toml"), recipe_block(section, "toml")).unwrap();
    fs::write(project.join("src/main.rs"), recipe_block(section, "rust")).unwrap();
    let cargo = || {
        let mut command = Command::new(env!("CARGO"));
        command
            .current_dir(&project)
            .env("CARGO_TARGET_DIR", project.join("target"));
        command
    };
    assert_eq!(
        run(cargo().args(["run", "--offline", "--quiet"])),
        expected()
    );
    let tree = run(cargo().args(["tree", "--offline", "--locked", "--prefix", "none"]));
    assert_eq!(
        tree.lines()
            .map(|line| line.split_whitespace().next().unwrap())
            .collect::<Vec<_>>(),
        ["control-caller", "morph-control"]
    );
}
