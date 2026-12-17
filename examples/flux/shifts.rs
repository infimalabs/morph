//! The measured rule on streams that change size during the week.
use super::kept::{Rules, THREE, Tally};
use super::live::LATE;
use super::live_facts::gap;
use super::live_rule::{Changes, Ladder, Measure, Menu, Span};
use super::sizes::{WIDEST, mean, percents, runs, threads};
use super::thread_host::GRANT;
use super::throttle::{DWELLS, START, STATIONS};
use crate::DAY;

/// A stream's size: jobs for every [`WHOLE`] recorded.
const WHOLE: u64 = 1024;
const QUARTER: u64 = WHOLE / 4;
const FOURFOLD: u64 = 4 * WHOLE;
/// The day a step falls on, and the busy day, counted from none.
const TURN: usize = 3;

/// `jobs` with each tick's count taken `size` of that tick times for every
/// [`WHOLE`]. A part of a job is carried to the next tick.
fn resized(jobs: &[u64], size: impl Fn(usize) -> u64) -> Vec<u64> {
    let mut carried = 0;
    let tick = |(t, &jobs): (usize, &u64)| {
        carried += jobs * size(t);
        let whole = carried / WHOLE;
        carried %= WHOLE;
        whole
    };
    jobs.iter().enumerate().map(tick).collect()
}

/// From a quarter to fourfold over `ticks`: doubling over each quarter of
/// them, and straight in between.
fn ramp(t: usize, ticks: usize) -> u64 {
    let leg = ticks / 4;
    let done = (t / leg).min(3);
    let from = QUARTER << done;
    from + from * (t - done * leg) as u64 / leg as u64
}

pub(super) fn busy_day(total: &[u64]) -> (String, Vec<u64>) {
    (
        format!(
            "One busy day: the total, and four times it on day {}",
            TURN + 1
        ),
        resized(total, |t| if t / DAY == TURN { FOURFOLD } else { WHOLE }),
    )
}

/// Five streams made from `total` that change size, and `total` unchanged.
pub(super) fn streams(total: &[u64]) -> Vec<(String, Vec<u64>)> {
    let ticks = total.len();
    let turn = TURN * DAY;
    let hours = ticks / 4 / 60;
    vec![
        (
            format!("A step up: a quarter of the total for {TURN} days, then four times it"),
            resized(total, |t| if t < turn { QUARTER } else { FOURFOLD }),
        ),
        (
            format!("A step down: four times the total for {TURN} days, then a quarter of it"),
            resized(total, |t| if t < turn { FOURFOLD } else { QUARTER }),
        ),
        (
            format!(
                "A ramp up: from a quarter of the total to four times it, doubling every {hours} hours"
            ),
            resized(total, |t| ramp(t, ticks)),
        ),
        (
            format!(
                "A ramp down: from four times the total to a quarter of it, halving every {hours} hours"
            ),
            resized(total, |t| ramp(ticks - 1 - t, ticks)),
        ),
        busy_day(total),
        ("No change: the total as recorded".into(), total.to_vec()),
    ]
}

/// One stream's twelve runs, each judged against its cheapest alternative.
pub(super) fn stream(name: &str, jobs: &[u64], rules: &Rules) -> Tally {
    let sizes: Vec<_> = jobs.chunks(DAY).map(mean).collect();
    println!(
        "\n{name}: {:.2} jobs a tick over the week.\nrun | best fixed band | best pool sized once (its size) | best band at any spare count | best spare count of each day | each menu's bill (gap to the cheapest of the four)",
        mean(jobs)
    );
    let mut all = Tally::new(rules.len());
    let runs = runs(jobs, rules);
    for run in &runs {
        let (once, size) = run.once;
        let (band, any, daily) = (run.band, run.any(), run.daily());
        let best = band.min(once).min(any).min(daily);
        let bill = |bill: &u64| format!("{bill} ({:+.2}%)", gap(*bill, best));
        let shown: Vec<_> = run.bills.iter().map(bill).collect();
        println!(
            "{} | {band} | {once} ({size}) | {any} | {daily} | {}",
            run.place,
            shown.join(" | ")
        );
        all.case(&run.place, best, &run.bills);
    }
    println!(
        "  The cheapest alternative of each run, known afterwards, added: {}",
        all.best
    );
    println!(
        "  menu | bills added | against those alternatives added | worst gap to a run's cheapest alternative, and where | runs cheaper, the same, dearer than the built-in counts"
    );
    all.rows(rules.iter().map(|(name, _)| name.as_str()));
    println!(
        "  Day by day, the twelve runs added.\n  day | jobs a tick | spare count that paid least in the first run | each run's best spare count of the day, added | each menu against that, the built-in counts first"
    );
    for (day, size) in sizes.iter().enumerate().skip(1) {
        let day = day - 1;
        let best: u64 = runs.iter().map(|run| run.day(day).1).sum();
        let menu = |n: usize| runs.iter().map(|run| run.days[n][day]).sum();
        let gaps: Vec<_> = (0..rules.len()).map(|n| gap(menu(n), best)).collect();
        println!(
            "  {} | {size:.2} | {} | {best} | {}",
            day + 2,
            runs[0].day(day).0,
            percents(&gaps, " ")
        );
    }
    all
}

pub(crate) fn print(total: &[u64]) {
    let mut rules: Vec<(String, Option<Changes>)> =
        vec![("the built-in counts".into(), Some(THREE))];
    let root = Measure::RootMeanSquare;
    let last = |ticks: usize| match ticks {
        1 => "the last tick".to_string(),
        _ => format!("the last {ticks} ticks"),
    };
    let mut arm = |name: String, measure, ladder, span| {
        let menu = Menu::Measured(measure, ladder, span);
        rules.push((name, Some(Changes { menu, ..THREE })));
    };
    arm(
        "the root mean square of everything shown".into(),
        root,
        Ladder::Proportions,
        Span::Ever,
    );
    for ticks in DWELLS {
        arm(
            format!("the root mean square of {}", last(ticks)),
            root,
            Ladder::Proportions,
            Span::Last(ticks),
        );
    }
    arm(
        "the root mean square of the lookback followed".into(),
        root,
        Ladder::Proportions,
        Span::Followed,
    );
    arm(
        format!("plastic powers of the root mean square of {}", last(DAY)),
        root,
        Ladder::Plastic,
        Span::Last(DAY),
    );
    arm(
        format!("the mean of {}", last(DAY)),
        Measure::Mean,
        Ladder::Proportions,
        Span::Last(DAY),
    );
    let counts = STATIONS.map(|spare| spare.to_string()).join(", ");
    let looks = DWELLS.map(|ticks| ticks.to_string()).join(", ");
    let menus: Vec<_> = rules
        .iter()
        .enumerate()
        .map(|(n, (name, _))| format!("{} {name}", n + 1))
        .collect();
    println!(
        "The measured rule on streams that change size. A band lets the pool keep up to a count of workers more than its backlog needs. The rule chooses among five bands, and today their counts are built in: {counts}. A measured menu sets each count, every tick, to the nearest whole number to a multiple of a measure of the arrivals the rule has been shown. The measure is the root of the mean of their squares, or their mean where a menu says so. The five multiples are today's counts over the starting band's, {}, or whole powers of the plastic ratio where a menu says so. The measure is taken over a span: everything shown so far, the last so many ticks, or the lookback the rule is ranking its bands over at that tick. Until a span has passed, the measure is of everything shown.",
        STATIONS[START]
    );
    println!(
        "Built-in numbers a measured menu uses, and their work: the five proportions set how much of the measure each band keeps spare; a span of the last so many ticks is one of the six lookbacks the rule already ranks its bands over, {looks} ticks, and the lookback followed is whichever of the six the rule follows that day. A span of everything shown reuses none. Numbers a caller set: 0."
    );
    println!(
        "Each stream below is the recorded total with every tick's jobs taken more or fewer times, a part of a job carried to the next tick; the last is the total unchanged. Each is run over the whole week without a break on three hosts (starts take 3 ticks in parallel, 3 ticks through a queue, or none) with readings 0, 1, 4 and {LATE} ticks old. Days two to seven are billed. Each run is judged against the cheapest of four alternatives picked afterwards: the best of the ten fixed bands with the built-in counts, the best pool sized once at any size from 1 to {GRANT}, the best backlog band at any one spare count from 0 to {WIDEST}, and the spare count that paid least on each billed day, added over the days. The last is not a run anything made: each day is taken from the week-long run that held that count, and a band that changed count each day would carry another pool and backlog into the next."
    );
    println!(
        "Menus, in the order every table lists them: {}.",
        menus.join("; ")
    );
    let streams = streams(total);
    // A stream's name up to its colon.
    let short = |name: &'_ str| name.split(':').next().unwrap().to_string();
    let table: Vec<_> = streams
        .iter()
        .map(|(name, jobs)| (short(name), stream(name, jobs, &rules)))
        .collect();
    summary(&table, &rules);
    let (name, jobs) = &streams[0];
    threads(name, jobs, &rules);
}

pub(super) fn summary(table: &[(String, Tally)], rules: &Rules) {
    println!(
        "\nAll {} streams, twelve runs each.\nstream | each menu's bills added against the cheapest alternatives added, in the order above",
        table.len()
    );
    for (name, all) in table {
        let gaps: Vec<_> = all.total.iter().map(|&bill| gap(bill, all.best)).collect();
        println!("  {name} | {}", percents(&gaps, " "));
    }
    let best: u64 = table.iter().map(|(_, all)| all.best).sum();
    println!(
        "\nThe cheapest alternative of every run on every stream, added: {best}\nmenu | largest gap on a stream, and the stream | worst gap on one run, and where | bills added over all the streams | against those alternatives added"
    );
    for (n, (menu, _)) in rules.iter().enumerate() {
        let gaps = table
            .iter()
            .map(|(name, all)| (gap(all.total[n], all.best), name));
        let (most, at) = gaps.max_by(|a, b| a.0.total_cmp(&b.0)).unwrap();
        let runs = table
            .iter()
            .map(|(name, all)| (all.worst[n].0, name, &all.worst[n].1));
        let (worst, on, run) = runs.max_by(|a, b| a.0.total_cmp(&b.0)).unwrap();
        let paid: u64 = table.iter().map(|(_, all)| all.total[n]).sum();
        println!(
            "  {menu} | {most:+.2}% {at} | {worst:+.2}% {on}, {run} | {paid} | {:+.2}%",
            gap(paid, best)
        );
    }
}
