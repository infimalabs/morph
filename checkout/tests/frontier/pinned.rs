use crate::support::{Scratch, run};
use std::{env, fs, path::Path, process::Command};

const PIN: &str = "c25bf71e88ebf659222fbf8ebaeed2cf8ffb00d6";

fn read(root: &Path, file: &str) -> String {
    run(Command::new("git").arg("-C").arg(root).args([
        "--no-replace-objects",
        "show",
        &format!("{PIN}:{file}.rs"),
    ]))
}

fn section<'a>(code: &'a str, start: &str, end: &str) -> &'a str {
    code[code.find(start).unwrap()..].split_once(end).unwrap().0
}

fn replace(code: &str, from: &str, to: &str, new: &str) -> String {
    code.replacen(section(code, from, to), new, 1)
}

fn bytes(code: &str) -> usize {
    code.bytes().filter(|b| !b.is_ascii_whitespace()).count()
}

// Each host is a separate crate. Even granting a free shared implementation,
// charge each the declaration needed to make it visible, once per crate.
const IMPORT: &str = "mod tree;";

fn measure(name: &str, scan: &str, tree: &str) {
    println!(
        "{name} caller bytes: scan {}, tree {} + {} import = {}",
        bytes(scan),
        bytes(tree),
        bytes(IMPORT),
        bytes(tree) + bytes(IMPORT)
    );
}

fn session(root: &Path) -> (String, String) {
    let load = |name: &str| read(root, &format!("spice/src/session_command/{name}"));
    let dataset = load("dataset");
    let project = load("project");
    let aggregate = load("dataset/aggregate");
    let mut driver = include_str!("streams.rs").to_owned();
    driver.push_str(section(
        &aggregate,
        "const SOURCE_LIMIT",
        "const WINDOW_TURN_LIMIT",
    ));
    driver.push_str(section(&aggregate, "pub(crate) fn admit_sources(", "\n}"));
    driver.push_str("\n}\n");
    driver.push_str(section(
        &dataset,
        "const MAX_FRONTIER_RESULTS",
        "pub(crate) const OPEN_TURN_LIMIT",
    ));
    driver.push_str(section(
        &dataset,
        "pub(crate) enum FrontierDirection",
        "pub(crate) fn reduce_record(",
    ));
    driver.push_str(section(
        &load("dataset/horizon"),
        "pub(super) fn admit_source_order(",
        "pub(crate) fn recent_compaction_horizon(",
    ));
    driver.push_str("#[derive(Debug, Clone)]\n");
    driver.push_str(section(
        &load("model"),
        "pub(crate) struct CompactionRecord",
        "#[derive(",
    ));
    driver.push_str("#[derive(Default)]\n");
    driver.push_str(section(
        &project,
        "pub(crate) struct Filters",
        "impl Filters",
    ));
    driver.push_str("impl Filters {\n");
    driver.push_str(section(
        &project,
        "pub(crate) fn turn_matches(",
        "/// The briefing",
    ));
    driver.push_str(section(
        &project,
        "pub(crate) fn turn_end(",
        "fn optional_bound(",
    ));

    let scan = [
        section(
            &aggregate,
            "pub(super) fn merge_compactions(",
            "pub(super) fn source_view(",
        ),
        section(
            &aggregate,
            "fn merge_ready_turns(",
            "pub(crate) fn admit_sources(",
        ),
    ]
    .concat();
    let tree = replace(
        &scan,
        "while let Some(index) = sources",
        "rows.push(",
        r#"
        let mut nodes = vec![0; sources.len().saturating_sub(1)];
        let mut tree = crate::tree::Tree::new(&mut sources, &mut nodes, VecDeque::front,
            |a,b| (&a.ts, &a.source).cmp(&(&b.ts, &b.source))).unwrap();
        while let Some(index) = tree.winner() {
    "#,
    )
    .replace("sources[index]", "tree.edit(index)");
    let tree = replace(
        &tree,
        "while let Some(index) = streams",
        "let turn = streams[index]",
        r#"
        let mut nodes = vec![0; streams.len().saturating_sub(1)];
        let mut tree = crate::tree::Tree::new(streams, &mut nodes, |s| s.ready.front(),
            |a,b| (&a.start_ts, &a.source).cmp(&(&b.start_ts, &b.source))).unwrap();
        while let Some(index) = tree.winner() {
            let stream = tree.edit(index);
    "#,
    )
    .replace("streams[index]", "stream");
    measure("session", &scan, &tree);
    let trace = |code: String| {
        let code = code
            .replace("rows.push(", "println!(\"compaction {index}\"); rows.push(")
            .replace(
                "accept(turn)?;",
                "println!(\"turn {index}\"); accept(turn)?;",
            );
        format!("mod session {{\n{driver}\n{code}\n}}\n")
    };
    (trace(scan), trace(tree))
}

fn gate(root: &Path) -> (String, String) {
    let load = |name: &str| read(root, &format!("gate/src/workspace_tests{name}"));
    let planner = load("");
    let proof = load("/proof");
    let mut driver = include_str!("../partition/driver.rs")
        .split_once("fn package(")
        .unwrap()
        .0
        .to_owned();
    driver.push_str(section(
        &planner,
        "const PROOF_TARGETS_PER_SHARD",
        "const PROGRESS_INTERVAL",
    ));
    driver.push_str("#[derive(Clone, Debug, Eq, Ord, PartialEq, PartialOrd)]\n");
    driver.push_str(section(
        &load("/inventory"),
        "pub(super) struct TargetIdentity",
        "#[derive(Clone, Debug)]",
    ));
    driver.push_str(section(
        &planner,
        "fn partition_with_target_limit(",
        "fn partition_package(",
    ));
    driver.push_str(section(
        &planner,
        "fn validate_partition_with_target_limit(",
        "#[cfg(test)]",
    ));
    driver.push_str("fn identity(package: &PackageInventory) -> String {\n");
    let shard = section(&proof, "fn test_shard(", "fn relative_manifest(");
    driver.push_str(section(shard, "let targets = package", "let provenance ="));
    driver.push_str(
        shard
            .split_once("action_id: ")
            .unwrap()
            .1
            .split_once(",\n")
            .unwrap()
            .0,
    );
    driver.push_str("\n}\n");
    driver.push_str(include_str!("groups.rs"));

    let scan = section(&planner, "fn partition_package(", "fn target_source_bytes(");
    // Keep the load and its target list in the same editable slot. No
    // duplicate eligibility count, cloned key or mutable external rank.
    let tree = replace(
        scan,
        "let mut targets_by_shard",
        "for (weight, target)",
        r#"
        let mut shards = vec![(0_u64, Vec::<TargetIdentity>::new()); shard_count];
        let mut nodes = vec![0; shard_count.saturating_sub(1)];
        let mut tree = crate::tree::Tree::new(&mut shards, &mut nodes,
            |s| (s.1.len() < targets_per_shard).then_some(s),
            |a,b| (a.0, a.1.len()).cmp(&(b.0, b.1.len()))).unwrap();
    "#,
    );
    let tree = replace(
        &tree,
        "let index = (0..shard_count)",
        ".expect(\"minimum shard",
        "let index = tree.winner()",
    )
    .replace(
        "targets_by_shard[index].push",
        "let (load, targets) = tree.edit(index); targets.push",
    )
    .replace("weights_by_shard[index]", "(*load)")
    .replace(
        "for targets in &mut targets_by_shard",
        "for (_, targets) in &mut shards",
    )
    .replace("targets_by_shard", "shards")
    .replace(".map(|targets|", ".map(|(_, targets)|");
    measure("gate", scan, &tree);
    let trace = |code: &str| {
        let code = code.replace("retains target capacity\");", "retains target capacity\"); println!(\"{} {} {weight} {index}\", package.id, target.name);");
        format!("mod gate {{\n{driver}\n{code}\n}}\n")
    };
    (trace(scan), trace(&tree))
}

#[test]
#[ignore = "requires MORPH_RUNNER_SOURCE containing the pinned Spice revision"]
fn compare_pinned() {
    let root = env::var_os("MORPH_RUNNER_SOURCE").expect("set MORPH_RUNNER_SOURCE");
    let root = Path::new(&root);
    let (sessions, retained_sessions) = session(root);
    let (groups, retained_groups) = gate(root);
    let dir = env::temp_dir().join(format!("morph-frontier-{}", std::process::id()));
    fs::create_dir(&dir).unwrap();
    let scratch = Scratch(dir);
    let dir = &scratch.0;
    let tree = include_str!("tree.rs");
    fs::write(dir.join("tree.rs"), tree).unwrap();
    println!("shared private tree: {} bytes", bytes(tree));
    let replay = |name: &str, modules: &str, session: String, gate: String| {
        let main = "fn main() { session::drive(); gate::drive(); }";
        let source = dir.join(format!("{name}.rs"));
        let bin = dir.join(format!("{name}{}", env::consts::EXE_SUFFIX));
        fs::write(&source, format!("{modules}\n{session}{gate}{main}")).unwrap();
        run(Command::new("rustc")
            .current_dir(dir)
            .arg("--edition=2024")
            .arg(source)
            .arg("-o")
            .arg(&bin));
        run(Command::new(bin).current_dir(dir))
    };
    let scan = replay("scan", "", sessions, groups);
    let retained = replay("retained", IMPORT, retained_sessions, retained_groups);
    for (i, (a, b)) in scan.lines().zip(retained.lines()).enumerate() {
        assert_eq!(a, b, "trace row {i}");
    }
    assert_eq!(scan.len(), retained.len(), "truncated trace");
    println!("{} identical trace rows", scan.lines().count());
}
