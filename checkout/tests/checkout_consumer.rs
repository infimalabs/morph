use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

#[allow(dead_code)]
mod support;
use support::{Scratch, kernel, run};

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
    let offers = [wait, None, Some(a), Some(b), Some(b)];
    assert_eq!(single(offers), Some((2, a))); // infeasible without the caller's filter
    let held = 2;
    for (ceiling, may_wait, expected) in [
        (3, true, Some(3)),
        (2, true, Some(0)),
        (2, false, None),
    ] {
        let room = ceiling - held;
        let direct = offers.into_iter().enumerate()
            .filter_map(|(i, entry)| entry.map(|offer| (i, offer)))
            .filter(|&(i, offer)| (i != 0 || may_wait) && offer.spend <= room)
            .min_by_key(|&(i, offer)| (i128::from(offer.transition) - i128::from(offer.saving), i));
        let feasible = core::array::from_fn::<_, 5, _>(|i| {
            offers[i].filter(|offer| offer.spend <= room && (i != 0 || may_wait))
        });
        assert_eq!(direct.map(|(i, _)| i), expected);
        assert_eq!(single(feasible), direct);
    }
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
    held: Option<(usize, usize)>,
    limit: usize,
    eligible: [[bool; 2]; 2],
    price: i32,
) -> Result<[Option<usize>; 2], usize> {
    // Compare whole admissible choices, not the pruned resource rows.
    let reserved = held.map_or(0, |(_, spend)| spend);
    let room = limit
        .checked_sub(reserved)
        .ok_or_else(|| reserved - limit)?;
    let live = held.map(|(i, _)| i);
    let mut best = (0, [0, 0]);
    for (left, benefit, charge) in [(0, 0, 0), (1, 8, 2), (2, 5, 0)] {
        for (right, earn, fee) in [(0, 0, 0), (1, 5, 1), (2, 3, 1)] {
            let ids = [left, right];
            if ids
                .into_iter()
                .enumerate()
                .any(|(i, id)| id != 0 && (live == Some(i) || !eligible[i][id - 1]))
            {
                continue;
            }
            let used = usize::from(left != 0) * spend[0] + usize::from(right != 0) * spend[1];
            let net = benefit + earn - price * (charge + fee);
            if used <= room && (net > best.0 || (net == best.0 && ids < best.1)) {
                best = (net, ids);
            }
        }
    }
    Ok(best.1.map(Some))
}

fn client(scratch: &Scratch, name: &str, section: &str, files: &[&str]) -> PathBuf {
    let project = scratch.0.join("unpacked").join(name);
    let src = project.join("src");
    fs::create_dir_all(&src).unwrap();
    let mut manifests = blocks(section, "toml");
    fs::write(project.join("Cargo.toml"), manifests.next().unwrap()).unwrap();
    assert!(manifests.next().is_none());
    let mut sources = blocks(section, "rust");
    for file in files {
        fs::write(src.join(file), sources.next().unwrap()).unwrap();
    }
    assert!(sources.next().is_none());
    project
}

fn caller_cargo(project: &Path) -> Command {
    let mut command = Command::new(env!("CARGO"));
    command
        .current_dir(project)
        .env("CARGO_TARGET_DIR", project.join("target"));
    command
}

fn verify_resolution(project: &Path, archive: &Path, name: &str, features: &str) {
    run(caller_cargo(project).args(["generate-lockfile", "--offline"]));
    let tree = run(caller_cargo(project).args([
        "tree",
        "--locked",
        "--offline",
        "--prefix",
        "none",
        "--format",
        "{p} features=[{f}]",
    ]));
    assert_eq!(
        tree,
        format!(
            "{name} v0.1.0 ({}) features=[]\nmorph v{} ({}) features=[{features}]\n",
            project.canonicalize().unwrap().display(),
            env!("CARGO_PKG_VERSION"),
            archive.canonicalize().unwrap().display(),
        )
    );
}

fn core_recipe(scratch: &Scratch, archive: &Path, section: &str) {
    let project = client(
        scratch,
        "budget-caller",
        section,
        &["lib.rs", "decisions.rs", "main.rs"],
    );
    verify_resolution(&project, archive, "budget-caller", "");
    fs::create_dir(project.join("tests")).unwrap();
    fs::write(project.join("tests/independent.rs"), INDEPENDENT).unwrap();
    let cargo = || caller_cargo(&project);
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
    let fresh = [[true; 2]; 2];
    let stale = [[false; 2]; 2];
    let start = direct(spend, None, 2, fresh, 1).unwrap();
    let invoke =
        |phase| run(cargo().args(["run", "--offline", "--locked", "--quiet", "--", phase]));
    assert_eq!(invoke("check"), "core decisions checked\n");
    assert_eq!(invoke("start"), format!("start {start:?}: 0..2\n"));
    let commitment = project.join("commitment");
    let saved = fs::read_to_string(&commitment).unwrap();
    assert_eq!(saved, "proof-v1 seats-v1 0 2 1 2\n");
    let resume = |phase| {
        let output = invoke(phase);
        assert_eq!(fs::read_to_string(&commitment).unwrap(), saved);
        output
    };
    assert_eq!(
        resume("reordered"),
        "different proof input; no new launch\n"
    );

    let issued = Some((0, 2));
    let compatible = direct(spend, issued, 3, fresh, 1).unwrap();
    let mapped = direct(spend, Some((0, 3)), 3, fresh, 1).unwrap();
    let drain = direct(spend, issued, 1, stale, 1).unwrap_err();
    let stale_quote = direct(spend, issued, 3, stale, 1).unwrap();
    let one_seat = Some((0, 1));
    let prior = direct(spend, one_seat, 3, fresh, 1).unwrap();
    let lower = direct(spend, one_seat, 2, fresh, 1).unwrap();
    let mut eligible = fresh;
    eligible[1][0] = false;
    let fallback = direct(spend, one_seat, 2, eligible, 1).unwrap();
    let below = direct(spend, one_seat, 0, stale, 1).unwrap_err();
    let repriced = direct(spend, None, 2, fresh, 4).unwrap();
    assert_eq!(
        resume("resume"),
        format!(
            "reopened 0..2 option 1\n\
             compatible Ok({compatible:?})\n\
             unmapped unverified exposure; no new launch\n\
             mapped Ok({mapped:?})\n\
             drain Err(Overcommitted({drain}))\n\
             stale Ok({stale_quote:?})\n\
             before withdrawal Ok({prior:?})\n\
             ceiling only Ok({lower:?})\n\
             fallback in old rows: false\n\
             after withdrawal Ok({fallback:?})\n\
             below live spend Err(Overcommitted({below}))\n\
             repriced Ok({repriced:?})\n"
        )
    );
}

fn machine_recipe(scratch: &Scratch, archive: &Path, section: &str) {
    let project = client(scratch, "machine-caller", section, &["main.rs"]);
    verify_resolution(&project, archive, "machine-caller", "std");
    assert_eq!(
        run(caller_cargo(&project).args(["run", "--locked", "--offline", "--quiet"])),
        concat!(
            "1 switch effect(s): opening 0, row 1; preflight allowed\n",
            "2 switch effect(s): opening 0, row 0; preflight refused\n",
            "preflight withheld: verified 0 of 3 effects\n",
            "preflight withheld: verified 2 of 3 effects\n",
            "preflight withheld: unknown effect tip\n",
            "3 switch effect(s): opening 0, row 1; preflight allowed\n",
        )
    );

    fs::create_dir(project.join("tests")).unwrap();
    fs::write(
        project.join("tests/workflow_preflight.rs"),
        include_str!("support/workflow_preflight.rs"),
    )
    .unwrap();
    print!(
        "{}",
        run(caller_cargo(&project).args([
            "test",
            "--locked",
            "--offline",
            "--test",
            "workflow_preflight"
        ]))
    );
}

#[test]
#[ignore = "packages and runs two standalone offline clients"]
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
    let guide = fs::read_to_string(archive.join("docs/rust.md")).unwrap();
    let mut clients = guide
        .split("\n## ")
        .filter(|section| blocks(section, "toml").next().is_some());
    core_recipe(&scratch, &archive, clients.next().unwrap());
    machine_recipe(&scratch, &archive, clients.next().unwrap());
    assert!(clients.next().is_none());
}
