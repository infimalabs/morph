//! The unattended rule as a live host calls it, with each change the live
//! trials tried as a switch. With no change it is the landed rule.
use super::thread_host::{Decide, GRANT, HOUR, Starts, hourly_size};
use super::throttle::{Cursor, LOOKS, Reading, START, STATIONS, clearing_band, look};
use crate::{DAY, Did, HORIZON, Pool, Size};
use morph::cubic::{CubicStep, Orientation::Forward};

/// What a band is asked to clear, from a reading.
pub(super) type Law = fn(Reading) -> u64;

/// The backlog as read, this tick's arrivals included.
pub(super) fn backlog(reading: Reading) -> u64 {
    reading.waiting
}

/// The backlog and the jobs due in the rest of a band's horizon, taken to
/// be the last tick's arrivals again.
pub(super) fn due(reading: Reading) -> u64 {
    due_in(reading, HORIZON)
}

fn due_in(reading: Reading, horizon: u64) -> u64 {
    reading.waiting + (horizon - 1) * reading.previous.unwrap_or(0)
}

/// Candidates of a rule whose bands are all sized one way.
pub(super) const BANDS: usize = STATIONS.len();
/// Candidates of a rule that chooses between both ways.
pub(super) const BOTH: usize = 2 * BANDS;

/// The pool's next size under one of eleven candidates: the five bands
/// sized on the backlog alone, the same five sized with the arrivals due,
/// then holding `steady` whatever is read. Band by band, `spares` is the
/// count of spare workers each holds.
fn candidate(
    spares: &[u64; BANDS],
    index: usize,
    held: u64,
    reading: Reading,
    steady: Option<u64>,
    horizon: u64,
) -> u64 {
    let size = |spare, jobs: u64| {
        crate::pool::sized(clearing_band(spare, horizon), held, jobs.into()).unwrap()
    };
    if index == BOTH {
        // Before the first fit there is no size to hold, and the candidate
        // is the starting band, as the rule itself is.
        return steady.unwrap_or_else(|| size(spares[START], backlog(reading)));
    }
    let jobs = if index < BANDS {
        backlog(reading)
    } else {
        due_in(reading, horizon)
    };
    size(spares[index % BANDS], jobs)
}

/// What a steady `size` pays over `day`: the size each tick, and each job
/// each tick it waited.
fn steady_bill<'a>(day: impl Iterator<Item = &'a u64>, size: u64) -> u64 {
    let mut waiting = 0;
    let tick = |&jobs: &u64| {
        waiting = (waiting + jobs).saturating_sub(size);
        size + waiting
    };
    day.map(tick).sum()
}

/// The steady size that would have paid least over the arrivals `older`
/// then `newer`. Under a steady size the backlog is the largest excess of
/// arrivals over service on any stretch ending now, and each such excess
/// falls in a straight line as the size grows. So the bill is convex in
/// the size, and a walk that stops when the next size is no cheaper stops
/// at the cheapest. It starts at `from`, or failing that at the mean
/// arrivals, and adds the ticks it replays to `replayed`.
fn cheapest(older: &[u64], newer: &[u64], from: Option<u64>, replayed: &mut usize) -> u64 {
    let ticks = older.len() + newer.len();
    let day = || older.iter().chain(newer);
    let mut bill = |size: u64| {
        *replayed += ticks;
        steady_bill(day(), size)
    };
    let mut size = from.unwrap_or_else(|| day().sum::<u64>().div_ceil(ticks as u64));
    let mut paid = bill(size);
    // Upwards, and downwards if the first size up was no cheaper.
    for step in [1, -1] {
        while let Some(next) = size.checked_add_signed(step) {
            let other = bill(next);
            if other >= paid {
                break;
            }
            (size, paid) = (next, other);
        }
    }
    size
}

/// What a rule's bands are asked to clear.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Sizing {
    /// The backlog alone.
    Backlog,
    /// The backlog and the arrivals due.
    Due,
    /// Either: each band is a candidate under each.
    Both,
}

/// Whether a rule may hold a steady size in place of following a band,
/// and how it comes to.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Hold {
    Never,
    /// As one more candidate, ranked tick by tick beside the bands.
    Ranked,
    /// Ranked the same way, sized from the busiest observed hour instead.
    BusiestHour,
    /// For a day at a time, when a shadow pool that held paid less over
    /// the day before than the shadow pool that followed the bands.
    Daily,
}

impl Hold {
    const fn ranked(self) -> bool {
        matches!(self, Self::Ranked | Self::BusiestHour)
    }
}

/// What a rule takes the size of its stream to be.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Measure {
    /// The mean arrivals a tick.
    Mean,
    /// The root of the mean square of the arrivals a tick, which grows
    /// with the stream's bursts as well as with its level.
    RootMeanSquare,
    /// RMS times sqrt(n/d); fixed positive denominator and small ratios in the price trial.
    PricedRms(u32, u32),
}

impl Measure {
    /// Nearest worker, with half a worker rounded up, for the finite ratio a/b.
    fn workers(self, sum: u128, ticks: u128, (a, b): (u64, u64)) -> u64 {
        let (a, b) = (u128::from(a), u128::from(b));
        match self {
            Self::Mean => Self::whole_workers(2 * a * sum / (b * ticks)),
            Self::RootMeanSquare => Self::rms_workers(4 * a * a * sum, b * b * ticks),
            Self::PricedRms(n, d) => Self::rms_workers(
                4 * a * a * (sum * u128::from(n)),
                b * b * (ticks * u128::from(d)),
            ),
        }
    }

    /// Exact host rounding for imported squared sums, rejecting an invalid
    /// divisor or a scaled numerator or denominator that does not fit u128.
    pub(super) fn checked_rms_workers(sum: u128, ticks: u128, (a, b): (u64, u64)) -> Option<u64> {
        let (a, b) = (u128::from(a), u128::from(b));
        let numerator = (a * a).checked_mul(4)?.checked_mul(sum)?;
        let denominator = (b * b).checked_mul(ticks)?;
        (denominator != 0).then(|| Self::rms_workers(numerator, denominator))
    }

    fn rms_workers(numerator: u128, denominator: u128) -> u64 {
        // floor(sqrt(floor(y))) = floor(sqrt(y)).
        Self::whole_workers((numerator / denominator).isqrt())
    }

    fn whole_workers(twice: u128) -> u64 {
        // floor(2x) followed by ceil(n/2) handles ties without rounding the measure.
        twice.div_ceil(2) as u64
    }
}

/// The multiples of that measure a rule's five bands hold spare.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Ladder {
    /// The built-in counts over the starting band's.
    Proportions,
    /// The kernel's five cubic stations: its forward factors at charges
    /// -2 to 2, which the built-in counts round at the starting band's.
    Stations,
    /// Whole powers of the plastic ratio, from two below one to two above.
    Plastic,
    /// The same powers of the golden ratio.
    Golden,
}

/// Terms into a sequence before its neighbours stand in its ratio's powers.
const FAR: usize = 64;

impl Ladder {
    /// Each band's multiple, as one whole number over another.
    pub(super) fn multiples(self) -> [(u64, u64); BANDS] {
        // Each term from the three before it, the latest first.
        let next: fn(u64, u64, u64) -> u64 = match self {
            Self::Proportions => return STATIONS.map(|spare| (spare, STATIONS[START])),
            Self::Stations => {
                // Whole numbers over a power of two: the rounding downstream is exact.
                const ONE: u64 = 1 << 32;
                return [-2.0, -1.0, 0.0, 1.0, 2.0].map(|charge| {
                    let step = CubicStep::new(charge, Forward).expect("a charge within two");
                    let factor = step.scale().factor().expect("a finite factor");
                    ((factor * ONE as f64).round() as u64, ONE)
                });
            }
            Self::Plastic => |_, b, c| b + c,
            Self::Golden => |a, b, _| a + b,
        };
        let mut terms = [1; FAR + BANDS];
        for n in 3..terms.len() {
            terms[n] = next(terms[n - 1], terms[n - 2], terms[n - 3]);
        }
        std::array::from_fn(|band| (terms[FAR + band], terms[FAR + START]))
    }
}

/// How far back a measured menu takes its measure.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Span {
    /// Everything the rule has been shown.
    Ever,
    /// The last so many ticks, a day at most.
    Last(usize),
    /// The lookback the rule is ranking its bands over.
    Followed,
}

/// Only a measured decision owns this storage. At shadow tick `t`, the
/// pre-arrival menu belongs to the same frame as that tick's backlog.
struct MeasuredMenu {
    by: Measure,
    multiples: [(u64, u64); BANDS],
    span: Span,
    sum: u128,
    /// `sum` before and after each of the last day's arrivals, for a span
    /// shorter than everything; otherwise empty.
    sums: Vec<u128>,
    frames: Vec<[u64; BANDS]>,
}

impl MeasuredMenu {
    fn new(by: Measure, ladder: Ladder, span: Span) -> Self {
        // The sums kept reach back one day and no further.
        assert!(!matches!(span, Span::Last(ticks) if ticks > DAY));
        Self {
            by,
            multiples: ladder.multiples(),
            span,
            sum: 0,
            sums: vec![0; if span == Span::Ever { 0 } else { DAY + 1 }],
            frames: Vec::new(),
        }
    }

    /// Return the real decision's counts and the historical shadow's counts.
    /// `followed` is the lookback the rule is ranking its bands over.
    fn read(
        &mut self,
        arrived: Option<u64>,
        t: usize,
        slots: usize,
        followed: usize,
    ) -> (&[u64; BANDS], &[u64; BANDS]) {
        let len = slots + 1; // The new menu and the oldest one must coexist.
        let Some(arrived) = arrived.map(u128::from) else {
            let current = self.frames.get(t % len).unwrap_or(&[0; BANDS]);
            return (current, current);
        };
        if self.frames.is_empty() {
            self.frames.resize(len, [0; BANDS]);
        }
        self.sum += match self.by {
            Measure::Mean => arrived,
            Measure::RootMeanSquare | Measure::PricedRms(_, _) => arrived * arrived,
        };
        let ticks = t + 1;
        // Until a span has passed, the measure is of everything shown.
        let over = match self.span {
            Span::Ever => ticks,
            Span::Last(span) => ticks.min(span),
            Span::Followed => ticks.min(followed),
        };
        let before = match self.sums.len() {
            0 => 0,
            day => {
                self.sums[ticks % day] = self.sum;
                self.sums[(ticks - over) % day]
            }
        };
        let (sum, over) = (self.sum - before, over as u128);
        self.frames[(t + 1) % len] = self
            .multiples
            .map(|ratio| self.by.workers(sum, over, ratio));
        (&self.frames[(t + 1) % len], &self.frames[(t + 2) % len])
    }
}

/// Where a rule's bands get their counts of spare workers.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Menu {
    /// The counts built in.
    Counts,
    /// Multiples of a measure of the arrivals the rule has been shown.
    Measured(Measure, Ladder, Span),
}

/// The bills a rule ranks its lookbacks on when, at each day's end, it
/// picks the one to follow.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Choice {
    /// Every bill since its start.
    Start,
    /// The bills of the day just ended.
    Day,
    /// The bills since its pick last changed.
    Change,
}

/// What a rule's caller pays, in whole numbers of one unit: for a worker
/// held one tick, a job left waiting one tick, and a start begun. Only
/// their ratios matter. No price is put on a stop.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Prices {
    pub(super) held: u64,
    pub(super) waited: u64,
    pub(super) started: u64,
}

impl Prices {
    /// A worker-tick and a waiting job-tick cost the same, and a start
    /// costs the rent of its warm-up alone: the bill of every trial that
    /// states no prices.
    pub(super) const EVEN: Self = Self {
        held: 1,
        waited: 1,
        started: 0,
    };

    /// What ticks that did `did` cost at these prices.
    pub(super) fn bill(self, did: Did) -> u128 {
        u128::from(self.held) * did.paid
            + u128::from(self.waited) * did.waited
            + u128::from(self.started) * did.started
    }
}

/// What a rule does that the landed rule does not.
#[derive(Clone, Copy)]
pub(super) struct Changes {
    /// Its shadow pools use the ticks its own starts took, as the host
    /// measured them, in place of the figure told once.
    pub(super) starts: bool,
    /// Its shadow pools get their readings as late as it gets its own.
    pub(super) age: bool,
    pub(super) sizing: Sizing,
    /// Its shadow pools are set to the real pool's size and backlog when
    /// the pool is not the size it last asked for.
    pub(super) reset: bool,
    /// Project a late backlog through the capacity held since it was sampled.
    pub(super) project: bool,
    /// How to choose and size a hold from the delivered arrival history.
    pub(super) hold: Hold,
    /// Where its bands get their counts of spare workers.
    pub(super) menu: Menu,
    /// The bills it ranks its lookbacks on.
    pub(super) choice: Choice,
    /// What its caller pays. Its shadow pools are billed at these prices;
    /// a size it holds is still fitted at even ones.
    pub(super) prices: Prices,
}

pub(super) const LANDED: Changes = Changes {
    starts: false,
    age: false,
    sizing: Sizing::Backlog,
    reset: false,
    project: false,
    hold: Hold::Never,
    menu: Menu::Counts,
    choice: Choice::Start,
    prices: Prices::EVEN,
};

/// Candidates a rule with `changes` chooses among.
const fn candidates(changes: Changes) -> usize {
    let bands = match changes.sizing {
        Sizing::Both => BOTH,
        _ => BANDS,
    };
    bands + changes.hold.ranked() as usize
}

/// Shadow pools a rule with `changes` advances for each reading delivered.
pub(super) fn shadows(changes: Changes) -> usize {
    LOOKS + candidates(changes) + matches!(changes.hold, Hold::Daily) as usize
}

/// A host that begins at most `rate` starts a tick, each ready `ticks` later.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Launcher {
    pub(super) rate: u64,
    pub(super) ticks: u64,
}

impl Launcher {
    /// What one tick of a shadow pool asked for `next` workers did, with
    /// `pending` of those asked for earlier not yet begun and held too.
    pub(super) fn tick(
        self,
        pool: &mut Pool,
        pending: &mut u64,
        next: u64,
        t: u64,
        jobs: u64,
    ) -> Did {
        // Cancel unbegun seats first. Only begun seats enter Crew's warm-up.
        let begun = next.min(pool.held + self.rate);
        *pending = next - begun;
        let mut did = Did::default();
        pool.minute(Size::Fixed(begun), self.ticks, t, jobs, &mut did);
        did.paid += u128::from(*pending);
        did
    }

    /// What that tick pays at even prices.
    pub(super) fn bill(
        self,
        pool: &mut Pool,
        pending: &mut u64,
        next: u64,
        t: u64,
        jobs: u64,
    ) -> u128 {
        Prices::EVEN.bill(self.tick(pool, pending, next, t, jobs))
    }
}

/// What one tick of a shadow pool asked for `next` workers did. Given
/// `queue` and its count of workers not yet begun, it begins its starts
/// as that host does; otherwise all at once, each taking `warm` ticks.
fn ticked(
    pool: &mut Pool,
    pending: Option<&mut u64>,
    next: u64,
    warm: u64,
    queue: Option<Launcher>,
    t: u64,
    jobs: u64,
) -> Did {
    if let (Some(launcher), Some(pending)) = (queue, pending) {
        return launcher.tick(pool, pending, next, t, jobs);
    }
    let mut did = Did::default();
    pool.minute(Size::Fixed(next), warm, t, jobs, &mut did);
    did
}

/// Applied headcounts in the last `age` ticks, then one running sum per pool.
/// One cursor serves all pools in tick order; storage is lazy when disabled.
#[derive(Default)]
struct CapacityWindow {
    cells: Vec<u64>,
    slot: usize,
}

impl CapacityWindow {
    fn push(&mut self, age: usize, pools: usize, i: usize, held: u64) -> u64 {
        let end = age * pools;
        if self.cells.len() != end + pools {
            // The real pool collected one column before its first reading;
            // shadow pools start empty and only start once the age is known.
            let initial = self.cells.iter().sum();
            self.cells.resize(end + pools, 0);
            self.cells[end] = initial;
        }
        let old = std::mem::replace(&mut self.cells[self.slot * pools + i], held);
        self.cells[end + i] = self.cells[end + i] - old + held;
        self.cells[end + i]
    }

    fn next_tick(&mut self, age: usize) {
        self.slot = (self.slot + 1) % age;
    }
}

fn projected(mut r: Reading, age: usize, capacity: u64) -> Reading {
    let arrivals = r.previous.unwrap_or(0) * age as u64;
    r.waiting = (r.waiting + arrivals).saturating_sub(capacity);
    r
}

struct ShadowTick<'a> {
    arrived: u64,
    warm: u64,
    queue: Option<Launcher>,
    spares: &'a [u64; BANDS],
    horizon: u64,
    slots: usize,
    reseat: Option<(u64, u64)>,
    request: Option<u64>,
    steady: Option<u64>,
    bill_day: bool,
}

/// The rule over `B` of the eleven candidates.
pub(super) struct Rule<const B: usize, const REQUEST_SIZE: bool = false> {
    // Store only the switches read after construction. The unmeasured
    // decision need not capture a menu or its tag.
    measure_starts: bool,
    age_shadows: bool,
    reset: bool,
    project: bool,
    hold: Hold,
    /// What its caller pays for what its shadow pools do.
    prices: Prices,
    cursor: Cursor,
    /// Where its bands begin among the ten.
    first: usize,
    /// How many of its candidates are bands. One that holds comes after.
    bands: usize,
    /// The candidate in force, counted among its own.
    pick: usize,
    /// Ticks a start takes, as told once.
    told: u64,
    /// Ticks that passed before the first reading came: how old readings are.
    age: usize,
    /// What each shadow pool read and the candidate it followed, kept
    /// until that reading is as old as the rule's own.
    frames: Vec<Option<(Reading, usize)>>,
    /// The arrivals of the tick before the one the shadow pools are at.
    before: Option<u64>,
    /// The size last asked for, within the grant.
    asked: Option<u64>,
    /// The real pool's size and backlog when it was found moved.
    moved: Option<(u64, u64)>,
    /// Workers asked for but not yet begun, by shadow pool. Empty unless
    /// the shadow pools queue their starts.
    pending: Vec<u64>,
    capacity: CapacityWindow,
    shadow_capacity: CapacityWindow,
    /// The last day of arrivals the shadow pools were fed, the oldest
    /// overwritten first.
    shown: Vec<u64>,
    /// The latest fitted steady size, from the bill or the busiest hour.
    steady: Option<u64>,
    /// Shadow pool-ticks advanced, then historical ticks scanned to fit sizes.
    work: [usize; 2],
    /// Past sizes to hold, only when holding is enabled and readings are delayed.
    steadies: Vec<Option<u64>>,
    /// The shadow pool that holds, when holding is by the day, and the
    /// workers it asked for but has not begun.
    holder: Option<(Pool, u64)>,
    /// What that pool paid so far today, then what each lookback's pool
    /// paid over the same ticks.
    today: (u128, [u128; LOOKS]),
    /// Whether the rule holds today.
    holding: bool,
}

impl<const B: usize, const REQUEST_SIZE: bool> Rule<B, REQUEST_SIZE> {
    /// `B` must be the number of candidates `changes` chooses among.
    pub(super) fn new(told: u64, changes: Changes) -> Self {
        assert_eq!(B, candidates(changes));
        Self {
            measure_starts: changes.starts,
            age_shadows: changes.age,
            reset: changes.reset,
            project: changes.project,
            hold: changes.hold,
            prices: changes.prices,
            cursor: Cursor::with_stations(told, B),
            first: if changes.sizing == Sizing::Due {
                BANDS
            } else {
                0
            },
            bands: B - usize::from(changes.hold.ranked()),
            pick: START,
            told,
            age: 0,
            frames: Vec::new(),
            before: None,
            asked: None,
            moved: None,
            pending: Vec::new(),
            capacity: CapacityWindow::default(),
            shadow_capacity: CapacityWindow::default(),
            shown: Vec::new(),
            steady: None,
            work: [0; 2],
            steadies: Vec::new(),
            holder: (changes.hold == Hold::Daily).then(|| (Pool::with_warmup(told as usize), 0)),
            today: (0, [0; LOOKS]),
            holding: false,
        }
    }

    /// Where candidate `index` of this rule is among the eleven.
    fn among(&self, index: usize) -> usize {
        if index < self.bands {
            self.first + index
        } else {
            BOTH
        }
    }

    /// Whether the band in force is sized with the arrivals due.
    pub(super) fn on_due(&self) -> bool {
        (BANDS..BOTH).contains(&self.among(self.pick))
    }

    /// Whether the rule is holding in place of following a band.
    pub(super) fn on_hold(&self) -> bool {
        self.holding || self.among(self.pick) == BOTH
    }

    /// Shadow pool-ticks advanced so far, then arrival ticks scanned across fits.
    pub(super) fn work(&self) -> [usize; 2] {
        self.work
    }

    /// The size there is to hold, once one has been fitted.
    pub(super) fn steady(&self) -> Option<u64> {
        self.steady
    }
    /// Pending move and first band's state for tracing one outside command.
    pub(super) fn move_sample(&self) -> (Option<(u64, u64)>, &Pool) {
        (self.moved, self.cursor.first_pool())
    }

    /// The pool's next size. Given `queue`, the shadow pools begin their
    /// starts as that host does in place of all at once.
    pub(super) fn tick(
        &mut self,
        held: u64,
        reading: Option<Reading>,
        starts: Starts,
        queue: Option<Launcher>,
    ) -> u64 {
        self.tick_with_menu(held, reading, starts, queue, None)
    }

    fn tick_with_menu(
        &mut self,
        held: u64,
        reading: Option<Reading>,
        starts: Starts,
        queue: Option<Launcher>,
        menu: Option<&mut MeasuredMenu>,
    ) -> u64 {
        let next = self.choose::<false>(held, reading, starts, queue, menu, |_, _| HORIZON);
        self.asked = Some(next.min(GRANT));
        next
    }

    /// A single-level rule applies the winning band. A parent can instead
    /// keep that band to try on other backlogs without updating the rule twice.
    fn choose<const SPARE_ONLY: bool>(
        &mut self,
        held: u64,
        reading: Option<Reading>,
        starts: Starts,
        queue: Option<Launcher>,
        menu: Option<&mut MeasuredMenu>,
        clearing: impl FnOnce(usize, u64) -> u64,
    ) -> u64 {
        // Nobody tells the rule that something else sized the pool. It
        // sees that the pool is not the size it last asked for.
        let outside = self.reset && self.asked.is_some_and(|asked| asked != held);
        match reading {
            None => {
                self.age += 1;
                if self.project {
                    self.capacity.cells.push(held);
                }
                held
            }
            Some(r) => {
                let (current, historical) = match menu {
                    Some(menu) => menu.read(
                        r.previous,
                        self.cursor.now,
                        if self.age_shadows { self.age + 1 } else { 1 },
                        self.cursor.window(),
                    ),
                    None => (&STATIONS, &STATIONS),
                };
                // Both the actual request and its ranking shadows use this
                // reading's delay estimate. A start not yet measured uses the hint.
                let warm = match starts.count {
                    n if self.measure_starts && n > 0 => (2 * starts.ticks + n) / (2 * n),
                    _ => self.told,
                };
                let horizon = clearing(self.age, warm);
                if let Some(arrived) = r.previous {
                    self.observe(arrived, warm, queue, historical, horizon);
                }
                if outside {
                    self.moved = Some((held, r.waiting));
                }
                let r = if self.project && self.age != 0 {
                    let work = self.capacity.push(self.age, 1, 0, held);
                    self.capacity.next_tick(self.age);
                    projected(r, self.age, work)
                } else {
                    r
                };
                match self.steady {
                    Some(size) if self.holding => size,
                    _ if SPARE_ONLY => current[self.among(self.pick)],
                    steady => candidate(current, self.among(self.pick), held, r, steady, horizon),
                }
            }
        }
    }

    /// One more tick of every shadow pool, then the candidate they favour.
    fn observe(
        &mut self,
        arrived: u64,
        warm: u64,
        queue: Option<Launcher>,
        spares: &[u64; BANDS],
        horizon: u64,
    ) {
        let pools = B + LOOKS;
        let slots = if self.age_shadows { self.age + 1 } else { 1 };
        if self.frames.is_empty() {
            self.frames = vec![None; slots * pools];
            if self.hold != Hold::Never && slots > 1 {
                self.steadies = vec![None; slots];
            }
        }
        let t = self.cursor.now;
        let moved = self.moved.take();
        let steady = self.steady;
        // The experiment sends a one-tick request through the usual starter;
        // the old reset replaces the entire shadow state. Choose once per
        // reading. Existing callers compile with REQUEST_SIZE = false.
        let (reseat, request) = if REQUEST_SIZE {
            (None, moved.map(|(held, _)| held))
        } else {
            (moved, None)
        };
        // The size there was to hold when the rule's own reading was taken.
        let was = if self.steadies.is_empty() {
            steady
        } else {
            self.steadies[t % slots] = steady;
            self.steadies[(t + 1) % slots]
        };
        let bill_day = self.holder.is_some() && was.is_some();
        self.settle_shadows(ShadowTick {
            arrived,
            warm,
            queue,
            spares,
            horizon,
            slots,
            reseat,
            request,
            steady: was,
            bill_day,
        });
        let holder = self.holder.as_mut().zip(was);
        let prices = self.prices;
        if let Some(((pool, pending), size)) = holder {
            if let Some((held, waiting)) = reseat {
                pool.reseat(held, waiting - arrived);
                *pending = 0;
            }
            let pending = queue.map(|_| pending);
            self.today.0 += prices.bill(ticked(
                pool,
                pending,
                request.unwrap_or(size),
                warm,
                queue,
                t as u64,
                arrived,
            ));
        }
        self.work[0] += pools + usize::from(bill_day);
        self.before = Some(arrived);
        if self.hold != Hold::Never {
            self.observe_hold(arrived);
        }
        if self.cursor.now >= DAY {
            self.pick = self.cursor.favoured_index();
        }
    }

    fn settle_shadows(&mut self, tick: ShadowTick<'_>) {
        let ShadowTick {
            arrived,
            warm,
            queue,
            spares,
            horizon,
            slots,
            reseat,
            request,
            steady: was,
            bill_day,
        } = tick;
        let (t, first, bands, before) = (self.cursor.now, self.first, self.bands, self.before);
        let pools = B + LOOKS;
        let frames = &mut self.frames;
        let pending = &mut self.pending;
        if queue.is_some() && pending.is_empty() {
            pending.resize(pools, 0);
        }
        let looks = &mut self.today.1;
        let prices = self.prices;
        self.cursor.settle(|i, pool, index| {
            let past_capacity = if self.project && slots > 1 {
                let previous = pool.held + pending.get(i).copied().unwrap_or(0);
                Some(self.shadow_capacity.push(slots - 1, pools, i, previous))
            } else {
                None
            };
            if let Some((held, waiting)) = reseat {
                // The reading that showed the move already held these arrivals.
                pool.reseat(held, waiting - arrived);
                if let Some(n) = pending.get_mut(i) {
                    *n = 0;
                }
            }
            let reading = Reading {
                waiting: pool.waiting + arrived,
                previous: before,
            };
            let among = if index < bands { first + index } else { BOTH };
            frames[t % slots * pools + i] = Some((reading, among));
            // Until a reading as old as the rule's own exists a pool holds, as the rule does.
            let held = pool.held + pending.get(i).copied().unwrap_or(0);
            let next = request.unwrap_or_else(|| {
                frames[(t + 1) % slots * pools + i].map_or(held, |(old, index)| {
                    let r = past_capacity.map_or(old, |n| projected(old, slots - 1, n));
                    candidate(spares, index, held, r, was, horizon)
                })
            });
            let bill = prices.bill(ticked(
                pool,
                pending.get_mut(i),
                next,
                warm,
                queue,
                t as u64,
                arrived,
            ));
            if bill_day && i >= B {
                looks[i - B] += bill;
            }
            bill
        });
        if self.project && slots > 1 {
            self.shadow_capacity.next_tick(slots - 1);
        }
    }

    fn observe_hold(&mut self, arrived: u64) {
        let now = self.cursor.now;
        match self.shown.get_mut((now - 1) % DAY) {
            Some(oldest) => *oldest = arrived,
            None => self.shown.push(arrived),
        }
        if now.is_multiple_of(HOUR) {
            let (newer, older) = self.shown.split_at(now % DAY);
            self.steady = Some(if self.hold == Hold::BusiestHour {
                self.work[1] += self.shown.len();
                hourly_size(older.iter().chain(newer), 1)
            } else {
                cheapest(older, newer, self.steady, &mut self.work[1]).min(GRANT)
            });
        }
        if now.is_multiple_of(DAY) && self.hold == Hold::Daily {
            // The lookback now in force is the one the rule follows today.
            let window = self.cursor.window();
            let rule = (0..LOOKS).find(|&rule| look(rule) == window).unwrap();
            let (held, followed) = (self.today.0, self.today.1[rule]);
            self.holding = held > 0 && held < followed;
            self.today = (0, [0; LOOKS]);
        }
    }
}

/// `rule` as a decision. `after` runs once each tick has been decided.
fn deciding<const B: usize>(
    mut rule: Rule<B>,
    menu: Menu,
    mut after: impl FnMut(&mut Rule<B>) + 'static,
) -> Decide {
    match menu {
        Menu::Counts => Box::new(move |_, held, reading, starts| {
            let next = rule.tick(held, reading, starts, None);
            after(&mut rule);
            next
        }),
        Menu::Measured(by, ladder, span) => {
            let mut menu = MeasuredMenu::new(by, ladder, span);
            Box::new(move |_, held, reading, starts| {
                let next = rule.tick_with_menu(held, reading, starts, None, Some(&mut menu));
                after(&mut rule);
                next
            })
        }
    }
}

/// One whole three-change governor recommending a band to the parent.
pub(super) struct BandGovernor {
    rule: Rule<BANDS>,
    menu: Option<MeasuredMenu>,
}

impl BandGovernor {
    pub(super) fn new(told: u64, menu: Menu) -> Self {
        Self {
            rule: Rule::new(told, super::kept::THREE),
            menu: match menu {
                Menu::Counts => None,
                Menu::Measured(by, ladder, span) => Some(MeasuredMenu::new(by, ladder, span)),
            },
        }
    }

    pub(super) fn spare(
        &mut self,
        applied: Option<u64>,
        held: u64,
        reading: Option<Reading>,
        starts: Starts,
    ) -> u64 {
        // Rejecting this governor's advice isn't an outside move. Compare
        // the observed size to the single command the parent actually sent.
        self.rule.asked = applied;
        self.rule
            .choose::<true>(held, reading, starts, None, self.menu.as_mut(), |_, _| {
                HORIZON
            })
    }
}

/// The measured backlog governor, with one clearing horizon shared by
/// the real decision and the shadow decisions made from that delivery.
pub(super) fn clearing_rule(
    told: u64,
    mut clearing: impl FnMut(usize, u64) -> u64 + 'static,
) -> Decide {
    let changes = super::kept::RECOMMENDED;
    let mut rule = Rule::<BANDS>::new(told, changes);
    let Menu::Measured(by, ladder, span) = changes.menu else {
        unreachable!()
    };
    let mut menu = MeasuredMenu::new(by, ladder, span);
    Box::new(move |_, held, reading, starts| {
        let next =
            rule.choose::<false>(held, reading, starts, None, Some(&mut menu), &mut clearing);
        rule.asked = Some(next.min(GRANT));
        next
    })
}

/// The rule told `told` ticks a start, with `changes`. After each tick
/// `see` learns whether the band in force is sized with the arrivals due,
/// and the index of the lookback the rule follows.
fn watched(told: u64, changes: Changes, see: impl FnMut(bool, usize) + 'static) -> Decide {
    fn of<const B: usize>(
        told: u64,
        changes: Changes,
        mut see: impl FnMut(bool, usize) + 'static,
    ) -> Decide {
        let rule = Rule::<B>::new(told, changes);
        // Only the lookback reporter needs to index the window table.
        let mut seen = move |rule: &Rule<B>| see(rule.on_due(), rule.cursor.lookback_index());
        // Only a rule that forgets carries the step that does it.
        match changes.choice {
            Choice::Start => deciding(rule, changes.menu, move |rule| seen(rule)),
            Choice::Day => deciding(rule, changes.menu, move |rule| {
                // The day's pick is made: the next ranks the day to come.
                if rule.cursor.now.is_multiple_of(DAY) {
                    rule.cursor.forget();
                }
                seen(rule)
            }),
            Choice::Change => {
                let mut followed = rule.cursor.lookback_index();
                deciding(rule, changes.menu, move |rule| {
                    let current = rule.cursor.lookback_index();
                    if current != followed {
                        followed = current;
                        rule.cursor.forget();
                    }
                    seen(rule)
                })
            }
        }
    }
    match (changes.sizing == Sizing::Both, changes.hold.ranked()) {
        (false, false) => of::<BANDS>(told, changes, see),
        (false, true) => of::<{ BANDS + 1 }>(told, changes, see),
        (true, false) => of::<BOTH>(told, changes, see),
        (true, true) => of::<{ BOTH + 1 }>(told, changes, see),
    }
}

/// The rule told `told` ticks a start, with `changes`. After each tick
/// `see` learns whether the band in force is sized with the arrivals due.
pub(super) fn watching(told: u64, changes: Changes, mut see: impl FnMut(bool) + 'static) -> Decide {
    watched(told, changes, move |due, _| see(due))
}

/// The rule told `told` ticks a start, with `changes`. After each tick
/// `see` learns the lookback the rule follows.
pub(super) fn following(
    told: u64,
    changes: Changes,
    mut see: impl FnMut(usize) + 'static,
) -> Decide {
    watched(told, changes, move |_, index| see(look(index)))
}

/// The rule told `told` ticks a start, with `changes`.
pub(super) fn rule(told: u64, changes: Changes) -> Decide {
    watching(told, changes, |_| {})
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[ignore = "requires the prepared Google recording"]
    fn measured_bands_round_the_final_product() {
        // Exact rational mean and 80-decimal RMS references for the same prefix.
        let days = crate::google_minutes().unwrap();
        let jobs = days[..1512].iter().copied();
        for (by, expected) in [
            (
                Measure::Mean,
                [[7, 9, 14, 19, 22], [8, 11, 14, 18, 24], [5, 9, 14, 23, 36]],
            ),
            (
                Measure::RootMeanSquare,
                [
                    [7, 11, 16, 21, 26],
                    [9, 12, 16, 21, 28],
                    [6, 10, 16, 26, 42],
                ],
            ),
        ] {
            for (ladder, counts) in [Ladder::Proportions, Ladder::Plastic, Ladder::Golden]
                .into_iter()
                .zip(expected)
            {
                let mut menu = MeasuredMenu::new(by, ladder, Span::Ever);
                for (t, n) in jobs.clone().enumerate() {
                    let (now, _) = menu.read(Some(n), t, 1, DAY);
                    if t == 1511 {
                        assert_eq!(*now, counts);
                    }
                }
            }
        }
    }

    #[test]
    fn rms_rounds_the_final_product_at_and_around_the_tie() {
        // [0, 0, 0, 5] has RMS 2.5; brackets distinguish a tie from near misses.
        for (squares, want) in [(24, 2), (25, 3), (26, 3)] {
            assert_eq!(Measure::RootMeanSquare.workers(squares, 4, (1, 1)), want);
        }
        // At (hold, wait, start)=(1,1,4) on an instant host, t=2 and
        // the start-fee multiplier is sqrt(3). RMS([0,0,0,1])=1/2:
        // round(sqrt(3)/2)=1; rounding 1/2 first would yield 2.
        assert_eq!(Measure::PricedRms(6, 2).workers(1, 4, (1, 1)), 1);
    }

    #[test]
    fn all_backlog_bands_can_leave_the_same_queue() {
        // Every arrival count in the RMS window is 32.
        let spares = Ladder::Proportions
            .multiples()
            .map(|ratio| Measure::RootMeanSquare.workers(32 * 32, 1, ratio));
        let sizes = |q: u64| {
            let reading = Reading {
                waiting: 32 + q,
                previous: Some(32),
            };
            std::array::from_fn(|i| candidate(&spares, i, 32, reading, None, HORIZON))
        };
        assert_eq!(sizes(0)[0], 31);
        for q in 1..=32 {
            assert_eq!(sizes(q), [32; BANDS]);
        }
        assert_eq!(sizes(33), [33; BANDS]);
    }

    #[test]
    fn the_exact_stations_give_the_built_in_counts_at_a_measure_of_fifteen() {
        // 1/supersilver, 1/supergolden, unity, plastic and golden.
        let named = [0.453398, 0.682328, 1.0, 1.324718, 1.618034];
        let multiples = Ladder::Stations.multiples();
        assert_eq!(multiples[START].0, multiples[START].1);
        let middle = u128::from(STATIONS[START]);
        for (band, ratio) in multiples.into_iter().enumerate() {
            // Half a unit in the sixth decimal place: the rounded digits must match.
            assert!((ratio.0 as f64 / ratio.1 as f64 - named[band]).abs() < 0.5e-6);
            let mean = Measure::Mean.workers(middle, 1, ratio);
            let root = Measure::RootMeanSquare.workers(middle * middle, 1, ratio);
            assert_eq!([mean, root], [STATIONS[band]; 2]);
        }
    }

    #[test]
    fn measured_shadow_matches_a_causal_fixed_band() {
        let jobs = crate::tests::stimulus(180);
        for delay in [0usize, 1, 4, 16] {
            let mut rule = Rule::<BANDS>::new(
                0,
                Changes {
                    age: true,
                    ..LANDED
                },
            );
            let mut menu = MeasuredMenu::new(Measure::Mean, Ladder::Proportions, Span::Ever);
            let mut deliver =
                |reading| rule.tick_with_menu(0, reading, Starts::default(), None, Some(&mut menu));
            for _ in 0..delay {
                deliver(None);
            }
            deliver(Some(Reading {
                waiting: jobs[0],
                previous: None,
            }));
            let (mut workers, mut waiting) = (0u64, 0u64);
            let mut backlog = Vec::new();
            for (t, &n) in jobs.iter().enumerate() {
                waiting += n;
                backlog.push(waiting);
                if let Some(k) = t.checked_sub(delay) {
                    // The reading stamped k includes jobs[k] in its backlog,
                    // but names only jobs[k-1] as a delivered arrival count.
                    let spare = if k == 0 {
                        0
                    } else {
                        (14 * jobs[..k].iter().sum::<u64>() + 15 * k as u64) / (30 * k as u64)
                    };
                    let needed = backlog[k].div_ceil(HORIZON);
                    workers = workers.clamp(needed, needed + spare);
                }
                waiting = waiting.saturating_sub(workers);
                rule.tick_with_menu(
                    0,
                    Some(Reading {
                        waiting: 0,
                        previous: Some(n),
                    }),
                    Starts::default(),
                    None,
                    Some(&mut menu),
                );
                let pool = rule.cursor.first_pool();
                assert_eq!(
                    (pool.held, pool.waiting),
                    (workers, waiting),
                    "age {delay}, tick {t}"
                );
            }
        }
    }

    #[test]
    fn measured_span_counts_only_its_own_arrivals() {
        // Three days of uneven arrivals, so the day of sums wraps twice.
        let jobs: Vec<u64> = (0..3 * DAY as u64).map(|t| t * t % 97).collect();
        // The starting band keeps the measure itself: here the mean, to the
        // nearest worker with half a worker rounded up.
        let mean = |seen: &[u64]| {
            let (sum, n) = (seen.iter().sum::<u64>(), seen.len() as u64);
            (2 * sum + n) / (2 * n)
        };
        for span in [1, 5, DAY] {
            let menu = |span| MeasuredMenu::new(Measure::Mean, Ladder::Proportions, span);
            let (mut last, mut followed) = (menu(Span::Last(span)), menu(Span::Followed));
            for (t, &n) in jobs.iter().enumerate() {
                let seen = mean(&jobs[(t + 1).saturating_sub(span)..=t]);
                assert_eq!(last.read(Some(n), t, 1, DAY).0[START], seen);
                assert_eq!(followed.read(Some(n), t, 1, span).0[START], seen);
            }
        }
    }

    #[test]
    fn forgetting_ranks_the_lookbacks_on_the_day_just_ended() {
        // The shortest lookback's pool pays nothing on day one and 5 a tick
        // on day two; the longest's pays 10, then nothing. Over both days
        // the shortest has paid less; over the second, the longest.
        let (short, long) = (BANDS, BANDS + LOOKS - 1);
        let (mut keeps, mut forgets) = (
            Cursor::with_stations(0, BANDS),
            Cursor::with_stations(0, BANDS),
        );
        for day in 0..2 {
            let bill = |i: usize, _: &mut Pool, _: usize| match (i == short, i == long, day) {
                (true, _, 0) | (_, true, 1) => 0,
                (true, _, _) => 5,
                _ => 10,
            };
            for _ in 0..DAY {
                keeps.settle(bill);
                forgets.settle(bill);
            }
            forgets.forget();
        }
        assert_eq!(
            (keeps.window(), forgets.window()),
            (look(0), look(LOOKS - 1))
        );
    }

    #[test]
    fn ranked_hold_uses_the_busiest_contiguous_hour_for_shadow_and_command() {
        // Six pairs of 40 straddle hour boundaries. The peak hour has 80
        // jobs (2 workers), an aligned hour 40 (1), and the cheapest fit is 4.
        for (hold, size) in [(Hold::BusiestHour, 2), (Hold::Ranked, 4)] {
            let mut rule = Rule::<{ BANDS + 1 }>::new(0, Changes { hold, ..LANDED });
            let (mut held, mut waiting, mut previous) = (0, 0, None);
            for t in 0..DAY + 2 {
                let jobs = if matches!(t % 240, 119 | 120) { 40 } else { 0 };
                waiting += jobs;
                held = rule.tick(
                    held,
                    Some(Reading { waiting, previous }),
                    Starts::default(),
                    None,
                );
                waiting = waiting.saturating_sub(held);
                previous = Some(jobs);
            }
            assert!(rule.on_hold());
            assert_eq!(held, size, "command sent to the real pool");
            // Inspect the headcount actually used by the candidate in the
            // ranking, not just the fit stored for the real pool.
            rule.cursor.settle(|i, pool, _| {
                if i == BANDS {
                    assert_eq!(pool.held, size, "headcount that incurred the shadow bill");
                }
                0
            });
        }
    }

    #[test]
    fn the_walk_stops_at_the_cheapest_steady_size() {
        // Uneven arrivals from a fixed multiplier, and the two flat days.
        let mut seed = 1u64;
        let mut uneven = || {
            seed = seed
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            (seed >> 59) * (seed >> 62)
        };
        let days = [(0..300).map(|_| uneven()).collect(), vec![0; 9], vec![7; 9]];
        for day in days {
            let bill = |size| steady_bill(day.iter(), size);
            let least = (0..=100).map(bill).min().unwrap();
            // From the mean, from above and from below, and split anywhere.
            for from in [None, Some(100), Some(0)] {
                let (older, newer) = day.split_at(day.len() / 3);
                assert_eq!(bill(cheapest(older, newer, from, &mut 0)), least);
            }
        }
    }
}
