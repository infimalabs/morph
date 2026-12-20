use super::replay::{N, Plan, compare, verify};
use super::support::{Scratch, run, source};
use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

fn section<'a>(code: &'a str, start: &str, end: &str) -> &'a str {
    let tail = &code[code.find(start).unwrap()..];
    tail.split_once(end).unwrap().0
}

fn build(dir: &Path, root: &Path) -> PathBuf {
    let read = |path: &str| source(root, &format!("gate/src/workspace_tests{path}.rs"));
    let planner = read("");
    let proof = read("/proof");
    let provenance = read("/proof/input_provenance");
    let inventory = read("/inventory");
    let test = section(&proof, "fn test_shard(", "fn relative_manifest(");
    let mut program = String::from("mod consumer {\n");
    program.push_str(&include_str!("driver.rs").replace("fn main()", "pub fn drive()"));
    program.push_str(section(
        &planner,
        "const PROOF_TARGETS_PER_SHARD",
        "const PROGRESS_INTERVAL",
    ));
    program.push_str(section(
        &planner,
        "fn partition_with_target_limit(",
        "#[cfg(test)]",
    ));
    program.push_str("#[derive(Clone, Debug, Eq, Ord, PartialEq, PartialOrd)]\n");
    program.push_str(section(
        &inventory,
        "pub(super) struct TargetIdentity",
        "#[derive(Clone, Debug)]",
    ));
    program.push_str(section(
        &proof,
        "pub(super) fn path_text",
        "fn canonical_digest",
    ));
    program.push_str(provenance.strip_prefix("use super::*;").unwrap());
    program.push_str("\nfn identity(package: &PackageInventory) -> String {\n");
    program.push_str(section(test, "let targets = package", "let provenance ="));
    let action = test
        .split_once("action_id: ")
        .unwrap()
        .1
        .split_once(",\n")
        .unwrap()
        .0;
    program.push_str(action);
    program.push_str("\n}\n}\nfn main() { consumer::drive() }\n");
    fs::write(dir.join("main.rs"), program).unwrap();
    let bin = dir.join(format!("planner{}", env::consts::EXE_SUFFIX));
    run(Command::new("rustc")
        .current_dir(dir)
        .args(["--edition=2024", "main.rs", "-o"])
        .arg(&bin));
    bin
}

fn plan(bin: &Path, dir: &Path) -> Plan {
    let output = run(Command::new(bin).current_dir(dir).arg(N.to_string()));
    let mut groups = vec![];
    for line in output.lines() {
        let (package, members) = line.split_once("::").unwrap();
        let targets = members
            .split(',')
            .map(|name| {
                let id = name
                    .strip_prefix("test:t")
                    .unwrap()
                    .parse::<usize>()
                    .unwrap();
                assert_eq!(
                    package,
                    if id == N {
                        "cargo:test:b"
                    } else {
                        "cargo:test:a"
                    }
                );
                id
            })
            .collect::<Vec<_>>();
        groups.push(targets);
    }
    verify(&groups);
    groups
}

#[test]
#[ignore = "requires MORPH_RUNNER_SOURCE with the pinned consumer commit"]
fn compare_consumer() {
    let root = PathBuf::from(env::var_os("MORPH_RUNNER_SOURCE").expect("set MORPH_RUNNER_SOURCE"));
    let dir = env::temp_dir().join(format!("morph-rerun-{}", std::process::id()));
    fs::create_dir(&dir).unwrap();
    let scratch = Scratch(dir);
    let dir = &scratch.0;
    let bin = build(dir, &root);
    for package in ["a", "b"] {
        fs::create_dir(dir.join(package)).unwrap();
        fs::write(dir.join(package).join("shared.rs"), "// 0").unwrap();
    }
    for id in 0..=N {
        let package = if id == N { "b" } else { "a" };
        let code = if id == 0 {
            "// giant\n".repeat(128)
        } else {
            String::new()
        };
        fs::write(
            dir.join(format!("{package}/t{id:02}.rs")),
            code + "mod shared;\n",
        )
        .unwrap();
    }
    fs::write(dir.join("Cargo.lock"), "version = 4\n").unwrap();
    let original = plan(&bin, dir);
    // Each invocation is a new process. Same-size shared edits change proof
    // inputs even when they leave every source weight and boundary alone.
    for revision in 0..3 {
        fs::write(dir.join("a/shared.rs"), format!("// {revision}")).unwrap();
        assert_eq!(plan(&bin, dir), original);
        fs::write(dir.join("notes"), format!("unrelated {revision}")).unwrap();
        assert_eq!(plan(&bin, dir), original);
    }
    compare(Some(original));
}
