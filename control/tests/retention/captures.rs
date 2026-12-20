use crate::{
    capture_new, capture_old,
    policy::{Item, exhaustive, priced},
};
use morph_control::plan::Error;
use std::{
    cell::Cell,
    fs,
    path::{Path, PathBuf},
    time::{Duration, SystemTime, UNIX_EPOCH},
};

const MAX_AGE: Duration = Duration::from_secs(10);
const REMOVAL: u64 = 1;
fn fixture_now() -> SystemTime {
    UNIX_EPOCH + Duration::from_secs(100)
}

#[derive(Clone, Copy, Debug)]
pub(super) enum Rule {
    Original,
    All,
    Recency,
    Largest,
    Priced,
}

pub(super) struct Policy<'a> {
    rule: Rule,
    /// Availability and avoided reread loss, frozen before held-out requests.
    observed: &'a [Reading<'a>],
    // Publication returns the complete capture even if planning fails.
    decision: Cell<Option<Result<(), Error>>>,
}

struct Reading<'a> {
    key: &'a str,
    saved: Option<u64>,
    last: usize,
}

impl Policy<'_> {
    fn reading(&self, path: &Path) -> Option<&Reading<'_>> {
        self.observed
            .iter()
            .find(|reading| reading.key == name(path))
    }
}

fn name(path: &Path) -> &str {
    path.file_stem().unwrap().to_str().unwrap()
}

pub(super) fn prune(
    inventory: Vec<(SystemTime, PathBuf, u64)>,
    keep: &Path,
    now: SystemTime,
    max_age: Duration,
    limit: u64,
    policy: &Policy<'_>,
) {
    let mut base = 0;
    let mut optional = Vec::new();
    for (modified, path, size) in inventory {
        let bytes = usize::try_from(size).unwrap();
        if path == keep {
            base += bytes;
        } else if size == 0 || now.duration_since(modified).is_ok_and(|age| age > max_age) {
            // Same hard cleanup as the original, inside its publication lock.
            if fs::remove_file(path).is_err() {
                base += bytes;
            }
        } else {
            let saved = policy.reading(&path).and_then(|reading| reading.saved);
            optional.push((
                modified,
                path,
                Item {
                    bytes,
                    saved,
                    movement: REMOVAL,
                    protected: false,
                    domains: 0,
                },
            ));
        }
    }
    optional.sort_by(|a, b| a.1.cmp(&b.1)); // stable file identities for ties
    let items: Vec<_> = optional.iter().map(|(_, _, item)| *item).collect();
    let cap = limit.try_into().unwrap();
    // Current output is complete even when nothing can make the cap hold. The
    // advisory preference declines; the mandatory age cleanup already ran.
    let kept = match policy.rule {
        Rule::Priced => {
            let choice = priced(&items, cap, base);
            policy.decision.set(Some(choice.map(|_| ())));
            let plan = match choice {
                Ok(plan) => plan,
                Err(Error::Overcommitted(bytes)) => {
                    println!("capture_choice protected excess {bytes} bytes");
                    return;
                }
                Err(reason) => {
                    println!("capture_choice refused: {reason:?}");
                    return;
                }
            };
            assert_eq!(Some(plan.keep), exhaustive(&items, cap, base));
            println!(
                "capture_choice {} items {} rows {} table bytes",
                items.len(),
                plan.rows,
                plan.table_bytes
            );
            plan.keep
        }
        Rule::All => return,
        Rule::Recency | Rule::Largest => {
            let mut indices: Vec<_> = (0..items.len()).collect();
            indices.sort_by_key(|&i| {
                let (at, path, entry) = &optional[i];
                let size = match policy.rule {
                    Rule::Largest => usize::MAX - entry.bytes,
                    _ => 0,
                };
                let last = if matches!(policy.rule, Rule::Recency) {
                    policy.reading(path).map_or(0, |reading| reading.last)
                } else {
                    0
                };
                (size, last, *at, i)
            });
            let mut bytes = items.iter().map(|item| item.bytes).sum::<usize>() + base;
            let mut kept = (1 << items.len()) - 1;
            for i in indices {
                if bytes <= cap {
                    break;
                }
                if items[i].saved.is_some() {
                    kept &= !(1 << i);
                    bytes -= items[i].bytes;
                }
            }
            kept
        }
        Rule::Original => unreachable!(),
    };
    for (i, (modified, path, item)) in optional.into_iter().enumerate() {
        // The directory lock excludes other publishers. Confirm even this
        // inventory row is still current immediately before applying it.
        if kept & (1 << i) == 0
            && let Ok(meta) = fs::symlink_metadata(&path)
            && meta.is_file()
            && meta.len() == item.bytes as u64
            && meta.modified().is_ok_and(|at| at == modified)
        {
            let _ = fs::remove_file(path);
        }
    }
}

fn log(dir: &Path, key: &str, bytes: &[u8], modified: SystemTime) -> PathBuf {
    let path = dir.join(format!("{key}.log"));
    fs::write(&path, bytes).unwrap();
    fs::File::open(&path)
        .unwrap()
        .set_modified(modified)
        .unwrap();
    path
}

fn publish(dir: &Path, current: &[u8], cap: u64, policy: &Policy<'_>) {
    let now = fixture_now();
    let path = dir.join("current.log");
    let lock = dir.with_extension("lock");
    let write = || {
        let second = fs::File::open(&lock).unwrap();
        assert!(matches!(
            second.try_lock(),
            Err(fs::TryLockError::WouldBlock)
        ));
        fs::write(&path, current).unwrap();
        Ok((path.clone(), ()))
    };
    match policy.rule {
        Rule::Original => capture_old::publish_capture_to(
            &capture_old::Captures::scratch(dir.into()),
            now,
            MAX_AGE,
            cap,
            write,
        ),
        _ => capture_new::publish_capture_to(
            &capture_new::Captures::scratch(dir.into()),
            now,
            MAX_AGE,
            cap,
            policy,
            write,
        ),
    }
    .unwrap();
    assert_eq!(fs::read(path).unwrap(), current);
}

fn current_boundaries(root: &Path, rule: Rule) {
    let now = fixture_now();
    let dir = root.join(format!("boundary-{rule:?}"));
    fs::create_dir(&dir).unwrap();
    let keep = log(
        &dir,
        "refresh",
        b"exact",
        now - MAX_AGE - Duration::from_secs(1),
    );
    let debris = log(
        &dir,
        "expired",
        b"old",
        now - MAX_AGE - Duration::from_secs(1),
    );
    let empty = log(&dir, "empty", b"", now);
    let policy = Policy {
        rule,
        observed: &[],
        decision: Cell::new(None),
    };
    let refresh = || Ok((keep.clone(), ()));
    match rule {
        Rule::Original => capture_old::publish_capture_to(
            &capture_old::Captures::scratch(dir.clone()),
            now,
            MAX_AGE,
            4,
            refresh,
        ),
        _ => capture_new::publish_capture_to(
            &capture_new::Captures::scratch(dir.clone()),
            now,
            MAX_AGE,
            4,
            &policy,
            refresh,
        ),
    }
    .unwrap();
    assert!(!debris.exists() && !empty.exists());
    assert_eq!(fs::read(&keep).unwrap(), b"exact");
    assert!(fs::metadata(&keep).unwrap().modified().unwrap() >= now);
    if matches!(rule, Rule::Priced) {
        assert_eq!(policy.decision.take(), Some(Err(Error::Overcommitted(1))));
    }
    publish(&dir, b"", 0, &policy);
    if matches!(rule, Rule::Priced) {
        // The refreshed predecessor has no observation, so stays protected.
        assert_eq!(policy.decision.take(), Some(Err(Error::Overcommitted(5))));
        assert_eq!(fs::read(&keep).unwrap(), b"exact");

        // Plenty of bytes, but more identities than the trial can price.
        for key in ["a", "b", "c", "d", "e"] {
            log(&dir, key, b"x", now);
        }
        publish(&dir, b"next", 20, &policy);
        assert_eq!(policy.decision.take(), Some(Err(Error::TableFull)));
    }
}

fn workload(root: &Path, scene: &str, rule: Rule, held: &[&str], cap: u64) -> (usize, usize) {
    let now = fixture_now();
    let dir = root.join(format!("{scene}-{rule:?}"));
    fs::create_dir(&dir).unwrap();
    let other = root.join(format!("other-{scene}-{rule:?}"));
    fs::create_dir(&other).unwrap();
    log(&other, "unrelated", b"unchanged", now);
    let samples = [
        ("hot", b"hot!".as_slice()),
        ("large", b"size!!".as_slice()),
        ("cold", b"ok".as_slice()),
    ];
    for (i, (key, bytes)) in samples.iter().enumerate() {
        log(
            &dir,
            key,
            bytes,
            now - Duration::from_secs((samples.len() - i) as u64),
        );
    }
    // Score only actual prior reads. The sparse run withholds the cold
    // observation, so it has no learned price and is protected.
    let mut training = samples.map(|(key, _)| Reading {
        key,
        saved: None,
        last: 0,
    });
    for (index, key) in ["cold", "hot", "hot", "hot", "large"]
        .into_iter()
        .enumerate()
    {
        if scene == "sparse" && key == "cold" {
            continue;
        }
        let entry = training
            .iter_mut()
            .find(|reading| reading.key == key)
            .unwrap();
        let bytes = fs::read(dir.join(format!("{key}.log"))).unwrap();
        *entry.saved.get_or_insert(0) += bytes.len() as u64;
        entry.last = index + 1;
    }
    let policy = Policy {
        rule,
        observed: &training,
        decision: Cell::new(None),
    };
    let current = b"NOW";
    let peak = current.len() + samples.iter().map(|(_, bytes)| bytes.len()).sum::<usize>();
    publish(&dir, current, cap, &policy);
    if matches!(rule, Rule::Priced) {
        assert_eq!(policy.decision.take(), Some(Ok(())));
    }
    let mut hits = 0;
    for key in held {
        if let Ok(actual) = fs::read(dir.join(format!("{key}.log"))) {
            let (_, bytes) = samples.iter().find(|(k, _)| k == key).unwrap();
            assert_eq!(&actual, bytes);
            hits += 1;
        }
    }
    assert_eq!(fs::read(other.join("unrelated.log")).unwrap(), b"unchanged");
    let rest: usize = fs::read_dir(&dir)
        .unwrap()
        .map(|file| file.unwrap().metadata().unwrap().len() as usize)
        .sum();
    println!(
        "capture {scene} {rule:?}: read {hits}/{}; cap {cap}, logical {rest}, peak {peak}, removed {}, unavailable {}",
        held.len(),
        peak - rest,
        held.len() - hits
    );
    (hits, rest)
}

pub(super) fn run(root: &Path) {
    for rule in [Rule::Original, Rule::Priced] {
        current_boundaries(root, rule);
    }
    for (scene, held, cap) in [
        ("stable", ["hot", "hot"], 9),
        ("stable-room", ["hot", "hot"], 11),
        ("reversed", ["large", "large"], 11),
        ("reversed-room", ["large", "large"], 13),
        ("sparse", ["cold", "hot"], 9),
        ("all-fit", ["hot", "large"], 30),
    ] {
        let [old, all, recency, largest, candidate] = [
            Rule::Original,
            Rule::All,
            Rule::Recency,
            Rule::Largest,
            Rule::Priced,
        ]
        .map(|rule| workload(root, scene, rule, &held, cap));
        if scene == "stable" {
            assert_eq!((old.0, recency.0, largest.0, candidate.0), (0, 0, 2, 2));
        }
        if scene == "stable-room" {
            assert_eq!((candidate.0, old.0), (2, 0));
        }
        if scene == "reversed" {
            assert_eq!((candidate.0, old.0, recency.0), (0, 2, 2));
        }
        if scene == "reversed-room" {
            assert_eq!((candidate.0, candidate.1), (2, 13));
        }
        if scene == "sparse" {
            assert_eq!(candidate.0, 2);
        }
        if scene == "all-fit" {
            assert_eq!(candidate, all);
        }
    }
}
