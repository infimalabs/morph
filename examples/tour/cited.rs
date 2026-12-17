//! Research reports quote complete rows from the commands on the page.
use std::collections::BTreeMap;

#[path = "excerpts.rs"]
mod excerpts;
pub(super) use excerpts::Excerpt;

const CITED: &[&str] = &[
    "docs/math/scale.md",
    "docs/research/recursive/follow.md",
    "docs/research/recursive/hunt.md",
    "docs/research/recursive/budget.md",
    "docs/research/recursive/throttle.md",
    "docs/research/recursive/sample.md",
    "docs/research/recursive/pool.md",
    "docs/research/recursive/coder.md",
    "docs/research/recursive/idle.md",
    "docs/research/recursive/soaked.md",
    "docs/research/recursive/reserves.md",
    "docs/research/recursive/two/limits.md",
    "docs/research/recursive/clock/packet.md",
    "docs/research/recursive/night.md",
    "docs/research/recursive/band.md",
    "docs/research/recursive/stateless.md",
    "docs/research/recursive/turns.md",
    "docs/research/recursive/flow.md",
    "docs/research/recursive/forget.md",
    "docs/research/recursive/ticket.md",
    "docs/research/recursive/cost-cut.md",
    "docs/research/recursive/integer-recoupling.md",
    "docs/research/recursive/summary-basis.md",
    "docs/research/recursive/coupling.md",
    "docs/research/recursive/fork-views.md",
    "docs/research/recursive/live.md",
    "docs/research/recursive/boundary-refinement.md",
    "docs/research/recursive/unattended.md",
];

pub(super) fn read() -> Result<Vec<(&'static str, String)>, String> {
    CITED
        .iter()
        .map(|&path| {
            std::fs::read_to_string(crate::checkout::root().join(path))
                .map(|text| (path, text))
                .map_err(|e| format!("{path}: {e}"))
        })
        .collect()
}

/// Group by the complete recipe: two pages quoting one run share its output.
/// Recipes cited as alternatives but not quoted are never launched.
pub(super) fn replays<'a>(
    pages: &'a [(&str, String)],
) -> Result<BTreeMap<String, Vec<Excerpt<'a>>>, String> {
    let mut replays = BTreeMap::<String, Vec<Excerpt>>::new();
    for (path, text) in pages {
        let commands = commands(text);
        let mut groups: Vec<Vec<Excerpt>> = (0..commands.len()).map(|_| Vec::new()).collect();
        for (run, excerpt) in excerpts::parse(path, text)? {
            groups
                .get_mut(run)
                .ok_or_else(|| format!("{path}: no cited command for run {}", run + 1))?
                .push(excerpt);
        }
        for (command, excerpts) in commands.into_iter().zip(groups) {
            if !excerpts.is_empty() {
                replays.entry(command).or_default().extend(excerpts);
            }
        }
    }
    Ok(replays)
}

/// Inline code spans outside fenced code.
fn quoted(text: &str) -> Vec<&str> {
    let mut found = Vec::new();
    let mut rest = text;
    while let Some(at) = rest.find('`') {
        let fence = if rest[at..].starts_with("```") {
            "```"
        } else {
            "`"
        };
        let inside = &rest[at + fence.len()..];
        let Some(end) = inside.find(fence) else {
            break;
        };
        if fence == "`" {
            found.push(&inside[..end]);
        }
        rest = &inside[end + fence.len()..];
    }
    found
}
/// Collect inline and fenced `cargo run` invocations in page order. A fenced
/// run uses the build prerequisites above it in the same shell example.
/// A `sh replay` fence is one recipe, including shell setup and cleanup.
pub(crate) fn commands(text: &str) -> Vec<String> {
    const RUN: &str = "cargo run ";
    let mut found: Vec<String> = Vec::new();
    let mut add = |command: String| {
        if !found.contains(&command) {
            found.push(command);
        }
    };
    let mut lines = text.lines();
    while let Some(line) = lines.next() {
        let Some(language) = line.trim_start().strip_prefix("```") else {
            for span in quoted(line)
                .into_iter()
                .filter(|span| span.starts_with(RUN))
            {
                add(span.into());
            }
            continue;
        };
        let body = lines
            .by_ref()
            .take_while(|line| !line.trim_start().starts_with("```"));
        match language.trim() {
            "sh" => {
                let mut setup = String::new();
                for line in body.map(str::trim) {
                    if line.starts_with("cargo build ") {
                        setup.push_str(line);
                        setup.push('\n');
                    } else if line.starts_with(RUN) {
                        add(format!("{setup}{line}"));
                    }
                }
            }
            "sh replay" => {
                let mut recipe = String::new();
                for line in body {
                    recipe.push_str(line);
                    recipe.push('\n');
                }
                if !recipe.trim().is_empty() {
                    recipe.pop();
                    add(recipe);
                }
            }
            _ => body.for_each(drop),
        }
    }
    found
}
