//! Let a pool's size follow the work waiting, and compare it with every
//! fixed pool on the same arrivals.
//!
//! ```sh
//! cargo run --release --example follow
//! ```

#[cfg(test)]
#[allow(dead_code)]
#[path = "band/rules.rs"]
mod band;
#[path = "follow/plant.rs"]
mod plant;
#[allow(dead_code)]
#[path = "classes/pool.rs"]
mod pool;
#[allow(dead_code)]
#[path = "redivide/rules.rs"]
mod rules;
#[allow(dead_code)]
#[path = "hunt/shop.rs"]
mod shop;
#[path = "support/snapshot.rs"]
pub mod snapshot;
#[path = "flux/soaked_branches.rs"]
mod soaked_branches;
#[cfg(test)]
#[path = "follow/tests.rs"]
mod tests;

use plant::{Follow, Outcome, Plant, Ratio, Size};
use rules::{Absorb, Rule};
use std::{error::Error, fs, ops::RangeInclusive};

/// Lines of every file that arrive at each tick.
const BLOCK: usize = 8;
/// Bytes one ready worker reads in a tick.
const RATE: u64 = 64;
/// The warm-ups of the main tables, and the long ones.
const WARM: [u64; 3] = [0, 1, 3];
const LONG: [u64; 3] = [8, 16, 32];
const HORIZONS: [u64; 5] = [1, 2, 4, 8, 16];
const SLACKS: [u64; 6] = [0, 2, 4, 8, 16, 32];
/// The slack of every table that does not sweep it.
const SLACK: u64 = 8;
/// The warm-up at which the cap is tried, and the warm-ups at which the
/// rate limits are.
const SWEPT: u64 = 3;
const LIMITED: [u64; 2] = [1, 3];
const CAPS: [u64; 5] = [64, 48, 32, 24, 20];
const GROW: [Ratio; 4] = [ratio(2, 1), ratio(3, 2), ratio(5, 4), ratio(11, 10)];
const SHRINK: [Ratio; 3] = [ratio(11, 10), ratio(21, 20), ratio(51, 50)];
/// Every fixed size tried.
const FIXED: RangeInclusive<u64> = 1..=256;
/// Dividing afresh by largest remainders, and holding each branch until the
/// branch whose limit comes soonest must change.
const AFRESH: Rule = Rule::Remainders;
const HELD: Rule = Rule::Hold(Absorb::Soonest);

const fn ratio(up: u64, per: u64) -> Ratio {
    Ratio { up, per }
}

/// The bytes of each line of every text file directly inside the folder, in
/// path order.
fn files(folder: &str) -> Result<Vec<Vec<u64>>, Box<dyn Error>> {
    let mut paths = fs::read_dir(folder)?
        .map(|entry| entry.map(|entry| entry.path()))
        .collect::<Result<Vec<_>, _>>()?;
    paths.sort();
    let texts = paths.iter().filter_map(|path| snapshot::text(path).ok());
    let lines = |text: String| -> Vec<u64> {
        text.split_inclusive('\n')
            .map(|line| line.len() as u64)
            .collect()
    };
    Ok(texts.map(lines).filter(|lines| !lines.is_empty()).collect())
}

/// What reaches each file's branch at each tick: its next `BLOCK` lines.
fn arrivals(files: &[Vec<u64>]) -> Vec<Vec<u64>> {
    let ticks = files.iter().map(|lines| lines.len().div_ceil(BLOCK)).max();
    let row = |tick: usize| {
        let block = |lines: &Vec<u64>| lines.iter().skip(tick * BLOCK).take(BLOCK).sum();
        files.iter().map(block).collect()
    };
    (0..ticks.unwrap_or(0)).map(row).collect()
}

fn run(plant: Plant, size: Size, divide: Rule, arrivals: &[Vec<u64>]) -> Outcome {
    plant
        .run(size, divide, arrivals)
        .expect("a rate, sizes and divisions that can be made")
}

/// Totals for one completed run; comparison rows need no tick histories.
struct Metrics {
    ticks: u64,
    paid: u128,
    warming: u128,
    waited: u128,
    moved: u128,
    peak: u64,
}

impl From<&Outcome> for Metrics {
    fn from(out: &Outcome) -> Self {
        Self {
            ticks: out.ticks(),
            paid: out.paid,
            warming: out.warming,
            waited: out.waited(),
            moved: out.moved,
            peak: out.peak,
        }
    }
}

impl std::fmt::Display for Metrics {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "{:>5}  {:>5}  {:>7}  {:>8}  {:>5}  {:>4}",
            self.ticks, self.paid, self.warming, self.waited, self.moved, self.peak
        )
    }
}

struct Fixed {
    size: u64,
    divide: Rule,
    metrics: Metrics,
}

impl Fixed {
    fn print(&self) {
        println!(
            "  fixed {:>3}  {:<21}  {}",
            self.size,
            name(self.divide),
            self.metrics
        );
    }
}

/// Every fixed size on the arrivals, under each of the two divisions.
fn every_fixed(plant: Plant, arrivals: &[Vec<u64>]) -> Vec<Fixed> {
    let one = |size, divide| {
        let out = run(plant, Size::Fixed(size), divide, arrivals);
        Fixed {
            size,
            divide,
            metrics: Metrics::from(&out),
        }
    };
    FIXED
        .flat_map(|size| [AFRESH, HELD].map(|divide| one(size, divide)))
        .collect()
}

/// The fixed size that pays least among those that keep no more waiting.
fn cheapest(fixed: &[Fixed], waited: u128) -> Option<&Fixed> {
    fixed
        .iter()
        .filter(|one| one.metrics.waited <= waited)
        .min_by_key(|one| {
            (
                one.metrics.paid,
                one.metrics.waited,
                one.size,
                one.divide != AFRESH,
            )
        })
}

const HEADER: &str = "ticks   paid  warming    waited  moved  peak";

fn row(label: &str, out: &Outcome, fixed: &[Fixed]) {
    let metrics = Metrics::from(out);
    if let Some(one) = cheapest(fixed, metrics.waited) {
        println!(
            "  {label}  {metrics}    {}% of fixed",
            metrics.paid * 100 / one.metrics.paid
        );
        one.print();
    } else {
        println!("  {label}  {metrics}    no fixed pool waited this little");
    }
}

fn name(divide: Rule) -> &'static str {
    if divide == AFRESH { "afresh" } else { "held" }
}

/// A row for following at this horizon and slack.
fn followed(plant: Plant, horizon: u64, slack: u64, divide: Rule, files: &Files) {
    let follow = Follow {
        slack,
        ..Follow::at(horizon)
    };
    let out = run(plant, Size::Follow(follow), divide, files.arrivals);
    let label = format!(
        "horizon {horizon:>2}  slack {slack:>2}  {:<6}",
        name(divide)
    );
    row(&label, &out, files.fixed);
}

/// The arrivals and every fixed size's run on them at one warm-up.
struct Files<'a> {
    arrivals: &'a [Vec<u64>],
    fixed: &'a [Fixed],
}

fn main() -> Result<(), Box<dyn Error>> {
    let mut args = std::env::args_os().skip(1);
    let catalog = match args.next() {
        None => false,
        Some(flag) if flag == "--fixed" && args.next().is_none() => true,
        Some(flag) if flag == "--soaked" && args.next().is_none() => {
            soaked_branches::print(&arrivals(&files("examples/support/snapshot")?), RATE);
            return Ok(());
        }
        _ => return Err("usage: follow [--fixed | --soaked]".into()),
    };
    let files = files("examples/support/snapshot")?;
    let arrivals = arrivals(&files);
    let lines: Vec<String> = files.iter().map(|lines| lines.len().to_string()).collect();
    let work: u128 = files.iter().flatten().map(|&bytes| u128::from(bytes)).sum();
    let floor = Plant {
        rate: RATE,
        warm: 0,
    }
    .floor(work)
    .ok_or("a rate above zero")?;
    println!(
        "Work arrives at branches; a ready worker removes {RATE} bytes from its branch each tick; a \
         worker\nthat starts or changes branch warms up first. Each tick the size is set, then \
         the pool is divided\nby the work each branch has waiting.\n\
         \x20 demand   workers that would clear the work waiting in the horizon's ticks, rounded up\n\
         \x20 follow   the size stays while it is from demand to demand plus the slack; otherwise \
         it goes to\n\
         \x20          the nearer of the two\n\
         \x20 afresh   divide by largest remainders every tick\n\
         \x20 held     a branch keeps its workers until the branch whose limit comes soonest \
         must change\n\
         paid: worker-ticks, the sizes summed. warming: worker-ticks spent warming up. waited: \
         byte-ticks,\nthe backlog summed after service. moved: starts plus stops in the branches. \
         peak: largest size.\nAfter each following row is the cheapest fixed pool from {} to {} \
         that waited no more.\nTies prefer less waiting, then smaller size, then afresh. Percentages \
         are rounded down.\nUse --fixed to see every fixed size and division.\n",
        FIXED.start(),
        FIXED.end(),
    );
    println!(
        "files: {} generated text files, {} lines, {work} bytes; the next {BLOCK} lines \
         of every file\narrive each tick for {} ticks; no run pays fewer than {floor} worker-ticks",
        files.len(),
        lines.join(" "),
        arrivals.len(),
    );
    if catalog {
        for warm in WARM.into_iter().chain(LONG) {
            println!("\nwarm-up {warm}\n  {:<32}  {HEADER}", "");
            for fixed in every_fixed(Plant { rate: RATE, warm }, &arrivals) {
                fixed.print();
            }
        }
        return Ok(());
    }
    print_followed(&arrivals);
    print_long(&arrivals);
    Ok(())
}

fn print_followed(arrivals: &[Vec<u64>]) {
    for warm in WARM {
        let plant = Plant { rate: RATE, warm };
        let fixed = every_fixed(plant, arrivals);
        let files = Files {
            arrivals,
            fixed: &fixed,
        };
        println!("\nwarm-up {warm}\n  {:<32}  {HEADER}", "");
        let arms = [
            (1, 0, AFRESH),
            (warm + 1, 0, AFRESH),
            (warm + 1, SLACK, AFRESH),
            (warm + 1, SLACK, HELD),
        ];
        for (at, &(horizon, slack, divide)) in arms.iter().enumerate() {
            if !arms[..at].contains(&(horizon, slack, divide)) {
                followed(plant, horizon, slack, divide, &files);
            }
        }
        println!("  every horizon, slack {SLACK}, held");
        for horizon in HORIZONS {
            followed(plant, horizon, SLACK, HELD, &files);
        }
        println!("  every slack, horizon {}, held", warm + 1);
        for slack in SLACKS {
            followed(plant, warm + 1, slack, HELD, &files);
        }
        if warm == SWEPT {
            println!("  a hard cap, horizon {}, slack {SLACK}, held", warm + 1);
            for cap in CAPS {
                let follow = Follow {
                    slack: SLACK,
                    cap: Some(cap),
                    ..Follow::at(warm + 1)
                };
                let out = run(plant, Size::Follow(follow), HELD, arrivals);
                row(&format!("{:<32}", format!("cap {cap}")), &out, &fixed);
            }
        }
        if LIMITED.contains(&warm) {
            println!("  growth limited at horizon 1, slack {SLACK}, held");
            for grow in GROW {
                let follow = Follow {
                    slack: SLACK,
                    grow: Some(grow),
                    ..Follow::at(1)
                };
                let out = run(plant, Size::Follow(follow), HELD, arrivals);
                let label = format!("grow at most {}/{} a tick", grow.up, grow.per);
                row(&format!("{label:<32}"), &out, &fixed);
            }
            println!(
                "  shrinking limited at horizon {}, no slack, held",
                warm + 1
            );
            for shrink in SHRINK {
                let follow = Follow {
                    shrink: Some(shrink),
                    ..Follow::at(warm + 1)
                };
                let out = run(plant, Size::Follow(follow), HELD, arrivals);
                let label = format!("shrink at most {}/{} a tick", shrink.up, shrink.per);
                row(&format!("{label:<32}"), &out, &fixed);
            }
        }
    }
}

fn print_long(arrivals: &[Vec<u64>]) {
    println!("\nlong warm-ups, held\n  {:<32}  {HEADER}", "");
    for warm in LONG {
        let plant = Plant { rate: RATE, warm };
        let fixed = every_fixed(plant, arrivals);
        let files = Files {
            arrivals,
            fixed: &fixed,
        };
        println!("  warm-up {warm}");
        for (horizon, slack) in [(1, 0), (1, SLACK), (warm + 1, 0), (warm + 1, SLACK)] {
            followed(plant, horizon, slack, HELD, &files);
        }
    }
}
