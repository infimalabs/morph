//! Local Git only. Decode first-parent deltas, then independently check every
//! resulting path and size against that commit's complete tree.
use super::history::{Frame, decode, eligible};
use std::{collections::BTreeMap, fmt::Write, path::Path, process::Command};

pub(super) const JSON: &str = "762783414e6c4f8d670c9d87eb04913efb80d3be";
pub(super) const BYTES: &str = "19d1427c971f6b619356966163459e43f797de2f";
pub(super) const TRANSITIONS: usize = 128;

fn git(repo: &Path, args: &[&str]) -> Result<String, String> {
    let output = Command::new("git")
        .arg("-C")
        .arg(repo)
        .args(["--no-replace-objects", "-c", "core.quotePath=false"])
        .args(args)
        .env("GIT_NO_LAZY_FETCH", "1")
        .output()
        .map_err(|e| e.to_string())?;
    if !output.status.success() {
        return Err(String::from_utf8_lossy(&output.stderr).into_owned());
    }
    String::from_utf8(output.stdout).map_err(|e| e.to_string())
}

pub(super) fn load(repo: &Path, pin: &str) -> Result<Vec<Frame>, String> {
    let revisions = git(
        repo,
        &["rev-list", "--first-parent", "--max-count=129", pin],
    )?;
    let commits: Vec<_> = revisions.lines().rev().collect();
    if commits.len() != TRANSITIONS + 1 {
        return Err(format!(
            "need {TRANSITIONS} first-parent transitions through {pin}"
        ));
    }
    let mut raw = format!("@{}\n", commits[0]);
    let mut sizes = BTreeMap::new();
    let mut inventories = Vec::new();
    let mut excluded = 0;
    for &commit in &commits {
        let mut tree = BTreeMap::new();
        let listing = git(repo, &["ls-tree", "-rlz", commit])?;
        for entry in listing.split_terminator('\0') {
            let (meta, path) = entry.split_once('\t').unwrap();
            let mut cols = meta.split_ascii_whitespace();
            let mode = cols.next().unwrap();
            if !eligible(mode, path) {
                excluded += 1;
                continue;
            }
            if path.contains(['"', '\\']) || path.chars().any(char::is_control) {
                return Err(format!("unsupported quoted path: {path:?}"));
            }
            let oid = cols.nth(1).unwrap();
            let bytes: i64 = cols.next().unwrap().parse().unwrap();
            sizes.insert(oid.to_owned(), bytes);
            tree.insert(path.to_owned(), bytes);
            if inventories.is_empty() {
                writeln!(raw, ":000000 {mode} 0 {oid} A\t{path}").unwrap();
            }
        }
        inventories.push(tree);
    }
    raw.push_str(&git(
        repo,
        &[
            "log",
            "--first-parent",
            "--diff-merges=first-parent",
            "--reverse",
            "--max-count=128",
            "--format=@%H",
            "--raw",
            "--no-abbrev",
            "--no-color",
            "--no-ext-diff",
            "-M100%",
            pin,
        ],
    )?);
    let history = decode(&raw, &sizes);
    if history.len() != commits.len() {
        return Err(format!("incomplete changes through {pin}"));
    }
    let mut eligible_rows = 0;
    for ((frame, commit), tree) in history.iter().zip(commits).zip(inventories) {
        eligible_rows += tree.len();
        if frame.label != commit
            || frame.files.len() != tree.len()
            || frame
                .files
                .values()
                .any(|f| tree.get(f.path.as_ref()) != Some(&f.bytes))
        {
            return Err(format!("inventory disagreement at {commit}"));
        }
    }
    println!(
        "{pin}: {TRANSITIONS} transitions from {}; opening files={}, file-revisions eligible={eligible_rows} excluded={excluded}",
        history[0].label,
        history[0].files.len()
    );
    Ok(history)
}
