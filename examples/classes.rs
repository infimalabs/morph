//! Divide a fixed pool among the four job classes of a real week: afresh
//! each minute, held strictly within one worker of exact share, or held
//! within a chosen width of the quota-checked cut.
//!
//! ```sh
//! cargo run --release --example classes
//! ```

#[path = "classes/adaptive.rs"]
mod adaptive;
#[allow(dead_code)]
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
#[cfg(test)]
#[path = "classes/tests.rs"]
mod tests;
#[allow(dead_code)]
#[path = "day_ahead/week.rs"]
mod week;

use plant::Size;
use pool::{Divide, Outcome, Pick, completed};
use rules::{Absorb, Rule};
use week::{DAY, submits};

/// Minutes a worker new to a class takes to become ready.
const WARM: [u64; 4] = [0, 1, 3, 10];
/// Workers in the pool.
const POOLS: [u64; 3] = [16, 24, 32];
/// Workers each class may be from the quota-checked cut.
const WIDTHS: [u64; 6] = [0, 1, 2, 4, 8, 16];
/// The divisions kept strictly within one worker of exact share: one made
/// afresh, and three that hold what they have until a limit forces a move.
const STRICT: [(&str, Rule); 4] = [
    ("afresh, largest remainders", Rule::Remainders),
    ("held, first with room", Rule::Hold(Absorb::First)),
    ("held, furthest behind", Rule::Hold(Absorb::Owed)),
    ("held, soonest limit", Rule::Hold(Absorb::Soonest)),
];

/// The same minutes with every class counted as one.
fn undivided(arrivals: &[Vec<u64>]) -> Vec<Vec<u64>> {
    arrivals.iter().map(|row| vec![row.iter().sum()]).collect()
}

/// What a run did under a division that puts every worker of a pool that
/// has one in a class with a job waiting, which always ends.
fn run(pool: u64, warm: u64, divide: Divide, arrivals: &[Vec<u64>]) -> Outcome {
    completed(Size::Fixed(pool), warm, divide, arrivals)
        .expect("a division that leaves no worker without a job")
}

/// Every division tried, under the name of its row.
fn divisions() -> Vec<(String, Divide)> {
    let strict = STRICT
        .iter()
        .map(|&(name, rule)| (name.to_string(), Divide::Strict(rule)));
    let dial = WIDTHS.iter().map(|&width| {
        let name = match width {
            0 => "within 0 of the checked cut".to_string(),
            _ => format!("within {width}"),
        };
        (name, Divide::Within(width, Pick::Load))
    });
    strict.chain(dial).collect()
}

/// One table for each warm-up: a row for each division, three columns for
/// each pool.
fn week(arrivals: &[Vec<u64>]) {
    let one = undivided(arrivals);
    let divisions = divisions();
    for warm in WARM {
        print!("\nwarm-up {warm}, the whole week     ");
        for pool in POOLS {
            print!("  {:>28}", format!("pool {pool}"));
        }
        print!("\n{:30}", "");
        for _ in POOLS {
            print!("  {:>10}  {:>7}  {:>7}", "waited", "moved", "warming");
        }
        println!();
        let row = |name: &str, cells: &mut dyn FnMut(u64) -> Option<Outcome>| {
            print!("  {name:<28}");
            for pool in POOLS {
                match cells(pool) {
                    Some(out) => {
                        print!("  {:>10}  {:>7}  {:>7}", out.waited, out.moved, out.warming)
                    }
                    None => print!("  {:>10}  {:>7}  {:>7}", "-", "-", "-"),
                }
            }
            println!();
        };
        let one_pool = Divide::Strict(Rule::Remainders);
        row("one pool, not divided", &mut |pool| {
            completed(Size::Fixed(pool), warm, one_pool, &one)
        });
        for (name, divide) in &divisions {
            row(name, &mut |pool| {
                completed(Size::Fixed(pool), warm, *divide, arrivals)
            });
        }
    }
}

/// One result per width, in WIDTHS order; a width no less than the pool, or
/// one whose run never ends, has no score.
fn width_waits(
    pool: u64,
    warm: u64,
    pick: Pick,
    arrivals: &[Vec<u64>],
) -> [Option<u128>; WIDTHS.len()] {
    WIDTHS.map(|width| {
        let dial = Divide::Within(width, pick);
        let out = (width < pool).then(|| completed(Size::Fixed(pool), warm, dial, arrivals));
        out.flatten().map(|out| out.waited)
    })
}

/// Index and wait of the best eligible width; WIDTHS is in increasing order.
fn best_width(waits: &[Option<u128>; WIDTHS.len()]) -> (usize, u128) {
    waits
        .iter()
        .enumerate()
        .filter_map(|(i, wait)| wait.map(|w| (i, w)))
        .min_by_key(|&(i, wait)| (wait, i))
        .expect("an eligible width")
}

/// The width that waited least on `arrivals`, the narrowest on a tie, and
/// what it waited. Only widths less than the pool are tried, and one whose
/// run never ends is passed over; width zero always ends.
fn narrowest(pool: u64, warm: u64, pick: Pick, arrivals: &[Vec<u64>]) -> (u64, u128) {
    let (i, waited) = best_width(&width_waits(pool, warm, pick, arrivals));
    (WIDTHS[i], waited)
}

/// The least any width waited over the week under each way to pick the
/// class that gives or takes, beside the least any strict division waited.
fn picks(arrivals: &[Vec<u64>]) {
    println!(
        "\nWhich class gives or takes when the width leaves a choice. The least any width less than the"
    );
    println!(
        "pool waited over the week, and that width, under each way to pick; then the least any strict"
    );
    println!("division waited.");
    println!("  warm-up  pool  by workers a job  width  first with room  width    strict");
    for warm in WARM {
        for pool in POOLS {
            let (load, by_load) = narrowest(pool, warm, Pick::Load, arrivals);
            let (first, by_first) = narrowest(pool, warm, Pick::First, arrivals);
            let (strict, _, _) = strict_waits(pool, warm, arrivals);
            println!(
                "  {warm:>7}  {pool:>4}  {by_load:>16}  {load:>5}  {by_first:>15}  {first:>5}  {strict:>8}"
            );
        }
    }
}

/// Least wait over all strict rules, plus the best *held* rule and its wait.
/// Those are distinct comparators: largest remainders starts afresh.
fn strict_waits(pool: u64, warm: u64, arrivals: &[Vec<u64>]) -> (u128, &'static str, u128) {
    let mut least = u128::MAX;
    let mut held = None;
    for (name, rule) in STRICT {
        let waited = run(pool, warm, Divide::Strict(rule), arrivals).waited;
        least = least.min(waited);
        if matches!(rule, Rule::Hold(_)) && held.is_none_or(|(_, best)| waited < best) {
            held = Some((name, waited));
        }
    }
    let (name, waited) = held.expect("a strict held rule");
    (least, name, waited)
}

/// What six day-ahead choices of the width waited, beside the choices made
/// in hindsight.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
struct Ahead {
    /// The width kept from each day before.
    widths: Vec<u64>,
    /// Jobs waited over the judged days by the kept width, by each day's
    /// best width, by each day's best strict division, and by the cut made
    /// afresh. The first is None when the kept width never ended on one of
    /// the days.
    kept: Option<u128>,
    best: u128,
    strict: u128,
    afresh: u128,
    /// Days the kept width waited less than the day's best strict division,
    /// and days it waited no more than the day's best width.
    under: usize,
    matched: usize,
}

/// Run on each day after the first the width that waited least the day
/// before. Every day starts with an empty pool and nothing waiting.
fn ahead(pool: u64, warm: u64, arrivals: &[Vec<u64>]) -> Ahead {
    let mut days = arrivals.chunks(DAY);
    let mut all = Ahead {
        kept: Some(0),
        ..Ahead::default()
    };
    let Some(first) = days.next() else {
        return all;
    };
    let (mut prior, _) = best_width(&width_waits(pool, warm, Pick::Load, first));
    println!("\n  warm-up {warm}, pool {pool}: jobs left after service, summed over each day");
    println!(
        "  day  kept width   waited  best width   waited  best held division       waited  best strict   width 0"
    );
    for (i, day) in days.enumerate() {
        let scores = width_waits(pool, warm, Pick::Load, day);
        let (chosen, best) = best_width(&scores);
        let (width, best_width) = (WIDTHS[prior], WIDTHS[chosen]);
        // None when the kept width never ends on this day.
        let kept = scores[prior];
        let afresh = scores[0].expect("width zero, which always ends");
        let (strict, name, held) = strict_waits(pool, warm, day);
        println!(
            "  {:>3}  {width:>10}  {:>7}  {best_width:>10}  {best:>7}  {name:<21}  {held:>7}  {strict:>11}  {afresh:>8}",
            i + 2,
            kept.map_or("-".to_string(), |kept| kept.to_string()),
        );
        all.widths.push(width);
        all.kept = all.kept.zip(kept).map(|(sum, kept)| sum + kept);
        all.best += best;
        all.strict += strict;
        all.afresh += afresh;
        all.under += usize::from(kept.is_some_and(|kept| kept < strict));
        all.matched += usize::from(kept == Some(best));
        prior = chosen;
    }
    all
}

fn daily(arrivals: &[Vec<u64>]) {
    println!(
        "\nThe width that waited least on one day, run on the next; days 2 to 7, each from an empty pool."
    );
    println!(
        "Jobs waited over those six days by the kept width, by each day's best width in hindsight, by each"
    );
    println!("day's best strict division in hindsight, and by the quota-checked cut made afresh.");
    for warm in WARM {
        for pool in POOLS {
            let all = ahead(pool, warm, arrivals);
            let widths: Vec<String> = all.widths.iter().map(u64::to_string).collect();
            let days = all.widths.len();
            println!(
                "  warm-up  pool  widths kept           kept     best   strict   afresh  under strict  day's best"
            );
            println!(
                "  {warm:>7}  {pool:>4}  {:<17}  {:>7}  {:>7}  {:>7}  {:>7}  {:>6} of {days}  {:>4} of {days}",
                widths.join(" "),
                all.kept.map_or("-".to_string(), |kept| kept.to_string()),
                all.best,
                all.strict,
                all.afresh,
                all.under,
                all.matched
            );
        }
    }
}

fn main() {
    let adaptive = match std::env::args().nth(1).as_deref() {
        Some("--adaptive") => true,
        None => false,
        Some(mode) => {
            eprintln!("unknown classes mode {mode:?}");
            std::process::exit(2);
        }
    };
    let arrivals = submits();
    if adaptive {
        return adaptive::report(&arrivals);
    }
    let jobs: u64 = arrivals.iter().flatten().sum();
    let classes = arrivals.first().map_or(0, Vec::len);
    println!(
        "{jobs} jobs in {classes} classes arrive minute by minute for {} days. A fixed pool is divided among",
        arrivals.len() / DAY
    );
    println!(
        "the classes each minute by the jobs waiting. A worker moved to another class warms up again, and a"
    );
    println!(
        "ready worker finishes one job of its class a minute; that is a model, not a measurement. Waited is"
    );
    println!(
        "the jobs left when each minute ended, summed; moved is the workers started plus stopped in the"
    );
    println!(
        "classes; warming is the worker-minutes spent warming up. Within W holds each class within W workers"
    );
    println!(
        "of the quota-checked cut: keep the kernel cut if every count satisfies quota, otherwise round exact"
    );
    println!(
        "running ends. Where that leaves a choice the class with the most workers for each job waiting"
    );
    println!(
        "gives and the one with the fewest takes. A dash is a run that never ends: after the last arrival no"
    );
    println!("worker moves or warms and no job is finished.");
    week(&arrivals);
    picks(&arrivals);
    daily(&arrivals);
}
