//! Verify the published catalog against its sources, without replaying the studies.
use std::{collections::HashMap, fmt::Write, fs, ops::Range};

#[path = "../examples/support/checkout.rs"]
mod checkout;

const RECORD: &str = include_str!("../docs/research/ratio-record.md");
// Evidence thresholds for workload comparisons, not exact calculations.
const CASES: f64 = 100.0;
const RESOLUTION: f64 = 1.0;
const TARGET: f64 = 5.0;
const WORDS: [&str; 10] = [
    "zero", "one", "two", "three", "four", "five", "six", "seven", "eight", "nine",
];
fn word(c: char) -> bool {
    c.is_alphanumeric() || c == '_'
}
fn digits(s: &str) -> usize {
    s.bytes().take_while(u8::is_ascii_digit).count()
}

// Quoted count words and signed decimal literals, excluding Markdown link destinations.
fn tokens(mut s: &str) -> impl Iterator<Item = &str> {
    let mut boundary = true;
    std::iter::from_fn(move || {
        while !s.is_empty() {
            if let Some((_, rest)) = s.strip_prefix("](").and_then(|s| s.split_once(')')) {
                s = rest;
                boundary = true;
                continue;
            }
            if let Some((w, rest)) = s.strip_prefix('“').and_then(|s| s.split_once('”'))
                && WORDS.contains(&w)
            {
                s = rest;
                boundary = true;
                return Some(w);
            }
            let c = s.chars().next().unwrap();
            if boundary {
                let body = s.strip_prefix(['+', '-', '−']).unwrap_or(s);
                let whole = digits(body);
                let mut n = whole;
                if (1..=3).contains(&whole) {
                    while body[n..].starts_with(',') && digits(&body[n + 1..]) >= 3 {
                        n += 4;
                    }
                }
                if let Some(fraction) = body[n..].strip_prefix('.') {
                    let len = digits(fraction);
                    if len > 0 {
                        n += 1 + len;
                    }
                }
                if n > 0 {
                    let (token, rest) = s.split_at(s.len() - body.len() + n);
                    s = rest;
                    boundary = false;
                    return Some(token);
                }
            }
            boundary = !word(c) && c != '.' && c != ',';
            s = &s[c.len_utf8()..];
        }
        None
    })
}

fn printed(token: &str, page: &str) -> bool {
    if WORDS.contains(&token) {
        return page.split(|c| !word(c)).any(|s| s == token);
    }
    let negative = token.starts_with(['-', '−']);
    let magnitude = token.trim_start_matches(['+', '-', '−']);
    page.match_indices(magnitude).any(|(i, _)| {
        let left = &page[..i];
        let right = &page[i + magnitude.len()..];
        if negative != left.ends_with(['-', '−']) {
            return false;
        }
        let before = left.strip_suffix(['-', '−', '+']).unwrap_or(left);
        !before.ends_with(|c: char| c.is_ascii_digit() || matches!(c, '.' | '+' | '-' | '−'))
            && !before
                .strip_suffix(',')
                .is_some_and(|s| s.ends_with(|c: char| c.is_ascii_digit()))
            && digits(right) == 0
            && !right
                .strip_prefix([',', '.'])
                .is_some_and(|s| digits(s) > 0)
    })
}

fn amount(s: &str) -> Option<f64> {
    if let Some(i) = WORDS.iter().position(|w| *w == s) {
        return Some(i as f64);
    }
    if s.contains([',', '−']) {
        s.replace(',', "").replace('−', "-").parse().ok()
    } else {
        s.parse().ok()
    }
}

// Compare distances to nine decimals, so that float error cannot move a boundary case.
fn settle(x: f64) -> f64 {
    (x * 1e9).round_ties_even()
}

// (scale, slot, size): ahead/level, four distance bands behind, or no common scale (no size).
fn distance(arm: &str, other: &str, desc: &str) -> Option<(&'static str, usize, Option<f64>)> {
    if desc == "not on one scale" {
        return Some(("unscaled", 5, None));
    }
    let first = |cell: &str| tokens(cell.split_once(": ")?.1).next().and_then(amount);
    let a = first(arm)?;
    if desc == "level" {
        return (a == first(other)?).then_some(("level", 0, Some(0.0)));
    }
    let (desc, quoted) = desc
        .strip_suffix(" (printed)")
        .map_or((desc, false), |s| (s, true));
    let (size_unit, way) = desc.rsplit_once(' ')?;
    let late = match way {
        "above" | "fewer" => true,
        "below" | "more" => false,
        _ => return None,
    };
    let (scale, size) = if let Some(s) = size_unit.strip_suffix('%') {
        ("Percent", s)
    } else {
        ("Points", size_unit.strip_suffix(" points")?)
    };
    let exact = if quoted {
        if way != "above" || tokens(arm.split_once(": ")?.1).next()? != size {
            return None;
        }
        a
    } else {
        let b = first(other)?;
        if scale == "Percent" && b == 0.0 {
            return None;
        }
        let signed = if scale == "Percent" {
            (a / b - 1.0) * 100.0
        } else {
            a - b
        };
        let exact = signed.abs();
        let precision = if scale == "Percent" {
            if exact > 0.0 && exact < 0.05 { 3 } else { 1 }
        } else {
            [arm, other]
                .into_iter()
                .filter_map(|s| tokens(s.split_once(": ")?.1).next())
                .map(|s| s.split_once('.').map_or(0, |(_, f)| f.len()))
                .max()?
        };
        if exact == 0.0
            || format!("{exact:.precision$}") != size
            || matches!(way, "above" | "more") != (signed > 0.0)
        {
            return None;
        }
        exact
    };
    let band = [5., 10., 20.]
        .iter()
        .filter(|&&e| settle(exact) > settle(e))
        .count();
    Some((scale, if late { 1 + band } else { 0 }, Some(exact)))
}

// A difference between two excess rates (in points) is not relative bill excess.
fn goal_gain(
    goal: &str,
    scale: &str,
    slot: usize,
    size: Option<f64>,
) -> Result<Option<f64>, String> {
    if goal.is_empty() {
        return Ok(None);
    }
    let gap = size.ok_or("no common scale for target")?;
    let excess = if slot == 0 { -gap } else { gap };
    if goal == "gain goal" {
        return Ok(Some(-excess));
    }
    if !matches!(scale, "Percent" | "level") {
        return Err("bill proximity requires relative cost, not points".into());
    }
    let expected = if settle(excess) <= settle(1.) {
        "bill: ideal"
    } else if settle(excess) <= settle(TARGET) {
        "bill: within 5%"
    } else {
        "bill: outside 5%"
    };
    if goal == expected {
        Ok(None)
    } else {
        Err(format!("expected {expected}, got {goal}"))
    }
}

// With no explicit gain goal, only evidence quality can require a label.
fn labels(evidence: &str, size: Option<f64>) -> Result<Vec<&'static str>, String> {
    let invalid = || format!("invalid evidence: {evidence}");
    let mut parts = evidence.split("; ");
    let cases = parts.next().unwrap();
    let exact = cases == "exact";
    let mut doubt = match cases {
        "exact" => false,
        "unknown" => true,
        _ => {
            cases
                .strip_suffix(" independent")
                .and_then(amount)
                .ok_or_else(invalid)?
                < CASES
        }
    };
    let mut resolved = false;
    for part in parts {
        if let Some((k, n)) = part
            .strip_prefix("reference ")
            .and_then(|s| s.split_once(" of "))
        {
            let (k, n) = amount(k).zip(amount(n)).ok_or_else(invalid)?;
            if !(0.0..=n).contains(&k) {
                return Err(invalid());
            }
            doubt |= k == 0.0 || k == n;
        } else {
            let r = part
                .strip_prefix("resolution ")
                .and_then(amount)
                .ok_or_else(invalid)?;
            resolved = settle(r) <= settle(RESOLUTION);
        }
    }
    let mut found = Vec::new();
    if doubt || !(exact || resolved) {
        found.push("not convincing");
    }
    if size.is_some_and(|s| settle(s) < settle(TARGET)) {
        found.push("below target");
    }
    Ok(found)
}

// A linked page cut at its headings: each part runs from one heading to the next, so a part
// holds only the opening text of a section that has subsections.
struct Source {
    text: String,
    parts: Vec<Part>,
}

struct Part {
    depth: usize,
    span: Range<usize>,
    // How another part links here, `](#slug)`; empty for text above the first heading.
    link: String,
}

impl Source {
    fn new(text: String) -> Self {
        let mut parts = vec![Part {
            depth: 0,
            span: 0..0,
            link: String::new(),
        }];
        let (mut at, mut fenced) = (0, false);
        for line in text.split_inclusive('\n') {
            fenced ^= line.starts_with("```");
            let depth = line.bytes().take_while(|&b| b == b'#').count();
            if !fenced && depth > 0 && line[depth..].starts_with(' ') {
                parts.last_mut().unwrap().span.end = at;
                let slug: String = line[depth..]
                    .trim()
                    .chars()
                    .flat_map(char::to_lowercase)
                    .filter_map(|c| match c {
                        ' ' => Some('-'),
                        c if c.is_alphanumeric() || c == '-' || c == '_' => Some(c),
                        _ => None,
                    })
                    .collect();
                parts.push(Part {
                    depth,
                    span: at..at,
                    link: format!("](#{slug})"),
                });
            }
            at += line.len();
        }
        parts.last_mut().unwrap().span.end = at;
        Self { text, parts }
    }

    fn scope(&self, fragment: Option<&str>) -> Result<Range<usize>, String> {
        let Some(slug) = fragment else {
            return Ok(0..self.parts.len());
        };
        let link = format!("](#{slug})");
        let start = self
            .parts
            .iter()
            .position(|p| p.link == link)
            .ok_or_else(|| format!("missing measurement section #{slug}"))?;
        let end = self.parts[start + 1..]
            .iter()
            .position(|p| p.depth <= self.parts[start].depth)
            .map_or(self.parts.len(), |n| start + 1 + n);
        Ok(start..end)
    }

    // Whether a label qualifies the result printed as `figure`: it must stand in a part printing
    // the figure or in the opening text of a section enclosing that part, or in a part linking to
    // one of those sections.
    fn qualifies(&self, scope: Range<usize>, figure: &str, label: &str) -> bool {
        let text = |p: &Part| &self.text[p.span.clone()];
        let says = |p: &Part| {
            text(p)
                .as_bytes()
                .windows(label.len())
                .any(|w| w.eq_ignore_ascii_case(label.as_bytes()))
        };
        // Without a narrower citation, every occurrence is a possible claim, not
        // just the first one whose section happens to have a warning.
        let mut printing = scope
            .filter(|&i| printed(figure, text(&self.parts[i])))
            .peekable();
        printing.peek().is_some()
            && printing.all(|i| {
                let p = &self.parts[i];
                let mut depth = p.depth + 1;
                self.parts[..=i].iter().rev().any(|a| {
                    let enclosing = a.depth < depth;
                    depth = depth.min(a.depth);
                    enclosing
                        && (says(a)
                            || (!a.link.is_empty()
                                && self
                                    .parts
                                    .iter()
                                    .any(|q| says(q) && text(q).contains(&a.link))))
                })
            })
    }
}

// The label cell must equal the derived labels, and the linked page must qualify the row's
// ratio-arm figure with each of them.
fn verdict(
    evidence: &str,
    size: Option<f64>,
    cell: &str,
    figure: &str,
    fragment: Option<&str>,
    source: &Source,
) -> Result<(), String> {
    let derived = labels(evidence, size)?.join(", ");
    if cell != derived {
        return Err(format!("label “{cell}” should be “{derived}”"));
    }
    let scope = source.scope(fragment)?;
    match derived
        .split(", ")
        .filter(|l| !l.is_empty())
        .find(|l| !source.qualifies(scope.clone(), figure, l))
    {
        Some(l) => Err(format!("no “{l}” qualifies {figure} on its page")),
        None => Ok(()),
    }
}

fn family(arm: &str) -> Option<&'static str> {
    let name = arm.split_once(": ")?.0.to_lowercase();
    let mut found = [
        ("Golden", &["golden", "fibonacci"][..]),
        ("Plastic", &["plastic", "padovan"]),
        ("Doubling", &["doubling"]),
    ]
    .into_iter()
    .filter(|(_, ws)| ws.iter().any(|w| name.contains(w)));
    match (found.next(), found.next()) {
        (Some((f, _)), None) => Some(f),
        (Some(_), Some(_)) => Some("Mixed"),
        _ => name.contains("mixed").then_some("Mixed"),
    }
}

fn summary(name: &str, counts: &[usize]) -> String {
    let mut row = format!("| {name} |");
    for count in counts {
        write!(row, " {count} |").unwrap();
    }
    row
}

fn audit(text: &str) -> Result<String, String> {
    let mut sources = HashMap::new();
    let mut scales = [[0; 5]; 2];
    let (mut level, mut unscaled, mut figures) = (0, 0, 0);
    let (mut exact, mut doubtful, mut below) = (0, 0, 0);
    let mut groups = Vec::<(&str, [usize; 6])>::new();
    let mut beyond = Vec::new();
    let mut heading = "";
    for line in text.lines() {
        if let Some(name) = line.strip_prefix("## ") {
            heading = name;
        }
        if !line.starts_with("| [") {
            continue;
        }
        let mut cells = line.trim_matches('|').split('|').map(str::trim);
        let [
            Some(q),
            Some(arm),
            Some(other),
            Some(desc),
            Some(evidence),
            Some(cell),
            Some(note),
            None,
        ] = std::array::from_fn(|_| cells.next())
        else {
            return Err(format!("invalid row: {line}"));
        };
        let (label, link) = q
            .strip_prefix('[')
            .and_then(|q| q.split_once("]("))
            .ok_or(q)?;
        let (path, _) = link.split_once(')').ok_or(q)?;
        let (target, fragment) = path
            .split_once('#')
            .map_or((path, None), |(p, f)| (p, Some(f)));
        let (other, reference) = if let Some(link) = other.strip_prefix('[') {
            link.strip_suffix(')')
                .and_then(|s| s.split_once("]("))
                .ok_or(other)?
        } else {
            (other, target)
        };
        for (path, cells) in [
            (target, [q, arm, evidence, note].as_slice()),
            (reference, [other].as_slice()),
        ] {
            let path = path.split('#').next().unwrap();
            let source = match sources.entry(path) {
                std::collections::hash_map::Entry::Occupied(e) => e.into_mut(),
                std::collections::hash_map::Entry::Vacant(e) => e.insert(Source::new(
                    fs::read_to_string(checkout::root().join("docs/research").join(path))
                        .map_err(|e| format!("{path}: {e}"))?,
                )),
            };
            for token in cells.iter().copied().flat_map(tokens) {
                if !printed(token, &source.text) {
                    return Err(format!("{path} does not print {token} ({label})"));
                }
                figures += 1;
            }
        }
        let (desc, goal) = desc.split_once("; ").unwrap_or((desc, ""));
        let (scale, slot, size) = distance(arm, other, desc)
            .ok_or_else(|| format!("invalid distance: {desc} ({label})"))?;
        let gain = goal_gain(goal, scale, slot, size).map_err(|e| format!("{e} ({label})"))?;
        let figure = arm
            .split_once(": ")
            .and_then(|(_, f)| tokens(f).next())
            .ok_or(arm)?;
        verdict(evidence, gain, cell, figure, fragment, &sources[target])
            .map_err(|e| format!("{e} ({label})"))?;
        exact += usize::from(evidence.split("; ").next() == Some("exact"));
        doubtful += usize::from(cell.starts_with("not convincing"));
        below += usize::from(cell.ends_with("below target"));
        match scale {
            "level" => level += 1,
            "unscaled" => unscaled += 1,
            _ => scales[usize::from(scale == "Points")][slot] += 1,
        }
        if slot == 4 {
            beyond.push(label);
        }
        for name in [heading, family(arm).ok_or(arm)?] {
            if let Some((_, counts)) = groups.iter_mut().find(|(key, _)| *key == name) {
                counts[slot] += 1;
            } else {
                let mut counts = [0; 6];
                counts[slot] = 1;
                groups.push((name, counts));
            }
        }
    }
    let ahead = scales[0][0] + scales[1][0];
    let behind = scales.iter().flat_map(|row| &row[1..]).sum::<usize>();
    let rows = ahead + level + behind + unscaled;
    let mut lines = vec![
        "Distance unit | Ahead | Behind ≤5 | >5 to 10 | >10 to 20 | >20".to_owned(),
        summary("Percent", &scales[0]),
        summary("Points", &scales[1]),
        format!(
            "Ahead: {ahead}; level: {level}; behind: {behind}; no relative distance: {unscaled}."
        ),
        format!(
            "Of {rows} rows, {exact} are exact and {doubtful} not convincing; below target on a stated gain goal: {below}."
        ),
        "Family or use | Ahead or level | Behind ≤5 | >5 to 10 | >10 to 20 | >20 | No common scale"
            .to_owned(),
    ];
    lines.extend(groups.iter().map(|(name, counts)| summary(name, counts)));
    lines.push(format!("{} rows beyond 20:", beyond.len()));
    lines.extend(beyond.into_iter().map(|label| format!("- {label}")));
    Ok(format!(
        "{rows} rows, {figures} figures found in the pages their rows link\n{}",
        lines.join("\n")
    ))
}

#[test]
fn catalog_agrees_with_sources() {
    let report = audit(RECORD).unwrap();
    for expected in [
        "| Percent | 3 | 0 | 0 | 3 | 5 |",
        "| Points | 1 | 0 | 0 | 0 | 0 |",
        "Ahead: 4; level: 2; behind: 8; no relative distance: 1.",
        "Of 15 rows, 12 are exact and 3 not convincing; below target on a stated gain goal: 1.",
        "| Golden | 3 | 0 | 0 | 2 | 2 | 1 |",
        "| Plastic | 3 | 0 | 0 | 1 | 2 | 0 |",
        "| Doubling | 0 | 0 | 0 | 0 | 1 | 0 |",
        "| Allocation and search | 3 | 0 | 0 | 1 | 3 | 0 |",
        "| State and timing | 3 | 0 | 0 | 2 | 2 | 1 |",
        "5 rows beyond 20:",
    ] {
        assert!(report.lines().any(|line| line == expected), "{report}");
    }
    println!("{report}");
}

#[test]
fn rejects_wrong_quotes_distances_and_tallies() {
    for (before, after, error) in [
        (
            "Smallest block, siblings.",
            "Smallest block, 9900112233 siblings.",
            "does not print 9900112233",
        ),
        (
            "rounding after each step: 2,531",
            "[rounding after each step: 2,531](recursive/retry-slots.md)",
            "recursive/retry-slots.md does not print 2,531",
        ),
        (
            "| 1.22 points below; gain goal |",
            "| 1.23 points below; gain goal |",
            "invalid distance",
        ),
        (
            "level; bill: ideal",
            "0.0% below; bill: ideal",
            "invalid distance",
        ),
        ("| not on one scale |", "| inf% above |", "invalid distance"),
        (
            "| unknown | not convincing |",
            "| unknown |  |",
            "should be “not convincing”",
        ),
        ("golden turn: “two”", "golden turn: “nine”", ""),
    ] {
        let changed = RECORD.replacen(before, after, 1);
        assert_ne!(changed, RECORD);
        let reason = audit(&changed).unwrap_err();
        assert!(reason.contains(error), "{reason}");
    }
}

#[test]
fn removing_a_valid_unscaled_row_recomputes_the_counts() {
    let row = RECORD
        .lines()
        .find(|line| line.starts_with("| [One golden turn read at both ends for tickets]"))
        .unwrap();
    let report = audit(&RECORD.replacen(row, "", 1)).unwrap();
    assert!(report.contains("Ahead: 4; level: 2; behind: 8; no relative distance: 0."));
    assert!(report.contains("Of 14 rows, 11 are exact"));
    assert!(report.contains("| Golden | 3 | 0 | 0 | 2 | 2 | 0 |"));
    assert!(report.contains("5 rows beyond 20:"));
}

#[test]
fn signs_and_grouped_digits_are_part_of_a_measurement() {
    assert!(!printed("−13.7", "+13.7 dB") && !printed("13.7", "−13.7 dB"));
    assert!(printed("−13.7", "-13.7 dB") && printed("13.7", "+13.7 dB"));
    assert!(printed("192,657,417", "192,657,417 units"));
    assert!(!printed("417", "192,657,417 units") && !printed("192,657", "192,657,417 units"));
}

fn source(text: &str) -> Source {
    Source::new(text.to_owned())
}

#[test]
fn labels_follow_cases_reference_resolution_and_target() {
    let page = source("# Scan\n\nIt waited 0.570: not convincing, below target.\n");
    let bare = source("# Scan\n\nIt waited 0.570.\n");
    let check = |evidence, size, cell, page| verdict(evidence, size, cell, "0.570", None, page);
    let ceiling = "128 independent; reference 128 of 128; resolution 0.78";
    let reason = check(ceiling, Some(6.0), "", &page).unwrap_err();
    assert!(reason.contains("should be “not convincing”"), "{reason}");
    assert!(check(ceiling, Some(6.0), "not convincing", &page).is_ok());
    let reason = check(ceiling, Some(6.0), "not convincing", &bare).unwrap_err();
    assert!(reason.contains("no “not convincing” qualifies"), "{reason}");
    let open = "128 independent; reference 95 of 128; resolution 0.78";
    assert!(check(open, Some(5.0), "", &bare).is_ok());
    let small = "128 independent; resolution 1";
    assert!(check(small, Some(2.0), "below target", &page).is_ok());
    assert!(check(small, Some(2.0), "", &page).is_err());
    assert!(check(small, Some(2.0), "not convincing, below target", &page).is_err());
    assert!(check(small, Some(2.0), "below target", &bare).is_err());
    assert!(check("exact", Some(40.0), "", &bare).is_ok());
    assert!(check("unknown", Some(40.0), "", &page).is_err());
    assert!(check("unknown", Some(40.0), "not convincing", &page).is_ok());
    for coarse in [
        "99 independent; resolution 0.5",
        "128 independent; resolution 1.01",
        "128 independent",
        "exact; reference 0 of 64",
    ] {
        assert!(check(coarse, Some(6.0), "", &page).is_err(), "{coarse}");
    }
    assert!(check("unknown", None, "not convincing", &page).is_ok());
    assert!(check("128 cases", Some(6.0), "", &page).is_err());
}

#[test]
fn a_label_qualifies_only_the_measurement_it_stands_with() {
    let page = |lead: &str, delay: &str, bytes: &str| {
        source(&format!(
            "# Two measurements\n\n{lead}\n\n## Delay\n\nThe golden scan waited 0.570 windows.\n\n\
             ```sh\n# Bytes\n```\n\n{delay}\n\n## Bytes\n\nThe plastic basis took 331 bytes. \
             {bytes}\n"
        ))
    };
    let (doubt, small) = ("unknown", "128 independent; resolution 1");
    for (evidence, cell, size) in [(doubt, "not convincing", 6.0), (small, "below target", 2.0)] {
        let check = |page: &Source, figure| verdict(evidence, Some(size), cell, figure, None, page);
        let own = page("", &format!("It is {cell}."), &format!("It is {cell}."));
        assert!(check(&own, "0.570").is_ok() && check(&own, "331").is_ok());
        let moved = page("", "", &format!("This one and the delay are {cell}."));
        assert!(check(&moved, "0.570").is_err() && check(&moved, "331").is_ok());
        let shared = page(&format!("Both measurements are {cell}."), "", "");
        assert!(check(&shared, "0.570").is_ok() && check(&shared, "331").is_ok());
        let linked = page("", "", &format!("[The delay](#delay) is {cell} too."));
        assert!(check(&linked, "0.570").is_ok() && check(&linked, "331").is_ok());
        let fenced = page("", &format!("It is {cell}."), "");
        assert!(check(&fenced, "0.570").is_ok() && check(&fenced, "331").is_err());
    }
}

#[test]
fn equal_numbers_do_not_link_sibling_measurements() {
    for (evidence, gain, label) in [
        ("unknown", None, "not convincing"),
        ("128 independent; resolution 1", Some(2.), "below target"),
    ] {
        let page = source(&format!(
            "# Report\n## Delay\n2 windows.\n## Storage\nThis result is {label}.\n### Table\n2 bytes.\n"
        ));
        let check = |fragment| verdict(evidence, gain, label, "2", fragment, &page);
        for fragment in [None, Some("delay"), Some("report"), Some("missing")] {
            assert!(check(fragment).is_err(), "{fragment:?}");
        }
        for fragment in [Some("storage"), Some("table")] {
            assert!(check(fragment).is_ok(), "{fragment:?}");
        }
    }
}

#[test]
fn close_to_best_is_not_a_failed_gain_claim() {
    for (desc, scale, slot, gap) in [
        ("bill: ideal", "level", 0, 0.),
        ("bill: ideal", "Percent", 0, 7.), // cheaper than the comparator
        ("bill: ideal", "Percent", 1, 1.),
        ("bill: within 5%", "Percent", 1, 2.),
        ("bill: within 5%", "Percent", 1, 5.),
        ("bill: outside 5%", "Percent", 2, 5.001),
    ] {
        assert_eq!(goal_gain(desc, scale, slot, Some(gap)).unwrap(), None);
    }
    assert!(goal_gain("bill: outside 5%", "Percent", 1, Some(2.)).is_err());
    assert!(goal_gain("bill: within 5%", "Points", 1, Some(2.)).is_err());
    let page = source("# Gain\n\nThe golden cut saved 0.570: below target.\n");
    for (slot, gap, label) in [
        (0, 2., "below target"),
        (0, 5., ""),
        (2, 7., "below target"),
    ] {
        let gain = goal_gain("gain goal", "Percent", slot, Some(gap)).unwrap();
        assert!(
            verdict(
                "128 independent; resolution 1",
                gain,
                label,
                "0.570",
                None,
                &page
            )
            .is_ok()
        );
    }
    assert_eq!(goal_gain("", "unscaled", 5, None).unwrap(), None);
}
