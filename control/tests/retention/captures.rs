use crate::{
    capture_new, capture_old,
    policy::{Kept, SEARCH, priced},
};
use morph_control::retention::{Entry, Refusal, Release};
use std::{
    cell::Cell,
    fs,
    os::unix::fs::MetadataExt,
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
    budget: usize,
    // Publication returns the complete capture even if planning fails.
    decision: Cell<Option<Result<(), Refusal>>>,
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

type Fingerprint = (u64, u64, i64, i64);

fn identity(meta: &fs::Metadata) -> Fingerprint {
    (meta.dev(), meta.ino(), meta.ctime(), meta.ctime_nsec())
}

pub(super) fn prune(
    inventory: Vec<(SystemTime, PathBuf, u64)>,
    keep: &Path,
    now: SystemTime,
    max_age: Duration,
    limit: u64,
    policy: &Policy<'_>,
) {
    let mut rows = Vec::new();
    for (modified, path, size) in inventory {
        let Ok(meta) = fs::symlink_metadata(&path) else {
            return;
        };
        if !meta.is_file() || meta.len() != size || meta.modified().ok() != Some(modified) {
            return;
        }
        let release = if meta.nlink() != 1 {
            Release::Coupled
        } else if path == keep {
            Release::Hold
        } else if size == 0 || now.duration_since(modified).is_ok_and(|age| age > max_age) {
            // Same hard cleanup, under the publisher's directory lock.
            if fs::remove_file(&path).is_ok() {
                continue;
            }
            Release::Hold
        } else {
            match policy.reading(&path).and_then(|reading| reading.saved) {
                Some(loss) => Release::Priced {
                    loss,
                    movement: REMOVAL,
                },
                None => Release::Hold,
            }
        };
        rows.push((
            modified,
            path,
            identity(&meta),
            Entry {
                bytes: size.try_into().ok(),
                release,
            },
        ));
    }
    rows.sort_by(|a, b| a.1.cmp(&b.1));
    let Ok(cap) = usize::try_from(limit) else {
        return;
    };
    if !matches!(policy.rule, Rule::Priced) && rows.iter().any(|row| row.3.bytes.is_none()) {
        return;
    }
    let kept = match policy.rule {
        Rule::Priced => {
            let items: Vec<_> = rows.iter().map(|row| row.3).collect();
            match priced(&items, cap, 0, policy.budget) {
                Ok(plan) => {
                    policy.decision.set(Some(Ok(())));
                    plan.report("capture choice", rows.len());
                    plan.keep
                }
                Err(reason) => {
                    policy.decision.set(Some(Err(reason)));
                    println!("capture choice refused: {reason:?}");
                    return;
                }
            }
        }
        Rule::All => return,
        Rule::Recency | Rule::Largest => rank(&rows, policy, cap),
        Rule::Original => unreachable!(),
    };
    for (i, (_, path, stamp, _)) in rows.into_iter().enumerate() {
        if kept.at(i) {
            continue;
        }
        // For the disposable publisher, all writers share its directory lock.
        // Stop on a changed or refused victim: the next pass scans afresh.
        if !fs::symlink_metadata(&path).is_ok_and(|m| identity(&m) == stamp && m.nlink() == 1)
            || fs::remove_file(path).is_err()
        {
            break;
        }
    }
}

fn rank(
    rows: &[(SystemTime, PathBuf, Fingerprint, Entry)],
    policy: &Policy<'_>,
    cap: usize,
) -> Kept {
    let mut indices: Vec<_> = (0..rows.len()).collect();
    indices.sort_by_key(|&i| {
        let (at, path, _, entry) = &rows[i];
        match policy.rule {
            Rule::Largest => (usize::MAX - entry.bytes.unwrap(), *at, i),
            _ => (
                policy.reading(path).map_or(0, |reading| reading.last),
                *at,
                i,
            ),
        }
    });
    let mut bytes = rows
        .iter()
        .map(|row| row.3.bytes.unwrap() as u128)
        .sum::<u128>();
    let mut kept = vec![true; rows.len()];
    for i in indices {
        if bytes <= cap as u128 {
            break;
        }
        if matches!(rows[i].3.release, Release::Priced { .. }) {
            kept[i] = false;
            bytes -= rows[i].3.bytes.unwrap() as u128;
        }
    }
    Kept::Flags(kept)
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
        budget: SEARCH,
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
        assert_eq!(
            policy.decision.take(),
            Some(Err(Refusal::MandatoryExcess(1)))
        );
    }
    publish(&dir, b"", 0, &policy);
    if matches!(rule, Rule::Priced) {
        // The refreshed predecessor has no observation, so stays protected.
        assert_eq!(
            policy.decision.take(),
            Some(Err(Refusal::MandatoryExcess(5)))
        );
        assert_eq!(fs::read(&keep).unwrap(), b"exact");

        // The old five-entry table refused this even when all fit.
        for i in 0..80 {
            log(&dir, &format!("held-{i:02}"), b"x", now);
        }
        publish(&dir, b"next", 90, &policy);
        assert_eq!(policy.decision.take(), Some(Ok(())));
        assert_eq!(fs::read_dir(&dir).unwrap().count(), 82);

        // One byte too many for the cap after the floor, but search is refused
        // by the budget. The entire current capture is still published.
        let no_work = Policy {
            budget: 0,
            observed: &[
                Reading {
                    key: "held-00",
                    saved: Some(1),
                    last: 1,
                },
                Reading {
                    key: "held-01",
                    saved: Some(2),
                    last: 2,
                },
            ],
            ..policy
        };
        publish(&dir, b"next", 88, &no_work);
        assert_eq!(no_work.decision.take(), Some(Err(Refusal::Work(0))));
        assert_eq!(fs::read_dir(&dir).unwrap().count(), 82);
        let retry = Policy {
            budget: SEARCH,
            ..no_work
        };
        publish(&dir, b"next", 88, &retry);
        assert_eq!(retry.decision.take(), Some(Ok(())));
        assert!(!dir.join("held-00.log").exists());
        assert!(dir.join("held-01.log").exists());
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
        budget: SEARCH,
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
    let remaining = fs::read_dir(&dir)
        .unwrap()
        .collect::<Result<Vec<_>, _>>()
        .unwrap();
    let rest = remaining
        .iter()
        .map(|file| file.metadata().unwrap().len() as usize)
        .sum();
    println!(
        "capture {scene} {rule:?}: read {hits}/{}; cap {cap}, logical {rest}, peak {peak}, removed {} bytes in {} files, unavailable {}",
        held.len(),
        peak - rest,
        samples.len() + 1 - remaining.len(),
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
