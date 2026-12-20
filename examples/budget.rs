//! Share a budget among tasks whose turns cost different amounts, known only
//! when each turn ends, and measure how far each task strays from its share
//! of what was spent.
//!
//! ```sh
//! cargo run --offline --release --example budget
//! cargo run --offline --example budget -- serial
//! cargo run --offline --release --example budget -- files examples/support/snapshot docs/proofs
//! ```

use std::collections::HashSet;
use std::error::Error;

use morph::credit::{reserve, settle};
use morph::partition::Partition;
use morph::split::Weights;

#[path = "budget/departure.rs"]
mod departure;
#[path = "budget/lines.rs"]
mod lines;
#[path = "budget/rules.rs"]
mod rules;
#[path = "budget/serial.rs"]
mod serial;
#[path = "support/snapshot.rs"]
pub mod snapshot;
#[cfg(test)]
#[path = "budget/tests.rs"]
mod tests;

use lines::load;
use rules::{Meter, Rule, Sharing, Zero};

/// Shares are whole numbers of this total.
const WHOLE: u64 = 1 << 16;
/// The largest turn in the made-up cost patterns, in spent units.
const CAP: u64 = 64;
const BUDGET: u64 = 1_000_000;
const TASKS: usize = 8;
/// Exhaustive searches shown: tasks, largest turn, look ahead.
const SEARCHES: [(usize, u64, u64); 6] = [
    (2, 4, 1),
    (2, 4, 4),
    (3, 4, 1),
    (3, 4, 2),
    (3, 4, 4),
    (4, 2, 2),
];

#[derive(Clone, Copy)]
enum Costs {
    /// Every turn costs one unit.
    Equal,
    /// Every turn costs 1 to `CAP` units, the same spread for every task.
    Mixed,
    /// Every turn of the first task costs `CAP`; all other turns cost one.
    Heavy,
    /// Each task's fiftieth, hundredth, ... turn costs `CAP`; the rest one.
    Rare,
    /// One turn of ten times `CAP`, the first task's thousandth; the rest one.
    Over,
}

const COSTS: [(Costs, &str); 4] = [
    (Costs::Equal, "all turns 1"),
    (Costs::Mixed, "1 to 64, any task"),
    (Costs::Heavy, "one task always 64"),
    (Costs::Rare, "every 50th turn 64"),
];

fn mix(mut z: u64) -> u64 {
    z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
    z ^ (z >> 31)
}

/// What a task's turn number `turn`, counted from zero, costs. It does not
/// depend on the rule, so every rule faces the same costs.
fn cost(costs: Costs, task: usize, turn: u64) -> u64 {
    match costs {
        Costs::Equal => 1,
        Costs::Mixed => 1 + mix(((task as u64 + 1) << 40) ^ turn) % CAP,
        Costs::Heavy if task == 0 => CAP,
        Costs::Heavy => 1,
        Costs::Rare if turn % 50 == 49 => CAP,
        Costs::Over if task == 0 && turn == 999 => 10 * CAP,
        Costs::Rare | Costs::Over => 1,
    }
}

/// The rules compared. The rotation with carry adds one unit a task a round.
fn rules(cap: u64, tasks: usize) -> [(Rule, &'static str); 6] {
    [
        (Rule::Owed(1), "charged after"),
        (Rule::Owed(cap), "reserve, refund"),
        (Rule::Carry(tasks as u64), "rotation, carry"),
        (Rule::Turns, "equal turns"),
        (Rule::Rotation, "strict rotation"),
        (Rule::Lottery, "lottery"),
    ]
}

fn ends(weights: &[f64], whole: u64) -> Option<Vec<u64>> {
    Some(Weights::of(weights)?.ends(whole).collect())
}

/// Proved limits for `Rule::Owed(look)` among `tasks` with no turn above
/// `cap`, as (behind, ahead) in units of 1/840 of a spent unit:
/// `look (H_n - 1) + (cap - look) H_(n-1)` and `cap - look / n`.
/// None unless `1 <= look <= cap` and `tasks` is 1 through 8.
fn limits(tasks: usize, cap: u64, look: u64) -> Option<(i128, i128)> {
    if !(1..=8).contains(&tasks) || !(1..=cap).contains(&look) {
        return None;
    }
    let (cap, look) = (i128::from(cap), i128::from(look));
    let harmonic = |upto: usize| (1..=upto as i128).map(|k| 840 / k).sum::<i128>();
    let behind = look * (harmonic(tasks) - 840) + (cap - look) * harmonic(tasks - 1);
    Some((behind, 840 * cap - look * 840 / tasks as i128))
}

/// Compare the first `budget` spent units under one rule; the last charged turn may cross it.
/// Before each turn `change` may replace the shares. Returns the meter and the final shares.
fn run(
    rule: Rule,
    mut ends: Vec<u64>,
    budget: u64,
    costs: impl Fn(usize, u64) -> u64,
    mut change: impl FnMut(&Meter) -> Option<Vec<u64>>,
) -> Option<(Meter, Vec<u64>)> {
    let tasks = ends.len();
    let (mut sharing, mut meter) = (Sharing::new(rule, tasks, 1), Meter::new(tasks));
    let mut taken = vec![0u64; tasks];
    while meter.total < budget {
        if let Some(new) = change(&meter) {
            ends = new;
        }
        let task = sharing.pick(&ends)?;
        let cost = costs(task, taken[task]);
        taken[task] += 1;
        sharing.charge(&ends, task, cost)?;
        meter.count_to(&ends, task, cost, budget);
    }
    Some((meter, ends))
}

fn most(values: &[i128], whole: u64) -> f64 {
    values.iter().copied().max().unwrap_or(0) as f64 / whole as f64
}

fn cell(meter: &Meter, whole: u64) -> String {
    format!(
        "{:>10.1} /{:>9.1}",
        most(&meter.behind, whole),
        most(&meter.ahead, whole)
    )
}

/// Whether every task's largest lag, in units of `1 / whole`, is within a
/// limit given in 840ths of a spent unit. Whole-number arithmetic only.
fn within(meter: &Meter, whole: u64, limit: (i128, i128)) -> bool {
    let whole = i128::from(whole);
    meter.behind.iter().all(|&lag| lag * 840 <= whole * limit.0)
        && meter.ahead.iter().all(|&lag| lag * 840 <= whole * limit.1)
}

/// Print one table of fixed shares. Returns how many of its owed-rule runs
/// went beyond their proved limit.
fn fixed(name: &str, weights: &[f64]) -> Option<usize> {
    println!("\n{name}; largest behind / ahead of any task, in spent units");
    let heads: String = COSTS
        .iter()
        .map(|(_, head)| format!("{head:>22}"))
        .collect();
    println!("  {:<16}{heads}", "");
    let mut outside = 0;
    for (rule, label) in rules(CAP, weights.len()) {
        let mut excess = [0; COSTS.len()];
        print!("  {label:<16}");
        for ((costs, _), over) in COSTS.into_iter().zip(&mut excess) {
            let pattern = |task, turn| cost(costs, task, turn);
            let (meter, _) = run(rule, ends(weights, WHOLE)?, BUDGET, pattern, |_| None)?;
            print!("  {}", cell(&meter, WHOLE));
            *over = meter.excess;
            if let Rule::Owed(look) = rule {
                let limit = limits(weights.len(), CAP, look)?;
                outside += usize::from(!within(&meter, WHOLE, limit));
            }
        }
        println!("  excess {excess:?}");
    }
    Some(outside)
}

/// The first task's part of everything spent, in hundredths of a percent.
fn heavy_part(rule: Rule, weights: &[f64]) -> Option<u64> {
    let pattern = |task, turn| cost(Costs::Heavy, task, turn);
    let (meter, _) = run(rule, ends(weights, WHOLE)?, BUDGET, pattern, |_| None)?;
    Some(meter.spent[0] * 10_000 / meter.total)
}

/// Every reachable state of `Rule::Owed(look)` among `tasks` on shares of
/// `whole`, with every turn costing 1 through `cap`: the largest behind and
/// ahead, in units of `1 / whole`, and the number of states.
fn worst(tasks: usize, whole: u64, cap: u64, look: u64) -> Option<(i64, i64, usize)> {
    fn fill(left: u64, tasks: usize, sofar: &mut Vec<u64>, all: &mut Vec<Vec<u64>>) {
        let base = sofar.last().copied().unwrap_or(0);
        if sofar.len() + 1 == tasks {
            sofar.push(base + left);
            all.push(sofar.clone());
            sofar.pop();
            return;
        }
        for width in 0..=left {
            sofar.push(base + width);
            fill(left - width, tasks, sofar, all);
            sofar.pop();
        }
    }
    let mut shares = Vec::new();
    fill(whole, tasks, &mut Vec::new(), &mut shares);
    let start = vec![0i64; tasks];
    let (mut seen, mut open) = (HashSet::from([start.clone()]), vec![start]);
    let (mut behind, mut ahead) = (0, 0);
    // These are mutually exclusive costs for one pick, not multiple bills.
    // Keep the single-turn arithmetic as a control for the owed rule.
    let (mut picked, mut charged) = (vec![0; tasks], vec![0; tasks]);
    while let Some(state) = open.pop() {
        for ends in &shares {
            let shares = Partition::from_ends(ends)?;
            picked.copy_from_slice(&state);
            let task = reserve(&mut picked, shares, look)?;
            for cost in 1..=cap {
                charged.copy_from_slice(&picked);
                settle(&mut charged, shares, task, look, cost)?;
                behind = behind.max(charged.iter().copied().max().unwrap_or(0));
                ahead = ahead.max(-charged.iter().copied().min().unwrap_or(0));
                if !seen.contains(&charged) {
                    seen.insert(charged.clone());
                    open.push(charged.clone());
                }
            }
        }
    }
    Some((behind, ahead, seen.len()))
}

/// A chain of `forks` two-way forks, each one light leaf to fifteen heavy.
/// Returns the total its leaf shares are whole numbers of, then the meter
/// for one list of product shares and the meter for every fork keeping its
/// own balances. Leaves are numbered from the top; the last is the deepest.
fn chain(forks: u32, rule: Rule, costs: Costs) -> Option<(u64, [Meter; 2])> {
    let whole = 16u64.pow(forks);
    let mut flat: Vec<u64> = (0..forks)
        .map(|fork| 15u64.pow(fork) * 16u64.pow(forks - 1 - fork))
        .collect();
    flat.push(15u64.pow(forks));
    let mut sum = 0;
    for end in &mut flat {
        sum += *end;
        *end = sum;
    }
    let leaves = flat.len();
    let pattern = |task, turn| cost(costs, task, turn);
    let (one, _) = run(rule, flat.clone(), BUDGET, pattern, |_| None)?;

    let fork_ends = [1, 16];
    let mut local = vec![Sharing::new(rule, 2, 1); forks as usize];
    let (mut meter, mut taken) = (Meter::new(leaves), vec![0u64; leaves]);
    let mut path = Vec::with_capacity(forks as usize);
    while meter.total < BUDGET {
        path.clear();
        for sharing in &mut local {
            path.push(sharing.pick(&fork_ends)?);
            if path.last() == Some(&0) {
                break;
            }
        }
        let leaf = path.len() - usize::from(path.last() == Some(&0));
        let spent = pattern(leaf, taken[leaf]);
        taken[leaf] += 1;
        for (sharing, &child) in local.iter_mut().zip(&path) {
            sharing.charge(&fork_ends, child, spent)?;
        }
        meter.count_to(&flat, leaf, spent, BUDGET);
    }
    Some((whole, [one, meter]))
}

fn made_up() -> Option<()> {
    println!(
        "{TASKS} tasks compared at {BUDGET} spent units. A turn's cost is known only when it ends."
    );
    println!(
        "Behind is a task's share of everything spent so far less what it spent itself; ahead is"
    );
    println!(
        "the same with the sign turned. Both are read after every turn, and each table shows the"
    );
    println!(
        "largest through the common horizon. Charged cost = measured spend + final turn excess."
    );
    let golden: Vec<f64> = (0..TASKS)
        .map(|task| 0.618_033_988_749_894_9_f64.powi(task as i32))
        .collect();
    let outside = fixed("even shares", &[1.0; TASKS])?
        + fixed(
            "shares falling by the golden ratio, 38.9% down to 1.3%",
            &golden,
        )?;
    let unit = |limit: i128| limit as f64 / 840.0;
    let (after, reserve) = (limits(TASKS, CAP, 1)?, limits(TASKS, CAP, CAP)?);
    println!("\nproved for any shares and any costs up to {CAP}, behind / ahead:");
    println!(
        "  charged after   {:>8.1} /{:>7.1}",
        unit(after.0),
        unit(after.1)
    );
    println!(
        "  reserve, refund {:>8.1} /{:>7.1}",
        unit(reserve.0),
        unit(reserve.1)
    );
    println!(
        "  owed-rule runs in the two tables above beyond their limit, in whole numbers: {outside} of 16"
    );

    println!(
        "\none task always {CAP}, even shares: its part of everything spent (its share is 12.50%)"
    );
    for (rule, label) in rules(CAP, TASKS) {
        let part = heavy_part(rule, &[1.0; TASKS])?;
        println!("  {label:<16}{:>4}.{:02}%", part / 100, part % 100);
    }

    println!("\ngolden shares, costs 1 to {CAP}; at half the budget the shares reverse order:");
    for (rule, label) in rules(CAP, TASKS) {
        let (mut reversed, mut done) = (golden.clone(), false);
        reversed.reverse();
        let reverse = |meter: &Meter| {
            let now = !done && meter.total >= BUDGET / 2;
            done |= now;
            now.then(|| ends(&reversed, WHOLE)).flatten()
        };
        let pattern = |task, turn| cost(Costs::Mixed, task, turn);
        let (meter, _) = run(rule, ends(&golden, WHOLE)?, BUDGET, pattern, reverse)?;
        println!(
            "  {label:<16}{}  excess {}",
            cell(&meter, WHOLE),
            meter.excess
        );
    }

    println!("\nevery sequence of shares in twelfths and of whole costs up to the largest turn,");
    println!("searched to the end; figures in twelfths of a spent unit:");
    println!("  tasks  largest turn  look ahead  most behind (limit)  most ahead (limit)  states");
    for (tasks, cap, look) in SEARCHES {
        let (behind, ahead, states) = worst(tasks, 12, cap, look)?;
        let (limit_behind, limit_ahead) = limits(tasks, cap, look)?;
        println!(
            "  {tasks:>5}{cap:>14}{look:>12}{behind:>13} ({:>3}){ahead:>13} ({:>3}){states:>8}",
            limit_behind / 70,
            limit_ahead / 70
        );
    }
    println!(
        "  look ahead 1 is charged after; look ahead at the largest turn is reserve and refund."
    );

    departure::report()?;

    println!(
        "\neven shares, all turns 1 but one turn of {}, ten times the stated largest:",
        10 * CAP
    );
    for (rule, label) in rules(CAP, TASKS) {
        let pattern = |task, turn| cost(Costs::Over, task, turn);
        let (meter, _) = run(rule, ends(&[1.0; TASKS], WHOLE)?, BUDGET, pattern, |_| None)?;
        println!("  {label:<16}{}", cell(&meter, WHOLE));
    }

    println!(
        "\nchain of 6 forks, 1 light to 15 heavy; largest behind / ahead of any of the 7 leaves"
    );
    println!(
        "  {:<16}{:<20}{:>19}{:>22}",
        "", "", "one list", "fork by fork"
    );
    for (rule, name) in [
        (Rule::Owed(1), "charged after"),
        (Rule::Owed(CAP), "reserve, refund"),
    ] {
        for (costs, label) in [COSTS[0], COSTS[1]] {
            let (whole, [one, forks]) = chain(6, rule, costs)?;
            println!(
                "  {name:<16}{label:<20}{:>9.1} /{:>7.1}{:>13.1} /{:>7.1}  excess {}/{}",
                most(&one.behind, whole),
                most(&one.ahead, whole),
                most(&forks.behind, whole),
                most(&forks.ahead, whole),
                one.excess,
                forks.excess,
            );
        }
    }
    Some(())
}

/// One file's bytes read minus bytes earned at each quarter of the total.
type Quarters = Vec<[i64; 4]>;
/// File shares are whole numbers of this total.
const FILE_WHOLE: u64 = 1 << 24;

/// Each file is a task whose turn reads its next line and costs the bytes of
/// that line, line ending included. A finished file's share goes to zero and
/// `zero` says what becomes of its balance. Returns each file's bytes read
/// minus bytes earned when a quarter, half, three quarters and all of the
/// bytes were read, and the meter, whose lags are in bytes over `FILE_WHOLE`.
fn read(
    rule: Rule,
    files: &[Vec<u64>],
    mut weights: Vec<f64>,
    zero: Zero,
) -> Option<(Quarters, Meter)> {
    let whole = FILE_WHOLE;
    let total: u64 = files.iter().flatten().sum();
    let mut ends = self::ends(&weights, whole)?;
    let mut sharing = Sharing::with(rule, files.len(), 1, zero);
    let mut meter = Meter::new(files.len());
    let mut next = vec![0usize; files.len()];
    let mut quarters = vec![[0i64; 4]; files.len()];
    let mut quarter = 0;
    while meter.total < total {
        let file = sharing.pick(&ends)?;
        let bytes = *files[file].get(next[file])?;
        next[file] += 1;
        sharing.charge(&ends, file, bytes)?;
        meter.count(&ends, file, bytes);
        while quarter < 4 && meter.total * 4 >= total * (quarter as u64 + 1) {
            for (other, at) in quarters.iter_mut().enumerate() {
                at[quarter] = meter.spent[other] as i64 - meter.earned(&ends, other) as i64;
            }
            quarter += 1;
        }
        if next[file] == files[file].len() && meter.total < total {
            weights[file] = 0.0;
            ends = self::ends(&weights, whole)?;
            sharing.left(&ends, file);
        }
    }
    Some((quarters, meter))
}

fn files(folders: &[String]) -> Result<(), Box<dyn Error>> {
    let (names, lines): (Vec<String>, Vec<Vec<u64>>) = load(folders)?.into_iter().unzip();
    if names.len() < 2 {
        return Err("need at least two text files with a line in them".into());
    }
    let sizes: Vec<u64> = lines.iter().map(|file| file.iter().sum()).collect();
    let total: u64 = sizes.iter().sum();
    let cap = lines.iter().flatten().copied().max().unwrap_or(1);
    println!(
        "\n{} text files, {total} bytes on disk; a turn reads one line and costs its bytes,",
        names.len()
    );
    println!(
        "line ending included. Longest line {cap} bytes: the cap that reserve and refund is given."
    );
    for (index, (name, size)) in names.iter().zip(&sizes).enumerate() {
        println!(
            "  file {}: {name}, {size} bytes in {} lines",
            index + 1,
            lines[index].len()
        );
    }
    let refused = "a share rounds to nothing or a balance left its range";
    let by_size: Vec<f64> = sizes.iter().map(|&size| size as f64).collect();
    let mut handed = vec![String::new(); rules(cap, names.len()).len()];
    for (name, weights) in [
        ("shares by bytes on disk", by_size),
        ("even shares", vec![1.0; names.len()]),
    ] {
        println!("\n{name}: bytes read minus bytes earned, at 25% / 50% / 75% / 100% of all bytes");
        println!(
            "  {:<16}{:>6}{:>36}   largest behind / ahead at any turn",
            "", "file", ""
        );
        for ((rule, label), handed) in rules(cap, names.len()).into_iter().zip(&mut handed) {
            let (quarters, meter) =
                read(rule, &lines, weights.clone(), Zero::Kept).ok_or(refused)?;
            let (behind, ahead) = (
                most(&meter.behind, FILE_WHOLE),
                most(&meter.ahead, FILE_WHOLE),
            );
            let (_, other) = read(rule, &lines, weights.clone(), Zero::HandedOn).ok_or(refused)?;
            *handed += &format!(
                "{behind:>10.0} /{ahead:>7.0}{:>10.0} /{:>7.0}",
                most(&other.behind, FILE_WHOLE),
                most(&other.ahead, FILE_WHOLE)
            );
            for (index, at) in quarters.iter().enumerate() {
                let cells: String = at.iter().map(|bytes| format!("{bytes:>9}")).collect();
                let edge = match index {
                    0 => format!("{behind:>12.0} /{ahead:>8.0}"),
                    _ => String::new(),
                };
                let label = if index == 0 { label } else { "" };
                println!("  {label:<16}{:>6}{cells}{edge}", index + 1);
            }
        }
    }
    println!(
        "\nbytes earned are rounded down to a whole byte and the largest behind and ahead to the"
    );
    println!(
        "nearest; a finished file earns nothing more and takes no turn, and what it was ahead or"
    );
    println!("behind when it finished stays with it.");
    println!(
        "\nthe same lines with a finished file's balance handed on to the files still reading, beside"
    );
    println!("the tables above, where it is kept: largest behind / ahead at any turn");
    println!(
        "  {:<16}{:>38}{:>38}\n  {:<16}{:>19}{:>19}{:>19}{:>19}",
        "", "shares by bytes on disk", "even shares", "", "kept", "handed on", "kept", "handed on"
    );
    for ((_, label), cells) in rules(cap, names.len()).into_iter().zip(&handed) {
        println!("  {label:<16}{cells}");
    }
    Ok(())
}

fn main() -> Result<(), Box<dyn Error>> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match args.split_first() {
        Some((mode, folders)) if mode == "files" && !folders.is_empty() => return files(folders),
        Some((mode, [])) if mode == "serial" => return serial::run().map_err(Into::into),
        Some((mode, args)) if mode == "alarm" => return serial::alarm::run(args),
        Some((mode, args)) if mode == "frame-tune" => return serial::frame_tune::run(args),
        Some((mode, args)) if mode == "reservations" => return serial::reservations::run(args),
        Some(_) => {
            return Err(
                "usage: budget [serial | files FOLDER... | alarm [PAIRS FILE] | frame-tune [FILE [HISTORY]] | reservations [FILE|-]]".into(),
            );
        }
        None => {}
    }
    made_up().ok_or("a made-up run was refused")?;
    files(&["examples/support/snapshot".into()])
}
