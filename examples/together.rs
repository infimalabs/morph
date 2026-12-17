//! Size and division together on a real week: a pool that follows its
//! backlog, divided among the job classes strictly or within a width of the
//! checked cut.
//!
//! ```sh
//! cargo run --release --example together
//! ```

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
#[path = "together/tests.rs"]
mod tests;
#[allow(dead_code)]
#[path = "day_ahead/week.rs"]
mod week;

use plant::{Follow, Size};
use pool::{Divide, Outcome, Pick, completed};
use rules::{Absorb, Rule};
use week::{DAY, submits};

/// Minutes a worker new to a class takes to become ready.
const WARM: [u64; 4] = [0, 1, 3, 10];
/// The slack of the following rule carried from the week replay, whose
/// horizon is one more than the warm-up.
const SLACK: u64 = 8;
/// Every horizon and slack swept.
const HORIZONS: [u64; 5] = [1, 2, 4, 8, 16];
const SLACKS: [u64; 3] = [0, 4, 16];
/// Workers each class may be from the checked cut.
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

/// A size that follows the jobs waiting at this horizon and slack.
fn follow(horizon: u64, slack: u64) -> Size {
    Size::Follow(Follow {
        slack,
        ..Follow::at(horizon)
    })
}

/// The following rule carried from the week replay for this warm-up.
fn carried(warm: u64) -> Size {
    follow(warm + 1, SLACK)
}

/// What a run did under a division that puts every worker in a class with a
/// job waiting, which always ends.
fn run(size: Size, warm: u64, divide: Divide, arrivals: &[Vec<u64>]) -> Outcome {
    completed(size, warm, divide, arrivals).expect("a division that leaves no worker without a job")
}

/// Every strict division's run, in STRICT order.
fn strict(size: Size, warm: u64, arrivals: &[Vec<u64>]) -> [Outcome; STRICT.len()] {
    STRICT.map(|(_, rule)| run(size, warm, Divide::Strict(rule), arrivals))
}

/// Every width's run, in WIDTHS order; one that never ends has none.
fn widths(
    size: Size,
    warm: u64,
    pick: Pick,
    arrivals: &[Vec<u64>],
) -> [Option<Outcome>; WIDTHS.len()] {
    WIDTHS.map(|width| completed(size, warm, Divide::Within(width, pick), arrivals))
}

/// The place in WIDTHS of the width that waited least, the narrowest on a
/// tie, and its run. A width that never ended is passed over.
fn least(runs: &[Option<Outcome>; WIDTHS.len()]) -> (usize, Outcome) {
    let ended = runs.iter().enumerate();
    let ended = ended.filter_map(|(at, out)| out.map(|out| (at, out)));
    ended
        .min_by_key(|&(at, out)| (out.waited, at))
        .expect("width zero, which always ends")
}

/// The strict division that waited least, the first on a tie, and its run.
fn strictest(runs: &[Outcome; STRICT.len()]) -> (&'static str, Outcome) {
    let named = STRICT.iter().zip(runs);
    let named = named.map(|(&(name, _), &out)| (name, out));
    named
        .min_by_key(|&(_, out)| out.waited)
        .expect("a strict division")
}

/// Whether a run paid less and waited less than every strict division.
fn under(out: Outcome, strict: &[Outcome; STRICT.len()]) -> bool {
    let less = |other: &Outcome| out.paid < other.paid && out.waited < other.waited;
    strict.iter().all(less)
}

fn yes(both: bool) -> &'static str {
    if both { "yes" } else { "no" }
}

/// One table for each warm-up under the carried following rule: a row for
/// each division.
fn week(arrivals: &[Vec<u64>]) {
    let one = undivided(arrivals);
    for warm in WARM {
        let size = carried(warm);
        println!(
            "\n{:<30}  {:>8}  {:>8}  {:>5}  {:>7}  {:>7}",
            format!("warm-up {warm}, horizon {}, slack {SLACK}", warm + 1),
            "paid",
            "waited",
            "peak",
            "moved",
            "warming"
        );
        let row = |name: &str, out: Option<Outcome>| match out {
            Some(out) => println!(
                "  {name:<28}  {:>8}  {:>8}  {:>5}  {:>7}  {:>7}",
                out.paid, out.waited, out.peak, out.moved, out.warming
            ),
            None => println!(
                "  {name:<28}  {:>8}  {:>8}  {:>5}  {:>7}  {:>7}",
                "-", "-", "-", "-", "-"
            ),
        };
        let whole = completed(size, warm, Divide::Strict(Rule::Remainders), &one);
        row("one pool, not divided", whole);
        let strict = strict(size, warm, arrivals);
        for ((name, _), out) in STRICT.iter().zip(strict) {
            row(name, Some(out));
        }
        let mut both = Vec::new();
        for (width, out) in WIDTHS
            .into_iter()
            .zip(widths(size, warm, Pick::Load, arrivals))
        {
            match width {
                0 => row("within 0 of the checked cut", out),
                _ => row(&format!("within {width}"), out),
            }
            if out.is_some_and(|out| under(out, &strict)) {
                both.push(width.to_string());
            }
        }
        let both = match both.is_empty() {
            true => "none".to_string(),
            false => both.join(", "),
        };
        println!("  widths that paid less and waited less than every strict division: {both}");
    }
}

/// The width that waited least under each way to pick the class that gives
/// or takes, beside the strict division that waited least.
fn picks(arrivals: &[Vec<u64>]) {
    println!(
        "\nWhich class gives or takes when the width leaves a choice, under the same following rule. The"
    );
    println!(
        "width that waited least under each way to pick, then the strict division that waited least."
    );
    println!(
        "  warm-up  by workers a job: width    paid   waited  first with room: width    paid   waited  strict:  paid   waited"
    );
    for warm in WARM {
        let size = carried(warm);
        let (load, by_load) = least(&widths(size, warm, Pick::Load, arrivals));
        let (first, by_first) = least(&widths(size, warm, Pick::First, arrivals));
        let (_, strict) = strictest(&strict(size, warm, arrivals));
        println!(
            "  {warm:>7}  {:>23}  {:>6}  {:>7}  {:>22}  {:>6}  {:>7}  {:>13}  {:>7}",
            WIDTHS[load],
            by_load.paid,
            by_load.waited,
            WIDTHS[first],
            by_first.paid,
            by_first.waited,
            strict.paid,
            strict.waited
        );
    }
}

/// Count wins twice: among the positive warm-ups, then including the control.
fn totals(unit: &str, scores: [(usize, usize); WARM.len()]) {
    let mut positive = (0, 0);
    let mut all = (0, 0);
    for (warm, (won, judged)) in WARM.into_iter().zip(scores) {
        if warm > 0 {
            positive.0 += won;
            positive.1 += judged;
        }
        all.0 += won;
        all.1 += judged;
    }
    for (label, (won, judged)) in [("positive warm-ups", positive), ("all warm-ups", all)] {
        println!("  {label}: both less in {won} of {judged} {unit}");
    }
}

/// Every swept following rule: the least any strict division paid and the
/// least any waited, beside the width that waited least.
fn sweep(arrivals: &[Vec<u64>]) {
    println!(
        "\nEvery following rule swept. The least any strict division paid and the least any waited, which may"
    );
    println!(
        "be two divisions; then the width that waited least and whether it paid less and waited less than"
    );
    println!("every strict division.");
    println!(
        "  warm-up  horizon  slack  strict: least paid  least waited  width    paid   waited  both less"
    );
    let scores = WARM.map(|warm| {
        let mut won = 0;
        for horizon in HORIZONS {
            for slack in SLACKS {
                let size = follow(horizon, slack);
                let strict = strict(size, warm, arrivals);
                let paid = strict.iter().map(|out| out.paid).min();
                let waited = strict.iter().map(|out| out.waited).min();
                let (width, out) = least(&widths(size, warm, Pick::Load, arrivals));
                let both = under(out, &strict);
                won += usize::from(both);
                println!(
                    "  {warm:>7}  {horizon:>7}  {slack:>5}  {:>18}  {:>12}  {:>5}  {:>6}  {:>7}  {:>9}",
                    paid.expect("a strict division"),
                    waited.expect("a strict division"),
                    WIDTHS[width],
                    out.paid,
                    out.waited,
                    yes(both)
                );
            }
        }
        let swept = HORIZONS.len() * SLACKS.len();
        println!("  warm-up {warm}: both less in {won} of {swept} rules");
        (won, swept)
    });
    totals("rows", scores);
}

/// Run on each day after the first the width that waited least the day
/// before, under the carried following rule. Every day starts with an empty
/// pool and nothing waiting.
fn daily(arrivals: &[Vec<u64>]) {
    println!(
        "\nThe width that waited least on one day, run on the next under the same following rule; days 2 to"
    );
    println!(
        "7, each from an empty pool. Beside it that day's own best width and the strict division that"
    );
    println!(
        "waited least that day, both chosen in hindsight; then whether the kept width paid less and waited"
    );
    println!(
        "less than every strict division that day. Scores include draining after the day's last minute"
    );
    println!("with no more arrivals. A width that strands jobs cannot win that day's selection.");
    let pair = |out: Option<(u128, u128)>| match out {
        Some((paid, waited)) => format!("{paid:>6}  {waited:>7}"),
        None => format!("{:>6}  {:>7}", "-", "-"),
    };
    let cost = |out: Outcome| (out.paid, out.waited);
    let add = |sum: (u128, u128), out: (u128, u128)| (sum.0 + out.0, sum.1 + out.1);
    let scores = WARM.map(|warm| {
        let size = carried(warm);
        let mut days = arrivals.chunks(DAY);
        let first = days.next().unwrap_or_default();
        let (mut kept, _) = least(&widths(size, warm, Pick::Load, first));
        println!("  warm-up {warm}, horizon {}, slack {SLACK}", warm + 1);
        println!(
            "  day  kept    paid   waited  best    paid   waited  strict that waited least      paid   waited  both less"
        );
        let (mut won, mut judged) = (0, 0);
        let mut sums = [Some((0, 0)); 3];
        for (at, day) in days.enumerate() {
            let runs = widths(size, warm, Pick::Load, day);
            let (best, by_best) = least(&runs);
            let strict = strict(size, warm, day);
            let (name, by_strict) = strictest(&strict);
            // None when the kept width never ends on this day.
            let by_kept = runs[kept];
            let both = by_kept.is_some_and(|out| under(out, &strict));
            let costs = [
                by_kept.map(cost),
                Some(cost(by_best)),
                Some(cost(by_strict)),
            ];
            println!(
                "  {:>3}  {:>4}  {}  {:>4}  {}  {name:<26}  {}  {:>9}",
                at + 2,
                WIDTHS[kept],
                pair(costs[0]),
                WIDTHS[best],
                pair(costs[1]),
                pair(costs[2]),
                yes(both)
            );
            for (sum, cost) in sums.iter_mut().zip(costs) {
                *sum = sum.zip(cost).map(|(sum, cost)| add(sum, cost));
            }
            won += usize::from(both);
            judged += 1;
            kept = best;
        }
        println!(
            "  {:>3}  {:>4}  {}  {:>4}  {}  {:<26}  {}  {:>9}",
            "sum",
            "",
            pair(sums[0]),
            "",
            pair(sums[1]),
            "",
            pair(sums[2]),
            format!("{won} of {judged}")
        );
        (won, judged)
    });
    totals("day comparisons", scores);
}

fn main() {
    let arrivals = submits();
    let jobs: u64 = arrivals.iter().flatten().sum();
    let classes = arrivals.first().map_or(0, Vec::len);
    println!(
        "{jobs} jobs in {classes} classes arrive minute by minute for {} days. Each minute the pool's size is set",
        arrivals.len() / DAY
    );
    println!(
        "from the jobs waiting: the workers that would clear them in the horizon, and up to the slack more"
    );
    println!(
        "when it already holds them. The pool is then divided among the classes by the jobs waiting,"
    );
    println!(
        "strictly within one worker of exact share or within a width of the quota-checked cut; where the"
    );
    println!(
        "width leaves a choice the class with the most workers for each job waiting gives and the one with"
    );
    println!(
        "the fewest takes. A worker new to a class warms up, and a ready worker finishes one job of its"
    );
    println!(
        "class a minute; that is a model, not a measurement. Paid is the pool's size summed over the"
    );
    println!(
        "minutes; waited is the jobs left when each minute ended, summed; peak is the largest size; moved is"
    );
    println!(
        "the workers started plus stopped in the classes; warming is the worker-minutes spent warming up. A"
    );
    println!("dash is a run that never ends.");
    week(&arrivals);
    picks(&arrivals);
    sweep(&arrivals);
    daily(&arrivals);
}
