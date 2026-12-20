use std::fs;
use std::path::Path;
use std::process::Command;

// The binary follows the reader's instructions; the library uses Morph alone.
#[allow(dead_code)]
mod support;
use support::{Scratch, run};

const GUIDE: &str = include_str!("../../docs/README.md");

fn recipe_block<'a>(section: &'a str, language: &str) -> &'a str {
    let (_, contents) = section.split_once(&format!("```{language}\n")).unwrap();
    contents.split_once("\n```").unwrap().0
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
fn documented_consumer_builds_offline_against_the_same_checkout() {
    let root = std::env::temp_dir().join(format!("morph-control-caller-{}", std::process::id()));
    fs::create_dir(&root).unwrap();
    let scratch = Scratch(root);
    let project = scratch.0.join("caller");
    let control = Path::new(env!("CARGO_MANIFEST_DIR"));
    let kernel = control.parent().unwrap();
    fs::create_dir_all(project.join("src")).unwrap();

    let (_, section) = GUIDE
        .split_once("## How do I use the control library?\n")
        .unwrap();
    let manifest = recipe_block(section, "toml")
        .replace("\"../morph/control\"", &format!("{control:?}"))
        .replace("\"../morph\"", &format!("{kernel:?}"));
    fs::write(project.join("Cargo.toml"), manifest).unwrap();
    fs::write(project.join("src/main.rs"), recipe_block(section, "rust")).unwrap();
    fs::write(
        project.join("src/lib.rs"),
        r#"#![no_std]
use morph::partition::{Partition, ordered::{Cut, Span, minimize}};
use morph::menu::{Offer, Table, single};

#[test]
fn independent_menus_and_a_single_stream() {
    let wait = Some(Offer::default());
    let a = Offer { spend: 2, saving: 3, ..Offer::default() };
    let b = Offer { spend: 1, saving: 2, ..Offer::default() };
    let left = [wait, None, Some(a)];
    let right = [wait, Some(b)];
    let joint = Table::<2, 4>::leaf(0, 0, &left).unwrap()
        .join(&Table::leaf(1, 0, &right).unwrap()).unwrap();
    let pick = joint.select(2, 0, |_| true).unwrap();
    assert_eq!((pick.plan.selected, pick.first, pick.last), ([Some(2), Some(0)], 2, 2));
    assert_eq!(single(left), Some((2, a)));
    assert_eq!(single([None, Some(b), Some(b)]), Some((1, b)));
}

#[test]
fn replay_after_restart() {
    let ends = {
        let mut scratch = [Cut::default(); 3];
        let plan = minimize(3, &mut scratch, |start| move |end| {
            if start == 0 && end == 3 { Span::End } else { Span::Cost(1) }
        }).unwrap();
        assert_eq!(plan.cost(), 2);
        let mut spans = plan.ranges();
        let ends = [spans.next().unwrap().end as u64, spans.next().unwrap().end as u64];
        assert_eq!(spans.next(), None);
        ends
    };
    let restored = Partition::from_ends(&ends).unwrap();
    assert_eq!(restored.range(0), Some(0..2));
    assert_eq!(restored.range(1), Some(2..3));
}
"#,
    )
    .unwrap();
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
        ["control-caller", "morph", "morph-control", "morph"]
    );
    let features = run(cargo().args([
        "tree",
        "--offline",
        "--locked",
        "-e",
        "features",
        "-i",
        "morph",
    ]));
    assert!(!features.contains("morph feature \"std\""));
    // Compile the independent library consumer with no adapter dependency.
    fs::write(project.join("Cargo.toml"), format!(
        "[workspace]\n[package]\nname='direct'\nversion='0.1.0'\nedition='2024'\n[dependencies]\nmorph={{path={kernel:?},default-features=false}}\n"
    )).unwrap();
    run(cargo().args(["generate-lockfile", "--offline"]));
    run(cargo().args(["test", "--offline", "--locked", "--quiet", "--lib"]));
}
