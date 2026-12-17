//! Keep many tasks under one hard spending rate when no call knows its cost
//! in advance: when a call may start, who takes it, and what each choice
//! costs in overshoot, idle allowance and waiting.
//!
//! ```sh
//! cargo run --offline --release --example throttle
//! cargo run --offline --release --example throttle -- files examples/support/snapshot docs/proofs
//! ```

use std::error::Error;

use morph::split::Weights;

#[path = "throttle/file_report.rs"]
mod file_report;
#[path = "budget/lines.rs"]
mod lines;
#[path = "throttle/pauses.rs"]
mod pauses;
#[path = "support/snapshot.rs"]
pub mod snapshot;
// Shared with the budget experiment, which uses every item.
#[allow(dead_code)]
#[path = "budget/rules.rs"]
mod rules;
#[cfg(test)]
#[path = "throttle/tests.rs"]
mod tests;

use lines::load;
use rules::{Meter, Rule, Sharing, Zero};

/// Shares are whole numbers of this total; allowances are kept in units of
/// one spent unit over it.
const WHOLE: u64 = 1 << 16;
/// The largest call in the made-up runs, in spent units.
const CAP: u64 = 64;
/// Allowance arriving each tick, in spent units.
const RATE: u64 = 100;
/// The smallest burst cap at which reserving discards nothing while a task
/// has work: one largest call less one unit, plus one tick of allowance.
const BURST: u64 = CAP + RATE - 1;
const TICKS: u64 = 10_000;
const TASKS: usize = 8;
/// Ticks in a fixed window, and in the moving stretch reported beside it.
const WINDOW: u64 = 10;
const WIDE_BURST: u64 = 2 * RATE * WINDOW - 1;

#[derive(Clone, Copy)]
enum Admit {
    /// Start a call only when the allowance covers the largest call.
    Reserve,
    /// Start a call whenever any allowance is left; the call may overdraw.
    Debt,
    /// Count spending in fixed windows of this many ticks; start a call
    /// while the count is below the window's allowance. Nothing carries over.
    Window(u64),
}

/// The tasks, who shares an allowance with whom, and when they have work.
struct Load<'a> {
    weights: &'a [f64],
    /// The allowance group of each task. One group is one shared allowance.
    groups: &'a [usize],
    /// The cost of a task's call number `k` from zero; None when it has none left.
    calls: &'a dyn Fn(usize, u64) -> Option<u64>,
    /// Whether a task may work in a tick.
    open: &'a dyn Fn(usize, u64) -> bool,
    /// Allowance arriving in a tick.
    rate: &'a dyn Fn(u64) -> u64,
    /// The largest call, and the burst cap of a group holding everything.
    cap: u64,
    burst: u64,
    ticks: u64,
}

struct Report {
    spent: u64,
    allowed: u64,
    /// The most by which spending over any run of whole ticks passed the
    /// burst cap plus the allowance that arrived after the run's first tick;
    /// negative when no run came that close.
    excess: i64,
    /// The most spent in one tick, and in any `WINDOW` consecutive ticks.
    tick_most: u64,
    stretch_most: u64,
    /// Spending in each fixed stretch of `WINDOW` ticks from tick zero.
    stretches: Vec<u64>,
    /// Allowance thrown away at a cap or a window's end although some task
    /// still had work when the tick before ended, in spent units rounded down.
    discarded: u64,
    /// The most allowance left unspent at the end of a tick in which some
    /// task still had work, in spent units rounded down.
    held: u64,
    /// Each task's longest wait: the most ticks it ended with work still to
    /// do between two of its calls, before its first, or after its last.
    waits: Vec<u64>,
    /// The tick after which no task had a call left, if that happened.
    finished: Option<u64>,
    /// Ticks simulated: up to the finish, else the whole length of the run.
    ticks: u64,
    /// The most allowance the arrangement can have in hand at once: the sum
    /// of its burst caps, or the largest allowance of one fixed window.
    cap: u64,
    /// Some task with calls to make can never start one, however long the
    /// run: no allowance arrives for it, or its burst cap is below the
    /// largest call, which reserving waits for.
    stuck: bool,
    /// Calls each task made.
    calls: Vec<u64>,
    meter: Meter,
}

struct Group {
    width: u64,
    /// Allowance in hand, in units of `1 / WHOLE`.
    level: i64,
    cap: i64,
    /// What is left of a fixed window's allowance, in the same units.
    window: i64,
    sharing: Sharing,
    ends: Option<Vec<u64>>,
}

fn ends(weights: &[f64], keep: impl Fn(usize) -> bool) -> Option<Vec<u64>> {
    let kept: Vec<f64> = weights
        .iter()
        .enumerate()
        .map(|(task, &weight)| if keep(task) { weight } else { 0.0 })
        .collect();
    Some(Weights::of(&kept)?.ends(WHOLE).collect())
}

/// `zero` says what becomes of the balance of a task with nothing to do.
fn simulate_with(admit: Admit, rule: Rule, load: &Load, zero: Zero) -> Option<Report> {
    let tasks = load.weights.len();
    let whole = i64::try_from(WHOLE).ok()?;
    let mut groups = group_balances(rule, load, zero, whole)?;
    let mut report = initial_report(admit, load, &groups, whole);
    let mut calls = Calls {
        active: vec![false; tasks],
        taken: vec![0; tasks],
        pending: vec![0; tasks],
        shares: None,
    };
    let (mut drift, mut lowest, mut discarded, mut waited) = (0i64, i64::MAX, 0i64, false);
    let mut recent = vec![0u64; WINDOW as usize];
    for tick in 0..load.ticks {
        calls.open(load, &mut groups, tick);
        let arriving = allow(
            admit,
            load,
            &mut groups,
            tick,
            waited,
            &mut report,
            &mut discarded,
        )?;
        let spent = calls.spend(admit, load, &mut groups, &mut report, whole)?;
        report.spent += spent;
        report.tick_most = report.tick_most.max(spent);
        recent[(tick % WINDOW) as usize] = spent;
        report.stretch_most = report.stretch_most.max(recent.iter().sum());
        if tick % WINDOW == 0 {
            report.stretches.push(0);
        }
        *report.stretches.last_mut()? += spent;
        // Spending less allowance so far. A run that starts at this tick
        // does not count this tick's allowance against its spending.
        lowest = lowest.min(drift - arriving as i64);
        drift += spent as i64 - arriving as i64;
        report.excess = report.excess.max(drift - lowest - load.burst as i64);
        for task in (0..tasks).filter(|&task| calls.active[task]) {
            calls.pending[task] += 1;
        }
        waited = calls.active.iter().any(|&busy| busy);
        if waited {
            let left: i64 = groups
                .iter()
                .map(|group| group.available(admit).max(0))
                .sum();
            report.held = report.held.max((left / whole) as u64);
        } else if (0..tasks).all(|task| (load.calls)(task, calls.taken[task]).is_none()) {
            report.finished = Some(tick + 1);
            break;
        }
    }
    for (wait, pending) in report.waits.iter_mut().zip(calls.pending) {
        *wait = (*wait).max(pending);
    }
    report.ticks = report.finished.unwrap_or(load.ticks);
    report.discarded = (discarded / whole) as u64;
    report.calls = calls.taken;
    Some(report)
}

impl Group {
    fn available(&self, admit: Admit) -> i64 {
        if matches!(admit, Admit::Window(_)) {
            self.window
        } else {
            self.level
        }
    }
}

fn group_balances(rule: Rule, load: &Load, zero: Zero, whole: i64) -> Option<Vec<Group>> {
    let tasks = load.weights.len();
    let fixed = ends(load.weights, |_| true)?;
    let count = load.groups.iter().max()? + 1;
    Some(
        (0..count)
            .map(|group| {
                let width: u64 = (0..tasks)
                    .filter(|&task| load.groups[task] == group)
                    .map(|task| fixed[task] - task.checked_sub(1).map_or(0, |before| fixed[before]))
                    .sum();
                // A group holding everything gets the stated burst cap. A smaller
                // one keeps fractions of a unit, so it gets one largest call plus
                // its allowance for a tick rounded up.
                let cap = match width == WHOLE {
                    true => load.burst,
                    false => load.cap + ((load.rate)(0) * width).div_ceil(WHOLE),
                };
                Group {
                    width,
                    level: 0,
                    cap: cap as i64 * whole,
                    window: 0,
                    sharing: Sharing::with(rule, tasks, 1 + group as u64, zero),
                    ends: None,
                }
            })
            .collect(),
    )
}

fn initial_report(admit: Admit, load: &Load, groups: &[Group], whole: i64) -> Report {
    let tasks = load.weights.len();
    Report {
        spent: 0,
        allowed: 0,
        excess: i64::MIN,
        tick_most: 0,
        stretch_most: 0,
        stretches: Vec::new(),
        discarded: 0,
        held: 0,
        waits: vec![0; tasks],
        finished: None,
        ticks: load.ticks,
        cap: match admit {
            Admit::Window(_) => 0,
            _ => groups.iter().map(|group| group.cap).sum::<i64>() as u64 / WHOLE,
        },
        stuck: groups.iter().enumerate().any(|(index, group)| {
            let short = matches!(admit, Admit::Reserve) && group.cap < load.cap as i64 * whole;
            let works = |task: usize| load.groups[task] == index && (load.calls)(task, 0).is_some();
            (group.width == 0 || short) && (0..tasks).any(works)
        }),
        calls: Vec::new(),
        meter: Meter::new(tasks),
    }
}

fn allow(
    admit: Admit,
    load: &Load,
    groups: &mut [Group],
    tick: u64,
    waited: bool,
    report: &mut Report,
    discarded: &mut i64,
) -> Option<u64> {
    let arriving = (load.rate)(tick);
    report.allowed += arriving;
    for group in groups {
        let share = i64::try_from(arriving * group.width).ok()?;
        if let Admit::Window(ticks) = admit {
            if tick.is_multiple_of(ticks) {
                // The whole window's allowance is there from its start.
                *discarded += if waited { group.window.max(0) } else { 0 };
                let window: u64 = (tick..tick + ticks).map(load.rate).sum();
                group.window = i64::try_from(window * group.width).ok()?;
                report.cap = report.cap.max(window);
            }
            continue;
        }
        group.level += share;
        *discarded += if waited {
            (group.level - group.cap).max(0)
        } else {
            0
        };
        group.level = group.level.min(group.cap);
    }
    Some(arriving)
}

struct Calls {
    active: Vec<bool>,
    taken: Vec<u64>,
    pending: Vec<u64>,
    shares: Option<Vec<u64>>,
}

impl Calls {
    fn open(&mut self, load: &Load, groups: &mut [Group], tick: u64) {
        let mut changed = false;
        for (task, (active, &taken)) in self.active.iter_mut().zip(&self.taken).enumerate() {
            let now = (load.open)(task, tick) && (load.calls)(task, taken).is_some();
            changed |= now != *active;
            *active = now;
        }
        if changed {
            refresh(load, groups, &self.active, &mut self.shares);
        }
    }

    fn spend(
        &mut self,
        admit: Admit,
        load: &Load,
        groups: &mut [Group],
        report: &mut Report,
        whole: i64,
    ) -> Option<u64> {
        let mut spent = 0;
        for index in 0..groups.len() {
            loop {
                let group = &mut groups[index];
                let open = match admit {
                    Admit::Reserve => group.level >= load.cap as i64 * whole,
                    Admit::Debt => group.level > 0,
                    Admit::Window(_) => group.window > 0,
                };
                let (true, Some(ends)) = (open, group.ends.as_ref()) else {
                    break;
                };
                let task = group.sharing.pick(ends)?;
                let cost = (load.calls)(task, self.taken[task])?;
                group.sharing.charge(ends, task, cost)?;
                let paid = i64::try_from(cost).ok()? * whole;
                group.level -= paid;
                group.window -= paid;
                report.meter.count(self.shares.as_ref()?, task, cost);
                report.waits[task] = report.waits[task].max(self.pending[task]);
                (self.pending[task], self.taken[task], spent) =
                    (0, self.taken[task] + 1, spent + cost);
                if (load.calls)(task, self.taken[task]).is_none() {
                    self.active[task] = false;
                    refresh(load, groups, &self.active, &mut self.shares);
                }
            }
        }
        Some(spent)
    }
}

/// After the set of tasks with work changed: new shares for the meter and
/// for every group, and every group told which of its tasks have none.
fn refresh(load: &Load, groups: &mut [Group], active: &[bool], shares: &mut Option<Vec<u64>>) {
    *shares = ends(load.weights, |task| active[task]).or(shares.take());
    for (index, group) in groups.iter_mut().enumerate() {
        group.ends = ends(load.weights, |task| {
            active[task] && load.groups[task] == index
        });
        let Some(ends) = &group.ends else {
            continue;
        };
        for task in (0..active.len()).filter(|&task| !active[task] && load.groups[task] == index) {
            group.sharing.left(ends, task);
        }
    }
}

fn mix(mut z: u64) -> u64 {
    z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
    z ^ (z >> 31)
}

/// A made-up call: 1 to `CAP` units, the same spread for every task and the
/// same sequence for a task whatever the rules.
fn call(task: usize, turn: u64) -> Option<u64> {
    Some(1 + mix(((task as u64 + 1) << 40) ^ turn) % CAP)
}

fn golden() -> Vec<f64> {
    (0..TASKS)
        .map(|task| 0.618_033_988_749_894_9_f64.powi(task as i32))
        .collect()
}

#[derive(Clone, Copy)]
enum Work {
    /// Every task always has work.
    Busy,
    /// The task with the largest share has nothing to do from tick 2,500 to 5,000.
    OneIdle,
    /// Every task has work only in ticks 9 and 10 of every 20.
    Bursts,
    /// The rate halves at tick 5,000.
    Halves,
}

const WORKS: [(Work, &str); 4] = [
    (Work::Busy, "every task always has work"),
    (
        Work::OneIdle,
        "the largest share has nothing to do from tick 2500 to 5000",
    ),
    (
        Work::Bursts,
        "work exists only in ticks 9 and 10 of every 20",
    ),
    (Work::Halves, "the rate halves at tick 5000"),
];

fn open(work: Work, task: usize, tick: u64) -> bool {
    match work {
        Work::Busy | Work::Halves => true,
        Work::OneIdle => task != 0 || !(2_500..5_000).contains(&tick),
        Work::Bursts => matches!(tick % 20, 9 | 10),
    }
}

fn rate(work: Work, tick: u64) -> u64 {
    match work {
        Work::Halves if tick >= 5_000 => RATE / 2,
        _ => RATE,
    }
}

/// The arrangements compared: a name, the admission rule, and whether every
/// task has an allowance of its own.
const ARRANGEMENTS: [(&str, Admit, bool); 4] = [
    ("reserve", Admit::Reserve, false),
    ("debt", Admit::Debt, false),
    ("fixed window", Admit::Window(WINDOW), false),
    ("separate", Admit::Reserve, true),
];

/// The call that is ten times the stated largest in the oversize run: one
/// task's call number 1,000, which every arrangement must reach.
const HUGE: (usize, u64, u64) = (3, 1_000, 10 * CAP);

fn made_up(
    work: Work,
    admit: Admit,
    separate: bool,
    rule: Rule,
    burst: u64,
    huge: bool,
) -> Option<Report> {
    made_up_with(work, admit, separate, rule, burst, huge, Zero::Kept)
}

fn made_up_with(
    work: Work,
    admit: Admit,
    separate: bool,
    rule: Rule,
    burst: u64,
    huge: bool,
    zero: Zero,
) -> Option<Report> {
    let (weights, apart) = (golden(), (0..TASKS).collect::<Vec<_>>());
    simulate_with(
        admit,
        rule,
        &Load {
            weights: &weights,
            groups: if separate { &apart } else { &[0; TASKS] },
            calls: &|task, turn| match huge && (task, turn) == (HUGE.0, HUGE.1) {
                true => Some(HUGE.2),
                false => call(task, turn),
            },
            open: &|task, tick| open(work, task, tick),
            rate: &|tick| rate(work, tick),
            cap: CAP,
            burst,
            ticks: TICKS,
        },
        zero,
    )
}

/// The proved longest wait, in ticks, between two calls of a task that
/// always has work beside others that always have work, under an owed rule
/// with one shared allowance: `1 + ((behind + ahead) / share + cap - 1) / rate`,
/// rounded down. `limits` are the budget experiment's, in 840ths of a unit.
fn wait_limit(limits: (i128, i128), width: u64, cap: u64, rate: u64) -> u64 {
    let reach =
        (limits.0 + limits.1) * i128::from(WHOLE) + 840 * i128::from(cap - 1) * i128::from(width);
    (1 + reach / (840 * i128::from(width) * i128::from(rate))) as u64
}

/// The budget experiment's proved limits for an owed rule that looks ahead
/// `look` units among `tasks`, as (behind, ahead) in 840ths of a spent unit.
fn limits(tasks: usize, cap: u64, look: u64) -> (i128, i128) {
    let (cap, look) = (i128::from(cap), i128::from(look));
    let harmonic = |upto: usize| (1..=upto as i128).map(|k| 840 / k).sum::<i128>();
    let behind = look * (harmonic(tasks) - 840) + (cap - look) * harmonic(tasks - 1);
    (behind, 840 * cap - look * 840 / tasks as i128)
}

fn rules() -> [(Rule, &'static str); 6] {
    [
        (Rule::Owed(1), "charged after"),
        (Rule::Owed(CAP), "reserve, refund"),
        (Rule::Carry(TASKS as u64), "rotation, carry"),
        (Rule::Turns, "equal turns"),
        (Rule::Rotation, "strict rotation"),
        (Rule::Lottery, "lottery"),
    ]
}

/// `lead` holds any columns a table puts before the shared ones.
fn head(lead: &str, order: &str) {
    println!(
        "  {:<14}{lead}{:>9}{:>9}{:>9}{:>10}{:>11}{:>7}   wait of each task, {order} first",
        "", "spent", "excess", "tick", WINDOW, "discarded", "held"
    );
}

fn waits(report: &Report) -> String {
    report
        .waits
        .iter()
        .map(|wait| format!("{wait:>6}"))
        .collect()
}

fn row(name: &str, lead: &str, report: &Report) {
    let part = report.spent * 10_000 / report.allowed.max(1);
    println!(
        "  {name:<14}{lead}{:>5}.{:02}%{:>9}{:>9}{:>10}{:>11}{:>7}  {}",
        part / 100,
        part % 100,
        report.excess,
        report.tick_most,
        report.stretch_most,
        report.discarded,
        report.held,
        waits(report),
    );
}

/// The two-team run: a name, the admission rule, and the allowance group of
/// each task. Every row meets the same calls and the same idle spell.
const TEAMS: [(&str, Admit, [usize; 8]); 7] = [
    ("reserve", Admit::Reserve, [0; 8]),
    ("debt", Admit::Debt, [0; 8]),
    ("fixed window", Admit::Window(WINDOW), [0; 8]),
    ("team reserve", Admit::Reserve, [0, 0, 0, 0, 1, 1, 1, 1]),
    ("team debt", Admit::Debt, [0, 0, 0, 0, 1, 1, 1, 1]),
    (
        "team window",
        Admit::Window(WINDOW),
        [0, 0, 0, 0, 1, 1, 1, 1],
    ),
    ("separate", Admit::Reserve, [0, 1, 2, 3, 4, 5, 6, 7]),
];

fn team(admit: Admit, groups: &[usize; 8]) -> Option<Report> {
    team_with(admit, groups, Zero::Kept)
}

fn team_with(admit: Admit, groups: &[usize; 8], zero: Zero) -> Option<Report> {
    simulate_with(
        admit,
        Rule::Owed(1),
        &Load {
            weights: &[3.0, 3.0, 3.0, 3.0, 1.0, 1.0, 1.0, 1.0],
            groups,
            calls: &call,
            open: &|task, tick| task < 4 || !(2_500..5_000).contains(&tick),
            rate: &|_| RATE,
            cap: CAP,
            burst: BURST,
            ticks: TICKS,
        },
        zero,
    )
}

/// The proved most by which buckets holding `cap` between them can pass the
/// common limit of `BURST` plus arrivals. A reserving bucket spends at most
/// its own cap plus its own arrivals. A bucket that goes into debt spends
/// less than one largest call more, and the total is a whole number. A
/// fixed window has no such limit.
fn excess_limit(admit: Admit, cap: u64, buckets: u64) -> Option<i64> {
    let over = cap as i64 - BURST as i64;
    match admit {
        Admit::Reserve => Some(over),
        Admit::Debt => Some(over + (buckets * CAP) as i64 - 1),
        Admit::Window(_) => None,
    }
}

fn tables() -> Option<()> {
    arrangements()?;
    admission_limits()?;
    longest_waits()?;
    team_allowances()?;
    pauses::report()
}

fn arrangements() -> Option<()> {
    println!(
        "{TASKS} tasks with golden shares, 38.9% down to 1.3%, make calls of 1 to {CAP} units; a call's cost"
    );
    println!(
        "is known only when it ends. {RATE} units of allowance arrive each tick for {TICKS} ticks."
    );
    println!(
        "  reserve       one allowance, burst cap {BURST}; a call starts only when {CAP} units are in hand"
    );
    println!(
        "  debt          one allowance, burst cap {BURST}; a call starts when anything is in hand"
    );
    println!(
        "  fixed window  one count per {WINDOW} ticks; a call starts while the count is below the window's {}",
        RATE * WINDOW
    );
    println!(
        "  separate      an allowance for each task at its share of the rate, each with reserve"
    );
    println!("Who takes the next call: whoever is owed most, charged afterwards.");
    println!("  spent      part of all the allowance that arrived");
    println!(
        "  excess     most by which spending over any run of ticks passed {BURST} plus what arrived after"
    );
    println!("             the run's first tick; negative when no run came that close");
    println!(
        "  tick, {WINDOW}   most spent in one tick, and in any {WINDOW} consecutive ticks, in which {} arrive",
        RATE * WINDOW
    );
    println!(
        "  discarded  allowance thrown away although a task still had work when the tick before ended"
    );
    println!(
        "  held       most allowance unspent at the end of a tick in which a task still had work"
    );
    println!("  wait       most ticks a task ended with work still to do between two of its calls");
    println!(
        "proved for every load: reserve excess 0, held at most {}, discarded 0; debt excess at most {},",
        CAP - 1,
        CAP - 1
    );
    println!("held 0, discarded 0.");
    for (work, label) in WORKS {
        println!("\n{label}");
        head("", "largest share");
        for (name, admit, separate) in ARRANGEMENTS {
            row(
                name,
                "",
                &made_up(work, admit, separate, Rule::Owed(1), BURST, false)?,
            );
        }
        if matches!(work, Work::Bursts) {
            let rule = Rule::Owed(1);
            row(
                "reserve, wide",
                "",
                &made_up(work, Admit::Reserve, false, rule, WIDE_BURST, false)?,
            );
            println!(
                "  reserve, wide is reserve with a burst cap of {WIDE_BURST}; its excess is counted against {WIDE_BURST}."
            );
        }
    }
    Some(())
}

fn admission_limits() -> Option<()> {
    println!(
        "\nreserve with a burst cap of {}, one unit below the largest call, every task with work:",
        CAP - 1
    );
    head("", "largest share");
    let starved = made_up(
        Work::Busy,
        Admit::Reserve,
        false,
        Rule::Owed(1),
        CAP - 1,
        false,
    )?;
    row("reserve", "", &starved);
    if !starved.stuck {
        return None;
    }
    println!(
        "  no call can ever start: reserving waits for {CAP} in hand and the cap is {}. Each wait above is",
        CAP - 1
    );
    println!("  the length of the run, not a longest wait.");

    println!(
        "\nevery task always has work, but call {} of task {} costs {}, ten times the stated largest:",
        HUGE.1 + 1,
        HUGE.0 + 1,
        HUGE.2
    );
    println!(
        "  {:<14}{:>9}{:>22}{:>24}",
        "", "excess", "that task's wait", "longest other wait"
    );
    for (name, admit, separate) in ARRANGEMENTS {
        let report = made_up(Work::Busy, admit, separate, Rule::Owed(1), BURST, true)?;
        if report.calls[HUGE.0] <= HUGE.1 {
            return None;
        }
        let others = (0..TASKS)
            .filter(|&task| task != HUGE.0)
            .map(|task| report.waits[task])
            .max()?;
        println!(
            "  {name:<14}{:>9}{:>22}{:>24}",
            report.excess, report.waits[HUGE.0], others
        );
    }
    println!(
        "  every arrangement made that call. Without it the waits are {} and {} under reserve.",
        {
            made_up(
                Work::Busy,
                Admit::Reserve,
                false,
                Rule::Owed(1),
                BURST,
                false,
            )?
            .waits[HUGE.0]
        },
        {
            let report = made_up(
                Work::Busy,
                Admit::Reserve,
                false,
                Rule::Owed(1),
                BURST,
                false,
            )?;
            (0..TASKS)
                .filter(|&task| task != HUGE.0)
                .map(|task| report.waits[task])
                .max()?
        }
    );
    Some(())
}

fn longest_waits() -> Option<()> {
    let fixed = ends(&golden(), |_| true)?;
    let smallest = (0..TASKS)
        .map(|task| fixed[task] - task.checked_sub(1).map_or(0, |b| fixed[b]))
        .min()?;
    println!(
        "\nevery task always has work: longest wait of any task in ticks, by who takes the next call."
    );
    println!(
        "The smallest share earns a mean call of {:.1} units every {:.1} ticks.",
        (CAP + 1) as f64 / 2.0,
        (CAP + 1) as f64 / 2.0 * WHOLE as f64 / (smallest * RATE) as f64
    );
    println!(
        "  {:<16}{:>9}{:>9}{:>14}{:>12}   distance from share, behind / ahead",
        "", "reserve", "debt", "fixed window", "proved"
    );
    for (rule, label) in rules() {
        let mut cells = String::new();
        let mut meter = None;
        for (admit, width) in [
            (Admit::Reserve, 9),
            (Admit::Debt, 9),
            (Admit::Window(WINDOW), 14),
        ] {
            let report = made_up(Work::Busy, admit, false, rule, BURST, false)?;
            cells += &format!("{:>width$}", report.waits.iter().max()?);
            meter = meter.or(Some(report.meter));
        }
        let proved = match rule {
            Rule::Owed(look) => {
                wait_limit(limits(TASKS, CAP, look), smallest, CAP, RATE).to_string()
            }
            _ => "none".into(),
        };
        let meter = meter?;
        let most = |lags: &[i128]| lags.iter().copied().max().unwrap_or(0) as f64 / WHOLE as f64;
        println!(
            "  {label:<16}{cells}{proved:>12}{:>16.1} /{:>9.1}",
            most(&meter.behind),
            most(&meter.ahead)
        );
    }
    println!(
        "  proved: for the smallest share under reserve or debt while shares stay fixed and every task"
    );
    println!("  has work. Distance from share is in spent units, from the reserve run.");
    Some(())
}

fn team_allowances() -> Option<()> {
    println!(
        "\ntwo teams with 3/4 and 1/4 of the rate, four even tasks each; the small team has nothing"
    );
    println!(
        "to do from tick 2500 to 5000. Every row meets the same calls, and its excess is counted against"
    );
    println!(
        "the common limit of {BURST} whatever burst caps it has. team: an allowance for each team."
    );
    println!(
        "  cap    the most allowance the arrangement can hold at once: the sum of its burst caps, or"
    );
    println!("         one window's allowance");
    println!(
        "  limit  the proved most excess: cap less {BURST} under reserve; under debt one largest call more"
    );
    println!("         for each allowance, less one unit; none for a fixed window");
    head(&format!("{:>7}{:>8}", "cap", "limit"), "large team");
    for (name, admit, groups) in TEAMS {
        let report = team(admit, &groups)?;
        let buckets = groups.iter().max()? + 1;
        let limit = excess_limit(admit, report.cap, buckets as u64)
            .map_or("none".into(), |limit| limit.to_string());
        row(name, &format!("{:>7}{limit:>8}", report.cap), &report);
    }
    Some(())
}

/// How a run ended. A run cut off with calls left proves nothing about later
/// ticks; `Cannot` is a run in which some task can never start a call.
#[derive(Debug, PartialEq)]
enum End {
    Finished(u64),
    CutOff(u64),
    Cannot,
}

fn end(report: &Report) -> End {
    match report.finished {
        Some(tick) => End::Finished(tick),
        None if report.stuck => End::Cannot,
        None => End::CutOff(report.ticks),
    }
}

fn verdict(report: &Report, total: u64) -> String {
    let read = format!("{} of {total} bytes read", report.spent);
    match end(report) {
        End::Finished(tick) => format!("finished at tick {tick}"),
        End::CutOff(tick) => {
            format!("cut off at tick {tick} with {read}; that says nothing of later ticks")
        }
        End::Cannot => format!(
            "cannot finish however long it runs: {read} in {} ticks, and a call can never start",
            report.ticks
        ),
    }
}

/// The complete stretches of `WINDOW` ticks in a run, and the bytes and
/// ticks of a shorter last stretch if the run ended inside one.
fn stretches(report: &Report) -> (&[u64], Option<(u64, u64)>) {
    let complete = (report.ticks / WINDOW) as usize;
    let (whole, rest) = report
        .stretches
        .split_at(complete.min(report.stretches.len()));
    let last = rest.first().map(|&bytes| (bytes, report.ticks % WINDOW));
    (whole, last)
}

/// Bytes of allowance a tick in the file run.
const BYTE_RATE: u64 = 1_000;

fn main() -> Result<(), Box<dyn Error>> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match args.split_first() {
        Some((mode, folders)) if mode == "files" && !folders.is_empty() => {
            return file_report::files(folders);
        }
        Some(_) => return Err("usage: throttle [files FOLDER...]".into()),
        None => {}
    }
    tables().ok_or("a made-up run was refused")?;
    file_report::files(&["examples/support/snapshot".into()])
}
