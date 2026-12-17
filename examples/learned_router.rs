//! A router that learns whom to favour, from the public surface alone.
//! `cargo run --release --example learned_router`
//!
//! Each agent holds a log weight. A finished unit of work composes a penalty
//! onto its agent, every weight forgets by a fractional step, the weights
//! become whole-unit shares above a floor, and one rule hands out the next unit.
//! The resulting shares are a feedback policy, not a convergence guarantee.

#[path = "stations/grid.rs"]
mod grid;
use morph::LogScale;
use morph::credit::serve;
use morph::partition::Partition;
use morph::split::Weights;
use morph::turn;

#[path = "learned_router/controls.rs"]
mod controls;
const AGENTS: usize = 6;
/// Whole units every set of shares is cut into; one total keeps the bound.
const UNITS: u64 = 1 << 20;
/// Share nobody present falls below, so a recovered agent is noticed.
const FLOOR: u64 = UNITS / 64;
const SHARPNESS: f64 = 20.0;
/// Units of work over which a result fades.
const MEMORY: f64 = 500.0;
const WORK: u64 = 60_000;
const SEEDS: u64 = 5;

#[derive(Clone, Copy, PartialEq)]
enum Rule {
    /// The most-owed recipient takes the unit: `credit::serve`.
    Owed,
    /// A fresh uniform position per unit, located in the shares.
    Random,
    /// Counter times a fixed word, modulo 2^64, located in the shares.
    Rotation(u64),
}

#[derive(Clone, Copy, PartialEq)]
enum World {
    /// Failure rates that shift; one agent leaves and a newcomer takes its seat.
    Shifting,
    /// An opponent fails the agent it expects the rule to pick.
    Opponent,
}

/// Chance in 100 that each agent fails a unit, by quarter-open stretch of the run.
fn failure_rates(unit: u64) -> [u64; AGENTS] {
    match unit {
        0..20_000 => [20, 50, 50, 60, 70, 80],
        20_000..40_000 => [80, 50, 50, 60, 15, 80],
        // Agent 4 is away for the first of these stretches; a newcomer has its seat in the second.
        40_000..50_000 => [80, 50, 25, 60, 0, 80],
        _ => [80, 50, 25, 60, 10, 80],
    }
}

fn present(unit: u64) -> [bool; AGENTS] {
    let mut seats = [true; AGENTS];
    seats[4] = !(40_000..50_000).contains(&unit);
    seats
}

#[path = "support/splitmix64.rs"]
mod splitmix64;
use splitmix64::draw as next;

/// Cumulative whole-unit ends: the learned split of what the floors leave,
/// plus one floor for each agent present.
fn ends(weights: &[LogScale; AGENTS], seats: &[bool; AGENTS]) -> Option<[u64; AGENTS]> {
    let top = (0..AGENTS)
        .filter(|&agent| seats[agent])
        .map(|agent| weights[agent])
        .reduce(|best, weight| if weight > best { weight } else { best })?;
    let mut linear = [0.0; AGENTS];
    for agent in (0..AGENTS).filter(|&agent| seats[agent]) {
        // Relative to the best the factor is at most one; far behind it is zero.
        linear[agent] = weights[agent].compose(top.inverse())?.ln().exp();
    }
    let floors = seats.iter().filter(|&&here| here).count() as u64 * FLOOR;
    let mut learned = Weights::of(&linear)?.ends(UNITS - floors);
    let mut floor = 0;
    let mut ends = [0; AGENTS];
    for agent in 0..AGENTS {
        floor += u64::from(seats[agent]) * FLOOR;
        ends[agent] = learned.next()? + floor;
    }
    Some(ends)
}

struct Outcome {
    failures: u64,
    /// Worst distance of anyone from the sum of its shares so far, in units of work.
    gap: f64,
    /// Units the rule gave to an empty seat before the router asked again.
    returned: u64,
}

fn run(
    rule: Rule,
    world: World,
    learn: bool,
    seed: u64,
    mut observe: impl FnMut(Partition<'_>, u64, usize, u64) -> Option<()>,
) -> Option<Outcome> {
    let mut state = seed;
    let mut weights = [LogScale::IDENTITY; AGENTS];
    let mut owed = [0i64; AGENTS];
    let mut outcome = Outcome {
        failures: 0,
        gap: 0.0,
        returned: 0,
    };
    let forget = 1.0 - 1.0 / MEMORY;
    let mut calls = 0u64;
    for unit in 0..WORK {
        let seats = present(unit);
        if unit == 50_000 {
            weights[4] = LogScale::IDENTITY; // a fresh weight, with the persistent seat's old balance
        }
        let ends = ends(&weights, &seats)?;
        let shares = Partition::from_ends(&ends)?;
        let width = |agent: usize| shares.range(agent).map(|range| range.end - range.start);

        let (agent, guess) = loop {
            let guess = if world == World::Opponent {
                Some(controls::guess(rule, shares, &owed, calls)?)
            } else {
                None
            };
            let pick = match rule {
                Rule::Owed => serve(&mut owed, shares)?,
                Rule::Rotation(step) => {
                    calls += 1;
                    controls::draw(step.wrapping_mul(calls), shares, &mut owed)?
                }
                Rule::Random => {
                    calls += 1;
                    controls::draw(next(&mut state), shares, &mut owed)?
                }
            };
            let worst = owed.iter().map(|balance| balance.unsigned_abs()).max()?;
            outcome.gap = outcome.gap.max(worst as f64 / UNITS as f64);
            if seats[pick] {
                break (pick, guess);
            }
            outcome.returned += 1;
        };

        let failed = if let Some(guessed) = guess {
            agent == guessed
        } else {
            let shock = next(&mut state) % 100;
            observe(shares, unit, agent, shock)?;
            shock < failure_rates(unit)[agent]
        };
        outcome.failures += u64::from(failed);

        if learn {
            if failed {
                let share = width(agent)? as f64 / UNITS as f64;
                let penalty = LogScale::from_ln(-SHARPNESS / (MEMORY * share))?;
                weights[agent] = weights[agent].compose(penalty)?;
            }
            for weight in &mut weights {
                *weight = weight.fraction(forget)?;
            }
        }
    }
    Some(outcome)
}

fn trials(rule: Rule, world: World, learn: bool) -> ([u64; SEEDS as usize], f64, u64) {
    let mut failures = [0; SEEDS as usize];
    let (mut gap, mut returned) = (0.0f64, 0);
    for (i, loss) in failures.iter_mut().enumerate() {
        let run = run(rule, world, learn, i as u64 + 1, |_, _, _, _| Some(()))
            .expect("the run stays in range");
        *loss = run.failures;
        gap = gap.max(run.gap);
        returned = returned.max(run.returned);
    }
    (failures, gap, returned)
}

fn report(label: &str, rule: Rule, world: World, learn: bool) {
    let (failures, gap, returned) = trials(rule, world, learn);
    let mean = failures.iter().sum::<u64>() as f64 / SEEDS as f64;
    println!(
        "{label:<28} {mean:>9.0} {:>7}..{:<7} {:>6.3} {gap:>9.2} {returned:>4}",
        failures.iter().min().unwrap(),
        failures.iter().max().unwrap(),
        mean / WORK as f64,
    );
}

fn main() {
    if grid::run(
        "router mean failures (60000 jobs, shifting rates, seeds 1..=5)",
        |_, k| {
            let (losses, _, _) = trials(Rule::Rotation(k), World::Shifting, true);
            let mean = losses.iter().sum::<u64>() as f64 / SEEDS as f64;
            std::fmt::from_fn(move |f| write!(f, "{mean:.1}"))
        },
    ) {
        return;
    }
    let golden = Rule::Rotation(turn::golden(1));
    println!("{WORK} units of work, {AGENTS} seats, {SEEDS} seeds; shares in {UNITS} whole units");
    println!(
        "{:<28} {:>9} {:>16} {:>6} {:>9} {:>4}",
        "shifting failure rates", "failures", "range", "rate", "worst gap", "back"
    );
    report("learned, most owed", Rule::Owed, World::Shifting, true);
    report("learned, random draw", Rule::Random, World::Shifting, true);
    report("learned, golden turn", golden, World::Shifting, true);
    report("even shares, most owed", Rule::Owed, World::Shifting, false);

    // Expected failures of two fixed choices, from the rates themselves.
    let expected = |choose: &dyn Fn(u64) -> usize| -> f64 {
        (0..WORK)
            .map(|unit| failure_rates(unit)[choose(unit)] as f64 / 100.0)
            .sum()
    };
    let single = (0..AGENTS)
        .filter(|&agent| agent != 4)
        .map(|agent| expected(&|_| agent))
        .fold(f64::INFINITY, f64::min);
    let hindsight = expected(&|unit| {
        let (rates, seats) = (failure_rates(unit), present(unit));
        (0..AGENTS)
            .filter(|&agent| seats[agent])
            .min_by_key(|&agent| rates[agent])
            .unwrap()
    });
    println!(
        "{:<28} {single:>9.0}  (expected)",
        "best single seat throughout"
    );
    println!(
        "{:<28} {hindsight:>9.0}  (expected)",
        "best seat in each stretch"
    );

    println!();
    println!("an opponent who knows the rule fails the agent it expects");
    report("learned, most owed", Rule::Owed, World::Opponent, true);
    report("learned, golden turn", golden, World::Opponent, true);
    report("learned, random draw", Rule::Random, World::Opponent, true);
    controls::matched().expect("the matched replay stays in range");
}
