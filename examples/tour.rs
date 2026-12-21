//! Rerun every command in the menu and identity pages and check each quoted figure.
//!
//! ```sh
//! cargo run --locked --offline --release --example tour
//! cargo run --locked --offline --release --example tour -- cost_cut
//! cargo run --locked --offline --release --example tour -- --list
//! ```
use std::collections::{BTreeMap, BTreeSet};
use std::error::Error;
use std::process::Command;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Instant;

#[path = "tour/artifacts.rs"]
mod artifacts;
#[path = "revision/balance.rs"]
mod balance;
#[path = "support/checkout.rs"]
mod checkout;
#[path = "tour/checks.rs"]
mod checks;
#[path = "tour/cited.rs"]
mod cited;
#[path = "tour/notices.rs"]
mod notices;
#[path = "tour/order.rs"]
mod order;
#[path = "tour/pages.rs"]
mod pages;
#[cfg(test)]
#[path = "tour/tests.rs"]
mod tests;
#[path = "tour/traces.rs"]
mod traces;
#[path = "revision/trial.rs"]
mod trial;

use artifacts::Artifacts;
use checks::{CHECKS, Check};
use pages::PAGES;

/// The runnable menu and the pages that continue it, read as one text.
const MENUS: [&str; 4] = [
    "docs/examples/README.md",
    "docs/examples/experiments.md",
    "docs/examples/returns.md",
    "docs/examples/thread-pool.md",
];

/// Each level-two entry states one status and replays its figures.
const SHEETS: &str = "docs/math/identities";
const STATUSES: [&str; 4] = ["proved", "measured", "inferred", "cited"];

/// One shell recipe or table command with the prose quoting its results.
#[derive(Debug, PartialEq)]
struct Item {
    key: String,
    setup: &'static str,
    context: String,
}

impl Item {
    fn recipe(key: String) -> Self {
        Self {
            key,
            setup: "",
            context: String::new(),
        }
    }

    fn label(&self) -> impl std::fmt::Display {
        std::fmt::from_fn(move |out| {
            let mut lines = self.key.lines();
            out.write_str(lines.next().unwrap_or(""))?;
            for line in lines {
                write!(out, " ↵ {}", line.trim_start())?;
            }
            Ok(())
        })
    }
}

const DEMO: &str = "demo() { name=$1; shift; cargo run -q --offline --locked --release --example \"$name\" -- \"$@\"; }";
const TOUR: &str = "cargo run --locked --offline --release --example tour";

/// A whole shell recipe is one key, even if its first command is just a build.
/// Only the exact self-invocation and the shared helper are not experiments.
fn menu(text: &str) -> Vec<Item> {
    let lines: Vec<&str> = text.lines().collect();
    let (mut items, mut setup) = (Vec::new(), "");
    let mut at = 0;
    while at < lines.len() {
        let line = lines[at];
        at += 1;
        if line.trim_end() == "```sh" {
            let close = (at..lines.len()).find(|&i| lines[i].starts_with("```"));
            let close = close.unwrap_or(lines.len());
            let body = &lines[at..close];
            at = (close + 1).min(lines.len());
            let recipe = body.join("\n");
            if recipe == DEMO {
                setup = DEMO;
            } else if !recipe.trim().is_empty() && recipe != TOUR {
                let after = lines[at..].iter();
                let prose = after.take_while(|l| !l.starts_with("```") && !l.starts_with('#'));
                items.push(Item {
                    key: recipe,
                    setup: "",
                    context: prose.copied().collect::<Vec<_>>().join("\n"),
                });
            }
        } else if line.starts_with('|') {
            for span in line.split('`').skip(1).step_by(2) {
                if span.starts_with("demo ") {
                    items.push(Item {
                        key: span.to_string(),
                        setup,
                        context: line.to_string(),
                    });
                }
            }
        }
    }
    items
}

/// The sheet's fenced replays, each quoted by its entry's text up to the fence,
/// and every entry that has no replay or does not state exactly one status.
fn sheet(text: &str) -> (Vec<Item>, Vec<String>) {
    let (mut items, mut problems) = (Vec::new(), Vec::new());
    let mut entries: Vec<Vec<&str>> = Vec::new();
    let mut fenced = false;
    for line in text.lines() {
        if !fenced && line.starts_with("## ") {
            entries.push(Vec::new());
        }
        fenced ^= line.starts_with("```");
        if let Some(entry) = entries.last_mut() {
            entry.push(line);
        }
    }
    for entry in entries {
        let heading = entry[0];
        let (mut replays, mut statuses, mut open, mut fenced) = (0, Vec::new(), None, false);
        for (at, &line) in entry.iter().enumerate() {
            if line.starts_with("```") {
                if let Some(start) = open.take() {
                    items.push(Item {
                        key: entry[start + 1..at].join("\n"),
                        setup: "",
                        context: entry[..start].join("\n"),
                    });
                    replays += 1;
                } else if !fenced && line.trim_end() == "```sh" {
                    open = Some(at);
                }
                fenced = !fenced;
            } else if !fenced {
                statuses.extend(line.strip_prefix("Status: "));
            }
        }
        if replays == 0 {
            problems.push(format!("{heading}: no sh-fenced replay"));
        }
        match statuses.as_slice() {
            [status] => {
                let label = status.split([' ', '.', ',', ';', ':']).next().unwrap();
                if !STATUSES.contains(&label) {
                    problems.push(format!("{heading}: unknown status {status:?}"));
                }
            }
            _ => problems.push(format!("{heading}: {} status lines", statuses.len())),
        }
    }
    (items, problems)
}

/// One cargo build per command, profile, package and feature set, covering every
/// target the recipes name. Recipes then find their binaries instead of
/// building them one at a time behind cargo's lock.
fn prebuilds<'a>(keys: impl Iterator<Item = &'a str>) -> Vec<Vec<&'a str>> {
    let mut groups: BTreeMap<Vec<&str>, BTreeSet<Vec<&str>>> = BTreeMap::new();
    for line in keys.flat_map(str::lines) {
        let mut words = line.split_whitespace();
        let mut flags = match (words.next(), words.next()) {
            (Some("cargo"), Some("run")) => vec!["build", "-q", "--keep-going"],
            (Some("cargo"), Some("test")) => vec!["test", "-q", "--no-run"],
            _ => continue,
        };
        let mut targets = Vec::new();
        while let Some(word) = words.next() {
            match word {
                "--" | "&&" | "|" | ";" | "<" | ">" => break,
                "--example" | "--test" | "--bin" => {
                    targets.push(vec![word]);
                    targets.last_mut().unwrap().extend(words.next());
                }
                "--lib" => targets.push(vec![word]),
                "--features" | "-p" | "--package" => {
                    flags.push(word);
                    flags.extend(words.next());
                }
                "-q" => {}
                flag if flag.starts_with('-') => flags.push(flag),
                _ => {} // a test filter
            }
        }
        if !targets.is_empty() {
            groups.entry(flags).or_default().extend(targets);
        }
    }
    groups
        .into_iter()
        .map(|(mut flags, targets)| {
            flags.extend(targets.into_iter().flatten());
            flags
        })
        .collect()
}

/// Menu commands without a check, checks without a menu command, and repeats.
fn coverage(items: &[Item], checks: &[Check]) -> Vec<String> {
    let mut problems = Vec::new();
    for (i, item) in items.iter().enumerate() {
        if items[..i].iter().any(|other| other.key == item.key) {
            problems.push(format!("menu command listed twice: {}", item.key));
        }
        if !checks.iter().any(|check| check.command == item.key) {
            problems.push(format!("menu command without a check: {}", item.key));
        }
    }
    for (i, check) in checks.iter().enumerate() {
        if checks[..i]
            .iter()
            .any(|other| other.command == check.command)
        {
            problems.push(format!("check listed twice: {}", check.command));
        }
        if !items.iter().any(|item| item.key == check.command) {
            problems.push(format!("check without a menu command: {}", check.command));
        }
    }
    problems
}

// A literal fragment ending in a number must not match only the beginning
// of a longer integer, decimal or scientific-notation result.
fn numeric_tail(s: &[u8]) -> bool {
    match s {
        [b'.' | b',' | b'e' | b'E', d, ..] => {
            d.is_ascii_digit()
                || (matches!(s[0], b'e' | b'E')
                    && matches!(d, b'+' | b'-')
                    && s.get(2).is_some_and(u8::is_ascii_digit))
        }
        [d, ..] => d.is_ascii_digit(),
        [] => false,
    }
}

/// The first expected text the output lacks. A text listed k times must be printed k times.
fn missing<'a>(output: &str, printed: &[&'a str]) -> Option<&'a str> {
    printed.iter().copied().find(|text| {
        let wanted = printed.iter().filter(|other| other == &text).count();
        let starts_number = text.as_bytes().first().is_some_and(u8::is_ascii_digit);
        let ends_number = text.as_bytes().last().is_some_and(u8::is_ascii_digit);
        let seen = output.match_indices(*text).filter(|(i, _)| {
            let before = &output.as_bytes()[..*i];
            let after = &output.as_bytes()[i + text.len()..];
            (!ends_number || !numeric_tail(after))
                && (!starts_number
                    || !before
                        .last()
                        .is_some_and(|c| c.is_ascii_digit() || matches!(c, b'.' | b'+' | b'-')))
        });
        seen.take(wanted).count() < wanted
    })
}

fn ascii_minus(text: &str) -> std::borrow::Cow<'_, str> {
    if text.contains('−') {
        text.replace('−', "-").into()
    } else {
        text.into()
    }
}

/// Each decimal a page states outside a link's address, with its sign, once.
fn decimals(text: &str) -> Vec<&str> {
    let bytes = text.as_bytes();
    let digits = |from: usize| {
        bytes[from..]
            .iter()
            .take_while(|b| b.is_ascii_digit())
            .count()
    };
    let (mut stated, mut at) = (Vec::new(), 0);
    while at < bytes.len() {
        if bytes[at..].starts_with(b"](") {
            at += text[at..].find(')').unwrap_or(bytes.len() - at);
        }
        let start = at;
        at += digits(at);
        let leading_point = start == 0 || !bytes[start - 1].is_ascii_alphanumeric();
        let fraction = bytes.get(at) == Some(&b'.')
            && (at != start || leading_point)
            && bytes.get(at + 1).is_some_and(u8::is_ascii_digit);
        if fraction {
            at += 1 + digits(at + 1);
        }
        if at == start {
            at += 1;
            continue;
        }
        let mut exponent = false;
        if matches!(bytes.get(at), Some(b'e' | b'E')) {
            let exp = at + 1 + usize::from(matches!(bytes.get(at + 1), Some(b'+' | b'-')));
            let n = digits(exp);
            if n != 0 {
                at = exp + n;
                exponent = true;
            }
        }
        if !fraction && !exponent {
            continue;
        }
        let signed = start > 0 && matches!(bytes[start - 1], b'+' | b'-');
        let decimal = &text[start - usize::from(signed)..at];
        if !stated.contains(&decimal) {
            stated.push(decimal);
        }
    }
    stated
}

/// Match measured rows under their printed column headings, and quotations
/// against whole output lines. Do not silently skip numbers in results prose.
fn report_checks<'a>(page: &'a str, heading: &str, output: &str) -> (usize, Vec<&'a str>) {
    let mut lines = page.lines();
    if !lines.any(|line| line == heading) {
        return (0, vec!["missing results section"]);
    }
    let mut table: Option<std::str::Lines<'_>> = None;
    let mut checked = 0;
    let mut absent = Vec::new();
    for line in lines.take_while(|line| !line.starts_with("## ")) {
        let matches = if let Some(row) = line.strip_prefix('|').and_then(|s| s.strip_suffix('|')) {
            let row = row.trim();
            if row.bytes().all(|b| b"-:| ".contains(&b)) {
                continue;
            }
            if let Some(rows) = &table {
                rows.clone()
                    .map(str::trim)
                    .take_while(|s| s.contains(" | "))
                    .any(|s| s == row)
            } else {
                let mut rows = output.lines();
                let found = rows.any(|s| s.trim() == row);
                table = Some(rows);
                found
            }
        } else {
            table = None;
            if let Some(quote) = line.strip_prefix("> ") {
                output.lines().any(|s| s.trim() == quote)
            } else if line.bytes().any(|b| b.is_ascii_digit()) {
                false
            } else {
                continue;
            }
        };
        checked += 1;
        if !matches {
            absent.push(line);
        }
    }
    if checked == 0 {
        absent.push("empty results section");
    }
    (checked, absent)
}

/// Capture the complete recipe; an execution error is never a passing figure.
fn capture(artifacts: &Artifacts, item: &Item, with: &[(&str, &str)]) -> Result<Vec<u8>, String> {
    let mut script = std::borrow::Cow::Borrowed(item.key.as_str());
    if !item.setup.is_empty() {
        script = format!("{}\n{script}", item.setup).into();
    }
    for (word, value) in with {
        script = script.replace(word, value).into();
    }
    let label = item.label();
    let failed = |error: std::io::Error| format!("FAILED    {label}: {error}");
    let run = artifacts
        .configure(&mut Command::new("/bin/sh"))
        .current_dir(checkout::root())
        .args(["-e", "-c", &script])
        .output()
        .map_err(failed)?;
    if !run.status.success() {
        let reason = String::from_utf8_lossy(&run.stderr);
        let last = reason.lines().last().unwrap_or("no message");
        return Err(format!("FAILED    {label}: {}; {last}", run.status));
    }
    Ok(run.stdout)
}

fn verdicts(
    artifacts: &Artifacts,
    item: &Item,
    menu: Option<&Check>,
    excerpts: &[cited::Excerpt<'_>],
) -> Result<(usize, usize, String), String> {
    let run = capture(artifacts, item, menu.map_or(&[][..], |check| check.with));
    let bytes = run.map_err(|reason| match excerpts.first() {
        Some(source) if item.key.contains('\n') => format!("{reason} ({})", source.path),
        _ => reason,
    })?;
    let output = String::from_utf8_lossy(&bytes);
    let (mut mismatched, mut details) = menu
        .map(|check| compare(item, check, &output))
        .unwrap_or_default();
    let mut entries = menu.map_or(0, |check| check.figures.len());
    let mut errors = Vec::new();
    let mut last_page = None;
    for excerpt in excerpts {
        entries += excerpt.len();
        if last_page != Some(excerpt.path) {
            if !details.is_empty() {
                details.push_str("; ");
            }
            details.push_str(excerpt.path);
            last_page = Some(excerpt.path);
        }
        excerpt.compare(&output, &mut errors);
    }
    mismatched += errors.len();
    for error in errors {
        details.push_str("; ");
        details.push_str(&error);
    }
    Ok((entries, mismatched, details))
}

fn compare(item: &Item, check: &Check, output: &str) -> (usize, String) {
    use std::fmt::Write;
    let mut differences = 0;
    let mut details = String::new();
    for &(phrase, printed) in check.figures {
        if !details.is_empty() {
            details.push_str("; ");
        }
        if missing(&item.context, &[phrase]).is_some() {
            differences += 1;
            write!(details, "menu no longer says {phrase:?}").unwrap();
        } else if let Some(text) = missing(output, printed) {
            differences += 1;
            write!(details, "{phrase:?} needs {text:?}").unwrap();
        } else {
            details.push_str(phrase);
        }
    }
    (differences, details)
}

/// A selected run: a menu recipe with the excerpts quoting it, or a page's own table.
enum Run<'a> {
    Menu(Item, Option<&'static Check>, Vec<cited::Excerpt<'a>>),
    Page(&'static pages::Page, String, Item),
}

/// One run's report line and counts.
struct Verdict {
    line: String,
    figures: usize,
    mismatched: usize,
    failed: bool,
}

impl Run<'_> {
    fn key(&self) -> &str {
        match self {
            Self::Menu(item, ..) | Self::Page(_, _, item) => &item.key,
        }
    }

    fn verdict(&self, artifacts: &Artifacts) -> Verdict {
        let (item, outcome) = match self {
            Run::Menu(item, check, excerpts) => (item, verdicts(artifacts, item, *check, excerpts)),
            Run::Page(page, text, item) => (
                item,
                capture(artifacts, item, &[]).map(|bytes| {
                    let text = ascii_minus(text);
                    let output = String::from_utf8_lossy(&bytes);
                    let (count, absent) = page.compare(&text, &ascii_minus(&output));
                    let details = if absent.is_empty() {
                        format!("checked {count} entries in {}", page.path)
                    } else {
                        format!("{} states {}", page.path, absent.join(", "))
                    };
                    (count, absent.len(), details)
                }),
            ),
        };
        match outcome {
            Ok((figures, mismatched, details)) => {
                let verdict = if mismatched == 0 { "ok" } else { "MISMATCH" };
                Verdict {
                    line: format!("{verdict:8}  {}: {details}", item.label()),
                    figures,
                    mismatched,
                    failed: false,
                }
            }
            Err(line) => Verdict {
                line,
                figures: 0,
                mismatched: 0,
                failed: true,
            },
        }
    }
}

/// Run the jobs on one worker per available core and hand each result back in
/// job order as soon as every earlier job has finished.
fn in_order<J: Sync, R: Send>(
    jobs: &[J],
    work: impl Fn(&J) -> R + Sync,
    mut each: impl FnMut(&J, R) -> std::io::Result<()>,
) -> std::io::Result<()> {
    let workers = std::thread::available_parallelism().map_or(1, usize::from);
    let next = AtomicUsize::new(0);
    let (send, results) = std::sync::mpsc::channel();
    std::thread::scope(|scope| {
        for _ in 0..workers.min(jobs.len()) {
            let (send, next, work) = (send.clone(), &next, &work);
            scope.spawn(move || {
                loop {
                    let index = next.fetch_add(1, Ordering::Relaxed);
                    let Some(job) = jobs.get(index) else { return };
                    // A closed channel means the reader stopped on an error.
                    if send.send((index, work(job))).is_err() {
                        return;
                    }
                }
            });
        }
        drop(send);
        let mut waiting = BTreeMap::new();
        let mut due = 0;
        for (index, result) in results {
            waiting.insert(index, result);
            while let Some(result) = waiting.remove(&due) {
                each(&jobs[due], result)?;
                due += 1;
            }
        }
        Ok(())
    })
}

fn markdown_chapters(path: &str) -> Result<Vec<std::path::PathBuf>, String> {
    let error = |e| format!("{path}: {e}");
    let mut chapters = Vec::new();
    for entry in std::fs::read_dir(checkout::root().join(path)).map_err(error)? {
        let file = std::path::Path::new(path).join(entry.map_err(error)?.file_name());
        if file.extension().is_some_and(|ext| ext == "md") {
            chapters.push(file);
        }
    }
    chapters.sort_unstable();
    Ok(chapters)
}

/// Treat a collection of research chapters as one replay, in filename order.
fn read_markdown(path: &str) -> Result<String, String> {
    use std::io::Read;

    let input = checkout::root().join(path);
    if !input.is_dir() {
        return std::fs::read_to_string(input).map_err(|e| format!("{path}: {e}"));
    }
    let mut text = String::new();
    for file in markdown_chapters(path)? {
        std::fs::File::open(checkout::root().join(&file))
            .and_then(|mut f| f.read_to_string(&mut text))
            .map_err(|e| format!("{}: {e}", file.display()))?;
        text.push('\n');
    }
    Ok(text)
}

fn read_menu() -> Result<Vec<Item>, String> {
    let mut text = String::new();
    for path in MENUS {
        text += &read_markdown(path)?;
        text.push('\n');
    }
    let mut items = menu(&text);
    for file in markdown_chapters(SHEETS)? {
        if file.ends_with("README.md") {
            continue;
        }
        // Parse separately: a fence or status cannot carry into the next subject.
        let text = std::fs::read_to_string(checkout::root().join(&file))
            .map_err(|e| format!("{}: {e}", file.display()))?;
        let (replays, problems) = sheet(&text);
        if !problems.is_empty() {
            return Err(format!("{}: {}", file.display(), problems.join("\n")));
        }
        if replays.is_empty() {
            return Err(format!("{}: no identity entries", file.display()));
        }
        items.extend(replays);
    }
    Ok(items)
}

fn plan<'a>(items: Vec<Item>, pages: &'a [(&str, String)]) -> Result<Vec<Run<'a>>, String> {
    let mut replays = cited::replays(pages)?;
    let mut runs = Vec::with_capacity(items.len() + replays.len() + PAGES.len());
    for item in items {
        let check = CHECKS
            .iter()
            .find(|check| check.command == item.key)
            .ok_or("coverage was checked")?;
        let excerpts = if item.setup.is_empty() && check.with.is_empty() {
            replays.remove(&item.key).unwrap_or_default()
        } else {
            Vec::new()
        };
        runs.push(Run::Menu(item, Some(check), excerpts));
    }
    runs.extend(
        replays
            .into_iter()
            .map(|(command, excerpts)| Run::Menu(Item::recipe(command), None, excerpts)),
    );
    for page in PAGES {
        let text = read_markdown(page.path)?;
        let item = page.item(&text)?;
        runs.push(Run::Page(page, text, item));
    }
    Ok(runs)
}

fn select(runs: &mut Vec<Run<'_>>, text: &str) {
    runs.retain(|run| run.key().contains(text));
}

fn main() -> Result<(), Box<dyn Error>> {
    let mut args = std::env::args().skip(1);
    let first = args.next();
    let mut relay = (first.as_deref() == Some("--notices")).then(notices::Notices::default);
    let only = if relay.is_some() { args.next() } else { first };
    if args.next().is_some() {
        return Err("usage: tour [--list | --order | --price-grid | [--notices] [TEXT]]".into());
    }
    let items = read_menu()?;
    if only.as_deref() == Some("--allowance-fixtures") {
        return order::fixture_verdicts(&items);
    }
    let problems = coverage(&items, CHECKS);
    if !problems.is_empty() {
        return Err(problems.join("\n").into());
    }
    if only.as_deref() == Some("--order") {
        return order::report(&items);
    }
    if only.as_deref() == Some("--price-grid") {
        return notices::price_grid(&items);
    }
    let started = Instant::now();
    let pages = cited::read()?;
    let mut runs = plan(items, &pages)?;
    let total = runs.len();
    if let Some(text) = only.as_deref() {
        if text == "--list" {
            for run in runs {
                println!("{}", run.key());
            }
            return Ok(());
        }
        select(&mut runs, text);
    }
    if only.is_none() {
        // One cargo invocation per configuration builds the recipes' targets in
        // parallel; recipes would otherwise build them one at a time behind
        // cargo's lock. A recipe that cannot build still reports its own
        // failure when it runs.
        Command::new("cargo")
            .current_dir(checkout::root())
            .args([
                "build",
                "-q",
                "--offline",
                "--locked",
                "--release",
                "--examples",
            ])
            .arg("--keep-going")
            .status()?;
        for build in prebuilds(runs.iter().map(Run::key)) {
            Command::new("cargo")
                .current_dir(checkout::root())
                .args(build)
                .status()?;
        }
    }
    let (mut figures, mut mismatched, mut failed) = (0, 0, 0);
    let mut checked_rows = false;
    let artifacts = Artifacts::new()?;
    in_order(
        &runs,
        |run| run.verdict(&artifacts),
        |run, verdict| {
            figures += verdict.figures;
            mismatched += verdict.mismatched;
            failed += usize::from(verdict.failed);
            checked_rows |=
                !verdict.failed && matches!(run, Run::Page(page, ..) if page.section.is_some());
            notices::deliver(
                &mut relay,
                format_args!("{}", verdict.line),
                verdict.figures,
                verdict.failed || verdict.mismatched != 0,
            )
        },
    )?;
    let commands = runs.len();
    if let Some(mut relay) = relay {
        relay.flush()?;
    }
    let entries = if checked_rows { "entries" } else { "figures" };
    println!(
        "{commands} of {total} recipes launched, {failed} did not finish; \
         {figures} {entries} compared, {mismatched} mismatched; {:.1} s",
        started.elapsed().as_secs_f64()
    );
    println!(
        "Not checked: unlisted variations, input parameters not echoed by the program, \
         claims without printed results, the proof or scope behind a status label, \
         machine timings or the interpretation of a match."
    );
    match (commands, failed + mismatched) {
        (0, _) => Err("no menu command contains that text".into()),
        (_, 0) => Ok(()),
        _ => Err("the menu was not reproduced".into()),
    }
}
