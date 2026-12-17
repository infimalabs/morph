//! A short same-policy comparison of the executor, not a staffing experiment.
use super::cpu_us;
use super::live::observe_queue;
use super::thread_host::{
    CROWDED, Clock, GRANT, Host, SESSION, Starts, TABLE, TICK, checksum, live, measured, rule,
};
use super::throttle::Reading;
use std::{
    hint::black_box,
    sync::{
        Mutex,
        atomic::{AtomicU64, Ordering::Relaxed},
    },
    time::{Duration, Instant},
};

pub(super) struct Meter {
    pub(super) begun: Instant,
    deadline: Instant,
    on_time: AtomicU64,
    completions: Option<Mutex<Vec<(u64, Instant)>>>,
    detail: Mutex<Option<Detail>>,
}

impl Meter {
    fn new(detailed: bool, limit: Duration) -> Self {
        let begun = Instant::now();
        Self {
            begun,
            deadline: begun + limit,
            on_time: 0.into(),
            completions: detailed.then(Mutex::default),
            detail: Mutex::default(),
        }
    }

    pub(super) fn detailed(&self) -> bool {
        self.completions.is_some()
    }

    pub(super) fn complete(&self, job: u64) {
        let at = Instant::now();
        if at <= self.deadline {
            self.on_time.fetch_add(1, Relaxed);
        }
        if let Some(records) = &self.completions {
            records.lock().unwrap().push((job, at));
        }
    }

    pub(super) fn finish(&self, detail: Detail) {
        *self.detail.lock().unwrap() = Some(detail);
    }
}

#[derive(Default)]
pub(super) struct Detail {
    pub(super) frames: Vec<Frame>,
    pub(super) starts: Vec<StartTime>,
    pub(super) dispatches: Vec<(u64, Instant)>,
}

pub(super) struct Frame {
    pub(super) sampled: Instant,
    pub(super) delivered: Instant,
    pub(super) decided: Instant,
    pub(super) applied: Instant,
    pub(super) source: Option<usize>,
    pub(super) reading: Option<Reading>,
    pub(super) starts: Starts,
    pub(super) held: u64,
    pub(super) requested: u64,
    pub(super) capped: u64,
    pub(super) applied_count: u64,
    pub(super) ready: u64,
    pub(super) queued: u64,
    pub(super) in_service: u64,
}

pub(super) struct StartTime {
    pub(super) requested: Instant,
    pub(super) launched: Instant,
    pub(super) ready: Instant,
}

// Same short arrival tape and startup cost; change only delivery age and
// launch width between cases. Compare the two meters within each case.
const ARRIVALS: [u64; 28] = [
    2, 2, 0, 1, 2, 2, 0, 0, 18, 18, 18, 18, 18, 18, 18, 18, 0, 0, 0, 0, 2, 0, 2, 0, 2, 0, 0, 0,
];
const CASES: [(&str, usize, Host); 2] = [
    (
        "parallel/on-time",
        0,
        Host {
            measured_table: Some(TABLE),
            ..SESSION
        },
    ),
    (
        "serial/four ticks old",
        4,
        Host {
            measured_table: Some(TABLE),
            ..CROWDED
        },
    ),
];
const LIMIT: Duration = TICK.saturating_mul(28);

fn verify_work(delay: usize, host: Host, digest: u64) {
    let policy = || rule(host.ticks as u64);
    let normal = live(&ARRIVALS, delay, host, Clock::Work, policy());
    let meter = Meter::new(true, LIMIT);
    let measured = measured(&ARRIVALS, delay, host, Clock::Work, policy(), &meter);
    let detail = meter.detail.into_inner().unwrap().unwrap();
    let mut completed = meter.completions.unwrap().into_inner().unwrap();
    let offered: u64 = ARRIVALS.iter().sum();
    assert_eq!(normal.sizes, measured.sizes);
    assert_eq!((normal.served, normal.digest), (offered, digest));
    assert_eq!((measured.served, measured.digest), (offered, digest));
    assert_eq!(detail.frames.len(), measured.sizes.len());
    completed.sort_unstable_by_key(|&(job, _)| job);
    assert!(completed.iter().map(|&(job, _)| job).eq(0..offered));
    assert!(detail.dispatches.iter().map(|&(job, _)| job).eq(0..offered));

    let mut ticks = 0;
    observe_queue(
        &ARRIVALS,
        delay,
        host,
        policy(),
        |_| {},
        |t, q| {
            let f = &detail.frames[t];
            assert_eq!(f.source, t.checked_sub(delay));
            assert_eq!(f.capped, f.requested.min(GRANT));
            assert_eq!(f.capped, measured.sizes[t]);
            assert_eq!(f.applied_count, f.capped);
            assert!(f.applied_count <= GRANT);
            assert_eq!([f.ready, f.applied_count - f.ready, f.queued], q.cost);
            assert_eq!(f.in_service, 0, "this replay has only one-tick jobs");
            ticks += 1;
        },
    );
    assert_eq!(ticks, detail.frames.len());
}

fn distribution(label: &str, intervals: impl Iterator<Item = Duration>) {
    let mut ns: Vec<_> = intervals.map(|x| x.as_nanos()).collect();
    if ns.is_empty() {
        println!("  {label}: no samples");
        return;
    }
    ns.sort_unstable();
    let at = |pct: usize| ns[(ns.len() * pct).div_ceil(100) - 1];
    println!(
        "  {label}: n={} p50={} p99={} max={} ns",
        ns.len(),
        at(50),
        at(99),
        ns[ns.len() - 1]
    );
}

fn chooser_cpu(frames: &[Frame], host: Host) {
    // Process CPU is meaningful for the chooser only without workers.
    // Time complete repetitions, not one coarse-grained CPU reading per call.
    const REPEATS: usize = 256;
    let mut usec = Some(0);
    for _ in 0..REPEATS {
        let mut decide = rule(host.ticks as u64);
        let before = cpu_us();
        for (t, f) in frames.iter().enumerate() {
            black_box(decide(t, f.held, f.reading, f.starts));
        }
        usec = usec.zip(delta_us(before)).map(|(total, more)| total + more);
    }
    let calls = REPEATS * frames.len();
    println!(
        "  isolated chooser: {calls} captured-input calls, process CPU µs {usec:?} (excludes constructing the chooser)"
    );
}

fn delta_us(before: Option<u64>) -> Option<u64> {
    cpu_us()?.checked_sub(before?)
}

fn breakdown(detail: Detail, mut completions: Vec<(u64, Instant)>, host: Host) {
    let frames = &detail.frames;
    distribution(
        "observation age at delivery",
        frames
            .iter()
            .filter_map(|f| Some(f.delivered - frames[f.source?].sampled)),
    );
    distribution(
        "chooser elapsed",
        frames.iter().map(|f| f.decided - f.delivered),
    );
    distribution(
        "decision to applied count",
        frames.iter().map(|f| f.applied - f.decided),
    );
    distribution(
        "request to launch",
        detail.starts.iter().map(|s| s.launched - s.requested),
    );
    distribution(
        "launch to usable",
        detail.starts.iter().map(|s| s.ready - s.launched),
    );
    distribution(
        "request to usable",
        detail.starts.iter().map(|s| s.ready - s.requested),
    );
    completions.sort_unstable_by_key(|&(job, _)| job);
    distribution(
        "accepted arrival to completed hash",
        ARRIVALS
            .iter()
            .zip(frames)
            .flat_map(|(&n, f)| std::iter::repeat_n(f.sampled, n as usize))
            .zip(&completions)
            .map(|(at, &(_, done))| done - at),
    );
    distribution(
        "dispatch to completed hash",
        detail
            .dispatches
            .iter()
            .zip(&completions)
            .map(|(&(job, sent), &(finished, at))| {
                assert_eq!(job, finished);
                at - sent
            }),
    );
    println!(
        "  detailed trace reserved payload: {} bytes",
        frames.capacity() * size_of::<Frame>()
            + detail.starts.capacity() * size_of::<StartTime>()
            + (detail.dispatches.capacity() + completions.capacity()) * size_of::<(u64, Instant)>()
    );
    chooser_cpu(frames, host);
}

pub(crate) fn print() {
    let digest = checksum(&ARRIVALS);
    let offered: u64 = ARRIVALS.iter().sum();
    println!(
        "Incumbent policy, same grant {GRANT}; one-tick jobs, wall tick {} µs, useful service = completed hash by {} ms after opening. No admission refusals on this tape; drain every accepted job.",
        TICK.as_micros(),
        LIMIT.as_millis()
    );
    println!(
        "CPU figures are process CPU; None means unavailable. Batch pairs switch run order. Samples are not a worst-case bound."
    );
    for (name, delay, host) in CASES {
        verify_work(delay, host, digest);
        println!(
            "{name}: work-clock commands, applied counts, ready/warming/queued, work and digest match baseline and independent replay"
        );
        for (pair, order) in [[false, true], [true, false]].into_iter().enumerate() {
            let mut captured = None;
            for detailed in order {
                let before = cpu_us();
                let meter = Meter::new(detailed, LIMIT);
                let run = measured(
                    &ARRIVALS,
                    delay,
                    host,
                    Clock::Wall(TICK),
                    rule(host.ticks as u64),
                    &meter,
                );
                let elapsed = meter.begun.elapsed();
                let cpu = delta_us(before);
                let timely = meter.on_time.load(Relaxed);
                assert_eq!((run.served, run.digest), (offered, digest));
                println!(
                    "  pair {} {}: elapsed {} µs, CPU {:?} µs; offered {offered}, completed {}, refused 0, outstanding 0, on time {timely}, late {}",
                    pair + 1,
                    if detailed { "trace" } else { "deadline only" },
                    elapsed.as_micros(),
                    cpu,
                    run.served,
                    run.served - timely
                );
                if detailed {
                    captured = Some((
                        meter.detail.into_inner().unwrap().unwrap(),
                        meter.completions.unwrap().into_inner().unwrap(),
                    ));
                }
            }
            let (detail, completions) = captured.unwrap();
            breakdown(detail, completions, host);
        }
    }
    println!(
        "Keep the executor if an apparent bottleneck does not repeat with tracing overhead accounted for at unchanged useful service."
    );
}

#[test]
fn executor_trace_matches_both_work_clock_references() {
    let digest = checksum(&ARRIVALS);
    for (_, delay, host) in CASES {
        verify_work(delay, host, digest);
    }
}

#[test]
fn executor_trace_keeps_the_request_that_the_grant_clipped() {
    let jobs = [1];
    let request = |t, _, _, _| if t == 0 { GRANT + 17 } else { 1 };
    let baseline = live(&jobs, 0, SESSION, Clock::Work, request);
    let meter = Meter::new(true, LIMIT);
    let traced = measured(&jobs, 0, SESSION, Clock::Work, Box::new(request), &meter);
    assert_eq!(baseline.sizes, traced.sizes);
    let detail = meter.detail.into_inner().unwrap().unwrap();
    let first = &detail.frames[0];
    assert_eq!(
        (first.requested, first.capped, first.applied_count),
        (GRANT + 17, GRANT, GRANT)
    );
    let mut checked = 0;
    observe_queue(
        &jobs,
        0,
        SESSION,
        Box::new(request),
        |_| {},
        |t, q| {
            let f = &detail.frames[t];
            assert_eq!(f.capped, baseline.sizes[t]);
            assert_eq!([f.ready, f.applied_count - f.ready, f.queued], q.cost);
            checked += 1;
        },
    );
    assert_eq!(checked, detail.frames.len());
    let complete = meter.completions.unwrap().into_inner().unwrap();
    assert!(complete.iter().map(|&(job, _)| job).eq([0]));
    let obligation = (1, checksum(&jobs));
    assert_eq!((baseline.served, baseline.digest), obligation);
    assert_eq!((traced.served, traced.digest), obligation);
}

#[test]
fn executor_trace_long_sessions_match_each_charge_through_shrink_and_drain() {
    use super::oracle::sessions::{Tape, walk};
    use super::thread_host::Span;
    use crate::DAY;

    let mut arrivals = vec![0; DAY + 4];
    arrivals[DAY - 2] = 1;
    arrivals[DAY] = 8;
    let digest = checksum(&arrivals);
    let mixed = Span::Mixed { split: 1, end: 9 };
    assert_eq!((1..9).filter(|&id| mixed.ticks(id) == 25).count(), 1);
    assert_eq!((1..9).filter(|&id| mixed.ticks(id) == 1).count(), 7);
    for span in [Span::Fixed(4), mixed] {
        let host = Host { span, ..SESSION };
        let request = |t, waiting: u64| {
            if (DAY - 2..DAY + 2).contains(&t) {
                2
            } else if t >= DAY + 4 {
                waiting.min(3)
            } else {
                0
            }
        };
        let meter = Meter::new(true, LIMIT);
        let run = measured(
            &arrivals,
            0,
            host,
            Clock::Work,
            Box::new(move |t, _, reading, _| request(t, reading.unwrap().waiting)),
            &meter,
        );
        let detail = meter.detail.into_inner().unwrap().unwrap();
        let mut billed = [0; 4];
        let mut frames = 0;
        let mut caught_shrink = false;
        let tape = Tape {
            arrivals: &arrivals,
            day: DAY,
            span,
        };
        let total = walk(
            tape,
            arrivals.len() + 64,
            request,
            |t, asked, next, parts| {
                let f = &detail.frames[t];
                assert_eq!(
                    (f.requested, f.capped, f.applied_count),
                    (asked, asked.min(GRANT), next),
                    "tick {t}"
                );
                assert_eq!(run.sizes[t], asked.min(GRANT), "tick {t}");
                assert_eq!(
                    [f.ready, f.applied_count - f.ready, f.queued, f.in_service],
                    parts,
                    "tick {t}"
                );
                if t >= DAY {
                    for (sum, part) in billed.iter_mut().zip(parts) {
                        *sum += part;
                    }
                }
                if (DAY + 2..DAY + 4).contains(&t) {
                    assert_eq!(asked, 0);
                    caught_shrink |= next > 0 && parts[3] > 0;
                }
                frames += 1;
            },
        )
        .expect("the independent replay drains");
        assert!(caught_shrink);
        assert!(frames > arrivals.len());
        assert_eq!(frames, detail.frames.len());
        assert!(billed.iter().all(|&part| part > 0));
        assert_eq!(
            billed,
            [
                run.holding,
                run.growing,
                run.waiting - run.in_service,
                run.in_service
            ]
        );
        assert_eq!(total, run.bill());
        assert_eq!((run.served, run.digest, run.occupied), (9, digest, 36));
    }
}
