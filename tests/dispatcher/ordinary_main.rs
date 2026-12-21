//! Compiled only inside the disposable ordinary consumer.
use cargo_budget::CargoBudget;
use policy_schedule::Outcome;
use std::{
    env, fs,
    path::{Path, PathBuf},
    process::Command,
    sync::atomic::{AtomicUsize, Ordering::SeqCst},
    time::{Instant, SystemTime, UNIX_EPOCH},
};
use worker_scheduler::WorkerScheduler;

#[cfg(feature = "import")]
mod ordinary_pool;

#[derive(Debug, Eq, PartialEq)]
struct ChangeGateError(usize);

impl ChangeGateError {
    fn protocol(_: &str, _: &str) -> Self {
        Self(usize::MAX)
    }
}

#[derive(Default)]
struct Meters {
    live: AtomicUsize,
    peak: AtomicUsize,
}

struct Workload<'a> {
    meter: Meters,
    path: Option<&'a Path>,
    capture: bool,
}

fn stamp() -> u128 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos()
}

fn rustc_child(path: &Path) {
    let mut argv = env::args_os().skip(1);
    let mut cmd = Command::new(argv.next().unwrap());
    cmd.args(argv).env_remove("CREW_RUSTC_TRACE");
    let start = stamp();
    let status = cmd.status().unwrap();
    let end = stamp();
    fs::File::create_new(path.join(format!("{start}-{}", std::process::id())))
        .and_then(|mut f| std::io::Write::write_all(&mut f, format!("{start} {end}").as_bytes()))
        .unwrap();
    if !status.success() {
        std::process::exit(status.code().unwrap_or(1));
    }
}

fn peak_children(path: &Path, count: usize) -> usize {
    let mut events = Vec::new();
    for id in 0..count {
        for file in fs::read_dir(path.join(format!("trace-{id}"))).unwrap() {
            let event = fs::read_to_string(file.unwrap().path()).unwrap();
            let (start, stop) = event.trim().split_once(' ').unwrap();
            events.push((start.parse::<u128>().unwrap(), 1_isize));
            events.push((stop.parse::<u128>().unwrap(), -1));
        }
    }
    events.sort_unstable();
    events
        .into_iter()
        .scan(0, |live, (_, delta)| {
            *live += delta;
            Some(*live)
        })
        .max()
        .unwrap_or(0) as usize
}

impl Workload<'_> {
    fn run(
        &self,
        scheduler: &WorkerScheduler,
        id: usize,
        jobs: usize,
        test_threads: Option<usize>,
    ) -> Result<usize, ChangeGateError> {
        let _permit = scheduler.acquire()?;
        let now = self.meter.live.fetch_add(1, SeqCst) + 1;
        self.meter.peak.fetch_max(now, SeqCst);
        if let Some(path) = self.path {
            let trace = path.join(format!("trace-{id}"));
            let mut child = Command::new(env::var_os("REPLAY_CARGO").unwrap());
            child
                .current_dir(path)
                .env("CARGO_TARGET_DIR", path.join(format!("target-{id}")))
                .env("RUSTC_WRAPPER", "")
                .arg(if test_threads.is_some() {
                    "test"
                } else {
                    "check"
                })
                .args(["--offline", "--jobs", &jobs.to_string()]);
            if self.capture {
                fs::create_dir(&trace).unwrap();
                child
                    .env("RUSTC_WRAPPER", env::current_exe().unwrap())
                    .env("CREW_RUSTC_TRACE", trace);
            }
            if let Some(threads) = test_threads {
                child.args(["--", "--test-threads", &threads.to_string()]);
            }
            let result = child.output().unwrap();
            assert!(
                result.status.success(),
                "{}",
                String::from_utf8_lossy(&result.stderr)
            );
        }
        self.meter.live.fetch_sub(1, SeqCst);
        Ok(id)
    }
}

fn phase_work(
    work: &Workload<'_>,
    scheduler: &WorkerScheduler,
    selection: &[usize],
    width: usize,
    jobs: impl Fn(usize) -> usize + Sync,
    threads: Option<usize>,
) -> Result<Vec<usize>, ChangeGateError> {
    policy_schedule::run(
        selection.iter().map(|&id| (id, id)).collect(),
        width,
        Ok,
        |id| work.run(scheduler, id, jobs(id), threads),
        |_, _, _| Ok(()),
    )
    .into_iter()
    .map(|entry| match entry.outcome {
        Outcome::Returned(result) => result,
        Outcome::Panicked => Err(ChangeGateError(entry.index)),
    })
    .collect()
}

fn assigned_budget() -> CargoBudget {
    #[cfg(feature = "import")]
    {
        use crate::permits::{Admit, Pool};
        use std::num::{NonZeroU64, NonZeroUsize};
        // A declared six-slot pool, two fenced to another owner until it drains.
        let mut pool = Pool::<6>::new(NonZeroU64::MIN, 6).unwrap();
        for id in 0..2 {
            pool.accept(pool.next_request(id).unwrap(), Admit::Reserve)
                .unwrap();
        }
        let proposed = CargoBudget::plan(pool.usage().window(), 4);
        assert_eq!(proposed, 4);
        CargoBudget::from_grant(NonZeroUsize::new(proposed).unwrap(), 3)
    }
    #[cfg(not(feature = "import"))]
    {
        let budget = CargoBudget::from_capacity(6, 3);
        assert_eq!(budget.advisory_lane_share().to_string(), "1+2/4");
        assert!(budget.exceeds_advisory_lane_share());
        budget
    }
}

// Use the verbatim consumer's policy/test ordering with callbacks at the
// same phase boundaries. Selection is supplied explicitly, never changed by
// the budget. A failure before the barrier cannot run any tests.
fn ordered(budget: CargoBudget, fail: bool) -> Result<Vec<usize>, ChangeGateError> {
    let work = Workload {
        meter: Meters::default(),
        path: None,
        capture: false,
    };
    let scheduler = WorkerScheduler::new(budget.worker_processes());
    let anchor = &work;
    let selection = [0, 1, 2, 3];
    let source = ();
    let preexecuted = Preexecuted { reports: fail };
    let progress = &mut Vec::new();
    let test_run = (&work, &scheduler, budget);
    let test_execution = [0, 1, 2];
    /* host phases */
    assert_eq!(focused, selection);
    assert_eq!(
        progress.iter().map(|(label, _)| *label).collect::<Vec<_>>(),
        ["policy-remainder", "tests"]
    );
    Ok(tests)
}

struct Preexecuted {
    reports: bool,
}
type Progress = Vec<(&'static str, &'static str)>;

fn run_focused_policy(
    work: &Workload<'_>,
    selection: [usize; 4],
    _: (),
    budget: CargoBudget,
    scheduler: &WorkerScheduler,
    fail: bool,
    _: &mut Progress,
) -> Result<Vec<usize>, ChangeGateError> {
    if fail {
        let completions = policy_schedule::run(
            vec![(0, 0), (1, 1), (2, 2)],
            1,
            |id| {
                if id == 1 {
                    Err(ChangeGateError(id))
                } else {
                    Ok(id)
                }
            },
            |id| work.run(scheduler, id, budget.policy_jobs(), None),
            |_, _, _| Ok(()),
        );
        assert_eq!(
            completions.iter().map(|c| c.index).collect::<Vec<_>>(),
            [0, 1]
        );
        return Err(ChangeGateError(1));
    }
    phase_work(
        work,
        scheduler,
        &selection,
        budget.worker_processes(),
        |_| budget.policy_jobs(),
        None,
    )
}

fn publish_phase_terminal(
    progress: &mut Progress,
    label: &'static str,
    _: Instant,
    result: &'static str,
) -> Result<(), ChangeGateError> {
    progress.push((label, result));
    Ok(())
}

fn run_selected_tests(
    (work, scheduler, budget): (&Workload<'_>, &WorkerScheduler, CargoBudget),
    selection: [usize; 3],
    progress: &mut Progress,
) -> Result<Vec<usize>, ChangeGateError> {
    assert_eq!(progress, &[("policy-remainder", "success")]);
    phase_work(
        work,
        scheduler,
        &selection,
        budget.test_concurrency(),
        |_| budget.shard_jobs(),
        Some(budget.test_threads()),
    )
}

#[cfg(feature = "import")]
fn cold_then_warm(path: &Path, budget: CargoBudget, capture: bool) {
    use crate::{
        admission::Room,
        nested_load::{Child, Load, peak},
    };
    let ceiling = budget.worker_processes();
    let scheduler = WorkerScheduler::new(ceiling);
    let work = Workload {
        meter: Meters::default(),
        path: Some(path),
        capture,
    };
    let mut prior = Room::Missing;
    let ids = [0, 1, 2, 3];
    for attempt in 0..2 {
        let load = Load {
            capacity: 6,
            occupied: Room::Fresh(0),
            children: prior,
        };
        let width = load.width(ceiling, 0, ids.len()).committed;
        assert!((1..=ceiling).contains(&width));
        let start = Instant::now();
        assert_eq!(
            phase_work(
                &work,
                &scheduler,
                &ids,
                width,
                |_| budget.policy_jobs(),
                None
            )
            .unwrap(),
            ids
        );
        let elapsed = start.elapsed();
        let fold = Instant::now();
        let mut bytes = 0;
        let mut records = 0;
        let mut storage = 0;
        if capture {
            // Homogeneous roots finish in canonical order when cold (width one).
            // Every wrapper writes once before successful Cargo return.
            for id in ids {
                let key = (id, attempt, "check");
                let trace = path.join(format!("trace-{id}"));
                let mut spans = Vec::new();
                for file in fs::read_dir(&trace).unwrap() {
                    let file = file.unwrap();
                    let data = fs::read_to_string(file.path()).unwrap();
                    let child = file.file_name();
                    let (_, pid) = child.to_str().unwrap().split_once('-').unwrap();
                    bytes += data.len();
                    let (start, end) = data.split_once(' ').unwrap();
                    spans.push(Child {
                        key,
                        id: pid.parse().unwrap(),
                        start: start.parse().unwrap(),
                        end: end.parse().unwrap(),
                    });
                }
                records += spans.len();
                storage = storage
                    .max(spans.capacity() * std::mem::size_of::<Child<(usize, i32, &str)>>());
                prior = peak(&key, Some(spans.len()), &mut spans);
                assert!(matches!(prior, Room::Fresh(_)));
                fs::rename(trace, path.join(format!("attempt-{attempt}-{id}"))).unwrap();
            }
            if attempt == 0 {
                assert!(records >= ids.len());
            }
        }
        println!(
            "wrapped={capture} attempt={attempt} width={width} work={elapsed:?} records={records} trace_bytes={bytes} peak_buffer={storage} load_bytes={} collection={:?} last={prior:?}",
            std::mem::size_of::<Load>(),
            fold.elapsed()
        );
    }
}

fn main() {
    if let Some(trace) = env::var_os("CREW_RUSTC_TRACE") {
        rustc_child(Path::new(&trace));
        return;
    }
    let mut args = env::args_os().skip(1);
    let phase = args.next().unwrap().into_string().unwrap();
    #[cfg(feature = "import")]
    if phase == "pool" {
        ordinary_pool::compare();
        return;
    }
    let path = PathBuf::from(args.next().unwrap());
    let budget = assigned_budget();
    if phase == "order" {
        assert_eq!(ordered(budget, false).unwrap(), [0, 1, 2]);
        assert_eq!(ordered(budget, true), Err(ChangeGateError(1)));
        return;
    }
    let path = path.join(&phase);
    fs::create_dir(&path).unwrap();
    for input in ["Cargo.toml", "src/lib.rs"] {
        let destination = path.join(input);
        fs::create_dir_all(destination.parent().unwrap()).unwrap();
        fs::copy(path.parent().unwrap().join(input), destination).unwrap();
    }
    #[cfg(feature = "import")]
    if matches!(phase.as_str(), "plain" | "observe") {
        return cold_then_warm(&path, budget, phase == "observe");
    }
    let work = Workload {
        meter: Meters::default(),
        path: Some(&path),
        capture: true,
    };
    let scheduler = WorkerScheduler::new(budget.worker_processes());
    let (n, width, nested_cap) = match phase.as_str() {
        "serial" => (1, 1, budget.policy_jobs()),
        "policy" => (6, budget.worker_processes(), budget.policy_slots()),
        "tests" => (4, budget.test_concurrency(), budget.test_slots()),
        _ => unreachable!(),
    };
    let mut first = 0;
    if phase == "policy" {
        // The native and app screen overlap each other, not the remainder.
        assert_eq!(
            phase_work(
                &work,
                &scheduler,
                &[0, 1],
                2,
                |id| if id == 0 {
                    budget.native_policy_jobs()
                } else {
                    budget.policy_jobs()
                },
                None
            )
            .unwrap(),
            [0, 1]
        );
        first = 2;
    }
    let selection: Vec<_> = (first..n).collect();
    let threads = (phase == "tests").then(|| budget.test_threads());
    let observed = phase_work(
        &work,
        &scheduler,
        &selection,
        width,
        |_| {
            if threads.is_some() {
                budget.shard_jobs()
            } else {
                budget.policy_jobs()
            }
        },
        threads,
    )
    .unwrap();
    assert_eq!(observed, selection);
    let roots = work.meter.peak.load(SeqCst);
    let children = peak_children(&path, n);
    assert!(roots > 0 && roots <= width && children > 0);
    assert_eq!(work.meter.live.load(SeqCst), 0);
    assert_eq!(
        budget.requested_slots(),
        budget.policy_slots().max(budget.test_slots())
    );
    println!(
        "ordinary {phase}: roots {roots}, nested rustc peak {children}, budgeted phase slots {nested_cap}"
    );
}
