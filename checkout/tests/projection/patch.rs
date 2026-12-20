//! Install a second entry point beside each original in the disposable build.
//! This lets both observe the very same tape identity, timestamps and journal.

use std::fs;
use std::path::Path;

fn replace(text: &mut String, old: &str, new: &str) {
    assert_eq!(text.matches(old).count(), 1, "{old}");
    *text = text.replacen(old, new, 1);
}

fn section<'a>(text: &'a str, start: &str, stop: &str) -> &'a str {
    let tail = &text[text.find(start).unwrap()..];
    &tail[..tail.find(stop).unwrap()]
}

fn delta(name: &str, old: &str, new: &str) {
    let size = |code: &str| code.chars().filter(|c| !c.is_whitespace()).count() as isize;
    println!(
        "{name}: {:+} non-whitespace characters",
        size(new) - size(old)
    );
}

fn page(mut code: String) -> String {
    let original = section(&code, "    pub(crate) fn admit<T:", "    fn continuation(");
    let mut lazy = original.replace("fn admit<", "fn admit_lazy<");
    replace(
        &mut lazy,
        "rows: Vec<(T, String)>",
        "rows: impl IntoIterator<Item = (T, String)>",
    );
    replace(
        &mut lazy,
        "let offered = rows.len();",
        "let mut offered = 0;",
    );
    replace(
        &mut lazy,
        "let admitted = admission",
        "offered += 1;\n            let admitted = admission",
    );
    replace(&mut lazy, "if !admitted && stop.is_none()", "if !admitted");
    replace(
        &mut lazy,
        "stop = Some(key);",
        "stop = Some(key);\n                break;",
    );
    // Existing Vec callers retain their type inference through this wrapper.
    let signature = original.split_once("let offered").unwrap().0;
    delta(
        "shared admission",
        original,
        &format!("{signature}self.admit_lazy(rows, population)\n    }}\n{lazy}"),
    );
    let at = code.find("    fn continuation(").unwrap();
    code.insert_str(at, &lazy);
    replace(
        &mut code,
        "let offered = rows.len();",
        "crate::trial::stage(std::mem::size_of_val(rows.as_slice())); let offered = rows.len();",
    );
    code.replace("let admitted = admission", "if !admission.is_closed() { crate::trial::offer(&key); }\n            let admitted = admission")
}

const WINDOW: &str = r#"    let before = records_before(&tape, &extents, boundary_index, offset)?;
    let after = records_after(&tape, &extents, boundary_index, offset)?;
    let mut population = before.len() + after.len();
    let depth = before.len().max(after.len());
    let mut left = before.into_iter().rev();
    let mut right = after.into_iter();
    let mut slots = (1..=depth).flat_map(|distance| {
        [("before", left.next()), ("after", right.next())]
            .into_iter().filter_map(move |(side, row)| row.map(|row| (side, distance, row)))
    }).peekable();
    if let Some(key) = page.after() {
        let at = key.split_once('-').and_then(|(side, n)| {
            let distance = n.parse::<usize>().ok()?;
            (distance.to_string() == n).then_some((side, distance))
        });
        while let Some((side, distance, _)) = slots.peek() {
            if Some((*side, *distance)) == at { break; }
            slots.next();
            population -= 1;
        }
        if population == 0 {
            return Err(refusal("session::cursor-invalid", Some(key.to_owned()),
                "pass the --after cursor exactly as a continuation named it"));
        }
    }
    let limit = page.limits().text;
    let rows = slots.map(|(side, distance, record)| {
        let text = listen::withhold_reasoning(dialect, &record)
            .unwrap_or_else(|| WITHHELD_RECORD.to_owned());
        let text = crate::read_page::clip(&text, limit);
        (ContextRecord { side, distance, text }, format!("{side}-{distance}"))
    });
"#;

fn context(mut code: String) -> String {
    let original = section(&code, "pub(super) fn build(", "/// What a record reads");
    let old = section(
        original,
        "    let before = withheld(",
        "    let page = match page.admit",
    );
    let lazy = original
        .replace(old, WINDOW)
        .replace("fn build(", "fn build_lazy(")
        .replace("page.admit(", "page.admit_lazy(");
    let helpers = section(&code, "fn withheld(", "fn retained_tape(");
    delta("context", &format!("{original}{helpers}"), &lazy);
    code.insert_str(code.rfind('}').unwrap(), include_str!("context.rs"));
    code.push_str(&lazy);
    for (anchor, hook) in [
        ("let bytes = tape\n        .read", "crate::trial::read(1);"),
        (
            "let bytes = tape\n            .read",
            "crate::trial::read(length);",
        ),
        (
            "let chunk = tape\n            .read",
            "crate::trial::read(length);",
        ),
        (
            "let text = std::str::from_utf8",
            "crate::trial::validate(end - start);",
        ),
        (
            "rows.push((",
            "crate::trial::project(&format!(\"{side}-{distance}\"), text.len());",
        ),
        (
            "let text = crate::read_page::clip",
            "crate::trial::project(&format!(\"{side}-{distance}\"), text.len());",
        ),
    ] {
        replace(&mut code, anchor, &format!("{hook}\n        {anchor}"));
    }
    code = code.replace(
        "listen::withhold_reasoning(dialect, &record)",
        "{ crate::trial::redact(); listen::withhold_reasoning(dialect, &record) }",
    );
    code
}

fn room(mut code: String) -> String {
    let original = section(&code, "pub(crate) fn answer(", "/// Which of a room");
    let mut lazy = original
        .replace("fn answer(", "fn answer_lazy(")
        .replace("history(", "history_lazy(");
    replace(&mut lazy, "})\n        .collect();", "});");
    replace(&mut lazy, "page.admit(", "page.admit_lazy(");
    delta("history", original, &lazy);
    code.push_str(&lazy);
    replace(
        &mut code,
        "rows.push(row(read,",
        "crate::trial::validate(1); rows.push(row(read,",
    );
    replace(
        &mut code,
        "let (content, author) = match self.body",
        "crate::trial::project(&self.publication.to_string(), 0); let (content, author) = match self.body",
    );
    code
}

pub(super) fn install(dir: &Path) {
    let src = dir.join("spice/src");
    for (path, transform) in [
        ("read_page.rs", page as fn(String) -> String),
        ("session_command/context.rs", context),
        ("room_command.rs", room),
    ] {
        let file = src.join(path);
        fs::write(&file, transform(fs::read_to_string(&file).unwrap())).unwrap();
    }
    let sources = src.join("room_command/sources.rs");
    let mut code = fs::read_to_string(&sources).unwrap();
    replace(
        &mut code,
        "match self.check(&source, before)",
        "crate::trial::cite(before.get()); match self.check(&source, before)",
    );
    fs::write(sources, code).unwrap();
    let wire = dir.join("wire/src/output.rs");
    let mut code = fs::read_to_string(&wire).unwrap();
    replace(
        &mut code,
        "let bytes = crate::encoded_len(&record)?;",
        "let bytes = crate::encoded_len(&record)?; PROJECTION_WIDTHS.with_borrow_mut(|v| v.push(bytes));",
    );
    code.push_str("\nstd::thread_local! { pub static PROJECTION_WIDTHS: std::cell::RefCell<Vec<usize>> = const { std::cell::RefCell::new(Vec::new()) }; }\n");
    fs::write(wire, code).unwrap();
    let tests = "board_command/tests/preparation";
    for (path, extra) in [
        ("main.rs".to_owned(), "#[cfg(test)] mod trial;"),
        (
            format!("{tests}/contribution.rs"),
            include_str!("history.rs"),
        ),
        (format!("{tests}/returned.rs"), include_str!("decisions.rs")),
    ] {
        let file = src.join(path);
        let code = fs::read_to_string(&file).unwrap();
        fs::write(file, format!("{code}\n{extra}\n")).unwrap();
    }
    fs::write(src.join("trial.rs"), include_str!("trial.rs")).unwrap();
}
