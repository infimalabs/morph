//! Share only actual spending, only among tasks that can run now.
#[path = "idle/ledger.rs"]
mod ledger;
#[path = "support/snapshot.rs"]
pub mod snapshot;
// Shared with the budget experiment, which uses every item.
#[allow(dead_code)]
#[path = "budget/rules.rs"]
mod rules;
#[cfg(test)]
#[path = "idle/tests.rs"]
mod tests;
use ledger::{Ledger, RULES, Rule, W};
use rules::{Sharing, Zero};
use std::array::from_fn;

struct Report<const N: usize> {
    calls: [usize; N],
    spent: i64,
    lag: [i64; N],
    peak: [i64; N],
    returned_peak: [i64; N],
    returns: [usize; N],
}

fn run<const N: usize>(
    rule: Rule,
    weights: [i64; N],
    largest: i64,
    ticks: usize,
    open: impl Fn(usize, usize) -> bool,
    cost: impl Fn(usize, usize) -> Option<i64>,
) -> Report<N> {
    let mut book = Ledger::new();
    let mut r = Report {
        calls: [0; N],
        spent: 0,
        lag: [0; N],
        peak: [0; N],
        returned_peak: [0; N],
        returns: [0; N],
    };
    let mut heads: [_; N] = from_fn(|i| cost(i, 0));
    let mut prev = [0; N];
    let mut seen = [false; N];
    let mut at_return = [0; N];
    for t in 0..ticks {
        let active = from_fn(|i| {
            if open(t, i) && heads[i].is_some() {
                weights[i]
            } else {
                0
            }
        });
        if active != prev {
            book.change(active, rule, largest);
            for i in 0..N {
                if active[i] > 0 && prev[i] == 0 {
                    if seen[i] {
                        r.returns[i] += 1;
                        at_return[i] = r.lag[i];
                    }
                    seen[i] = true;
                }
            }
            prev = active;
        }
        let Some(i) = book.pick(largest) else {
            continue;
        };
        let c = heads[i].unwrap();
        assert!((1..=largest).contains(&c));
        book.charge(i, c);
        r.calls[i] += 1;
        r.spent += c;
        heads[i] = cost(i, r.calls[i]);
        for j in 0..N {
            // Independent meter: includes no forgiveness or balance transfer.
            r.lag[j] += c * (book.widths[j] - if j == i { W } else { 0 });
            r.peak[j] = r.peak[j].max(r.lag[j].abs());
            if active[j] > 0 && r.returns[j] > 0 {
                r.returned_peak[j] = r.returned_peak[j].max((r.lag[j] - at_return[j]).abs());
            }
        }
    }
    r
}

fn table<const N: usize>(
    name: &str,
    base: [i64; N],
    largest: i64,
    ticks: usize,
    guest: usize,
    open: impl Fn(usize, usize) -> bool,
    cost: impl Fn(usize, usize) -> Option<i64>,
) {
    println!(
        "{name}: {ticks} clock ticks, largest turn {largest}, returning task {guest} (zero-based)"
    );
    for rule in RULES {
        let r = run(rule, base, largest, ticks, &open, &cost);
        println!(
            "{rule:?}: spent={} calls={:?} lifetime peaks={:?}/{W} since-return peak={}/{W} returns={}",
            r.spent, r.calls, r.peak, r.returned_peak[guest], r.returns[guest]
        );
    }
}

/// Two even tasks; `guest` has work on even ticks only.
fn alternating(guest: usize) -> impl Fn(usize, usize) -> bool {
    move |t, i| i != guest || t % 2 == 0
}

/// Three unequal shares; the smallest has work seven ticks in every twelve,
/// and a task's call number `k` costs 1 to 8.
const UNEQUAL: [i64; 3] = [3, 2, 1];

fn unequal_open(t: usize, i: usize) -> bool {
    i != 2 || t % 12 < 7
}

fn unequal_cost(i: usize, k: usize) -> Option<i64> {
    Some(1 + ((3 * i + 5 * k) % 8) as i64)
}

/// The bytes of every line of three generated files, line ending included.
fn file_lines() -> [Vec<i64>; 3] {
    let files: [&[u8]; 3] = [
        ::std::include_bytes!("support/snapshot/calibration.txt"),
        ::std::include_bytes!("support/snapshot/transfer.txt"),
        snapshot::FIELD_RECORDS,
    ];
    files.map(|f| {
        f.split_inclusive(|&b| b == b'\n')
            .map(|l| l.len() as i64)
            .collect::<Vec<_>>()
    })
}

/// The third file is paused on ticks 20 to 79.
fn file_open(t: usize, i: usize) -> bool {
    i != 2 || !(20..80).contains(&t)
}

/// The fixture under Freeze twice at once, both looking `look` units ahead:
/// the ledger above, and the kernel's `serve` then `settle` through the
/// sharing code of the budget and throttle experiments. With `Zero::Kept`
/// the kernel is handed only the ready tasks; with `Zero::Ranked` every
/// balance, ready or not. Returns the calls compared when every pick and
/// every balance after it agree, else the tick of the first call where one
/// differs.
fn kernel<const N: usize>(
    zero: Zero,
    look: i64,
    weights: [i64; N],
    ticks: usize,
    open: impl Fn(usize, usize) -> bool,
    cost: impl Fn(usize, usize) -> Option<i64>,
) -> Result<usize, usize> {
    let mut book = Ledger::<N>::new();
    let mut sharing = Sharing::with(rules::Rule::Owed(look as u64), N, 0, zero);
    let mut taken = [0; N];
    for t in 0..ticks {
        let ready = from_fn(|i| match open(t, i) && cost(i, taken[i]).is_some() {
            true => weights[i],
            false => 0,
        });
        book.change(ready, Rule::Freeze, look);
        let Some(i) = book.pick(look) else {
            continue;
        };
        let mut end = 0;
        let ends = book.widths.map(|width| {
            end += width as u64;
            end
        });
        let c = cost(i, taken[i]).ok_or(t)?;
        if sharing.pick(&ends) != Some(i) {
            return Err(t);
        }
        book.charge(i, c);
        sharing.charge(&ends, i, c as u64).ok_or(t)?;
        if sharing.owed() != book.b {
            return Err(t);
        }
        taken[i] += 1;
    }
    Ok(taken.iter().sum())
}

fn main() {
    println!(
        "Meter: entitlement on actual spending over ready tasks, less own cost; peak absolute distance after every call in numerator units over {W}. Since-return starts at zero on each return; other tasks keep lifetime history."
    );
    table(
        "Alternating availability",
        [1, 1],
        1,
        200,
        1,
        alternating(1),
        |_, _| Some(1),
    );
    table(
        "Alternating availability, the two tasks listed the other way",
        [1, 1],
        1,
        200,
        0,
        alternating(0),
        |_, _| Some(1),
    );
    table(
        "Variable costs, unequal base shares",
        UNEQUAL,
        8,
        180,
        2,
        unequal_open,
        unequal_cost,
    );
    let lines = file_lines();
    let largest = *lines.iter().flatten().max().unwrap();
    let ticks = lines.iter().map(Vec::len).sum::<usize>() + 60;
    let line = |i: usize, k: usize| lines[i].get(k).copied();
    println!(
        "Generated calibration, transfer and field records; pause the field records on [20,80), consume every line including its delimiter."
    );
    table("File bytes", [1; 3], largest, ticks, 2, file_open, line);

    println!(
        "Kernel: its serve then settle against the Freeze ledger, the pick and every balance compared after each call."
    );
    let told = |result: Result<usize, usize>| match result {
        Ok(calls) => format!("all {calls} calls agree"),
        Err(tick) => format!("first differs at tick {tick}"),
    };
    for (ahead, name) in [(None, "the largest turn, as above"), (Some(1), "one unit")] {
        for (zero, handed) in [
            (Zero::Kept, "only the ready tasks"),
            (Zero::Ranked, "every balance, ready or not"),
        ] {
            println!(
                "looking ahead {name}, handed {handed}: alternating {}; listed the other way {}; unequal {}; files {}",
                told(kernel(zero, 1, [1, 1], 200, alternating(1), |_, _| Some(1))),
                told(kernel(zero, 1, [1, 1], 200, alternating(0), |_, _| Some(1))),
                told(kernel(
                    zero,
                    ahead.unwrap_or(8),
                    UNEQUAL,
                    180,
                    unequal_open,
                    unequal_cost
                )),
                told(kernel(
                    zero,
                    ahead.unwrap_or(largest),
                    [1; 3],
                    ticks,
                    file_open,
                    line
                )),
            );
        }
    }
}
