//! Runs inside the pinned journal's unit tests, in a generated file store.
use super::*;
use std::cell::RefCell;

mod writer;

#[derive(Debug, Default)]
struct Trace {
    keys: Vec<String>,
    measured: Vec<String>,
    decoded: Vec<String>,
    charged: Vec<usize>,
}

thread_local! { static TRACE: RefCell<Trace> = RefCell::default(); }

pub(crate) fn probe(key: &str) {
    TRACE.with_borrow_mut(|t| t.keys.push(key.into()));
}
pub(crate) fn measure(key: &str) {
    TRACE.with_borrow_mut(|t| t.measured.push(key.into()));
}
pub(crate) fn decode(key: &str) {
    TRACE.with_borrow_mut(|t| t.decoded.push(key.into()));
}
pub(crate) fn charge(width: usize) {
    TRACE.with_borrow_mut(|t| t.charged.push(width));
}

fn drain() -> Trace {
    TRACE.with_borrow_mut(std::mem::take)
}

fn fixture(path: &Path) -> Journal {
    let db = authority_file_fixture(path);
    // Keep the original bundle with a claim and lease. Add two with no claims.
    for (n, padding) in [(10, 0), (11, 2700)] {
        let mut task = task_head();
        task.born = TaskStamp::for_micros(n).unwrap();
        task.title.push_str(&"x".repeat(padding));
        let key = task.born.as_str();
        insert_task_head(&db.connection, key, seq(1), &task);
        insert_head(
            &db.connection,
            "workflow_heads",
            "stamp",
            key,
            2,
            &workflow_head(),
        );
        insert_head(
            &db.connection,
            "completion_heads",
            "stamp",
            key,
            2,
            &wire::CompletionHead::opened(seq(2)),
        );
    }
    for nibble in ["a", "b", "c"] {
        let key = digest(nibble);
        if nibble != "a" {
            let head = TrustHead {
                digest: key.clone(),
                state: TrustState::Pended,
                worktree: None,
            };
            insert_head(
                &db.connection,
                "trust_heads",
                "digest",
                key.as_str(),
                2,
                &head,
            );
        }
        db.connection
            .execute(
                "INSERT INTO active_trust_digests(digest, requirements) VALUES (?1, 1)",
                [key.as_str()],
            )
            .unwrap();
    }
    db
}

// Count raw stored blobs independently of the joined SQL and its lengths.
fn inventory(db: &Journal, task: bool) -> (Vec<String>, Vec<usize>) {
    let mut widths = BTreeMap::<String, usize>::new();
    let tables: &[_] = if task {
        &[
            "task_heads",
            "workflow_heads",
            "completion_heads",
            "claim_heads",
            "lease_heads",
        ]
    } else {
        &["trust_heads"]
    };
    let field = if task { "stamp" } else { "digest" };
    for table in tables {
        let mut query = db
            .connection
            .prepare(&format!("SELECT {field}, body FROM {table}"))
            .unwrap();
        let mut rows = query.query([]).unwrap();
        while let Some(row) = rows.next().unwrap() {
            let key: String = row.get(0).unwrap();
            *widths.entry(key).or_default() += row.get::<_, Vec<u8>>(1).unwrap().len();
        }
    }
    widths.into_iter().unzip()
}

#[derive(Clone, Copy, Eq, PartialEq)]
enum Read {
    Task,
    Trust,
    Report,
}

struct Page {
    keys: Vec<String>,
    continuation: Option<String>,
    cursor: Option<Seq>,
}

fn page(
    path: &Path,
    kind: Read,
    after: Option<&str>,
    budget: FactReadBudget,
) -> Result<Page, String> {
    // Drop the snapshot after every page. Only the host key and witness survive.
    let reader = JournalReader::open(path).unwrap();
    reader
        .read(|read| {
            Ok(match kind {
                Read::Task => {
                    let p =
                        read.task_head_page(after.map(|k| k.parse().unwrap()).as_ref(), budget)?;
                    Page {
                        keys: p
                            .rows
                            .iter()
                            .map(|h| h.statement().body().born.to_string())
                            .collect(),
                        continuation: p.continuation.map(|k| k.to_string()),
                        cursor: p.witness.cursor,
                    }
                }
                Read::Trust => {
                    let p =
                        read.trust_head_page(after.map(|k| k.parse().unwrap()).as_ref(), budget)?;
                    Page {
                        keys: p.rows.iter().map(|h| h.body().digest.to_string()).collect(),
                        continuation: p.continuation.map(|k| k.to_string()),
                        cursor: p.witness.cursor,
                    }
                }
                Read::Report => {
                    let p = read
                        .trust_report_head_page(after.map(|k| k.parse().unwrap()).as_ref(), budget)?
                        .unwrap();
                    Page {
                        keys: p.rows.iter().map(|h| h.body().digest.to_string()).collect(),
                        continuation: p.next.map(|h| h.body().digest.to_string()),
                        cursor: p.witness.cursor,
                    }
                }
            })
        })
        .map_err(|error| error.to_string())
}

#[derive(Debug, Default)]
struct Bill {
    probes: usize,
    lengths: usize,
    decodes: usize,
    bytes: usize,
}

fn pages(
    path: &Path,
    kind: Read,
    keys: &[String],
    widths: &[usize],
    rows: usize,
    bytes: usize,
    bill: &mut Bill,
) {
    let budget = FactReadBudget::new(rows, bytes).unwrap();
    let mut after = None;
    let mut start = 0;
    loop {
        let page = page(path, kind, after.as_deref(), budget);
        let t = drain();
        bill.probes += t.keys.len();
        bill.lengths += t.measured.len();
        bill.decodes += t.decoded.len();
        bill.bytes += t.charged.iter().sum::<usize>();
        // A report pays for one additional head, or refuses the whole frontier.
        let report = kind == Read::Report;
        let max = keys.len().min(start + rows + usize::from(report));
        let decoded = (start..=max)
            .rev()
            .find(|&n| widths[start..n].iter().sum::<usize>() <= bytes)
            .unwrap();
        let shown = decoded.min(start + rows);
        let probed = (shown + 1).min(keys.len());
        let measured = probed.min(max);
        assert_eq!(t.keys, keys[start..probed]);
        assert_eq!(t.measured, keys[start..measured]);
        assert_eq!(t.charged, widths[start..decoded]);
        let heads = if kind == Read::Task { 3 } else { 1 };
        assert!(
            t.decoded.iter().eq(keys[start..decoded]
                .iter()
                .flat_map(|k| std::iter::repeat_n(k, heads)))
        );
        if decoded == start || (report && decoded < max) {
            let error = page.err().unwrap();
            let detail = if report {
                format!("trust report frontier exceeds this call's {bytes}-byte decoded budget")
            } else {
                let what = if kind == Read::Task {
                    "task head stamp"
                } else {
                    "trust head key"
                };
                format!(
                    "{what} {:?} has {} body bytes, exceeding this call's {bytes}-byte decoded budget",
                    keys[start], widths[start]
                )
            };
            assert!(error.contains(&detail), "{error}");
            break;
        }
        let p = page.unwrap();
        assert_eq!(p.cursor, Some(seq(2)));
        assert_eq!(p.keys, keys[start..shown]);
        if shown == keys.len() {
            assert_eq!(p.continuation, None);
            break;
        }
        let last = p.keys.last().unwrap();
        assert_eq!(
            p.continuation.as_ref(),
            Some(if report { &keys[shown] } else { last })
        );
        after = if report {
            Some(last.clone())
        } else {
            p.continuation
        };
        start = shown;
    }
}

fn resized_journal_cutoff(path: &Path, kind: Read, keys: &[String], widths: &[usize]) {
    let [first, second, last] = widths else {
        panic!("expected three ordered bundles");
    };
    let heads = if kind == Read::Task { 3 } else { 1 };
    let mut after = None;
    for (i, bytes) in [*first, first + second, *last].into_iter().enumerate() {
        if i == 2 {
            let bytes = (*last).min(first + second) - 1;
            let narrow = FactReadBudget::new(1, bytes).unwrap();
            let error = page(path, kind, after.as_deref(), narrow).err().unwrap();
            assert!(error.contains(&format!(
                "{:?} has {last} body bytes, exceeding this call's {bytes}-byte decoded budget",
                keys[i]
            )));
            let t = drain();
            assert_eq!(t.keys, keys[i..i + 1]);
            assert_eq!(t.measured, keys[i..i + 1]);
            assert!(t.decoded.is_empty() && t.charged.is_empty());
        }

        let next = page(
            path,
            kind,
            after.as_deref(),
            FactReadBudget::new(1, bytes).unwrap(),
        )
        .unwrap();
        assert_eq!(next.keys, keys[i..i + 1]);
        assert_eq!(next.cursor, Some(seq(2)));
        assert_eq!(next.continuation.as_ref(), (i < 2).then_some(&keys[i]));
        let t = drain();
        assert_eq!(t.keys, keys[i..(i + 2).min(keys.len())]);
        assert_eq!(t.measured, keys[i..i + 1]);
        assert!(t.decoded.iter().eq(std::iter::repeat_n(&keys[i], heads)));
        assert_eq!(t.charged, widths[i..i + 1]);
        after = next.continuation;
    }
}

fn corrupt(path: &Path, kind: Read, keys: &[String]) {
    let task = kind == Read::Task;
    let (table, field, path_in_body) = if task {
        ("task_heads", "stamp", "$.title")
    } else {
        ("trust_heads", "digest", "$.digest")
    };
    let db = Journal::open(path).unwrap();
    db.connection
        .execute(
            &format!(
                "UPDATE {table} SET body = CAST(json_set(CAST(body AS TEXT), ?2, 0) AS BLOB)
                 WHERE {field} = ?1"
            ),
            [keys[1].as_str(), path_in_body],
        )
        .unwrap();
    drop(db);
    let first = page(path, kind, None, fact_budget(1)).unwrap();
    assert_eq!(first.keys, keys[..1]);
    let t = drain();
    assert_eq!(t.keys, keys[..2]);
    assert_eq!(t.measured, keys[..1]);
    assert!(!t.decoded.contains(&keys[1]));
    let error = page(path, kind, first.continuation.as_deref(), fact_budget(1))
        .err()
        .unwrap();
    assert!(error.contains(&keys[1]) && error.contains(table), "{error}");
    assert_eq!(drain().decoded, keys[1..2]);
    if !task {
        let error = page(path, Read::Report, None, fact_budget(1))
            .err()
            .unwrap();
        assert!(error.contains(&keys[1]), "{error}");
        assert_eq!(drain().decoded, keys[..2]);
    }
}

#[test]
fn journal_cutoff() {
    assert!(FactReadBudget::new(0, 1).is_err());
    assert!(FactReadBudget::new(1, 0).is_err());
    let scratch = Scratch::new();
    let path = scratch.path().join("heads.sqlite3");
    let db = fixture(&path);
    let (tasks, task_widths) = inventory(&db, true);
    let (trust, trust_widths) = inventory(&db, false);
    drop(db);
    drain();
    let mut bill = Bill::default();
    for (kind, keys, widths) in [
        (Read::Task, &tasks, &task_widths),
        (Read::Trust, &trust, &trust_widths),
        (Read::Report, &trust, &trust_widths),
    ] {
        for rows in 1..=keys.len() + 1 {
            for bytes in [
                widths[0] - 1,
                widths[0],
                widths[0] + widths[1] - 1,
                widths[0] + widths[1],
                widths.iter().sum(),
                widths[0],
            ] {
                pages(&path, kind, keys, widths, rows, bytes, &mut bill);
            }
        }
    }
    println!("bill: journal {bill:?}");
    resized_journal_cutoff(&path, Read::Task, &tasks, &task_widths);
    resized_journal_cutoff(&path, Read::Trust, &trust, &trust_widths);
    let unknown = digest("f");
    assert!(
        JournalReader::open(&path)
            .unwrap()
            .read(|r| r.trust_report_head_page(Some(&unknown), fact_budget(1)))
            .unwrap()
            .is_none()
    );
    let before = page(&path, Read::Trust, None, fact_budget(1)).unwrap();
    let db = Journal::open(&path).unwrap();
    extend_thread(&db, 3, FactKind::JournalBacked, text_body("new".into()));
    advance_cursor(&db, 3);
    drop(db);
    let after = page(
        &path,
        Read::Trust,
        before.continuation.as_deref(),
        fact_budget(1),
    )
    .unwrap();
    assert_eq!((before.cursor, after.cursor), (Some(seq(2)), Some(seq(3))));
    drain();
    corrupt(&path, Read::Task, &tasks);
    corrupt(&path, Read::Trust, &trust);
}
