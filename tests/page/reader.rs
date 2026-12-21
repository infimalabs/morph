//! Compiled only inside the disposable consumer workspace.
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::Path;
use std::process::Command;
use wire::output::{
    Admission, Bounded, Budget, CEILING, INTERACTIVE, Limits, Request, Resume, Surface,
};
use wire::{Digest, Domain, decode, encode, encoded_len};

mod questions;

const REV: &str = "51b79dc9972c2654c6c4e36691608b2bbe5a9747";

fn git(args: &[&str]) -> Option<Vec<u8>> {
    let out = Command::new("git")
        .arg("-C")
        .arg(std::env::args_os().nth(1).unwrap())
        .args(["--no-replace-objects", "--no-lazy-fetch"])
        .args(args)
        .output()
        .unwrap();
    out.status.success().then_some(out.stdout)
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
struct Cursor {
    snapshot: String,
    stream: String,
    index: usize,
    limits: Limits,
    export: bool,
}

impl Cursor {
    fn resume(&self, stream: &str) -> Option<Budget> {
        if self.snapshot != REV || self.stream != stream {
            return None;
        }
        let surface = if self.export {
            Surface::new(CEILING, CEILING)
        } else {
            INTERACTIVE
        };
        let Limits { rows, bytes, text } = self.limits;
        surface
            .budget(Request {
                rows: Some(rows),
                bytes: Some(bytes),
                text: Some(text),
            })
            .ok()
    }
}

fn page<T: Serialize>(
    stream: &str,
    start: usize,
    count: usize,
    budget: Budget,
    mut make: impl FnMut(usize) -> T,
) -> Bounded<T, Cursor> {
    let mut admission = Admission::new(budget);
    let mut next = start;
    while next < count {
        if !admission.offer(make(next)).unwrap() {
            admission.withhold(count - next - 1);
            break;
        }
        next += 1;
    }
    let result = admission.finish(|resume| {
        let mut limits = budget.resume();
        let export = match resume {
            Resume::At(_) => false,
            Resume::Widened { bytes, .. } => {
                limits.bytes = bytes;
                false
            }
            Resume::Export(_) => {
                limits.bytes = CEILING.bytes;
                true
            }
        };
        Cursor {
            snapshot: REV.into(),
            stream: stream.into(),
            index: next,
            limits,
            export,
        }
    });
    if let Some(stop) = &result.omission {
        assert_eq!(
            (stop.population, stop.shown, stop.withheld),
            (count - start, next - start, count - next)
        );
        assert_eq!(stop.continuation.index, start + result.rows.len());
    }
    result
}

#[derive(Serialize)]
struct Entry<'a> {
    snapshot: &'static str,
    path: &'a str,
    blob: &'a str,
    role: &'static str,
    bytes: usize,
}

fn entry(record: &str) -> Entry<'_> {
    let (meta, path) = record.split_once('\t').unwrap();
    let mut parts = meta.split_whitespace().skip(1);
    assert_eq!(parts.next(), Some("blob"));
    let blob = parts.next().unwrap();
    let bytes = parts.next().unwrap().parse().unwrap();
    let role = match path.split('/').next().unwrap() {
        "tests" => "test",
        "examples" => "experiment",
        "benches" => "benchmark",
        "src" => "library",
        "docs" | "README.md" => "reading",
        "viz" => "viewer",
        "checkout" => "checkout",
        _ => "other",
    };
    Entry {
        snapshot: REV,
        path,
        blob,
        role,
        bytes,
    }
}

fn inventory() {
    let raw = String::from_utf8(git(&["ls-tree", "--full-tree", "-rlz", REV]).unwrap()).unwrap();
    let entries: Vec<_> = raw.split_terminator('\0').map(entry).collect();
    let mut roles = BTreeMap::new();
    let (mut next, mut bytes, mut pages) = (0, 0, 0);
    let mut budget = INTERACTIVE.budget(Request::default()).unwrap();
    loop {
        let batch = page("tree", next, entries.len(), budget, |i| &entries[i]);
        bytes += encode(&batch).unwrap().len();
        pages += 1;
        for row in batch.rows {
            assert!(std::ptr::eq(row, &entries[next]));
            let bill = roles.entry(row.role).or_insert((0, 0));
            bill.0 += 1;
            bill.1 += row.bytes;
            next += 1;
        }
        let Some(stop) = batch.omission else { break };
        assert!(stop.shown > 0);
        assert_eq!(stop.next_bytes, encoded_len(&entries[next]).unwrap());
        budget = stop.continuation.resume("tree").unwrap();
    }
    assert_eq!(next, entries.len());
    println!(
        "tree {next} entries {pages} pages {bytes} wire bytes; {} inventory bytes + {} entry slots in bytes; roles (paths, source bytes) {roles:?}",
        raw.len(),
        entries.capacity() * size_of::<Entry>()
    );
    questions::compare(&entries);
}

fn limits() {
    let max = INTERACTIVE.maximum();
    for (rows, bytes, text) in [
        (max.rows + 1, 1, 1),
        (1, max.bytes + 1, 1),
        (1, 1, max.text + 1),
        (1, 0, 1),
        (1, 1, 0),
    ] {
        assert!(
            INTERACTIVE
                .budget(Request {
                    rows: Some(rows),
                    bytes: Some(bytes),
                    text: Some(text)
                })
                .is_err()
        );
    }
    let budget = |rows, bytes| {
        INTERACTIVE
            .budget(Request {
                rows: Some(rows),
                bytes: Some(bytes),
                text: Some(2),
            })
            .unwrap()
    };
    let text = "aβ\"\n";
    let clipped = budget(1, max.bytes).clip(text);
    assert_eq!(clipped.text, "a");
    assert_eq!(clipped.withheld_bytes.unwrap().get(), text.len() - 1);
    let row = |i| [text, "", "tail"][i];
    let counted = page("quoted", 0, 3, budget(0, max.bytes), row);
    let cursor = counted.omission.unwrap().continuation;
    assert!(
        Cursor {
            snapshot: "later".into(),
            ..cursor.clone()
        }
        .resume("quoted")
        .is_none()
    );
    assert_eq!(cursor.limits.rows, INTERACTIVE.default_limits().rows);
    let resumed = cursor.resume("quoted").unwrap();
    assert_eq!(
        page("quoted", cursor.index, 3, resumed, row).rows,
        [text, "", "tail"]
    );
    assert_eq!(cursor.index, 0);
    assert!(cursor.resume("different order").is_none());
    let needed = encode(&text).unwrap().len();
    assert_eq!(needed, text.len() + 4);
    let first = page("quoted", 0, 3, budget(3, needed - 1), |i| {
        assert_eq!(i, 0);
        row(i)
    });
    assert!(first.rows.is_empty());
    let stop = first.omission.unwrap();
    assert_eq!(stop.next_bytes, needed);
    let next = stop.continuation.resume("quoted").unwrap();
    assert_eq!(next.limits().bytes, needed);
    let widened = page("quoted", 0, 3, next, row);
    assert_eq!(widened.rows, [text]);
    let rest = widened.omission.unwrap().continuation;
    assert_eq!(
        page("quoted", rest.index, 3, rest.resume("quoted").unwrap(), row).rows,
        ["", "tail"]
    );
}

fn oversized() {
    let budget = INTERACTIVE
        .budget(Request {
            // Keep complete fields and exceed the aggregate limit only.
            text: Some(INTERACTIVE.maximum().text),
            ..Request::default()
        })
        .unwrap();
    let field_size = budget.limits().text;
    for limit in [INTERACTIVE.maximum().bytes, CEILING.bytes] {
        let fields = vec!["x".repeat(field_size); limit / field_size + 1];
        let closed = page("large", 0, 1, budget, |_| &fields);
        let cursor = closed.omission.unwrap().continuation;
        assert!(cursor.export);
        let document = page(
            "large",
            cursor.index,
            1,
            cursor.resume("large").unwrap(),
            |_| &fields,
        );
        if limit == CEILING.bytes {
            assert!(document.rows.is_empty());
            assert!(document.omission.unwrap().next_bytes > CEILING.bytes);
            continue;
        }
        assert_eq!(document.rows, [&fields]);
        let bytes = encode(&document).unwrap();
        assert!(export::export(Path::new("-"), &bytes).is_err());
        let receipt = export::export(Path::new("page.json"), &bytes).unwrap();
        let saved = std::fs::read(&receipt.path).unwrap();
        assert_eq!(saved, bytes);
        assert_eq!(receipt.bytes, saved.len() as u64);
        assert_eq!(receipt.digest, Digest::compute(Domain::CliExport, &saved));
    }
}

fn main() {
    limits();
    oversized();
    inventory();
}
