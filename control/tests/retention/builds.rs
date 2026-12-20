use crate::{
    build_new as new, build_old as old,
    policy::{SEARCH, priced},
};
use morph_control::retention::{Entry, Release};
use std::{
    cell::RefCell,
    fs, io,
    os::unix::fs::MetadataExt as _,
    path::{Path, PathBuf},
    process::Command,
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};

const LOCK: &str = ".cargo-lock";
const DATA: &str = "deps/artefact.rlib";
const BLOCK: usize = 4096;

#[derive(Debug, Eq, PartialEq)]
struct Mark {
    path: PathBuf,
    object: (u64, u64),
    change: (i64, i64),
    bytes: u64,
}

fn visit(path: &Path, marks: &mut Vec<Mark>) -> io::Result<()> {
    let meta = fs::symlink_metadata(path)?;
    if !meta.is_dir() && meta.nlink() > 1 {
        return Err(io::Error::other(
            "shared object: no independent release estimate",
        ));
    }
    marks.push(Mark {
        path: path.into(),
        object: (meta.dev(), meta.ino()),
        change: (meta.ctime(), meta.ctime_nsec()),
        bytes: meta.len(),
    });
    if meta.is_dir() {
        for child in fs::read_dir(path)? {
            visit(&child?.path(), marks)?;
        }
    }
    Ok(())
}

fn stamp(path: &Path) -> io::Result<Vec<Mark>> {
    let mut marks = Vec::new();
    visit(path, &mut marks)?;
    marks.sort_by(|a, b| a.path.cmp(&b.path));
    Ok(marks)
}

struct Plan {
    target: PathBuf,
    bound: u64,
    inventory: Vec<Mark>,
    victims: Vec<(PathBuf, Vec<Mark>)>,
}

thread_local! {
    // Only a fixture observation hook. The pinned exclusive lease and per-unit
    // locks still govern the real pass and its freshly measured footprint.
    static PLAN: RefCell<Option<Plan>> = const { RefCell::new(None) };
    // Simulate a refusal at the boundary under a victim's actual locks.
    static REFUSE: RefCell<Option<PathBuf>> = const { RefCell::new(None) };
}

fn get_plan<T>(f: impl FnOnce(&Plan) -> io::Result<T>) -> io::Result<T> {
    PLAN.with_borrow(|plan| {
        f(plan
            .as_ref()
            .ok_or_else(|| io::Error::other("no plan for this store"))?)
    })
}

impl Plan {
    fn observe(
        footprint: &new::Footprint,
        prices: &[(&str, Option<u64>)],
        now: SystemTime,
    ) -> io::Result<Self> {
        let inventory = stamp(&footprint.target)?;
        let mut units: Vec<_> = footprint.units.iter().collect();
        units.sort_by(|a, b| a.path.cmp(&b.path));
        let mut items = Vec::new();
        let recent = now.checked_sub(new::RECENT_USE).unwrap_or(UNIX_EPOCH);
        for unit in &units {
            if units
                .iter()
                .any(|other| other.path != unit.path && other.path.starts_with(&unit.path))
            {
                return Err(io::Error::other("profile and cache share recovery work"));
            }
            let name = unit.path.file_name().unwrap().to_str().unwrap();
            let time = unit.last_use;
            let saved = prices
                .iter()
                .find(|(key, _)| *key == name)
                .and_then(|(_, value)| *value);
            let lock = fs::File::open(unit.path.join(LOCK))?;
            let busy = match lock.try_lock() {
                Ok(()) => {
                    lock.unlock()?;
                    false
                }
                Err(fs::TryLockError::WouldBlock) => true,
                Err(fs::TryLockError::Error(error)) => return Err(error),
            };
            let release = match saved {
                Some(loss) if time < recent && !busy => Release::Priced { loss, movement: 1 },
                _ => Release::Hold,
            };
            items.push(Entry {
                bytes: unit.bytes.try_into().ok(),
                release,
            });
        }
        let base = usize::try_from(footprint.unowned_bytes).map_err(io::Error::other)?;
        let cap = usize::try_from(footprint.bound).map_err(io::Error::other)?;
        let plan = priced(&items, cap, base, SEARCH)
            .map_err(|error| io::Error::other(format!("unfunded choice: {error:?}")))?;
        let victims = units
            .iter()
            .enumerate()
            .filter(|(i, _)| !plan.keep.at(*i))
            .map(|(_, unit)| Ok((unit.path.clone(), stamp(&unit.path)?)))
            .collect::<io::Result<_>>()?;
        plan.report("build choice", items.len());
        println!("build inventory: {} filesystem marks", inventory.len());
        Ok(Self {
            target: footprint.target.clone(),
            bound: footprint.bound,
            inventory,
            victims,
        })
    }
}

pub(super) fn offer(footprint: &new::Footprint, _: SystemTime) -> io::Result<Vec<&new::Unit>> {
    if footprint.bytes <= footprint.bound {
        return Ok(Vec::new());
    }
    get_plan(|plan| {
        if plan.target != footprint.target
            || plan.bound != footprint.bound
            || stamp(&plan.target)? != plan.inventory
        {
            return Err(io::Error::other(
                "inventory moved since the retention choice",
            ));
        }
        plan.victims
            .iter()
            .map(|(path, _)| {
                footprint
                    .units
                    .iter()
                    .find(|unit| unit.path == *path)
                    .ok_or_else(|| io::Error::other("planned unit disappeared"))
            })
            .collect()
    })
}

pub(super) fn revalidate(unit: &new::Unit) -> io::Result<()> {
    // Called under the consumer's acquired unit locks, immediately before its
    // clear/fingerprint code. A changed plan never spends expected release.
    if REFUSE.with_borrow(|path| path.as_ref() == Some(&unit.path)) {
        return Err(io::Error::other("fixture refused this locked victim"));
    }
    get_plan(|plan| {
        let (_, original) = plan
            .victims
            .iter()
            .find(|(path, _)| *path == unit.path)
            .unwrap();
        if stamp(&unit.path)? != *original {
            return Err(io::Error::other("unit refilled"));
        }
        Ok(())
    })
}

fn profile(path: &Path, blocks: usize) {
    fs::create_dir_all(path.join("deps")).unwrap();
    fs::write(path.join(LOCK), b"").unwrap();
    fs::write(path.join(DATA), vec![7; blocks * BLOCK]).unwrap();
}

fn recent_and_busy(path: &Path, now: SystemTime) {
    let target = path.join("protected");
    let profile_path = target.join("debug");
    profile(&profile_path, 3);
    let actual_now = SystemTime::now();
    let bound = new::measure(&target, 0).unwrap().unowned_bytes;
    let inventory = new::measure(&target, bound).unwrap();
    let prices = [("debug", Some(3))];
    let fresh = old::reclaim(&old::measure(&target, bound).unwrap(), actual_now).unwrap();
    assert_eq!(fresh.recent, [profile_path.clone()]);
    assert!(Plan::observe(&inventory, &prices, actual_now).is_err());
    let locked = fs::File::open(profile_path.join(LOCK)).unwrap();
    locked.lock().unwrap();
    let busy = old::reclaim(&old::measure(&target, bound).unwrap(), now).unwrap();
    assert_eq!(busy.busy, [profile_path.clone()]);
    assert!(profile_path.join(DATA).is_file());
    assert!(Plan::observe(&inventory, &prices, now).is_err());
    locked.unlock().unwrap();
    let eligible = Plan::observe(&inventory, &prices, now).unwrap();
    assert_eq!(eligible.victims.len(), 1);
    assert_eq!(eligible.victims[0].0, profile_path);
    let refilled = path.join("refilled");
    fs::create_dir(&refilled).unwrap();
    fs::write(refilled.join(LOCK), b"writer").unwrap();
    new::remove_refilled(&refilled).unwrap();
    assert!(refilled.join(LOCK).is_file());
}

fn shared_and_stale(path: &Path, now: SystemTime) {
    let target = path.join("stale");
    for key in ["a", "b"] {
        profile(&target.join(key), 3);
    }
    let total = new::measure(&target, 0).unwrap();
    let bound = total.bytes - total.units.iter().map(|u| u.bytes).min().unwrap();
    let prices = [("a", Some(8)), ("b", Some(1))];
    let plan = Plan::observe(&new::measure(&target, bound).unwrap(), &prices, now).unwrap();
    assert_eq!(plan.victims.len(), 1);
    assert_eq!(plan.victims[0].0, target.join("b"));
    PLAN.set(Some(plan));
    fs::rename(target.join("b").join(DATA), target.join("b/deps/old.rlib")).unwrap();
    fs::write(target.join("b").join(DATA), b"refilled").unwrap();
    let (_lease, pass) =
        new::OutputLease::enter(&path.join("stale-locks"), &target, bound, now).unwrap();
    assert!(matches!(pass, new::Pass::Ran(Err(_))));
    assert_eq!(fs::read(target.join("b").join(DATA)).unwrap(), b"refilled");
    assert!(target.join("a").join(DATA).is_file());
    PLAN.set(None);
    drop(_lease);
    // Restart from the remeasured inventory, not the saved deletion plan.
    let now = now + new::RECLAIM_INTERVAL;
    let plan = Plan::observe(&new::measure(&target, bound).unwrap(), &prices, now).unwrap();
    PLAN.set(Some(plan));
    let (lease, pass) =
        new::OutputLease::enter(&path.join("stale-locks"), &target, bound, now).unwrap();
    assert!(matches!(pass, new::Pass::Ran(Ok(_))));
    drop(lease);
    PLAN.set(None);
    assert!(target.join("a").join(DATA).is_file());
    assert!(!target.join("b").join(DATA).exists());
    let link = path.join("external.rlib");
    fs::hard_link(target.join("a").join(DATA), &link).unwrap();
    assert!(Plan::observe(&new::measure(&target, bound).unwrap(), &prices, now).is_err());
    fs::remove_file(link).unwrap();
    let nested = target.join("a/incremental/cache");
    fs::create_dir_all(&nested).unwrap();
    fs::write(nested.join("dep-graph.bin"), b"nested").unwrap();
    assert!(Plan::observe(&new::measure(&target, bound).unwrap(), &prices, now).is_err());
}

fn partial_and_restart(root: &Path, now: SystemTime) {
    let target = root.join("partial");
    let locks = root.join("partial-locks");
    let mut names = Vec::new();
    for i in 0..80 {
        let key = format!("unit-{i:02}");
        profile(&target.join(&key), usize::from(i < 2));
        names.push(key);
    }
    // The generated unit tree accounts for all 80 profiles but only two are
    // priced. Empty evidence files may still have filesystem accounting.
    let prices = [(names[0].as_str(), Some(1)), (names[1].as_str(), Some(2))];
    let before = new::measure(&target, 0).unwrap();
    assert_eq!(before.units.len(), 80);
    let first = target.join(&names[0]);
    let second = target.join(&names[1]);
    let units = before
        .units
        .iter()
        .filter(|u| u.path == first || u.path == second);
    let bound = before.bytes - units.map(|u| u.bytes).sum::<u64>();
    let plan = Plan::observe(&new::measure(&target, bound).unwrap(), &prices, now).unwrap();
    assert_eq!(plan.victims.len(), 2);
    PLAN.set(Some(plan));
    REFUSE.set(Some(second.clone()));
    let (lease, partial) = new::OutputLease::enter(&locks, &target, bound, now).unwrap();
    assert!(matches!(partial, new::Pass::Ran(Err(_))));
    assert!(!first.join(DATA).exists());
    assert!(second.join(DATA).exists());
    drop(lease);
    REFUSE.set(None);
    PLAN.set(None);
    let measured = new::measure(&target, bound).unwrap();
    assert!(measured.bytes < before.bytes && measured.bytes > bound);
    println!(
        "partial build: accounted before {}, after {}, bound {bound}; no physical release receipt",
        before.bytes, measured.bytes
    );
    let now = now + new::RECLAIM_INTERVAL;
    let plan = Plan::observe(&measured, &prices, now).unwrap();
    assert_eq!(plan.victims.len(), 1);
    assert_eq!(plan.victims[0].0, second);
    PLAN.set(Some(plan));
    let (_, pass) = new::OutputLease::enter(&locks, &target, bound, now).unwrap();
    let new::Pass::Ran(Ok(report)) = pass else {
        panic!("{pass:?}")
    };
    assert_eq!(report.removed.len(), 1);
    assert!(!second.join(DATA).exists());
    PLAN.set(None);
}

fn rebuild(root: &Path, output: &Path) -> Duration {
    let source = root.join("recipe.rs");
    fs::write(&source, "pub fn next(x: u32) -> u32 { x + 1 }\n").unwrap();
    fs::create_dir_all(output.parent().unwrap()).unwrap();
    let start = Instant::now();
    let process = Command::new("rustc")
        .args(["--crate-type=rlib", "--crate-name=recovery_recipe", "-o"])
        .arg(output)
        .arg(source)
        .output()
        .unwrap();
    assert!(
        process.status.success(),
        "{}",
        String::from_utf8_lossy(&process.stderr)
    );
    assert!(fs::metadata(output).unwrap().len() > 0);
    start.elapsed()
}

fn workload(root: &Path, ranked: bool, now: SystemTime) -> usize {
    let dir = root.join(if ranked {
        "price-build"
    } else {
        "original-build"
    });
    let target = dir.join("target");
    profile(&target.join("a-used"), 3);
    let seen = rebuild(root, &target.join("a-used").join(DATA));
    profile(&target.join("b-unused"), 3);
    // Equalize measured size without replacing the compiled artefact. The
    // prior observation is one actual rebuild of `used`; the other unit has
    // an explicitly free fixture surrogate, not an inferred zero-demand job.
    let size = fs::metadata(target.join("a-used").join(DATA))
        .unwrap()
        .len() as usize;
    fs::write(target.join("b-unused").join(DATA), vec![7; size]).unwrap();
    let inventory_started = Instant::now();
    let old_snapshot = old::measure(&target, 0).unwrap();
    let bound = old_snapshot.bytes - old_snapshot.units.iter().map(|u| u.bytes).min().unwrap();
    let locks = dir.join("locks");
    let report = if ranked {
        let fp = new::measure(&target, bound).unwrap();
        let estimate = seen.as_micros().try_into().unwrap();
        PLAN.set(Some(
            Plan::observe(
                &fp,
                &[("a-used", Some(estimate)), ("b-unused", Some(0))],
                now,
            )
            .unwrap(),
        ));
        let (lease, pass) = new::OutputLease::enter(&locks, &target, bound, now).unwrap();
        assert!(matches!(
            lease.complete(&target, bound, now).unwrap(),
            new::Pass::NotDue
        ));
        let new::Pass::Ran(Ok(report)) = pass else {
            panic!("{pass:?}")
        };
        PLAN.set(None);
        (
            report.removed.len(),
            report.before,
            report.after,
            report.elapsed,
        )
    } else {
        let (_lease, pass) = old::OutputLease::enter(&locks, &target, bound, now).unwrap();
        let old::Pass::Ran(Ok(report)) = pass else {
            panic!("{pass:?}")
        };
        (
            report.removed.len(),
            report.before,
            report.after,
            report.elapsed,
        )
    };
    let used = target.join("a-used").join(DATA);
    let after = old::measure(&target, bound).unwrap();
    let inventory_elapsed = inventory_started.elapsed();
    let rebuild_time = (!used.is_file()).then(|| rebuild(root, &used));
    println!(
        "build {ranked}: evictions {} inventoried {} remaining estimate {} remeasured {} scan+pass {:?} pass {:?} known rebuild {:?} rerequest {:?}",
        report.0, report.1, report.2, after.bytes, inventory_elapsed, report.3, seen, rebuild_time
    );
    assert_eq!(report.0, 1);
    assert!(
        target.join("a-used").join(LOCK).is_file() && target.join("b-unused").join(LOCK).is_file()
    );
    usize::from(rebuild_time.is_some())
}

pub(super) fn run(root: &Path) {
    let now = SystemTime::now() + new::RECENT_USE * 2;
    recent_and_busy(root, now);
    shared_and_stale(root, now);
    partial_and_restart(root, now);
    assert_eq!(
        (workload(root, false, now), workload(root, true, now)),
        (1, 0)
    );
}
