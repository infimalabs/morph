//! Bands whose spare workers are multiples of the arrivals the rule has
//! measured, in place of built-in counts, on streams of ten sizes.
use super::kept::{Rules, THREE, Tally};
use super::live::LATE;
use super::live_facts::gap;
use super::live_rule::{Changes, Ladder, Measure, Menu, Span};
use super::sizes::{WIDEST, mean, percents, runs, small, streams, threads};
use super::thread_host::GRANT;
use super::throttle::{DWELLS, STATIONS};

const MEASURES: [(&str, Measure); 2] = [
    ("the mean", Measure::Mean),
    ("the root mean square", Measure::RootMeanSquare),
];
const LADDERS: [(&str, Ladder); 3] = [
    ("today's proportions", Ladder::Proportions),
    ("plastic powers", Ladder::Plastic),
    ("golden powers", Ladder::Golden),
];

/// One stream's twelve runs, each judged against the cheapest of its three
/// alternatives.
pub(super) fn tally(name: &str, jobs: &[u64], rules: &Rules) -> Tally {
    let squares: u64 = jobs.iter().map(|jobs| jobs * jobs).sum();
    println!(
        "\n{name}: {:.2} jobs a tick, root mean square {:.2}.\nrun | best fixed band | best pool sized once (its size) | best band at any spare count | each menu's bill (gap to the cheapest of the three)",
        mean(jobs),
        (squares as f64 / jobs.len() as f64).sqrt()
    );
    let mut all = Tally::new(rules.len());
    for run in &runs(jobs, rules) {
        let (once, size) = run.once;
        let (band, any) = (run.band, run.any());
        let best = band.min(once).min(any);
        let bill = |bill: &u64| format!("{bill} ({:+.2}%)", gap(*bill, best));
        let shown: Vec<_> = run.bills.iter().map(bill).collect();
        println!(
            "{} | {band} | {once} ({size}) | {any} | {}",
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
    all
}

/// A stream's [`tally`], added into `totals`: each menu's bills added
/// against the cheapest alternative of each run added.
fn stream(name: &str, jobs: &[u64], rules: &Rules, totals: &mut [u64]) -> Vec<f64> {
    let all = tally(name, jobs, rules);
    for (total, bill) in totals.iter_mut().zip(&all.total) {
        *total += bill;
    }
    all.total.iter().map(|&bill| gap(bill, all.best)).collect()
}

/// Hold the stream's scale fixed and vary only how much arrival history sets its spares.
pub(crate) fn steady_spans(classes: &[Vec<u64>]) {
    const LADDERS: [(&str, Ladder); 2] = [
        ("proportions", Ladder::Proportions),
        ("plastic", Ladder::Plastic),
    ];
    const PER_LADDER: usize = 1 + DWELLS.len();
    const MENUS: usize = 1 + LADDERS.len() * PER_LADDER;
    let mut rules = Vec::with_capacity(MENUS);
    rules.push(("built-in counts".into(), Some(THREE)));
    for (name, ladder) in LADDERS {
        let mut arm = |label: String, span| {
            let menu = Menu::Measured(Measure::RootMeanSquare, ladder, span);
            rules.push((label, Some(Changes { menu, ..THREE })));
        };
        arm(format!("{name}, all history"), Span::Ever);
        for ticks in DWELLS {
            arm(format!("{name}, last {ticks}"), Span::Last(ticks));
        }
    }
    println!(
        "Steady-scale streams: the recorded week, split or scaled the same way throughout. Arrivals still vary each tick. Day one trains; days two to seven and drain are billed. Numbers a caller set: 0."
    );
    println!(
        "RMS uses only delivered arrival counts. Fixed spans in delivered ticks: {DWELLS:?}. All history and each fixed span are separate policies, not choices made online."
    );
    println!("Run columns after the three hindsight alternatives, in order:");
    for (i, (name, _)) in rules.iter().enumerate() {
        println!("  {}: {name}", i + 1);
    }

    let streams = streams(classes);
    let mut totals = [0; MENUS];
    let mut worst = [(f64::NEG_INFINITY, ""); MENUS];
    for (name, jobs) in &streams {
        let gaps = stream(name, jobs, &rules, &mut totals);
        for (record, gap) in worst.iter_mut().zip(gaps) {
            if gap > record.0 {
                *record = (gap, name);
            }
        }
    }
    println!("\nmenu | bills added across all streams | largest stream gap | stream");
    for (((label, _), paid), (gap, name)) in rules.iter().zip(&totals).zip(&worst) {
        println!("  {label} | {paid} | {gap:+.2}% | {name}");
    }
    for ((ladder, _), group) in LADDERS.into_iter().zip(worst[1..].chunks_exact(PER_LADDER)) {
        let ever = group[0].0;
        let count = group[1..].iter().filter(|(gap, _)| *gap <= ever).count();
        println!(
            "{ladder}: {count} of {} finite spans match or improve on the all-history worst stream gap of {ever:+.2}%.",
            DWELLS.len()
        );
    }
}

pub(crate) fn print(classes: &[Vec<u64>]) {
    let mut rules: Vec<(String, Option<Changes>)> =
        vec![("the built-in counts".into(), Some(THREE))];
    for (measured, measure) in MEASURES {
        for (named, ladder) in LADDERS {
            let menu = Menu::Measured(measure, ladder, Span::Ever);
            let name = format!("{named} of {measured}");
            rules.push((name, Some(Changes { menu, ..THREE })));
        }
    }
    let counts = STATIONS.map(|spare| spare.to_string()).join(", ");
    println!(
        "Bands that take their spare workers from the stream. A band lets the pool keep up to a count of workers more than its backlog needs. The rule chooses among five bands, and today their counts are built in: {counts}. A measured menu sets each band's count, every tick, to the nearest whole number to a fixed multiple of a measure of the arrivals the rule has been shown so far: the mean arrivals a tick, or the root of the mean of their squares. Until it is shown an arrival every count is 0. Every menu runs inside the three-change rule. Each stream is run over the whole week without a break on three hosts (starts take 3 ticks in parallel, 3 ticks through a queue, or none) with readings 0, 1, 4 and {LATE} ticks old. Days two to seven are billed. Each run is judged against the cheapest of three alternatives picked afterwards: the best of the ten fixed bands with the built-in counts, the best pool sized once at any size from 1 to {GRANT}, and the best backlog band at any one spare count from 0 to {WIDEST}. Numbers a caller set: 0."
    );
    println!("  ladder | each band's multiple of the measure");
    for (name, ladder) in LADDERS {
        let multiple = |(above, below): (u64, u64)| format!("{:.2}", above as f64 / below as f64);
        println!("  {name} | {}", ladder.multiples().map(multiple).join(", "));
    }
    let streams = streams(classes);
    let mut totals = vec![0; rules.len()];
    let mut table: Vec<_> = streams
        .iter()
        .map(|(name, jobs)| (name, mean(jobs), stream(name, jobs, &rules, &mut totals)))
        .collect();
    table.sort_by(|(_, a, _), (_, b, _)| a.total_cmp(b));
    println!(
        "\nAll {} streams, twelve runs each, the smallest first.\nstream | jobs a tick | each menu's bills added against the cheapest alternatives added, the built-in counts first",
        table.len()
    );
    for (name, mean, gaps) in &table {
        println!("  {name} | {mean:.2} | {}", percents(gaps, " "));
    }
    println!(
        "\nmenu | largest gap on a stream, and the stream | smallest | streams it paid less on than the built-in counts, the same, more"
    );
    let mut minimax = (0, f64::INFINITY);
    for (n, (menu, _)) in rules.iter().enumerate() {
        let gaps = || table.iter().map(|(name, _, gaps)| (gaps[n], name));
        let by = |a: &(f64, _), b: &(f64, _)| a.0.total_cmp(&b.0);
        let (most, at) = gaps().max_by(by).unwrap();
        if most < minimax.1 {
            minimax = (n, most);
        }
        let (least, _) = gaps().min_by(by).unwrap();
        let mut against = [0; 3];
        for (_, _, gaps) in &table {
            // Each stream's gaps share one divisor, so they order as the bills do.
            against[1 + usize::from(gaps[n] > gaps[0]) - usize::from(gaps[n] < gaps[0])] += 1;
        }
        let [less, same, more] = against;
        println!("  {menu} | {most:+.2}% {at} | {least:+.2}% | {less} {same} {more}");
    }
    let (cheapest, &paid) = totals
        .iter()
        .enumerate()
        .min_by_key(|&(_, bill)| bill)
        .unwrap();
    let (safest, worst) = minimax;
    println!(
        "Lowest total over all runs: {} paid {paid}, {} less than the built-in counts.",
        rules[cheapest].0,
        totals[0] - paid
    );
    println!(
        "Smallest worst stream gap: {} at {worst:.2}%, total {}, {} above the least total.",
        rules[safest].0,
        totals[safest],
        totals[safest] - paid
    );
    let (name, jobs) = small(classes);
    threads(&name, &jobs, &rules);
}
