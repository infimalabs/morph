use std::fs;
use std::path::Path;
use std::process::Command;

#[allow(dead_code)]
mod support;
use support::{Scratch, kernel, run};

const GUIDE: &str = include_str!("../../docs/README.md");

fn blocks<'a>(section: &'a str, language: &'a str) -> impl Iterator<Item = &'a str> {
    section
        .split("```")
        .skip(1)
        .step_by(2)
        .filter_map(move |part| {
            part.strip_prefix(language)?
                .strip_prefix('\n')?
                .strip_suffix('\n')
        })
}

// Exercise the public API independently of the guide's host policy.
const INDEPENDENT: &str = r#"#![no_std]
use morph::menu::{Offer, Table, single};
use morph::partition::{Partition, ordered::{Cut, Span, minimize}};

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
        let ends: [u64; 2] = core::array::from_fn(|_| spans.next().unwrap().end as u64);
        assert_eq!(spans.next(), None);
        ends
    };
    let restored = Partition::from_ends(&ends).unwrap();
    assert_eq!(restored.range(0), Some(0..2));
    assert_eq!(restored.range(1), Some(2..3));
}
"#;

fn direct(
    spend: [usize; 2],
    held: Option<usize>,
    limit: usize,
    fresh: bool,
    price: i32,
) -> [Option<usize>; 2] {
    // Compare whole admissible choices, not the pruned resource rows.
    let reserved = held.map_or(0, |i| spend[i]);
    let mut best = (0, [0, 0]);
    for (left, benefit, charge) in [(0, 0, 0), (1, 8, 2), (2, 5, 0)] {
        for (right, earn, fee) in [(0, 0, 0), (1, 5, 1)] {
            let ids = [left, right];
            let mut used = reserved;
            for i in 0..2 {
                if ids[i] != 0 {
                    if !fresh || held == Some(i) {
                        used = usize::MAX;
                        break;
                    }
                    used += spend[i];
                }
            }
            let net = benefit + earn - price * (charge + fee);
            if used <= limit && (net > best.0 || (net == best.0 && ids < best.1)) {
                best = (net, ids);
            }
        }
    }
    best.1.map(Some)
}

fn workflow_preflight(project: &Path, mut cargo: Command) {
    fs::write(
        project.join("tests/workflow_preflight.rs"),
        include_str!("support/workflow_preflight.rs"),
    )
    .unwrap();
    print!(
        "{}",
        run(cargo.args([
            "test",
            "--offline",
            "--locked",
            "--features",
            "morph/std",
            "--test",
            "workflow_preflight",
        ]))
    );
}

#[test]
#[ignore = "builds a fresh library archive and two standalone processes offline"]
fn documented_consumer_builds_from_the_archive() {
    let root = std::env::temp_dir().join(format!("morph-archive-caller-{}", std::process::id()));
    fs::create_dir(&root).unwrap();
    let scratch = Scratch(root);
    run(Command::new(env!("CARGO"))
        .current_dir(kernel())
        .env("CARGO_TARGET_DIR", &scratch.0)
        .args([
            "package",
            "--allow-dirty",
            "--offline",
            "--locked",
            "-p",
            "morph",
        ]));
    let name = format!("morph-{}", env!("CARGO_PKG_VERSION"));
    let unpacked = scratch.0.join("unpacked");
    fs::create_dir(&unpacked).unwrap();
    run(Command::new("tar")
        .args(["-xf"])
        .arg(scratch.0.join("package").join(format!("{name}.crate")))
        .arg("-C")
        .arg(&unpacked));
    let archive = unpacked.join(name);
    assert!(archive.join("LICENSE").is_file());
    assert!(!archive.join("checkout").exists());
    assert!(!archive.join("control").exists());
    let project = unpacked.join("caller");
    fs::create_dir_all(project.join("src")).unwrap();

    let section = GUIDE
        .split_once("## How do I revise a budgeted decision in Rust?\n")
        .unwrap()
        .1
        .split_once("\n## ")
        .unwrap()
        .0;
    fs::write(
        project.join("Cargo.toml"),
        blocks(section, "toml").next().unwrap(),
    )
    .unwrap();
    let mut sources = blocks(section, "rust");
    for name in ["lib.rs", "main.rs"] {
        fs::write(project.join("src").join(name), sources.next().unwrap()).unwrap();
    }
    fs::create_dir(project.join("tests")).unwrap();
    fs::write(project.join("tests/independent.rs"), INDEPENDENT).unwrap();
    let cargo = || {
        let mut command = Command::new(env!("CARGO"));
        command
            .current_dir(&project)
            .env("CARGO_TARGET_DIR", scratch.0.join("caller-target"));
        command
    };
    run(cargo().args(["generate-lockfile", "--offline"]));
    let tree = run(cargo().args(["tree", "--offline", "--locked", "--prefix", "none"]));
    assert_eq!(
        tree,
        format!(
            "budget-caller v0.1.0 ({})\nmorph v{} ({})\n",
            project.canonicalize().unwrap().display(),
            env!("CARGO_PKG_VERSION"),
            archive.canonicalize().unwrap().display()
        )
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
    assert!(!features.contains("morph feature"));
    print!(
        "{}",
        run(cargo().args(["test", "--offline", "--locked", "--test", "independent"]))
    );

    let spend = [[2, 1], [1, 2], [1, 1]]
        .into_iter()
        .min_by_key(|&[a, b]| {
            let cost = |n| 3 + n * n;
            (
                cost(a) + cost(b) + if a + b == 2 { cost(1) } else { 0 },
                2 - a,
            )
        })
        .unwrap();
    let start = direct(spend, None, 2, true, 1);
    let invoke =
        |phase| run(cargo().args(["run", "--offline", "--locked", "--quiet", "--", phase]));
    assert_eq!(invoke("start"), format!("start {start:?}: 0..2\n"));
    let commitment = project.join("commitment");
    let saved = fs::read_to_string(&commitment).unwrap();
    assert_eq!(saved, "1 0 2 1\n");
    let excess = spend[0] - 1;
    let stale = direct(spend, Some(0), 3, false, 1);
    let fresh = direct(spend, Some(0), 3, true, 1);
    let repriced = direct(spend, None, 2, true, 4);
    assert_eq!(
        invoke("resume"),
        format!(
            "reopened 0..2 option 1\ndrain Err(Overcommitted({excess}))\nstale {stale:?}\nfresh {fresh:?}\nrepriced {repriced:?}\n"
        )
    );
    assert_eq!(fs::read_to_string(commitment).unwrap(), saved);

    workflow_preflight(&project, cargo());
}
