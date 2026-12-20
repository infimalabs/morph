//! Compiled only in the disposable consumer. A worker reports its start and
//! blocks until the generated completion event. No sleeps order the workers.

use schedule::Wave;
use std::cell::Cell;
use std::sync::mpsc::{self, Receiver, Sender};
use std::time::Duration;

const CPUS: usize = 8;
const PREBUILD: usize = 2;
const GUARD: Duration = Duration::from_secs(10);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Job {
    action: &'static str,
    ticks: usize,
}

type Work = (usize, Job);
type Reading = (Option<f64>, Option<usize>, bool);

fn waves(jobs: &[Job]) -> Vec<Vec<Work>> {
    let mut pending = jobs.iter().copied().enumerate().peekable();
    let mut groups = Vec::new();
    /* consumer grouping */
    groups
}

#[derive(Clone, Copy, Debug)]
enum Case {
    Steady,
    Burst,
    Misleading,
    Missing,
    Cold,
    Warm,
    Stale,
    Reversal,
}

impl Case {
    // Same inclusive load; a prior completed attempt may distinguish fanout.
    fn prior(self) -> Option<usize> {
        match self {
            Self::Cold => None,
            Self::Warm => Some(0),
            Self::Misleading => Some(2),
            _ => Some(1),
        }
    }

    fn observed(self, tick: usize) -> Option<f64> {
        match self {
            Self::Steady | Self::Misleading | Self::Reversal | Self::Cold | Self::Stale => {
                Some(3.0)
            }
            Self::Warm => Some(6.0),
            Self::Burst => Some(if (1..=3).contains(&tick) { 8.0 } else { 0.0 }),
            Self::Missing => None,
        }
    }

    fn actual(self, tick: usize) -> (usize, usize) {
        match self {
            Self::Misleading => (5, 2),
            Self::Reversal => (3, 4),
            Self::Steady | Self::Cold | Self::Stale => (3, 1),
            Self::Warm => (6, 0),
            Self::Missing => (0, 1),
            Self::Burst => (if (1..=3).contains(&tick) { 8 } else { 0 }, 1),
        }
    }
}
// Completed jobs have constant fanout over their interval in this fixture.
// Give the direct control the same peak without charging it library work.
#[cfg(feature = "nested")]
fn observe(job: &Running, children: usize) -> Option<usize> {
    use crate::{
        admission::Room,
        nested_load::{Child, peak},
    };
    let key = (job.id, job.start, job.phase);
    let mut spans = std::array::from_fn::<_, 4, _>(|id| Child {
        key,
        id: id as u64,
        start: job.start as u64,
        end: job.end as u64,
    });
    let Room::Fresh(n) = peak(&key, Some(children), &mut spans[..children]) else {
        panic!("expected complete delivery");
    };
    Some(n)
}

#[derive(Default)]
struct Bill {
    wait: usize,
    completed: Vec<usize>,
    roots: usize,
    nested: usize,
    excess: usize,
    switches: usize,
    prebuild: usize,
    reads: usize,
    elapsed: usize,
}

struct Running {
    id: usize,
    #[cfg(feature = "nested")]
    start: usize,
    #[cfg(feature = "nested")]
    phase: &'static str,
    end: usize,
    release: Sender<()>,
}

#[derive(Default)]
struct Clock {
    now: Cell<usize>,
    reads: Cell<usize>,
    prior: Cell<Option<usize>>,
}

struct Events<'a> {
    starts: Receiver<(Work, Sender<()>)>,
    running: Vec<Running>,
    previous: usize,
    clock: &'a Clock,
    case: Case,
    bill: &'a mut Bill,
}

impl Events<'_> {
    fn finish_next(&mut self, active: usize) {
        let now = self.clock.now.get();
        assert!((1..=2).contains(&active));
        if self.previous != 0 && self.previous != active {
            self.bill.switches += 1;
        }
        self.previous = active;
        while self.running.len() < active {
            let ((id, job), release) = self.starts.recv_timeout(GUARD).expect("worker starts");
            self.bill.wait += now;
            self.running.push(Running {
                id,
                #[cfg(feature = "nested")]
                start: now,
                #[cfg(feature = "nested")]
                phase: job.action,
                end: now + job.ticks,
                release,
            });
        }
        let (index, _) = self
            .running
            .iter()
            .enumerate()
            .min_by_key(|(_, job)| (job.end, job.id))
            .unwrap();
        let next = self.running.swap_remove(index);
        self.bill.roots = self.bill.roots.max(active);
        for tick in now..next.end {
            let (background, children) = self.case.actual(tick);
            self.bill.nested = self.bill.nested.max(active * children);
            self.bill.excess += (background + active * (1 + children)).saturating_sub(CPUS);
        }
        let (_, children) = self.case.actual(next.end - 1);
        #[cfg(feature = "nested")]
        self.clock.prior.set(observe(&next, children));
        #[cfg(not(feature = "nested"))]
        self.clock.prior.set(Some(children));
        self.clock.now.set(next.end);
        self.bill.completed.push(next.id);
        next.release.send(()).unwrap();
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Outcome {
    Success,
    Fail,
    Panic,
}

fn dispatch(
    work: Vec<Work>,
    case: Case,
    outcome: Outcome,
    bill: &mut Bill,
) -> Result<Vec<Work>, schedule::WorkerPanic> {
    let clock = Clock {
        prior: Cell::new(case.prior()),
        ..Clock::default()
    };
    let (started, starts) = mpsc::channel();
    let mut events = Events {
        starts,
        running: vec![],
        previous: 0,
        clock: &clock,
        case,
        bill,
    };
    let result = schedule::execute(
        work,
        schedule::fixture(CPUS),
        |active| events.finish_next(active),
        || {
            clock.reads.set(clock.reads.get() + 1);
            (
                case.observed(clock.now.get()),
                clock.prior.get(),
                matches!(case, Case::Stale),
            )
        },
        |job| {
            let (release, wait) = mpsc::channel();
            started.send((job, release)).unwrap();
            wait.recv_timeout(GUARD).expect("completion event");
            if job.0 == 1 && outcome == Outcome::Panic {
                panic!("worker failed");
            }
            job
        },
        |job| job.0 == 1 && outcome == Outcome::Fail,
    );
    assert!(events.running.is_empty());
    bill.reads += clock.reads.get();
    bill.elapsed += clock.now.get();
    result
}

const BATCH: [Job; 5] = [
    Job {
        action: "cargo:test:slow",
        ticks: 3,
    },
    Job {
        action: "cargo:test:fast",
        ticks: 1,
    },
    Job {
        action: "cargo:test:left",
        ticks: 2,
    },
    Job {
        action: "cargo:test:right",
        ticks: 1,
    },
    Job {
        action: "cargo:test:last",
        ticks: 3,
    },
];

fn failures(parallel: bool) {
    for outcome in [Outcome::Fail, Outcome::Panic] {
        let mut bill = Bill::default();
        let work: Vec<_> = BATCH.into_iter().enumerate().collect();
        let result = dispatch(work.clone(), Case::Burst, outcome, &mut bill);
        // A fast failure closes admission, but the earlier worker must drain.
        assert_eq!(bill.completed, if parallel { [1, 0] } else { [0, 1] });
        match outcome {
            Outcome::Fail => assert_eq!(result.unwrap(), work[..2]),
            Outcome::Panic => {
                let error = result.unwrap_err();
                assert_eq!((error.index, error.detail.as_str()), (1, "worker failed"));
            }
            Outcome::Success => unreachable!(),
        }
    }
    // A third start is legal before a later failure only for a parallel run.
    let mut jobs = BATCH;
    jobs.swap(0, 1);
    let mut bill = Bill::default();
    let work: Vec<_> = jobs.into_iter().enumerate().collect();
    let result = dispatch(work.clone(), Case::Steady, Outcome::Fail, &mut bill).unwrap();
    assert_eq!(result, work[..bill.completed.len()]);
    assert_eq!(result.len(), if bill.roots == 2 { 3 } else { 2 });
}

fn trial(case: Case, policy: &str) {
    let serial = Job {
        action: "merge-integrity",
        ticks: 1,
    };
    let mut jobs = vec![
        serial,
        Job {
            action: "app-web-typecheck",
            ticks: 3,
        },
        Job {
            action: "cargo:typecheck:core",
            ticks: 1,
        },
    ];
    jobs.extend(BATCH);
    jobs.extend([
        serial,
        serial,
        Job {
            action: "cargo:test:again",
            ticks: 1,
        },
    ]);
    let groups = waves(&jobs);
    assert_eq!(
        groups.iter().map(Vec::len).collect::<Vec<_>>(),
        [1, 2, 5, 1, 1, 1]
    );
    let mut bill = Bill::default();
    let mut reports = Vec::new();
    for group in groups {
        if Wave::of(group[0].1.action) == Wave::Test && bill.prebuild == 0 {
            bill.prebuild = PREBUILD;
            bill.elapsed += PREBUILD;
            bill.wait += PREBUILD * group.len();
        }
        reports.extend(dispatch(group, case, Outcome::Success, &mut bill).unwrap());
        assert_eq!(reports.len(), bill.completed.len());
        assert!(bill.completed.iter().all(|&id| id < reports.len()));
    }
    assert_eq!(reports, jobs.into_iter().enumerate().collect::<Vec<_>>());
    assert_eq!(bill.prebuild, PREBUILD);
    if matches!(case, Case::Burst) && policy != "serial" {
        assert_eq!(bill.completed[..3], [0, 2, 1]);
        // Pressure rises when the short test finishes. A governor drains
        // the long one before starting more; an open queue refills at once.
        assert_eq!(bill.completed[3], 4);
        assert_eq!(bill.completed[4], 3);
    }
    println!(
        "{case:?} {} {} {} {} {} {} {} {} {}",
        bill.wait,
        bill.completed.len(),
        bill.roots,
        bill.nested,
        bill.excess,
        bill.switches,
        bill.prebuild,
        bill.reads,
        bill.elapsed
    );
}

fn main() {
    let policy = std::env::args().nth(1).unwrap();
    failures(policy != "serial");
    for case in [
        Case::Steady,
        Case::Burst,
        Case::Misleading,
        Case::Missing,
        Case::Cold,
        Case::Warm,
        Case::Stale,
        Case::Reversal,
    ] {
        trial(case, &policy);
    }
}
