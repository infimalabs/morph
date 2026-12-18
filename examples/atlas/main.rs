//! Run the coordinate checks behind the Atlas cards.
//!
//! ```text
//! cargo run --locked --offline --features experimental --example atlas
//! cargo run --locked --offline --features experimental --example atlas -- CORE.PARTITION
//! cargo run --locked --offline --features experimental --example atlas -- --card SENSE.ALIAS
//! ```

#[path = "../support/checkout.rs"]
mod checkout;
mod dial;
mod frame;
mod ga;
mod gallery;
mod harm;
mod host;
mod kernel;
mod local;
mod report_bank;
mod sense;

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use morph::{
    LogScale,
    cubic::{CubicStep, Orientation},
    split::Weights,
};

/// One card's executable half: its arrow line and its coordinate check.
pub struct Card {
    pub id: &'static str,
    /// Kind of arrow, effect on information and any marks, exactly as the
    /// card page prints them.
    pub arrow: &'static str,
    pub witness: fn() -> String,
}

/// Whole-unit ends of a weight list.
pub fn ends(weights: &[f64], total: u64) -> Vec<u64> {
    Weights::of(weights).unwrap().ends(total).collect()
}

/// The forward factor at a dial charge.
pub fn station_factor(charge: f64) -> f64 {
    station_scale(charge).factor().unwrap()
}

pub fn station_scale(charge: f64) -> LogScale {
    CubicStep::new(charge, Orientation::Forward)
        .unwrap()
        .scale()
}

/// The geometric mean of two positive numbers: the midpoint of their logs.
pub fn geometric_mean(a: f64, b: f64) -> f64 {
    let log = |x| LogScale::from_factor(x).unwrap();
    log(a)
        .compose(log(b))
        .and_then(|sum| sum.fraction(0.5))
        .and_then(LogScale::factor)
        .unwrap()
}

/// Product of two integer polynomials, lowest power first.
pub fn poly_mul(a: &[i64], b: &[i64]) -> Vec<i64> {
    let mut out = vec![0; a.len() + b.len() - 1];
    for (i, x) in a.iter().enumerate() {
        for (j, y) in b.iter().enumerate() {
            out[i + j] += x * y;
        }
    }
    out
}

const TOOLBOX: &str = include_str!("../../docs/atlas/toolbox.md");
const PAGES: [(&str, &str); 7] = [
    (
        "docs/atlas/core.md",
        include_str!("../../docs/atlas/core.md"),
    ),
    (
        "docs/atlas/local.md",
        include_str!("../../docs/atlas/local.md"),
    ),
    (
        "docs/atlas/host.md",
        include_str!("../../docs/atlas/host.md"),
    ),
    (
        "docs/atlas/sense.md",
        include_str!("../../docs/atlas/sense.md"),
    ),
    (
        "docs/atlas/frame.md",
        include_str!("../../docs/atlas/frame.md"),
    ),
    (
        "docs/atlas/dial.md",
        include_str!("../../docs/atlas/dial.md"),
    ),
    (
        "docs/atlas/harm.md",
        include_str!("../../docs/atlas/harm.md"),
    ),
];
const FAMILIES: [&[Card]; 7] = [
    kernel::CARDS,
    local::CARDS,
    host::CARDS,
    sense::CARDS,
    frame::CARDS,
    dial::CARDS,
    harm::CARDS,
];

const FIELDS: [&str; 8] = [
    "Arrow",
    "Information",
    "Status",
    "Plain",
    "GA",
    "Compose",
    "Witness",
    "Evidence",
];
const ARROWS: [&str; 6] = ["ratio", "turn", "shift", "step", "reading", "projection"];
const EFFECTS: [&str; 4] = ["keeps", "forgets", "buys", "carries"];
const MARKS: [&str; 2] = ["multi-scale", "aligns"];
const CLAIMS: [&str; 5] = ["proved", "float bound", "finite outcome", "open", "refuted"];

struct Page<'a> {
    path: &'a str,
    title: &'a str,
    fields: BTreeMap<&'a str, String>,
}

fn pages(only: Option<&str>) -> Result<BTreeMap<&'static str, Page<'static>>, String> {
    let mut out = BTreeMap::new();
    for (path, text) in PAGES {
        let mut current: Option<(&str, Page)> = None;
        let mut field: Option<&str> = None;
        for line in text.lines() {
            if let Some(heading) = line.strip_prefix("## ") {
                if let Some((id, page)) = current.take()
                    && out.insert(id, page).is_some()
                {
                    return Err(format!("{id}: two cards share the ID"));
                }
                field = None;
                if let Some((id, title)) = heading.split_once(" — ")
                    && only.is_none_or(|name| name == id)
                {
                    current = Some((
                        id,
                        Page {
                            path,
                            title,
                            fields: BTreeMap::new(),
                        },
                    ));
                }
            } else if let Some((_, page)) = current.as_mut() {
                let start = line
                    .strip_prefix("- **")
                    .and_then(|rest| rest.split_once("**: "));
                if let Some((name, body)) = start {
                    field = Some(name);
                    page.fields.insert(name, body.to_owned());
                } else if let Some(name) = field.filter(|_| line.starts_with("  ")) {
                    let body = page.fields.get_mut(name).unwrap();
                    body.push(' ');
                    body.push_str(line.trim());
                } else {
                    field = None;
                }
            }
        }
        if let Some((id, page)) = current
            && out.insert(id, page).is_some()
        {
            return Err(format!("{id}: two cards share the ID"));
        }
    }
    Ok(out)
}

fn target(token: &str) -> (&str, Option<&str>) {
    token
        .split_once('#')
        .map_or((token, None), |(path, fragment)| (path, Some(fragment)))
}

/// Backticked paths are repository-relative.
fn paths(text: &str) -> impl Iterator<Item = (&str, Option<&str>)> {
    text.split('`')
        .skip(1)
        .step_by(2)
        .filter(|token| {
            ["docs/", "src/", "examples/", "research/", "tests/"]
                .iter()
                .any(|root| token.starts_with(root))
        })
        .map(target)
}

/// Resolve source links from API prose offline. A Morph URL starts at the
/// checkout root; an ordinary Markdown link starts at the card's directory.
fn links(text: &str) -> impl Iterator<Item = ((&str, Option<&str>), bool)> {
    const SOURCE: &str = "https://github.com/infimalabs/morph/blob/HEAD/";
    text.split('`').step_by(2).flat_map(|prose| {
        prose.split("](").skip(1).filter_map(|rest| {
            let (destination, _) = rest.split_once(')')?;
            let url = destination.split_whitespace().next()?;
            if let Some(path) = url.strip_prefix(SOURCE) {
                return Some((target(path), true));
            }
            let (path, fragment) = target(url);
            if path.is_empty() || path.starts_with('/') || path.contains(':') {
                return None;
            }
            Some(((path, fragment), false))
        })
    })
}

/// The fragments a rendered Markdown page gives its headings. Link targets
/// are dropped; the rest is lowercased, keeps only letters, digits, `-`, `_`
/// and spaces, and turns spaces into hyphens. A repeat gains `-1`, `-2`, ….
fn anchors(markdown: &str) -> BTreeSet<String> {
    let mut seen = BTreeMap::<String, usize>::new();
    let mut fenced = false;
    let mut out = BTreeSet::new();
    for line in markdown.lines() {
        if line.trim_start().starts_with("```") {
            fenced = !fenced;
        }
        let title = line.trim_start_matches('#');
        let Some(title) = title
            .strip_prefix(' ')
            .filter(|_| !fenced && (1..=6).contains(&(line.len() - title.len())))
        else {
            continue;
        };
        let mut text = String::new();
        let mut rest = title;
        while let Some((before, after)) = rest.split_once("](") {
            text.push_str(before);
            rest = after.split_once(')').map_or("", |(_, tail)| tail);
        }
        text.push_str(rest);
        let slug: String = text
            .trim()
            .to_lowercase()
            .chars()
            .filter(|c| c.is_alphanumeric() || matches!(c, '-' | '_' | ' '))
            .map(|c| if c == ' ' { '-' } else { c })
            .collect();
        let repeats = seen.entry(slug.clone()).or_default();
        out.insert(match *repeats {
            0 => slug,
            n => format!("{slug}-{n}"),
        });
        *repeats += 1;
    }
    out
}

fn witnesses() -> Result<BTreeMap<&'static str, &'static Card>, String> {
    let mut cards = BTreeMap::new();
    for card in FAMILIES.iter().flat_map(|family| family.iter()) {
        if cards.insert(card.id, card).is_some() {
            return Err(format!("{}: two witnesses share the ID", card.id));
        }
    }
    Ok(cards)
}

fn validate_card(card: &Card, page: &Page) -> Result<(), String> {
    let id = card.id;
    if let Some(name) = FIELDS.iter().find(|name| !page.fields.contains_key(*name)) {
        return Err(format!("{id}: card lacks its {name} part"));
    }
    let arrow = page.fields["Arrow"].trim_end_matches('.');
    if arrow != card.arrow {
        return Err(format!("{id}: page and witness disagree on the arrow"));
    }
    let mut parts = arrow.split("; ");
    let typed = parts
        .next()
        .is_some_and(|kinds| kinds.split(" + ").all(|kind| ARROWS.contains(&kind)))
        && parts
            .next()
            .is_some_and(|effect| effect.split(" + ").all(|effect| EFFECTS.contains(&effect)))
        && parts.all(|mark| MARKS.contains(&mark));
    if !typed {
        return Err(format!("{id}: untyped arrow line {arrow}"));
    }
    if !CLAIMS
        .iter()
        .any(|claim| page.fields["Status"].contains(claim))
    {
        return Err(format!("{id}: status names no kind of claim"));
    }
    let root = checkout::root();
    let mut has_evidence = false;
    for name in ["Witness", "Evidence"] {
        let field = &page.fields[name];
        let quoted = paths(field).map(|target| (target, true, false));
        let linked = links(field).map(|(target, from_root)| (target, from_root, true));
        for ((path, fragment), from_root, file) in quoted.chain(linked) {
            has_evidence |= name == "Evidence";
            let full = if from_root {
                root.join(path)
            } else {
                root.join(page.path).with_file_name(path)
            };
            let valid = if file { full.is_file() } else { full.exists() };
            if !valid {
                return Err(format!("{id}: {path} does not exist"));
            }
            if let Some(fragment) = fragment.filter(|_| path.ends_with(".md")) {
                let text = std::fs::read_to_string(&full)
                    .map_err(|error| format!("{id}: {path}: {error}"))?;
                if !anchors(&text).contains(fragment) {
                    return Err(format!("{id}: {path} has no heading #{fragment}"));
                }
            }
        }
    }
    if !has_evidence {
        return Err(format!("{id}: no evidence file named"));
    }
    Ok(())
}

fn check_proof_dir(root: &Path, dir: &str, cited: &mut BTreeSet<&str>) -> Result<(), String> {
    let error = |e| format!("docs/proofs/{dir}: {e}");
    for entry in std::fs::read_dir(root.join(dir)).map_err(error)? {
        let entry = entry.map_err(error)?;
        let kind = entry.file_type().map_err(error)?;
        let name = entry.file_name();
        let name = name
            .to_str()
            .ok_or_else(|| format!("docs/proofs/{dir}: non-UTF-8 proof path"))?;
        if kind.is_dir() {
            check_proof_dir(root, &format!("{dir}{name}/"), cited)?;
        } else if kind.is_file() && name.ends_with(".md") {
            let path = format!("{dir}{name}");
            if !cited.remove(path.as_str()) {
                return Err(format!("docs/proofs/{path}: no card cites this proof page"));
            }
        }
    }
    Ok(())
}

fn check_proofs<'a>(root: &Path, evidence: impl Iterator<Item = &'a str>) -> Result<(), String> {
    let root = root.join("docs/proofs");
    if root.is_symlink() {
        return Err("docs/proofs: expected a directory, not a symlink".into());
    }
    let mut cited = evidence
        .flat_map(links)
        .filter_map(|((path, _), from_root)| {
            path.strip_prefix(if from_root {
                "docs/proofs/"
            } else {
                "../proofs/"
            })
        })
        .collect::<BTreeSet<_>>();
    check_proof_dir(&root, "", &mut cited)?;
    if let Some(path) = cited.first() {
        return Err(format!("docs/proofs/{path}: stale Evidence link"));
    }
    Ok(())
}

fn check_toolbox(toolbox: &str, cards: &BTreeMap<&str, &Card>) -> Result<(), String> {
    let mut indexed = BTreeSet::new();
    for row in toolbox.lines().filter_map(|line| line.strip_prefix("- [")) {
        let (id, _) = row.split_once("](").ok_or("malformed toolbox card link")?;
        if !cards.contains_key(id) {
            return Err(format!("{id}: unknown toolbox card"));
        }
        if !indexed.insert(id) {
            return Err(format!("{id}: duplicate toolbox card"));
        }
    }
    if let Some(id) = cards.keys().find(|id| !indexed.contains(**id)) {
        return Err(format!("{id}: missing from toolbox"));
    }
    Ok(())
}

fn check() -> Result<(), String> {
    let pages = pages(None)?;
    let cards = witnesses()?;
    if let Some(id) = pages.keys().find(|id| !cards.contains_key(*id)) {
        return Err(format!("{id}: card page without a witness"));
    }
    check_toolbox(TOOLBOX, &cards)?;
    for (id, card) in &cards {
        let page = pages
            .get(id)
            .ok_or_else(|| format!("{id}: witness without a card page"))?;
        validate_card(card, page)?;
        (card.witness)();
    }
    check_proofs(
        checkout::root(),
        pages.values().map(|page| page.fields["Evidence"].as_str()),
    )?;
    let compositions = gallery::run();
    for line in &compositions {
        println!("  gallery: {line}");
    }
    println!(
        "{} cards and {} compositions pass",
        cards.len(),
        compositions.len()
    );
    Ok(())
}

fn print_card(card: &Card, page: &Page) {
    let id = card.id;
    println!("  {id} — {} ({})", page.title, page.path);
    for name in FIELDS {
        println!("    {name}: {}", page.fields[name]);
    }
    println!("    Checked now: {}", (card.witness)());
}

fn standalone(id: &str) -> Result<(), String> {
    let cards = witnesses()?;
    let card = cards.get(id).ok_or_else(|| format!("unknown card: {id}"))?;
    let pages = pages(Some(id))?;
    let page = pages
        .get(id)
        .ok_or_else(|| format!("{id}: witness without a card page"))?;
    validate_card(card, page)?;
    print_card(card, page);
    Ok(())
}

fn main() -> Result<(), String> {
    let mut args = std::env::args().skip(1);
    let Some(arg) = args.next() else {
        return check();
    };
    if arg == "--report-bank" && args.len() == 0 {
        report_bank::demo();
        return Ok(());
    }
    let id = if arg == "--card" {
        args.next()
            .ok_or("usage: atlas [[--card] ID | --report-bank]")?
    } else {
        arg
    };
    if args.next().is_some() {
        return Err("usage: atlas [[--card] ID | --report-bank]".into());
    }
    standalone(&id)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_card_and_composition_checks() {
        check().unwrap();
    }

    #[test]
    fn evidence_must_reach_every_proof_including_nested_pages() -> std::io::Result<()> {
        use std::fs;

        let root = std::env::temp_dir().join(format!("morph-atlas-{}", std::process::id()));
        fs::create_dir(&root)?;
        struct Cleanup<'a>(&'a Path);
        impl Drop for Cleanup<'_> {
            fn drop(&mut self) {
                let _ = fs::remove_dir_all(self.0);
            }
        }
        let _cleanup = Cleanup(&root);
        let top = "docs/proofs/a.md";
        let nested = "docs/proofs/group/a.md";
        fs::create_dir_all(root.join("docs/proofs/group"))?;
        fs::write(root.join(top), "")?;
        fs::write(root.join(nested), "")?;
        #[cfg(unix)]
        std::os::unix::fs::symlink(
            root.join("docs/proofs"),
            root.join("docs/proofs/group/back"),
        )?;

        let first = "[top](../proofs/a.md)";
        let second = "[other use](https://github.com/infimalabs/morph/blob/HEAD/docs/proofs/group/a.md#topic)";
        let evidence = [first, second, "[another card](../proofs/group/a.md)"];
        check_proofs(&root, evidence.into_iter()).unwrap();
        let error = check_proofs(&root, [first].into_iter()).unwrap_err();
        assert!(
            error.contains(nested) && error.contains("no card"),
            "{error}"
        );

        fs::remove_file(root.join(nested))?;
        let error = check_proofs(&root, evidence.into_iter()).unwrap_err();
        assert!(error.contains(nested) && error.contains("stale"), "{error}");
        Ok(())
    }

    #[test]
    fn toolbox_requires_each_card_exactly_once() {
        let cards = witnesses().unwrap();
        let row = TOOLBOX
            .lines()
            .find(|line| line.starts_with("- ["))
            .unwrap();
        let missing = TOOLBOX.replacen(row, "", 1);
        let repeated = format!("{TOOLBOX}\n{row}");
        for (text, reason) in [(missing, "missing"), (repeated, "duplicate")] {
            let error = check_toolbox(&text, &cards).unwrap_err();
            assert!(error.contains(reason), "{error}");
        }
    }

    #[test]
    fn fragments_follow_rendered_headings() {
        let page = "# FRAME.EXT — What a step does to areas and volumes\n\
                    ## Read `grade_trace` on faces\n\
                    ## [Move a sphere](steps.md#elsewhere)\n\
                    ### Twice\n\
                    ```text\n\
                    # not a heading\n\
                    ```\n\
                    #### Twice\n\
                    ####### Seven\n";
        let expected = [
            "frameext--what-a-step-does-to-areas-and-volumes",
            "read-grade_trace-on-faces",
            "move-a-sphere",
            "twice",
            "twice-1",
        ];
        assert_eq!(anchors(page), expected.map(String::from).into());
    }

    #[test]
    fn card_prose_uses_relative_paths_and_morph_source_links_only() {
        let field = "[remote](https://example.org/a.md#b) [here](#topic) `[sample](ignore.md)` \
                     [proof](../math/a.md#topic) \
                     [`code`](https://github.com/infimalabs/morph/blob/HEAD/examples/atlas/main.rs)";
        assert!(links(field).eq([
            (("../math/a.md", Some("topic")), false),
            (("examples/atlas/main.rs", None), true),
        ]));
    }
}
