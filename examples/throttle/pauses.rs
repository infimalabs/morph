//! What becomes of the balance of a task with nothing to do: kept until it
//! has work again, as every other table runs, against handed on to the
//! tasks still working.

use super::{
    ARRANGEMENTS, Admit, BURST, CAP, Load, Report, Rule, TASKS, TEAMS, WHOLE, WIDE_BURST, Work,
    Zero, made_up_with, simulate_with, team_with,
};

/// Ticks in the repeated-pause run.
const PAUSING: u64 = 2_000;

/// Two even tasks under one allowance of a unit a tick, every call one
/// unit; the second has work on even ticks only.
pub(super) fn pausing(admit: Admit, zero: Zero, ticks: u64) -> Option<Report> {
    simulate_with(
        admit,
        Rule::Owed(1),
        &Load {
            weights: &[1.0, 1.0],
            groups: &[0, 0],
            calls: &|_, _| Some(1),
            open: &|task, tick| task == 0 || tick % 2 == 0,
            rate: &|_| 1,
            cap: 1,
            burst: 1,
            ticks,
        },
        zero,
    )
}

/// The idle experiment's proved limit, in half spent units, on how far any
/// of `tasks` sharing one list of balances can be behind or ahead of its
/// share of what was spent while it had work, when the balance of a task
/// with nothing to do is kept: whoever is owed most after `look` units goes
/// next, no call costs more than `cap`, and tasks may stop and return at any
/// time.
pub(super) fn limit(tasks: usize, cap: u64, look: u64) -> u64 {
    (2 * cap - look) * (tasks as u64 - 1)
}

pub(super) fn head(unit: &str) {
    println!(
        "  behind / ahead: the most any task was behind and ahead of its share of what was spent"
    );
    println!("  while it had work, in {unit}; wait: the longest wait of any task, in ticks");
    println!(
        "  {:<14}{:>41}{:>47}\n  {:<14}{}",
        "",
        "kept",
        "handed on",
        "",
        format!(
            "{:>20}{:>11}{:>7}{:>7}",
            "behind / ahead", "discarded", "held", "wait"
        )
        .repeat(2)
    );
}

/// One arrangement with the balance kept, then handed on, on the same calls.
pub(super) fn compare(name: &str, run: impl Fn(Zero) -> Option<Report>) -> Option<()> {
    let (mut cells, mut finished) = (String::new(), Vec::new());
    for zero in [Zero::Kept, Zero::HandedOn] {
        let report = run(zero)?;
        let most = |lags: &[i128]| lags.iter().copied().max().unwrap_or(0) as f64 / WHOLE as f64;
        cells += &format!(
            "{:>10.1} /{:>8.1}{:>11}{:>7}{:>7}",
            most(&report.meter.behind),
            most(&report.meter.ahead),
            report.discarded,
            report.held,
            report.waits.iter().max()?
        );
        finished.extend(report.finished);
    }
    match finished[..] {
        [kept, handed] => println!("  {name:<14}{cells}   finished at tick {kept} / {handed}"),
        _ => println!("  {name:<14}{cells}"),
    }
    Some(())
}

/// The made-up runs in which some task has nothing to do for a while.
pub(super) fn report() -> Option<()> {
    println!(
        "\na task with nothing to do keeps its balance until it has work again in every table here."
    );
    println!(
        "Beside it, the same calls and idle ticks with that balance handed on to the tasks still working."
    );
    println!(
        "Proved with the balance kept, for the three arrangements with one allowance, any calls up to"
    );
    println!(
        "{CAP} and any idle ticks: no task is ever more than {:.1} units behind or ahead. Nothing of the",
        limit(TASKS, CAP, 1) as f64 / 2.0
    );
    println!("kind is proved for handing on, or across separate allowances.");
    head("spent units");
    println!("the largest share has nothing to do from tick 2500 to 5000");
    for (name, admit, separate) in ARRANGEMENTS {
        let rule = Rule::Owed(1);
        compare(name, |zero| {
            made_up_with(Work::OneIdle, admit, separate, rule, BURST, false, zero)
        })?;
    }
    println!(
        "all tasks have work only on ticks 9 and 10 of every 20; no task can inherit during the pause"
    );
    for (name, admit, separate, cap) in ARRANGEMENTS
        .map(|(name, admit, separate)| (name, admit, separate, BURST))
        .into_iter()
        .chain([("reserve, wide", Admit::Reserve, false, WIDE_BURST)])
    {
        compare(name, |zero| {
            let rule = Rule::Owed(1);
            made_up_with(Work::Bursts, admit, separate, rule, cap, false, zero)
        })?;
    }
    println!(
        "one of two even tasks has work on even ticks only, for {PAUSING} ticks; calls of 1 unit, 1 unit"
    );
    println!(
        "of allowance a tick. Proved with the balance kept: never more than {:.1} units behind or ahead",
        limit(2, 1, 1) as f64 / 2.0
    );
    for (name, admit, _) in ARRANGEMENTS.into_iter().filter(|row| !row.2) {
        compare(name, |zero| pausing(admit, zero, PAUSING))?;
    }
    println!("two teams, the small one with nothing to do from tick 2500 to 5000");
    for (name, admit, groups) in TEAMS {
        compare(name, |zero| team_with(admit, &groups, zero))?;
    }
    Some(())
}
