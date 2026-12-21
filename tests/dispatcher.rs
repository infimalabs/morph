//! Build the pinned consumer's actual dispatch loop, not a model of its worker logic.
//! Only the deterministic callback harness and the proposed adapter live here.

#[allow(dead_code)]
#[path = "support/admission.rs"]
mod admission;
#[allow(dead_code)]
#[path = "support/permits.rs"]
mod permits;

use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::Instant;

mod support;
use support::{Scratch, kernel, mount, run, source};

const SOURCE: &str = "spice/src/gate_command/prove/single_flight";
const UNIT: &str = r#"
    fn limit(self, load: Option<f64>, active: usize, pending: usize) -> usize {
        use crate::admission::{Offer, Room, Window, choose};
        // Load may already include the active roots. Charge at least those roots,
        // not the sum. This estimates spare capacity, not a permit or a CPU bound.
        let room = load.filter(|v| v.is_finite() && *v >= 0.0).map_or(Room::Missing, |v| {
            Room::Fresh(self.cpus.saturating_sub(active.max(v.ceil() as usize)))
        });
        let offers: [_; MAX_PARALLEL_ACTIONS] = std::array::from_fn(|i| {
            let starts = i + 1;
            Offer { starts, demand: starts, saving: starts as u64, transition: 0 }
        });
        let window = Window { ceiling: self.ceiling, active, room, progress: true };
        choose(window, &offers[..pending.min(offers.len())]).committed
    }
"#;
const ADAPTER: &str = r#"
    fn limit(self, (load, peak, stale): super::Reading, active: usize, pending: usize) -> usize {
        use crate::{admission::Room, nested_load::Load};
        let occupied = load.filter(|v| v.is_finite() && *v >= 0.0)
            .map_or(Room::Missing, |v| Room::Fresh(v.ceil() as usize));
        let children = if stale { Room::Stale } else { peak.map_or(Room::Missing, Room::Fresh) };
        Load { capacity: self.cpus, occupied, children }.width(self.ceiling, active, pending).committed
    }
"#;
const DIRECT: &str = r#"
    fn limit(self, (load, peak, stale): super::Reading, active: usize, pending: usize) -> usize {
        let extra = match (load, peak) {
            (Some(v), Some(n)) if !stale => {
                let free = self.cpus.saturating_sub((v.ceil() as usize).max(active * (1+n)));
                free / (1+n)
            }
            _ => 0,
        };
        (active + pending.min(extra)).max(1).min(self.ceiling)
    }
"#;

fn dispatcher(source: &str, policy: &str) -> String {
    // Omit OS sampling and upstream test fixtures. Use the same callback to
    // observe dispatch boundaries in all builds, immediately before recv().
    let (code, _) = source.split_once("/// One-minute load average").unwrap();
    let mut code = code
        .replace(
            "mut load: impl",
            "mut boundary: impl FnMut(usize), mut load: impl",
        )
        .replace("FnMut() -> Option<f64>", "FnMut() -> super::Reading")
        .replace(
            "let (index, outcome) = completions",
            "boundary(active); let (index, outcome) = completions",
        );
    let input = match policy {
        "candidate" | "direct" => "load()",
        _ => "load().0",
    };
    let call = if matches!(policy, "candidate" | "direct" | "unit") {
        format!("budget.limit({input}, active, next.as_ref().map_or(0, |(i, _)| total - i))")
    } else {
        format!("budget.limit({input})")
    };
    code = code.replace("budget.limit(load())", &call);
    if policy != "original" {
        let start = code.find("    /// Current dispatch width").unwrap();
        let end = start + code[start..].find("\n}").unwrap();
        let removed = code[start..end].lines().count();
        let branch = match policy {
            "serial" => "    fn limit(self, _: Option<f64>) -> usize { self.ceiling.min(1) }",
            "open" => "    fn limit(self, _: Option<f64>) -> usize { self.ceiling }",
            "unit" => UNIT,
            "direct" => DIRECT,
            "candidate" => ADAPTER,
            _ => unreachable!(),
        };
        code.replace_range(start..end, branch);
        let constant = code.find("const CPUS_PER_ACTION").unwrap();
        let stop = code.find("const MAX_PARALLEL_ACTIONS").unwrap();
        code.replace_range(constant..stop, "");
        if policy == "candidate" {
            println!(
                "adapter: removed {} lines, added {} including changed call",
                removed + 2,
                branch.trim().lines().count() + 1
            );
        }
    }
    code.push_str(
        "\npub(super) fn fixture(cpus: usize) -> Budget { Budget { cpus, ..Budget::detect() } }\n",
    );
    code
}

fn harness(parent: &str) -> String {
    // Take the actual contiguous-wave grouping from the enclosing caller.
    // The boundary after grouping is where real proof leases would begin.
    let start = parent.find("while let Some((index, action))").unwrap();
    let end = parent.find("match run_wave(").unwrap();
    let mut runner = include_str!("dispatcher/runner.rs").replace(
        "/* consumer grouping */",
        &format!("{}groups.push(actions); }}", &parent[start..end]),
    );
    runner.push_str("\nmod schedule;\n");
    runner
}

// Check the same feature selection and lockfile as the measured build.
// Inspect after timing the build: Cargo's artifact event count is telemetry.
fn check_closure(dir: &Path, fixture: &str, imported: bool, features: &[&str]) {
    let tree = run(Command::new(env!("CARGO"))
        .current_dir(dir)
        .args([
            "tree",
            "--offline",
            "--locked",
            "--edges",
            "normal,build",
            "--prefix",
            "none",
            "--format",
            "{p}",
        ])
        .args(features));
    assert!(
        matches_checkout(&tree, dir, fixture, imported),
        "unexpected dependency closure of {}:\n{tree}",
        dir.display()
    );
}

fn matches_checkout(tree: &str, dir: &Path, fixture: &str, imported: bool) -> bool {
    // A local package is uniquely bound by its manifest directory. A
    // registry name or another version from a different tree cannot stand
    // in for it. Keep spaces in paths; Cargo may mark repeated edges (*).
    let fixture_dir = dir.canonicalize().unwrap();
    let kernel = kernel().canonicalize().unwrap();
    let mut expected = std::collections::BTreeSet::from([(fixture, fixture_dir.as_path())]);
    if imported {
        expected.insert(("morph", kernel.as_path()));
    }
    let packages: Option<std::collections::BTreeSet<_>> = tree
        .lines()
        .map(|line| {
            let line = line.strip_suffix(" (*)").unwrap_or(line);
            let (package, path) = line.strip_suffix(')')?.split_once(" (")?;
            let (name, _) = package.split_once(" v")?;
            Some((name, Path::new(path)))
        })
        .collect();
    packages.as_ref() == Some(&expected)
}

#[test]
fn dispatcher_closure_rejects_substitution_and_duplicate_names() {
    let kernel = kernel().canonicalize().unwrap();
    let dir = env::temp_dir().canonicalize().unwrap();
    let fixture = format!("trial v0.0.0 ({})\n", dir.display());
    let imported = format!("{fixture}morph v0.1.0 ({})\n", kernel.display());
    let foreign = format!("morph v0.1.0 ({}/another checkout)\n", dir.display());
    assert!(matches_checkout(&fixture, &dir, "trial", false));
    assert!(matches_checkout(&imported, &dir, "trial", true));
    for unexpected in [
        format!("{fixture}{foreign}"),
        format!("{imported}{foreign}"),
        format!("{imported}morph v0.2.0\n"),
    ] {
        assert!(!matches_checkout(&unexpected, &dir, "trial", true));
    }
}

fn build(dir: &Path, policy: &str, schedule: String, runner: &str) -> Vec<Vec<usize>> {
    fs::create_dir(dir).unwrap();
    let mut manifest = String::from(
        "[package]\nname='trial'\nversion='0.0.0'\nedition='2024'\npublish=false\n[[bin]]\nname='trial'\npath='main.rs'\n[workspace]\n",
    );
    let imported = matches!(policy, "unit" | "candidate");
    if policy == "candidate" {
        manifest.push_str("[features]\ndefault=['nested']\nnested=[]\n");
    } else {
        manifest.push_str("[features]\nnested=[]\n");
    }
    let mut runner = runner.to_owned();
    if imported {
        manifest.push_str(&format!(
            "[dependencies.morph]\npath={:?}\ndefault-features=false\n",
            kernel()
        ));
        let modules: &[_] = if policy == "candidate" {
            &["admission", "nested_load"]
        } else {
            &["admission"]
        };
        runner.push_str(&mount(dir, modules));
    }
    fs::write(dir.join("Cargo.toml"), manifest).unwrap();
    fs::write(dir.join("schedule.rs"), schedule).unwrap();
    fs::write(dir.join("main.rs"), runner).unwrap();
    let started = Instant::now();
    let messages = run(Command::new(env!("CARGO"))
        .current_dir(dir)
        .env("CARGO_TARGET_DIR", dir.join("target"))
        .args(["build", "--offline", "--message-format=json"]));
    let artifacts = messages.matches("\"reason\":\"compiler-artifact\"").count();
    let bin = dir
        .join("target/debug")
        .join(format!("trial{}", env::consts::EXE_SUFFIX));
    println!(
        "{policy}: {artifacts} artifacts, {} bytes, cold build {:?}",
        fs::metadata(&bin).unwrap().len(),
        started.elapsed()
    );
    check_closure(dir, "trial", imported, &[]);
    let output = measured(&bin, [std::ffi::OsStr::new(policy)], policy);
    print!("{output}");
    output
        .lines()
        .map(|line| {
            line.split_whitespace()
                .skip(1)
                .map(|n| n.parse().unwrap())
                .collect()
        })
        .collect()
}

fn measured<'a>(
    bin: &Path,
    args: impl IntoIterator<Item = &'a std::ffi::OsStr>,
    label: &str,
) -> String {
    let mut timer = Command::new("/usr/bin/time");
    let output = timer
        .arg(if cfg!(target_os = "macos") {
            "-l"
        } else {
            "-v"
        })
        .arg(bin)
        .args(args)
        .env("REPLAY_CARGO", env!("CARGO"))
        .output()
        .unwrap();
    let diagnostics = String::from_utf8_lossy(&output.stderr);
    assert!(
        output.status.success(),
        "{}\n{diagnostics}",
        String::from_utf8_lossy(&output.stdout),
    );
    for line in diagnostics.lines().filter(|line| {
        line.contains(" user ")
            || line.contains("User time")
            || line.contains("System time")
            || line.contains("resident set size")
    }) {
        println!("{label}: {}", line.trim());
    }
    String::from_utf8(output.stdout).unwrap()
}

#[test]
#[ignore = "requires MORPH_RUNNER_SOURCE with the pinned consumer and system time(1)"]
fn replay_dispatcher() {
    let root = PathBuf::from(env::var_os("MORPH_RUNNER_SOURCE").expect("set MORPH_RUNNER_SOURCE"));
    let schedule = source(&root, &format!("{SOURCE}/schedule.rs"));
    let runner = harness(&source(&root, &format!("{SOURCE}.rs")));
    let dir = env::temp_dir().join(format!("morph-dispatch-{}", std::process::id()));
    fs::create_dir(&dir).unwrap();
    let scratch = Scratch(dir);
    println!(
        "case wait completed peak_roots peak_nested excess_demand_ticks switches prebuild reads elapsed"
    );
    let [old, serial, open, unit, direct, candidate] =
        ["original", "serial", "open", "unit", "direct", "candidate"].map(|policy| {
            build(
                &scratch.0.join(policy),
                policy,
                dispatcher(&schedule, policy),
                &runner,
            )
        });
    let [
        steady,
        burst,
        misleading,
        missing,
        cold,
        warm,
        stale,
        reversal,
    ] = [0, 1, 2, 3, 4, 5, 6, 7];
    let [wait, excess] = [0, 4];
    assert_eq!(candidate, direct);
    assert!(candidate[steady][wait] < old[steady][wait]);
    assert_eq!(candidate[steady], open[steady]);
    assert!(candidate[burst][excess] < open[burst][excess]);
    assert!(unit[misleading][excess] > old[misleading][excess]);
    assert_eq!(candidate[misleading][excess], old[misleading][excess]);
    assert!(candidate[reversal][excess] > candidate[misleading][excess]);
    assert!(candidate[reversal][excess] < unit[reversal][excess]);
    assert!(candidate[cold][wait] > candidate[steady][wait]);
    assert_eq!(candidate[warm], open[warm]);
    assert_eq!(candidate[stale], serial[stale]);
    assert_eq!(candidate[missing], serial[missing]);
    assert!(candidate[missing][wait] > old[missing][wait]);
}

#[path = "dispatcher/ordinary.rs"]
mod ordinary;
