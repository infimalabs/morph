//! Divide a fixed pool by the work each branch has left, and count the
//! workers that keeps moving.
//!
//! ```sh
//! cargo run --release --example hunt
//! ```

#[allow(dead_code)]
#[path = "redivide/rules.rs"]
mod rules;
#[path = "hunt/shop.rs"]
mod shop;
#[path = "support/snapshot.rs"]
pub mod snapshot;
#[cfg(test)]
#[path = "hunt/tests.rs"]
mod tests;

use rules::{Absorb, Rule};
use shop::{Divide, Outcome, Shop};
use std::{cmp::Ordering, error::Error, fs};

/// The pool and the bytes one ready worker reads in a tick on the files.
const POOL: u64 = 16;
const RATE: u64 = 64;
/// Every warm-up tried.
const WARM: [u64; 3] = [0, 1, 3];
/// Two branches with the same work under an odd pool, one unit a worker-tick.
const PAIR: [u64; 2] = [1_000, 1_000];
const ODD: u64 = 3;
/// Pools in the rate-normalized file sweep.
const POOLS: std::ops::RangeInclusive<u64> = 2..=32;
const TICKS: u64 = 125;

const ARMS: [(&str, Divide); 5] = [
    ("raw cut", Divide::Raw),
    ("remainders", Divide::Kept(Rule::Remainders)),
    ("owed", Divide::Kept(Rule::Hold(Absorb::Owed))),
    ("soonest", Divide::Kept(Rule::Hold(Absorb::Soonest))),
    ("once", Divide::Once),
];
/// Where the soonest-forced holding rule sits in `ARMS`.
const SOONEST: usize = 3;

/// The bytes of every text file directly inside the folder, in path order.
fn files(folder: &str) -> Result<Vec<u64>, Box<dyn Error>> {
    let mut paths = fs::read_dir(folder)?
        .map(|entry| entry.map(|entry| entry.path()))
        .collect::<Result<Vec<_>, _>>()?;
    paths.sort();
    let texts = paths.iter().filter_map(|path| snapshot::text(path).ok());
    Ok(texts
        .map(|text| text.len() as u64)
        .filter(|&bytes| bytes > 0)
        .collect())
}

fn joined(values: &[u64]) -> String {
    let words: Vec<String> = values.iter().map(u64::to_string).collect();
    words.join(" ")
}

fn run(shop: Shop, divide: Divide, work: &[u64]) -> Result<Outcome, Box<dyn Error>> {
    shop.run(divide, work)
        .ok_or_else(|| "a division could not be made".into())
}

/// Workers moved at ticks that began with more than half the work left.
fn early(out: &Outcome) -> u128 {
    let Some(&all) = out.left.first() else {
        return 0;
    };
    let mut held = vec![0; out.divisions.first().map_or(0, Vec::len)];
    let mut moved = 0;
    for (counts, &left) in out.divisions.iter().zip(&out.left) {
        if u128::from(left) * 2 <= u128::from(all) {
            break;
        }
        moved += rules::moved(&held, counts);
        held.clone_from(counts);
    }
    moved
}

/// Every way of dividing on the same work and pool, at every warm-up.
fn table(pool: u64, rate: u64, work: &[u64]) -> Result<(), Box<dyn Error>> {
    for warm in WARM {
        let shop = Shop { pool, rate, warm };
        let fewest = shop.capacity_bound(work).ok_or("no pool")?;
        println!("  warm-up {warm}: no division finishes before tick {fewest}");
        println!(
            "  {:<10}  {:>5}  {:>5}  {:>10}  {:>7}  {:>7}  {:>8}  branches done at",
            "rule", "ticks", "moved", "early", "warming", "outside", "furthest"
        );
        for (name, divide) in ARMS {
            let out = run(shop, divide, work)?;
            println!(
                "  {name:<10}  {:>5}  {:>5}  {:>10}  {:>7}  {:>7}  {:>8}  {}",
                out.ticks(),
                out.moved,
                early(&out),
                out.warming,
                out.outside,
                out.furthest,
                joined(&out.finished)
            );
        }
    }
    Ok(())
}

/// Integer rate per worker for a nominal `TICKS`-tick run, rounded down.
fn slow(pool: u64, work: &[u64]) -> u64 {
    (work.iter().sum::<u64>() / (pool * TICKS)).max(1)
}

/// One pool, its aggregate capacity lower bound, and the measured policy runs.
type Row = (u64, u64, Vec<Outcome>);

/// Every pool in `POOLS` on the same work, one line a rule at each warm-up.
fn sweep(work: &[u64]) -> Result<(), Box<dyn Error>> {
    println!(
        "  {:>7}  {:<10}  {:>18}  {:>23}  {:>7}  {:>27}",
        "", "", "moved", "ticks past lower bound", "outside", "pools done, against soonest"
    );
    println!(
        "  {:>7}  {:<10}  {:>5} {:>5} {:>6}  {:>6} {:>6} {:>9}  {:>7}  {:>8} {:>9} {:>8}",
        "warm-up",
        "rule",
        "least",
        "most",
        "sum",
        "sum",
        "most",
        "at pool",
        "ticks",
        "sooner",
        "together",
        "later"
    );
    for warm in WARM {
        let mut rows: Vec<Row> = Vec::new();
        for pool in POOLS {
            let shop = Shop {
                pool,
                rate: slow(pool, work),
                warm,
            };
            let fewest = shop.capacity_bound(work).ok_or("no pool")?;
            let outs = ARMS
                .iter()
                .map(|&(_, divide)| run(shop, divide, work))
                .collect::<Result<Vec<_>, _>>()?;
            rows.push((pool, fewest, outs));
        }
        if warm == 0 {
            let (low, high) = rows.iter().fold((u64::MAX, 0), |(lo, hi), &(_, bound, _)| {
                (lo.min(bound), hi.max(bound))
            });
            println!(
                "  zero-warm-up capacity lower bounds: {low} to {high} ticks (no optimum assumed)"
            );
        }
        let mut sooner = Vec::new();
        for (arm, (name, _)) in ARMS.iter().enumerate() {
            let moved = rows.iter().map(|(_, _, outs)| outs[arm].moved);
            let past = |(_, fewest, outs): &Row| outs[arm].ticks() - fewest;
            let (most, at) = rows
                .iter()
                .map(|row| (past(row), row.0))
                .max_by_key(|&(past, pool)| (past, std::cmp::Reverse(pool)))
                .ok_or("no pool")?;
            let outside: u64 = rows.iter().map(|(_, _, outs)| outs[arm].outside).sum();
            let pools = |order: Ordering| -> Vec<u64> {
                let against =
                    |(_, _, outs): &&Row| outs[arm].ticks().cmp(&outs[SOONEST].ticks()) == order;
                rows.iter().filter(against).map(|row| row.0).collect()
            };
            println!(
                "  {warm:>7}  {name:<10}  {:>5} {:>5} {:>6}  {:>6} {most:>6} {at:>9}  {outside:>7}  {:>8} {:>9} {:>8}",
                moved.clone().min().unwrap_or(0),
                moved.clone().max().unwrap_or(0),
                moved.sum::<u64>(),
                rows.iter().map(past).sum::<u64>(),
                pools(Ordering::Less).len(),
                pools(Ordering::Equal).len(),
                pools(Ordering::Greater).len()
            );
            if !pools(Ordering::Less).is_empty() {
                sooner.push(format!(
                    "{name} at pools {}",
                    joined(&pools(Ordering::Less))
                ));
            }
        }
        println!(
            "  warm-up {warm}: done before soonest: {}",
            if sooner.is_empty() {
                "no rule at any pool".to_string()
            } else {
                format!("{}; no other rule at any pool", sooner.join("; "))
            }
        );
    }
    Ok(())
}

fn main() -> Result<(), Box<dyn Error>> {
    println!(
        "A fixed pool of whole workers is divided each tick among branches by the work each has left."
    );
    println!(
        "A ready worker removes a fixed amount of work from its own branch each tick; a worker that"
    );
    println!(
        "starts in a branch is not ready until a warm-up has passed. Each division decides the next"
    );
    println!("tick's weights.");
    println!(
        "  raw cut     the kernel's cut afresh each tick, as it comes: a comparator, not promised to keep"
    );
    println!("              every branch strictly within one worker of its exact share");
    println!("  remainders  afresh each tick: whole parts first, then the largest remainders");
    println!(
        "  owed        hold each branch unless a limit forces it; the branch furthest behind its exact"
    );
    println!("              share takes, the furthest ahead gives");
    println!("  soonest     hold; the branch whose limit comes soonest takes or gives");
    println!(
        "  once        largest remainders at the first tick and whenever a branch runs out of work;"
    );
    println!("              unchanged between");
    println!(
        "moved: workers started plus stopped from an empty pool, the release at the end not counted."
    );
    println!(
        "early: of those, at ticks that began with more than half the work left. warming: worker-ticks"
    );
    println!(
        "spent warming up. outside: ticks some branch was a whole worker or more from its exact share."
    );
    println!("furthest: the most whole workers any branch was from it.");

    let work = files("examples/support/snapshot")?;
    println!(
        "\nfiles: the {} text files in the text snapshot, {} bytes; pool {POOL}, {RATE} bytes a worker-tick",
        work.len(),
        joined(&work)
    );
    table(POOL, RATE, &work)?;

    println!(
        "\ntwo branches with {} units each; pool {ODD}, 1 unit a worker-tick",
        PAIR[0]
    );
    table(ODD, 1, &PAIR)?;

    println!(
        "\nevery pool from {} to {} on the same files: {} pools; rate = max(1, floor(total bytes / ({TICKS} * pool)))",
        POOLS.start(),
        POOLS.end(),
        POOLS.count()
    );
    sweep(&work)
}
