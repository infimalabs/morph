//! Split a fixed whole-unit budget among request queues before each tick's
//! requests arrive, from one adaptive reader per queue, and score it against
//! equal division, the last tick's demand and the most any split could serve.
//!
//! ```sh
//! cargo run --locked --offline --release --features experimental --example demand_split
//! ```
//! Pass `--activity` for anonymous three-queue counts on stdin instead.
//!
//! Each queue is anonymous: a reader sees only its own counts, and the
//! budget is split in queue order by `IntegerWeights`, ties to even. A unit
//! serves one request of its own queue in its own tick; spare units and
//! unserved requests do not carry over. A negative forecast weighs zero.
//! Where every weight is zero, as before the first receipt or after silence,
//! the budget is split equally.
//! Compare picking a method per queue with picking one method across
//! queues, by either absolute count error or service on the same splits.

#[allow(dead_code)]
#[path = "day_ahead/week.rs"]
mod week;

#[path = "demand_split/activity.rs"]
mod activity;

#[path = "demand_split/censored.rs"]
mod censored;

#[path = "demand_split/feedback.rs"]
mod feedback;

#[path = "demand_split/groups.rs"]
mod groups;

#[path = "demand_split/ranked.rs"]
mod ranked;

#[path = "demand_split/settle.rs"]
mod settle;
#[path = "demand_split/shortlist.rs"]
mod shortlist;

#[cfg(test)]
#[path = "demand_split/tests.rs"]
mod tests;

use morph::experimental::stream::Adaptive;
use morph::split::IntegerWeights;
use settle::*;

/// Receipts each method is scored on. The constructed cases use the first;
/// the recorded week is read at all three.
const HORIZONS: [usize; 3] = [16, 64, 256];

/// Budgets per minute for the recorded week, about half, once and twice the
/// mean of 14.9 requests a minute.
const BUDGETS: [u64; 3] = [8, 15, 30];

/// A constructed case: its name and its requests, three queues per tick.
pub struct Case {
    pub name: &'static str,
    pub ticks: Vec<Vec<u64>>,
}

/// Ticks in each constructed case; the change in the abrupt and exchanged
/// cases comes at the middle.
pub const TICKS: u64 = 240;

/// Periodic, drifting, abrupt, sparse and exchanged requests. Budget 12.
pub fn cases() -> Vec<Case> {
    let half = TICKS / 2;
    let case = |name, f: &dyn Fn(u64) -> [u64; 3]| Case {
        name,
        ticks: (0..TICKS).map(|t| f(t).to_vec()).collect(),
    };
    let periodic = |t: u64| [[9, 0, 0][t as usize % 3], [0, 2, 4, 6][t as usize % 4], 3];
    vec![
        case("periodic", &periodic),
        case("drifting", &|t| [2 + t / 24, 12 - t / 24, 2]),
        case("abrupt", &|t| {
            if t < half { [10, 1, 2] } else { [1, 10, 2] }
        }),
        case("sparse", &|t| {
            let at = |every, phase, count| if t % every == phase { count } else { 0 };
            [at(7, 3, 12), at(11, 5, 6), at(13, 0, 4)]
        }),
        case("exchanged", &|t| {
            let [a, b, c] = periodic(t);
            if t < half { [a, b, c] } else { [c, a, b] }
        }),
    ]
}

/// Print the bound and every rule, or only the ones that depend on horizon.
fn table(title: &str, budget: u64, horizon: usize, ticks: &[Vec<u64>], forecast_only: bool) {
    let (bound, scores, comparison) = replay(budget, horizon, ticks);
    if !forecast_only {
        println!(
            "{title}, budget {budget}: {} requests; best split serves {}; shortage {}, spare {}",
            bound.requests, bound.best, bound.shortage, bound.spare
        );
    }
    let labels = ["Equal", "Last", "Forecast", "Count", "Service", "Local"];
    for (i, (label, s)) in labels.into_iter().zip(scores).enumerate() {
        if forecast_only && i < 2 {
            continue;
        }
        let miss = s.miss.map_or("-".to_string(), |m| m.to_string());
        println!(
            "  {:<13} served {:>7} lost {:>6} unmet {:>7} stranded {:>7} miss {:>7} \
             behind last {:>5} ahead {:>5}",
            if i >= 2 {
                format!("{label} {horizon}")
            } else {
                label.to_string()
            },
            s.served,
            s.lost,
            s.unmet,
            s.stranded,
            miss,
            s.behind,
            s.ahead
        );
    }
    let [count, service] = comparison.switches;
    println!(
        "  switches Count {count} Service {service}; different methods {}, \
         same split among those {}, different splits {}, different service {}",
        comparison.different_methods,
        comparison.different_methods - comparison.different_splits,
        comparison.different_splits,
        comparison.different_service,
    );
    println!(
        "  Local split differs from Count {} times, Forecast {} times",
        comparison.local_vs_count, comparison.local_vs_forecast,
    );
    println!(
        "  units reassigned: Count {}, Local {}",
        comparison.count_moves, comparison.local_moves,
    );
}

fn main() -> Result<(), String> {
    let mut args = std::env::args_os().skip(1);
    if let Some(mode) = args.next() {
        if args.next().is_some() {
            return Err("usage: demand_split [--activity | --censored]".into());
        }
        if mode == "--activity" {
            return activity::run(std::io::stdin().lock());
        }
        if mode == "--censored" {
            censored::report();
            return Ok(());
        }
        return Err("usage: demand_split [--activity | --censored]".into());
    }
    let cases = cases();
    for case in &cases {
        table(case.name, 12, HORIZONS[0], &case.ticks, false);
    }
    let week = week::submits();
    for budget in BUDGETS {
        for (i, horizon) in HORIZONS.into_iter().enumerate() {
            table("recorded week", budget, horizon, &week, i != 0);
        }
    }
    feedback::study(&cases, &week);
    ranked::study(&week);
    groups::study(&week);
    shortlist::study(&cases, &week);
    Ok(())
}
