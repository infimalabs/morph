//! Check the test selections in Markdown, without running the cited tests.
use super::{Result, metadata, sources};
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

// Many citations share a binary. Build all named targets for the same package,
// profile and features together; leave test selection to libtest itself.
type Args = Vec<String>;
type Citations = BTreeMap<Args, Vec<String>>;
type Targets = BTreeMap<Args, Citations>;

fn markdown(root: &Path) -> Result<BTreeSet<PathBuf>> {
    if root.join(".git").exists() {
        let files = output(
            Command::new("git")
                .current_dir(root)
                .args(["ls-files", "-z", "--", "*.md"]),
        )?;
        return Ok(files.split_terminator('\0').map(PathBuf::from).collect());
    }
    let mut files = BTreeSet::new();
    sources(root, "md", &mut files)?;
    Ok(files
        .into_iter()
        .map(|p| p.strip_prefix(root).unwrap().to_owned())
        .collect())
}

fn commands(text: &str, mut visit: impl FnMut(usize, &str)) {
    let mut fence = false;
    let mut lines = text.lines().enumerate();
    let mut wrapped = false;
    while let Some((index, line)) = lines.next() {
        if line.trim_start().starts_with("```") {
            fence = !fence;
            continue;
        }
        for (start, _) in line.match_indices("cargo test ") {
            let before = &line[..start];
            let inline = wrapped ^ (before.matches('`').count() % 2 == 1);
            if !fence && !inline {
                continue;
            }
            let mut cmd = line[start..].to_owned();
            // Inline spans may wrap, shell recipes may continue with a backslash.
            let mut rest = lines.clone();
            while (!fence && !cmd.contains('`')) || cmd.ends_with('\\') {
                let Some((_, next)) = rest.next() else { break };
                if cmd.ends_with('\\') {
                    cmd.pop();
                }
                cmd.push(' ');
                cmd.push_str(next.trim_start());
            }
            let cmd = cmd
                .split(['`', '<', '>', '|', ';', '&', '#'])
                .next()
                .unwrap();
            visit(index + 1, cmd.trim_end());
        }
        if !fence && (wrapped || line.contains("`cargo test ")) {
            wrapped ^= line.matches('`').count() % 2 == 1;
        }
    }
}

/// Parse only literal Cargo selectors. Neither a shell nor arbitrary Cargo
/// options from a document are needed to ask a harness for its test names.
fn split(command: &str) -> Result<Option<(Args, Args, Args, Args)>> {
    let mut words = command
        .split_whitespace()
        .skip(2)
        .map(|s| s.trim_matches(['\'', '"']));
    if command.contains('$') || words.clone().any(|w| matches!(w, "EXAMPLE" | "FILTER")) {
        return Ok(None);
    }
    let (mut cargo, mut target, mut harness) = (vec![], vec![], vec![]);
    let mut release = false;
    while let Some(word) = words.next() {
        match word {
            "--locked" | "--offline" | "--no-fail-fast" => (),
            "--release" => release = true,
            "--lib" | "--doc" => target.push(word.to_owned()),
            "--example" | "--test" | "--bin" => {
                target.extend([
                    word.to_owned(),
                    words.next().ok_or("missing target")?.to_owned(),
                ]);
            }
            "--no-default-features" | "--all-features" | "--workspace" => {
                cargo.push(word.to_owned())
            }
            "-p" | "--package" | "--features" | "--manifest-path" | "--profile" => {
                cargo.extend([
                    word.to_owned(),
                    words.next().ok_or("missing value")?.to_owned(),
                ]);
            }
            "--" => {
                harness.extend(words.map(str::to_owned));
                break;
            }
            flag if flag.starts_with('-') => {
                return Err(format!("unknown Cargo flag {flag}").into());
            }
            filter => harness.push(filter.to_owned()),
        }
    }
    if let Some(flag @ ("--skip" | "--test-threads")) = harness.last().map(String::as_str) {
        return Err(format!("missing value for {flag}").into());
    }
    // A workspace-wide timing recipe or plain package run cites no test by name.
    if target.is_empty()
        && !harness
            .iter()
            .any(|w| !w.starts_with('-') && w != "unstable-options")
    {
        return Ok(None);
    }
    if release {
        cargo.push("--release".to_owned());
    }
    let mut filters = Vec::new();
    let mut options = Vec::new();
    let mut args = harness.into_iter();
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--skip" | "--test-threads" => {
                let value = args
                    .next()
                    .ok_or_else(|| format!("missing value for {arg}"))?;
                options.extend([arg, value]);
            }
            "--exact" | "--ignored" | "--include-ignored" | "--nocapture" | "--show-output" => {
                options.push(arg);
            }
            _ if arg.starts_with("--test-threads=") => options.push(arg),
            _ if arg.starts_with('-') => return Err(format!("unknown libtest flag {arg}").into()),
            _ => filters.push(arg),
        }
    }
    Ok(Some((cargo, target, options, filters)))
}

fn output(cmd: &mut Command) -> Result<String> {
    let result = cmd.output()?;
    if !result.status.success() {
        return Err(format!("{cmd:?}: {}", String::from_utf8_lossy(&result.stderr)).into());
    }
    Ok(String::from_utf8(result.stdout)?)
}

fn cargo(root: &Path, config: &[String]) -> Command {
    let mut cmd = Command::new("cargo");
    cmd.current_dir(root)
        .args(["test", "--locked", "--offline"])
        .args(config);
    cmd
}

fn list(cmd: &mut Command, args: &[String]) -> Result<String> {
    // A value-taking option in a citation must never consume --list.
    output(cmd.args(["--list", "--format", "terse"]).args(args))
}

fn names(list: &str) -> impl Iterator<Item = &str> {
    list.lines().filter_map(|line| line.strip_suffix(": test"))
}

fn check_target(
    mut runner: impl FnMut() -> Command,
    pending: &mut Citations,
    errors: &mut Vec<String>,
) -> Result<()> {
    // Plain --list includes ignored names, even though a plain run skips them.
    let ignored = list(&mut runner(), &["--ignored".into()])?;
    let ignored: BTreeSet<_> = names(&ignored).collect();
    // Other packages can still satisfy a selector this harness missed.
    pending.retain(|args, sites| {
        let include = args
            .iter()
            .any(|a| matches!(a.as_str(), "--ignored" | "--include-ignored"));
        match list(&mut runner(), args) {
            Ok(lines) if names(&lines).any(|name| include || !ignored.contains(name)) => (),
            Ok(_) => return true,
            Err(e) => errors.extend(sites.iter().map(|s| format!("{s}: {e}"))),
        }
        false
    });
    Ok(())
}

fn report_empty(pending: Citations, errors: &mut Vec<String>) {
    for site in pending.into_values().flatten() {
        errors.push(format!("{site}: selects zero tests"));
    }
}

// Libtest takes the union of positional filters. Ask it about each one
// separately so that a surviving sibling cannot hide a missing match.
fn cite(citations: &mut Citations, mut options: Args, filters: Args, site: String) {
    if filters.len() <= 1 {
        options.extend(filters);
        citations.entry(options).or_default().push(site);
        return;
    }
    for filter in filters {
        let location = format!("{site} (filter {filter})");
        let mut selection = options.clone();
        selection.push(filter);
        citations.entry(selection).or_default().push(location);
    }
}

pub(super) fn run(root: &Path) -> Result<()> {
    let mut groups = BTreeMap::<Args, Targets>::new();
    let mut errors = Vec::new();
    let mut count = 0;
    for path in markdown(root)? {
        let text = fs::read_to_string(root.join(&path))?;
        commands(&text, |line, command| {
            let site = format!("{}:{line}: {command}", path.display());
            match split(command) {
                Ok(Some((config, target, options, filters))) => {
                    let citations = groups.entry(config).or_default().entry(target).or_default();
                    cite(citations, options, filters, site);
                    count += 1;
                }
                Ok(None) => (),
                Err(e) => errors.push(format!("{site}: {e}")),
            }
        });
    }
    for (config, targets) in groups {
        let mut binaries = Targets::new();
        for (target, mut citations) in targets {
            // Cargo drives doctests itself. For a command naming several
            // targets the list is their union, not a new target name.
            if matches!(target.as_slice(), [flag] if flag == "--lib") || target.len() == 2 {
                binaries.insert(target, citations);
            } else {
                check_target(
                    || {
                        let mut cmd = cargo(root, &config);
                        cmd.args(&target).arg("--");
                        cmd
                    },
                    &mut citations,
                    &mut errors,
                )?;
                report_empty(citations, &mut errors);
            }
        }
        if binaries.is_empty() {
            continue;
        }
        let mut build = cargo(root, &config);
        build
            .args(["--no-run", "--message-format=json-render-diagnostics"])
            .args(binaries.keys().flatten());
        let artifacts = output(&mut build)?;
        for line in artifacts.lines() {
            if let Some((kind, name, binary)) = metadata::test_binary(line)? {
                let target = match kind.as_str() {
                    "example" | "test" | "bin" => vec![format!("--{kind}"), name],
                    "lib" | "rlib" | "cdylib" => vec!["--lib".to_owned()],
                    _ => continue,
                };
                if let Some(pending) = binaries.get_mut(&target)
                    && !pending.is_empty()
                {
                    check_target(|| Command::new(&binary), pending, &mut errors)?;
                }
            }
        }
        for pending in binaries.into_values() {
            report_empty(pending, &mut errors);
        }
    }
    if !errors.is_empty() {
        return Err(errors.join("\n").into());
    }
    println!("{count} documented test commands select runnable tests for every filter.");
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn spans_and_recipes_stop_before_the_shell() {
        let text = "See `cargo test --lib\nwrapped -- --exact` or `cargo test --lib other`.\n\
                    ```sh\ncargo test --example x -- --ignored slow < $data | head\n\
                    cargo test --test a named && cargo test --test b other; echo done\n```";
        let mut found = Vec::new();
        commands(text, |n, c| found.push(format!("{n}: {c}")));
        assert_eq!(
            found,
            [
                "1: cargo test --lib wrapped -- --exact",
                "2: cargo test --lib other",
                "4: cargo test --example x -- --ignored slow",
                "5: cargo test --test a named",
                "5: cargo test --test b other",
            ]
        );
        for template in [
            "cargo test --example EXAMPLE FILTER",
            "cargo test --manifest-path $manifest --lib",
        ] {
            assert!(split(template).unwrap().is_none());
        }
        for option in ["--skip", "--test-threads"] {
            let command = format!("cargo test --workspace --lib -- --ignored {option}");
            assert!(split(&command).is_err(), "{command}");
        }
        let (config, target, options, filters) = split(
            "cargo test --release -p morph-viz --lib first -- --ignored --exact second --skip third --test-threads 2",
        ).unwrap().unwrap();
        assert_eq!(config, ["-p", "morph-viz", "--release"]);
        assert_eq!(target, ["--lib"]);
        assert_eq!(filters, ["first", "second"]);
        let mut citations = Citations::new();
        cite(&mut citations, options, filters, "page.md:17".into());
        for filter in ["first", "second"] {
            let selection = [
                "--ignored",
                "--exact",
                "--skip",
                "third",
                "--test-threads",
                "2",
                filter,
            ]
            .map(String::from);
            assert_eq!(
                citations[selection.as_slice()],
                [format!("page.md:17 (filter {filter})")]
            );
        }
    }

    #[test]
    fn a_retired_filter_is_reported_while_its_sibling_still_selects() {
        let command = "cargo test --lib keep -- gone";
        let (_, _, options, filters) = split(command).unwrap().unwrap();
        let mut pending = Citations::new();
        cite(
            &mut pending,
            options,
            filters,
            format!("page.md:17: {command}"),
        );
        // A harness that lists its one test only when the filter `keep` is given.
        let harness = || {
            let mut cmd = Command::new("sh");
            let script = r#"for a; do [ "$a" = keep ] && echo 'keep: test'; done; true"#;
            cmd.args(["-c", script, "harness"]);
            cmd
        };
        let union = list(&mut harness(), &["keep".into(), "gone".into()]).unwrap();
        assert_eq!(names(&union).collect::<Vec<_>>(), ["keep"]);
        let mut errors = Vec::new();
        check_target(harness, &mut pending, &mut errors).unwrap();
        report_empty(pending, &mut errors);
        assert_eq!(
            errors,
            [format!(
                "page.md:17: {command} (filter gone): selects zero tests"
            )]
        );
    }
}
