//! Give single turns to the leaves of a tree of tasks, four ways, and measure
//! how far each leaf strays from its share of the turns.
//!
//! ```sh
//! cargo run --offline --release --example turns
//! cargo run --offline --release --example turns -- files examples/support/snapshot docs/proofs
//! ```
#[path = "stations/grid.rs"]
mod grid;
#[path = "support/snapshot.rs"]
pub mod snapshot;

use std::error::Error;

use morph::cubic::{CubicStep, Orientation};
use morph::split::shares;

#[path = "turns/depth.rs"]
mod depth;
#[cfg(test)]
#[path = "turns/tests.rs"]
mod tests;
#[path = "turns/tree.rs"]
mod tree;

use tree::{Meter, RULES, Rule, Shape, Tree, Turns};

const TURNS: u64 = 100_000;

/// Every fork has the same weighted children, `depth` forks deep.
fn balanced(depth: u32, weights: &[f64]) -> Shape {
    if depth == 0 {
        return Shape::Leaf;
    }
    let child = |&weight: &f64| (weight, balanced(depth - 1, weights));
    Shape::Fork(weights.iter().map(child).collect())
}

/// Every fork has one light leaf and one heavy child that forks again.
fn chain(depth: u32, light: f64, heavy: f64) -> Shape {
    if depth == 0 {
        return Shape::Leaf;
    }
    Shape::Fork(vec![
        (light, Shape::Leaf),
        (heavy, chain(depth - 1, light, heavy)),
    ])
}

/// Both root children branch; leaves on the two sides sit at different depths.
fn asymmetric(weights: &[f64; 2]) -> Shape {
    Shape::Fork(vec![
        (weights[0], balanced(1, weights)),
        (weights[1], balanced(3, weights)),
    ])
}

/// Three leaves: v and y share one fork, three to one; z has the other half.
fn opponent_tree() -> Shape {
    let pair = Shape::Fork(vec![(3.0, Shape::Leaf), (1.0, Shape::Leaf)]);
    Shape::Fork(vec![(1.0, pair), (1.0, Shape::Leaf)])
}

/// Run one rule. Before each turn, numbered from zero, `change` may alter
/// the tree and says whether it did. Returns the meter and who took each turn.
fn run(
    mut tree: Tree,
    rule: Rule,
    turns: u64,
    mut change: impl FnMut(&mut Tree, &Turns, u64) -> bool,
) -> (Meter, Vec<Option<usize>>) {
    let (mut state, mut meter) = (Turns::new(rule, &tree, 1), Meter::new(&tree));
    let mut order = Vec::with_capacity(turns as usize);
    for turn in 0..turns {
        if change(&mut tree, &state, turn) {
            state.refresh(&tree);
        }
        let served = state.next(&tree);
        meter.count(state.ends(), served);
        order.push(served);
    }
    (meter, order)
}

fn steady(_: &mut Tree, _: &Turns, _: u64) -> bool {
    false
}

fn most(values: &[i128], whole: u64) -> f64 {
    values.iter().copied().max().unwrap_or(0) as f64 / whole as f64
}

fn row(label: &str, meter: &Meter, whole: u64, proved: &str) {
    let wait = meter.wait.iter().copied().max().unwrap_or(0) as f64 / whole as f64;
    println!(
        "  {label:<13}{:>9.3}{:>9.3}{wait:>10.2}   {proved}",
        most(&meter.behind, whole),
        most(&meter.ahead, whole)
    );
}

/// The kernel's limits for one list of `n`: behind and ahead, in turns.
fn flat_limits(n: usize) -> (f64, f64) {
    let behind: f64 = (2..=n).map(|k| 1.0 / k as f64).sum();
    (behind, 1.0 - 1.0 / n as f64)
}

fn fixed(name: &str, shape: &Shape, bits: u32) -> Option<()> {
    let tree = Tree::new(shape, bits)?;
    let (whole, leaves) = (tree.whole(), tree.leaves.len());
    println!("{name}: {leaves} leaves, {} forks deep", tree.height);
    let nested = tree.nested_limits().map(|limits| {
        let behind = limits.iter().map(|limit| limit.0).max().unwrap_or(0);
        let ahead = limits.iter().map(|limit| limit.1).max().unwrap_or(0);
        let turns = |limit: u128| limit as f64 / (12.0 * whole as f64);
        format!("{:.3} / {:.3}", turns(behind), turns(ahead))
    });
    let mut profiles = Vec::with_capacity(RULES.len());
    for (rule, label) in RULES {
        let (meter, _) = run(Tree::new(shape, bits)?, rule, TURNS, steady);
        profiles.push((label, depth::profile(&tree, &meter)));
        let proved = match rule {
            Rule::Flat => {
                let (behind, ahead) = flat_limits(leaves);
                format!("{behind:.3} / {ahead:.3}")
            }
            Rule::Nested => nested.clone().unwrap_or_default(),
            _ => "none".into(),
        };
        row(label, &meter, whole, &proved);
    }
    println!("  depth: max lag in turns / longest completed gap in root turns (0 = no pair)");
    for (label, profile) in profiles {
        print!("  {label:<13}");
        for (depth, level) in profile.iter().enumerate().filter(|(_, l)| l.leaves > 0) {
            let lag = level.behind as f64 / whole as f64;
            print!(" {depth}: {lag:.3}/{}", level.gap);
        }
        println!();
    }
    Some(())
}

/// The deepest leaf of ever longer chains, fork by fork and in one flat list.
fn deepening() -> Option<()> {
    println!("\nchain, each fork 1 light to 15 heavy: the deepest leaf, over {TURNS} turns");
    println!("  forks   fork by fork: behind  ahead  proved   flat list: behind  ahead");
    for depth in (2..=14).step_by(2) {
        let shape = chain(depth, 1.0, 15.0);
        let tree = Tree::new(&shape, 4)?;
        let (whole, last) = (tree.whole() as f64, tree.leaves.len() - 1);
        let limit = tree.nested_limits()?[last];
        let (nested, _) = run(tree, Rule::Nested, TURNS, steady);
        let (flat, _) = run(Tree::new(&shape, 4)?, Rule::Flat, TURNS, steady);
        println!(
            "  {depth:>5}{:>22.3}{:>7.3}{:>8.3}{:>19.3}{:>7.3}",
            nested.behind[last] as f64 / whole,
            nested.ahead[last] as f64 / whole,
            limit.0 as f64 / (12.0 * whole),
            flat.behind[last] as f64 / whole,
            flat.ahead[last] as f64 / whole
        );
    }
    Some(())
}

/// Swap the weights of a fork's first two children.
fn swap(tree: &mut Tree, fork: usize) {
    let (first, second) = (tree.kids[fork][0], tree.kids[fork][1]);
    let (a, b) = (tree.weight[first], tree.weight[second]);
    tree.set(first, b);
    tree.set(second, a);
}

/// How v's share of its fork moves in the three-leaf tree.
#[derive(Clone, Copy)]
enum Opponent {
    /// One quarter on even turns and three quarters on odd turns.
    LowFirst,
    /// Three quarters on even turns and one quarter on odd turns.
    HighFirst,
    /// Three quarters, unless the rule would then serve v: then one quarter.
    /// This opponent knows the rule's whole state, a lottery's seed included.
    PassedOver,
    /// The same, played against the opponent's own copy of the rule started
    /// from another seed: what is left without the lottery's seed.
    Guessing,
}

/// v's most behind and most ahead, in units of `1 / whole`, and `whole`.
fn opposed(rule: Rule, turns: u64, opponent: Opponent) -> Option<(i128, i128, u64)> {
    let tree = Tree::new(&opponent_tree(), 2)?;
    let whole = tree.whole();
    let mut copy = Turns::new(rule, &tree, 2);
    let give = |tree: &mut Tree, high: bool| {
        tree.set(2, if high { 3.0 } else { 1.0 });
        tree.set(3, if high { 1.0 } else { 3.0 });
    };
    let change = |tree: &mut Tree, state: &Turns, turn: u64| {
        let mut avoid = |mut ahead: Turns| {
            give(tree, true);
            ahead.refresh(tree);
            if ahead.next(tree) == Some(0) {
                give(tree, false);
            }
        };
        match opponent {
            Opponent::LowFirst => give(tree, !turn.is_multiple_of(2)),
            Opponent::HighFirst => give(tree, turn.is_multiple_of(2)),
            Opponent::PassedOver => avoid(state.clone()),
            Opponent::Guessing => avoid(copy.clone()),
        }
        copy.refresh(tree);
        copy.next(tree);
        true
    };
    let (meter, _) = run(tree, rule, turns, change);
    Some((meter.behind[0], meter.ahead[0], whole))
}

/// Halfway, one fork in the right half swaps its shares. Count the turns on
/// which the left half's leaf differs from a run without the swap.
fn disturbed(rule: Rule, shape: &Shape) -> Option<usize> {
    let (_, plain) = run(Tree::new(shape, 8)?, rule, TURNS, steady);
    let right = |tree: &mut Tree, _: &Turns, turn: u64| {
        let now = turn == TURNS / 2;
        if now {
            swap(tree, tree.kids[tree.kids[0][1]][0]);
        }
        now
    };
    let (_, changed) = run(Tree::new(shape, 8)?, rule, TURNS, right);
    let left = |leaf: &Option<usize>| leaf.filter(|&leaf| leaf < 4);
    let differ = plain
        .iter()
        .zip(&changed)
        .filter(|(a, b)| left(a) != left(b));
    Some(differ.count())
}

/// Cancel the last of eight leaves at the first turn that leaves it more
/// than half a turn behind. Returns that turn, the turns the cancelled leaf
/// was given afterwards, and the sum of the rule's balances at the end.
fn cancelled(rule: Rule, settle: bool, shape: &Shape, turns: u64) -> Option<(u64, u64, i64)> {
    let mut tree = Tree::new(shape, 8)?;
    let (mut state, mut meter) = (Turns::new(rule, &tree, 1), Meter::new(&tree));
    let (last, half) = (tree.leaves.len() - 1, i128::from(tree.whole() / 2));
    let (mut gone, mut wasted) = (None, 0);
    for _ in 0..turns {
        let served = state.next(&tree);
        meter.count(state.ends(), served);
        wasted += u64::from(gone.is_some() && served == Some(last));
        if gone.is_none() && meter.lag(last) > half {
            gone = Some(meter.turn);
            tree.set(tree.leaves[last], 0.0);
            state.refresh(&tree);
            if settle {
                state.settle(&tree, last);
            }
        }
    }
    Some((gone?, wasted, state.balance()))
}

fn changing(golden: &[f64]) -> Option<()> {
    let shape = balanced(3, golden);
    println!("\neight leaves, golden forks; halfway, every fork swaps its two shares:");
    for (rule, label) in RULES {
        let tree = Tree::new(&shape, 8)?;
        let whole = tree.whole();
        let all = |tree: &mut Tree, _: &Turns, turn: u64| {
            let now = turn == TURNS / 2;
            for fork in (0..tree.kids.len()).filter(|_| now) {
                if !tree.kids[fork].is_empty() {
                    swap(tree, fork);
                }
            }
            now
        };
        let (meter, _) = run(tree, rule, TURNS, all);
        row(label, &meter, whole, "");
    }

    let turns = 10_000;
    println!("\nthree leaves: v and y split one half, z has the other half. {turns} turns.");
    println!("v's most behind / most ahead when its share of that half is");
    println!("               1/4, 3/4, 1/4, ...     3/4, 1/4, 3/4, ...     3/4 unless v is next");
    let lag = |rule, opponent| {
        let (behind, ahead, whole) = opposed(rule, turns, opponent)?;
        let turns = |lag: i128| lag as f64 / whole as f64;
        Some(format!("{:>9.3} /{:>9.3}", turns(behind), turns(ahead)))
    };
    for (rule, label) in RULES {
        let (low, high) = (
            lag(rule, Opponent::LowFirst)?,
            lag(rule, Opponent::HighFirst)?,
        );
        println!(
            "  {label:<13}{low}   {high}   {}",
            lag(rule, Opponent::PassedOver)?
        );
    }
    println!("  proved for the flat list whatever the shares do: at most 5/6 behind, 2/3 ahead.");
    println!("  fork by fork, 1/4 first: in each eight turns v earns two and is served once.");
    println!("  the last column's opponent knows the rule's state; for the lottery, its seed.");
    let blind = lag(Rule::Lottery, Opponent::Guessing)?;
    println!(
        "  lottery, the same opponent without the seed: {}",
        blind.trim_start()
    );

    let mut tree = Tree::new(&opponent_tree(), 2)?;
    let mut gaps = [0; 2];
    print!("\nSame low-first offers, charging every turn at the root: ");
    for weights in [[1.0, 3.0], [3.0, 1.0]].into_iter().cycle().take(8) {
        tree.retune(&mut gaps, 1, &weights);
        print!("{}", ['v', 'y', 'z'][tree.grant(&mut gaps)]);
    }
    println!();

    println!("\neight leaves, golden forks; halfway, one fork in the right half swaps its shares.");
    println!("turns on which the left half's leaf differs from a run without the swap:");
    for (rule, label) in RULES {
        println!("  {label:<13}{:>7}", disturbed(rule, &shape)?);
    }

    println!(
        "\neight leaves, golden forks; the last is cancelled once half a turn behind; 1000 turns."
    );
    println!("turns later given to the cancelled leaf, with its balance handed on / left alone:");
    for (rule, label) in [RULES[0], RULES[1]] {
        let (at, kept, _) = cancelled(rule, true, &shape, 1000)?;
        let (_, left, _) = cancelled(rule, false, &shape, 1000)?;
        println!("  {label:<13}{kept:>3} / {left}   (cancelled after turn {at})");
    }
    Some(())
}

/// What happened when every leaf read its own lines, one a turn.
struct Outcome {
    /// Turn at which each leaf read its last line, in finishing order.
    finished: Vec<(u64, usize)>,
    /// Turns given to a leaf with nothing left to read.
    wasted: u64,
    bytes: usize,
    /// The most any leaf was behind, up to the first finish, in turns.
    behind: f64,
}

#[derive(Clone, Copy)]
enum WeightBy {
    Lines,
    Bytes,
}

/// A turn consumes one intact line in either run; weights use the original
/// file lengths in the requested unit, not remaining work.
fn work(groups: &[Vec<Vec<&str>>], rule: Rule, by: WeightBy) -> Option<Outcome> {
    let fork = |group: &Vec<Vec<&str>>| {
        let mut total = 0_usize;
        let children = group
            .iter()
            .map(|lines| {
                let weight = match by {
                    WeightBy::Lines => lines.len(),
                    WeightBy::Bytes => lines.iter().map(|line| line.len()).sum(),
                };
                total += weight;
                (weight as f64, Shape::Leaf)
            })
            .collect();
        (total as f64, Shape::Fork(children))
    };
    let mut tree = Tree::new(&Shape::Fork(groups.iter().map(fork).collect()), 16)?;
    let mut left: Vec<_> = groups.iter().flatten().map(|lines| lines.iter()).collect();
    let total: usize = left.iter().map(|lines| lines.len()).sum();
    if tree.leaves.iter().any(|&leaf| tree.share(leaf) == 0) {
        return None;
    }
    let (mut state, mut meter) = (Turns::new(rule, &tree, 1), Meter::new(&tree));
    let whole = tree.whole();
    let mut outcome = Outcome {
        finished: Vec::new(),
        wasted: 0,
        bytes: 0,
        behind: 0.0,
    };
    while outcome.finished.len() < left.len() {
        if meter.turn > 4 * total as u64 {
            return None;
        }
        let served = state.next(&tree).filter(|&leaf| left[leaf].len() > 0);
        meter.count(state.ends(), served);
        let Some(leaf) = served else {
            outcome.wasted += 1;
            continue;
        };
        outcome.bytes += left[leaf].next()?.len();
        if left[leaf].len() == 0 {
            if outcome.finished.is_empty() {
                outcome.behind = most(&meter.behind, whole);
            }
            outcome.finished.push((meter.turn, leaf));
            tree.set(tree.leaves[leaf], 0.0);
            state.refresh(&tree);
            state.settle(&tree, leaf);
        }
    }
    Some(outcome)
}

fn files(folders: &[String]) -> Result<(), Box<dyn Error>> {
    let mut texts = Vec::new();
    for folder in folders {
        let entries = std::fs::read_dir(folder).map_err(|error| format!("{folder}: {error}"))?;
        let mut paths = entries
            .map(|entry| entry.map(|entry| entry.path()))
            .collect::<Result<Vec<_>, _>>()?;
        paths.sort();
        let read = |path: &std::path::PathBuf| {
            let text = snapshot::text(path).ok().filter(|text| !text.is_empty())?;
            Some((path.display().to_string(), text))
        };
        let group: Vec<(String, String)> = paths
            .iter()
            .filter(|path| snapshot::is_file(path))
            .filter_map(read)
            .collect();
        if group.is_empty() {
            return Err(format!("{folder}: no text file with a line in it").into());
        }
        texts.push(group);
    }
    let groups: Vec<Vec<Vec<&str>>> = texts
        .iter()
        .map(|group| {
            group
                .iter()
                .map(|(_, text)| text.split_inclusive('\n').collect())
                .collect()
        })
        .collect();
    let names: Vec<&str> = texts
        .iter()
        .flatten()
        .map(|(name, _)| name.as_str())
        .collect();
    let lines: usize = groups.iter().flatten().map(Vec::len).sum();
    println!(
        "\n{} text files, {lines} lines, one fork for each of: {}",
        names.len(),
        folders.join(" ")
    );
    println!("each file reads one line a turn, including its terminator when present");
    let numbered = |(index, (name, lines)): (usize, (&&str, &Vec<&str>))| {
        format!("{} {name} ({})", index + 1, lines.len())
    };
    let legend: Vec<String> = names
        .iter()
        .zip(groups.iter().flatten())
        .enumerate()
        .map(numbered)
        .collect();
    println!("  files (lines): {}", legend.join(", "));
    println!(
        "  rule          turns  wasted  most behind*  file@turn of its last line, in finishing order"
    );
    let refused = "a file's share rounds to nothing, or the run did not end";
    let bytes: usize = texts.iter().flatten().map(|(_, text)| text.len()).sum();
    for (by, unit) in [(WeightBy::Lines, "lines"), (WeightBy::Bytes, "bytes")] {
        println!("  weights: original {unit}");
        for (rule, label) in RULES {
            let outcome = work(&groups, rule, by).ok_or(refused)?;
            let last = outcome.finished[names.len() - 1].0;
            assert_eq!(
                (outcome.bytes, last),
                (bytes, lines as u64 + outcome.wasted)
            );
            let done = |&(turn, leaf): &(u64, usize)| format!("{}@{turn}", leaf + 1);
            let order: Vec<String> = outcome.finished.iter().map(done).collect();
            println!(
                "  {label:<13}{last:>6}{:>8}{:>14.3}  {}",
                outcome.wasted,
                outcome.behind,
                order.join(" ")
            );
        }
    }
    println!(
        "  * of any file, in turns, up to the first file's last line; shares change after that."
    );
    println!(
        "  {bytes} file bytes consumed under every rule and weighting. Proportional line service would finish every file at turn {lines}."
    );
    Ok(())
}

fn main() -> Result<(), Box<dyn Error>> {
    if grid::run(
        "tree maximum turns behind (64 even leaves, 100000 turns)",
        |_, k| {
            let tree = Tree::new(&balanced(6, &[1.0, 1.0]), 1).unwrap();
            let ends = Turns::new(Rule::Golden, &tree, 1);
            let view = morph::partition::Partition::from_ends(ends.ends()).unwrap();
            let mut meter = Meter::new(&tree);
            for i in 1..=TURNS {
                let unit = morph::turn::rank(i.wrapping_mul(k), view.total());
                meter.count(ends.ends(), Some(view.locate(unit).unwrap().0));
            }
            format!("{:.3}", most(&meter.behind, tree.whole()))
        },
    ) {
        return Ok(());
    }
    let args: Vec<String> = std::env::args().skip(1).collect();
    match args.split_first() {
        Some((mode, folders)) if mode == "files" && !folders.is_empty() => return files(folders),
        Some(_) => return Err("usage: turns [files FOLDER...]".into()),
        None => {}
    }
    let station = |q| CubicStep::new(q, Orientation::Forward).map(|step| shares(step.scale()));
    let (golden, plastic) = (
        station(2.0).ok_or("golden")?,
        station(1.0).ok_or("plastic")?,
    );
    let three = [plastic[0] * plastic[0], plastic[0] * plastic[1], plastic[1]];
    println!(
        "{TURNS} turns a run. After every turn a leaf is some turns behind or ahead of its share so far."
    );
    println!("Columns, each the largest over all leaves and turns: turns behind, turns ahead,");
    println!("longest wait in the leaf's own periods; then the proved limits, behind / ahead.");
    let trees = [
        ("even halves", balanced(6, &[1.0, 1.0]), 1),
        ("golden forks", balanced(6, &golden), 8),
        ("three-way forks at plastic shares", balanced(3, &three), 8),
        ("chain, even halves", chain(12, 1.0, 1.0), 1),
        (
            "chain, golden forks, heavy side forks again",
            chain(12, golden[1], golden[0]),
            4,
        ),
        ("chain, 1 light to 15 heavy", chain(12, 1.0, 15.0), 4),
        ("asymmetric, even halves", asymmetric(&[1.0, 1.0]), 1),
        ("asymmetric, golden forks", asymmetric(&golden), 8),
    ];
    for (name, shape, bits) in &trees {
        fixed(name, shape, *bits).ok_or("a tree was refused")?;
    }
    deepening().ok_or("a chain was refused")?;
    changing(&golden).ok_or("a changing tree was refused")?;
    files(&["examples/support/snapshot".into(), "docs/proofs".into()])
}
