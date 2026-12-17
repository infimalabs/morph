//! Compare holding a fitted size to following bands on the same hosts and arrivals.
use super::kept::{THREE, afterwards, replays};
use super::live::{LATE, queued_cost};
use super::live_facts::{add_bands, checked, fresh, gap, opened, sized_on, with_cases};
use super::live_rule::{BANDS, Changes, Hold, Rule, backlog};
use super::thread_host::{Arm, CROWDED, Decide, GRANT, Host, INSTANT, Run, SESSION, once};
use crate::DAY;
use std::{cell::Cell, cmp::Ordering, collections::BTreeMap, rc::Rc};

/// Keep the original arms first; only the last changes how the ranked hold is sized.
const RULES: [(&str, Changes); 4] = [
    ("three", THREE),
    (
        "ranked",
        Changes {
            hold: Hold::Ranked,
            ..THREE
        },
    ),
    (
        "by the day",
        Changes {
            hold: Hold::Daily,
            ..THREE
        },
    ),
    (
        "busiest hour",
        Changes {
            hold: Hold::BusiestHour,
            ..THREE
        },
    ),
];

/// The widest spare tried when asking whether any fixed band would do.
const WIDEST: u64 = 160;

/// What one rule paid on a case, and did to pay it.
#[derive(Clone, Copy, Default)]
struct Tried {
    bill: u64,
    /// Billed ticks it spent holding.
    on_hold: u64,
    /// The size it last had to hold.
    steady: Option<u64>,
    /// Shadow pool-ticks, then arrival ticks scanned across all size fits.
    work: [usize; 2],
}

/// The rule over `B` candidates with `changes`, billed by `play`.
fn tried<const B: usize>(play: &dyn Fn(Decide) -> u64, told: u64, changes: Changes) -> Tried {
    let seen = Rc::new(Cell::new(Tried::default()));
    let tally = Rc::clone(&seen);
    let mut rule = Rule::<B>::new(told, changes);
    let bill = play(Box::new(move |t, held, reading, starts| {
        let next = rule.tick(held, reading, starts, None);
        tally.set(Tried {
            bill: 0,
            on_hold: tally.get().on_hold + u64::from(t >= DAY && rule.on_hold()),
            steady: rule.steady(),
            work: rule.work(),
        });
        next
    }));
    Tried { bill, ..seen.get() }
}

/// One case's bills.
struct Row {
    /// The best of the ten fixed bands, known afterwards.
    band: u64,
    /// The best band sized on the backlog at any spare up to [`WIDEST`].
    wide: u64,
    /// The best pool sized once, known afterwards, and its size.
    once: (u64, u64),
    rules: [Tried; RULES.len()],
}

impl Row {
    /// The cheaper of the two alternatives known afterwards.
    fn best(&self) -> u64 {
        self.band.min(self.once.0)
    }
}

fn row(days: &[u64], delay: usize, host: Host, told: u64, first: Option<u64>) -> Row {
    let play = |arm: Decide| {
        let cost = queued_cost(days, delay, host, opened(first, arm), |_| {});
        cost.iter().sum::<u64>()
    };
    let (band, once) = afterwards(days, delay, host, first);
    let wide = (0..=WIDEST).map(|spare| play(sized_on(backlog, spare, delay)));
    Row {
        band,
        wide: wide.min().unwrap(),
        once,
        rules: [
            tried::<BANDS>(&play, told, RULES[0].1),
            tried::<{ BANDS + 1 }>(&play, told, RULES[1].1),
            tried::<BANDS>(&play, told, RULES[2].1),
            tried::<{ BANDS + 1 }>(&play, told, RULES[3].1),
        ],
    }
}

/// Where a bill falls against another: 0 cheaper, 1 the same, 2 dearer.
fn bucket(bill: u64, other: u64) -> usize {
    match bill.cmp(&other) {
        Ordering::Less => 0,
        Ordering::Equal => 1,
        Ordering::Greater => 2,
    }
}

/// Bills added over some cases.
#[derive(Default)]
struct Sum {
    cases: usize,
    best: u64,
    band: u64,
    wide: u64,
    once: u64,
    /// Cases in which the best pool sized once was cheaper than the best
    /// fixed band, the same, dearer.
    sized: [usize; 3],
    bills: [u64; RULES.len()],
    hold_ticks: [u64; RULES.len()],
    /// Each rule's worst gap to a case's cheaper alternative, and where.
    worst: [Option<(f64, String)>; RULES.len()],
    /// Cases in which each rule was cheaper than the first, the same, dearer.
    against: [[usize; 3]; RULES.len()],
    work: [[usize; 2]; RULES.len()],
}

impl Sum {
    fn add(&mut self, place: &str, row: &Row) {
        self.cases += 1;
        self.best += row.best();
        self.band += row.band;
        self.wide += row.wide;
        self.once += row.once.0;
        self.sized[bucket(row.once.0, row.band)] += 1;
        for (rule, tried) in row.rules.iter().enumerate() {
            self.bills[rule] += tried.bill;
            self.hold_ticks[rule] += tried.on_hold;
            let gap = gap(tried.bill, row.best());
            if self.worst[rule].as_ref().is_none_or(|worst| gap > worst.0) {
                self.worst[rule] = Some((gap, place.into()));
            }
            self.against[rule][bucket(tried.bill, row.rules[0].bill)] += 1;
            for (sum, work) in self.work[rule].iter_mut().zip(tried.work) {
                *sum += work;
            }
        }
    }

    fn print(&self) {
        let [cheaper, same, dearer] = self.sized;
        println!(
            "  the cheaper alternative of each case, known afterwards, {} cases added: {} (best fixed bands alone {}, best pools sized once alone {}; best bands at any spare from 0 to {WIDEST}, sized on the backlog, {})",
            self.cases, self.best, self.band, self.once, self.wide
        );
        println!(
            "  the best pool sized once against the best fixed band: cheaper in {cheaper} cases, the same in {same}, dearer in {dearer}"
        );
        println!(
            "  rule | bills added | against those alternatives added | worst gap to a case's cheaper alternative, and where | against three: in all; cases cheaper, the same, dearer"
        );
        for (rule, (name, _)) in RULES.iter().enumerate() {
            let (worst, place) = self.worst[rule].as_ref().unwrap();
            let [cheaper, same, dearer] = self.against[rule];
            println!(
                "  {name} | {} | {:+.2}% | {worst:+.2}% in {place} | {:+}; {cheaper}, {same}, {dearer}",
                self.bills[rule],
                gap(self.bills[rule], self.best),
                self.bills[rule] as i64 - self.bills[0] as i64
            );
        }
        print!("  billed ticks holding:");
        for ((name, _), ticks) in RULES.iter().zip(self.hold_ticks) {
            print!(" {name} {ticks};");
        }
        println!();
    }
}

/// One case's line of the table.
fn line(place: &str, row: &Row) {
    let [three, ranked, daily, peak] = row.rules;
    let gap = |tried: Tried| gap(tried.bill, row.best());
    println!(
        "{place} | {} | {} ({}) | {} ({:+.2}%) | {} ({:+.2}%) {} | {} ({:+.2}%) {} ({}) | {} ({:+.2}%) {} ({})",
        row.band,
        row.once.0,
        row.once.1,
        three.bill,
        gap(three),
        ranked.bill,
        gap(ranked),
        ranked.on_hold,
        daily.bill,
        gap(daily),
        daily.on_hold,
        daily.steady.expect("every case delivered a full hour"),
        peak.bill,
        gap(peak),
        peak.on_hold,
        peak.steady.expect("every case delivered a full hour")
    );
}

pub(crate) fn print(jobs: &[u64]) {
    println!(
        "Can the unattended rule learn when to hold still? Three is the baseline: five bands, measured starts, aged shadows and the reset. Ranked and by the day fit the steady size with the lowest bill on the last day of delivered arrivals. Ranked competes beside the bands each tick. By the day compares a separate holding pool with the bands over the previous day. Busiest hour changes only the ranked candidate's size: round up the highest mean over any contiguous 60 delivered ticks in the same history, within the shared grant. An imagined pool ranks each candidate from the same arrivals, without seeing the future."
    );
    println!(
        "Numbers a caller set: 0. Two numbers are built in: {DAY} ticks of delivered history (also the daily choice interval); 60 ticks per refit (also the width of the busiest hour). No hold size exists before the first hour."
    );
    println!(
        "Every case is replayed without threads; day two and the drain are billed. Known afterwards: the best of the ten fixed bands, and the best pool sized once, every size from 1 to {GRANT} tried."
    );
    println!(
        "case | best fixed band | best pool sized once (its size) | three (gap to the cheaper of the two) | ranked (gap) billed ticks holding | by the day (gap) billed ticks holding (last fit) | busiest hour (gap) billed ticks holding (last fit)"
    );
    let mut all = Sum::default();
    let mut ages: BTreeMap<usize, Sum> = BTreeMap::new();
    let mut record = |place: &str, delay: usize, row: Row| {
        line(place, &row);
        all.add(place, &row);
        ages.entry(delay).or_default().add(place, &row);
    };
    with_cases(jobs, |cases, _, _| {
        for (place, days, delay, host, told, first) in cases {
            let row = row(days, *delay, *host, *told, *first);
            record(place.trim(), *delay, row);
        }
    });
    for (_, cases) in replays(jobs) {
        for case in cases.iter().filter(|case| case.unique) {
            let told = case.host.ticks as u64;
            let row = row(&case.days, case.delay, case.host, told, case.first);
            record(&case.place, case.delay, row);
        }
    }
    println!("\nAll cases.");
    all.print();
    for ((name, changes), [shadow, scanned]) in RULES.iter().zip(all.work) {
        let unit = if changes.hold == Hold::BusiestHour {
            "arrival ticks scanned for the busiest hour"
        } else {
            "ticks of steady pools replayed to fit the sizes to hold"
        };
        println!("  work, {name}: {shadow} shadow pool-ticks, {scanned} {unit}");
    }
    for (age, sum) in &ages {
        println!("\nReadings {age} ticks old.");
        sum.print();
    }
    weeks(jobs);
    threads(jobs);
}

/// The recorded week run through without a break, so that a choice made
/// by the day has whole days behind it from the second on.
fn weeks(jobs: &[u64]) {
    println!(
        "\nThe whole recorded week without a break, on each host at each age of reading; days two to seven and the drain are billed. These runs are beside the cases above, not among them."
    );
    println!(
        "run | best fixed band | best pool sized once (its size) | three (gap) | ranked (gap) billed ticks holding | by the day (gap) billed ticks holding (last fit) | busiest hour (gap) billed ticks holding (last fit)"
    );
    let mut all = Sum::default();
    let mut late = Sum::default();
    for (name, host) in [
        ("parallel", SESSION),
        ("queued", CROWDED),
        ("instant", INSTANT),
    ] {
        for delay in [0, 1, 4, LATE] {
            let place = format!("{name} {}, the week, age {delay}", host.ticks);
            let row = row(jobs, delay, host, host.ticks as u64, None);
            line(&place, &row);
            all.add(&place, &row);
            if delay == LATE {
                late.add(&place, &row);
            }
        }
    }
    println!("All twelve runs.");
    all.print();
    println!("The three with readings {LATE} ticks old.");
    late.print();
}

/// The case that prompted the trial, on real threads on the work clock.
fn threads(jobs: &[u64]) {
    let days = &jobs[..2 * DAY];
    let told = SESSION.ticks as u64;
    let (_, (_, sized)) = afterwards(days, LATE, SESSION, None);
    let mut arms: Vec<Arm> = RULES
        .iter()
        .map(|(name, changes)| ((*name).into(), fresh(told, *changes)))
        .collect();
    arms.push(once(sized, "sized once, the best size known afterwards"));
    let rules = arms.len();
    add_bands(&mut arms, None, LATE);
    let runs = checked(days, LATE, SESSION, &arms, |_, arm| arm());
    println!(
        "\nThe case that prompted the trial, on real threads on the work clock: starts take {told} ticks, day two is billed, every reading is {LATE} ticks old. Every arm finished the same jobs by count and combined hash and matched its thread-free replay size for size."
    );
    println!("  arm | bill | of it: workers ready, workers starting, jobs waiting | starts stops");
    let best = runs[rules..].iter().map(Run::bill).min().unwrap();
    for ((name, _), run) in arms.iter().zip(&runs).take(rules) {
        println!(
            "  {name} | {} | {} {} {} | {} {}",
            run.bill(),
            run.holding,
            run.growing,
            run.waiting,
            run.starts,
            run.stops
        );
    }
    println!("  best of the ten fixed bands known afterwards | {best}");
}
