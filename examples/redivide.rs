//! Re-divide a moving cap among weighted branches, moving the fewest workers.
//!
//! ```sh
//! cargo run --release --example redivide
//! ```

#[path = "redivide/rules.rs"]
mod rules;
#[cfg(test)]
#[path = "redivide/tests.rs"]
mod tests;

use rules::{Absorb, Rule, Run, Tick};

/// A weight list on which the most-owed choice moves a worker needlessly.
const UNEVEN: [u64; 5] = [1, 1, 1, 6, 6];
/// Every list of this many weights, none above the heaviest, is walked.
const BRANCHES: usize = 5;
const HEAVIEST: u64 = 8;
/// How many small made-up cases are tried against every schedule.
const CASES: u64 = 1_000;
/// Ticks of weights built against a rule.
const BUILT: usize = 300;

const RULES: [(&str, Rule); 5] = [
    ("cut", Rule::Cut),
    ("remainders", Rule::Remainders),
    ("first", Rule::Hold(Absorb::First)),
    ("owed", Rule::Hold(Absorb::Owed)),
    ("soonest", Rule::Hold(Absorb::Soonest)),
];

/// The cap climbs from one to `peak` and back to zero, one worker a tick,
/// on weights that stay as they are.
fn walk(weights: &[u64], peak: u64) -> Vec<Tick> {
    let caps = (1..=peak).chain((0..peak).rev());
    caps.map(|cap| Tick {
        weights: weights.to_vec(),
        cap,
    })
    .collect()
}

/// Every list of `branches` weights from one to `heaviest`, each at least
/// the one before it.
fn lists(branches: usize, heaviest: u64) -> Vec<Vec<u64>> {
    let mut all = vec![Vec::new()];
    for _ in 0..branches {
        let longer = |list: &Vec<u64>| {
            let from = list.last().copied().unwrap_or(1);
            let longer = (from..=heaviest).map(|weight| [list.as_slice(), &[weight]].concat());
            longer.collect::<Vec<_>>()
        };
        all = all.iter().flat_map(longer).collect();
    }
    all
}

/// Small case `case`: two to four branches, four, six or eight ticks,
/// weights that wander by up to two and a cap that wanders by up to one,
/// the same on every run.
fn made_up(case: u64) -> Vec<Tick> {
    let mut state = 0x9E37_79B9_7F4A_7C15u64.wrapping_add(case);
    let mut next = |below: u64| {
        state = state
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1);
        (state >> 33) % below
    };
    let (branches, ticks) = (2 + next(3), 4 + 2 * next(3));
    let mut weights: Vec<u64> = (0..branches).map(|_| 1 + next(9)).collect();
    let mut cap = 2 + next(8);
    let mut tick = |_| {
        for weight in &mut weights {
            *weight = (*weight + next(5)).saturating_sub(2);
        }
        if weights.iter().all(|&weight| weight == 0) {
            weights[0] = 1;
        }
        cap = (cap + [0, 1, 1, 2][next(4) as usize])
            .saturating_sub(1)
            .max(1);
        Tick {
            weights: weights.clone(),
            cap,
        }
    };
    (0..ticks).map(&mut tick).collect()
}

/// The largest-remainder division of the first tick: where every rule
/// starts when the weights change.
fn opening(ticks: &[Tick]) -> Vec<u64> {
    let empty = vec![0; ticks[0].weights.len()];
    rules::divide(Rule::Remainders, &empty, &ticks[0]).expect("weights that are not all zero")
}

fn run(rule: Rule, start: &[u64], ticks: &[Tick]) -> Run {
    rules::replay(rule, start, ticks).expect("weights that are not all zero")
}

fn joined(numbers: &[u64]) -> String {
    let words: Vec<String> = numbers.iter().map(u64::to_string).collect();
    words.join(" ")
}

/// Each rule on a cap walked up and back over fixed weights, from nothing.
fn fixed(weights: &[u64], peak: u64) {
    let ticks = walk(weights, peak);
    let start = vec![0; weights.len()];
    let needed = rules::cap_moves(&start, &ticks);
    println!(
        "fixed weights {}, cap from 0 up to {peak} and back to 0, one worker a tick: the cap moves {needed}",
        joined(weights)
    );
    println!("  rule        moved  needless  outside");
    for (name, rule) in RULES {
        let run = run(rule, &start, &ticks);
        println!(
            "  {name:<10} {:>6} {:>9} {:>8}",
            run.moved,
            run.moved - needed,
            run.outside
        );
    }
}

/// Each rule on every weight list and every turning point.
fn every() {
    let lists = lists(BRANCHES, HEAVIEST);
    let mut runs = 0u64;
    let mut tally = [(0u64, 0u128, 0u64); RULES.len()];
    let mut raw_misses = 0;
    for weights in &lists {
        let start = vec![0; weights.len()];
        for peak in 1..=weights.iter().sum() {
            let ticks = walk(weights, peak);
            let needed = rules::cap_moves(&start, &ticks);
            runs += 1;
            for (tally, (_, rule)) in tally.iter_mut().zip(RULES) {
                let run = run(rule, &start, &ticks);
                tally.0 += u64::from(run.moved > needed);
                tally.1 += run.moved - needed;
                tally.2 += run.outside;
                raw_misses += run.raw_misses;
            }
        }
    }
    println!(
        "every list of {BRANCHES} weights from 1 to {HEAVIEST} in rising order ({} lists), cap from 0 up to every \
         turning point from 1 to the sum of the weights and back to 0: {runs} runs",
        lists.len()
    );
    println!("  rule        runs with a needless move  needless moves  ticks outside");
    for ((name, _), (with, needless, outside)) in RULES.iter().zip(tally) {
        println!("  {name:<10} {with:>25} {needless:>15} {outside:>14}");
    }
    println!("  unscored raw cut: {raw_misses} ticks outside quota");
}

/// Each rule on the small made-up cases, against every schedule.
fn small() {
    let (mut least, mut floor, mut needed) = (0u128, 0u128, 0u128);
    let mut tally = [(0u128, 0u64, 0u128, 0u64); RULES.len()];
    let mut raw_misses = 0;
    for case in 0..CASES {
        let ticks = made_up(case);
        let start = opening(&ticks);
        let best = rules::least(&start, &ticks).expect("few enough branches to try every division");
        least += best;
        floor += rules::floor(&start, &ticks).expect("weights that are not all zero");
        needed += rules::cap_moves(&start, &ticks);
        for (tally, (_, rule)) in tally.iter_mut().zip(RULES) {
            let run = run(rule, &start, &ticks);
            tally.0 += run.moved;
            tally.1 += u64::from(run.moved == best);
            tally.2 = tally.2.max(run.moved.saturating_sub(best));
            tally.3 += run.outside;
            raw_misses += run.raw_misses;
        }
    }
    println!(
        "{CASES} small made-up cases, 2 to 4 branches, 4, 6 or 8 ticks, weights and cap wandering; sums over the cases: \
         the cap moves {needed}, the proved lower limit {floor}, the least over every schedule {least}"
    );
    println!(
        "  rule        moved  over the least  cases at the least  most over in one case  ticks outside"
    );
    for ((name, _), (moved, at, most, outside)) in RULES.iter().zip(tally) {
        println!(
            "  {name:<10} {moved:>6} {:>15} {at:>19} {most:>22} {outside:>14}",
            moved - least
        );
    }
    println!("  unscored raw cut: {raw_misses} ticks outside quota");
}

/// Three branches under a cap of three, from one worker each. Each tick's
/// weights rule out the division `rule` holds: level counts are ruled out
/// by a first branch owed two, a third branch without a worker by a third
/// branch owed one, and anything else by a second branch owed one.
fn built(rule: Rule) -> Vec<Tick> {
    let mut held = vec![1; 3];
    let mut ticks = Vec::new();
    for _ in 0..BUILT {
        let weights = match held.as_slice() {
            [1, 1, 1] => [11, 2, 2],
            [_, _, 0] => [18, 1, 11],
            _ => [18, 11, 1],
        };
        let tick = Tick {
            weights: weights.to_vec(),
            cap: 3,
        };
        held = rules::divide(rule, &held, &tick).expect("weights that are not all zero");
        ticks.push(tick);
    }
    ticks
}

/// Each rule on the weights built against it, beside the fewest any
/// schedule moves on those same weights.
fn against() {
    println!(
        "weights built against each rule: three branches under a cap of 3, one worker each to begin, {BUILT} ticks. \
         each tick's weights are whichever of 11 2 2, 18 11 1 and 18 1 11 rules out the division the rule holds; any \
         two of the three allow a common division"
    );
    println!("  rule        moved  least on the same weights  outside");
    for (name, rule) in RULES {
        let ticks = built(rule);
        let run = run(rule, &[1; 3], &ticks);
        let least =
            rules::least(&[1; 3], &ticks).expect("few enough branches to try every division");
        println!(
            "  {name:<10} {:>6} {least:>26} {:>8}",
            run.moved, run.outside
        );
    }
}

/// Two different reasons a rounded boundary need not yield a legal count.
fn cut_controls() {
    let big = 1 << 54;
    for (cap, weights) in [(2, vec![1, 2, 1]), (big + 2, vec![big, 2])] {
        let tick = Tick { cap, weights };
        let raw = rules::cut(&tick).unwrap();
        let scored = rules::divide(Rule::Cut, &raw, &tick).unwrap();
        println!(
            "  weights {:?}, cap {cap}: raw {raw:?}, quota cut {scored:?}",
            tick.weights
        );
    }
}

fn main() {
    println!(
        "Branches share a cap of whole workers by weight. A branch's exact share is cap x weight / total, and"
    );
    println!(
        "every division is meant to keep each branch strictly within one worker of it. moved: workers started"
    );
    println!(
        "plus workers stopped, over all branches and ticks. needless: moved beyond what the cap itself added or"
    );
    println!(
        "removed. outside: ticks at which some branch was not strictly within one worker of its exact share."
    );
    println!(
        "  cut         keep the kernel cut when feasible; otherwise round exact prefixes, half up"
    );
    println!(
        "  remainders  divide afresh each tick: whole parts first, then the largest remainders"
    );
    println!(
        "  first       hold each branch unless a limit forces it; the first branch with room absorbs"
    );
    println!(
        "  owed        hold; the branch furthest behind its exact share takes, the furthest ahead gives"
    );
    println!(
        "  soonest     hold; the cap is walked one worker at a time and the branch whose limit comes soonest takes or gives"
    );
    println!("Raw kernel cut (unscored) beside the feasible cut:");
    cut_controls();
    println!();

    fixed(&UNEVEN, UNEVEN.iter().sum());
    println!();
    every();
    println!();

    small();
    println!();
    against();
}
