//! Whether the rule should forget when it picks the lookback it follows.
use super::kept::{Rules, THREE, Tally};
use super::live::{LATE, queued_ticks};
use super::live_facts::gap;
use super::live_rule::{Changes, Choice, Ladder, Measure, Menu, Span, following};
use super::shifts;
use super::sizes::{self, mean, percents, runs};
use super::thread_host::SESSION;
use super::throttle::DWELLS;
use crate::DAY;
use std::{cell::Cell, cmp::Ordering, rc::Rc};

const CHOICES: [(&str, Choice); 3] = [
    ("every bill since the start", Choice::Start),
    ("the bills of the last day", Choice::Day),
    ("the bills since its pick changed", Choice::Change),
];

/// The lookback a rule with `changes` followed on each billed day of the
/// first run: starts take 3 ticks in parallel, readings on time.
fn followed(jobs: &[u64], changes: Changes) -> Vec<usize> {
    let look = Rc::new(Cell::new(0));
    let seen = Rc::clone(&look);
    let decide = following(SESSION.ticks as u64, changes, move |now| seen.set(now));
    let mut days = Vec::new();
    let day_ends = |t: usize, _| {
        if (t + 1).is_multiple_of(DAY) && t < jobs.len() {
            days.push(look.get());
        }
    };
    queued_ticks(jobs, 0, SESSION, decide, |_| {}, day_ends);
    days
}

/// One stream's twelve runs. A stream that changes size is also judged
/// against the spare count that paid least on each billed day.
fn stream(name: &str, jobs: &[u64], changes_size: bool, rules: &Rules) -> Tally {
    println!(
        "\n{name}: {:.2} jobs a tick.\nrun | cheapest alternative known afterwards | each arm's bill (gap to that alternative)",
        mean(jobs)
    );
    let mut all = Tally::new(rules.len());
    let runs = runs(jobs, rules);
    for run in &runs {
        let steady = run.band.min(run.once.0).min(run.any());
        let best = if changes_size {
            steady.min(run.daily())
        } else {
            steady
        };
        let bill = |bill: &u64| format!("{bill} ({:+.2}%)", gap(*bill, best));
        let shown: Vec<_> = run.bills.iter().map(bill).collect();
        println!("{} | {best} | {}", run.place, shown.join(" | "));
        all.case(&run.place, best, &run.bills);
    }
    println!(
        "  The cheapest alternative of each run, added: {}\n  arm | bills added | against those alternatives added | worst gap to a run's cheapest alternative, and where | runs cheaper, the same, dearer than the first arm",
        all.best
    );
    all.rows(rules.iter().map(|(name, _)| name.as_str()));
    println!(
        "  Lookbacks in ticks on days 2–7 of the first run | last-day vs all-history bills by day across all runs:"
    );
    for (n, (name, changes)) in rules.iter().enumerate() {
        let changes = changes.expect("a rule with changes");
        print!("    {name} |");
        for ticks in followed(jobs, changes) {
            print!(" {ticks}");
        }
        if matches!(changes.choice, Choice::Day) {
            let first = n - n % CHOICES.len();
            let (mut ties, mut extra, mut saved) = (0, 0, 0);
            for run in &runs {
                for (&day, &history) in run.days[n].iter().zip(&run.days[first]) {
                    match day.cmp(&history) {
                        Ordering::Equal => ties += 1,
                        Ordering::Greater => extra += day - history,
                        Ordering::Less => saved += history - day,
                    }
                }
            }
            assert_eq!(all.total[first] + extra, all.total[n] + saved);
            let net = extra as i64 - saved as i64;
            print!(" | {ties} ties, {extra} extra, {saved} saved ({net:+} net)");
        }
        println!();
    }
    all
}

pub(crate) fn print(classes: &[Vec<u64>]) {
    let measured = Menu::Measured(
        Measure::RootMeanSquare,
        Ladder::Proportions,
        Span::Last(DAY),
    );
    let menus = [
        ("the built-in counts", Menu::Counts),
        ("the root mean square of the last day", measured),
    ];
    let mut rules: Vec<(String, Option<Changes>)> = Vec::new();
    for (counts, menu) in menus {
        for (bills, choice) in CHOICES {
            let changes = Changes {
                menu,
                choice,
                ..THREE
            };
            rules.push((format!("{counts}, picking on {bills}"), Some(changes)));
        }
    }
    let looks = DWELLS.map(|ticks| ticks.to_string()).join(", ");
    println!(
        "Each band's shadow pool pays a bill. Each lookback ({looks} ticks) follows the cheapest of five bands over its window. At each day's end, rank the six lookbacks by what their own pools paid since the start, over the last day, or since the pick changed. All hold the starting band through day one and rank on identical histories that evening. The votes can first differ at the end of day two."
    );
    println!(
        "The three-change rule uses built-in spare counts or proportions of RMS arrivals over the last {DAY} ticks. Simulate each week on three hosts (starts take 3 ticks in parallel, 3 through a queue, or none) with readings 0, 1, 4 and {LATE} ticks old. Bill days 2–7, including drain on day 7. Compare with the cheapest alternative in hindsight: a fixed band, a pool sized once or a backlog band with one spare count. On the five changing streams also allow each day's cheapest spare count, a sum no single run necessarily attained. No new knob: a day is the longest lookback."
    );
    let arms: Vec<_> = rules
        .iter()
        .enumerate()
        .map(|(n, (name, _))| format!("{} {name}", n + 1))
        .collect();
    println!(
        "Arms, in the order every table lists them: {}.",
        arms.join("; ")
    );
    let total: Vec<u64> = classes.iter().map(|row| row.iter().sum()).collect();
    // The last stream there is the total unchanged, already among the ten.
    let mut changing = shifts::streams(&total);
    changing.pop();
    let steady = sizes::streams(classes)
        .into_iter()
        .map(|stream| (stream, false));
    let streams: Vec<_> = steady
        .chain(changing.into_iter().map(|stream| (stream, true)))
        .collect();
    // A stream's name up to its colon.
    let short = |name: &str| name.split(':').next().unwrap().to_string();
    let table: Vec<_> = streams
        .iter()
        .map(|((name, jobs), changes_size)| {
            (short(name), stream(name, jobs, *changes_size, &rules))
        })
        .collect();
    println!(
        "\nAll {} streams, twelve runs each.\nstream | each arm's bills added against the cheapest alternatives added, in the order above",
        table.len()
    );
    for (name, all) in &table {
        let gaps: Vec<_> = all.total.iter().map(|&bill| gap(bill, all.best)).collect();
        println!("  {name} | {}", percents(&gaps, " "));
    }
    let best: u64 = table.iter().map(|(_, all)| all.best).sum();
    println!(
        "\nThe cheapest alternative of every run on every stream, added: {best}\narm | largest gap on a stream, and the stream | worst gap on one run, and where | bills added over all the streams | against those alternatives added"
    );
    let paid = |n: usize| -> u64 { table.iter().map(|(_, all)| all.total[n]).sum() };
    for (n, (arm, _)) in rules.iter().enumerate() {
        let gaps = table
            .iter()
            .map(|(name, all)| (gap(all.total[n], all.best), name));
        let (most, at) = gaps.max_by(|a, b| a.0.total_cmp(&b.0)).unwrap();
        let runs = table
            .iter()
            .map(|(name, all)| (all.worst[n].0, name, &all.worst[n].1));
        let (worst, on, run) = runs.max_by(|a, b| a.0.total_cmp(&b.0)).unwrap();
        println!(
            "  {arm} | {most:+.2}% {at} | {worst:+.2}% {on}, {run} | {} | {:+.2}%",
            paid(n),
            gap(paid(n), best)
        );
    }
    println!(
        "\nPicking on recent bills against picking on every bill since the start, the same menu:\narm | bills added over all the streams, and against the first way's | streams it paid less on, the same, more | the stream it paid most less on | the stream it paid most more on"
    );
    for (n, (arm, _)) in rules.iter().enumerate() {
        let first = n - n % CHOICES.len();
        if n == first {
            continue;
        }
        let mut streams = [0; 3];
        for (_, all) in &table {
            streams[match all.total[n].cmp(&all.total[first]) {
                Ordering::Less => 0,
                Ordering::Equal => 1,
                Ordering::Greater => 2,
            }] += 1;
        }
        let [less, same, more] = streams;
        // How far each stream's bills moved against the first way's.
        let moved = || {
            table
                .iter()
                .map(|(name, all)| (gap(all.total[n], all.total[first]), name))
        };
        let (down, least) = moved().min_by(|a, b| a.0.total_cmp(&b.0)).unwrap();
        let (up, most) = moved().max_by(|a, b| a.0.total_cmp(&b.0)).unwrap();
        println!(
            "  {arm} | {} ({:+}, {:+.2}%) | {less} {same} {more} | {down:+.2}% {least} | {up:+.2}% {most}",
            paid(n),
            paid(n) as i64 - paid(first) as i64,
            gap(paid(n), paid(first))
        );
    }
}
