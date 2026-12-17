//! The recommended governor with its five multiples taken from the kernel's
//! cubic family, beside the whole numbers the built-in counts round them to.
use super::kept::{THREE, Tally};
use super::live_facts::gap;
use super::live_rule::{Changes, Ladder, Measure, Menu, Span};
use super::throttle::{DWELLS, START, STATIONS};
use super::{generated, measured, shifts, sizes};
use crate::HORIZON;

/// Ticks of arrivals the recommended governor measures.
const SPAN: usize = 240;
/// The test: bills this many parts in a hundred apart, or largest stream
/// gaps this many points apart, and the two ladders are not counted the same.
const APART: f64 = 1.0;

/// A set's bills added and its largest gap on a stream, under one menu.
fn score(table: &[(String, Tally)], menu: usize) -> (u64, f64) {
    let paid = table.iter().map(|(_, all)| all.total[menu]).sum();
    let gaps = table.iter().map(|(_, all)| gap(all.total[menu], all.best));
    (paid, gaps.fold(f64::MIN, f64::max))
}

pub(crate) fn print(classes: &[Vec<u64>]) {
    const LADDERS: [(&str, Ladder); 2] = [
        ("whole numbers over fifteen", Ladder::Proportions),
        ("the exact stations", Ladder::Stations),
    ];
    let mut rules = vec![("the built-in counts".to_string(), Some(THREE))];
    for (name, ladder) in LADDERS {
        let menu = Menu::Measured(Measure::RootMeanSquare, ladder, Span::Last(SPAN));
        rules.push((name.into(), Some(Changes { menu, ..THREE })));
    }
    let counts = STATIONS.map(|spare| spare.to_string()).join(", ");
    println!(
        "The governor's five multiples, rounded or taken from the kernel. A band lets the pool keep up to a count of workers more than its backlog needs, and the rule chooses among five bands. The recommended governor sets each band's count, every tick, to the nearest whole number to a multiple of the root mean square of the arrivals of the last {SPAN} ticks. Its five multiples are the built-in counts, {counts}, over the middle one, {}. Those counts are a rounding: each is the middle count times one of the five stations of the kernel's cubic family, the positive root of r^3 = 1 + q r at the charges q = -2, -1, 0, 1 and 2. The exact stations use those roots as the multiples and leave the middle count out.",
        STATIONS[START]
    );
    println!("  ladder | each band's multiple of the measure");
    for (name, ladder) in LADDERS {
        let multiple = |(above, below): (u64, u64)| format!("{:.3}", above as f64 / below as f64);
        println!("  {name} | {}", ladder.multiples().map(multiple).join(", "));
    }
    println!(
        "Built-in numbers and their work: the five charges give the five multiples; the middle count turns them into whole numbers, and only the first ladder uses it; the span of {SPAN} ticks is one of the rule's six lookbacks, {DWELLS:?}; the rule sizes its pool to clear its backlog in {HORIZON} ticks; the exact roots are held to 32 binary places, so that rounding to a worker stays whole-number arithmetic. Numbers a caller set: 0."
    );
    println!(
        "The test, fixed before the run: on each of three sets of streams, add each ladder's bills and take its largest gap on a stream to the cheapest alternatives known afterwards. Taking the multiples from the kernel counts as free if, on every set, the two ladders' bills added are less than {APART} part in a hundred apart and their largest stream gaps less than {APART} point apart. The threshold is this trial's own choice."
    );
    println!(
        "The three sets are the ones the recommended governor was judged on, each run and judged as its own command does. Every stream runs over the whole week on three hosts with readings 0, 1, 4 and 16 ticks old: twelve runs, days two to seven billed. Menus, in the order every table lists them: 1 the built-in counts; 2 whole numbers over fifteen; 3 the exact stations."
    );

    let total: Vec<u64> = classes.iter().map(|row| row.iter().sum()).collect();
    let mut sets = Vec::with_capacity(3);

    println!(
        "\nSet one: the six streams of --live-shifts, five that change size and the total as recorded. Four alternatives known afterwards."
    );
    // A stream's name up to its colon.
    let short = |name: &str| name.split(':').next().unwrap().to_string();
    let table: Vec<_> = shifts::streams(&total)
        .iter()
        .map(|(name, jobs)| (short(name), shifts::stream(name, jobs, &rules)))
        .collect();
    shifts::summary(&table, &rules);
    sets.push(("streams that change size", table));

    println!(
        "\nSet two: the twelve streams of --generated-streams. Generated arrivals, not observations. Four alternatives known afterwards."
    );
    let table = generated::fixtures(&rules);
    shifts::summary(&table, &rules);
    sets.push(("generated streams", table));

    println!(
        "\nSet three: the ten steady streams of --steady-spans, the recorded week split or scaled the same way throughout. Three alternatives known afterwards: no spare count of each day."
    );
    let table: Vec<_> = sizes::streams(classes)
        .into_iter()
        .map(|(name, jobs)| {
            let tally = measured::tally(&name, &jobs, &rules);
            (name, tally)
        })
        .collect();
    shifts::summary(&table, &rules);
    sets.push(("steady streams", table));

    println!(
        "\nThe test.\nset | whole numbers over fifteen: bills added, largest stream gap | the exact stations: bills added, largest stream gap | bills apart | largest stream gaps apart | within the test | streams the exact stations paid less on, the same, more | most one stream's gap moved, and the stream"
    );
    let mut within = 0;
    for (set, table) in &sets {
        let ((whole, rounded), (exact, taken)) = (score(table, 1), score(table, 2));
        let (bills, gaps) = (gap(exact, whole), taken - rounded);
        let close = bills.abs() < APART && gaps.abs() < APART;
        within += usize::from(close);
        let mut against = [0; 3];
        let mut most = (0.0, "");
        for (name, all) in table {
            let (whole, exact) = (all.total[1], all.total[2]);
            against[1 + usize::from(exact > whole) - usize::from(exact < whole)] += 1;
            let moved = gap(exact, all.best) - gap(whole, all.best);
            if moved.abs() > f64::abs(most.0) {
                most = (moved, name.as_str());
            }
        }
        let [less, same, more] = against;
        println!(
            "  {set} | {whole}, {rounded:+.2}% | {exact}, {taken:+.2}% | {bills:+.2}% | {gaps:+.2} points | {} | {less} {same} {more} | {:+.2} points {}",
            if close { "yes" } else { "no" },
            most.0,
            most.1
        );
    }
    println!(
        "The exact stations are within the test on {within} of {} sets: by this test, taking the multiples from the kernel is {}.",
        sets.len(),
        if within == sets.len() {
            "free"
        } else {
            "not free"
        }
    );
}
