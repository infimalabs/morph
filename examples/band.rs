//! Where to hold the size of a pool inside a tolerance of demand.
//!
//! ```sh
//! cargo run --release --example band
//! ```

use std::error::Error;
use std::fs;

#[path = "support/snapshot.rs"]
pub mod snapshot;

#[path = "band/rules.rs"]
mod rules;
#[cfg(test)]
#[path = "band/tests.rs"]
mod tests;

use rules::{Band, Costs, Rule};

/// Every tolerance compared.
const TOLERANCES: std::ops::RangeInclusive<u64> = 0..=8;
/// Ticks, and the first demand, of the two made-up sequences.
const TICKS: u64 = 240;
const BASE: u64 = 100;
/// The file sequence: lines read in a tick, and bytes one worker reads.
const BLOCK: usize = 8;
const UNIT: u64 = 128;
/// Ticks, and the first size, of a demand built against a rule.
const WORST: usize = 1_000;
const START: u64 = 1_000;
/// The tolerance at which each built demand is replayed on every rule.
const REPLAYED: u64 = 4;
/// Every count of sizes still allowed up to here is tried.
const TOP: usize = 4_096;

const RULES: [(&str, Rule); 3] = [
    ("centre", Rule::Centre),
    ("nearest", Rule::Nearest),
    ("middle", Rule::Middle),
];
const COSTS: [(u32, u32); 6] = [(1, 2), (2, 1), (2, 3), (3, 2), (1, 3), (3, 1)];

/// Demand rises by one every tick.
fn creep() -> Vec<u64> {
    (0..TICKS).map(|tick| BASE + tick).collect()
}

/// Demand alternates between two values one further apart than the
/// tolerance.
fn flutter(tolerance: u64) -> Vec<u64> {
    (0..TICKS)
        .map(|tick| BASE + (tick % 2) * (tolerance + 1))
        .collect()
}

/// The bytes of each line, line ending included, of every text file
/// directly inside the folder, in path order; and how many files.
fn lines(folder: &str) -> Result<(Vec<u64>, usize), Box<dyn Error>> {
    let mut paths = fs::read_dir(folder)?
        .map(|entry| entry.map(|entry| entry.path()))
        .collect::<Result<Vec<_>, _>>()?;
    paths.sort();
    let texts = paths.iter().filter_map(|path| snapshot::text(path).ok());
    let texts: Vec<String> = texts.filter(|text| !text.is_empty()).collect();
    let bytes = texts.iter().flat_map(|text| text.split_inclusive('\n'));
    Ok((bytes.map(|line| line.len() as u64).collect(), texts.len()))
}

/// Workers needed for each block of lines: its bytes over what one worker
/// reads in a tick, rounded up.
fn workers(lines: &[u64]) -> Vec<u64> {
    let blocks = lines.chunks(BLOCK);
    blocks
        .map(|block| block.iter().sum::<u64>().div_ceil(UNIT))
        .collect()
}

/// Every rule and the oracle's schedule on one demand sequence at
/// every tolerance. Every row starts at the first demand.
fn table(demands: impl Fn(u64) -> Vec<u64>) {
    let names = ["least", "centre", "nearest", "middle"].map(|name| format!("{name:>8}"));
    println!(
        "  {:>9}  {:>32}  {:>32}  {:>42}\n  {:>9}  {}{:>14}{:>14}{:>14}",
        "",
        "started and stopped",
        "ticks the size changed",
        "worker-ticks above / below demand",
        "tolerance",
        format!("{}  ", names.concat()).repeat(2),
        "centre",
        "nearest",
        "middle"
    );
    for tolerance in TOLERANCES {
        let (band, demands) = (Band::even(tolerance), demands(tolerance));
        let start = demands.first().copied().unwrap_or(0);
        let runs = RULES.map(|(_, rule)| rules::replay(rule, band, start, &demands));
        let moved = rules::least(band, start, &demands, u64::abs_diff);
        let changed = rules::least(band, start, &demands, |from, to| u64::from(from != to));
        let cells = |least: u64, of: fn(&rules::Run) -> u64| {
            let rest: String = runs.iter().map(|run| format!("{:>8}", of(run))).collect();
            format!("{least:>8}{rest}")
        };
        let off: String = runs
            .iter()
            .map(|run| format!("{:>7} /{:>5}", run.above, run.below))
            .collect();
        println!(
            "  {tolerance:>9}  {}  {}  {off}",
            cells(moved, |run| run.started + run.stopped),
            cells(changed, |run| run.changes)
        );
    }
}

/// Each rule against the demand built to beat it.
fn worst() {
    println!(
        "\neach rule against the demand built to beat it, {WORST} ticks from a size of {START}: the rule's"
    );
    println!("changes over the least changes any schedule could have made on that same demand.");
    println!("conceded: the most changes middle makes per stretch. Any deterministic rule without");
    println!("foresight can be forced to make that many. Within a stretch, at least one size is");
    println!("allowed throughout; the oracle needs at most one change per stretch.");
    println!(
        "  {:>9}{:>7}{:>10}{:>18}{:>18}{:>18}{:>20}",
        "tolerance", "sizes", "conceded", "centre", "nearest", "middle", "middle's stretches"
    );
    for tolerance in TOLERANCES {
        let band = Band::even(tolerance);
        let mut cells = String::new();
        let mut last = 0;
        for (_, rule) in RULES {
            let demands = rules::worst_for(rule, band, START, WORST);
            let changes = rules::replay(rule, band, START, &demands).changes;
            let least = rules::least(band, START, &demands, |from, to| u64::from(from != to));
            cells += &format!("{:>18}", format!("{changes} / {least}"));
            last = rules::stretches(band, &demands).0;
        }
        println!(
            "  {tolerance:>9}{:>7}{:>10}{cells}{last:>20}",
            band.sizes(),
            rules::conceded(band.sizes())
        );
    }

    let band = Band::even(REPLAYED);
    println!(
        "\nthe three demands built at tolerance {REPLAYED}, each replayed on every rule: changes (started and stopped)"
    );
    println!(
        "  {:<16}{:>16}{:>16}{:>16}{:>16}",
        "built against", "least", "centre", "nearest", "middle"
    );
    for (name, rule) in RULES {
        let demands = rules::worst_for(rule, band, START, WORST);
        let changed = rules::least(band, START, &demands, |from, to| u64::from(from != to));
        let moved = rules::least(band, START, &demands, u64::abs_diff);
        let mut cells = format!("{:>16}", format!("{changed} ({moved})"));
        for (_, rule) in RULES {
            let run = rules::replay(rule, band, START, &demands);
            let cell = format!("{} ({})", run.changes, run.started + run.stopped);
            cells += &format!("{cell:>16}");
        }
        println!("  {name:<16}{cells}");
    }
}

/// Where to sit when a change up and a change down cost differently.
fn unequal() -> Option<()> {
    println!(
        "\na change up and a change down at different costs. forced: the most that changes can cost"
    );
    println!(
        "before none of the sizes still allowed is left, sitting at the best place every time, at 3, 5,"
    );
    println!(
        "9 and 17 sizes. dearer: at how many of the counts of sizes from 2 to {TOP} a rule followed"
    );
    println!(
        "every time costs more than that, and the most it costs more by. misplaced: the counts at"
    );
    println!("which the share cut is not a best place even if every later place is a best one.");
    println!(
        "  {:>9}  {:>18}  {:>18}  {:>18}  share cut misplaced",
        "up : down", "forced at 3 5 9 17", "halfway dearer", "share cut dearer"
    );
    for (up, down) in COSTS {
        let costs = Costs { up, down };
        let best = rules::least_forced(costs, TOP);
        let dearer = |rule: &[u32]| {
            let over = (2..=TOP).map(|count| rule[count] - best[count]);
            over.fold((0usize, 0), |(n, max), gap| {
                (n + usize::from(gap > 0), max.max(gap))
            })
        };
        let cut = rules::share_cut(costs)?;
        let misplaced = rules::misplaced(costs, &best, &cut);
        let (half_misses, half_gap) = dearer(&rules::forced(costs, TOP, rules::halfway));
        let followed = rules::forced(costs, TOP, &cut);
        let (misses, gap) = dearer(&followed);
        let small: Vec<String> = [3, 5, 9, 17].iter().map(|&n| best[n].to_string()).collect();
        println!(
            "  {:>9}  {:>18}  {:>18}  {:>18}  {}",
            format!("{up} : {down}"),
            small.join(" "),
            format!("{half_misses} by {half_gap}"),
            format!("{misses} by {gap}"),
            if misplaced.is_empty() {
                "none".into()
            } else {
                format!("{misplaced:?}")
            }
        );
        if misses > 0 {
            let complement = misses > (TOP - 1) / 2;
            if complement {
                print!("    full-policy misses: all counts 2..={TOP} except");
            } else {
                print!("    full-policy misses:");
            }
            for k in 2..=TOP {
                if (followed[k] > best[k]) != complement {
                    print!(" {k}");
                }
            }
            println!();
        }
    }
    Some(())
}

fn main() -> Result<(), Box<dyn Error>> {
    println!(
        "A pool holds a whole number of workers. Each tick brings a demand, and the size must stay"
    );
    println!(
        "within a tolerance of it. When demand leaves the size outside, three rules say where to go:"
    );
    println!("  centre   onto the demand");
    println!("  nearest  to the nearest allowed size");
    println!("  middle   to the middle of the sizes allowed throughout the current stretch");
    println!("           (a new stretch begins when none of those sizes is allowed)");
    println!(
        "least: the best any schedule could do on the same demand, found by trying every allowed size"
    );
    println!(
        "at every tick; the least started and stopped and the least changes may need different schedules."
    );

    println!("\ncreep: demand rises by one a tick for {TICKS} ticks, from {BASE}");
    table(|_| creep());
    println!(
        "\nflutter: demand alternates between {BASE} and one more than the tolerance above it, {TICKS} ticks"
    );
    table(flutter);
    let (lines, files) = lines("examples/support/snapshot")?;
    let demands = workers(&lines);
    println!(
        "\nfiles: the {} lines of the {files} text files in the text snapshot, {} bytes, {BLOCK} lines a tick;",
        lines.len(),
        lines.iter().sum::<u64>()
    );
    println!(
        "demand is the tick's bytes over {UNIT}, rounded up: {} ticks, from {} to {} workers, {} worker-ticks",
        demands.len(),
        demands.iter().min().copied().unwrap_or(0),
        demands.iter().max().copied().unwrap_or(0),
        demands.iter().sum::<u64>()
    );
    table(|_| demands.clone());

    worst();
    unequal().ok_or("a share cut does not exist for these costs")?;
    Ok(())
}
