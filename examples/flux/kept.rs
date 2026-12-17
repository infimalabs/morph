//! The four live changes worth keeping, in one rule. Each is taken away
//! in turn, so the work it does beside the others is measured, not asserted.
use super::live::{LATE, queued_bill, queued_cost};
use super::live_facts::{add_bands, checked, fresh, gap, opened, opening, sized_on, with_cases};
use super::live_rule::{
    Changes, LANDED, Ladder, Law, Measure, Menu, Sizing, Span, backlog, due, rule, shadows,
    watching,
};
use super::thread_host::{
    Arm, CROWDED, Decide, Fresh, GRANT, Host, INSTANT, Run, SESSION, Starts, once, rule as landed,
};
use super::throttle::STATIONS;
use crate::DAY;
use std::{borrow::Cow, cell::Cell, cmp::Ordering, rc::Rc};

pub(super) const ALL: Changes = Changes {
    starts: true,
    age: true,
    sizing: Sizing::Both,
    reset: true,
    ..LANDED
};

/// Measured starts, aged shadows and the reset, without the wider menu.
pub(super) const THREE: Changes = Changes {
    sizing: Sizing::Backlog,
    ..ALL
};

pub(super) const RMS_SPAN: usize = 240;
pub(super) const RECOMMENDED: Changes = Changes {
    menu: Menu::Measured(
        Measure::RootMeanSquare,
        Ladder::Proportions,
        Span::Last(RMS_SPAN),
    ),
    ..THREE
};

/// Each kept change, and the rule with the other three.
const PARTS: [(&str, Changes); 4] = [
    (
        "measured starts",
        Changes {
            starts: false,
            ..ALL
        },
    ),
    ("aged shadows", Changes { age: false, ..ALL }),
    (
        "both ways of sizing",
        Changes {
            sizing: Sizing::Backlog,
            ..ALL
        },
    ),
    (
        "reset when moved from outside",
        Changes {
            reset: false,
            ..ALL
        },
    ),
];

/// The rules compared: as landed, with all four changes, and with all but one.
pub(super) type Rules = [(String, Option<Changes>)];

fn rules() -> Vec<(String, Option<Changes>)> {
    let mut rules = vec![("as landed".into(), None), ("all four".into(), Some(ALL))];
    rules.extend(PARTS.map(|(name, rest)| (format!("all but {name}"), Some(rest))));
    rules
}

/// The landed rule, or the one rule with `changes`.
fn decide(told: u64, changes: Option<Changes>) -> Decide {
    changes.map_or_else(|| landed(told), |changes| rule(told, changes))
}

/// `decide`, made afresh for each run.
pub(super) fn arm(told: u64, changes: Option<Changes>) -> Fresh {
    match changes {
        None => Box::new(move || landed(told)),
        Some(changes) => fresh(told, changes),
    }
}

/// One replay with the rule watched: the bill's three parts, the billed
/// ticks it spent on a band sized with the arrivals due, and the mean
/// start the host last reported to it.
fn watched(
    days: &[u64],
    delay: usize,
    host: Host,
    told: u64,
    changes: Changes,
) -> ([u64; 3], u64, f64) {
    let on_due = Rc::new(Cell::new(false));
    let seen = Rc::new(Cell::new((0, Starts::default())));
    let (flag, tally) = (Rc::clone(&on_due), Rc::clone(&seen));
    let mut rule = watching(told, changes, move |due| flag.set(due));
    let arm: Decide = Box::new(move |t, held, reading, starts| {
        let next = rule(t, held, reading, starts);
        let forward = t >= DAY && on_due.get();
        tally.set((tally.get().0 + u64::from(forward), starts));
        next
    });
    let bill = queued_cost(days, delay, host, arm, |_| {});
    let (forward, starts) = seen.get();
    (
        bill,
        forward,
        starts.ticks as f64 / starts.count.max(1) as f64,
    )
}

/// With no change the one rule is the landed rule: the same size at every tick.
fn no_change_is_landed(
    name: &str,
    series: &[u64],
    delay: usize,
    host: Host,
    told: u64,
    first: Option<u64>,
) {
    let sizes = |arm: Decide| queued_bill(series, delay, host, opened(first, arm)).1;
    assert_eq!(
        sizes(rule(told, LANDED)),
        sizes(landed(told)),
        "{name}: no change"
    );
}

/// Each rule's bills over a set of cases, beside the bill each case is
/// judged against.
pub(super) struct Tally {
    cases: usize,
    pub(super) best: u64,
    pub(super) total: Vec<u64>,
    /// Each rule's largest gap in one case, and the case.
    pub(super) worst: Vec<(f64, String)>,
    /// Cases in which each rule was cheaper than, the same as, dearer than as landed.
    against: Vec<[usize; 3]>,
}

impl Tally {
    pub(super) fn new(rules: usize) -> Self {
        Self {
            cases: 0,
            best: 0,
            total: vec![0; rules],
            worst: vec![(f64::MIN, String::new()); rules],
            against: vec![[0; 3]; rules],
        }
    }

    /// One more case: the bill it is judged against, then each rule's.
    pub(super) fn case(&mut self, place: &str, best: u64, bills: &[u64]) {
        self.cases += 1;
        self.best += best;
        for (i, &bill) in bills.iter().enumerate() {
            let over = gap(bill, best);
            if over > self.worst[i].0 {
                self.worst[i] = (over, place.into());
            }
            self.total[i] += bill;
            let bucket = match bill.cmp(&bills[0]) {
                Ordering::Less => 0,
                Ordering::Equal => 1,
                Ordering::Greater => 2,
            };
            self.against[i][bucket] += 1;
        }
    }

    fn summary(&self, rules: &Rules) {
        println!(
            "The best fixed band of each case, known afterwards, {} cases added: {}",
            self.cases, self.best
        );
        println!(
            "rule | bills added | against those bands added | worst gap to a case's best band, and where | cases cheaper, the same, dearer than as landed"
        );
        self.rows(rules.iter().map(|(name, _)| name.as_str()));
    }

    /// Each rule's line: its bills added, their gap to the bills judged
    /// against, its worst case, and its cases against the first rule.
    pub(super) fn rows<'a>(&self, names: impl Iterator<Item = &'a str>) {
        for (i, name) in names.enumerate() {
            let [cheaper, same, dearer] = self.against[i];
            println!(
                "  {name} | {} | {:+.2}% | {:+.2}% in {} | {cheaper} {same} {dearer}",
                self.total[i],
                gap(self.total[i], self.best),
                self.worst[i].0,
                self.worst[i].1
            );
        }
    }

    fn report(&self, rules: &Rules) {
        self.summary(rules);
        println!("Taking one change away from the four changes the bills added by:");
        for (part, (name, _)) in PARTS.iter().enumerate() {
            println!(
                "  {name} | {:+}",
                self.total[part + 2] as i64 - self.total[1] as i64
            );
        }
    }
}

/// One case on real threads: each rule's run, every arm checked to do the
/// same work and to match its replay, and the bill of the best of the ten
/// fixed bands.
pub(super) fn live_bills(
    rules: &Rules,
    series: &[u64],
    delay: usize,
    host: Host,
    told: u64,
    first: Option<u64>,
) -> (Vec<Run>, u64) {
    let mut arms: Vec<Arm> = rules
        .iter()
        .map(|(name, changes)| (name.clone(), opening(first, arm(told, *changes))))
        .collect();
    add_bands(&mut arms, first, delay);
    let mut runs = checked(series, delay, host, &arms, |_, arm| arm());
    let best = runs[rules.len()..].iter().map(Run::bill).min().unwrap();
    runs.truncate(rules.len());
    (runs, best)
}

/// Shadow pool-ticks a rule spent over a run of `ticks`: each reading
/// delivered with an earlier tick's arrivals advances every shadow pool.
pub(super) fn updates(ticks: usize, delay: usize, len: usize, changes: Option<Changes>) -> usize {
    ticks.saturating_sub(delay + 1).min(len - 1) * shadows(changes.unwrap_or(LANDED))
}

/// What something outside an arm does to the size it asks for.
pub(super) type Outside<'a> = &'a dyn Fn(Decide) -> Decide;

/// One rule's bill on a case replayed without threads, and its shadow pool-ticks.
pub(super) fn replayed(
    days: &[u64],
    delay: usize,
    host: Host,
    outside: Outside,
    changes: Option<Changes>,
) -> (u64, usize) {
    let mut ticks = 0;
    let arm = outside(decide(host.ticks as u64, changes));
    let cost = queued_cost(days, delay, host, arm, |_| ticks += 1);
    (
        cost.iter().sum(),
        updates(ticks, delay, days.len(), changes),
    )
}

pub(crate) fn print(jobs: &[u64]) {
    let rules = rules();
    println!(
        "One rule carrying the four live changes worth keeping. The rule ranks its bands on shadow pools: imagined pools, one for each band, fed the same arrivals as the real one. Measured starts: the shadow pools use the host's count of the ticks the rule's own starts took, in place of the figure told once. Aged shadows: they get readings as old as the rule's own. Both ways of sizing: each band is offered sized on the backlog alone and on the backlog with the arrivals due. Reset when moved from outside: when the pool is not the size the rule last asked for, its shadow pools are set to the real pool's size and backlog. Numbers a caller set: 0."
    );
    println!(
        "Checked on every case below without threads: with no change the rule asks for the landed rule's size at every tick. Each change's own trial runs this rule with that change alone."
    );
    println!(
        "First on real threads on the work clock, beside the ten fixed bands; every arm does the same work and matches its thread-free replay size for size."
    );
    let mut live = Tally::new(rules.len());
    with_cases(jobs, |cases, _, _| {
        for (name, series, delay, host, told, first) in cases {
            let (delay, host, told, first) = (*delay, *host, *told, *first);
            no_change_is_landed(name.trim(), series, delay, host, told, first);
            let (ours, best) = live_bills(&rules, series, delay, host, told, first);
            println!("{name}\n  best of the ten fixed bands known afterwards | {best}");
            println!(
                "  rule | bill | holding growing waiting | starts stops | against the best band | shadow pool-ticks"
            );
            for ((rule, changes), run) in rules.iter().zip(&ours) {
                println!(
                    "  {rule} | {} | {} {} {} | {} {} | {:+.2}% | {}",
                    run.bill(),
                    run.holding,
                    run.growing,
                    run.waiting,
                    run.starts,
                    run.stops,
                    gap(run.bill(), best),
                    updates(run.sizes.len(), delay, series.len(), *changes)
                );
            }
            let bills: Vec<_> = ours.iter().map(|run| run.bill()).collect();
            live.case(name.trim(), best, &bills);
        }
    });
    println!("\nThe live cases.");
    live.report(&rules);
    week(jobs, &rules, &mut live);
    println!(
        "\nBoth sets together, each case once: five of the wider set's cases are live cases too."
    );
    live.report(&rules);
}

/// The same rules on a wider set, without threads: every adjacent pair of
/// the recorded week, two hosts, four ages of reading. Each pair starts
/// cold; only day two and the drain are billed. Adds to `all` the cases
/// the live set does not already hold.
fn week(jobs: &[u64], rules: &Rules, all: &mut Tally) {
    let told = SESSION.ticks as u64;
    let hosts = [
        ("starts take 3 ticks", SESSION),
        ("one start begun a tick", CROWDED),
    ];
    println!(
        "\nA wider set, without threads: each adjacent pair of the recorded week on two hosts, with readings 0, 1, 4 and {LATE} ticks old. The rule is told {told} ticks on both hosts, and nothing outside it moves the pool."
    );
    println!(
        "host | learning/scored day | reading age | best of ten fixed | as landed (gap) | all four (gap) | all but each change in turn: {}",
        PARTS.map(|(name, _)| name).join(", ")
    );
    let bill = |days: &[u64], delay, host, arm| {
        queued_cost(days, delay, host, arm, |_| {})
            .iter()
            .sum::<u64>()
    };
    let mut tally = Tally::new(rules.len());
    let mut furthest = (f64::MIN, None);
    for (h, (host_name, host)) in hosts.into_iter().enumerate() {
        for (pair, days) in jobs.windows(2 * DAY).step_by(DAY).enumerate() {
            for delay in [0, 1, 4, LATE] {
                let place = format!("{host_name}, scored day {}, readings {delay} old", pair + 2);
                no_change_is_landed(&place, days, delay, host, told, None);
                let bands = [backlog as Law, due]
                    .map(|law| STATIONS.map(|s| bill(days, delay, host, sized_on(law, s, delay))));
                let best = *bands.iter().flatten().min().unwrap();
                let bills: Vec<_> = rules
                    .iter()
                    .map(|(_, changes)| bill(days, delay, host, decide(told, *changes)))
                    .collect();
                println!(
                    "{host_name} | {}/{} | {delay} | {best} | {} ({:+.2}%) | {} ({:+.2}%) | {:?}",
                    pair + 1,
                    pair + 2,
                    bills[0],
                    gap(bills[0], best),
                    bills[1],
                    gap(bills[1], best),
                    &bills[2..]
                );
                if gap(bills[1], best) > furthest.0 {
                    furthest = (gap(bills[1], best), Some((days, delay, host)));
                }
                tally.case(&place, best, &bills);
                // The first pair is live on the first host at every age,
                // and on the second with readings on time.
                if pair > 0 || (h > 0 && delay > 0) {
                    all.case(&place, best, &bills);
                }
            }
        }
    }
    tally.report(rules);
    let (days, delay, host) = furthest.1.unwrap();
    println!(
        "Where the rule with all four is furthest from the best band ({}): bill | holding growing waiting | billed ticks on a band sized with the arrivals due | ticks its starts took, mean as last reported",
        tally.worst[1].1
    );
    for (name, changes) in rules {
        let (parts, forward, mean) = watched(days, delay, host, told, changes.unwrap_or(LANDED));
        let [holding, growing, waiting] = parts;
        println!(
            "  {name} | {} | {holding} {growing} {waiting} | {forward} | {mean:.2}",
            parts.iter().sum::<u64>()
        );
    }
    let ways = [
        (backlog as Law, "the backlog"),
        (due, "the backlog and the arrivals due"),
    ];
    let (best, spare, way) = ways
        .into_iter()
        .flat_map(|(law, way)| {
            STATIONS.map(|spare| {
                (
                    bill(days, delay, host, sized_on(law, spare, delay)),
                    spare,
                    way,
                )
            })
        })
        .min()
        .unwrap();
    println!("  best fixed band: {spare} spare, sized on {way} | {best}");
}

/// The landed rule, the three changes other than the wider menu together,
/// and those three with each taken away in turn.
fn three_rules() -> Vec<(String, Option<Changes>)> {
    let narrow = |changes| Changes {
        sizing: Sizing::Backlog,
        ..changes
    };
    let mut rules = Vec::with_capacity(5);
    rules.extend([("landed".into(), None), ("three".into(), Some(THREE))]);
    for (name, rest) in PARTS {
        // The menu's own entry is the three; the others each lack one of them.
        if rest.sizing == Sizing::Both {
            rules.push((format!("without {name}"), Some(narrow(rest))));
        }
    }
    rules
}

/// One replayed case of the shakedown.
pub(super) struct Replay<'a> {
    pub(super) place: String,
    pub(super) days: Cow<'a, [u64]>,
    /// Ticks every reading is late.
    pub(super) delay: usize,
    pub(super) host: Host,
    /// The workers an outside command opens the billed day with.
    pub(super) first: Option<u64>,
    /// Whether the eleven live cases lack it.
    pub(super) unique: bool,
}

/// The shakedown's replayed cases, group by group under each group's title.
pub(super) fn replays(jobs: &[u64]) -> Vec<(String, Vec<Replay<'_>>)> {
    let ages = [0, 1, 4, LATE];
    let mut groups = Vec::with_capacity(4);
    for (label, host, live_ages) in [
        ("parallel 3", SESSION, &ages[..]),
        ("queued 3", CROWDED, &ages[..1]),
        ("instant 0", INSTANT, &ages[..1]),
    ] {
        let mut cases = Vec::new();
        for (pair, days) in jobs.windows(2 * DAY).step_by(DAY).enumerate() {
            for delay in ages {
                cases.push(Replay {
                    place: format!("{label}, day {}, age {delay}", pair + 2),
                    days: Cow::Borrowed(days),
                    delay,
                    host,
                    first: None,
                    // First pair: all four parallel cases, on-time queued and
                    // on-time honestly reported instant starts are in the live set.
                    unique: pair != 0 || !live_ages.contains(&delay),
                });
            }
        }
        groups.push((format!("Adjacent day pairs, {label}"), cases));
    }
    let days = &jobs[..2 * DAY];
    let level = days.iter().sum::<u64>().div_ceil(days.len() as u64);
    let still = Cow::Owned(vec![level; days.len()]);
    groups.push((
        "Outside command with late readings".into(),
        late_openings(days, still, level).collect(),
    ));
    groups
}

pub(super) fn late_openings<'a>(
    days: &'a [u64],
    still: Cow<'a, [u64]>,
    level: u64,
) -> impl Iterator<Item = Replay<'a>> {
    [
        ("still", still, level),
        ("recorded", Cow::Borrowed(days), 0),
    ]
    .into_iter()
    .flat_map(move |(label, series, first)| {
        [1, 4, LATE].map(|delay| Replay {
            place: format!("{label}, day 2 opened at {first}, age {delay}"),
            days: series.clone(),
            delay,
            host: SESSION,
            first: Some(first),
            unique: true,
        })
    })
}

/// What a case replayed without threads would have paid under each
/// alternative known afterwards: the best of the ten fixed bands, then the
/// best pool sized once and its size, every size in the grant tried.
pub(super) fn afterwards(
    days: &[u64],
    delay: usize,
    host: Host,
    first: Option<u64>,
) -> (u64, (u64, u64)) {
    judged(days, delay, host, &|arm| opened(first, arm))
}

/// [`afterwards`], whatever is done to every arm from `outside`.
pub(super) fn judged(
    days: &[u64],
    delay: usize,
    host: Host,
    outside: Outside,
) -> (u64, (u64, u64)) {
    let play = |arm: Decide| {
        let cost = queued_cost(days, delay, host, outside(arm), |_| {});
        cost.iter().sum::<u64>()
    };
    let band = [backlog as Law, due]
        .into_iter()
        .flat_map(|law| STATIONS.map(|spare| play(sized_on(law, spare, delay))))
        .min()
        .unwrap();
    let sized = (1..=GRANT).map(|size| (play((once(size, "").1)()), size));
    (band, sized.min().unwrap())
}

/// A full three-way treatment and its single removals, with the wider sizing menu off.
pub(crate) fn shakedown(jobs: &[u64]) {
    let rules = three_rules();
    let mut all = Tally::new(rules.len());
    let mut work = [0usize; 5];
    let mut group = Tally::new(rules.len());
    println!(
        "Numbers a caller set: 0. Each rule ranks five backlog bands. For each case: bill | gap to the best of ten fixed bands | shadow pool-ticks (not charged to service)."
    );
    let mut record = |place: &str, best, scores: [(u64, usize); 5], group: &mut Tally, unique| {
        println!("{place}: best fixed {best}");
        for ((name, _), (bill, ticks)) in rules.iter().zip(scores) {
            println!("  {name} | {bill} | {:+.2}% | {ticks}", gap(bill, best));
        }
        let bills = scores.map(|(bill, _)| bill);
        group.case(place, best, &bills);
        if unique {
            all.case(place, best, &bills);
            for (sum, (_, ticks)) in work.iter_mut().zip(scores) {
                *sum += ticks;
            }
            if bills[1] > bills[0] {
                println!(
                    "  Three dearer: {place} | {} vs {} (+{})",
                    bills[1],
                    bills[0],
                    bills[1] - bills[0]
                );
            }
        }
    };
    with_cases(jobs, |cases, _, _| {
        for (place, days, delay, host, told, first) in cases {
            let (runs, best) = live_bills(&rules, days, *delay, *host, *told, *first);
            let scores = std::array::from_fn(|i| {
                (
                    runs[i].bill(),
                    updates(runs[i].sizes.len(), *delay, days.len(), rules[i].1),
                )
            });
            record(place.trim(), best, scores, &mut group, true);
        }
    });
    println!("Eleven live cases:");
    group.summary(&rules);
    let mut replay =
        |place: &str, days: &[u64], delay, host: Host, first, group: &mut Tally, unique| {
            let play = |arm| {
                let cost = queued_cost(days, delay, host, opened(first, arm), |_| {});
                cost.iter().sum::<u64>()
            };
            let best = [backlog as Law, due]
                .into_iter()
                .flat_map(|law| STATIONS.map(|s| play(sized_on(law, s, delay))))
                .min()
                .unwrap();
            let scores = std::array::from_fn(|i| {
                replayed(days, delay, host, &|arm| opened(first, arm), rules[i].1)
            });
            record(place, best, scores, group, unique);
        };
    for (title, cases) in replays(jobs) {
        let mut group = Tally::new(rules.len());
        for case in &cases {
            replay(
                &case.place,
                &case.days,
                case.delay,
                case.host,
                case.first,
                &mut group,
                case.unique,
            );
        }
        println!("{title}:");
        group.summary(&rules);
    }
    println!("All distinct cases (six repeats excluded):");
    all.summary(&rules);
    println!("Shadow pool-ticks across distinct cases, in rule order: {work:?}");
}

/// The real rule still decides. Only its request at the opening of each
/// billed day is replaced; no override is applied during the drain.
pub(super) fn daily_open(len: usize, size: u64, mut arm: Decide) -> Decide {
    Box::new(move |t, held, reading, starts| {
        let next = arm(t, held, reading, starts);
        if t % DAY == 0 && (DAY..len).contains(&t) {
            size
        } else {
            next
        }
    })
}

/// The shakedown's rules over the recorded week run without a break, the
/// nearest thing here to unattended use: every day after the first is
/// billed, and no rule is ever started again.
pub(crate) fn unbroken(jobs: &[u64]) {
    let rules = three_rules();
    println!(
        "The landed rule, the three changes together, and the three with each taken away in turn, over the recorded week run without a break: no rule is started again, and days two to seven and the drain are billed. Each rule ranks five backlog bands. Numbers a caller set: 0."
    );
    println!(
        "Every run is replayed without threads. Known afterwards: the best of the ten fixed bands, and the best pool sized once, every size from 1 to {GRANT} tried. Whatever is done to a rule's pool from outside is done to theirs."
    );
    weeks(
        jobs,
        &rules,
        "Nothing outside a rule moves its pool.",
        &|arm| arm,
    );
    let len = jobs.len();
    weeks(
        jobs,
        &rules,
        "An outside command empties the pool as each billed day opens.",
        &|arm| daily_open(len, 0, arm),
    );
    let told = SESSION.ticks as u64;
    let (runs, best) = live_bills(&rules, jobs, LATE, SESSION, told, None);
    println!(
        "\nOne of the first twelve on real threads on the work clock: the week on the host whose starts take {told} ticks, every reading {LATE} ticks old, nothing outside moving the pool. Every arm finished the same jobs by count and combined hash and matched its thread-free replay size for size."
    );
    println!("  rule | bill | of it: workers ready, workers starting, jobs waiting | starts stops");
    for ((name, _), run) in rules.iter().zip(&runs) {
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

/// Twelve week-long runs, each host at each age of reading, with the same
/// thing done to every pool from `outside`.
fn weeks(jobs: &[u64], rules: &Rules, title: &str, outside: Outside) {
    let names: Vec<_> = rules.iter().map(|(name, _)| name.as_str()).collect();
    println!(
        "\n{title}\nrun | best fixed band | best pool sized once (its size) | each rule's bill (gap to the cheaper of the two), in order: {}",
        names.join(", ")
    );
    let ages = [0, 1, 4, LATE];
    let mut all = Tally::new(rules.len());
    let mut by_age = ages.map(|_| Tally::new(rules.len()));
    let (mut bands, mut sized) = (0, 0);
    let mut work = [0usize; 5];
    // Runs in which the three were cheaper than, the same as, dearer than
    // the three with one change taken away.
    let mut removed = [[0usize; 3]; 3];
    for (name, host) in [
        ("parallel", SESSION),
        ("queued", CROWDED),
        ("instant", INSTANT),
    ] {
        for (delay, tally) in ages.into_iter().zip(&mut by_age) {
            let place = format!("{name} {}, age {delay}", host.ticks);
            let (band, (once, size)) = judged(jobs, delay, host, outside);
            let best = band.min(once);
            let scores: [(u64, usize); 5] =
                std::array::from_fn(|i| replayed(jobs, delay, host, outside, rules[i].1));
            let bills = scores.map(|(bill, _)| bill);
            let shown = bills.map(|bill| format!("{bill} ({:+.2}%)", gap(bill, best)));
            println!("{place} | {band} | {once} ({size}) | {}", shown.join(" | "));
            if bills[1] > bills[0] {
                println!(
                    "  Three dearer than landed: {place} | {} vs {} (+{})",
                    bills[1],
                    bills[0],
                    bills[1] - bills[0]
                );
            }
            all.case(&place, best, &bills);
            tally.case(&place, best, &bills);
            for (counts, without) in removed.iter_mut().zip(&bills[2..]) {
                counts[match bills[1].cmp(without) {
                    Ordering::Less => 0,
                    Ordering::Equal => 1,
                    Ordering::Greater => 2,
                }] += 1;
            }
            bands += band;
            sized += once;
            for (sum, (_, ticks)) in work.iter_mut().zip(scores) {
                *sum += ticks;
            }
        }
    }
    println!(
        "All twelve runs. The cheaper alternative of each run, known afterwards, added: {} (best fixed bands alone {bands}, best pools sized once alone {sized})",
        all.best
    );
    println!(
        "rule | bills added | against those alternatives added | worst gap to a run's cheaper alternative, and where | runs cheaper, the same, dearer than landed"
    );
    all.rows(names.iter().copied());
    println!(
        "Taking one change away from the three: change in the bills added | runs in which the three were cheaper, the same, dearer"
    );
    for ((i, name), [cheaper, same, dearer]) in names.iter().enumerate().skip(2).zip(removed) {
        println!(
            "  {name} | {:+} | {cheaper} {same} {dearer}",
            all.total[i] as i64 - all.total[1] as i64
        );
    }
    println!("Shadow pool-ticks across the twelve runs, in rule order: {work:?}");
    for (age, tally) in ages.into_iter().zip(&by_age) {
        println!(
            "Readings {age} ticks old, three runs, the same columns. The cheaper alternatives added: {}",
            tally.best
        );
        tally.rows(names.iter().copied());
    }
}
