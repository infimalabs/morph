//! A result is an ordered selection of whole rows relative to a unique output line.
pub(crate) struct Excerpt<'a> {
    pub(crate) path: &'a str,
    anchor: &'a str,
    rows: Vec<(usize, &'a str)>,
}

pub(super) fn parse<'a>(path: &'a str, text: &'a str) -> Result<Vec<(usize, Excerpt<'a>)>, String> {
    let mut excerpts = Vec::new();
    let mut lines = text.lines();
    while let Some(line) = lines.next() {
        let Some(info) = line.strip_prefix("```") else {
            continue;
        };
        let mut body = lines.by_ref().take_while(|s| *s != "```");
        let Some(spec) = info.strip_prefix("text run=") else {
            body.for_each(drop);
            continue;
        };
        let invalid = || format!("{path}: invalid excerpt: {info}");
        let (run, location) = spec.split_once(" from=\"").ok_or_else(invalid)?;
        let run = run
            .parse::<usize>()
            .ok()
            .and_then(|n| n.checked_sub(1))
            .ok_or_else(invalid)?;
        let (anchor, selection) = location.split_once('"').ok_or_else(invalid)?;
        if anchor.is_empty() {
            return Err(invalid());
        }
        let mut rows = Vec::new();
        if selection.is_empty() {
            rows.extend(body.enumerate());
        } else {
            for range in selection
                .strip_prefix(" rows=")
                .ok_or_else(invalid)?
                .split(',')
            {
                let (first, last) = range.split_once('-').unwrap_or((range, range));
                let first: usize = first.parse().map_err(|_| invalid())?;
                let last: usize = last.parse().map_err(|_| invalid())?;
                if first > last || rows.last().is_some_and(|&(i, _)| first <= i) {
                    return Err(invalid());
                }
                for i in first..=last {
                    rows.push((
                        i,
                        body.next()
                            .ok_or_else(|| format!("{path}: {info}: missing quoted row {i}"))?,
                    ));
                }
            }
            if let Some(extra) = body.next() {
                return Err(format!("{path}: {info}: unexpected quoted row `{extra}`"));
            }
        }
        if rows.is_empty() {
            return Err(invalid());
        }
        excerpts.push((run, Excerpt { path, anchor, rows }));
    }
    if excerpts.is_empty() {
        return Err(format!("{path}: no replay excerpts"));
    }
    Ok(excerpts)
}

impl Excerpt<'_> {
    pub(crate) fn len(&self) -> usize {
        self.rows.len()
    }

    pub(crate) fn compare(&self, output: &str, errors: &mut Vec<String>) {
        let matches = |s: &str| s.trim_start().starts_with(self.anchor);
        let mut lines = output.lines();
        let Some(first) = lines.find(|line| matches(line)) else {
            errors.push(format!(
                "{}: missing output section {:?}",
                self.path, self.anchor
            ));
            return;
        };
        if lines.clone().any(matches) {
            errors.push(format!(
                "{}: ambiguous output section {:?}",
                self.path, self.anchor
            ));
            return;
        }
        let mut actual = std::iter::once(first).chain(lines);
        let mut next = 0;
        for &(offset, stated) in &self.rows {
            let printed = actual.nth(offset - next);
            if !printed.is_some_and(|line| line.split_whitespace().eq(stated.split_whitespace())) {
                errors.push(format!(
                    "{}: {:?} row {offset}: `{}` (printed `{}`)",
                    self.path,
                    self.anchor,
                    stated.trim(),
                    printed.unwrap_or("<no row>").trim()
                ));
            }
            // Offsets strictly increase; a following row is impossible after usize::MAX.
            next = offset.saturating_add(1);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_quotation_keeps_the_input_policy_and_column() {
        let page = "Independent bound: 1987.\n```text run=2 from=\"files\" rows=1-2\nrule kept missed\ncarry 5 7\n```";
        let output = "files\nrule kept missed\ncarry 5 7\ncoin 7 5\n";
        let verdict = |text: &str| -> Result<Vec<String>, String> {
            let mut errors = Vec::new();
            for (_, excerpt) in parse("cost.md", text)? {
                excerpt.compare(output, &mut errors);
            }
            Ok(errors)
        };
        assert_eq!(verdict(page), Ok(vec![]));
        for wrong in ["carry 7 7", "carry 7 5", "coin 7 5"] {
            let errors = verdict(&page.replace("carry 5 7", wrong)).unwrap();
            assert!(
                errors
                    .iter()
                    .any(|e| e.contains("cost.md") && e.contains(wrong))
            );
        }
        assert!(verdict(&page.replace("carry 5 7\n", "")).is_err());
        assert!(verdict("Independent bound: 1987.").is_err());
    }
}
