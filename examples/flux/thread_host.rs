//! Real worker threads, start delays and nonpreemptible job lengths shared by the live trials.
use super::plans::Rng;
use super::throttle::{Decision, Reading, START, STATIONS, fixed_band};
use crate::DAY;
use std::{
    collections::VecDeque,
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, AtomicU64, Ordering::SeqCst},
    },
    thread::{self, ScopedJoinHandle, Thread},
    time::{Duration, Instant},
};

use super::executor_time::{Detail, Frame, Meter, StartTime};

/// Who says a tick is over.
#[derive(Clone, Copy)]
pub(crate) enum Clock {
    /// The work: the next tick begins when every order of this one is
    /// done. Exact and repeatable however busy the machine.
    Work,
    /// Real time: the next tick begins this long after the last, its work
    /// done or not.
    Wall(Duration),
}

/// Real time the wall clock gives one recorded minute.
pub(crate) const TICK: Duration = Duration::from_micros(2_500);
/// Bytes one job hashes, out of the table a worker builds as it starts.
pub(super) const JOB: usize = 4 << 10;
pub(super) const TABLE: usize = 64 << 10;
/// Workers the level above grants; no arm may hold more.
pub(super) const GRANT: u64 = 256;
pub(super) const HOUR: usize = 60;
/// Whole workers for the busiest contiguous hour of the supplied history.
pub(super) fn hourly_size<'a>(day: impl Iterator<Item = &'a u64> + Clone, length: u64) -> u64 {
    let mut entering = day.clone();
    let mut sum: u64 = entering.by_ref().take(HOUR).sum();
    let mut peak = sum;
    for (&leaving, &entering) in day.zip(entering) {
        sum = sum - leaving + entering;
        peak = peak.max(sum);
    }
    (peak * length).div_ceil(HOUR as u64).min(GRANT)
}

/// Three pools sized once from the arrival rate times declared mean job length.
pub(super) fn day_one_sizes(day: &[u64], length: u64) -> (Vec<Arm>, u64) {
    let hour = hourly_size(day.iter(), length);
    let minute = (day.iter().max().unwrap() * length).min(GRANT);
    let mean = (day.iter().sum::<u64>() * length)
        .div_ceil(day.len() as u64)
        .min(GRANT);
    (
        vec![
            once(minute, "day one's busiest minute"),
            once(hour, "its busiest hour"),
            once(mean, "its mean"),
        ],
        hour,
    )
}

#[derive(Clone, Copy)]
pub(super) enum Span {
    Fixed(usize),
    /// In each day's complete blocks of eight, one seeded position lasts 25
    /// ticks and seven last one. An incomplete block lasts four per job.
    Mixed {
        split: u64,
        end: u64,
    },
}

impl Span {
    pub(super) fn ticks(self, id: u64) -> usize {
        let (first, count) = match self {
            Self::Fixed(ticks) => return ticks,
            Self::Mixed { split, .. } if id < split => (0, split),
            Self::Mixed { split, end } => (split, end - split),
        };
        let local = id - first;
        if local >= count - count % 8 {
            return 4;
        }
        // SplitMix64 finalizer, keyed by the first job ID of the block.
        if Rng(id - local % 8).next() % 8 == local % 8 {
            25
        } else {
            1
        }
    }
}

/// The host as declared, not measured: it begins at most `at_once` starts
/// a tick, oldest first, and a worker may serve `ticks` ticks after its
/// start began.
#[derive(Clone, Copy)]
pub(super) struct Host {
    pub(super) ticks: usize,
    /// For a drifting host, the length of a start fixed at the tick it begins.
    pub(super) schedule: Option<fn(usize) -> usize>,
    pub(super) at_once: usize,
    pub(super) span: Span,
    /// If present, wait for the actual table of this size as well as the declared delay.
    pub(super) measured_table: Option<usize>,
}

impl Host {
    pub(super) fn ready_at(self, begin: usize) -> usize {
        begin + self.schedule.map_or(self.ticks, |length| length(begin))
    }
}

pub(super) const INSTANT: Host = Host {
    ticks: 0,
    schedule: None,
    at_once: usize::MAX,
    span: Span::Fixed(1),
    measured_table: None,
};

/// A start like a session opened elsewhere: any number at once.
pub(super) const SESSION: Host = Host {
    ticks: 3,
    ..INSTANT
};

/// A host that can begin only one start a tick.
pub(super) const CROWDED: Host = Host {
    at_once: 1,
    ..SESSION
};

fn fnv(bytes: &[u8]) -> u64 {
    bytes.iter().fold(0xcbf2_9ce4_8422_2325, |hash, &byte| {
        (hash ^ u64::from(byte)).wrapping_mul(0x0100_0000_01b3)
    })
}

/// The table a worker builds as it starts: this is work, not a wait.
pub(super) fn build(bytes: usize) -> Vec<u8> {
    let mut x = 0x9e37_79b9_7f4a_7c15u64;
    let mut table = Vec::with_capacity(bytes);
    while table.len() < bytes {
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        table.extend_from_slice(&x.to_le_bytes());
    }
    table
}

/// One job: hash its slice of the table.
pub(super) fn work(table: &[u8], job: u64) -> u64 {
    let at = job as usize * 4_099 % (TABLE - JOB);
    fnv(&table[at..at + JOB]) ^ job
}

enum Order {
    Build(Option<usize>),
    Job(u64),
    Leave,
}

/// The orders a worker has been handed and not yet taken.
#[derive(Default)]
struct Mailbox {
    orders: Mutex<VecDeque<Order>>,
    built: AtomicBool,
}
type Inbox = Arc<Mailbox>;

/// What the workers have done, and whom to wake when nothing is pending.
struct Tally<'a> {
    /// Orders sent and not yet done.
    pending: AtomicU64,
    served: AtomicU64,
    digest: AtomicU64,
    governor: Thread,
    meter: Option<&'a Meter>,
}

impl Tally<'_> {
    fn hand(&self, seat: &Seat<'_>, order: Order) {
        self.pending.fetch_add(1, SeqCst);
        seat.hand(order);
    }
}

/// A worker's whole life: build the table when told, hash each job
/// handed to it, sleep when it has none, and leave when told.
fn worker(inbox: Inbox, tally: &Tally<'_>) {
    let mut table = Vec::new();
    loop {
        let order = inbox.orders.lock().unwrap().pop_front();
        match order {
            None => {
                thread::park();
                continue;
            }
            Some(Order::Leave) => return,
            Some(Order::Build(bytes)) => {
                table = build(bytes.unwrap_or(TABLE));
                if bytes.is_some() {
                    inbox.built.store(true, SeqCst);
                }
            }
            Some(Order::Job(job)) => {
                tally.digest.fetch_xor(work(&table, job), SeqCst);
                if let Some(meter) = tally.meter {
                    meter.complete(job);
                }
                tally.served.fetch_add(1, SeqCst);
            }
        }
        if tally.pending.fetch_sub(1, SeqCst) == 1 {
            tally.governor.unpark();
        }
    }
}

/// A worker as the governor holds it.
struct Seat<'scope> {
    inbox: Inbox,
    thread: ScopedJoinHandle<'scope, ()>,
    /// The first tick it may serve, once the host has begun its start.
    due: Option<usize>,
    /// A nonpreemptible job and the tick in which its hash is due.
    job: Option<(u64, usize)>,
    /// The tick it was asked for, until its start has been timed.
    asked: Option<usize>,
    timing: Option<(Instant, Option<Instant>)>,
}

impl Seat<'_> {
    /// Queues one order and wakes the worker.
    fn hand(&self, order: Order) {
        self.inbox.orders.lock().unwrap().push_back(order);
        self.thread.thread().unpark();
    }
}

/// Stops each worker: it finishes what it was handed, then leaves.
fn dismiss<'scope>(seats: impl Iterator<Item = Seat<'scope>>) {
    for seat in seats {
        seat.hand(Order::Leave);
        seat.thread.join().unwrap();
    }
}

fn until(due: Instant) {
    const SPIN: Duration = Duration::from_micros(300);
    loop {
        let left = due.saturating_duration_since(Instant::now());
        if left.is_zero() {
            return;
        }
        if left > SPIN {
            thread::sleep(left - SPIN);
        } else {
            std::hint::spin_loop();
        }
    }
}

/// The host's measure of a pool's starts: ticks from asking for a worker
/// to the first tick it could serve, summed over the starts finished so
/// far, and how many those are.
#[derive(Clone, Copy, Default)]
pub(super) struct Starts {
    pub(super) ticks: u64,
    pub(super) count: u64,
    /// Most recently delivered completion; within one batch the newest request wins.
    pub(super) last: u64,
}

/// What one run was billed for its second day, and what its threads did.
#[derive(Default)]
pub(super) struct Run {
    /// Worker-ticks ready, worker-ticks not yet ready, job-ticks waited.
    pub(super) holding: u64,
    pub(super) growing: u64,
    pub(super) waiting: u64,
    pub(super) starts: u64,
    pub(super) stops: u64,
    pub(super) peak: u64,
    pub(super) served: u64,
    pub(super) digest: u64,
    /// Occupied worker-ticks on both days, including the drain.
    pub(super) occupied: u64,
    /// Of the scored unfinished job-ticks, those already in service.
    pub(super) in_service: u64,
    /// The size asked for at each tick, within the grant.
    pub(super) sizes: Vec<u64>,
    /// The host's measure of the pool's starts when the run ended.
    pub(super) started: Starts,
    /// Nanoseconds each decision took.
    pub(super) decided: Vec<u64>,
    /// Nanoseconds each tick began after it was due, on the wall clock.
    pub(super) late: Vec<u64>,
}

impl Run {
    pub(super) fn bill(&self) -> u64 {
        self.holding + self.growing + self.waiting
    }
}

/// Plays `arrivals` one tick each on real threads and bills from the
/// second day as the replay does: a worker costs one for each tick it is
/// held, a job one for each tick it ends not yet done. `decide` sees what
/// the replay's decision sees and the host's measure of its starts, both
/// `delay` ticks late, and its answer is
/// carried out within the grant: the newest workers stop first, and each
/// ready worker is handed at most one job a tick.
pub(super) fn live(
    arrivals: &[u64],
    delay: usize,
    host: Host,
    clock: Clock,
    decide: impl FnMut(usize, u64, Option<Reading>, Starts) -> u64,
) -> Run {
    run_host(arrivals, delay, host, clock, decide, None)
}

pub(super) fn measured(
    arrivals: &[u64],
    delay: usize,
    host: Host,
    clock: Clock,
    decide: Decide,
    meter: &Meter,
) -> Run {
    run_host(arrivals, delay, host, clock, decide, Some(meter))
}

fn resize_seats<'scope>(
    scope: &'scope thread::Scope<'scope, '_>,
    tally: &'scope Tally<'_>,
    seats: &mut Vec<Seat<'scope>>,
    next: u64,
    busy: u64,
    t: usize,
    decided: Option<Instant>,
) {
    let held = seats.len() as u64;
    if next < held && busy == 0 {
        dismiss(seats.drain(next as usize..));
    } else if next < held {
        let mut keep_idle = next - busy;
        dismiss(seats.extract_if(.., |s| {
            if s.job.is_some() {
                false
            } else if keep_idle != 0 {
                keep_idle -= 1;
                false
            } else {
                true
            }
        }));
    }
    for _ in held..next {
        let inbox = Inbox::default();
        let theirs = Arc::clone(&inbox);
        let thread = thread::Builder::new()
            .stack_size(64 << 10)
            .spawn_scoped(scope, move || worker(theirs, tally))
            .expect("a thread");
        seats.push(Seat {
            inbox,
            thread,
            due: None,
            job: None,
            asked: Some(t),
            timing: decided.map(|at| (at, None)),
        });
    }
}

struct Dispatch<'a> {
    host: Host,
    tally: &'a Tally<'a>,
    timed: bool,
}

impl Dispatch<'_> {
    fn launch(&self, t: usize, seats: &mut [Seat<'_>]) {
        let unbegun = seats.iter_mut().filter(|seat| seat.due.is_none());
        let ready_at = self.host.ready_at(t);
        for seat in unbegun.take(self.host.at_once) {
            seat.due = Some(ready_at);
            if let Some((_, launch)) = &mut seat.timing {
                *launch = Some(Instant::now());
            }
            self.tally
                .hand(seat, Order::Build(self.host.measured_table));
        }
    }

    fn serve(
        &self,
        t: usize,
        seats: &mut [Seat<'_>],
        jobs: &mut VecDeque<u64>,
        detail: &mut Option<Detail>,
        started: &mut Starts,
        out: &mut Run,
    ) -> (u64, u64) {
        let (mut ready, mut busy) = (0, 0);
        for seat in seats {
            let Some(due) = seat.due else { continue };
            // A declared host knows the ready tick one decision ahead. A measured
            // host must see the completed build; never count a canceled start.
            if let Some(asked) = seat.asked {
                let ready_at = if self.host.measured_table.is_some() {
                    if t < due || !seat.inbox.built.load(SeqCst) {
                        continue;
                    }
                    Some(t)
                } else {
                    (due <= t + 1).then_some(due)
                };
                if let Some(at) = ready_at {
                    started.last = (at - asked) as u64;
                    started.ticks += started.last;
                    started.count += 1;
                    seat.asked = None;
                }
            }
            if due > t {
                continue;
            }
            ready += 1;
            if let Some((requested, launched)) = seat.timing.take() {
                detail.as_mut().unwrap().starts.push(StartTime {
                    requested,
                    launched: launched.unwrap(),
                    ready: Instant::now(),
                });
            }
            if seat.job.is_none() {
                seat.job = jobs
                    .pop_front()
                    .map(|id| (id, t + self.host.span.ticks(id) - 1));
            }
            if let Some((job, finish)) = seat.job {
                out.occupied += 1;
                if finish == t {
                    if let Some(detail) = detail.as_mut() {
                        detail.dispatches.push((job, Instant::now()));
                    }
                    self.tally.hand(seat, Order::Job(job));
                    seat.job = None;
                } else {
                    busy += 1;
                }
            }
        }
        (ready, busy)
    }
}

struct Active<'scope> {
    seats: Vec<Seat<'scope>>,
    jobs: VecDeque<u64>,
    line: Vec<Option<(Reading, Starts)>>,
    out: Run,
    offered: u64,
    busy: u64,
    started: Starts,
    detail: Option<Detail>,
}

impl<'scope> Active<'scope> {
    fn tick(
        &mut self,
        scope: &'scope thread::Scope<'scope, '_>,
        dispatch: &Dispatch<'scope>,
        arrivals: &[u64],
        t: usize,
        left: u64,
        decide: &mut impl FnMut(usize, u64, Option<Reading>, Starts) -> u64,
    ) {
        let Self {
            seats,
            jobs,
            line,
            out,
            offered,
            busy,
            started,
            detail,
        } = self;
        let arrived = arrivals.get(t).copied().unwrap_or(0);
        jobs.extend(*offered..*offered + arrived);
        *offered += arrived;
        let sampled = detail.as_ref().map(|_| Instant::now());
        let n = line.len();
        let reading = Reading {
            waiting: left + arrived,
            previous: (1..arrivals.len()).contains(&t).then(|| arrivals[t - 1]),
        };
        line[t % n] = Some((reading, *started));
        let held = seats.len() as u64;
        let asked = dispatch.timed.then(Instant::now);
        let (reading, starts) = line[(t + 1) % n].unzip();
        let delivered = sampled.map(|_| Instant::now());
        let requested = decide(t, held, reading, starts.unwrap_or_default());
        let target = requested.min(GRANT);
        let decided = sampled.map(|_| Instant::now());
        out.sizes.push(target);
        if let Some(asked) = asked {
            out.decided.push(asked.elapsed().as_nanos() as u64);
        }
        let next = target.max(*busy);
        resize_seats(scope, dispatch.tally, seats, next, *busy, t, decided);
        let applied = sampled.map(|_| Instant::now());
        dispatch.launch(t, seats);
        let (ready, still_busy) = dispatch.serve(t, seats, jobs, detail, started, out);
        *busy = still_busy;
        if let Some(detail) = detail {
            detail.frames.push(Frame {
                sampled: sampled.unwrap(),
                delivered: delivered.unwrap(),
                decided: decided.unwrap(),
                applied: applied.unwrap(),
                source: reading.map(|_| t - (n - 1)),
                reading,
                starts: starts.unwrap_or_default(),
                held,
                requested,
                capped: target,
                applied_count: next,
                ready,
                queued: jobs.len() as u64,
                in_service: *busy,
            });
        }
        if t >= DAY {
            out.in_service += *busy;
            out.holding += ready;
            out.growing += next - ready;
            out.starts += next.saturating_sub(held);
            out.stops += held.saturating_sub(next);
            out.peak = out.peak.max(next);
        }
    }
}

fn run_host(
    arrivals: &[u64],
    delay: usize,
    host: Host,
    clock: Clock,
    mut decide: impl FnMut(usize, u64, Option<Reading>, Starts) -> u64,
    meter: Option<&Meter>,
) -> Run {
    let tally = &Tally {
        pending: 0.into(),
        served: 0.into(),
        digest: 0.into(),
        governor: thread::current(),
        meter,
    };
    let timed = matches!(clock, Clock::Wall(_));
    let dispatch = Dispatch { host, tally, timed };
    thread::scope(|scope| {
        let mut active = Active {
            seats: Vec::new(),
            jobs: VecDeque::new(),
            line: vec![None; delay + 1],
            out: Run::default(),
            offered: 0,
            busy: 0,
            started: Starts::default(),
            detail: None,
        };
        let begun = timed.then(|| meter.map_or_else(Instant::now, |m| m.begun));
        active.detail = meter.filter(|m| m.detailed()).map(|_| Detail::default());
        for t in 0.. {
            match clock {
                Clock::Work => {
                    while tally.pending.load(SeqCst) != 0 {
                        thread::park();
                    }
                }
                Clock::Wall(tick) => {
                    let due = begun.unwrap() + tick * t as u32;
                    until(due);
                    active.out.late.push(due.elapsed().as_nanos() as u64);
                }
            }
            let left = active.offered - tally.served.load(SeqCst);
            if t > DAY {
                active.out.waiting += left;
            }
            if t >= arrivals.len() && left == 0 {
                dismiss(active.seats.drain(..));
                active.out.served = tally.served.load(SeqCst);
                active.out.digest = tally.digest.load(SeqCst);
                if let Some(detail) = active.detail {
                    meter.unwrap().finish(detail);
                }
                active.out.started = active.started;
                return active.out;
            }
            active.tick(scope, &dispatch, arrivals, t, left, &mut decide);
        }
        unreachable!()
    })
}

pub(super) type Decide = Box<dyn FnMut(usize, u64, Option<Reading>, Starts) -> u64>;
pub(super) type Fresh = Box<dyn Fn() -> Decide + Sync>;
/// A way of sizing the pool, made afresh for each run of it.
pub(super) type Arm = (String, Fresh);

/// The rule as the replay calls it, told the host's ticks.
pub(super) fn rule(warm: u64) -> Decide {
    let mut decision = Decision::new(warm);
    Box::new(move |_, held, reading, _| decision.tick(held, reading, warm, 0))
}

/// The starting band through day one, then `size` workers whatever comes.
pub(super) fn once(size: u64, name: &str) -> Arm {
    let arm = move || {
        let first = fixed_band(STATIONS[START], 0);
        Box::new(move |t, held, reading, _| {
            if t < DAY {
                first(t, held, reading)
            } else {
                size
            }
        }) as Decide
    };
    (format!("{size} workers, {name}"), Box::new(arm))
}

/// The rule, then each band.
pub(super) fn menu(warm: u64, delay: usize) -> Vec<Arm> {
    let mut arms: Vec<Arm> = vec![("unattended rule".into(), Box::new(move || rule(warm)))];
    arms.extend(STATIONS.into_iter().enumerate().map(|(i, spare)| {
        let held = if i == START { ", the start held" } else { "" };
        let arm = Box::new(move || {
            let band = fixed_band(spare, delay);
            Box::new(move |t, held, reading, _| band(t, held, reading)) as Decide
        }) as Fresh;
        (format!("band of {spare} spare{held}"), arm)
    }));
    arms
}

/// The XOR of every job's hash, computed on one thread.
pub(super) fn checksum(arrivals: &[u64]) -> u64 {
    let table = build(TABLE);
    (0..arrivals.iter().sum()).fold(0, |all, job| all ^ work(&table, job))
}
