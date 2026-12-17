#[path = "../support/checkout.rs"]
mod checkout_path;
mod checks;
mod metadata;
use std::collections::{BTreeMap, BTreeSet};
use std::error::Error;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

type Result<T> = std::result::Result<T, Box<dyn Error>>;
type Words = BTreeMap<String, BTreeSet<PathBuf>>;

fn block<'a>(text: &'a str, name: &str) -> Result<&'a str> {
    text.split_once(&format!("<!-- {name} -->\n"))
        .and_then(|(_, tail)| tail.split_once("<!-- end -->"))
        .map(|(body, _)| body)
        .ok_or_else(|| format!("missing catalog block: {name}").into())
}

fn sources(dir: &Path, extension: &str, files: &mut BTreeSet<PathBuf>) -> Result<()> {
    for e in fs::read_dir(dir)? {
        let e = e?;
        let path = e.path();
        if e.file_type()?.is_dir() {
            if !matches!(
                e.file_name().to_str(),
                Some(".git" | "target" | "build" | "dist" | "node_modules")
            ) {
                sources(&path, extension, files)?;
            }
        } else if path.extension().is_some_and(|s| s == extension) {
            files.insert(path);
        }
    }
    Ok(())
}

fn word(s: &str, underscores: bool) -> bool {
    s.as_bytes().first().is_some_and(u8::is_ascii_lowercase)
        && s.bytes().all(|c| {
            c.is_ascii_lowercase() || c.is_ascii_digit() || c == b'-' || (underscores && c == b'_')
        })
}
fn scan(root: &Path, name: &str, entry: &Path) -> Result<Words> {
    let mut files = BTreeSet::from([entry.to_owned()]);
    let dir = root.join("examples").join(name);
    if dir.try_exists()? {
        sources(&dir, "rs", &mut files)?;
    }
    let mut found = Words::new();
    for path in files {
        let file = path.file_name().and_then(|s| s.to_str());
        if matches!(file, Some("checks.rs" | "tests.rs")) {
            continue;
        }
        let text = fs::read_to_string(&path)?;
        let source = text
            .split("#[cfg(test)]\nmod tests")
            .next()
            .unwrap()
            .lines()
            .filter(|line| !line.trim_start().starts_with("//"))
            .collect::<Vec<_>>()
            .join("\n");
        let dispatch = path == entry
            || file == Some("command.rs")
            || ["match args", "match mode", ".as_deref()"]
                .iter()
                .any(|m| source.contains(m));
        for (i, _) in source.match_indices('"') {
            let after = &source[i + 1..];
            // Inspect only the initial ASCII identifier, not the entire
            // distance to a subsequent quote in an unrelated literal.
            let len = after
                .bytes()
                .take_while(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_'))
                .count();
            let (s, tail) = after.split_at(len);
            let Some(tail) = tail.strip_prefix('"') else {
                continue;
            };
            let before = source[..i].trim_end();
            if s.strip_prefix("--").is_some_and(|s| word(s, false))
                || (dispatch
                    && word(s, true)
                    && (tail.trim_start().starts_with("=>")
                        || before.ends_with("==")
                        || (before.ends_with("Some(") && tail.trim_start().starts_with(')'))))
            {
                found
                    .entry(s.to_owned())
                    .or_default()
                    .insert(path.strip_prefix(root)?.to_owned());
            }
        }
    }
    Ok(found)
}

fn audit(root: &Path, catalog: &str, json: &str, list: bool) -> Result<()> {
    let mut groups = BTreeMap::new();
    for row in block(catalog, "target groups")?.lines() {
        let cell = row.trim_end_matches('|').rsplit('|').next().unwrap_or("");
        for name in cell.split('`').skip(1).step_by(2) {
            *groups.entry(name).or_insert(0usize) += 1;
        }
    }
    let mut expected = BTreeMap::new();
    for (name, words) in block(catalog, "command spellings")?
        .lines()
        .filter_map(|l| l.split_once(": "))
    {
        expected.insert(name, words.split_whitespace().collect::<BTreeSet<_>>());
    }
    let targets = metadata::targets(json)?;
    let mut errors = Vec::new();
    for name in groups
        .keys()
        .chain(expected.keys())
        .copied()
        .chain(targets.keys().map(String::as_str))
        .collect::<BTreeSet<_>>()
    {
        let count = groups.get(name).copied().unwrap_or(0);
        if !targets.contains_key(name) || count != 1 {
            errors.push(format!(
                "{name}: Cargo target={}, catalog groups={count}",
                targets.contains_key(name)
            ));
        }
        let Some(t) = targets.get(name) else {
            continue;
        };
        let entry = t.path.canonicalize()?;
        let actual = scan(root, name, &entry)?;
        let declared = expected.get(name);
        for (word, paths) in &actual {
            if !declared.is_some_and(|set| set.contains(word.as_str())) {
                errors.push(format!(
                    "{name}: classify {word} ({})",
                    paths
                        .iter()
                        .map(|p| p.display().to_string())
                        .collect::<Vec<_>>()
                        .join(", ")
                ));
            }
        }
        for &word in declared.into_iter().flatten() {
            if !actual.contains_key(word) {
                errors.push(format!("{name}: retired spelling {word}"));
            }
        }
        if list {
            let features = t.features.join(", ");
            println!(
                "{name} [{}] {}: {}",
                if features.is_empty() {
                    "no gate"
                } else {
                    &features
                },
                entry.strip_prefix(root)?.display(),
                actual
                    .keys()
                    .map(String::as_str)
                    .collect::<Vec<_>>()
                    .join(" ")
            );
        }
    }
    if list {
        for path in ["src/lib.rs", "src/experimental/mod.rs"] {
            let text = fs::read_to_string(root.join(path))?;
            let mut previous = "";
            for line in text.lines() {
                if let Some(name) = line
                    .strip_prefix("pub mod ")
                    .and_then(|s| s.strip_suffix(';'))
                {
                    println!(
                        "{path} {name} {}",
                        previous
                            .strip_prefix("#[cfg(")
                            .and_then(|s| s.strip_suffix(")]"))
                            .unwrap_or("inherits containing module")
                    );
                }
                previous = line;
            }
        }
        for line in fs::read_to_string(root.join("examples/tour/cited.rs"))?.lines() {
            if let Some(page) = line
                .trim()
                .strip_prefix('"')
                .and_then(|s| s.strip_suffix("\","))
                && page.starts_with("docs/")
                && page.ends_with(".md")
            {
                println!("tour excerpt source: {page}");
            }
        }
    }
    if !errors.is_empty() {
        return Err(errors.join("\n").into());
    }
    println!(
        "{} Cargo examples accounted for; no unclassified literal command spellings.",
        targets.len()
    );
    Ok(())
}

/// Compares this checkout's catalog with its Cargo targets and sources.
fn checkout(list: bool) -> Result<()> {
    let root = checkout_path::root().canonicalize()?;
    let output = Command::new("cargo")
        .current_dir(&root)
        .args([
            "metadata",
            "--no-deps",
            "--offline",
            "--locked",
            "--format-version=1",
        ])
        .output()?;
    if !output.status.success() {
        return Err(String::from_utf8_lossy(&output.stderr).into_owned().into());
    }
    audit(
        &root,
        &fs::read_to_string(root.join("docs/examples/experiments.md"))?,
        std::str::from_utf8(&output.stdout)?,
        list,
    )
}

fn main() -> Result<()> {
    match std::env::args().skip(1).collect::<Vec<_>>().as_slice() {
        [] => checkout(false),
        [arg] if arg == "--list" => checkout(true),
        [arg] if arg == "--filters" => checks::run(checkout_path::root()),
        _ => Err("usage: check_catalog [--list | --filters]".into()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    /// A new example or command spelling fails the default tests until the
    /// catalog names it.
    #[test]
    fn the_checkout_catalog_is_current() {
        if let Err(errors) = checkout(false) {
            panic!("{errors}");
        }
    }
    #[test]
    fn new_target_unknown_flag_and_retired_spelling_are_errors() -> Result<()> {
        let root = std::env::temp_dir().join(format!("morph-catalog-{}", std::process::id()));
        fs::create_dir(&root)?;
        struct Cleanup(PathBuf);
        impl Drop for Cleanup {
            fn drop(&mut self) {
                let _ = fs::remove_dir_all(&self.0);
            }
        }
        let _cleanup = Cleanup(root.clone());
        let root = root.canonicalize()?;
        fs::create_dir(root.join("examples"))?;
        fs::create_dir(root.join("src"))?;
        fs::write(
            root.join("Cargo.toml"),
            "[package]\nname='fixture'\nversion='0.0.0'\nedition='2024'\n",
        )?;
        fs::write(root.join("src/lib.rs"), "")?;
        fs::write(
            root.join("examples/fresh.rs"),
            "fn main() { let _ = \"--new\"; }",
        )?;
        let out = Command::new("cargo")
            .current_dir(&root)
            .args(["metadata", "--no-deps", "--offline", "--format-version=1"])
            .output()?;
        assert!(
            out.status.success(),
            "{}",
            String::from_utf8_lossy(&out.stderr)
        );
        let json = std::str::from_utf8(&out.stdout)?;
        let catalog = |name: &str, spelling: &str| {
            format!(
                "<!-- target groups -->\n| owner | {name} |\n<!-- end -->\n<!-- command spellings -->\nfresh: {spelling}\n<!-- end -->"
            )
        };
        let errors = |name, spelling| {
            audit(&root, &catalog(name, spelling), json, false)
                .unwrap_err()
                .to_string()
        };
        assert!(errors("", "--new").contains("fresh: Cargo target=true, catalog groups=0"));
        assert!(errors("`fresh`", "").contains("fresh: classify --new (examples/fresh.rs)"));
        assert!(errors("`fresh`", "--new --old").contains("fresh: retired spelling --old"));
        audit(&root, &catalog("`fresh`", "--new"), json, false)
    }
}
