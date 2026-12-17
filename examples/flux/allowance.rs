//! Give optional control work a finite allowance owned by the caller. Two
//! callers spend it at depths one to three, beside flat and fixed-cadence
//! schedules at the same cap: the Flux chooser of lookback rules and the
//! tour's order of required checks. Service never draws on the allowance.
#[path = "../revision/balance.rs"]
mod balance;
mod tour_input;
#[path = "../tour/traces.rs"]
mod traces;

use super::ranking::{following, pick, scored, shadows};
use super::throttle::{LOOKS, START, STATIONS, look as lookback};
use crate::{DAY, MOVES, Pool, WARM, Week, percent, step};
use balance::Balance;
use tour_input::{Revision, Traces};
use traces::prefer;

/// Optional control work a caller allows, in charged units.
struct Allowance {
    cap: u64,
    spent: u64,
    /// Units moved into reservations not yet closed.
    held: u64,
    refused: u32,
}

impl Allowance {
    fn new(cap: u64) -> Self {
        Self {
            cap,
            spent: 0,
            held: 0,
            refused: 0,
        }
    }

    /// Move authority for `units` into a reservation before any work runs,
    /// or refuse and spend nothing.
    fn reserve(&mut self, units: u64) -> Option<Reservation> {
        if units > self.cap - self.spent - self.held {
            self.refused += 1;
            return None;
        }
        self.held += units;
        Some(Reservation::new(units))
    }

    /// Charged units stay spent; the unused rest returns.
    fn close(&mut self, done: Reservation) {
        assert_eq!(done.lent, 0, "a forwarded reservation is still open");
        self.held -= done.units;
        self.spent += done.used;
        assert!(self.spent + self.held <= self.cap, "the cap was overrun");
    }
}

/// Permission to spend, kept apart from what was spent and what was applied.
struct Reservation {
    units: u64,
    used: u64,
    lent: u64,
}

impl Reservation {
    fn new(units: u64) -> Self {
        Self {
            units,
            used: 0,
            lent: 0,
        }
    }

    fn left(&self) -> u64 {
        self.units - self.used - self.lent
    }

    /// Charge one unit before its work runs; `false` stops the work there.
    fn charge(&mut self) -> bool {
        let free = self.left() > 0;
        self.used += u64::from(free);
        free
    }

    /// Pass part of this authority down. Forwarding is not a second expense.
    fn forward(&mut self, units: u64) -> Option<Reservation> {
        (units <= self.left()).then(|| {
            self.lent += units;
            Reservation::new(units)
        })
    }

    /// A child's charges become this reservation's; its unused units return.
    fn settle(&mut self, child: Reservation) {
        assert_eq!(child.lent, 0, "a forwarded reservation is still open");
        self.lent -= child.units;
        self.used += child.used;
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Arm {
    /// Depth one: the ordinary rule alone, with no optional work.
    Ordinary,
    /// Everything the unmetered schedule does, until the allowance refuses.
    Flat,
    /// Everything on every k-th decision, the smallest k that fits the cap.
    Cadence,
    /// Depth two: the rule in force and one more alternative.
    Two,
    /// Depth three: a charged choice of how to pick that alternative, its
    /// reservation forwarded to depth two.
    Three,
}

const ARMS: [Arm; 5] = [Arm::Ordinary, Arm::Flat, Arm::Cadence, Arm::Two, Arm::Three];

impl Arm {
    fn name(self) -> &'static str {
        match self {
            Arm::Ordinary => "depth one, no optional work",
            Arm::Flat => "flat, everything until refused",
            Arm::Cadence => "fixed cadence",
            Arm::Two => "depth two, one more alternative",
            Arm::Three => "depth three, chooses how to pick it",
        }
    }
}

/// Shares of the unmetered schedule's work a caller allows: 0, 1/6, 1/3, 1/2, 1.
const SHARES: [(u64, u64); 5] = [(0, 1), (1, 6), (1, 3), (1, 2), (1, 1)];

/// What depth three's choice costs, apart from the work it forwards.
const CHOICE: u64 = 1;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct Outcome {
    service: u128,
    spent: u64,
    refused: u32,
    shadow_steps: u64,
    service_steps: usize,
    verdicts: usize,
    /// Changes the host declined after their evaluation was paid for, and
    /// the units charged for the first one that day.
    failed: u32,
    declined: u64,
    /// Red verdicts delivered.
    reds: u32,
    /// Work done by each built-in number: lookups and rebuilds charged,
    /// depth-three choices charged, and changes the evidence price held back.
    lookups: u32,
    rebuilds: u32,
    choices: u32,
    held: u32,
    /// Units forwarded by depth three, and those that came back unused.
    forwarded: u64,
    returned: u64,
}

impl Outcome {
    fn forwarding(&mut self, child: &Reservation) {
        self.forwarded += child.units;
        self.returned += child.units - child.used;
    }
}

/// The smallest k for which acting on every k-th of `decisions`, starting
/// with the first, fits `cap` at `cost(k)`; none if not even one fits.
fn cadence(decisions: usize, cap: u64, cost: impl Fn(usize) -> u64) -> Option<usize> {
    (1..=decisions.max(1)).find(|&k| cost(k) <= cap)
}

/// Common input: cumulative bills of the five fixed stations, not optional
/// lookback pools. A request sees only the prefix ending before its minute.
struct StationHistory(Vec<[u128; STATIONS.len()]>);

impl StationHistory {
    fn new(week: &Week, moving: u64) -> Self {
        let mut prefix = Vec::with_capacity(week.jobs.len() + 1);
        let mut sums = [0; STATIONS.len()];
        prefix.push(sums);
        for minute in 0..week.jobs.len() {
            for (sum, spare) in sums.iter_mut().zip(STATIONS) {
                *sum += week.line(spare)[minute].cost(moving);
            }
            prefix.push(sums);
        }
        Self(prefix)
    }

    fn request(&self, rule: usize, minute: usize) -> u64 {
        let minute = minute.min(self.0.len().saturating_sub(2));
        if minute == 0 {
            return STATIONS[START];
        }
        let start = minute.saturating_sub(lookback(rule));
        let best = (0..STATIONS.len())
            .min_by_key(|&i| self.0[minute][i] - self.0[start][i])
            .unwrap();
        STATIONS[best]
    }
}

/// Imagined pools of the six lookback rules, advanced day by day only as
/// far as someone paid. A rule's bills are known through the days its pool
/// has run.
struct Imagined<'a, 'jobs> {
    history: &'a StationHistory,
    week: &'a Week<'jobs>,
    moving: u64,
    pools: [Pool; LOOKS],
    steps: u64,
    advanced: [usize; LOOKS],
    sums: [u128; LOOKS],
}

impl Imagined<'_, '_> {
    /// Pool-days still to run before `rule` is known through yesterday.
    fn need(&self, rule: usize, day: usize) -> u64 {
        day.saturating_sub(self.advanced[rule]) as u64
    }

    fn known(&self, rule: usize, day: usize) -> bool {
        self.advanced[rule] >= day
    }

    fn advance(&mut self, rule: usize, day: usize, paid: &mut Reservation) {
        while self.advanced[rule] < day && paid.charge() {
            let first = self.advanced[rule] * DAY;
            for now in first..first + DAY {
                let spare = self.history.request(rule, now);
                let minute = step(
                    &mut self.pools[rule],
                    spare,
                    self.week.warm,
                    now,
                    self.week.jobs[now],
                );
                self.steps += 1;
                self.sums[rule] += minute.cost(self.moving);
            }
            self.advanced[rule] += 1;
        }
    }

    fn evaluate(&mut self, allowance: &mut Allowance, rule: usize, day: usize) {
        let need = self.need(rule, day);
        if need > 0
            && let Some(mut paid) = allowance.reserve(need)
        {
            self.advance(rule, day, &mut paid);
            allowance.close(paid);
        }
    }

    /// The rule in force stays unless it is known through yesterday; then
    /// the known rule with the least bill since the start, the shortest
    /// lookback on a tie, as the unmetered chooser picks.
    fn decide(&self, current: Option<usize>, day: usize) -> Option<usize> {
        if current.is_some_and(|rule| !self.known(rule, day)) {
            return current;
        }
        let known = (0..LOOKS).filter(|&rule| self.known(rule, day));
        known.min_by_key(|&rule| self.sums[rule]).or(current)
    }
}

/// The next rule from `cursor` that is not in force, and the cursor after it.
fn rotate(cursor: usize, current: Option<usize>) -> (usize, usize) {
    let skip = usize::from(Some(cursor % LOOKS) == current);
    ((cursor + skip) % LOOKS, cursor + skip + 1)
}

/// The lookback beside `rule`, on alternate sides.
fn beside(rule: usize, up: bool) -> usize {
    if (up && rule + 1 < LOOKS) || rule == 0 {
        rule + 1
    } else {
        rule - 1
    }
}

/// The pool-days the unmetered chooser runs: every rule through the day
/// before the last decision.
fn flux_work(days: usize) -> u64 {
    (LOOKS * days.saturating_sub(1)) as u64
}

/// One Flux run. `decline` makes the host refuse the first change of rule.
fn flux(
    week: &Week,
    moving: u64,
    history: &StationHistory,
    arm: Arm,
    cap: u64,
    decline: bool,
) -> Outcome {
    let days = week.jobs.len().div_ceil(DAY);
    let decisions = days.saturating_sub(1);
    // Acting on decision days 1, 1+k, ... runs every pool through the last.
    let every = cadence(decisions, cap, |k| {
        (LOOKS * (1 + k * ((decisions.max(1) - 1) / k))) as u64
    });
    let mut pools = Imagined {
        history,
        week,
        moving,
        pools: std::array::from_fn(|_| Pool::with_warmup(week.warm as usize)),
        steps: 0,
        advanced: [0; LOOKS],
        sums: [0; LOOKS],
    };
    let mut allowance = Allowance::new(cap);
    let mut outcome = Outcome::default();
    let (mut current, mut picks) = (None, Vec::with_capacity(decisions));
    let (mut cursor, mut up) = (0, true);
    // Per strategy, rotate then neighbor: changes it led to, and times tried.
    let (mut wins, mut tries) = ([0u32; 2], [0u32; 2]);
    for day in 1..days {
        let (before, mut tried) = (allowance.spent, None);
        match arm {
            Arm::Ordinary => {}
            Arm::Flat => (0..LOOKS).for_each(|rule| pools.evaluate(&mut allowance, rule, day)),
            Arm::Cadence => {
                if every.is_some_and(|k| (day - 1) % k == 0) {
                    (0..LOOKS).for_each(|rule| pools.evaluate(&mut allowance, rule, day));
                }
            }
            Arm::Two => {
                if let Some(rule) = current {
                    pools.evaluate(&mut allowance, rule, day);
                }
                let (other, next) = rotate(cursor, current);
                cursor = next;
                pools.evaluate(&mut allowance, other, day);
            }
            Arm::Three => {
                // The choice: rotate through the rules, or try a neighbor of
                // the rule in force. Each is tried once, then the one that
                // led to the larger share of changes is used, rotation on a tie.
                let (rotated, next) = rotate(cursor, current);
                let near = current.map_or(rotated, |rule| beside(rule, up));
                let own = current.map_or(0, |rule| pools.need(rule, day));
                let either = pools.need(rotated, day).max(pools.need(near, day));
                if let Some(mut paid) = allowance.reserve(CHOICE + own + either) {
                    (0..CHOICE).for_each(|_| assert!(paid.charge()));
                    let untried = tries[1] == 0 && tries[0] > 0;
                    let strategy = usize::from(untried || wins[1] * tries[0] > wins[0] * tries[1]);
                    outcome.choices += 1;
                    let other = if strategy == 1 {
                        up = !up;
                        near
                    } else {
                        cursor = next;
                        rotated
                    };
                    let mut child = paid
                        .forward(own + pools.need(other, day))
                        .expect("within the bound");
                    if let Some(rule) = current {
                        pools.advance(rule, day, &mut child);
                    }
                    pools.advance(other, day, &mut child);
                    outcome.forwarding(&child);
                    paid.settle(child);
                    allowance.close(paid);
                    if current.is_some() {
                        tries[strategy] += 1;
                        tried = Some((strategy, other));
                    }
                }
            }
        }
        let next = pools.decide(current, day);
        if next != current {
            if decline && outcome.failed == 0 {
                outcome.failed += 1;
                outcome.declined = allowance.spent - before;
            } else {
                if let Some((strategy, other)) = tried
                    && next == Some(other)
                {
                    wins[strategy] += 1;
                }
                current = next;
            }
        }
        picks.push(current);
    }
    let named = |now: usize| {
        let day = (now / DAY).min(picks.len());
        let rule = day.checked_sub(1).and_then(|before| picks[before]);
        rule.map_or(STATIONS[START], |rule| history.request(rule, now))
    };
    outcome.service = scored(week, moving, &mut outcome.service_steps, named);
    outcome.shadow_steps = pools.steps;
    assert_eq!(
        pools.steps,
        (allowance.spent - u64::from(outcome.choices) * CHOICE) * DAY as u64
    );
    assert!(outcome.service_steps >= week.jobs.len());
    outcome.spent = allowance.spent;
    outcome.refused = allowance.refused;
    outcome
}

/// One lookup of a hint, and one rebuild of the order, in charged units:
/// the ratio of the tour's scenario prices 0.25 and 2.
const LOOKUP: u64 = 1;
const REBUILD: u64 = 8;
/// Excess feedback that makes a new order worth considering: the order
/// trial's priced rule.
const EVIDENCE: u128 = 2;
/// The menu order of the three checks; each catches its perturbed figure,
/// as the tour's `--order` run confirms.
const MENU: [usize; 3] = [0, 1, 2];

/// The installed order, the evidence for changing it, and the host.
struct Order {
    order: [usize; 3],
    promoted: i8,
    debt: Balance,
    decline: bool,
}

impl Order {
    fn aim(hint: i8) -> i8 {
        if hint == MENU[0] as i8 { -1 } else { hint }
    }

    /// Install after the rebuild was paid for. A declined install keeps the
    /// order and the evidence; only a successful one clears the evidence.
    fn install(&mut self, target: i8, outcome: &mut Outcome) {
        if self.decline && outcome.failed == 0 {
            outcome.failed += 1;
            outcome.declined = REBUILD;
            return;
        }
        self.promoted = target;
        self.order = prefer(MENU, target);
        self.debt.committed();
    }

    fn rebuild(&mut self, paid: &mut Reservation, target: i8, outcome: &mut Outcome) {
        (0..REBUILD).for_each(|_| assert!(paid.charge()));
        outcome.rebuilds += 1;
        self.install(target, outcome);
    }

    /// Whether the evidence makes a different order worth a rebuild; a
    /// change it holds back is counted.
    fn worth(&self, target: i8, outcome: &mut Outcome) -> bool {
        if target == self.promoted {
            return false;
        }
        let due = self.debt.due(EVIDENCE);
        outcome.held += u32::from(!due);
        due
    }
}

fn look(paid: &mut Reservation, outcome: &mut Outcome, hint: impl FnOnce() -> i8) -> i8 {
    (0..LOOKUP).for_each(|_| assert!(paid.charge()));
    outcome.lookups += 1;
    hint()
}

/// Every revision runs all three checks and delivers its verdict, whatever
/// the allowance; feedback is the checks completed until the first red, or
/// all three on green.
fn tour(trace: &[Revision], arm: Arm, cap: u64, decline: bool) -> Outcome {
    let every = cadence(trace.len(), cap, |k| {
        (LOOKUP + REBUILD) * trace.len().div_ceil(k) as u64
    });
    let mut state = Order {
        order: MENU,
        promoted: -1,
        debt: Balance::default(),
        decline,
    };
    let mut allowance = Allowance::new(cap);
    let mut outcome = Outcome::default();
    let (mut last_failed, mut hits, mut tries) = (-1, [0u32; 2], [0u32; 2]);
    for (at, revision) in trace.iter().enumerate() {
        let mut purchased = None;
        let all = arm == Arm::Flat || (arm == Arm::Cadence && every.is_some_and(|k| at % k == 0));
        if all {
            if let Some(mut paid) = allowance.reserve(LOOKUP + REBUILD) {
                let hint = look(&mut paid, &mut outcome, || last_failed);
                state.rebuild(&mut paid, Order::aim(hint), &mut outcome);
                allowance.close(paid);
            }
        } else if arm == Arm::Two {
            if let Some(mut paid) = allowance.reserve(LOOKUP) {
                let hint = look(&mut paid, &mut outcome, || last_failed);
                allowance.close(paid);
                let target = Order::aim(hint);
                if state.worth(target, &mut outcome)
                    && let Some(mut paid) = allowance.reserve(REBUILD)
                {
                    state.rebuild(&mut paid, target, &mut outcome);
                    allowance.close(paid);
                }
            }
        } else if arm == Arm::Three
            && let Some(mut paid) = allowance.reserve(CHOICE + LOOKUP + REBUILD)
        {
            // Try each source, then prefer the better observed hit rate.
            (0..CHOICE).for_each(|_| assert!(paid.charge()));
            outcome.choices += 1;
            let source = usize::from(
                (tries[1] == 0 && tries[0] > 0) || hits[1] * tries[0] > hits[0] * tries[1],
            );
            let mut child = paid.forward(LOOKUP + REBUILD).expect("within the bound");
            let hint = look(&mut child, &mut outcome, || {
                if source == 0 {
                    last_failed
                } else {
                    revision.file
                }
            });
            tries[source] += 1;
            purchased = Some((source, hint));
            let target = Order::aim(hint);
            if state.worth(target, &mut outcome) {
                state.rebuild(&mut child, target, &mut outcome);
            }
            outcome.forwarding(&child);
            paid.settle(child);
            allowance.close(paid);
        }
        // Deliver every observed verdict, even after the first red or refusal.
        let mut delivered = 0u8;
        let mut first = None;
        for (at, &check) in state.order.iter().enumerate() {
            let bit = 1 << check;
            delivered |= bit;
            outcome.verdicts += 1;
            if revision.red & bit != 0 {
                outcome.reds += 1;
                first.get_or_insert((at + 1, check as i8));
            }
        }
        assert_eq!(delivered, 0b111);
        let latency = first.map_or(state.order.len(), |(latency, _)| latency);
        outcome.service += latency as u128;
        if let Some((_, bad)) = first {
            state.debt.observe(latency as i128 - 1);
            last_failed = bad;
            if let Some((source, hint)) = purchased {
                hits[source] += u32::from(hint == bad);
            }
        }
    }
    outcome.spent = allowance.spent;
    outcome.refused = allowance.refused;
    outcome
}

/// Red verdicts in a trace: every arm must deliver all of them.
fn reds(trace: &[Revision]) -> usize {
    trace
        .iter()
        .map(|revision| revision.red.count_ones() as usize)
        .sum()
}

/// One caller's runs: per case, the unmetered schedule and then each cap's
/// arms in order.
struct Panel {
    work: u64,
    reference: Vec<u128>,
    runs: Vec<[Vec<Outcome>; 5]>,
    caps: [u64; 5],
}

impl Panel {
    fn new(work: u64) -> Self {
        Self {
            work,
            reference: Vec::new(),
            runs: SHARES.map(|_| ARMS.map(|_| Vec::new())).into(),
            caps: SHARES.map(|(num, den)| work * num / den),
        }
    }

    /// The worst gap over cases, as a percent of the unmetered schedule.
    fn worst(&self, cap: usize, arm: usize) -> f64 {
        let gap = |(case, &base): (usize, &u128)| {
            percent(
                self.runs[cap][arm][case].service as i128 - base as i128,
                base,
            )
        };
        self.reference
            .iter()
            .enumerate()
            .map(gap)
            .fold(f64::NEG_INFINITY, f64::max)
    }

    fn total(&self, cap: usize, arm: usize, part: impl Fn(&Outcome) -> u128) -> u128 {
        self.runs[cap][arm].iter().map(part).sum()
    }

    /// Caps at which a recursive arm's worst gap is below both schedules'.
    fn recursive_wins(&self) -> Vec<u64> {
        let best = |cap, arms: [usize; 2]| {
            arms.map(|arm| self.worst(cap, arm))
                .into_iter()
                .fold(f64::INFINITY, f64::min)
        };
        (1..SHARES.len())
            .filter(|&cap| best(cap, [3, 4]) < best(cap, [1, 2]))
            .map(|cap| self.caps[cap])
            .collect()
    }

    fn print(&self, unit: &str) {
        let cases = self.reference.len() as u64;
        println!(
            "  cap per run | arm | worst gap | service, all runs | {unit} spent, all runs | refusals | over the cap, all runs"
        );
        for (at, &cap) in self.caps.iter().enumerate() {
            let over = self.work.saturating_sub(cap) * cases;
            let total: u128 = self.reference.iter().sum();
            println!(
                "  {cap} | unmetered flat, the comparison | 0.00% | {total} | {} | 0 | {over}",
                self.work * cases
            );
            for (index, arm) in ARMS.iter().enumerate() {
                println!(
                    "  {cap} | {} | {:+.2}% | {} | {} | {} | {}",
                    arm.name(),
                    self.worst(at, index),
                    self.total(at, index, |run| run.service),
                    self.total(at, index, |run| u128::from(run.spent)),
                    self.total(at, index, |run| u128::from(run.refused)),
                    self.total(at, index, |run| u128::from(run.spent.saturating_sub(cap))),
                );
            }
        }
    }
}

fn flux_panel(jobs: &[u64]) -> Panel {
    let days = jobs.len().div_ceil(DAY);
    let mut panel = Panel::new(flux_work(days));
    let weeks: Vec<Week> = std::thread::scope(|scope| {
        let runs = WARM.map(|warm| scope.spawn(move || Week::new(warm, jobs, &[])));
        runs.into_iter()
            .map(|run| run.join().expect("a week replayed"))
            .collect()
    });
    for week in &weeks {
        for moving in MOVES {
            let history = StationHistory::new(week, moving);
            let unmetered = flux(week, moving, &history, Arm::Flat, panel.work, false);
            // The original full evaluator is an oracle, inaccessible to every arm.
            let oracle = shadows(week, moving, &mut 0);
            let picks: Vec<_> = (1..days).map(|day| pick(&oracle, day, false)).collect();
            assert_eq!(
                unmetered.service,
                following(week, moving, &oracle, &picks, &mut 0)
            );
            assert_eq!(unmetered.spent, panel.work, "the comparison ran every pool");
            panel.reference.push(unmetered.service);
            for (at, &cap) in panel.caps.iter().enumerate() {
                for (index, &arm) in ARMS.iter().enumerate() {
                    let run = flux(week, moving, &history, arm, cap, false);
                    assert_eq!(run, flux(week, moving, &history, arm, cap, false), "replay");
                    panel.runs[at][index].push(run);
                }
            }
        }
    }
    panel
}

fn tour_panel(traces: &Traces) -> Panel {
    let work = (LOOKUP + REBUILD) * traces[0].len() as u64;
    let mut panel = Panel::new(work);
    for trace in traces {
        assert_eq!(
            trace.len() as u64 * (LOOKUP + REBUILD),
            work,
            "equal traces"
        );
        panel
            .reference
            .push(tour(trace, Arm::Flat, work, false).service);
        for (at, &cap) in panel.caps.iter().enumerate() {
            for (index, &arm) in ARMS.iter().enumerate() {
                let run = tour(trace, arm, cap, false);
                assert_eq!(run, tour(trace, arm, cap, false), "replay");
                assert_eq!(run.reds as usize, reds(trace), "every red delivered");
                assert_eq!(run.verdicts, trace.len() * MENU.len());
                panel.runs[at][index].push(run);
            }
        }
    }
    panel
}

pub(crate) fn print(jobs: &[u64]) {
    println!("A caller-owned allowance for optional control work, at depths one to three");
    println!();
    println!(
        "Rule fixed before the run: no public abstraction if, at every cap and for both callers, a flat or fixed-cadence schedule has a worst gap no larger than the better recursive arm, or if the two callers need different failure semantics."
    );
    println!(
        "Every unit is reserved before its work runs and charged as it runs. A reservation's unused units return to whoever granted it when it closes; charged units never return. Forwarding authority to a child is not a second expense."
    );
    println!(
        "Service never draws on the allowance: every job is served, every required check runs, every red verdict is delivered. Service and control work are reported apart, with no exchange rate between them."
    );
    let flux = flux_panel(jobs);
    println!();
    println!(
        "Flux: the daily chooser of six lookback rules on the recorded week, at 4 warm-ups and 4 move prices. One unit runs one rule's imagined pool for one day; a rule's bills are known only through the days its pool has run. The comparison runs every pool every day: {} pool-days per run. Service is the bill after day one.",
        flux.work
    );
    flux.print("pool-days");
    let traces = tour_input::observe();
    let order = tour_panel(&traces);
    println!();
    println!(
        "Tour: the check-order trial's four frozen traces, three checks, one ready worker. A lookup costs {LOOKUP} unit and a rebuild {REBUILD}. The comparison looks up and rebuilds before every revision: {} units per trace. Service is feedback, in checks completed.",
        order.work
    );
    order.print("units");
    println!();
    print_checks(jobs, &traces);
    println!();
    let sum = |panel: &Panel, part: fn(&Outcome) -> u128| -> u128 {
        panel.runs.iter().flatten().flatten().map(part).sum()
    };
    println!(
        "Measured operation boundaries across metered runs: {} optional Flux pool steps (zero at cap zero), {} mandatory service steps; {} required tour verdict deliveries, including after refusal. Full Flux matches the separate unmetered oracle.",
        sum(&flux, |r| r.shadow_steps.into()),
        sum(&flux, |r| r.service_steps as u128),
        sum(&order, |r| r.verdicts as u128),
    );
    println!(
        "Numbers a caller set: 5 caps per caller, the shares 0, 1/6, 1/3, 1/2 and 1 of the comparison's work."
    );
    println!(
        "Built-in numbers, 5, with the work each did over every metered run: lookup {LOOKUP}, charged {} times; rebuild {REBUILD}, charged {} times; the depth-three choice {CHOICE}, charged {} times in Flux and {} in the tour, forwarding {} and {} units of which {} and {} came back unused; the evidence price {EVIDENCE}, which held back {} tour changes; the depth limit 3, the deepest level any run used. A Flux unit is one pool-day by definition, not a setting.",
        sum(&order, |run| run.lookups.into()),
        sum(&order, |run| run.rebuilds.into()),
        sum(&flux, |run| run.choices.into()),
        sum(&order, |run| run.choices.into()),
        sum(&flux, |run| run.forwarded.into()),
        sum(&order, |run| run.forwarded.into()),
        sum(&flux, |run| run.returned.into()),
        sum(&order, |run| run.returned.into()),
        sum(&order, |run| run.held.into()),
    );
    let wins = [&flux, &order].map(Panel::recursive_wins);
    for (name, caps) in ["Flux", "tour"].iter().zip(&wins) {
        let caps = if caps.is_empty() {
            "none".to_string()
        } else {
            format!("{caps:?}")
        };
        println!("{name}: caps at which a recursive arm beat both schedules' worst gap: {caps}.");
    }
    println!(
        "Both callers ran with the same failure semantics: refusal spends nothing, a declined change stays spent and keeps the old action and its evidence."
    );
    println!(
        "Verdict: {}",
        if wins.iter().any(|caps| !caps.is_empty()) {
            "a caller has a cap at which recursion beats both schedules; the rule does not forbid proposing an abstraction."
        } else {
            "DROP. No public abstraction: at every cap, for both callers, a flat or fixed-cadence schedule had a worst gap no larger than the better recursive arm."
        }
    );
}

/// The fixed cases, printed and asserted.
fn print_checks(jobs: &[u64], traces: &Traces) {
    let mut allowance = Allowance::new(1);
    let denied = allowance.reserve(2).is_none();
    assert!(denied && allowance.spent == 0 && allowance.held == 0);
    let mut parent = allowance.reserve(1).expect("one unit");
    assert!(parent.forward(2).is_none() && parent.left() == 1);
    let mut child = parent.forward(1).expect("one unit");
    assert!(child.charge() && !child.charge());
    parent.settle(child);
    allowance.close(parent);
    assert_eq!((allowance.spent, allowance.held), (1, 0));
    println!(
        "Checked: a denied reservation and a denied child spend nothing; a forwarded unit charged by the child is spent once; a child stops at its last unit."
    );
    let week = Week::new(WARM[0], jobs, &[]);
    let history = StationHistory::new(&week, MOVES[0]);
    let ordinary = flux(&week, MOVES[0], &history, Arm::Ordinary, 0, false);
    for arm in ARMS {
        let run = flux(&week, MOVES[0], &history, arm, 0, false);
        assert_eq!(run.shadow_steps, 0);
        assert_eq!(
            (run.service, run.spent),
            (ordinary.service, 0),
            "{arm:?} at zero"
        );
    }
    for trace in traces {
        let ordinary = tour(trace, Arm::Ordinary, 0, false);
        for arm in ARMS {
            assert_eq!(
                tour(trace, arm, 0, false).service,
                ordinary.service,
                "{arm:?} at zero"
            );
        }
    }
    println!(
        "Checked: at a cap of zero no arm of either caller queries or spends, and each keeps the last safe action: the starting station, the menu order."
    );
    let work = flux_work(week.jobs.len().div_ceil(DAY));
    let declined = flux(&week, MOVES[0], &history, Arm::Two, work, true);
    let installed = flux(&week, MOVES[0], &history, Arm::Two, work, false);
    let trace = &traces[1];
    let refused = tour(
        trace,
        Arm::Two,
        (LOOKUP + REBUILD) * trace.len() as u64,
        true,
    );
    let kept = tour(
        trace,
        Arm::Two,
        (LOOKUP + REBUILD) * trace.len() as u64,
        false,
    );
    assert_eq!((declined.failed, refused.failed), (1, 1));
    assert!(declined.declined > 0 && declined.spent >= declined.declined);
    assert_eq!(
        refused.spent,
        kept.spent + REBUILD,
        "the declined rebuild stays spent"
    );
    println!(
        "Checked: a declined change stays spent and keeps the old action and its evidence. Flux, depth two, full cap: the first change was declined with that day's evaluation already charged, pool-days {}; the run spent {} pool-days against {} without the decline, bill {} against {}, the action in force kept that day and the pools' bills kept for the next. Tour, persistent trace, depth two: the first install was declined after {} charged units; the run spent {} units against {} without it, feedback {} against {}, the evidence kept and the order installed at the next priced revision.",
        declined.declined,
        declined.spent,
        installed.spent,
        declined.service,
        installed.service,
        refused.declined,
        refused.spent,
        kept.spent,
        refused.service,
        kept.service
    );
    let delivered: usize = traces.iter().map(|trace| reds(trace)).sum();
    println!(
        "Checked: every arm at every cap delivered all {delivered} red verdicts of the four traces and ran every required check; every run replayed identically."
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_forwarded_unit_is_spent_once_and_unused_units_return() {
        let mut root = Allowance::new(5);
        let mut parent = root.reserve(4).expect("four units");
        assert!(parent.charge());
        let mut child = parent.forward(3).expect("three units");
        assert!(child.charge());
        parent.settle(child);
        root.close(parent);
        assert_eq!((root.spent, root.held), (2, 0));
        assert!(root.reserve(3).is_some());
        assert!(root.reserve(1).is_none());
        assert_eq!(root.refused, 1);
    }

    #[test]
    fn a_declined_install_keeps_the_order_and_its_evidence() {
        let mut state = Order {
            order: MENU,
            promoted: -1,
            debt: Balance::default(),
            decline: true,
        };
        state.debt.observe(2);
        let mut root = Allowance::new(REBUILD);
        let mut paid = root.reserve(REBUILD).expect("one rebuild");
        let mut outcome = Outcome::default();
        state.rebuild(&mut paid, 2, &mut outcome);
        root.close(paid);
        assert_eq!((root.spent, outcome.failed), (REBUILD, 1));
        assert_eq!((state.order, state.promoted), (MENU, -1));
        assert!(state.debt.due(EVIDENCE));
    }

    #[test]
    fn every_arm_delivers_every_red_verdict_at_any_cap() {
        let traces = tour_input::traces([true, true, true]);
        for trace in &traces {
            for arm in ARMS {
                for cap in [0, 1, 9, 27, 54] {
                    let run = tour(trace, arm, cap, false);
                    assert!(run.spent <= cap);
                    assert_eq!(run.reds as usize, reds(trace));
                    assert_eq!(run.verdicts, trace.len() * MENU.len());
                    // Feedback is at least one check per revision and at most three.
                    assert!((trace.len() as u128..=3 * trace.len() as u128).contains(&run.service));
                }
            }
        }
    }
}
