//! Adapt only the pinned ordinary host's budget in disposable packages.
#[path = "rights.rs"]
mod rights;

use super::support::{Scratch, kernel, mount, run, source};
use std::{
    env, fs,
    path::{Path, PathBuf},
    process::Command,
    time::Instant,
};

const HOST: &str = "spice/src/change_gate";
const OFFER: &str = r#"
    pub(super) fn plan(window: crate::admission::Window, pending: usize) -> usize {
        use crate::admission::{choose, Offer, Room};
        let Room::Fresh(room) = window.room else { return 0 };
        // At equal positive benefit per start only the largest legal width
        // can win. This computes the same width as a direct permit pool.
        let starts = pending.min(room).min(window.ceiling.saturating_sub(window.active));
        let offer = Offer { starts, demand: starts, saving: starts as u64, transition: 0 };
        choose(window, &[offer]).committed - window.active
    }
    pub(super) fn from_grant(granted: std::num::NonZeroUsize, test_concurrency_cap: usize) -> Self {
        let worker_processes = granted.get();
"#;

fn replace(code: &mut String, from: &str, until: &str, with: &str) -> usize {
    let start = code
        .find(from)
        .unwrap_or_else(|| panic!("pin missing {from}"));
    let end = start
        + code[start..]
            .find(until)
            .unwrap_or_else(|| panic!("pin missing {until}"));
    let removed = code[start..end].lines().count();
    code.replace_range(start..end, with);
    removed
}

fn budget(source: &str, import: bool) -> String {
    // No dependency on the surrounding environment/authority layer. This keeps
    // all pure budget methods; Cargo children are bound at the callback below.
    let mut code = source.split_once("    #[cfg(test)]").unwrap().0.to_owned();
    replace(
        &mut code,
        "use std::collections",
        "const CONCURRENT",
        "use std::fmt;\nuse std::thread;\n\n",
    );
    if import {
        let mut deleted = replace(
            &mut code,
            "const CONCURRENT",
            "#[derive(Clone, Copy, Debug, Eq, PartialEq)]\n/// Direct policy roots",
            "const TEST_HARNESS_THREADS_PER_SHARD: usize = 1;\n\n",
        );
        deleted += replace(
            &mut code,
            "    pub(super) fn detect",
            "        let slice_jobs",
            OFFER,
        );
        deleted += replace(
            &mut code,
            "    pub(super) const fn cpus",
            "    pub(super) const fn test_slots",
            "",
        );
        deleted += replace(
            &mut code,
            "    pub(super) fn exceeds_advisory_lane_share",
            "    }\n",
            "",
        );
        code.truncate(code.rfind("    }").unwrap());
        code = code
            .replace("use std::fmt;\nuse std::thread;\n\n", "")
            .replace("    cpus: usize,\n", "")
            .replace("            cpus,\n", "");
        deleted += 3; // advisory closing brace and two uses of the CPU field
        println!(
            "ordinary budget: {deleted} old lines removed, {} import/offer/constructor lines inserted (excludes unchanged nested budgets and diagnostic plumbing)",
            OFFER.lines().count()
        );
    }
    code.push_str("}\n");
    code
}

const FIXTURE_PACKAGE: &str =
    "[package]\nname='crew_fixture'\nversion='0.0.0'\nedition='2024'\npublish=false\n[workspace]\n";
const CARGO_FIXTURE: &str = r#"
#[test]
fn generated_check() {
    let mut value = 3u64;
    for _ in 0..100_000 { value = std::hint::black_box(value.rotate_left(7) ^ 1); }
    assert_ne!(value, 0);
}
"#;

fn build(dir: &Path, import: bool, root: &Path) -> PathBuf {
    fs::create_dir(dir).unwrap();
    let mut manifest = String::from(FIXTURE_PACKAGE);
    manifest.push_str("[features]\nimport=[]\n");
    if import {
        manifest.push_str(&format!(
            "[dependencies.morph]\npath={:?}\ndefault-features=false\n",
            kernel()
        ));
    }
    fs::write(dir.join("Cargo.toml"), manifest).unwrap();
    for name in ["worker_scheduler", "policy_schedule"] {
        let pinned = source(root, &format!("{HOST}/{name}.rs"));
        fs::write(dir.join(format!("{name}.rs")), pinned).unwrap();
    }
    if import {
        fs::write(
            dir.join("ordinary_pool.rs"),
            include_str!("ordinary_pool.rs"),
        )
        .unwrap();
    }
    fs::write(
        dir.join("cargo_budget.rs"),
        budget(&source(root, &format!("{HOST}/cargo_budget.rs")), import),
    )
    .unwrap();
    // Compile the production policy-before-test branch. Its edges cross the
    // generated callbacks; no backend locks, journal, or release writes exist.
    let host = source(root, &format!("{HOST}.rs"));
    let ordered = host
        .split_once(
            "    let policy_started = Instant::now();\n    let focused = run_focused_policy(",
        )
        .unwrap()
        .1
        .split_once("    let policy = ChangePolicyReport")
        .unwrap()
        .0;
    let body = include_str!("ordinary_main.rs").replace(
        "/* host phases */",
        &format!("    let policy_started = Instant::now();\n    let focused = run_focused_policy({ordered}"),
    );
    let (header, body) = body.split_once('\n').unwrap();
    let mut main =
        format!("{header}\nmod cargo_budget;\nmod policy_schedule;\nmod worker_scheduler;\n{body}");
    if import {
        main.push_str(&mount(dir, &["admission", "nested_load", "permits"]));
    }
    fs::write(dir.join("main.rs"), main).unwrap();
    let mut manifest = fs::OpenOptions::new()
        .append(true)
        .open(dir.join("Cargo.toml"))
        .unwrap();
    use std::io::Write;
    writeln!(manifest, "[[bin]]\nname='crew_fixture'\npath='main.rs'").unwrap();
    let started = Instant::now();
    let mut cargo = Command::new(env!("CARGO"));
    cargo
        .current_dir(dir)
        .env("CARGO_TARGET_DIR", dir.join("target"))
        .args(["build", "--offline", "--message-format=json"]);
    let features: &[_] = if import {
        &["--features", "import"]
    } else {
        &[]
    };
    cargo.args(features);
    let audit = run(&mut cargo);
    let artifacts = audit.matches("\"reason\":\"compiler-artifact\"").count();
    let bin = dir
        .join("target/debug")
        .join(format!("crew_fixture{}", env::consts::EXE_SUFFIX));
    println!(
        "ordinary import {import}: {artifacts} compile units, {} bytes, cold build {:?}",
        fs::metadata(&bin).unwrap().len(),
        started.elapsed()
    );
    super::check_closure(dir, "crew_fixture", import, features);
    if import {
        let upstream = run(Command::new(env!("CARGO"))
            .current_dir(dir)
            .env("CARGO_TARGET_DIR", dir.join("target"))
            .args([
                "test",
                "--offline",
                "--features",
                "import",
                "--bin",
                "crew_fixture",
            ]));
        print!("{upstream}");
    }
    bin
}

#[test]
#[ignore = "requires MORPH_RUNNER_SOURCE with the pinned consumer and system time(1)"]
fn replay_ordinary_caller() {
    let root = PathBuf::from(env::var_os("MORPH_RUNNER_SOURCE").expect("set MORPH_RUNNER_SOURCE"));
    let dir = env::temp_dir().join(format!("morph-ordinary-{}", std::process::id()));
    fs::create_dir(&dir).unwrap();
    let scratch = Scratch(dir);
    for import in [false, true] {
        let dir = scratch.0.join(if import { "import" } else { "slices" });
        let bin = build(&dir, import, &root);
        if import {
            print!("{}", run(Command::new(&bin).arg("pool")));
        }
        let check = dir.join("check");
        fs::create_dir_all(check.join("src")).unwrap();
        let mut fixture = format!("{FIXTURE_PACKAGE}\n[dependencies]\n");
        // Give a native root genuinely independent nested compiler work.
        for name in ["left", "right", "middle"] {
            let leaf = check.join(name);
            fs::create_dir_all(leaf.join("src")).unwrap();
            fs::write(
                leaf.join("Cargo.toml"),
                format!("[package]\nname='{name}'\nversion='0.0.0'\nedition='2024'\n"),
            )
            .unwrap();
            fs::write(leaf.join("src/lib.rs"), "pub fn reading() -> u64 { 7 }\n").unwrap();
            fixture.push_str(&format!("{name}={{path='../{name}'}}\n"));
        }
        fs::write(check.join("Cargo.toml"), fixture).unwrap();
        fs::write(check.join("src/lib.rs"), CARGO_FIXTURE).unwrap();
        if import {
            for trial in ["plain", "observe"] {
                let report = super::measured(
                    &bin,
                    [std::ffi::OsStr::new(trial), check.as_os_str()],
                    trial,
                );
                print!("{report}");
            }
        }
        for phase in ["order", "serial", "policy", "tests"] {
            let report = super::measured(
                &bin,
                [std::ffi::OsStr::new(phase), check.as_os_str()],
                phase,
            );
            print!("{report}");
        }
    }
}
