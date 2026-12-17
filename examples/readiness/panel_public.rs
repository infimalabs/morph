//! Bill golden twice, its crossed and plastic rivals and the three fixed rules on two public
//! weeks of submissions a minute: each scheduling class of a Google cluster and Helios Earth.
//! Each series is one record, scored in complete two-hour blocks.
use super::{
    GOLDEN, PLASTIC, WAITS,
    panel_draw::{self, Minutes},
    panel_engine, prices,
};
#[path = "panel_stats.rs"]
mod stats;
use stats::{Estimate, jackknife, pct};
use std::f64::consts::TAU;
use std::path::Path;

const PRICES: [u64; 6] = [1, 2, 4, 8, 16, 32];
// For T jobs in a week, total waits are at most T*(T + one block):
// each job waits at most one block plus all other jobs in its final drain.
// At 16 ticks per wait, even five full series stay below 10^16 ticks
// here, leaving ample room for the linear worker and observation charges.
const MAX_JOBS_PER_SERIES: u64 = 10_000_000;

/// Each tested rule takes every second rung. A crossed rule grows the check spacing
/// by the other ratio.
const TESTED: [(&str, &str); 4] = [
    ("golden2:law", "golden twice"),
    ("golden2:cross", "golden, plastic"),
    ("plastic2:cross", "plastic, golden"),
    ("plastic2:law", "plastic twice"),
];
/// The fixed rules in the engine's order: the break-even hold, on demand and keep one.
const FIXED: [&str; 3] = ["even", "demand", "keep"];
/// The fixed rules, then the tested rules.
const RULES: usize = FIXED.len() + TESTED.len();
/// Golden twice's place among the rules.
const TWICE: usize = FIXED.len();
/// Quarter turns of the phase gap between the golden and plastic turns.
const QUARTERS: usize = 4;

type Bills = [Vec<i64>; RULES];
type Totals = [i64; RULES];

/// Read a week of minute counts into one sparse series per column.
fn columns(path: &Path, width: usize) -> Vec<Minutes> {
    let table =
        std::fs::read_to_string(path).unwrap_or_else(|err| panic!("{}: {err}", path.display()));
    let mut series = vec![Minutes::new(); width];
    let mut rows = 0;
    for (line_no, line) in table.lines().enumerate() {
        if line.starts_with('#') {
            continue;
        }
        let mut fields = line.split_ascii_whitespace();
        for record in &mut series {
            let count = fields.next().and_then(|field| field.parse::<u32>().ok());
            let count = count.unwrap_or_else(|| {
                panic!(
                    "{}:{}: expected {width} job counts",
                    path.display(),
                    line_no + 1
                )
            });
            if count > 0 {
                record.push((rows, count));
            }
        }
        assert!(
            fields.next().is_none(),
            "{}:{}: expected {width} job counts",
            path.display(),
            line_no + 1
        );
        rows += 1;
    }
    assert_eq!(rows, 10080, "{}: expected one week", path.display());
    for (column, record) in series.iter().enumerate() {
        let jobs: u64 = record.iter().map(|&(_, count)| u64::from(count)).sum();
        assert!(
            jobs <= MAX_JOBS_PER_SERIES,
            "{}: column {} exceeds {MAX_JOBS_PER_SERIES} jobs per week",
            path.display(),
            column + 1,
        );
    }
    assert!(
        series
            .iter()
            .all(|record| panel_draw::scored(record).nth(1).is_some()),
        "{}: each series needs at least two scored blocks",
        path.display()
    );
    series
}

/// Each rule's bill in each scored block: the fixed rules in the engine's order, then the tested
/// rules.
fn bills(record: &[(u32, u32)], price: u64) -> Bills {
    let waiting = prices(price)[WAITS];
    let mut bills: Bills = Default::default();
    let mut before = [0; RULES];
    let tested = TESTED.map(|(key, _)| key);
    panel_engine::replay(record, price, waiting, false, &tested, |rule, total| {
        let bill = total.charges(price, waiting, false).iter().sum::<i64>();
        bills[rule].push(bill - before[rule]);
        before[rule] = bill;
    });
    bills
}

/// The cheapest fixed rule of one series.
fn cheapest(total: &Totals) -> usize {
    (0..FIXED.len()).min_by_key(|&r| total[r]).unwrap()
}

/// Rule `arm`'s bill above the sum of each series' cheapest fixed rule, in percent. `less` first
/// takes one block's bills from one series, whose cheapest is then chosen anew.
fn excess(totals: &[Totals], arm: usize, less: Option<(usize, Totals)>) -> f64 {
    let (mut over, mut floor) = (0, 0);
    for (s, &total) in totals.iter().enumerate() {
        let t = match less {
            Some((at, block)) if at == s => std::array::from_fn(|r| total[r] - block[r]),
            _ => total,
        };
        let least = t[cheapest(&t)];
        over += t[arm] - least;
        floor += least;
    }
    pct(over, floor)
}

/// `measure` with its delete-one-block jackknife standard error: each block of each series is
/// left out once.
fn estimate(
    series: &[Bills],
    measure: impl Fn(&[Totals], Option<(usize, Totals)>) -> f64,
) -> Estimate {
    let totals: Vec<Totals> = series
        .iter()
        .map(|bills| bills.each_ref().map(|b| b.iter().sum()))
        .collect();
    let deleted = series.iter().enumerate().flat_map(|(s, bills)| {
        (0..bills[0].len()).map(move |i| (s, bills.each_ref().map(|b| b[i])))
    });
    jackknife(
        measure(&totals, None),
        deleted.map(|block| measure(&totals, Some(block))),
    )
}

/// Blocks whose own cheapest fixed rule differs from the previous block's, all blocks, and
/// golden twice's excess over the series' cheapest fixed rule within the first.
fn turns(bills: &Bills, cheapest: usize) -> [i64; 3] {
    let mut counts = [0; 3];
    let mut last = None;
    for block in (0..bills[0].len()).map(|i| bills.each_ref().map(|b| b[i])) {
        let best = (0..FIXED.len()).min_by_key(|&r| block[r]).unwrap();
        let turned = last.is_some_and(|l| l != best);
        last = Some(best);
        counts[0] += i64::from(turned);
        counts[1] += 1;
        counts[2] += if turned {
            block[TWICE] - block[cheapest]
        } else {
            0
        };
    }
    counts
}

/// One row: the cheapest fixed rule; each fixed rule's total above `floor`, the last of
/// `totals`; golden twice's excess; the share of blocks that turn and the excess within them.
fn row(price: u64, name: &str, cheapest: &str, totals: [i64; 4], turns: [i64; 3], e: Estimate) {
    let floor = totals[3];
    let [even, demand, keep] = [0, 1, 2].map(|r| pct(totals[r] - floor, floor));
    println!(
        "{price:>5}  {name:<14}  {cheapest:<10} {even:>7.2} {demand:>7.2} {keep:>7.2}  \
         {:>+6.2} ({:.2})  {:>5.1}  {:>+8.2}",
        e.value,
        e.se,
        pct(turns[0], turns[1]),
        pct(turns[2], floor)
    );
}

/// Every series at every price, and all series pooled at each price; then the cells where
/// golden twice's bill lies above, level with and below the series' cheapest fixed rule.
fn table(names: &[String], priced: &[Vec<Bills>]) {
    println!(
        "price  series          cheapest      even  demand    keep  golden twice  turns  in turns"
    );
    let mut signs = [0; 3];
    for (&price, cells) in PRICES.iter().zip(priced) {
        let (mut pooled, mut pooled_turns) = ([0; 4], [0; 3]);
        for (name, cell) in names.iter().zip(cells) {
            let sums: Totals = cell.each_ref().map(|b| b.iter().sum());
            let least = cheapest(&sums);
            let totals = [sums[0], sums[1], sums[2], sums[least]];
            let golden = sums[TWICE];
            signs[usize::from(golden <= totals[3]) + usize::from(golden < totals[3])] += 1;
            let turned = turns(cell, least);
            for (sum, part) in pooled.iter_mut().zip(totals) {
                *sum += part;
            }
            for (sum, part) in pooled_turns.iter_mut().zip(turned) {
                *sum += part;
            }
            let e = estimate(std::slice::from_ref(cell), |t, l| excess(t, TWICE, l));
            row(price, name, FIXED[least], totals, turned, e);
        }
        let e = estimate(cells, |t, l| excess(t, TWICE, l));
        row(price, "pooled", "per series", pooled, pooled_turns, e);
    }
    let [above, level, below] = signs;
    println!(
        "Golden twice above, level with and below the cheapest fixed rule: {above}, {level} and \
         {below} of {} cells.",
        above + level + below
    );
}

/// Every cell and each price's pooled series: golden twice's excess, then each other tested
/// rule's excess minus golden twice's, with paired jackknife standard errors. Golden twice holds
/// where both crossed rules cost more by over two standard errors; otherwise the cheapest
/// tested rule is named. Then each rule's counts of cells and its highest cell; last, each
/// rule's pooled excess at each price.
fn flavors(names: &[String], priced: &[Vec<Bills>]) {
    print!("price  series          {:>15}", TESTED[0].1);
    for (_, name) in &TESTED[1..] {
        print!("  {name:>16}");
    }
    println!("  cheapest          holds");
    let (mut held, mut cells) = (0, 0);
    // By rule: the cells where it is cheapest, where it bills every block as golden twice does,
    // and where it costs more or less than golden twice by over two paired errors.
    let mut counts = [[0; 4]; TESTED.len()];
    let mut top: [Option<(Estimate, &str, u64)>; TESTED.len()] = [None; TESTED.len()];
    let mut pooled = Vec::with_capacity(PRICES.len());
    for (&price, series) in PRICES.iter().zip(priced) {
        let rows = names.iter().map(String::as_str).zip(series.chunks(1));
        for (name, part) in rows.chain([("pooled", &series[..])]) {
            let own: [Estimate; TESTED.len()] =
                std::array::from_fn(|i| estimate(part, |t, l| excess(t, TWICE + i, l)));
            let others: [Estimate; TESTED.len() - 1] = std::array::from_fn(|i| {
                estimate(part, |t, l| {
                    excess(t, TWICE + 1 + i, l) - excess(t, TWICE, l)
                })
            });
            let best = (0..TESTED.len())
                .min_by(|&a, &b| own[a].value.total_cmp(&own[b].value))
                .unwrap();
            let holds = others[..2].iter().all(|d| d.value > 2. * d.se);
            let verdict = if holds { "yes" } else { "no" };
            let e = own[0];
            print!("{price:>5}  {name:<14}  {:>+7.2} ({:>5.2})", e.value, e.se);
            for d in &others {
                print!("  {:>+8.2} ({:>5.2})", d.value, d.se);
            }
            println!("  {:<16}  {verdict}", TESTED[best].1);
            if name == "pooled" {
                pooled.push(own);
                continue;
            }
            held += usize::from(holds);
            cells += 1;
            counts[best][0] += 1;
            for (i, n) in counts.iter_mut().enumerate() {
                n[1] += usize::from(part[0][TWICE + i] == part[0][TWICE]);
            }
            for (d, n) in others.iter().zip(&mut counts[1..]) {
                n[2] += usize::from(d.value > 2. * d.se);
                n[3] += usize::from(d.value < -2. * d.se);
            }
            for (high, &e) in top.iter_mut().zip(&own) {
                if high.is_none_or(|(h, _, _)| e.value > h.value) {
                    *high = Some((e, name, price));
                }
            }
        }
    }
    println!("Golden twice holds in {held} of {cells} cells.");
    println!("rule              cheapest  billed alike  dearer  cheaper  highest cell");
    for (i, (_, rule)) in TESTED.iter().enumerate() {
        let (e, name, price) = top[i].unwrap();
        let [least, same, dearer, cheaper] = counts[i];
        println!(
            "{rule:<16}  {least:>8}  {same:>12}  {dearer:>6}  {cheaper:>7}  {:>+6.2} ({:.2}) {name} \
             at {price}",
            e.value, e.se
        );
    }
    print!("Pooled excess with its standard error:\nprice");
    for (_, rule) in &TESTED {
        print!("  {rule:>16}");
    }
    println!();
    for (price, own) in PRICES.iter().zip(&pooled) {
        print!("{price:>5}");
        for e in own {
            print!("  {:>+8.2} ({:>5.2})", e.value, e.se);
        }
        println!();
    }
}

/// The growth of the phase gap between plastic's complex pair turn and the golden angle, in
/// turns a minute: a common step of both turns once a minute beats with the inverse period.
fn beat() -> f64 {
    let golden = 1. / (GOLDEN * GOLDEN);
    let plastic = (1. / PLASTIC - PLASTIC * PLASTIC / 4.)
        .sqrt()
        .atan2(-PLASTIC / 2.)
        / TAU;
    plastic - golden
}

/// Each crossed rule's bill minus golden twice's, in percent of the cheapest fixed rule's, in each
/// quarter turn of the phase gap at the minute each block starts, pooled over series, and the
/// spread from the lowest quarter to the highest when all four have a bill to compare. The control
/// shuffles the quarters among each series' blocks once.
fn interference(records: &[Minutes], priced: &[Vec<Bills>]) {
    let step = beat();
    let ordered: Vec<Vec<u32>> = records
        .iter()
        .map(|record| {
            let gap = |start: u32| (f64::from(start) * step).rem_euclid(1.);
            panel_draw::scored(record)
                .map(|(start, _, _)| (gap(start) * QUARTERS as f64) as u32)
                .collect()
        })
        .collect();
    let mut shuffle = panel_draw::gap_shuffler();
    let shuffled: Vec<Vec<u32>> = ordered
        .iter()
        .map(|quarters| {
            let mut q = quarters.clone();
            shuffle(&mut q);
            q
        })
        .collect();
    let mut blocks = [0; QUARTERS];
    for &q in ordered.iter().flatten() {
        blocks[q as usize] += 1;
    }
    let span = records
        .iter()
        .map(|r| r.last().map_or(0, |l| l.0 + 1 - r[0].0))
        .min()
        .unwrap_or(0);
    println!(
        "The gap grows {step:.7} turn a minute, a beat every {:.2} minutes; the shortest series spans \
         {:.1} beats.\nBlocks in the four quarters: {}, {}, {} and {}.",
        1. / step,
        f64::from(span) * step,
        blocks[0],
        blocks[1],
        blocks[2],
        blocks[3]
    );
    println!("price  rule              order        first   second    third   fourth  spread");
    for (&price, series) in PRICES.iter().zip(priced) {
        for arm in [TWICE + 1, TWICE + 2] {
            for (order, labels) in [("phase", &ordered), ("shuffled", &shuffled)] {
                let (mut over, mut floor) = ([0; QUARTERS], [0; QUARTERS]);
                for (bills, quarters) in series.iter().zip(labels) {
                    let sums: Totals = bills.each_ref().map(|b| b.iter().sum());
                    let least = cheapest(&sums);
                    for (i, &q) in quarters.iter().enumerate() {
                        over[q as usize] += bills[arm][i] - bills[TWICE][i];
                        floor[q as usize] += bills[least][i];
                    }
                }
                let shares: [Option<f64>; QUARTERS] =
                    std::array::from_fn(|q| (floor[q] != 0).then(|| pct(over[q], floor[q])));
                let range = shares
                    .into_iter()
                    .try_fold((f64::INFINITY, f64::NEG_INFINITY), |(lo, hi), share| {
                        share.map(|s| (lo.min(s), hi.max(s)))
                    });
                print!("{price:>5}  {:<16}  {order:<9}", TESTED[arm - TWICE].1);
                for share in shares {
                    match share {
                        Some(share) => print!("  {share:>+7.2}"),
                        None => print!("  {:>7}", "n/a"),
                    }
                }
                if let Some((low, high)) = range {
                    println!("  {:>6.2}", high - low);
                } else {
                    println!("  {:>6}", "n/a");
                }
            }
        }
    }
}

pub(super) fn run(google: &Path, helios: &Path) {
    let names: Vec<_> = (0..4)
        .map(|class| format!("Google class {class}"))
        .chain(["Helios Earth".to_owned()])
        .collect();
    let jobs: Vec<_> = columns(google, 4)
        .into_iter()
        .chain(columns(helios, 1))
        .collect();
    let occupied: Vec<Minutes> = jobs
        .iter()
        .map(|record| record.iter().map(|&(minute, _)| (minute, 1)).collect())
        .collect();
    println!(
        "Golden twice on public weeks under the current tariff. Each series is one record, scored \
         in complete two-hour blocks. The fixed columns give each fixed rule's \
         bill above\nthe cheapest of the three on that series, in percent; then golden twice's, \
         with its\ndelete-one-block jackknife standard error. A turn is a block whose own \
         cheapest fixed rule\ndiffers from the previous block's; the last two columns give the \
         percent of blocks that\nturn and golden twice's excess billed in them, in percent of \
         the same cheapest. The pooled\nrow sums every series and divides by the sum of each \
         series' cheapest.\n\n\
         series          occupied minutes    jobs  scored blocks"
    );
    for (name, record) in names.iter().zip(&jobs) {
        println!(
            "{name:<14}  {:>16}  {:>6}  {:>13}",
            record.len(),
            record.iter().map(|&(_, n)| u64::from(n)).sum::<u64>(),
            panel_draw::scored(record).count()
        );
    }
    let inputs = [
        ("Every job is an offer.", &jobs),
        ("Each occupied minute is one offer.", &occupied),
    ];
    let priced = inputs.map(|(_, records)| {
        PRICES
            .iter()
            .map(|&price| records.iter().map(|r| bills(r, price)).collect::<Vec<_>>())
            .collect::<Vec<_>>()
    });
    for ((title, _), cells) in inputs.iter().zip(&priced) {
        println!("\n{title}");
        table(&names, cells);
    }
    println!(
        "\nAlternating flavors. Each tested rule takes every second rung of one ladder; the \
         crossed\nrules grow the slack by the other ratio. After golden twice's excess, each \
         column gives\nthat rule's excess minus golden twice's, with the paired jackknife \
         standard error."
    );
    for ((title, _), cells) in inputs.iter().zip(&priced) {
        println!("\n{title}");
        flavors(&names, cells);
    }
    println!(
        "\nInterference. A block's quarter is the phase gap between plastic's complex pair turn \
         and\nthe golden angle, both stepped once a minute from the record's first minute, at \
         the\nblock's start."
    );
    for ((title, records), cells) in inputs.iter().zip(&priced) {
        println!("\n{title}");
        interference(records, cells);
    }
}
