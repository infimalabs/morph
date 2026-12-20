// Compiled in a disposable directory with the pinned partitioner, validator,
// source weighing and package input selector. Metadata is generated here: only
// one test kind, feature set and profile per package; no build scripts.
use std::cmp::Ordering;
use std::collections::{BTreeMap, BTreeSet};
use std::fmt;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::Duration;

#[derive(Debug, Clone, Eq, Ord, PartialEq, PartialOrd)]
struct DeclaredPathSource {
    path: PathBuf,
}

#[derive(Debug)]
struct WorkspaceTestError(String);

impl WorkspaceTestError {
    fn new(detail: String) -> Self {
        Self(detail)
    }
}

struct Inventory {
    packages: Vec<PackageInventory>,
}

struct PackageInventory {
    name: String,
    id: String,
    root: PathBuf,
    targets: Vec<TargetIdentity>,
    declared_targets: Vec<TargetIdentity>,
    removed_targets: Vec<TargetIdentity>,
    dependencies: Vec<PathBuf>,
    namespace_context: String,
    compile_time_authority: Option<String>,
    data_roots: Vec<PathBuf>,
}

fn package(root: &Path, name: &str, indices: std::ops::Range<usize>) -> PackageInventory {
    let directory = root.join(name);
    let targets = indices
        .map(|id| {
            let source = directory.join(format!("t{id:02}.rs"));
            let declared = vec![DeclaredPathSource {
                path: directory.join("shared.rs"),
            }];
            TargetIdentity {
                source_bytes: target_source_bytes(&source, &declared).unwrap(),
                declared_path_sources: declared,
                name: format!("t{id:02}"),
                source,
                required_features: vec![name.into()],
                kind: "test".into(),
                package: name.into(),
            }
        })
        .collect::<Vec<_>>();
    PackageInventory {
        name: name.into(),
        id: format!("{name} 0.1.0"),
        namespace_context: name.into(),
        root: directory,
        declared_targets: targets.clone(),
        targets,
        removed_targets: vec![],
        dependencies: vec![],
        compile_time_authority: None,
        data_roots: vec![],
    }
}

fn main() {
    let root = std::env::current_dir().unwrap();
    let n = REPLAY_TARGETS;
    let inventory = Inventory {
        packages: vec![package(&root, "a", 0..n), package(&root, "b", n..n + 1)],
    };
    let limit = PROOF_TARGETS_PER_SHARD;
    let groups = partition_with_target_limit(&inventory, limit);
    validate_partition_with_target_limit(&inventory, &groups, limit).unwrap();
    assert!(validate_partition_with_target_limit(&inventory, &groups[1..], limit).is_err());
    if let Some(executable) = std::env::args_os().nth(1) {
        run_children(&root, &inventory, &groups, Path::new(&executable));
        return;
    }
    let mut ids = groups.iter().map(identity).collect::<Vec<_>>();
    ids.sort();
    for id in ids {
        println!("{id}");
    }
    let paths = ["Cargo.lock".into(), "notes".into()];
    for package in &inventory.packages {
        let roots = BTreeSet::from([package.root.clone()]);
        let selected =
            selected_package_input_paths(&inventory, &root, &roots, &paths, &[]).unwrap();
        assert!(selected.contains("Cargo.lock"));
        assert!(!selected.contains("notes"));
        assert_eq!(selected.len(), package.targets.len() + 2);
        assert!(selected.contains(&format!("{}/shared.rs", package.name)));
    }
    assert_eq!(SHARD_DEADLINE.as_secs(), 180);
    assert_eq!(WORKSPACE_PREBUILD_DEADLINE.as_secs(), 1800);
}
