//! Compare the bibliography with live source pages, not a saved list of URLs.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;

#[path = "../examples/support/checkout.rs"]
mod checkout;

type Pages = BTreeSet<String>;

// Keep parentheses inside DOI suffixes. Ignore Markdown closers and fragments:
// a second section of a paper is not a second bibliographic record.
fn links(text: &str) -> impl Iterator<Item = &str> {
    text.match_indices("http").filter_map(|(start, _)| {
        let rest = &text[start..];
        if !rest.starts_with("https://") && !rest.starts_with("http://") {
            return None;
        }
        let mut depth = 0;
        let end = rest
            .find(|c: char| match c {
                '(' => {
                    depth += 1;
                    false
                }
                ')' if depth > 0 => {
                    depth -= 1;
                    false
                }
                _ => c.is_whitespace() || ")#]<>\"`".contains(c),
            })
            .unwrap_or(rest.len());
        Some(rest[..end].trim_end_matches(['.', ',', ';', ':']))
    })
}

fn excluded(url: &str) -> bool {
    let host = url.split('/').nth(2).unwrap().split(':').next().unwrap();
    matches!(
        host,
        "127.0.0.1"
            | "localhost"
            | "github.com"
            | "creativecommons.org"
            | "doc.rust-lang.org"
            | "docs.celeryq.dev"
            | "docs.rs"
            | "learn.microsoft.com"
            | "nodejs.org"
            | "numpy.org"
            | "www.sqlite.org"
            | "www.w3.org"
    ) || url == "https://www.tidesandcurrents.noaa.gov/disclaimers.html"
}

fn collect(dir: &Path, cited: &mut BTreeMap<String, Pages>, works: &mut Vec<String>) {
    for file in fs::read_dir(dir).unwrap() {
        let file = file.unwrap();
        let path = file.path();
        let kind = file.file_type().unwrap();
        if kind.is_dir() {
            if !matches!(
                file.file_name().to_str(),
                Some("node_modules" | "target" | ".git")
            ) {
                collect(&path, cited, works);
            }
        } else if kind.is_file() && path.extension().is_some_and(|s| s == "md") {
            let text = fs::read_to_string(&path).unwrap();
            let root = checkout::root();
            if dir.strip_prefix(root).unwrap() == Path::new("docs/references") {
                works.push(text);
                continue;
            }
            let page = path
                .strip_prefix(root)
                .unwrap()
                .to_str()
                .unwrap()
                .replace('\\', "/");
            let relative = page
                .strip_prefix("docs/")
                .map_or_else(|| format!("../../{page}"), |p| format!("../{p}"));
            for url in links(&text).filter(|url| !excluded(url)) {
                cited
                    .entry(url.into())
                    .or_default()
                    .insert(relative.clone());
            }
        }
    }
}

#[test]
fn every_source_has_one_entry_with_its_citing_pages() {
    let mut cited = BTreeMap::new();
    let mut works = Vec::new();
    for dir in ["docs", "viz"] {
        collect(&checkout::root().join(dir), &mut cited, &mut works);
    }
    let mut indexed = BTreeSet::new();
    let mut problems = Vec::new();
    for row in works.iter().flat_map(|volume| volume.lines()) {
        if !row.starts_with("| Input |") && !row.starts_with("| Check |") {
            continue;
        }
        let mut pages = Pages::new();
        for url in links(row) {
            assert!(indexed.insert(url), "duplicate source: {url}");
            // A DOI can accompany a cited author copy, and vice versa.
            if let Some(sources) = cited.remove(url) {
                pages.extend(sources);
            }
        }
        if pages.is_empty() {
            problems.push(format!("uncited work: {row}"));
            continue;
        }
        let backlinks = row
            .split("](")
            .skip(1)
            .filter_map(|s| s.split_once(')'))
            .map(|(url, _)| url.split_once('#').map_or(url, |(page, _)| page))
            .filter(|page| page.ends_with(".md") && !page.starts_with("http"))
            .map(str::to_owned)
            .collect::<Pages>();
        if backlinks != pages {
            // Identify the work even when it has several editions or copies.
            let work = links(row).next().unwrap();
            for page in pages.difference(&backlinks) {
                problems.push(format!("{work}: missing backlink to {page}"));
            }
            for page in backlinks.difference(&pages) {
                problems.push(format!("{work}: stale backlink to {page}"));
            }
        }
    }
    for (url, pages) in cited {
        problems.push(format!("{url}: unindexed citation from {pages:?}"));
    }
    if !problems.is_empty() {
        problems.sort_unstable();
        panic!("{}", problems.join("\n"));
    }
}
